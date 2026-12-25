//! Live Hyperliquid wire-contract integration tests (`strict-serde` + real REST, Explorer, and
//! WebSocket endpoints).
//!
//! All tests in this file are `#[ignore]` so offline CI stays fast and deterministic.
//! - Tier 0 (`tier0_*`) requires zero secrets and runs via `.github/workflows/live-public.yml`
//!   against both Hyperliquid Mainnet and Testnet.

#![cfg(all(feature = "ureq", feature = "tungstenite", feature = "serde"))]

use std::{
  collections::BTreeSet,
  thread,
  time::{Duration, Instant},
};

use alloy_primitives::{Address, B256};
#[cfg(feature = "reqwest")]
use hypercurl::http::AsyncClient;
#[cfg(feature = "tokio-tungstenite")]
use hypercurl::ws::AsyncClient as WsAsyncClient;
use hypercurl::{
  explorer::{ActionTag, BlockHeight},
  http::{Client, ClientError, ClientOptions, HttpOperation, Network, Url},
  info::{
    CandleInterval, MarketIdentifier, OrderId, perps::PerpsMarketIdentifier, prediction::OutcomeId,
    spot::TokenIndex,
  },
  proto::{
    DecodeError,
    http::{
      explorer::{BlockDetails, TxDetails, UserDetails},
      info::{
        ActiveAssetData, AllBorrowLendReserveStates, AllMids, AllMidsWithDex, AllPerpMetas,
        ApprovedBuilders, BorrowLendReserveState, BorrowLendUserState, CandleSnapshot,
        ClearinghouseState, Delegations, DelegatorHistory, DelegatorRewards, DelegatorSummary,
        FrontendOpenOrders, FundingHistory, HistoricalOrders, IsVip, L2Book, MaxBuilderFee, Meta,
        MetaAndAssetCtxs, MetaAndAssetCtxsWithDex, MetaWithDex, OpenOrders, OrderStatus,
        OutcomeDeployerLimits, OutcomeMeta, OutcomeTemplates, PerpAnnotation, PerpCategories,
        PerpConciseAnnotations, PerpDeployAuctionStatus, PerpDexLimits, PerpDexStatus, PerpDexs,
        PerpsAtOpenInterestCap, PerpsAtOpenInterestCapWithDex, Portfolio, PredictedFundings,
        Referral, SettledOutcome, SpotClearinghouseState, SpotDeployState, SpotMeta,
        SpotMetaAndAssetCtxs, SpotPairDeployAuctionStatus, SubAccounts, TokenDetails,
        UserAbstraction, UserDexAbstraction, UserFees, UserFills, UserFillsByTime, UserFunding,
        UserNonFundingLedgerUpdates, UserRateLimit, UserRole, UserStarState, UserTwapSliceFills,
        UserVaultEquities, VaultDetails,
      },
    },
  },
  ws::{Client as WsClient, Subscription, TungsteniteConnector, WsEvent, WsMessage, WsOptions},
};
use jiff::{SignedDuration, Timestamp};

/// Published Hyperliquid REST IP weight limit: 1,200 weight per minute per IP
/// (`hypercurl_proto::DEFAULT_WEIGHT_LIMIT = 1_200`, `DEFAULT_WINDOW_MS = 60_000`).
/// Source: https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/rate-limits-and-user-limits
///
/// Half of the published limit is 600 weight/minute (10 weight/second, or 100 ms/weight).
/// Sleeping 110 ms per weight unit caps throughput at ~545 weight/minute (<= 50% of 1,200/min).
const PACE_MS_PER_WEIGHT: u64 = 110;

/// Documented IP rate-limit weight for every `/explorer` RPC request (40 weight per call).
/// Source: https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/rate-limits-and-user-limits
const EXPLORER_WEIGHT: u32 = 40;

fn pace(weight: u32) {
  thread::sleep(Duration::from_millis(
    u64::from(weight.max(1)).saturating_mul(PACE_MS_PER_WEIGHT),
  ));
}

fn pace_with_items(base_weight: u32, item_count: usize, items_per_extra_weight: usize) {
  let extra = u32::try_from(item_count / items_per_extra_weight).unwrap_or(u32::MAX);
  pace(base_weight.saturating_add(extra));
}

fn target_network() -> Network {
  match std::env::var("HYPERCURL_LIVE_ENV")
    .unwrap_or_else(|_| String::from("testnet"))
    .to_ascii_lowercase()
    .as_str()
  {
    "mainnet" => Network::Mainnet,
    "testnet" => Network::Testnet,
    other => panic!("unsupported HYPERCURL_LIVE_ENV={other:?}; expected `testnet` or `mainnet`"),
  }
}

