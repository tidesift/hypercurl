use core::{
  hash::{Hash, Hasher},
  ops::Deref,
};
use std::collections::hash_map::DefaultHasher;

use alloy_primitives::{Address, B128, B256};
use hypercurl_proto::{
  DecodeError, EndpointOptions, Endpoints, HttpStatusError, Network, RateLimitBudget,
  RateLimitConfig,
  http::{
    EncodedBody, RequestData, ResponseData, exchange::ExchangeOp, explorer as explorer_op,
    info as info_op,
  },
};
use hypercurl_types::{
  exchange::{ExchangeAction, ExchangeRequest, HyperliquidChain, NoopAction, Signature},
  explorer::{ActionTag, ExplorerRequest},
  info::{
    ActiveAssetDataRequest, CandleInterval, CandleSnapshotRequest, ClearinghouseStateRequest,
    FrontendOpenOrdersRequest, FundingHistoryRequest, InfoRequest, L2BookRequest,
    MaxBuilderFeeRequest, OpenOrdersRequest, OrderId, OrderLookupId, OrderStatusRequest, TimeRange,
    UserFillsByTimeRequest, UserFillsRequest, UserFundingRequest,
    UserNonFundingLedgerUpdatesRequest, VaultDetailsRequest, prediction::OutcomeId,
    spot::TokenIndex,
  },
};
use jiff::Timestamp;

fn hash_of<T: Hash>(value: &T) -> u64 {
  let mut hasher = DefaultHasher::new();
  value.hash(&mut hasher);
  hasher.finish()
}

fn clone_value<T: Clone>(value: &T) -> T {
  value.clone()
}

