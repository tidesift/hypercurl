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
  http::{Client, ClientError, ClientOptions, EncodedBody, HttpOperation, Network, Url},
  info::{
    CandleInterval, MarketIdentifier, OrderId, perps::PerpsMarketIdentifier, prediction::OutcomeId,
    spot::TokenIndex,
  },
  proto::{
    DecodeError,
    http::{
      RawExplorerOp, RawInfoOp,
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

fn record_failure(failures: &mut Vec<String>, label: &str, err: impl core::fmt::Display) {
  let msg = format!("{label}: {err}");
  eprintln!("FAIL {msg}");
  failures.push(msg);
}

fn run_op<Op: HttpOperation>(
  client: &Client<(), Url>,
  op: Op,
  label: &str,
  failures: &mut Vec<String>,
) -> Option<Op::Output> {
  match client.execute_op(op) {
    Ok(resp) => Some(resp.into_data().into_inner()),
    Err(err) => {
      record_failure(failures, label, err);
      None
    }
  }
}

/// Exercises all 3 `/explorer` RPC operations (`UserDetails`, `BlockDetails`, `TxDetails`) using
/// addresses discovered from live `/info` answers.
fn tier0_explorer_reads(
  client: &Client<(), Url>,
  candidate_addrs: &[Address],
  failures: &mut Vec<String>,
) {
  let mut discovered_block: Option<BlockHeight> = None;
  let mut discovered_tx: Option<B256> = None;

  for &addr in candidate_addrs.iter().take(3) {
    let user_details = run_op(
      client,
      UserDetails::<ActionTag>::new(addr),
      "POST /explorer userDetails",
      failures,
    );
    pace(EXPLORER_WEIGHT);

    if let Some(Some(details)) = user_details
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
        if block.height() != block_height {
          record_failure(
            failures,
            "POST /explorer blockDetails",
            format!("expected height {block_height}, got {}", block.height()),
          );
        }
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
    Err(err) => record_failure(
      failures,
      &format!("POST /explorer blockDetails({block_height})"),
      err,
    ),
  }
  pace(EXPLORER_WEIGHT);

  let tx_hash = discovered_tx.unwrap_or(B256::ZERO);
  match client.execute_op(TxDetails::<ActionTag>::new(tx_hash)) {
    Ok(resp) => {
      if let Some(tx) = resp.into_data().into_inner()
        && tx.hash() != &tx_hash
      {
        record_failure(
          failures,
          "POST /explorer txDetails",
          format!("expected hash {tx_hash:#x}, got {:#x}", tx.hash()),
        );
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
    Err(err) => record_failure(
      failures,
      &format!("POST /explorer txDetails({tx_hash:#x})"),
      err,
    ),
  }
  pace(EXPLORER_WEIGHT);

  // Raw pre-encoded `/explorer` escape hatch (`RawExplorerOp`).
  let raw_explorer_body = format!(r#"{{"type":"blockDetails","height":{block_height}}}"#);
  match client.execute_op(RawExplorerOp::new(EncodedBody::from_string(
    raw_explorer_body,
  ))) {
    Ok(resp) => {
      let bytes = resp.into_data().into_inner();
      if bytes.is_empty() {
        record_failure(
          failures,
          "POST /explorer RawExplorerOp(blockDetails)",
          "returned empty response body",
        );
      }
    }
    Err(err)
      if discovered_block.is_none()
        && err
          .as_decode()
          .is_some_and(|failed| matches!(failed.error(), DecodeError::Explorer(_))) =>
    {
      eprintln!("note: explorer fallback RawExplorerOp(blockDetails) returned explorer error");
    }
    Err(err) => record_failure(
      failures,
      &format!("POST /explorer RawExplorerOp(blockDetails:{block_height})"),
      err,
    ),
  }
  pace(EXPLORER_WEIGHT);
}

#[test]
#[ignore = "hits live Hyperliquid REST and Explorer APIs; run via live-public.yml"]
fn tier0_public_rest_strict_serde() {
  let network = target_network();
  let client = live_http_client(network);
  let mut failures: Vec<String> = Vec::new();

  // ── 1. Zero-parameter public /info operations ─────────────────────────────
  let active_perp_coin: Option<String> = run_op(&client, Meta, "POST /info meta", &mut failures)
    .and_then(|meta| {
      if meta.universe().is_empty() {
        record_failure(&mut failures, "POST /info meta", "universe is empty");
        return None;
      }
      meta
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
        .map(|asset| asset.name_ref().to_owned())
    });
  pace(Meta::WEIGHT);

  if let Some(all_perp_metas) = run_op(
    &client,
    AllPerpMetas,
    "POST /info allPerpMetas",
    &mut failures,
  ) && all_perp_metas.is_empty()
  {
    record_failure(
      &mut failures,
      "POST /info allPerpMetas",
      "returned empty list",
    );
  }
  pace(AllPerpMetas::WEIGHT);

  if let Some(meta_ctxs) = run_op(
    &client,
    MetaAndAssetCtxs,
    "POST /info metaAndAssetCtxs",
    &mut failures,
  ) && meta_ctxs.meta().universe().is_empty()
  {
    record_failure(
      &mut failures,
      "POST /info metaAndAssetCtxs",
      "universe is empty",
    );
  }
  pace(MetaAndAssetCtxs::WEIGHT);

  let mut candidate_addrs: Vec<Address> = Vec::new();
  let dex_name = run_op(&client, PerpDexs, "POST /info perpDexs", &mut failures)
    .map(|perp_dexs| {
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
      perp_dexs
        .first()
        .map(|dex| dex.name_ref().to_owned())
        .unwrap_or_default()
    })
    .unwrap_or_default();
  pace(PerpDexs::WEIGHT);

  let annotated_coin = run_op(
    &client,
    PerpCategories,
    "POST /info perpCategories",
    &mut failures,
  )
  .and_then(|cats| cats.first().map(|entry| entry.coin().as_str().to_owned()))
  .or_else(|| active_perp_coin.clone());
  pace(PerpCategories::WEIGHT);

  let _ = run_op(
    &client,
    PerpConciseAnnotations,
    "POST /info perpConciseAnnotations",
    &mut failures,
  );
  pace(PerpConciseAnnotations::WEIGHT);

  if let Some(predicted) = run_op(
    &client,
    PredictedFundings,
    "POST /info predictedFundings",
    &mut failures,
  ) && predicted.is_empty()
  {
    record_failure(
      &mut failures,
      "POST /info predictedFundings",
      "returned empty list",
    );
  }
  pace(PredictedFundings::WEIGHT);

  let _ = run_op(
    &client,
    PerpsAtOpenInterestCap,
    "POST /info perpsAtOpenInterestCap",
    &mut failures,
  );
  pace(PerpsAtOpenInterestCap::WEIGHT);

  let spot_token_id =
    run_op(&client, SpotMeta, "POST /info spotMeta", &mut failures).and_then(|spot_meta| {
      if spot_meta.tokens_ref().is_empty() {
        record_failure(&mut failures, "POST /info spotMeta", "tokens list is empty");
        None
      } else {
        Some(spot_meta.tokens_ref()[0].token_id())
      }
    });
  pace(SpotMeta::WEIGHT);

  if let Some(spot_ctxs) = run_op(
    &client,
    SpotMetaAndAssetCtxs,
    "POST /info spotMetaAndAssetCtxs",
    &mut failures,
  ) && spot_ctxs.meta().tokens_ref().is_empty()
  {
    record_failure(
      &mut failures,
      "POST /info spotMetaAndAssetCtxs",
      "tokens list is empty",
    );
  }
  pace(SpotMetaAndAssetCtxs::WEIGHT);

  let _ = run_op(
    &client,
    SpotPairDeployAuctionStatus,
    "POST /info spotPairDeployAuctionStatus",
    &mut failures,
  );
  pace(SpotPairDeployAuctionStatus::WEIGHT);

  let _ = run_op(
    &client,
    PerpDeployAuctionStatus,
    "POST /info perpDeployAuctionStatus",
    &mut failures,
  );
  pace(PerpDeployAuctionStatus::WEIGHT);

  let _ = run_op(
    &client,
    OutcomeTemplates,
    "POST /info outcomeTemplates",
    &mut failures,
  );
  pace(OutcomeTemplates::WEIGHT);

  let (outcome_venue, settled_outcome_id) = run_op(
    &client,
    OutcomeMeta,
    "POST /info outcomeMeta",
    &mut failures,
  )
  .map(|outcome_meta| {
    let venue = outcome_meta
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
    let outcome_id = outcome_meta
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
    (venue, outcome_id)
  })
  .unwrap_or_else(|| (String::from("nonexistent"), OutcomeId::new(0)));
  pace(OutcomeMeta::WEIGHT);

  if let Some(all_mids) = run_op(&client, AllMids, "POST /info allMids", &mut failures)
    && all_mids.is_empty()
  {
    record_failure(&mut failures, "POST /info allMids", "returned empty map");
  }
  pace(AllMids::WEIGHT);

  let bl_token = run_op(
    &client,
    AllBorrowLendReserveStates,
    "POST /info allBorrowLendReserveStates",
    &mut failures,
  )
  .and_then(|reserves| reserves.first().map(|entry| entry.token()))
  .unwrap_or(TokenIndex::new(0));
  pace(AllBorrowLendReserveStates::WEIGHT);

  // ── 2. Market, DEX, token, prediction, and borrow/lend parameterized reads ─
  let _ = run_op(
    &client,
    MetaWithDex::new(&dex_name),
    "POST /info meta(dex)",
    &mut failures,
  );
  pace(MetaWithDex::WEIGHT);

  let _ = run_op(
    &client,
    MetaAndAssetCtxsWithDex::new(&dex_name),
    "POST /info metaAndAssetCtxs(dex)",
    &mut failures,
  );
  pace(MetaAndAssetCtxsWithDex::WEIGHT);

  let _ = run_op(
    &client,
    PerpDexStatus::new(&dex_name),
    "POST /info perpDexStatus",
    &mut failures,
  );
  pace(PerpDexStatus::WEIGHT);

  let _ = run_op(
    &client,
    PerpDexLimits::new(&dex_name),
    "POST /info perpDexLimits",
    &mut failures,
  );
  pace(PerpDexLimits::WEIGHT);

  if let Some(ref coin) = annotated_coin {
    let _ = run_op(
      &client,
      PerpAnnotation::new(coin),
      "POST /info perpAnnotation",
      &mut failures,
    );
    pace(PerpAnnotation::WEIGHT);
  } else {
    record_failure(
      &mut failures,
      "POST /info perpAnnotation",
      "skipped because neither perpCategories nor meta returned a coin",
    );
  }

  let _ = run_op(
    &client,
    PerpsAtOpenInterestCapWithDex::new(&dex_name),
    "POST /info perpsAtOpenInterestCap(dex)",
    &mut failures,
  );
  pace(PerpsAtOpenInterestCapWithDex::WEIGHT);

  let _ = run_op(
    &client,
    AllMidsWithDex::new(&dex_name),
    "POST /info allMids(dex)",
    &mut failures,
  );
  pace(AllMidsWithDex::WEIGHT);

  let now = Timestamp::now();
  let start_24h = now - SignedDuration::from_hours(24);

  if let Some(ref coin) = active_perp_coin {
    let funding_hist = run_op(
      &client,
      FundingHistory::new(coin, start_24h..=now),
      "POST /info fundingHistory",
      &mut failures,
    );
    pace_with_items(
      FundingHistory::WEIGHT,
      funding_hist.as_ref().map_or(0, Vec::len),
      20,
    );

    let _ = run_op(
      &client,
      L2Book::new(coin),
      "POST /info l2Book",
      &mut failures,
    );
    pace(L2Book::WEIGHT);

    let candles = run_op(
      &client,
      CandleSnapshot::new(coin, CandleInterval::OneHour, start_24h..=now),
      "POST /info candleSnapshot",
      &mut failures,
    );
    pace_with_items(
      CandleSnapshot::WEIGHT,
      candles.as_ref().map_or(0, Vec::len),
      60,
    );
  } else {
    record_failure(
      &mut failures,
      "POST /info fundingHistory/l2Book/candleSnapshot",
      "skipped because meta did not return an active perp coin",
    );
  }

  let _ = run_op(
    &client,
    SettledOutcome::new(settled_outcome_id),
    "POST /info settledOutcome",
    &mut failures,
  );
  pace(SettledOutcome::WEIGHT);

  let _ = run_op(
    &client,
    OutcomeDeployerLimits::new(&outcome_venue),
    "POST /info outcomeDeployerLimits",
    &mut failures,
  );
  pace(OutcomeDeployerLimits::WEIGHT);

  if let Some(token_id) = spot_token_id {
    if let Some(token_details) = run_op(
      &client,
      TokenDetails::new(token_id),
      "POST /info tokenDetails",
      &mut failures,
    ) && token_details.is_none()
    {
      record_failure(
        &mut failures,
        "POST /info tokenDetails",
        "returned null for a live spotMeta token",
      );
    }
    pace(TokenDetails::WEIGHT);
  } else {
    record_failure(
      &mut failures,
      "POST /info tokenDetails",
      "skipped because spotMeta did not return a token",
    );
  }

  let _ = run_op(
    &client,
    BorrowLendReserveState::new(bl_token),
    "POST /info borrowLendReserveState",
    &mut failures,
  );
  pace(BorrowLendReserveState::WEIGHT);

  // ── 3. Explorer RPC reads (/explorer) ─────────────────────────────────────
  if candidate_addrs.is_empty() {
    candidate_addrs.push(Address::ZERO);
  }
  let user_addr = candidate_addrs[0];
  let builder_addr = candidate_addrs.get(1).copied().unwrap_or(user_addr);

  tier0_explorer_reads(&client, &candidate_addrs, &mut failures);

  // ── 4. Public user-parameterized /info reads (no auth / no account needed) ─
  let _ = run_op(
    &client,
    ClearinghouseState::new(user_addr),
    "POST /info clearinghouseState",
    &mut failures,
  );
  pace(ClearinghouseState::WEIGHT);

  let _ = run_op(
    &client,
    SpotDeployState::new(user_addr),
    "POST /info spotDeployState",
    &mut failures,
  );
  pace(SpotDeployState::WEIGHT);

  let _ = run_op(
    &client,
    SpotClearinghouseState::new(user_addr),
    "POST /info spotClearinghouseState",
    &mut failures,
  );
  pace(SpotClearinghouseState::WEIGHT);

  let _ = run_op(
    &client,
    IsVip::new(user_addr),
    "POST /info isVip",
    &mut failures,
  );
  pace(IsVip::WEIGHT);

  let open_orders = run_op(
    &client,
    OpenOrders::new(user_addr),
    "POST /info openOrders",
    &mut failures,
  );
  pace(OpenOrders::WEIGHT);

  let _ = run_op(
    &client,
    FrontendOpenOrders::new(user_addr),
    "POST /info frontendOpenOrders",
    &mut failures,
  );
  pace(FrontendOpenOrders::WEIGHT);

  let hist_orders = run_op(
    &client,
    HistoricalOrders::new(user_addr),
    "POST /info historicalOrders",
    &mut failures,
  );
  let lookup_oid = hist_orders
    .as_ref()
    .and_then(|orders| orders.first().map(|o| o.order().oid()))
    .or_else(|| {
      open_orders
        .as_ref()
        .and_then(|orders| orders.first().map(|o| o.oid()))
    })
    .unwrap_or(OrderId::new(1));
  pace_with_items(
    HistoricalOrders::WEIGHT,
    hist_orders.as_ref().map_or(0, Vec::len),
    20,
  );

  let _ = run_op(
    &client,
    OrderStatus::by_oid(user_addr, lookup_oid),
    "POST /info orderStatus",
    &mut failures,
  );
  pace(OrderStatus::WEIGHT);

  let user_fills = run_op(
    &client,
    UserFills::new(user_addr),
    "POST /info userFills",
    &mut failures,
  );
  pace_with_items(
    UserFills::WEIGHT,
    user_fills.as_ref().map_or(0, Vec::len),
    20,
  );

  let user_fills_time = run_op(
    &client,
    UserFillsByTime::new(user_addr, start_24h..=now),
    "POST /info userFillsByTime",
    &mut failures,
  );
  pace_with_items(
    UserFillsByTime::WEIGHT,
    user_fills_time.as_ref().map_or(0, Vec::len),
    20,
  );

  let twap_fills = run_op(
    &client,
    UserTwapSliceFills::new(user_addr),
    "POST /info userTwapSliceFills",
    &mut failures,
  );
  pace_with_items(
    UserTwapSliceFills::WEIGHT,
    twap_fills.as_ref().map_or(0, Vec::len),
    20,
  );

  let user_funding = run_op(
    &client,
    UserFunding::new(user_addr, start_24h..=now),
    "POST /info userFunding",
    &mut failures,
  );
  pace_with_items(
    UserFunding::WEIGHT,
    user_funding.as_ref().map_or(0, Vec::len),
    20,
  );

  let non_funding = run_op(
    &client,
    UserNonFundingLedgerUpdates::new(user_addr, start_24h..=now),
    "POST /info userNonFundingLedgerUpdates",
    &mut failures,
  );
  pace_with_items(
    UserNonFundingLedgerUpdates::WEIGHT,
    non_funding.as_ref().map_or(0, Vec::len),
    20,
  );

  if let Some(ref coin) = active_perp_coin {
    let _ = run_op(
      &client,
      ActiveAssetData::new(user_addr, coin),
      "POST /info activeAssetData",
      &mut failures,
    );
    pace(ActiveAssetData::WEIGHT);
  } else {
    record_failure(
      &mut failures,
      "POST /info activeAssetData",
      "skipped because meta did not return an active perp coin",
    );
  }

  let _ = run_op(
    &client,
    UserRateLimit::new(user_addr),
    "POST /info userRateLimit",
    &mut failures,
  );
  pace(UserRateLimit::WEIGHT);

  let _ = run_op(
    &client,
    UserRole::new(user_addr),
    "POST /info userRole",
    &mut failures,
  );
  pace(UserRole::WEIGHT);

  let _ = run_op(
    &client,
    UserFees::new(user_addr),
    "POST /info userFees",
    &mut failures,
  );
  pace(UserFees::WEIGHT);

  let _ = run_op(
    &client,
    UserAbstraction::new(user_addr),
    "POST /info userAbstraction",
    &mut failures,
  );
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
    Err(err) => record_failure(&mut failures, "POST /info userDexAbstraction", err),
  }
  pace(UserDexAbstraction::WEIGHT);

  let _ = run_op(
    &client,
    UserStarState::new(user_addr),
    "POST /info userStarState",
    &mut failures,
  );
  pace(UserStarState::WEIGHT);

  let _ = run_op(
    &client,
    MaxBuilderFee::new(user_addr, builder_addr),
    "POST /info maxBuilderFee",
    &mut failures,
  );
  pace(MaxBuilderFee::WEIGHT);

  let _ = run_op(
    &client,
    ApprovedBuilders::new(user_addr),
    "POST /info approvedBuilders",
    &mut failures,
  );
  pace(ApprovedBuilders::WEIGHT);

  let _ = run_op(
    &client,
    SubAccounts::new(user_addr),
    "POST /info subAccounts",
    &mut failures,
  );
  pace(SubAccounts::WEIGHT);

  let _ = run_op(
    &client,
    Referral::new(user_addr),
    "POST /info referral",
    &mut failures,
  );
  pace(Referral::WEIGHT);

  if let Some(portfolio) = run_op(
    &client,
    Portfolio::new(user_addr),
    "POST /info portfolio",
    &mut failures,
  ) && portfolio.is_empty()
  {
    record_failure(&mut failures, "POST /info portfolio", "returned no periods");
  }
  pace(Portfolio::WEIGHT);

  let vault_equities = run_op(
    &client,
    UserVaultEquities::new(user_addr),
    "POST /info userVaultEquities",
    &mut failures,
  );
  let vault_addr = vault_equities
    .as_ref()
    .and_then(|equities| equities.first().map(|v| *v.vault_address()))
    .unwrap_or(user_addr);
  pace(UserVaultEquities::WEIGHT);

  let _ = run_op(
    &client,
    VaultDetails::new(vault_addr),
    "POST /info vaultDetails",
    &mut failures,
  );
  pace(VaultDetails::WEIGHT);

  let _ = run_op(
    &client,
    Delegations::new(user_addr),
    "POST /info delegations",
    &mut failures,
  );
  pace(Delegations::WEIGHT);

  let _ = run_op(
    &client,
    DelegatorSummary::new(user_addr),
    "POST /info delegatorSummary",
    &mut failures,
  );
  pace(DelegatorSummary::WEIGHT);

  let del_history = run_op(
    &client,
    DelegatorHistory::new(user_addr),
    "POST /info delegatorHistory",
    &mut failures,
  );
  pace_with_items(
    DelegatorHistory::WEIGHT,
    del_history.as_ref().map_or(0, Vec::len),
    20,
  );

  let del_rewards = run_op(
    &client,
    DelegatorRewards::new(user_addr),
    "POST /info delegatorRewards",
    &mut failures,
  );
  pace_with_items(
    DelegatorRewards::WEIGHT,
    del_rewards.as_ref().map_or(0, Vec::len),
    20,
  );

  let _ = run_op(
    &client,
    BorrowLendUserState::new(user_addr),
    "POST /info borrowLendUserState",
    &mut failures,
  );
  pace(BorrowLendUserState::WEIGHT);

  // Raw pre-encoded `/info` escape hatch (`RawInfoOp`).
  if let Some(raw_mids) = run_op(
    &client,
    RawInfoOp::new(b"{\"type\":\"allMids\"}".as_slice()),
    "POST /info RawInfoOp(allMids)",
    &mut failures,
  ) && let Err(err) = serde_json::from_slice::<hypercurl::info::AllMids>(&raw_mids)
  {
    record_failure(&mut failures, "POST /info RawInfoOp(allMids) decode", err);
  }

  assert!(
    failures.is_empty(),
    "Tier 0 public REST/Explorer failures on {network} ({}):\n  - {}",
    failures.len(),
    failures.join("\n  - ")
  );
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
      WsEvent::Connected => {}
      WsEvent::Disconnected(reason) => {
        panic!("unexpected sync WS disconnect during public subscribe: {reason:?}");
      }
      WsEvent::Unreadable(unreadable) => {
        panic!(
          "sync WS unreadable frame under strict-serde: {} (raw={})",
          unreadable.error(),
          unreadable.text()
        );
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
          _ => {}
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
      WsEvent::Connected => {}
      WsEvent::Disconnected(reason) => {
        panic!("unexpected sync WS disconnect during unsubscribe: {reason:?}");
      }
      WsEvent::Unreadable(unreadable) => {
        panic!(
          "sync WS unreadable frame awaiting unsubscribe ack: {} (raw={})",
          unreadable.error(),
          unreadable.text()
        );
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
      Ok(Some(WsEvent::Connected)) => {}
      Ok(Some(WsEvent::Disconnected(reason))) => {
        panic!("unexpected async WS disconnect: {reason:?}");
      }
      Ok(Some(WsEvent::Unreadable(unreadable))) => {
        panic!(
          "async WS unreadable frame under strict-serde: {} (raw={})",
          unreadable.error(),
          unreadable.text()
        );
      }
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
      Ok(Some(WsEvent::Connected)) => {}
      Ok(Some(WsEvent::Disconnected(reason))) => {
        panic!("unexpected async WS disconnect during unsubscribe: {reason:?}");
      }
      Ok(Some(WsEvent::Unreadable(unreadable))) => {
        panic!(
          "async WS unreadable frame awaiting unsubscribe ack: {} (raw={})",
          unreadable.error(),
          unreadable.text()
        );
      }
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