fn live_http_client(network: Network) -> Client<(), Url> {
  let opts = ClientOptions::for_network(network)
    .with_connect_timeout(Duration::from_secs(10))
    .with_timeout(Duration::from_secs(20));
  Client::from_options(opts).expect("official Hyperliquid client options are valid")
}

/// Discovers a live active perpetual coin symbol from `Meta` (preferring a liquid non-delisted
/// contract without assuming any fixed index).
fn pick_active_perp_coin(client: &Client<(), Url>) -> String {
  let meta = client
    .execute_op(Meta)
    .expect("POST /info meta failed")
    .into_data()
    .into_inner();
  assert!(!meta.universe().is_empty(), "meta universe is empty");
  let preferred = meta
    .universe()
    .iter()
    .find(|asset| asset.name_ref() == "BTC" && asset.is_delisted() != Some(true))
    .or_else(|| {
      meta
        .universe()
        .iter()
        .find(|asset| asset.is_delisted() != Some(true))
    })
    .or_else(|| meta.universe().first())
    .expect("meta universe must contain at least one asset");
  preferred.name_ref().to_owned()
}

fn is_removed_info_endpoint_422(err: &ClientError) -> bool {
  let Some(failed) = err.as_decode() else {
    return false;
  };
  if failed.response().status_code() != 422 {
    return false;
  }
  matches!(
    failed.error().body_text().map(str::trim),
    Some("Failed to deserialize the JSON body into the target type")
  )
}

/// Exercises all 3 `/explorer` RPC operations (`UserDetails`, `BlockDetails`, `TxDetails`) using
/// addresses discovered from live `/info` answers.
fn tier0_explorer_reads(client: &Client<(), Url>, candidate_addrs: &[Address]) {
  let mut discovered_block: Option<BlockHeight> = None;
  let mut discovered_tx: Option<B256> = None;

  for &addr in candidate_addrs.iter().take(3) {
    let user_details = client
      .execute_op(UserDetails::<ActionTag>::new(addr))
      .expect("POST /explorer userDetails failed")
      .into_data()
      .into_inner();
    pace(EXPLORER_WEIGHT);

    if let Some(details) = user_details
      && let Some(first_tx) = details.txs_ref().first()
    {
      discovered_block = Some(first_tx.block());
      discovered_tx = Some(*first_tx.hash());
      break;
    }
  }

  let block_height = discovered_block.unwrap_or(BlockHeight::new(1));
  match client.execute_op(BlockDetails::<ActionTag>::new(block_height)) {
    Ok(resp) => {
      if let Some(block) = resp.into_data().into_inner() {
        assert_eq!(block.height(), block_height);
        if discovered_tx.is_none()
          && let Some(tx) = block.txs_ref().first()
        {
          discovered_tx = Some(*tx.hash());
        }
      }
    }
    Err(err)
      if discovered_block.is_none()
        && err
          .as_decode()
          .is_some_and(|failed| matches!(failed.error(), DecodeError::Explorer(_))) =>
    {
      // Fallback height probe when none of the candidate addresses had indexed explorer txs.
      eprintln!("note: explorer fallback blockDetails({block_height}) returned explorer error");
    }
    Err(err) => panic!("POST /explorer blockDetails({block_height}) failed: {err:?}"),
  }
  pace(EXPLORER_WEIGHT);

  let tx_hash = discovered_tx.unwrap_or(B256::ZERO);
  match client.execute_op(TxDetails::<ActionTag>::new(tx_hash)) {
    Ok(resp) => {
      if let Some(tx) = resp.into_data().into_inner() {
        assert_eq!(tx.hash(), &tx_hash);
      }
    }
    Err(err)
      if discovered_tx.is_none()
        && err
          .as_decode()
          .is_some_and(|failed| matches!(failed.error(), DecodeError::Explorer(_))) =>
    {
      // Fallback zero-hash probe when no transaction hash was available in discovered history.
      eprintln!("note: explorer fallback txDetails({tx_hash:#x}) returned explorer error");
    }
    Err(err) => panic!("POST /explorer txDetails({tx_hash:#x}) failed: {err:?}"),
  }
  pace(EXPLORER_WEIGHT);
}

