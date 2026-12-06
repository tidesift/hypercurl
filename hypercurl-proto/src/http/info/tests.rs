use alloy_primitives::{address, b128};
use jiff::Timestamp;

use super::*;
use crate::{http::EncodedRequest, network::Network};

#[test]
fn static_info_ops_use_zero_alloc_static_bodies() {
  let cases: &[(&str, EncodedRequest, u32)] = &[
    (info::META_REQUEST_BODY, Meta.encode_request().unwrap(), 20),
    (
      info::ALL_PERP_METAS_REQUEST_BODY,
      AllPerpMetas.encode_request().unwrap(),
      20,
    ),
    (
      info::META_AND_ASSET_CTXS_REQUEST_BODY,
      MetaAndAssetCtxs.encode_request().unwrap(),
      20,
    ),
    (
      info::PERP_DEXS_REQUEST_BODY,
      PerpDexs.encode_request().unwrap(),
      20,
    ),
    (
      info::PERP_CATEGORIES_REQUEST_BODY,
      PerpCategories.encode_request().unwrap(),
      20,
    ),
    (
      info::PERP_CONCISE_ANNOTATIONS_REQUEST_BODY,
      PerpConciseAnnotations.encode_request().unwrap(),
      20,
    ),
    (
      info::PREDICTED_FUNDINGS_REQUEST_BODY,
      PredictedFundings.encode_request().unwrap(),
      20,
    ),
    (
      info::PERPS_AT_OPEN_INTEREST_CAP_REQUEST_BODY,
      PerpsAtOpenInterestCap.encode_request().unwrap(),
      20,
    ),
    (
      info::SPOT_META_REQUEST_BODY,
      SpotMeta.encode_request().unwrap(),
      20,
    ),
    (
      info::SPOT_META_AND_ASSET_CTXS_REQUEST_BODY,
      SpotMetaAndAssetCtxs.encode_request().unwrap(),
      20,
    ),
    (
      info::SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
      SpotPairDeployAuctionStatus.encode_request().unwrap(),
      20,
    ),
    (
      info::PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
      PerpDeployAuctionStatus.encode_request().unwrap(),
      20,
    ),
    (
      info::OUTCOME_TEMPLATES_REQUEST_BODY,
      OutcomeTemplates.encode_request().unwrap(),
      20,
    ),
    (
      info::OUTCOME_META_REQUEST_BODY,
      OutcomeMeta.encode_request().unwrap(),
      20,
    ),
    (
      info::ALL_MIDS_REQUEST_BODY,
      AllMids.encode_request().unwrap(),
      2,
    ),
    (
      info::ALL_BORROW_LEND_RESERVE_STATES_REQUEST_BODY,
      AllBorrowLendReserveStates.encode_request().unwrap(),
      20,
    ),
  ];

  for (expected_body, req, expected_weight) in cases {
    assert!(req.body().is_static());
    assert_eq!(req.body().as_str().unwrap(), *expected_body);
    assert_eq!(req.endpoint(), EndpointKind::Info);
    assert_eq!(req.weight(), *expected_weight);
    assert_eq!(
      req.url(Network::Mainnet),
      "https://api.hyperliquid.xyz/info"
    );
  }
}

#[test]
fn parameterized_info_ops_encode_expected_json() {
  let user = address!("0x563C175E6f11582f65D6d9E360A618699DEe14a9");
  let start = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
  let end = Timestamp::from_millisecond(1_700_003_600_000).unwrap();
  let range = TimeRange::between(start, end);

  let meta_xyz = MetaWithDex::new("xyz").encode_request().unwrap();
  assert_eq!(
    meta_xyz.body().as_str().unwrap(),
    r#"{"type":"meta","dex":"xyz"}"#
  );

  let funding = FundingHistory::new("BTC", range).encode_request().unwrap();
  assert_eq!(
    funding.body().as_str().unwrap(),
    r#"{"type":"fundingHistory","coin":"BTC","startTime":1700000000000,"endTime":1700003600000}"#
  );

  let clearing = ClearinghouseState::with_dex(user, "xyz")
    .encode_request()
    .unwrap();
  assert_eq!(clearing.weight(), 2);
  let clearing_json: serde_json::Value = serde_json::from_slice(clearing.body_bytes()).unwrap();
  assert_eq!(clearing_json["type"], "clearinghouseState");
  assert_eq!(clearing_json["dex"], "xyz");

  let token = TokenDetails::new(b128!("0x6d1e7cde53ba9467b783cb7c530ce054"))
    .encode_request()
    .unwrap();
  let token_json: serde_json::Value = serde_json::from_slice(token.body_bytes()).unwrap();
  assert_eq!(token_json["type"], "tokenDetails");
  assert_eq!(token_json["tokenId"], "0x6d1e7cde53ba9467b783cb7c530ce054");

  let vip = IsVip::new(user);
  assert!(!vip.decode_response(200, b"false").unwrap());
  assert!(vip.decode_response(200, b"true").unwrap());
}