#[test]
fn non_serde_body_ops_endpoints_error_rate_limit_and_network() {
  // EncodedBody uncovered constructors & conversions
  let static_b = EncodedBody::from_static_bytes(b"{}");
  assert_eq!(static_b.as_ref(), b"{}");
  assert_eq!(static_b.deref(), b"{}");
  assert_eq!(static_b.len(), 2);
  assert!(!static_b.is_empty());

  let vec_b = EncodedBody::from_vec(b"[]".to_vec());
  assert_eq!(vec_b.into_vec(), b"[]");

  let from_vec = EncodedBody::from(b"123".to_vec());
  assert_eq!(from_vec.as_str().unwrap(), "123");

  let from_string = EncodedBody::from("abc".to_owned());
  assert_eq!(from_string.as_bytes(), b"abc");

  // RequestData & ResponseData From / as_inner_mut
  let mut req_data = RequestData::from(10u32);
  *req_data.as_inner_mut() = 20;
  assert_eq!(req_data.into_inner(), 20);
  let mut resp_data = ResponseData::from(30u32);
  *resp_data.as_inner_mut() = 40;
  assert_eq!(resp_data.into_inner(), 40);

  // All info ops: as_request() and From<Op> for InfoRequest + wrapper From<InnerRequest>
  let addr = Address::repeat_byte(0x11);
  let addr2 = Address::repeat_byte(0x22);
  let t0 = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
  let t1 = Timestamp::from_millisecond(1_700_000_060_000).unwrap();
  let range = TimeRange::between(t0, t1);

  assert_eq!(InfoRequest::from(info_op::Meta), info_op::Meta.as_request());
  assert_eq!(
    InfoRequest::from(info_op::AllPerpMetas),
    info_op::AllPerpMetas.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::MetaAndAssetCtxs),
    info_op::MetaAndAssetCtxs.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::PerpDexs),
    info_op::PerpDexs.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::PerpCategories),
    info_op::PerpCategories.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::PerpConciseAnnotations),
    info_op::PerpConciseAnnotations.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::PredictedFundings),
    info_op::PredictedFundings.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::PerpsAtOpenInterestCap),
    info_op::PerpsAtOpenInterestCap.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::SpotMeta),
    info_op::SpotMeta.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::SpotMetaAndAssetCtxs),
    info_op::SpotMetaAndAssetCtxs.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::SpotPairDeployAuctionStatus),
    info_op::SpotPairDeployAuctionStatus.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::PerpDeployAuctionStatus),
    info_op::PerpDeployAuctionStatus.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::OutcomeTemplates),
    info_op::OutcomeTemplates.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::OutcomeMeta),
    info_op::OutcomeMeta.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::AllMids),
    info_op::AllMids.as_request()
  );
  assert_eq!(
    InfoRequest::from(info_op::AllBorrowLendReserveStates),
    info_op::AllBorrowLendReserveStates.as_request()
  );

  let meta_dex = info_op::MetaWithDex::new("xyz");
  assert_eq!(InfoRequest::from(meta_dex), meta_dex.as_request());
  let mctx_dex = info_op::MetaAndAssetCtxsWithDex::new("xyz");
  assert_eq!(InfoRequest::from(mctx_dex), mctx_dex.as_request());
  let dex_status = info_op::PerpDexStatus::new("xyz");
  assert_eq!(InfoRequest::from(dex_status), dex_status.as_request());
  let dex_limits = info_op::PerpDexLimits::new("xyz");
  assert_eq!(InfoRequest::from(dex_limits), dex_limits.as_request());
  let perp_ann = info_op::PerpAnnotation::new("BTC");
  assert_eq!(InfoRequest::from(perp_ann), perp_ann.as_request());
  let out_lim = info_op::OutcomeDeployerLimits::new("fox");
  assert_eq!(InfoRequest::from(out_lim), out_lim.as_request());
  let oi_dex = info_op::PerpsAtOpenInterestCapWithDex::new("xyz");
  assert_eq!(InfoRequest::from(oi_dex), oi_dex.as_request());
  let mids_dex = info_op::AllMidsWithDex::new("xyz");
  assert_eq!(InfoRequest::from(mids_dex), mids_dex.as_request());

  let fh = info_op::FundingHistory::from(FundingHistoryRequest::new("BTC", range));
  assert_eq!(fh, info_op::FundingHistory::new("BTC", range));
  assert_eq!(InfoRequest::from(fh), fh.as_request());

  let uf = info_op::UserFunding::from(UserFundingRequest::new(addr, range));
  assert_eq!(uf, info_op::UserFunding::new(addr, range));
  assert_eq!(InfoRequest::from(uf), uf.as_request());

  let unflu = info_op::UserNonFundingLedgerUpdates::from(UserNonFundingLedgerUpdatesRequest::new(
    addr, range,
  ));
  assert_eq!(
    unflu,
    info_op::UserNonFundingLedgerUpdates::new(addr, range)
  );
  assert_eq!(InfoRequest::from(unflu), unflu.as_request());

  let ch = info_op::ClearinghouseState::from(ClearinghouseStateRequest::new(addr));
  assert_eq!(ch, info_op::ClearinghouseState::new(addr));
  assert_eq!(InfoRequest::from(ch), ch.as_request());
  let ch_dex = info_op::ClearinghouseState::with_dex(addr, "xyz");
  assert_eq!(InfoRequest::from(ch_dex), ch_dex.as_request());

  let sds = info_op::SpotDeployState::new(addr);
  assert_eq!(InfoRequest::from(sds), sds.as_request());
  let scs = info_op::SpotClearinghouseState::new(addr);
  assert_eq!(InfoRequest::from(scs), scs.as_request());
  let so = info_op::SettledOutcome::new(OutcomeId::new(1));
  assert_eq!(InfoRequest::from(so), so.as_request());
  let td = info_op::TokenDetails::new(B128::ZERO);
  assert_eq!(InfoRequest::from(td), td.as_request());
  let vip = info_op::IsVip::new(addr);
  assert_eq!(InfoRequest::from(vip), vip.as_request());

  let l2 = info_op::L2Book::from(L2BookRequest::new("BTC"));
  assert_eq!(l2, info_op::L2Book::new("BTC"));
  assert_eq!(InfoRequest::from(l2), l2.as_request());

  let cs = info_op::CandleSnapshot::from(CandleSnapshotRequest::new(
    "BTC",
    CandleInterval::OneHour,
    range,
  ));
  assert_eq!(
    cs,
    info_op::CandleSnapshot::new("BTC", CandleInterval::OneHour, range)
  );
  assert_eq!(InfoRequest::from(cs), cs.as_request());

  let oo = info_op::OpenOrders::from(OpenOrdersRequest::new(addr));
  assert_eq!(oo, info_op::OpenOrders::new(addr));
  assert_eq!(InfoRequest::from(oo), oo.as_request());
  let oo_dex = info_op::OpenOrders::with_dex(addr, "xyz");
  assert_eq!(InfoRequest::from(oo_dex), oo_dex.as_request());

  let foo = info_op::FrontendOpenOrders::from(FrontendOpenOrdersRequest::with_dex(addr, "xyz"));
  assert_eq!(foo, info_op::FrontendOpenOrders::with_dex(addr, "xyz"));
  assert_eq!(InfoRequest::from(foo), foo.as_request());

  let ho = info_op::HistoricalOrders::new(addr);
  assert_eq!(InfoRequest::from(ho), ho.as_request());

  let os = info_op::OrderStatus::from(OrderStatusRequest::new(
    addr,
    OrderLookupId::Oid(OrderId::new(1)),
  ));
  assert_eq!(os, info_op::OrderStatus::by_oid(addr, OrderId::new(1)));
  assert_eq!(InfoRequest::from(os), os.as_request());

  let ufills = info_op::UserFills::from(UserFillsRequest::new(addr));
  assert_eq!(ufills, info_op::UserFills::new(addr));
  assert_eq!(InfoRequest::from(ufills), ufills.as_request());

  let uft = info_op::UserFillsByTime::from(UserFillsByTimeRequest::new(addr, range));
  assert_eq!(uft, info_op::UserFillsByTime::new(addr, range));
  assert_eq!(InfoRequest::from(uft), uft.as_request());

  let utsf = info_op::UserTwapSliceFills::new(addr);
  assert_eq!(InfoRequest::from(utsf), utsf.as_request());

  let aad = info_op::ActiveAssetData::from(ActiveAssetDataRequest::new(addr, "BTC"));
  assert_eq!(aad, info_op::ActiveAssetData::new(addr, "BTC"));
  assert_eq!(InfoRequest::from(aad), aad.as_request());

  let url = info_op::UserRateLimit::new(addr);
  assert_eq!(InfoRequest::from(url), url.as_request());
  let ur = info_op::UserRole::new(addr);
  assert_eq!(InfoRequest::from(ur), ur.as_request());
  let ufees = info_op::UserFees::new(addr);
  assert_eq!(InfoRequest::from(ufees), ufees.as_request());
  let ua = info_op::UserAbstraction::new(addr);
  assert_eq!(InfoRequest::from(ua), ua.as_request());
  let uda = info_op::UserDexAbstraction::new(addr);
  assert_eq!(InfoRequest::from(uda), uda.as_request());
  let uss = info_op::UserStarState::new(addr);
  assert_eq!(InfoRequest::from(uss), uss.as_request());

  let mbf = info_op::MaxBuilderFee::from(MaxBuilderFeeRequest::new(addr, addr2));
  assert_eq!(mbf, info_op::MaxBuilderFee::new(addr, addr2));
  assert_eq!(InfoRequest::from(mbf), mbf.as_request());

  let ab = info_op::ApprovedBuilders::new(addr);
  assert_eq!(InfoRequest::from(ab), ab.as_request());
  let sa = info_op::SubAccounts::new(addr);
  assert_eq!(InfoRequest::from(sa), sa.as_request());
  let r = info_op::Referral::new(addr);
  assert_eq!(InfoRequest::from(r), r.as_request());
  let p = info_op::Portfolio::new(addr);
  assert_eq!(InfoRequest::from(p), p.as_request());
  let uve = info_op::UserVaultEquities::new(addr);
  assert_eq!(InfoRequest::from(uve), uve.as_request());

  let vd = info_op::VaultDetails::from(VaultDetailsRequest::new(addr));
  assert_eq!(vd, info_op::VaultDetails::new(addr));
  assert_eq!(InfoRequest::from(vd), vd.as_request());

  let del = info_op::Delegations::new(addr);
  assert_eq!(InfoRequest::from(del), del.as_request());
  let ds = info_op::DelegatorSummary::new(addr);
  assert_eq!(InfoRequest::from(ds), ds.as_request());
  let dh = info_op::DelegatorHistory::new(addr);
  assert_eq!(InfoRequest::from(dh), dh.as_request());
  let dr = info_op::DelegatorRewards::new(addr);
  assert_eq!(InfoRequest::from(dr), dr.as_request());

  let blus = info_op::BorrowLendUserState::new(addr);
  assert_eq!(InfoRequest::from(blus), blus.as_request());
  let blrs = info_op::BorrowLendReserveState::from(TokenIndex::new(0));
  assert_eq!(
    blrs,
    info_op::BorrowLendReserveState::new(TokenIndex::new(0))
  );
  assert_eq!(InfoRequest::from(blrs), blrs.as_request());

  // Explorer ops Debug/Clone/Eq/Hash/From
  let bd = explorer_op::BlockDetails::<ActionTag>::new(123u64);
  let bd_clone = clone_value(&bd);
  assert_eq!(bd, bd_clone);
  assert_eq!(hash_of(&bd), hash_of(&bd_clone));
  assert!(format!("{bd:?}").contains("BlockDetails"));
  assert_eq!(ExplorerRequest::from(bd), bd.as_request());

  let td_ex = explorer_op::TxDetails::<ActionTag>::new(B256::ZERO);
  let td_ex_clone = clone_value(&td_ex);
  assert_eq!(td_ex, td_ex_clone);
  assert_eq!(hash_of(&td_ex), hash_of(&td_ex_clone));
  assert!(format!("{td_ex:?}").contains("TxDetails"));
  assert_eq!(ExplorerRequest::from(td_ex), td_ex.as_request());

  let ud_ex = explorer_op::UserDetails::<ActionTag>::new(addr);
  let ud_ex_clone = clone_value(&ud_ex);
  assert_eq!(ud_ex, ud_ex_clone);
  assert_eq!(hash_of(&ud_ex), hash_of(&ud_ex_clone));
  assert!(format!("{ud_ex:?}").contains("UserDetails"));
  assert_eq!(ExplorerRequest::from(ud_ex), ud_ex.as_request());

  // ExchangeOp Debug/Clone/Eq/Hash
  let sig = Signature::from_bytes(&[0u8; 65]);
  let ex_req = ExchangeRequest::new(ExchangeAction::Noop(NoopAction), 1, sig, None, None);
  let ex_op: ExchangeOp<ExchangeAction> = ExchangeOp::for_action(ex_req);
  let ex_op_clone = ex_op.clone();
  assert_eq!(ex_op, ex_op_clone);
  assert_eq!(hash_of(&ex_op), hash_of(&ex_op_clone));
  assert!(format!("{ex_op:?}").contains("ExchangeOp"));

  // Endpoints & EndpointOptions
  let mut ep_opts = EndpointOptions::new();
  ep_opts.set_ws_url("wss://custom.example.com/ws");
  let resolved = ep_opts.resolve().unwrap();
  assert_eq!(resolved.ws_url().as_str(), "wss://custom.example.com/ws");
  assert_eq!(Endpoints::default(), Endpoints::mainnet());

  // DecodeError & HttpStatusError
  let unexpected = DecodeError::UnexpectedResponse("bad");
  assert_eq!(unexpected.status(), None);
  assert_eq!(unexpected.body(), None);
  assert_eq!(unexpected.body_text(), None);
  let ws_only = HttpStatusError::new(503, b"   \t\n  ".to_vec());
  assert_eq!(ws_only.to_string(), "unexpected HTTP status 503");

  // RateLimitConfig & RateLimitBudget edge paths
  let cfg_def = RateLimitConfig::default();
  assert_eq!(cfg_def, RateLimitConfig::public_default());
  let mut zero_win = RateLimitBudget::new(RateLimitConfig::new(10, 0), 100);
  assert_eq!(zero_win.config().window_ms, 1);
  assert_eq!(zero_win.available(100), 10);

  let mut zero_max = RateLimitBudget::new(RateLimitConfig::new(0, 1_000), 100);
  assert_eq!(zero_max.try_consume(100, 1), Err(u64::MAX));
  zero_max.record_retry_after(100, 5_000);
  zero_max.record_retry_after(100, 1_000); // until <= blocked_until_ms branch
  assert_eq!(zero_max.available(200), 0);

  // Network <-> HyperliquidChain conversions
  assert_eq!(
    HyperliquidChain::from(Network::Mainnet),
    HyperliquidChain::Mainnet
  );
  assert_eq!(
    HyperliquidChain::from(Network::Testnet),
    HyperliquidChain::Testnet
  );
  assert_eq!(Network::from(HyperliquidChain::Mainnet), Network::Mainnet);
  assert_eq!(Network::from(HyperliquidChain::Testnet), Network::Testnet);
}