#[test]
#[ignore = "hits live Hyperliquid REST and Explorer APIs; run via live-public.yml"]
fn tier0_public_rest_strict_serde() {
  let network = target_network();
  let client = live_http_client(network);

  // ── 1. Zero-parameter public /info operations ─────────────────────────────
  let active_perp_coin = pick_active_perp_coin(&client);
  pace(Meta::WEIGHT);

  let all_perp_metas = client
    .execute_op(AllPerpMetas)
    .expect("POST /info allPerpMetas failed")
    .into_data()
    .into_inner();
  assert!(!all_perp_metas.is_empty(), "allPerpMetas is empty");
  pace(AllPerpMetas::WEIGHT);

  let meta_ctxs = client
    .execute_op(MetaAndAssetCtxs)
    .expect("POST /info metaAndAssetCtxs failed")
    .into_data()
    .into_inner();
  assert!(
    !meta_ctxs.meta().universe().is_empty(),
    "metaAndAssetCtxs universe is empty"
  );
  pace(MetaAndAssetCtxs::WEIGHT);

  let perp_dexs = client
    .execute_op(PerpDexs)
    .expect("POST /info perpDexs failed")
    .into_data()
    .into_inner();
  let dex_name = perp_dexs
    .first()
    .map(|dex| dex.name_ref().to_owned())
    .unwrap_or_default();
  let mut candidate_addrs: Vec<Address> = Vec::new();
  for dex in &perp_dexs {
    let deployer = *dex.deployer();
    if !candidate_addrs.contains(&deployer) {
      candidate_addrs.push(deployer);
    }
    if let Some(&recipient) = dex.fee_recipient()
      && !candidate_addrs.contains(&recipient)
    {
      candidate_addrs.push(recipient);
    }
  }
  pace(PerpDexs::WEIGHT);

  let perp_categories = client
    .execute_op(PerpCategories)
    .expect("POST /info perpCategories failed")
    .into_data()
    .into_inner();
  let annotated_coin = perp_categories
    .first()
    .map(|entry| entry.coin().as_str().to_owned())
    .unwrap_or_else(|| active_perp_coin.clone());
  pace(PerpCategories::WEIGHT);

  let _concise = client
    .execute_op(PerpConciseAnnotations)
    .expect("POST /info perpConciseAnnotations failed")
    .into_data()
    .into_inner();
  pace(PerpConciseAnnotations::WEIGHT);

  let predicted = client
    .execute_op(PredictedFundings)
    .expect("POST /info predictedFundings failed")
    .into_data()
    .into_inner();
  assert!(!predicted.is_empty(), "predictedFundings is empty");
  pace(PredictedFundings::WEIGHT);

  let _oi_cap = client
    .execute_op(PerpsAtOpenInterestCap)
    .expect("POST /info perpsAtOpenInterestCap failed")
    .into_data()
    .into_inner();
  pace(PerpsAtOpenInterestCap::WEIGHT);

  let spot_meta = client
    .execute_op(SpotMeta)
    .expect("POST /info spotMeta failed")
    .into_data()
    .into_inner();
  assert!(!spot_meta.tokens_ref().is_empty(), "spotMeta tokens empty");
  let spot_token_id = spot_meta.tokens_ref()[0].token_id();
  pace(SpotMeta::WEIGHT);

  let spot_ctxs = client
    .execute_op(SpotMetaAndAssetCtxs)
    .expect("POST /info spotMetaAndAssetCtxs failed")
    .into_data()
    .into_inner();
  assert!(
    !spot_ctxs.meta().tokens_ref().is_empty(),
    "spotMetaAndAssetCtxs tokens empty"
  );
  pace(SpotMetaAndAssetCtxs::WEIGHT);

  let _spot_auction = client
    .execute_op(SpotPairDeployAuctionStatus)
    .expect("POST /info spotPairDeployAuctionStatus failed")
    .into_data()
    .into_inner();
  pace(SpotPairDeployAuctionStatus::WEIGHT);

  let _perp_auction = client
    .execute_op(PerpDeployAuctionStatus)
    .expect("POST /info perpDeployAuctionStatus failed")
    .into_data()
    .into_inner();
  pace(PerpDeployAuctionStatus::WEIGHT);

  let _outcome_templates = client
    .execute_op(OutcomeTemplates)
    .expect("POST /info outcomeTemplates failed")
    .into_data()
    .into_inner();
  pace(OutcomeTemplates::WEIGHT);

  let outcome_meta = client
    .execute_op(OutcomeMeta)
    .expect("POST /info outcomeMeta failed")
    .into_data()
    .into_inner();
  let outcome_venue = outcome_meta
    .deployers_ref()
    .first()
    .map(|d| d.venue_ref().to_owned())
    .or_else(|| {
      outcome_meta
        .outcomes_ref()
        .iter()
        .find_map(|o| o.venue_ref().map(str::to_owned))
    })
    .unwrap_or_else(|| String::from("nonexistent"));
  let settled_outcome_id = outcome_meta
    .questions_ref()
    .iter()
    .flat_map(|q| q.settled_named_outcomes_ref().iter().copied())
    .next()
    .or_else(|| outcome_meta.outcomes_ref().first().map(|o| o.outcome()))
    .unwrap_or(OutcomeId::new(0));
  for d in outcome_meta.deployers_ref() {
    let addr = *d.deployer();
    if !candidate_addrs.contains(&addr) {
      candidate_addrs.push(addr);
    }
  }
  pace(OutcomeMeta::WEIGHT);

  let all_mids = client
    .execute_op(AllMids)
    .expect("POST /info allMids failed")
    .into_data()
    .into_inner();
  assert!(!all_mids.is_empty(), "allMids is empty");
  pace(AllMids::WEIGHT);

  let bl_reserves = client
    .execute_op(AllBorrowLendReserveStates)
    .expect("POST /info allBorrowLendReserveStates failed")
    .into_data()
    .into_inner();
  let bl_token = bl_reserves
    .first()
    .map(|entry| entry.token())
    .unwrap_or(TokenIndex::new(0));
  pace(AllBorrowLendReserveStates::WEIGHT);

  // ── 2. Market, DEX, token, prediction, and borrow/lend parameterized reads ─
  let _meta_dex = client
    .execute_op(MetaWithDex::new(&dex_name))
    .expect("POST /info meta(dex) failed")
    .into_data()
    .into_inner();
  pace(MetaWithDex::WEIGHT);

  let _meta_ctxs_dex = client
    .execute_op(MetaAndAssetCtxsWithDex::new(&dex_name))
    .expect("POST /info metaAndAssetCtxs(dex) failed")
    .into_data()
    .into_inner();
  pace(MetaAndAssetCtxsWithDex::WEIGHT);

  let _dex_status = client
    .execute_op(PerpDexStatus::new(&dex_name))
    .expect("POST /info perpDexStatus failed")
    .into_data()
    .into_inner();
  pace(PerpDexStatus::WEIGHT);

  let _dex_limits = client
    .execute_op(PerpDexLimits::new(&dex_name))
    .expect("POST /info perpDexLimits failed")
    .into_data()
    .into_inner();
  pace(PerpDexLimits::WEIGHT);

  let _perp_ann = client
    .execute_op(PerpAnnotation::new(&annotated_coin))
    .expect("POST /info perpAnnotation failed")
    .into_data()
    .into_inner();
  pace(PerpAnnotation::WEIGHT);

  let _oi_cap_dex = client
    .execute_op(PerpsAtOpenInterestCapWithDex::new(&dex_name))
    .expect("POST /info perpsAtOpenInterestCap(dex) failed")
    .into_data()
    .into_inner();
  pace(PerpsAtOpenInterestCapWithDex::WEIGHT);

  let _mids_dex = client
    .execute_op(AllMidsWithDex::new(&dex_name))
    .expect("POST /info allMids(dex) failed")
    .into_data()
    .into_inner();
  pace(AllMidsWithDex::WEIGHT);

  let now = Timestamp::now();
  let start_24h = now - SignedDuration::from_hours(24);

  let funding_hist = client
    .execute_op(FundingHistory::new(&active_perp_coin, start_24h..=now))
    .expect("POST /info fundingHistory failed")
    .into_data()
    .into_inner();
  pace_with_items(FundingHistory::WEIGHT, funding_hist.len(), 20);

  let _book = client
    .execute_op(L2Book::new(&active_perp_coin))
    .expect("POST /info l2Book failed")
    .into_data()
    .into_inner();
  pace(L2Book::WEIGHT);

  let candles = client
    .execute_op(CandleSnapshot::new(
      &active_perp_coin,
      CandleInterval::OneHour,
      start_24h..=now,
    ))
    .expect("POST /info candleSnapshot failed")
    .into_data()
    .into_inner();
  pace_with_items(CandleSnapshot::WEIGHT, candles.len(), 60);

  let _settled = client
    .execute_op(SettledOutcome::new(settled_outcome_id))
    .expect("POST /info settledOutcome failed")
    .into_data()
    .into_inner();
  pace(SettledOutcome::WEIGHT);

  let _outcome_limits = client
    .execute_op(OutcomeDeployerLimits::new(&outcome_venue))
    .expect("POST /info outcomeDeployerLimits failed")
    .into_data()
    .into_inner();
  pace(OutcomeDeployerLimits::WEIGHT);

  let token_details = client
    .execute_op(TokenDetails::new(spot_token_id))
    .expect("POST /info tokenDetails failed")
    .into_data()
    .into_inner();
  assert!(
    token_details.is_some(),
    "tokenDetails returned null for a live spotMeta token"
  );
  pace(TokenDetails::WEIGHT);

  let _bl_reserve = client
    .execute_op(BorrowLendReserveState::new(bl_token))
    .expect("POST /info borrowLendReserveState failed")
    .into_data()
    .into_inner();
  pace(BorrowLendReserveState::WEIGHT);

  // ── 3. Explorer RPC reads (/explorer) ─────────────────────────────────────
  if candidate_addrs.is_empty() {
    candidate_addrs.push(Address::ZERO);
  }
  let user_addr = candidate_addrs[0];
  let builder_addr = candidate_addrs.get(1).copied().unwrap_or(user_addr);

  tier0_explorer_reads(&client, &candidate_addrs);

  // ── 4. Public user-parameterized /info reads (no auth / no account needed) ─
  let _ch_state = client
    .execute_op(ClearinghouseState::new(user_addr))
    .expect("POST /info clearinghouseState failed")
    .into_data()
    .into_inner();
  pace(ClearinghouseState::WEIGHT);

  let _spot_deploy = client
    .execute_op(SpotDeployState::new(user_addr))
    .expect("POST /info spotDeployState failed")
    .into_data()
    .into_inner();
  pace(SpotDeployState::WEIGHT);

  let _spot_ch = client
    .execute_op(SpotClearinghouseState::new(user_addr))
    .expect("POST /info spotClearinghouseState failed")
    .into_data()
    .into_inner();
  pace(SpotClearinghouseState::WEIGHT);

  let _is_vip = client
    .execute_op(IsVip::new(user_addr))
    .expect("POST /info isVip failed")
    .into_data()
    .into_inner();
  pace(IsVip::WEIGHT);

  let open_orders = client
    .execute_op(OpenOrders::new(user_addr))
    .expect("POST /info openOrders failed")
    .into_data()
    .into_inner();
  pace(OpenOrders::WEIGHT);

  let _fe_open = client
    .execute_op(FrontendOpenOrders::new(user_addr))
    .expect("POST /info frontendOpenOrders failed")
    .into_data()
    .into_inner();
  pace(FrontendOpenOrders::WEIGHT);

  let hist_orders = client
    .execute_op(HistoricalOrders::new(user_addr))
    .expect("POST /info historicalOrders failed")
    .into_data()
    .into_inner();
  let lookup_oid = hist_orders
    .first()
    .map(|o| o.order().oid())
    .or_else(|| open_orders.first().map(|o| o.oid()))
    .unwrap_or(OrderId::new(1));
  pace_with_items(HistoricalOrders::WEIGHT, hist_orders.len(), 20);

  let _order_status = client
    .execute_op(OrderStatus::by_oid(user_addr, lookup_oid))
    .expect("POST /info orderStatus failed")
    .into_data()
    .into_inner();
  pace(OrderStatus::WEIGHT);

  let user_fills = client
    .execute_op(UserFills::new(user_addr))
    .expect("POST /info userFills failed")
    .into_data()
    .into_inner();
  pace_with_items(UserFills::WEIGHT, user_fills.len(), 20);

  let user_fills_time = client
    .execute_op(UserFillsByTime::new(user_addr, start_24h..=now))
    .expect("POST /info userFillsByTime failed")
    .into_data()
    .into_inner();
  pace_with_items(UserFillsByTime::WEIGHT, user_fills_time.len(), 20);

  let twap_fills = client
    .execute_op(UserTwapSliceFills::new(user_addr))
    .expect("POST /info userTwapSliceFills failed")
    .into_data()
    .into_inner();
  pace_with_items(UserTwapSliceFills::WEIGHT, twap_fills.len(), 20);

  let user_funding = client
    .execute_op(UserFunding::new(user_addr, start_24h..=now))
    .expect("POST /info userFunding failed")
    .into_data()
    .into_inner();
  pace_with_items(UserFunding::WEIGHT, user_funding.len(), 20);

  let non_funding = client
    .execute_op(UserNonFundingLedgerUpdates::new(user_addr, start_24h..=now))
    .expect("POST /info userNonFundingLedgerUpdates failed")
    .into_data()
    .into_inner();
  pace_with_items(UserNonFundingLedgerUpdates::WEIGHT, non_funding.len(), 20);

  let _active_asset = client
    .execute_op(ActiveAssetData::new(user_addr, &active_perp_coin))
    .expect("POST /info activeAssetData failed")
    .into_data()
    .into_inner();
  pace(ActiveAssetData::WEIGHT);

  let _user_rl = client
    .execute_op(UserRateLimit::new(user_addr))
    .expect("POST /info userRateLimit failed")
    .into_data()
    .into_inner();
  pace(UserRateLimit::WEIGHT);

  let _user_role = client
    .execute_op(UserRole::new(user_addr))
    .expect("POST /info userRole failed")
    .into_data()
    .into_inner();
  pace(UserRole::WEIGHT);

  let _user_fees = client
    .execute_op(UserFees::new(user_addr))
    .expect("POST /info userFees failed under strict-serde")
    .into_data()
    .into_inner();
  pace(UserFees::WEIGHT);

  let _user_abs = client
    .execute_op(UserAbstraction::new(user_addr))
    .expect("POST /info userAbstraction failed")
    .into_data()
    .into_inner();
  pace(UserAbstraction::WEIGHT);

  // Hyperliquid retired the legacy `userDexAbstraction` info request on both Mainnet and Testnet
  // in favor of `userAbstraction`; both servers currently answer:
  // `HTTP 422 Unprocessable Entity` with body `Failed to deserialize the JSON body into the target type`.
  match client.execute_op(UserDexAbstraction::new(user_addr)) {
    Ok(resp) => {
      let _ = resp.into_data().into_inner();
    }
    Err(err) if is_removed_info_endpoint_422(&err) => {
      eprintln!(
        "note: POST /info userDexAbstraction refused on {network} with HTTP 422: \
         Failed to deserialize the JSON body into the target type"
      );
    }
    Err(err) => panic!("POST /info userDexAbstraction failed unexpectedly: {err:?}"),
  }
  pace(UserDexAbstraction::WEIGHT);

  let _star_state = client
    .execute_op(UserStarState::new(user_addr))
    .expect("POST /info userStarState failed")
    .into_data()
    .into_inner();
  pace(UserStarState::WEIGHT);

  let _max_builder_fee = client
    .execute_op(MaxBuilderFee::new(user_addr, builder_addr))
    .expect("POST /info maxBuilderFee failed")
    .into_data()
    .into_inner();
  pace(MaxBuilderFee::WEIGHT);

  let _approved_builders = client
    .execute_op(ApprovedBuilders::new(user_addr))
    .expect("POST /info approvedBuilders failed")
    .into_data()
    .into_inner();
  pace(ApprovedBuilders::WEIGHT);

  let _sub_accounts = client
    .execute_op(SubAccounts::new(user_addr))
    .expect("POST /info subAccounts failed")
    .into_data()
    .into_inner();
  pace(SubAccounts::WEIGHT);

  let _referral = client
    .execute_op(Referral::new(user_addr))
    .expect("POST /info referral failed")
    .into_data()
    .into_inner();
  pace(Referral::WEIGHT);

  let portfolio = client
    .execute_op(Portfolio::new(user_addr))
    .expect("POST /info portfolio failed")
    .into_data()
    .into_inner();
  assert!(!portfolio.is_empty(), "portfolio returned no periods");
  pace(Portfolio::WEIGHT);

  let vault_equities = client
    .execute_op(UserVaultEquities::new(user_addr))
    .expect("POST /info userVaultEquities failed")
    .into_data()
    .into_inner();
  let vault_addr = vault_equities
    .first()
    .map(|v| *v.vault_address())
    .unwrap_or(user_addr);
  pace(UserVaultEquities::WEIGHT);

  let _vault_details = client
    .execute_op(VaultDetails::new(vault_addr))
    .expect("POST /info vaultDetails failed")
    .into_data()
    .into_inner();
  pace(VaultDetails::WEIGHT);

  let _delegations = client
    .execute_op(Delegations::new(user_addr))
    .expect("POST /info delegations failed")
    .into_data()
    .into_inner();
  pace(Delegations::WEIGHT);

  let _del_summary = client
    .execute_op(DelegatorSummary::new(user_addr))
    .expect("POST /info delegatorSummary failed")
    .into_data()
    .into_inner();
  pace(DelegatorSummary::WEIGHT);

  let del_history = client
    .execute_op(DelegatorHistory::new(user_addr))
    .expect("POST /info delegatorHistory failed")
    .into_data()
    .into_inner();
  pace_with_items(DelegatorHistory::WEIGHT, del_history.len(), 20);

  let del_rewards = client
    .execute_op(DelegatorRewards::new(user_addr))
    .expect("POST /info delegatorRewards failed")
    .into_data()
    .into_inner();
  pace_with_items(DelegatorRewards::WEIGHT, del_rewards.len(), 20);

  let _bl_user = client
    .execute_op(BorrowLendUserState::new(user_addr))
    .expect("POST /info borrowLendUserState failed")
    .into_data()
    .into_inner();
}

