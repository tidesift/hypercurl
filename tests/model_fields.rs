#![cfg(feature = "serde")]

use alloy_primitives::{Address, B128};
use hypercurl::{
  http::{Json, RawJson, Request, RequestData, ResponseData},
  info::{
    InfoRequest, MarketIdentifier, ParseMarketIdentifierError, SizeDecimals,
    perps::{self, GrowthMode, MarginMode, MarginTableId, MaxLeverage, PerpsMarketIdentifier},
    prediction::{
      self, OutcomeId, OutcomeMarketIdentifier, OutcomeSide, OutcomeSideTokenId,
      OutcomeTokenIdentifier, QuestionId, QuestionIdentifier,
    },
    spot::{self, EvmExtraWeiDecimals, SpotPairIdentifier, SpotPairIndex, TokenIndex, WeiDecimals},
  },
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::fmt::Debug;

fn assert_round_trip<T>(raw: Value, expected: T)
where
  T: DeserializeOwned + Serialize + PartialEq + Debug,
{
  let decoded: T = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(decoded, expected);
  assert_eq!(serde_json::to_value(decoded).unwrap(), raw);
}

fn overflow_at(mut raw: Value, pointer: &str) -> String {
  *raw.pointer_mut(pointer).unwrap() = json!("__u64_overflow__");
  serde_json::to_string(&raw)
    .unwrap()
    .replace("\"__u64_overflow__\"", "18446744073709551616")
}

#[test]
fn identifiers_preserve_their_wire_widths() {
  assert_round_trip(json!(u64::MAX), TokenIndex::new(u64::MAX));
  assert_round_trip(json!(u64::MAX), SpotPairIndex::new(u64::MAX));
  for value in [u64::from(u32::MAX), u64::from(u32::MAX) + 1, u64::MAX] {
    assert_round_trip(json!(value), OutcomeId::new(value));
    assert_round_trip(json!(value), QuestionId::new(value));
    assert_round_trip(json!(value), MarginTableId::new(value));
  }
  assert_eq!(u64::from(SpotPairIndex::from(42)), 42);
  assert_eq!(u64::from(OutcomeId::from(42)), 42);

  for invalid in ["-1", "18446744073709551616"] {
    assert!(serde_json::from_str::<OutcomeId>(invalid).is_err());
    assert!(serde_json::from_str::<QuestionId>(invalid).is_err());
    assert!(serde_json::from_str::<MarginTableId>(invalid).is_err());
  }
  assert!(serde_json::from_value::<TokenIndex>(json!(-1)).is_err());
}

#[test]
fn spot_indices_and_tuple_fields_use_large_numeric_values() {
  let large = u64::from(u32::MAX) + 1;
  let raw = json!({"tokens": [large, u64::MAX], "name": "@1", "index": large, "isCanonical": true});
  let pair: spot::PairMeta = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(
    pair.tokens(),
    &[TokenIndex::new(large), TokenIndex::new(u64::MAX)]
  );
  assert_eq!(pair.index(), SpotPairIndex::new(large));
  let meta: spot::Meta =
    serde_json::from_value(json!({"universe": [raw.clone()], "tokens": []})).unwrap();
  let _: &[spot::PairMeta] = meta.universe_ref();
  let _: triomphe::Arc<[spot::PairMeta]> = meta.into();
  assert_eq!(serde_json::to_value(pair).unwrap(), raw);

  let raw = json!([large, "0.1"]);
  let ratio: spot::TokenRatio = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(ratio.token(), TokenIndex::new(large));
  assert_eq!(serde_json::to_value(ratio).unwrap(), raw);
  let raw = json!([u64::MAX, "0.3"]);
  let available: spot::TokenToAvailableAfterMaintenance =
    serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(available.token(), TokenIndex::new(u64::MAX));
  assert_eq!(serde_json::to_value(available).unwrap(), raw);
}

#[test]
fn derivatives_widths_and_collateral_round_trip() {
  let raw = json!({
    "universe": [{"szDecimals": 255, "name": "BTC", "maxLeverage": 255, "marginTableId": u64::MAX}],
    "marginTables": [[u64::MAX, {"description": "tier", "marginTiers": [{"lowerBound": "0", "maxLeverage": 50}]}]],
    "collateralToken": u64::from(u32::MAX) + 1
  });
  let meta: perps::Meta = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(meta.universe()[0].sz_decimals(), SizeDecimals::new(u8::MAX));
  assert_eq!(meta.universe()[0].max_leverage(), MaxLeverage::new(u8::MAX));
  assert_eq!(
    meta.universe()[0].margin_table_id(),
    MarginTableId::new(u64::MAX)
  );
  assert_eq!(meta.margin_tables()[0].id(), MarginTableId::new(u64::MAX));
  assert_eq!(
    meta.margin_tables()[0].margin_tiers_ref()[0].max_leverage(),
    MaxLeverage::new(50)
  );
  let collateral = TokenIndex::new(u64::from(u32::MAX) + 1);
  assert_eq!(meta.collateral_token(), collateral);
  assert_eq!(serde_json::to_value(&meta).unwrap(), raw);
  assert_eq!(meta.into_parts().2, collateral);

  for field in ["szDecimals", "maxLeverage"] {
    let mut invalid = raw.clone();
    invalid["universe"][0][field] = json!(256);
    assert!(serde_json::from_value::<perps::Meta>(invalid).is_err());
  }
  let mut invalid = raw.clone();
  invalid["marginTables"][0][1]["marginTiers"][0]["maxLeverage"] = json!(256);
  assert!(serde_json::from_value::<perps::Meta>(invalid).is_err());
  for pointer in ["/universe/0/marginTableId", "/marginTables/0/0"] {
    let mut invalid = raw.clone();
    *invalid.pointer_mut(pointer).unwrap() = json!(-1);
    assert!(serde_json::from_value::<perps::Meta>(invalid).is_err());
    assert!(serde_json::from_str::<perps::Meta>(&overflow_at(raw.clone(), pointer)).is_err());
  }
}

#[test]
fn outcome_question_and_raw_side_token_round_trip() {
  let raw = json!({"outcome": u64::MAX, "name": "outcome", "description": "",
    "sideSpecs": [{"name": "yes", "token": u64::MAX}, {"name": "no"}], "quoteToken": "USDC"});
  let outcome: prediction::Outcome = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(outcome.outcome(), OutcomeId::new(u64::MAX));
  assert_eq!(
    outcome.side_specs_ref()[0].token(),
    Some(OutcomeSideTokenId::new(u64::MAX))
  );
  assert_eq!(outcome.side_specs_ref()[1].token(), None);
  assert_eq!(serde_json::to_value(outcome).unwrap(), raw);
  assert!(
    serde_json::from_str::<prediction::Outcome>(&overflow_at(raw.clone(), "/outcome")).is_err()
  );
  let mut invalid = raw;
  invalid["outcome"] = json!(-1);
  assert!(serde_json::from_value::<prediction::Outcome>(invalid).is_err());

  for field in ["active", "settled"] {
    let raw = json!({field: u64::MAX});
    let question: QuestionIdentifier = serde_json::from_value(raw.clone()).unwrap();
    match &question {
      QuestionIdentifier::Active(id) => assert_eq!(id.active(), QuestionId::new(u64::MAX)),
      QuestionIdentifier::Settled(id) => assert_eq!(id.settled(), QuestionId::new(u64::MAX)),
    }
    assert_eq!(serde_json::to_value(question).unwrap(), raw);
    assert!(serde_json::from_value::<QuestionIdentifier>(json!({field: -1})).is_err());
    assert!(
      serde_json::from_str::<QuestionIdentifier>(&overflow_at(raw, &format!("/{field}"))).is_err()
    );
  }
}

#[test]
fn evm_decimal_delta_accepts_signed_i8_range() {
  for decimals in [-128, 127] {
    let raw = json!({"address": "0x0000000000000000000000000000000000000001", "evm_extra_wei_decimals": decimals});
    let contract: spot::EvmContract = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(i32::from(contract.extra_wei_decimals().value()), decimals);
    assert_eq!(serde_json::to_value(contract).unwrap(), raw);
  }
  for decimals in [-129, 128] {
    let raw = json!({"address": "0x0000000000000000000000000000000000000001", "evm_extra_wei_decimals": decimals});
    assert!(serde_json::from_value::<spot::EvmContract>(raw).is_err());
  }
}

#[test]
fn asset_to_tuple_serde_is_available_without_http() {
  let raw = json!(["BTC", "1.25"]);
  let mapping: perps::AssetTo<String> = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(mapping.asset(), "BTC");
  assert_eq!(mapping.to(), "1.25");
  assert_eq!(serde_json::to_value(mapping).unwrap(), raw);
}

#[test]
fn numeric_domains_are_transparent_at_integer_boundaries() {
  const SIZE: SizeDecimals = SizeDecimals::new(0);
  const VALUE: u8 = SIZE.value();
  assert_eq!(VALUE, 0);
  assert_round_trip(json!(u8::MAX), SizeDecimals::new(u8::MAX));
  assert_round_trip(json!(u8::MAX), WeiDecimals::new(u8::MAX));
  assert_round_trip(json!(u8::MAX), MaxLeverage::new(u8::MAX));
  assert_round_trip(json!(i8::MIN), EvmExtraWeiDecimals::new(i8::MIN));
  assert_round_trip(json!(i8::MAX), EvmExtraWeiDecimals::new(i8::MAX));
  assert_round_trip(json!(u64::MAX), OutcomeSideTokenId::new(u64::MAX));
  assert_eq!(u8::from(SizeDecimals::from(42)), 42);
  assert_eq!(u8::from(WeiDecimals::from(42)), 42);
  assert_eq!(u8::from(MaxLeverage::from(42)), 42);
  assert_eq!(i8::from(EvmExtraWeiDecimals::from(-5_i8)), -5);
  assert_eq!(u64::from(OutcomeSideTokenId::from(42)), 42);
  assert!(serde_json::from_value::<SizeDecimals>(json!(256)).is_err());
  assert!(serde_json::from_value::<WeiDecimals>(json!(256)).is_err());
  assert!(serde_json::from_value::<MaxLeverage>(json!(256)).is_err());
  assert!(serde_json::from_value::<EvmExtraWeiDecimals>(json!(-129)).is_err());
  assert!(serde_json::from_value::<EvmExtraWeiDecimals>(json!(128)).is_err());
  assert!(serde_json::from_value::<OutcomeSideTokenId>(json!(-1)).is_err());
}

#[test]
fn spot_token_decimal_getters_keep_flattened_and_nested_shapes() {
  let raw = json!({"name": "TEST", "szDecimals": 255, "weiDecimals": 7,
    "index": 1, "tokenId": "0x00000000000000000000000000000001", "isCanonical": true,
    "evmContract": {"address": "0x0000000000000000000000000000000000000001", "evm_extra_wei_decimals": -5},
    "deployerTradingFeeShare": "0"});
  let token: spot::TokenInfo = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(token.sz_decimals(), SizeDecimals::new(255));
  assert_eq!(token.wei_decimals(), WeiDecimals::new(7));
  assert_eq!(
    token.evm_contract().unwrap().extra_wei_decimals(),
    EvmExtraWeiDecimals::new(-5)
  );
  assert_eq!(serde_json::to_value(token).unwrap(), raw);

  let raw = json!({"token": 1, "spec": {"name": "TEST", "szDecimals": 3, "weiDecimals": 8},
    "deployerTradingFeeShare": "0", "spots": [], "hyperliquidityGenesisBalance": "0",
    "totalGenesisBalanceWei": "0", "userGenesisBalances": [],
    "existingTokenGenesisBalances": [], "blacklistUsers": []});
  let state: spot::TokenDeployState = serde_json::from_value(raw.clone()).unwrap();
  let spec: &spot::TokenSpecification = state.token_specification();
  assert_eq!(spec.sz_decimals(), SizeDecimals::new(3));
  assert_eq!(spec.wei_decimals(), WeiDecimals::new(8));
  assert_eq!(serde_json::to_value(state).unwrap(), raw);
}

#[test]
fn outcome_side_token_handles_missing_null_and_numeric_values() {
  for raw in [json!({"name": "no"}), json!({"name": "no", "token": null})] {
    let side: prediction::SideSpecification = serde_json::from_value(raw).unwrap();
    assert_eq!(side.token(), None);
    assert_eq!(serde_json::to_value(side).unwrap(), json!({"name": "no"}));
  }
  for token in [0, u64::MAX] {
    let raw = json!({"name": "yes", "token": token});
    let side: prediction::SideSpecification = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(side.token(), Some(OutcomeSideTokenId::new(token)));
    assert_eq!(serde_json::to_value(side).unwrap(), raw);
  }

  let limits: prediction::OutcomeDeployerLimits = serde_json::from_value(json!({
    "nDailyOutcomesRemaining": u64::MAX, "nActiveOutcomesRemaining": u64::MAX
  }))
  .unwrap();
  let daily: u64 = limits.n_daily_outcomes_remaining();
  let active: u64 = limits.n_active_outcomes_remaining();
  assert_eq!((daily, active), (u64::MAX, u64::MAX));
}

#[test]
fn utc_timestamp_fields_round_trip_without_offset_and_reject_z() {
  let raw = json!({
    "universe": [{
      "szDecimals": 4,
      "name": "xyz:XYZ100",
      "maxLeverage": 30,
      "marginTableId": 30,
      "lastGrowthModeChangeTime": "2026-02-01T17:33:54.21411365",
      "lastFeeScaleChangeTime": "2025-11-23T17:37:10.033211662"
    }],
    "marginTables": [],
    "collateralToken": 0
  });
  let meta: perps::Meta = serde_json::from_value(raw.clone()).unwrap();
  let asset = &meta.universe()[0];
  let growth_ts: jiff::Timestamp = asset.last_growth_mode_change_time().unwrap();
  let fee_ts: jiff::Timestamp = asset.last_fee_scale_change_time().unwrap();
  assert_eq!(growth_ts.to_string(), "2026-02-01T17:33:54.21411365Z");
  assert_eq!(fee_ts.to_string(), "2025-11-23T17:37:10.033211662Z");
  assert_eq!(serde_json::to_value(&meta).unwrap(), raw);

  let mut with_z = raw;
  with_z["universe"][0]["lastFeeScaleChangeTime"] = json!("2025-11-23T17:37:10.033211662Z");
  assert!(serde_json::from_value::<perps::Meta>(with_z).is_err());

  let token_raw = json!({
    "name": "USDC",
    "maxSupply": "1000000000000.0",
    "totalSupply": "1.0",
    "circulatingSupply": "1.0",
    "szDecimals": 8,
    "weiDecimals": 0,
    "midPx": "1.0",
    "markPx": "1.0",
    "prevDayPx": "1.0",
    "seededUsdc": "0.0",
    "nonCirculatingUserBalances": [],
    "futureEmissions": "0.0"
  });
  let details: spot::TokenDetails = serde_json::from_value(token_raw.clone()).unwrap();
  assert_eq!(details.deploy_time(), None);
  assert_eq!(serde_json::to_value(&details).unwrap(), token_raw);
}

#[test]
fn market_identifiers_validate_strictly_and_round_trip() {
  const PURR: SpotPairIdentifier = SpotPairIdentifier::PURR_USDC;
  const PAIR_107: SpotPairIdentifier = SpotPairIdentifier::from_index(SpotPairIndex::new(107));
  assert_eq!(PURR.id(), SpotPairIndex::PURR_USDC);
  assert_eq!(PAIR_107.id(), SpotPairIndex::new(107));
  assert_eq!(PURR.to_string(), "PURR/USDC");
  assert_eq!(PAIR_107.to_string(), "@107");
  assert_round_trip(json!("PURR/USDC"), PURR);
  assert_round_trip(json!("@107"), PAIR_107);
  assert_round_trip(
    json!(format!("@{}", u64::MAX)),
    SpotPairIdentifier::from_index(SpotPairIndex::new(u64::MAX)),
  );
  for invalid in [
    "",
    "@",
    "@0",
    "@01",
    "@abc",
    "@-1",
    "@18446744073709551616",
    "BTC",
    "HYPE/USDC",
  ] {
    assert!(invalid.parse::<SpotPairIdentifier>().is_err(), "{invalid}");
    assert!(
      serde_json::from_value::<SpotPairIdentifier>(json!(invalid)).is_err(),
      "{invalid}"
    );
  }
  assert!(serde_json::from_value::<SpotPairIdentifier>(json!(107)).is_err());

  const OUTCOME_MKT: OutcomeMarketIdentifier =
    OutcomeId::new(45941).market_identifier(OutcomeSide::No);
  const OUTCOME_TOK: OutcomeTokenIdentifier =
    OutcomeId::new(45941).token_identifier(OutcomeSide::Yes);
  assert_eq!(
    OUTCOME_MKT.decode(),
    (OutcomeId::new(45941), OutcomeSide::No)
  );
  assert_eq!(
    OUTCOME_TOK.decode(),
    (OutcomeId::new(45941), OutcomeSide::Yes)
  );
  assert_eq!(OUTCOME_MKT.to_string(), "#459411");
  assert_eq!(OUTCOME_TOK.to_string(), "+459410");
  assert_round_trip(
    json!("#0"),
    OutcomeId::new(0).market_identifier(OutcomeSide::Yes),
  );
  assert_round_trip(
    json!("#1"),
    OutcomeId::new(0).market_identifier(OutcomeSide::No),
  );
  assert_round_trip(json!("#459411"), OUTCOME_MKT);
  assert_round_trip(
    json!("+0"),
    OutcomeId::new(0).token_identifier(OutcomeSide::Yes),
  );
  assert_round_trip(json!("+459410"), OUTCOME_TOK);
  for invalid in ["", "#", "#00", "#01", "#12", "#abc", "+10", "@10"] {
    assert!(
      invalid.parse::<OutcomeMarketIdentifier>().is_err(),
      "{invalid}"
    );
    assert!(
      serde_json::from_value::<OutcomeMarketIdentifier>(json!(invalid)).is_err(),
      "{invalid}"
    );
  }
  for invalid in ["", "+", "+00", "+01", "+12", "+abc", "#10", "@10"] {
    assert!(
      invalid.parse::<OutcomeTokenIdentifier>().is_err(),
      "{invalid}"
    );
    assert!(
      serde_json::from_value::<OutcomeTokenIdentifier>(json!(invalid)).is_err(),
      "{invalid}"
    );
  }

  let btc: PerpsMarketIdentifier = "BTC".parse().unwrap();
  let hip3: PerpsMarketIdentifier = "xyz:AAPL".parse().unwrap();
  let colon_in_coin: PerpsMarketIdentifier = "tndex:A B:C".parse().unwrap();
  assert_eq!(btc, "BTC");
  assert_eq!(hip3.to_string(), "xyz:AAPL");
  assert_eq!(hip3.split_dex(), (Some("xyz"), "AAPL"));
  assert_eq!(colon_in_coin.split_dex(), (Some("tndex"), "A B:C"));
  for invalid in ["", "@1", "#10", "+10", "PURR/USDC", ":AAPL", "xyz:"] {
    assert!(
      invalid.parse::<PerpsMarketIdentifier>().is_err(),
      "{invalid}"
    );
  }

  assert_round_trip(json!("PURR/USDC"), MarketIdentifier::Spot(PURR));
  assert_round_trip(json!("@107"), MarketIdentifier::Spot(PAIR_107));
  assert_round_trip(json!("#459411"), MarketIdentifier::Outcome(OUTCOME_MKT));
  assert_round_trip(json!("xyz:AAPL"), MarketIdentifier::Perps(hip3));
  assert!(matches!(
    "".parse::<MarketIdentifier>(),
    Err(ParseMarketIdentifierError::Empty)
  ));
  assert!(matches!(
    "@abc".parse::<MarketIdentifier>(),
    Err(ParseMarketIdentifierError::Spot(_))
  ));
  assert!(matches!(
    "@0".parse::<MarketIdentifier>(),
    Err(ParseMarketIdentifierError::Spot(_))
  ));
  assert!(matches!(
    "#12".parse::<MarketIdentifier>(),
    Err(ParseMarketIdentifierError::Outcome(_))
  ));
  assert!(matches!(
    ":BTC".parse::<MarketIdentifier>(),
    Err(ParseMarketIdentifierError::Perps(_))
  ));
  assert!(matches!(
    "+10".parse::<MarketIdentifier>(),
    Err(ParseMarketIdentifierError::Perps(_))
  ));
}

#[test]
fn spot_clearinghouse_state_omits_none_optional_arrays() {
  let raw = json!({"balances": []});
  let state: spot::ClearinghouseState = serde_json::from_value(raw.clone()).unwrap();
  assert!(state.evm_escrows().is_none());
  assert!(state.token_to_portfolio_borrow_ratio().is_none());
  assert!(state.token_to_portfolio_supply_ratio().is_none());
  assert!(state.token_to_available_after_maintenance().is_none());
  assert_eq!(serde_json::to_value(&state).unwrap(), raw);
}

#[test]
fn question_identifier_manual_serde_validates_conflicts_and_unknown_fields() {
  let active: QuestionIdentifier = serde_json::from_value(json!({"active": 823})).unwrap();
  let active_copy: QuestionIdentifier = active;
  assert_eq!(active_copy.id(), QuestionId::new(823));
  assert_eq!(
    serde_json::to_value(active_copy).unwrap(),
    json!({"active": 823})
  );

  let settled: QuestionIdentifier = serde_json::from_value(json!({"settled": 19})).unwrap();
  assert_eq!(settled.id(), QuestionId::new(19));
  assert_eq!(
    serde_json::to_value(settled).unwrap(),
    json!({"settled": 19})
  );

  assert!(serde_json::from_value::<QuestionIdentifier>(json!({})).is_err());
  assert!(
    serde_json::from_value::<QuestionIdentifier>(json!({"active": 1, "settled": 2})).is_err()
  );
  assert!(serde_json::from_str::<QuestionIdentifier>(r#"{"active":1,"active":2}"#).is_err());
  assert!(serde_json::from_str::<QuestionIdentifier>(r#"{"settled":1,"settled":2}"#).is_err());

  let with_extra =
    serde_json::from_value::<QuestionIdentifier>(json!({"active": 5, "extra": true}));
  if cfg!(feature = "strict-serde") {
    assert!(with_extra.is_err());
  } else {
    assert_eq!(with_extra.unwrap().id(), QuestionId::new(5));
  }
}

#[test]
fn growth_mode_and_margin_mode_round_trip_all_variants() {
  for (raw, expected, text) in [
    (json!("enabled"), GrowthMode::Enabled, "enabled"),
    (json!("disabled"), GrowthMode::Disabled, "disabled"),
  ] {
    assert_round_trip(raw, expected);
    assert_eq!(expected.as_str(), text);
    assert_eq!(expected.to_string(), text);
  }
  assert!(serde_json::from_value::<GrowthMode>(json!("unknown")).is_err());

  for (raw, expected, text) in [
    (json!("normal"), MarginMode::Normal, "normal"),
    (
      json!("strictIsolated"),
      MarginMode::StrictIsolated,
      "strictIsolated",
    ),
    (json!("noCross"), MarginMode::NoCross, "noCross"),
  ] {
    assert_round_trip(raw, expected);
    assert_eq!(expected.as_str(), text);
    assert_eq!(expected.to_string(), text);
  }
  assert!(serde_json::from_value::<MarginMode>(json!("unknown")).is_err());
}

#[test]
fn info_request_variants_serialize_cleanly_and_match_static_fast_paths() {
  let user: Address = "0x051dbfc562d44e4a01ebb986da35a47ab4f346db"
    .parse()
    .unwrap();
  let token_id: B128 = "0x6d1e7cde53ba9467b783cb7c530ce054".parse().unwrap();

  let static_cases = [
    InfoRequest::Meta(None),
    InfoRequest::MetaAndAssetCtxs(None),
    InfoRequest::PerpDexs,
    InfoRequest::SpotMeta,
    InfoRequest::SpotMetaAndAssetCtxs,
    InfoRequest::SpotPairDeployAuctionStatus,
    InfoRequest::PerpDeployAuctionStatus,
    InfoRequest::OutcomeTemplates,
    InfoRequest::OutcomeMeta,
    InfoRequest::AllMids(None),
  ];
  for req in static_cases {
    let static_json = req.as_static_json().expect("expected static json");
    assert_eq!(serde_json::to_string(&req).unwrap(), static_json);
    assert_eq!(
      serde_json::to_value(req).unwrap(),
      json!({"type": req.request_type()})
    );
  }

  assert_eq!(
    serde_json::to_value(InfoRequest::Meta(Some("xyz"))).unwrap(),
    json!({"type": "meta", "dex": "xyz"})
  );
  assert_eq!(
    serde_json::to_value(InfoRequest::MetaAndAssetCtxs(Some("gato"))).unwrap(),
    json!({"type": "metaAndAssetCtxs", "dex": "gato"})
  );
  assert_eq!(
    serde_json::to_value(InfoRequest::AllMids(Some(""))).unwrap(),
    json!({"type": "allMids", "dex": ""})
  );
  assert_eq!(
    serde_json::to_value(InfoRequest::SpotDeployState(user)).unwrap(),
    json!({"type": "spotDeployState", "user": "0x051dbfc562d44e4a01ebb986da35a47ab4f346db"})
  );
  assert_eq!(
    serde_json::to_value(InfoRequest::SpotClearinghouseState(user)).unwrap(),
    json!({"type": "spotClearinghouseState", "user": "0x051dbfc562d44e4a01ebb986da35a47ab4f346db"})
  );
  assert_eq!(
    serde_json::to_value(InfoRequest::SettledOutcome(OutcomeId::new(10970))).unwrap(),
    json!({"type": "settledOutcome", "outcome": 10970})
  );
  assert_eq!(
    serde_json::to_value(InfoRequest::OutcomeDeployerLimits("out")).unwrap(),
    json!({"type": "outcomeDeployerLimits", "venue": "out"})
  );
  assert_eq!(
    serde_json::to_value(InfoRequest::TokenDetails(token_id)).unwrap(),
    json!({"type": "tokenDetails", "tokenId": "0x6d1e7cde53ba9467b783cb7c530ce054"})
  );
  assert_eq!(
    serde_json::to_value(InfoRequest::IsVip(user)).unwrap(),
    json!({"type": "isVip", "user": "0x051dbfc562d44e4a01ebb986da35a47ab4f346db"})
  );

  let injection_payload = r#"foo","injected":true,"x":""#;
  let escaped = InfoRequest::AllMids(Some(injection_payload));
  assert!(escaped.as_static_json().is_none());
  let serialized = serde_json::to_value(escaped).unwrap();
  assert_eq!(serialized.as_object().unwrap().len(), 2);
  assert_eq!(serialized["type"], "allMids");
  assert_eq!(serialized["dex"], injection_payload);

  assert!(escaped.is_all_mids());
  assert_eq!(
    escaped.try_unwrap_all_mids().unwrap(),
    Some(injection_payload)
  );
}

#[test]
fn http_request_wrapper_supports_custom_headers_uri_and_node_bodies() {
  let req = Request::post(InfoRequest::SpotMeta)
    .with_uri("http://127.0.0.1:3001/info".parse().unwrap())
    .with_header(
      http::header::HeaderName::from_static("x-api-key"),
      http::header::HeaderValue::from_static("node-secret"),
    );
  assert_eq!(req.method(), http::Method::POST);
  assert_eq!(req.uri(), "http://127.0.0.1:3001/info");
  assert_eq!(req.headers().get("x-api-key").unwrap(), "node-secret");
  assert_eq!(req.body().as_inner(), &InfoRequest::SpotMeta);

  let mapped = req.map_data(|_| RawJson::new(r#"{"type":"liquidatable"}"#));
  assert_eq!(mapped.uri(), "http://127.0.0.1:3001/info");
  assert_eq!(mapped.headers().get("x-api-key").unwrap(), "node-secret");
  assert_eq!(
    mapped.into_inner().into_inner(),
    r#"{"type":"liquidatable"}"#
  );

  let custom = Request::json(json!({"type": "liquidatable", "custom": 1}));
  assert_eq!(
    serde_json::to_value(custom.body()).unwrap(),
    json!({"type": "liquidatable", "custom": 1})
  );
  let raw = Request::raw(r#"{"type":"liquidatable"}"#);
  assert_eq!(
    raw.body().as_inner().as_inner(),
    &r#"{"type":"liquidatable"}"#
  );
  let data = RequestData::new(InfoRequest::PerpDexs);
  assert_eq!(
    serde_json::to_value(&data).unwrap(),
    json!({"type": "perpDexs"})
  );

  let wrapped: ResponseData<Json<Value>> =
    serde_json::from_value(json!({"customNodeField": 42})).unwrap();
  assert_eq!(wrapped.as_inner().as_inner()["customNodeField"], 42);
  assert_eq!(
    serde_json::to_value(&wrapped).unwrap(),
    json!({"customNodeField": 42})
  );
}

#[test]
fn copy_and_equality_semantics() {
  let limits: prediction::OutcomeDeployerLimits = serde_json::from_value(json!({
    "nDailyOutcomesRemaining": 10,
    "nActiveOutcomesRemaining": 20
  }))
  .unwrap();
  let limits_copy: prediction::OutcomeDeployerLimits = limits;
  assert_eq!(limits, limits_copy);

  let spot_meta: spot::Meta =
    serde_json::from_value(json!({"universe": [], "tokens": []})).unwrap();
  assert_eq!(spot_meta, spot_meta.clone());
  let (universe, tokens) = spot_meta.into_parts();
  assert!(universe.is_empty() && tokens.is_empty());
}