#[cfg(feature = "serde")]
mod serde_coverage {
  use super::*;
  use hypercurl_proto::{
    EncodeError, HttpOperation, SerdeJson,
    http::{Json, JsonCodec, RawExchangeOp, RawExplorerOp, RawInfoOp},
    ws::{
      SubscriptionState, WsEvent, WsOutboundKind, WsPostDecodeError, WsSession, WsSessionConfig,
      WsSessionError, decode_post_operation, decode_raw_ws_message, encode_post_action,
      encode_post_action_raw, encode_post_info, encode_post_info_raw, encode_ws_request,
    },
  };
  use hypercurl_types::{
    exchange::{ExchangeResponse, ExchangeResponseData},
    explorer::{BlockDetails, ExplorerResponse, TxDetails, UserDetails},
    info::{LedgerUpdate, NonFundingLedgerDelta, perps},
    ws::{Subscription, WsRequest},
  };
  use serde::Serialize;

  struct FailingSerialize;

  impl Serialize for FailingSerialize {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
      S: serde::Serializer,
    {
      Err(serde::ser::Error::custom("intentional encode error"))
    }
  }

  fn run_op<Op: HttpOperation>(op: &Op, response_json: &[u8]) {
    let encoded = op.encode_body().unwrap();
    assert!(!encoded.is_empty());
    let _ = op.decode_response(200, response_json).unwrap();
  }