#[cfg(feature = "reqwest")]
#[tokio::test]
#[ignore = "hits live Hyperliquid REST API via reqwest; run via live-public.yml"]
async fn tier0_public_rest_strict_serde_async() {
  let network = target_network();
  let opts = ClientOptions::for_network(network)
    .with_connect_timeout(Duration::from_secs(10))
    .with_timeout(Duration::from_secs(20));
  let client =
    AsyncClient::from_options(opts).expect("official Hyperliquid async client options are valid");

  let meta = client
    .execute_op(Meta)
    .await
    .expect("async POST /info meta failed")
    .into_data()
    .into_inner();
  assert!(!meta.universe().is_empty(), "async meta universe is empty");
  tokio::time::sleep(Duration::from_millis(
    u64::from(Meta::WEIGHT).saturating_mul(PACE_MS_PER_WEIGHT),
  ))
  .await;

  let mids = client
    .execute_op(AllMids)
    .await
    .expect("async POST /info allMids failed")
    .into_data()
    .into_inner();
  assert!(!mids.is_empty(), "async allMids is empty");
  tokio::time::sleep(Duration::from_millis(
    u64::from(AllMids::WEIGHT).saturating_mul(PACE_MS_PER_WEIGHT),
  ))
  .await;

  let _fees = client
    .execute_op(UserFees::new(Address::ZERO))
    .await
    .expect("async POST /info userFees failed under strict-serde")
    .into_data()
    .into_inner();
}