#[test]
fn meta_and_asset_ctxs_with_dex_handles_500_null_quirk() {
  let op = MetaAndAssetCtxsWithDex::new("nonexistent");
  assert!(op.decode_response(500, b"null").unwrap().is_none());
  assert!(op.decode_response(500, b" null \n").unwrap().is_none());
  assert!(op.decode_response(200, b"null").unwrap().is_none());

  let real_500 = op
    .decode_response(500, b"internal server error")
    .unwrap_err();
  assert_eq!(real_500.status(), Some(500));
  assert_eq!(real_500.body_text(), Some("internal server error"));
}

#[test]
fn perp_dexs_decodes_leading_null_wire_format() {
  let empty = PerpDexs.decode_response(200, b"[null]").unwrap();
  assert!(empty.is_empty());

  let missing_null = PerpDexs.decode_response(200, b"[]").unwrap_err();
  assert!(matches!(missing_null, DecodeError::Json(_)));
}

#[test]
fn all_mids_decodes_default_and_dex_responses() {
  let mids = AllMids
    .decode_response(200, br#"{"BTC":"100000.5"}"#)
    .unwrap();
  assert_eq!(mids.len(), 1);
  assert_eq!(mids[0].name().to_string(), "BTC");
  assert_eq!(mids[0].value().to_string(), "100000.5");

  let unknown = AllMidsWithDex::new("unknown")
    .decode_response(200, b"null")
    .unwrap();
  assert!(unknown.is_none());
}

#[test]
fn market_orders_fills_and_active_asset_data_ops_encode_and_weight() {
  let user = address!("0x563C175E6f11582f65D6d9E360A618699DEe14a9");
  let cloid = b128!("0x021300280100000000000000000000c7");
  let start = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
  let end = Timestamp::from_millisecond(1_700_003_600_000).unwrap();
  let range = TimeRange::between(start, end);

  let l2 = L2Book::new("BTC")
    .with_n_sig_figs(5)
    .with_mantissa(2)
    .encode_request()
    .unwrap();
  assert_eq!(l2.weight(), 2);
  assert_eq!(
    l2.body().as_str().unwrap(),
    r#"{"type":"l2Book","coin":"BTC","nSigFigs":5,"mantissa":2}"#
  );
  assert!(
    L2Book::new("UNKNOWN")
      .decode_response(200, b"null")
      .unwrap()
      .is_none()
  );

  let candles = CandleSnapshot::new("BTC", CandleInterval::OneMinute, range)
    .encode_request()
    .unwrap();
  assert_eq!(candles.weight(), 20);
  assert_eq!(
    candles.body().as_str().unwrap(),
    r#"{"type":"candleSnapshot","req":{"coin":"BTC","interval":"1m","startTime":1700000000000,"endTime":1700003600000}}"#
  );

  let open = OpenOrders::with_dex(user, "xyz").encode_request().unwrap();
  assert_eq!(open.weight(), 20);
  let open_json: serde_json::Value = serde_json::from_slice(open.body_bytes()).unwrap();
  assert_eq!(open_json["type"], "openOrders");
  assert_eq!(open_json["dex"], "xyz");

  let frontend_open = FrontendOpenOrders::new(user).encode_request().unwrap();
  assert_eq!(frontend_open.weight(), 20);
  let frontend_json: serde_json::Value =
    serde_json::from_slice(frontend_open.body_bytes()).unwrap();
  assert_eq!(frontend_json["type"], "frontendOpenOrders");
  assert!(frontend_json.get("dex").is_none());

  let hist = HistoricalOrders::new(user).encode_request().unwrap();
  assert_eq!(hist.weight(), 20);
  let hist_json: serde_json::Value = serde_json::from_slice(hist.body_bytes()).unwrap();
  assert_eq!(hist_json["type"], "historicalOrders");

  let by_oid = OrderStatus::by_oid(user, OrderId::new(123456))
    .encode_request()
    .unwrap();
  assert_eq!(by_oid.weight(), 2);
  let by_oid_json: serde_json::Value = serde_json::from_slice(by_oid.body_bytes()).unwrap();
  assert_eq!(by_oid_json["type"], "orderStatus");
  assert_eq!(by_oid_json["oid"], 123456);

  let by_cloid = OrderStatus::by_cloid(user, cloid).encode_request().unwrap();
  assert_eq!(by_cloid.weight(), 2);
  let by_cloid_json: serde_json::Value = serde_json::from_slice(by_cloid.body_bytes()).unwrap();
  assert_eq!(by_cloid_json["oid"], "0x021300280100000000000000000000c7");

  let unknown_status = OrderStatus::new(user, 1u64)
    .decode_response(200, br#"{"status":"unknownOid"}"#)
    .unwrap();
  assert!(unknown_status.is_unknown_oid());
  assert!(unknown_status.order().is_none());

  let fills = UserFills::new(user)
    .with_aggregate_by_time(true)
    .encode_request()
    .unwrap();
  assert_eq!(fills.weight(), 20);
  let fills_json: serde_json::Value = serde_json::from_slice(fills.body_bytes()).unwrap();
  assert_eq!(fills_json["type"], "userFills");
  assert_eq!(fills_json["aggregateByTime"], true);

  let fills_time = UserFillsByTime::new(user, range)
    .with_aggregate_by_time(false)
    .with_reversed(true)
    .encode_request()
    .unwrap();
  assert_eq!(fills_time.weight(), 20);
  let fills_time_json: serde_json::Value = serde_json::from_slice(fills_time.body_bytes()).unwrap();
  assert_eq!(fills_time_json["type"], "userFillsByTime");
  assert_eq!(fills_time_json["startTime"], 1_700_000_000_000_i64);
  assert_eq!(fills_time_json["endTime"], 1_700_003_600_000_i64);
  assert_eq!(fills_time_json["aggregateByTime"], false);
  assert_eq!(fills_time_json["reversed"], true);

  let twap = UserTwapSliceFills::new(user).encode_request().unwrap();
  assert_eq!(twap.weight(), 20);
  let twap_json: serde_json::Value = serde_json::from_slice(twap.body_bytes()).unwrap();
  assert_eq!(twap_json["type"], "userTwapSliceFills");

  let active = ActiveAssetData::new(user, "BTC").encode_request().unwrap();
  assert_eq!(active.weight(), 20);
  let active_json: serde_json::Value = serde_json::from_slice(active.body_bytes()).unwrap();
  assert_eq!(active_json["type"], "activeAssetData");
  assert_eq!(active_json["coin"], "BTC");
}

#[test]
fn account_portfolio_vault_staking_and_borrow_lend_ops_encode_and_weight() {
  let user = address!("0x563C175E6f11582f65D6d9E360A618699DEe14a9");
  let builder = address!("0x476fa87b4d3818f437f38f1263bee508d7672d82");
  let vault = address!("0xdfc24b077bc1425ad1dea75bcb6f8158e10df303");

  // userRole has weight 60 per Hyperliquid rate limits.
  let role_req = UserRole::new(user).encode_request().unwrap();
  assert_eq!(role_req.weight(), 60);
  let role_json: serde_json::Value = serde_json::from_slice(role_req.body_bytes()).unwrap();
  assert_eq!(role_json["type"], "userRole");
  assert_eq!(
    UserRole::new(user)
      .decode_response(200, br#"{"role":"user"}"#)
      .unwrap(),
    info::UserRole::User
  );

  let rate_limit = UserRateLimit::new(user).encode_request().unwrap();
  assert_eq!(rate_limit.weight(), 20);
  assert_eq!(
    serde_json::from_slice::<serde_json::Value>(rate_limit.body_bytes()).unwrap()["type"],
    "userRateLimit"
  );

  let fees = UserFees::new(user).encode_request().unwrap();
  assert_eq!(fees.weight(), 20);
  assert_eq!(
    serde_json::from_slice::<serde_json::Value>(fees.body_bytes()).unwrap()["type"],
    "userFees"
  );

  let abstraction = UserAbstraction::new(user).encode_request().unwrap();
  assert_eq!(abstraction.weight(), 20);
  assert_eq!(
    UserAbstraction::new(user)
      .decode_response(200, br#""unifiedAccount""#)
      .unwrap(),
    info::UserAbstraction::UnifiedAccount
  );

  let dex_abs = UserDexAbstraction::new(user).encode_request().unwrap();
  assert_eq!(dex_abs.weight(), 20);
  assert_eq!(
    UserDexAbstraction::new(user)
      .decode_response(200, b"true")
      .unwrap(),
    Some(true)
  );
  assert_eq!(
    UserDexAbstraction::new(user)
      .decode_response(200, b"null")
      .unwrap(),
    None
  );

  let star = UserStarState::new(user).encode_request().unwrap();
  assert_eq!(star.weight(), 20);
  assert!(
    UserStarState::new(user)
      .decode_response(200, br#"{"dexToState":[]}"#)
      .unwrap()
      .unwrap()
      .dex_to_state_ref()
      .is_empty()
  );
  assert_eq!(
    UserStarState::new(user)
      .decode_response(200, b"null")
      .unwrap(),
    None
  );

  let max_fee = MaxBuilderFee::new(user, builder).encode_request().unwrap();
  assert_eq!(max_fee.weight(), 20);
  let max_fee_json: serde_json::Value = serde_json::from_slice(max_fee.body_bytes()).unwrap();
  assert_eq!(max_fee_json["type"], "maxBuilderFee");
  assert_eq!(
    max_fee_json["builder"],
    "0x476fa87b4d3818f437f38f1263bee508d7672d82"
  );
  assert_eq!(
    MaxBuilderFee::new(user, builder)
      .decode_response(200, b"10")
      .unwrap(),
    info::BuilderFeeRate::new(10)
  );

  let approved = ApprovedBuilders::new(user).encode_request().unwrap();
  assert_eq!(approved.weight(), 20);
  assert_eq!(
    ApprovedBuilders::new(user)
      .decode_response(200, br#"["0x476fa87b4d3818f437f38f1263bee508d7672d82"]"#)
      .unwrap(),
    vec![builder]
  );

  let subs = SubAccounts::new(user).encode_request().unwrap();
  assert_eq!(subs.weight(), 20);
  assert!(
    SubAccounts::new(user)
      .decode_response(200, b"null")
      .unwrap()
      .is_none()
  );

  let referral = Referral::new(user).encode_request().unwrap();
  assert_eq!(referral.weight(), 20);
  assert_eq!(
    serde_json::from_slice::<serde_json::Value>(referral.body_bytes()).unwrap()["type"],
    "referral"
  );

  let portfolio = Portfolio::new(user).encode_request().unwrap();
  assert_eq!(portfolio.weight(), 20);
  assert!(
    Portfolio::new(user)
      .decode_response(200, b"[]")
      .unwrap()
      .is_empty()
  );

  let equities = UserVaultEquities::new(user).encode_request().unwrap();
  assert_eq!(equities.weight(), 20);
  assert!(
    UserVaultEquities::new(user)
      .decode_response(200, b"[]")
      .unwrap()
      .is_empty()
  );

  let vd_no_user = VaultDetails::new(vault).encode_request().unwrap();
  assert_eq!(vd_no_user.weight(), 20);
  let vd_no_user_json: serde_json::Value = serde_json::from_slice(vd_no_user.body_bytes()).unwrap();
  assert_eq!(vd_no_user_json["type"], "vaultDetails");
  assert!(vd_no_user_json.get("user").is_none());

  let vd_with_user = VaultDetails::with_user(vault, user)
    .encode_request()
    .unwrap();
  let vd_with_user_json: serde_json::Value =
    serde_json::from_slice(vd_with_user.body_bytes()).unwrap();
  assert_eq!(vd_with_user_json["type"], "vaultDetails");
  assert!(vd_with_user_json.get("user").is_some());
  assert!(
    VaultDetails::new(vault)
      .decode_response(200, b"null")
      .unwrap()
      .is_none()
  );

  for (req, expected_type) in [
    (
      Delegations::new(user).encode_request().unwrap(),
      "delegations",
    ),
    (
      DelegatorSummary::new(user).encode_request().unwrap(),
      "delegatorSummary",
    ),
    (
      DelegatorHistory::new(user).encode_request().unwrap(),
      "delegatorHistory",
    ),
    (
      DelegatorRewards::new(user).encode_request().unwrap(),
      "delegatorRewards",
    ),
    (
      BorrowLendUserState::new(user).encode_request().unwrap(),
      "borrowLendUserState",
    ),
  ] {
    assert_eq!(req.weight(), 20);
    assert_eq!(
      serde_json::from_slice::<serde_json::Value>(req.body_bytes()).unwrap()["type"],
      expected_type
    );
  }

  let reserve = BorrowLendReserveState::new(TokenIndex::new(0))
    .encode_request()
    .unwrap();
  assert_eq!(reserve.weight(), 20);
  assert_eq!(
    reserve.body().as_str().unwrap(),
    r#"{"type":"borrowLendReserveState","token":0}"#
  );
}