  #[test]
  fn info_ops_encode_and_decode_all() {
    let addr = Address::repeat_byte(0x11);
    let addr2 = Address::repeat_byte(0x22);
    let t0 = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
    let t1 = Timestamp::from_millisecond(1_700_000_060_000).unwrap();
    let range = TimeRange::between(t0, t1);

    let perp_meta = br#"{"universe":[],"marginTables":[],"collateralToken":0}"#;
    let perp_meta_ctxs = br#"[{"universe":[],"marginTables":[],"collateralToken":0},[]]"#;
    let spot_meta = br#"{"universe":[],"tokens":[]}"#;
    let spot_meta_ctxs = br#"[{"universe":[],"tokens":[]},[]]"#;
    let auction = br#"{"startTimeSeconds":1700000000,"durationSeconds":3600,"startGas":"10.0"}"#;
    let outcome_meta = br#"{"outcomes":[],"questions":[],"deployers":[],"feeScale":"0.0"}"#;
    let ch_state = br#"{"marginSummary":{"accountValue":"100.0","totalNtlPos":"0.0","totalRawUsd":"100.0","totalMarginUsed":"0.0"},"crossMarginSummary":{"accountValue":"100.0","totalNtlPos":"0.0","totalRawUsd":"100.0","totalMarginUsed":"0.0"},"crossMaintenanceMarginUsed":"0.0","withdrawable":"100.0","assetPositions":[],"time":1700000000000}"#;
    let deploy_state = br#"{"states":[],"gasAuction":{"startTimeSeconds":1700000000,"durationSeconds":3600,"startGas":"10.0"}}"#;
    let active_data = br#"{"user":"0x1111111111111111111111111111111111111111","coin":"BTC","leverage":{"type":"cross","value":20},"maxTradeSzs":["1.0","1.0"],"availableToTrade":["100.0","100.0"],"markPx":"95000.0"}"#;
    let rate_limit =
      br#"{"cumVlm":"0.0","nRequestsUsed":1,"nRequestsCap":10000,"nRequestsSurplus":0}"#;
    let user_fees = br#"{"dailyUserVlm":[],"feeSchedule":{"cross":"0.00045","add":"0.00015","spotCross":"0.0007","spotAdd":"0.0004","tiers":{"vip":[],"mm":[]},"referralDiscount":"0.04","stakingDiscountTiers":[]},"userCrossRate":"0.00045","userAddRate":"0.00015","userSpotCrossRate":"0.0007","userSpotAddRate":"0.0004","activeReferralDiscount":"0.0","feeTrialEscrow":"0.0","activeStakingDiscount":{"bpsOfMaxSupply":"0.0","discount":"0.0"}}"#;
    let referral = br#"{"cumVlm":"0.0","unclaimedRewards":"0.0","claimedRewards":"0.0","builderRewards":"0.0","referrerState":{"stage":"disabled"},"rewardHistory":[]}"#;
    let delegator_summary = br#"{"delegated":"0.0","undelegated":"0.0","totalPendingWithdrawal":"0.0","nPendingWithdrawals":0}"#;
    let bl_user = br#"{"tokenToState":[],"health":"healthy"}"#;
    let bl_reserve = br#"{"borrowYearlyRate":"0.05","supplyYearlyRate":"0.02","balance":"100.0","utilization":"0.5","oraclePx":"1.0","ltv":"0.8","totalSupplied":"200.0","totalBorrowed":"100.0"}"#;

    run_op(&info_op::Meta, perp_meta);
    run_op(
      &info_op::AllPerpMetas,
      br#"[{"universe":[],"marginTables":[],"collateralToken":0}]"#,
    );
    run_op(&info_op::MetaAndAssetCtxs, perp_meta_ctxs);
    run_op(&info_op::PerpDexs, b"[null]");
    run_op(&info_op::PerpCategories, b"[]");
    run_op(&info_op::PerpConciseAnnotations, b"[]");
    run_op(&info_op::PredictedFundings, b"[]");
    run_op(&info_op::PerpsAtOpenInterestCap, b"[]");
    run_op(&info_op::SpotMeta, spot_meta);
    run_op(&info_op::SpotMetaAndAssetCtxs, spot_meta_ctxs);
    run_op(&info_op::SpotPairDeployAuctionStatus, auction);
    run_op(&info_op::PerpDeployAuctionStatus, auction);
    run_op(&info_op::OutcomeTemplates, b"[]");
    run_op(&info_op::OutcomeMeta, outcome_meta);
    run_op(&info_op::AllMids, b"{}");
    run_op(&info_op::AllBorrowLendReserveStates, b"[]");

    run_op(&info_op::MetaWithDex::new("xyz"), perp_meta);
    run_op(&info_op::MetaAndAssetCtxsWithDex::new("xyz"), b"null");
    assert!(
      info_op::MetaAndAssetCtxsWithDex::new("xyz")
        .decode_response(500, b" null ")
        .unwrap()
        .is_none()
    );
    run_op(&info_op::PerpDexStatus::new("xyz"), b"null");
    run_op(&info_op::PerpDexLimits::new("xyz"), b"null");
    run_op(&info_op::PerpAnnotation::new("BTC"), b"null");
    run_op(&info_op::OutcomeDeployerLimits::new("fox"), b"null");
    run_op(&info_op::PerpsAtOpenInterestCapWithDex::new("xyz"), b"[]");
    run_op(&info_op::AllMidsWithDex::new("xyz"), b"null");
    run_op(&info_op::FundingHistory::new("BTC", range), b"[]");
    run_op(&info_op::UserFunding::new(addr, range), b"[]");
    run_op(
      &info_op::UserNonFundingLedgerUpdates::new(addr, range),
      b"[]",
    );
    run_op(&info_op::ClearinghouseState::new(addr), ch_state);
    run_op(&info_op::SpotDeployState::new(addr), deploy_state);
    run_op(
      &info_op::SpotClearinghouseState::new(addr),
      br#"{"balances":[]}"#,
    );
    run_op(&info_op::SettledOutcome::new(OutcomeId::new(1)), b"null");
    run_op(&info_op::TokenDetails::new(B128::ZERO), b"null");
    run_op(&info_op::IsVip::new(addr), b"false");
    run_op(
      &info_op::L2Book::new("BTC")
        .with_n_sig_figs(5)
        .with_mantissa(2),
      b"null",
    );
    run_op(
      &info_op::CandleSnapshot::new("BTC", CandleInterval::OneHour, range),
      b"[]",
    );
    run_op(&info_op::OpenOrders::new(addr), b"[]");
    run_op(&info_op::FrontendOpenOrders::new(addr), b"[]");
    run_op(&info_op::HistoricalOrders::new(addr), b"[]");
    run_op(
      &info_op::OrderStatus::by_cloid(addr, B128::ZERO),
      br#"{"status":"unknownOid"}"#,
    );
    run_op(
      &info_op::UserFills::new(addr).with_aggregate_by_time(true),
      b"[]",
    );
    run_op(
      &info_op::UserFillsByTime::new(addr, range)
        .with_aggregate_by_time(true)
        .with_reversed(false),
      b"[]",
    );
    run_op(&info_op::UserTwapSliceFills::new(addr), b"[]");
    run_op(&info_op::ActiveAssetData::new(addr, "BTC"), active_data);
    run_op(&info_op::UserRateLimit::new(addr), rate_limit);
    run_op(&info_op::UserRole::new(addr), br#"{"role":"user"}"#);
    run_op(&info_op::UserFees::new(addr), user_fees);
    run_op(&info_op::UserAbstraction::new(addr), br#""default""#);
    run_op(&info_op::UserDexAbstraction::new(addr), b"true");
    run_op(&info_op::UserStarState::new(addr), b"null");
    run_op(&info_op::MaxBuilderFee::new(addr, addr2), b"10");
    run_op(&info_op::ApprovedBuilders::new(addr), b"[]");
    run_op(&info_op::SubAccounts::new(addr), b"null");
    run_op(&info_op::Referral::new(addr), referral);
    run_op(&info_op::Portfolio::new(addr), b"[]");
    run_op(&info_op::UserVaultEquities::new(addr), b"[]");
    run_op(&info_op::VaultDetails::with_user(addr, addr2), b"null");
    run_op(&info_op::Delegations::new(addr), b"[]");
    run_op(&info_op::DelegatorSummary::new(addr), delegator_summary);
    run_op(&info_op::DelegatorHistory::new(addr), b"[]");
    run_op(&info_op::DelegatorRewards::new(addr), b"[]");
    run_op(&info_op::BorrowLendUserState::new(addr), bl_user);
    run_op(
      &info_op::BorrowLendReserveState::new(TokenIndex::new(0)),
      bl_reserve,
    );
  }

  #[test]
  fn body_response_data_explorer_and_error_serde() {
    let addr = "0x1111111111111111111111111111111111111111";
    let hash = "0xd922352fa7994f92f5e60411e1a3000000779f001a040bc0e0698f45b5e8955c";

    // Json<T>, RequestData<B>, Option<T>, Vec<T>, ResponseData serde paths
    let j: Json<u32> = serde_json::from_str("42").unwrap();
    assert_eq!(j.into_inner(), 42);
    let rj: ResponseData<Json<u32>> = serde_json::from_str("7").unwrap();
    assert_eq!(serde_json::to_string(&rj).unwrap(), "7");

    let req_d: RequestData<u32> = serde_json::from_str("9").unwrap();
    assert_eq!(serde_json::to_string(&req_d).unwrap(), "9");

    let opt_some = ResponseData::new(Some(true));
    let opt_none = ResponseData::new(Option::<bool>::None);
    assert_eq!(serde_json::to_string(&opt_some).unwrap(), "true");
    assert_eq!(serde_json::to_string(&opt_none).unwrap(), "null");

    let vec_rd = ResponseData::new(vec![true, false]);
    assert_eq!(serde_json::to_string(&vec_rd).unwrap(), "[true,false]");
    assert!(serde_json::from_str::<ResponseData<Vec<bool>>>("123").is_err());
    assert!(serde_json::from_str::<ResponseData<Vec<perps::Dex>>>("123").is_err());

    // LedgerUpdate<T>
    let ledger_json = format!(
      r#"{{"time":1700000000000,"hash":"{hash}","delta":{{"type":"deposit","usdc":"1.0"}}}}"#
    );
    let ledger: ResponseData<LedgerUpdate<NonFundingLedgerDelta>> =
      serde_json::from_str(&ledger_json).unwrap();
    assert!(serde_json::to_string(&ledger).unwrap().contains("deposit"));

    // Explorer TxDetails / BlockDetails / UserDetails / ExplorerResponse via ResponseData
    let tx_json = format!(
      r#"{{"time":1700000000000,"user":"{addr}","action":{{"type":"cancel"}},"block":1,"hash":"{hash}","error":null}}"#
    );
    let tx_rd: ResponseData<TxDetails<ActionTag>> = serde_json::from_str(&tx_json).unwrap();
    assert!(serde_json::to_string(&tx_rd).unwrap().contains("cancel"));

    let block_json = format!(
      r#"{{"height":1,"blockTime":1700000000000,"hash":"{hash}","proposer":"{addr}","numTxs":0,"txs":[]}}"#
    );
    let block_rd: ResponseData<BlockDetails<ActionTag>> =
      serde_json::from_str(&block_json).unwrap();
    assert!(
      serde_json::to_string(&block_rd)
        .unwrap()
        .contains("blockTime")
    );

    let user_rd: ResponseData<UserDetails<ActionTag>> =
      serde_json::from_str(r#"{"txs":[]}"#).unwrap();
    assert_eq!(serde_json::to_string(&user_rd).unwrap(), r#"{"txs":[]}"#);

    let er_rd: ResponseData<ExplorerResponse<ActionTag>> =
      serde_json::from_str(r#"{"type":"userDetails","txs":[]}"#).unwrap();
    assert!(
      serde_json::to_string(&er_rd)
        .unwrap()
        .contains("userDetails")
    );

    // ExchangeResponse via ResponseData
    let ex_rd: ResponseData<ExchangeResponse<ExchangeResponseData>> =
      serde_json::from_str(r#"{"status":"ok","response":{"type":"default"}}"#).unwrap();
    assert!(serde_json::to_string(&ex_rd).unwrap().contains("default"));

    // Explorer op decode_response error & null paths
    let user_resp_bytes = br#"{"type":"userDetails","txs":[]}"#;
    let bd_op = explorer_op::BlockDetails::<ActionTag>::new(1u64);
    assert!(
      bd_op
        .decode_response(200, user_resp_bytes)
        .unwrap_err()
        .is_unexpected_response()
    );
    let td_op = explorer_op::TxDetails::<ActionTag>::new(B256::ZERO);
    assert!(td_op.decode_response(200, b"null").unwrap().is_none());
    assert!(
      td_op
        .decode_response(200, user_resp_bytes)
        .unwrap_err()
        .is_unexpected_response()
    );

    // SerdeJson encode error -> EncodeError::from(serde_json::Error)
    let enc_err: EncodeError = SerdeJson::to_vec(&FailingSerialize).unwrap_err();
    assert!(enc_err.is_json());
  }

  #[test]
  fn ws_codec_all_channels_and_post_errors() {
    // encode_ws_request / encode_post_info / encode_post_action / invalid UTF-8 raw
    let ping_req: WsRequest<(), ()> = WsRequest::ping();
    assert_eq!(
      encode_ws_request(&ping_req).unwrap(),
      r#"{"method":"ping"}"#
    );
    assert!(
      encode_post_info(1, &InfoRequest::AllMids(None))
        .unwrap()
        .contains("allMids")
    );
    assert!(
      encode_post_action(2, &NoopAction)
        .unwrap()
        .contains("\"id\":2")
    );
    assert!(
      encode_post_info_raw(1, &[0xff])
        .unwrap_err()
        .is_invalid_input()
    );
    assert!(
      encode_post_action_raw(2, &[0xff])
        .unwrap_err()
        .is_invalid_input()
    );

    // decode_raw_ws_message error branches
    assert!(
      decode_raw_ws_message(
        r#"{"channel":"post","data":{"id":1,"response":{"type":"weird","payload":{}}}}"#
      )
      .unwrap_err()
      .is_unexpected_response()
    );
    assert!(
      decode_raw_ws_message(r#"{"channel":"unknownChannel","data":{}}"#)
        .unwrap_err()
        .is_unexpected_response()
    );

    // decode_raw_ws_message across all channels
    let channel_frames = [
      r#"{"channel":"pong"}"#,
      r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"pac"}}}"#,
      r#"{"channel":"error","data":"bad sub"}"#,
      r#"{"channel":"allMids","data":{"mids":{"BTC":"46039.5"}}}"#,
      r#"{"channel":"bbo","data":{"coin":"BTC","time":1796566881978,"bbo":[{"px":"46039.0","sz":"1.0","n":1},null]}}"#,
      r#"{"channel":"l2Book","data":{"coin":"BTC","time":1796566881978,"levels":[[{"px":"46039.0","sz":"19.1","n":5}],[{"px":"46040.0","sz":"1.0","n":1}]]}}"#,
      r#"{"channel":"l2","data":{"u":{"c":"BTC","t":1796567055000,"l":[[{"p":"45980.0","s":"1.5"}],[]],"r":[[0],[]]}}}"#,
      r#"{"channel":"trades","data":[{"coin":"BTC","side":"B","px":"46040.0","sz":"0.1","hash":"0x5029a68a9d7bdbd151a3044a5f224802055f0070387efaa3f3f251dd5c7fb5bb","time":1796566881978,"tid":3315633771949,"users":["0x010461c14e146ac35fe42271bdc1134ee31c703a","0xdfc24b077bc1425ad1dea75bcb6f8158e10df303"]}]}"#,
      r#"{"channel":"candle","data":{"t":1796566860000,"T":1796566919999,"s":"BTC","i":"1m","o":"46034.0","c":"46040.0","h":"46077.0","l":"46013.0","v":"160.70531","n":748}}"#,
      r#"{"channel":"activeAssetCtx","data":{"coin":"BTC","ctx":{"funding":"0.0000125","openInterest":"51600.55682","prevDayPx":"43579.0","dayNtlVlm":"4690588860.1738357544","premium":"0.0001890059","oraclePx":"46030.3","markPx":"46027.0","midPx":"46039.5","impactPxs":["46039.0","46040.0"],"dayBaseVlm":"106374.38278"}}}"#,
      r#"{"channel":"activeSpotAssetCtx","data":{"coin":"@107","ctx":{"prevDayPx":"58.435","dayNtlVlm":"139423343.181599915","markPx":"62.093","midPx":"62.096","circulatingSupply":"300682956.3461465836","coin":"@107","totalSupply":"998597448.2411614656","dayBaseVlm":"2327783.339999998"}}}"#,
      r#"{"channel":"allDexsAssetCtxs","data":{"ctxs":[["",[{"funding":"0.0000125","openInterest":"51600.5","prevDayPx":"43579.0","dayNtlVlm":"100.0","premium":null,"oraclePx":"46030.3","markPx":"46027.0","midPx":null,"impactPxs":null,"dayBaseVlm":"10.0"}]]]}}"#,
      r#"{"channel":"fastAssetCtxs","data":"eJztwQ=="}"#,
      r#"{"channel":"pac","data":"eJztwQ=="}"#,
      r#"{"channel":"sac","data":"eJztwQ=="}"#,
      r#"{"channel":"outcomeMetaUpdates","data":[{"outcomeSettled":61213}]}"#,
      r#"{"channel":"notification","data":{"notification":"Order filled"}}"#,
      r#"{"channel":"webData3","data":{"userState":{"agentAddress":null,"agentValidUntil":null,"cumLedger":"0.0","serverTime":1796566882586,"isVault":false,"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303"},"perpDexStates":[]}}"#,
      r#"{"channel":"clearinghouseState","data":{"dex":"","user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","clearinghouseState":{"marginSummary":{"accountValue":"100.0","totalNtlPos":"0.0","totalRawUsd":"100.0","totalMarginUsed":"0.0"},"crossMarginSummary":{"accountValue":"100.0","totalNtlPos":"0.0","totalRawUsd":"100.0","totalMarginUsed":"0.0"},"crossMaintenanceMarginUsed":"0.0","withdrawable":"100.0","assetPositions":[],"time":1796566882586}}}"#,
      r#"{"channel":"allDexsClearinghouseState","data":{"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","clearinghouseStates":[]}}"#,
      r#"{"channel":"openOrders","data":{"dex":"","user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","orders":[]}}"#,
      r#"{"channel":"spotState","data":{"user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","spotState":{"balances":[]}}}"#,
      r#"{"channel":"orderUpdates","data":[]}"#,
      r#"{"channel":"user","data":{"fills":[]}}"#,
      r#"{"channel":"userFills","data":{"isSnapshot":true,"user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","fills":[]}}"#,
      r#"{"channel":"userFundings","data":{"isSnapshot":true,"user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","fundings":[]}}"#,
      r#"{"channel":"userNonFundingLedgerUpdates","data":{"isSnapshot":true,"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","nonFundingLedgerUpdates":[]}}"#,
      r#"{"channel":"activeAssetData","data":{"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","coin":"BTC","leverage":{"type":"cross","value":20},"maxTradeSzs":["1.0","1.0"],"availableToTrade":["100.0","100.0"],"markPx":"46027.0"}}"#,
      r#"{"channel":"twapStates","data":{"dex":"","user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","states":[]}}"#,
      r#"{"channel":"userTwapSliceFills","data":{"isSnapshot":true,"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","twapSliceFills":[]}}"#,
      r#"{"channel":"userTwapHistory","data":{"isSnapshot":true,"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","history":[]}}"#,
      r#"{"channel":"userHistoricalOrders","data":{"isSnapshot":true,"user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","orderHistory":[]}}"#,
    ];
    for frame in channel_frames {
      let msg = decode_raw_ws_message(frame).unwrap();
      assert!(!msg.channel().is_empty());
    }

    // decode_post_operation mismatches & explorer rejection
    let info_post = decode_raw_ws_message(
      r#"{"channel":"post","data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":{}}}}}"#,
    )
    .unwrap()
    .unwrap_post();
    assert!(
      decode_post_operation(&RawExplorerOp::new("{}"), &info_post)
        .unwrap_err()
        .is_decode()
    );
    let err = decode_post_operation(&RawExchangeOp::new("{}"), &info_post).unwrap_err();
    assert!(matches!(err, WsPostDecodeError::UnexpectedResponseKind(_)));
    assert_eq!(
      decode_post_operation(&RawInfoOp::new("{}"), &info_post).unwrap(),
      b"{}".as_slice()
    );
  }

  #[test]
  fn ws_session_state_transitions_and_timeouts() {
    let cfg = WsSessionConfig::default()
      .with_ping_interval_ms(0)
      .with_pong_timeout_ms(500)
      .with_post_timeout_ms(2_000)
      .with_outbound_rate_limit(2, 10_000);
    let mut sess = WsSession::new(cfg);
    assert_eq!(sess.config(), cfg);

    // Disconnected paths
    assert!(matches!(
      sess.send_ping(),
      Err(WsSessionError::NotConnected)
    ));
    sess.handle_timeout(100);
    assert!(sess.poll_event().is_none());

    // Subscribe & unsubscribe while disconnected
    assert!(sess.subscribe(Subscription::Pac).unwrap());
    assert_eq!(sess.tracked_subscription_count(), 1);
    assert_eq!(sess.subscriptions().count(), 1);
    assert!(sess.unsubscribe(&Subscription::Pac).unwrap());
    assert_eq!(sess.tracked_subscription_count(), 0);
    assert!(!sess.unsubscribe(&Subscription::Pac).unwrap());

    // Connect, subscribe, drain, unsubscribe -> PendingUnsubscribe -> re-subscribe while PendingUnsubscribe
    sess.handle_connected(1_000);
    assert!(matches!(sess.poll_event(), Some(WsEvent::Connected)));
    assert!(sess.subscribe(Subscription::Pac).unwrap());
    assert_eq!(sess.queued_outbound_count(), 1);
    let frame = sess.poll_transmit(1_000).unwrap();
    assert_eq!(frame.kind(), WsOutboundKind::Subscribe);

    assert!(sess.unsubscribe(&Subscription::Pac).unwrap());
    assert_eq!(
      sess.subscription_state(&Subscription::Pac),
      Some(SubscriptionState::PendingUnsubscribe)
    );
    assert!(!sess.unsubscribe(&Subscription::Pac).unwrap());
    // Re-subscribe while PendingUnsubscribe
    assert!(sess.subscribe(Subscription::Pac).unwrap());
    assert_eq!(
      sess.subscription_state(&Subscription::Pac),
      Some(SubscriptionState::PendingSubscribe)
    );

    // Rate-limit exhaustion (budget=2: 1st already consumed, 2nd consumes unsubscribe, 3rd blocks!)
    let frame2 = sess.poll_transmit(1_000).unwrap();
    assert_eq!(frame2.kind(), WsOutboundKind::Unsubscribe);
    assert!(sess.poll_transmit(1_000).is_none());
    let unblock_at = sess.poll_timeout().unwrap();
    assert!(unblock_at > 1_000);
    sess.handle_timeout(unblock_at);
    let frame3 = sess.poll_transmit(unblock_at).unwrap();
    assert_eq!(frame3.kind(), WsOutboundKind::Subscribe);

    // Unsubscribe ACK removes tracked subscription
    assert!(sess.unsubscribe(&Subscription::Pac).unwrap());
    sess
      .handle_text(
        unblock_at + 10,
        r#"{"channel":"subscriptionResponse","data":{"method":"unsubscribe","subscription":{"type":"pac"}}}"#,
      )
      .unwrap();
    assert_eq!(sess.tracked_subscription_count(), 0);
    assert!(matches!(sess.poll_event(), Some(WsEvent::Unsubscribed(_))));

    // ServerError event
    sess
      .handle_text(unblock_at + 20, r#"{"channel":"error","data":"oops"}"#)
      .unwrap();
    assert!(matches!(sess.poll_event(), Some(WsEvent::ServerError(_))));

    // post_info & post_action directly on WsSession
    let p1 = sess
      .post_info(unblock_at + 30, &InfoRequest::AllMids(None))
      .unwrap();
    let p2 = sess.post_action(unblock_at + 30, &NoopAction).unwrap();
    assert!(p2 > p1);

    // Manual send_ping & duplicate send_ping & HeartbeatTimeout
    let mut hb_sess = WsSession::new(
      WsSessionConfig::default()
        .with_ping_interval_ms(1_000)
        .with_pong_timeout_ms(500)
        .with_outbound_rate_limit(0, 0),
    );
    hb_sess.handle_connected(100);
    assert!(matches!(hb_sess.poll_event(), Some(WsEvent::Connected)));
    assert!(hb_sess.send_ping().unwrap());
    assert!(!hb_sess.send_ping().unwrap()); // already queued
    let ping_msg = hb_sess.poll_transmit(100).unwrap();
    assert_eq!(ping_msg.kind(), WsOutboundKind::Ping);
    assert!(!hb_sess.send_ping().unwrap()); // already pending pong
    hb_sess.handle_timeout(700);
    assert!(matches!(
      hb_sess.poll_event(),
      Some(WsEvent::HeartbeatTimeout)
    ));
  }
}

#[cfg(feature = "sonic-rs")]
mod sonic_coverage {
  use hypercurl_proto::{SonicJson, http::JsonCodec};
  use serde::Serialize;

  struct FailSonic;

  impl Serialize for FailSonic {
    fn serialize<S>(&self, _serializer: S) -> Result<S::Ok, S::Error>
    where
      S: serde::Serializer,
    {
      Err(serde::ser::Error::custom("sonic fail"))
    }
  }

  #[test]
  fn sonic_encode_and_decode_errors() {
    assert!(SonicJson::to_vec(&FailSonic).unwrap_err().is_json());
    assert!(
      SonicJson::from_slice::<u32>(b"not-a-number")
        .unwrap_err()
        .is_json()
    );
  }
}

#[cfg(feature = "signing")]
mod signing_coverage {
  use alloy_primitives::{Address, B256};
  use hypercurl_proto::{
    LocalSigner, Network, SignableAction, Signer, SigningError,
    signing::{multi_sig_l1_signing_hash, recover_address},
  };
  use hypercurl_types::exchange::{
    ExchangeAction, MultiSigAction, MultiSigPayload, NoopAction, Signature, SignatureChainId,
  };
  use serde::Serialize;

  #[derive(Serialize)]
  struct DummyAction;

  impl SignableAction for DummyAction {
    fn signing_hash(
      &self,
      _network: Network,
      _nonce: u64,
      _vault_address: Option<Address>,
      _expires_after: Option<u64>,
    ) -> Result<B256, SigningError> {
      Ok(B256::ZERO)
    }
  }

  #[test]
  fn signing_trait_address_recover_v0_v1_multisig_and_batch_len() {
    let signer = LocalSigner::from_bytes(&[0x11u8; 32]).unwrap();
    assert_eq!(<LocalSigner as Signer>::address(&signer), signer.address());

    let digest = B256::repeat_byte(0x42);
    let sig = signer.sign_digest(digest).unwrap();
    // Normalize v to 0/1 to exercise the 0 | 1 recovery arm
    let raw_v = sig.v() - 27;
    let low_v_sig = Signature::new(sig.r(), sig.s(), raw_v);
    assert_eq!(
      recover_address(digest, low_v_sig).unwrap(),
      signer.address()
    );

    let ms_hash = multi_sig_l1_signing_hash(
      Address::repeat_byte(0x01),
      Address::repeat_byte(0x02),
      &NoopAction,
      Network::Testnet,
      1_700_000_000_000,
      None,
      None,
    )
    .unwrap();
    assert_ne!(ms_hash, B256::ZERO);

    let dummy = DummyAction;
    assert_eq!(dummy.exchange_batch_len(), 0);
    assert_eq!(ExchangeAction::Noop(NoopAction).exchange_batch_len(), 0);

    let ms_action = ExchangeAction::MultiSig(Box::new(MultiSigAction::new(
      SignatureChainId::ARBITRUM_SEPOLIA,
      vec![sig],
      MultiSigPayload::new(
        Address::repeat_byte(0x01),
        signer.address(),
        ExchangeAction::Noop(NoopAction),
      ),
    )));
    let ms_digest = ms_action
      .signing_hash(Network::Testnet, 1_700_000_000_000, None, None)
      .unwrap();
    assert_ne!(ms_digest, B256::ZERO);
  }
}

#[cfg(feature = "deflate")]
mod deflate_coverage {
  use hypercurl_proto::ws::{decode_l2, decode_l2_diff, decode_pac, decode_sac};
  use hypercurl_types::ws::WsL2;

  #[test]
  fn deflate_pac_sac_and_l2_decoders() {
    let pac_b64 = "i45WUtKJrlbKTSzKDqhQslIyMTMwstAzUKqNjY0FAA==";
    let pac = decode_pac(pac_b64).unwrap();
    assert_eq!(pac.len(), 1);

    let sac_b64 = "q1ZyMDQwV7KqVspNLMoOqFCyUjIz0jNUqq0FAA==";
    let sac = decode_sac(sac_b64).unwrap();
    assert_eq!(sac.len(), 1);

    let l2d_b64 = "q1ZKVrJScgpxVtJRKlGyMjS3NDM1MzcwNTUwMNBRylGyio6uVioAKjExtbQw0DMAKisG8gz1TJVqY3WiY2N1lIpAigzAnFoA";
    let diff = decode_l2_diff(l2d_b64).unwrap();
    assert_eq!(diff.bid_updates().len(), 1);

    let decoded_uncomp = decode_l2(WsL2::UncompressedDiff(diff)).unwrap();
    assert!(decoded_uncomp.is_diff());
  }
}