#[test]
#[ignore = "hits live Hyperliquid WebSocket API via tungstenite; run via live-public.yml"]
fn tier0_public_ws_sync_strict_serde() {
  let network = target_network();
  let http = live_http_client(network);
  let active_coin = pick_active_perp_coin(&http);
  let coin: MarketIdentifier = active_coin
    .parse::<PerpsMarketIdentifier>()
    .expect("live perp symbol parses as PerpsMarketIdentifier")
    .into();

  let ws_opts = WsOptions::for_network(network)
    .with_connect_timeout(Duration::from_secs(10))
    .with_read_timeout(Duration::from_secs(5));
  let mut ws =
    WsClient::<TungsteniteConnector>::connect_options(&ws_opts).expect("sync WS connect failed");

  let bbo_sub = Subscription::bbo(coin.clone());
  let l2_book_sub = Subscription::l2_book(coin.clone());
  let mids_sub = Subscription::all_mids();
  let l2_sub = Subscription::l2(coin);
  assert!(ws.subscribe(bbo_sub.clone()).expect("subscribe bbo"));
  assert!(ws.subscribe(l2_book_sub).expect("subscribe l2Book"));
  assert!(ws.subscribe(mids_sub).expect("subscribe allMids"));
  assert!(
    ws.subscribe(Subscription::FastAssetCtxs)
      .expect("subscribe fastAssetCtxs")
  );
  assert!(ws.subscribe(l2_sub).expect("subscribe l2"));

  // Exercise /info over WebSocket post alongside live streaming feeds.
  let posted_mids = ws.execute_op(&AllMids).expect("WS post allMids failed");
  assert!(!posted_mids.is_empty(), "WS post allMids returned empty");

  let mut confirmed: BTreeSet<&'static str> = BTreeSet::new();
  let mut saw_l2_book_msg = false;
  let mut saw_fast_msg = false;
  let mut saw_l2_snap = false;
  #[cfg(feature = "deflate")]
  let mut l2_book_state: Option<hypercurl::ws::L2BookState> = None;

  let deadline = Instant::now() + Duration::from_secs(25);
  while Instant::now() < deadline
    && (confirmed.len() < 5 || !saw_l2_book_msg || !saw_fast_msg || !saw_l2_snap)
  {
    match ws
      .next_event()
      .expect("sync WS decode failed under strict-serde")
    {
      WsEvent::Subscribed(sub) => {
        confirmed.insert(sub.subscription_type());
      }
      WsEvent::ServerError(err) => {
        panic!("unexpected sync WS server error during public subscribe: {err}");
      }
      WsEvent::Message(WsMessage::L2Book(_)) => {
        saw_l2_book_msg = true;
      }
      WsEvent::Message(WsMessage::FastAssetCtxs(encoded)) => {
        #[cfg(feature = "deflate")]
        {
          let fast = hypercurl::ws::decode_fast_asset_ctxs(&encoded)
            .expect("decode fastAssetCtxs failed under strict-serde");
          assert!(!fast.is_empty(), "decoded fastAssetCtxs is empty");
        }
        #[cfg(not(feature = "deflate"))]
        assert!(!encoded.is_empty(), "empty fastAssetCtxs payload");
        saw_fast_msg = true;
      }
      WsEvent::Message(WsMessage::L2(payload)) => {
        #[cfg(feature = "deflate")]
        match hypercurl::ws::decode_l2(payload).expect("decode l2 failed under strict-serde") {
          hypercurl::ws::DecodedWsL2::Snapshot(snap) => {
            l2_book_state = Some(hypercurl::ws::L2BookState::from_snapshot(&snap));
            saw_l2_snap = true;
          }
          hypercurl::ws::DecodedWsL2::Diff(diff) => {
            if let Some(book) = l2_book_state.as_mut() {
              book.apply_diff(&diff).expect("apply l2 diff failed");
            }
          }
        }
        #[cfg(not(feature = "deflate"))]
        {
          saw_l2_snap |= payload.is_snapshot();
        }
      }
      _ => {}
    }
  }

  for expected in ["bbo", "l2Book", "allMids", "fastAssetCtxs", "l2"] {
    assert!(
      confirmed.contains(expected),
      "missing sync WS subscriptionResponse for `{expected}`; confirmed={confirmed:?}"
    );
  }
  assert!(saw_l2_book_msg, "did not receive live l2Book snapshot");
  assert!(saw_fast_msg, "did not receive live fastAssetCtxs frame");
  assert!(saw_l2_snap, "did not receive live l2 snapshot");

  // Verify unsubscribe acknowledgement round-trip.
  assert!(ws.unsubscribe(&bbo_sub).expect("unsubscribe bbo"));
  let unsub_deadline = Instant::now() + Duration::from_secs(10);
  let mut saw_unsub = false;
  while Instant::now() < unsub_deadline && !saw_unsub {
    match ws
      .next_event()
      .expect("sync WS decode failed awaiting unsubscribe ack")
    {
      WsEvent::Unsubscribed(sub) if sub == bbo_sub => {
        saw_unsub = true;
      }
      WsEvent::ServerError(err) => {
        panic!("unexpected sync WS server error during unsubscribe: {err}");
      }
      _ => {}
    }
  }
  assert!(saw_unsub, "did not receive WS unsubscribe acknowledgement");

  ws.close().expect("sync WS close failed");
}

#[cfg(feature = "tokio-tungstenite")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "hits live Hyperliquid WebSocket API via tokio-tungstenite; run via live-public.yml"]
async fn tier0_public_ws_async_strict_serde() {
  let network = target_network();
  let http = live_http_client(network);
  let active_coin = pick_active_perp_coin(&http);
  let coin: MarketIdentifier = active_coin
    .parse::<PerpsMarketIdentifier>()
    .expect("live perp symbol parses as PerpsMarketIdentifier")
    .into();

  let ws_opts = WsOptions::for_network(network).with_connect_timeout(Duration::from_secs(10));
  let ws = WsAsyncClient::connect_options(&ws_opts)
    .await
    .expect("async WS connect failed");
  let (handle, mut events) = ws.split();

  let l2_book_sub = Subscription::l2_book(coin);
  assert!(
    handle
      .subscribe(l2_book_sub.clone())
      .await
      .expect("async subscribe l2Book")
  );
  let posted_mids = handle
    .execute_op(&AllMids)
    .await
    .expect("async WS post allMids failed");
  assert!(
    !posted_mids.is_empty(),
    "async WS post allMids returned empty"
  );

  let mut saw_sub = false;
  let mut saw_book = false;
  let deadline = Instant::now() + Duration::from_secs(20);
  while Instant::now() < deadline && (!saw_sub || !saw_book) {
    match tokio::time::timeout(Duration::from_secs(5), events.recv()).await {
      Ok(Some(WsEvent::Subscribed(sub))) if sub == l2_book_sub => saw_sub = true,
      Ok(Some(WsEvent::Message(WsMessage::L2Book(_)))) => saw_book = true,
      Ok(Some(WsEvent::ServerError(err))) => {
        panic!("unexpected async WS server error: {err}");
      }
      Ok(Some(_)) => {}
      Ok(None) => panic!("async WS event stream closed unexpectedly"),
      Err(_) => {}
    }
  }
  assert!(saw_sub, "missing async WS subscriptionResponse for l2Book");
  assert!(saw_book, "did not receive async live l2Book snapshot");

  assert!(
    handle
      .unsubscribe(&l2_book_sub)
      .await
      .expect("async unsubscribe l2Book")
  );
  let unsub_deadline = Instant::now() + Duration::from_secs(10);
  let mut saw_unsub = false;
  while Instant::now() < unsub_deadline && !saw_unsub {
    match tokio::time::timeout(Duration::from_secs(5), events.recv()).await {
      Ok(Some(WsEvent::Unsubscribed(sub))) if sub == l2_book_sub => saw_unsub = true,
      Ok(Some(WsEvent::ServerError(err))) => {
        panic!("unexpected async WS server error during unsubscribe: {err}");
      }
      Ok(Some(_)) => {}
      Ok(None) => panic!("async WS event stream closed while awaiting unsubscribe ack"),
      Err(_) => {}
    }
  }
  assert!(
    saw_unsub,
    "did not receive async WS unsubscribe acknowledgement"
  );

  handle.close().await;
}
