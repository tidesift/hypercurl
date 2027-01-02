#![cfg(feature = "serde")]
// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use alloy_primitives::{Address, B128, B256};
use hypercurl::{
  Decimal, ImmutableSlice,
  error::{ParseDecimalError, ParseMarketIdentifierError, ParseSpotMarketIdentifierError},
  http::{Json, RawJson, Request, RequestData, ResponseData},
  info::{
    AccountClassTransferDelta, ActivateDexAbstractionDelta, AllMids, BorrowLendDelta,
    BorrowLendOperation, CStakingTransferDelta, ClearinghouseStateRequest, DeployGasAuctionDelta,
    DeployerFeeScale, DepositDelta, FundingHistoryRequest, InfoRequest, InternalTransferDelta,
    LedgerUpdate, LiquidatedPosition, LiquidationDelta, LiquidationLeverageType, MarketIdentifier,
    NonFundingLedgerDelta, RewardsClaimDelta, SendDelta, SizeDecimals, SpotGenesisDelta,
    SpotTransferDelta, SubAccountTransferDelta, TimeRange, TokenSymbol, TransferDex,
    UserFundingRequest, UserNonFundingLedgerUpdate, UserNonFundingLedgerUpdatesRequest,
    VaultCreateDelta, VaultDepositDelta, VaultDistributionDelta, VaultLeaderCommissionDelta,
    VaultWithdrawDelta, WithdrawDelta,
    perps::{
      self, Annotation, AssetPosition, Category, ClearinghouseState, CoinCategory,
      CoinConciseAnnotation, CoinOiCap, CoinPredictedFundings, ConciseAnnotation, CrossLeverage,
      CumulativeFunding, Dex, DexLimits, DexName, FundingClamp, FundingDelta, FundingHistory,
      FundingInterestRate, FundingIntervalHours, FundingMultiplier, FundingVenue, GrowthMode,
      IsolatedLeverage, Leverage, MarginMode, MarginSummary, MarginTable, MarginTableEntry,
      MarginTableId, MaxLeverage, PerpDexIndex, PerpsMarketIdentifier, PerpsMarketIndex, Position,
      PositionLeverage, PredictedFunding, StreamingOiCap, SubDeployerFunction, SubDeployerGrant,
      SubDeployerGrantOperation, SubDeployerPermission, SubDeployerTarget, UserFundingUpdate,
      VenuePredictedFunding,
    },
    prediction::{
      self, DescriptionText, OutcomeBalanceIdentifier, OutcomeId, OutcomeMarketIdentifier,
      OutcomeSide, OutcomeSideTokenId, OutcomeSubDeployerGrant, OutcomeSubDeployerOperation,
      OutcomeTokenIdentifier, QuestionId, QuestionIdentifier, TemplateId, TemplatedText,
      ValueFormat, VenueName,
    },
    spot::{
      self, DeployerTradingFeeShare, EvmExtraWeiDecimals, SpotMarketIdentifier, SpotPairIdentifier,
      SpotPairIndex, TokenIndex, WeiDecimals,
    },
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
  let _: ImmutableSlice<spot::PairMeta> = meta.into();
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
    meta.margin_tables()[0].table().margin_tiers_ref()[0].max_leverage(),
    MaxLeverage::new(50)
  );
  assert_eq!(meta.margin_tables()[0].table().description_ref(), "tier");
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
fn perp_array_kv_newtypes_round_trip_without_http() {
  let market: PerpsMarketIdentifier = "xyz:AAPL".parse().unwrap();
  let cap = Decimal::try_from("200000000.0").unwrap();

  let streaming_raw = json!(["xyz:AAPL", "200000000.0"]);
  let streaming: StreamingOiCap = serde_json::from_value(streaming_raw.clone()).unwrap();
  assert_eq!(streaming.asset(), &market);
  assert_eq!(streaming.oi_cap(), &cap);
  assert_eq!(
    StreamingOiCap::from((market.clone(), cap)),
    StreamingOiCap::new(market.clone(), cap)
  );
  assert_eq!(
    <(PerpsMarketIdentifier, Decimal)>::from(streaming.clone()),
    (market.clone(), cap)
  );
  assert_eq!(streaming.clone().into_asset(), market);
  assert_eq!(streaming.clone().into_oi_cap(), cap);
  assert_eq!(serde_json::to_value(streaming).unwrap(), streaming_raw);

  let mult_raw = json!(["xyz:AAPL", "0.5"]);
  let mult: FundingMultiplier = serde_json::from_value(mult_raw.clone()).unwrap();
  assert_eq!(mult.asset(), "xyz:AAPL");
  assert_eq!(mult.multiplier(), &Decimal::try_from("0.5").unwrap());
  assert_eq!(serde_json::to_value(mult).unwrap(), mult_raw);

  let rate_raw = json!(["mkts:BVIV", "-0.00280339"]);
  let rate: FundingInterestRate = serde_json::from_value(rate_raw.clone()).unwrap();
  assert_eq!(rate.asset(), "mkts:BVIV");
  assert_eq!(rate.rate(), &Decimal::try_from("-0.00280339").unwrap());
  assert_eq!(serde_json::to_value(rate).unwrap(), rate_raw);

  let clamp_raw = json!(["para:10Y", "0.005"]);
  let clamp: FundingClamp = serde_json::from_value(clamp_raw.clone()).unwrap();
  assert_eq!(clamp.asset(), "para:10Y");
  assert_eq!(clamp.clamp(), &Decimal::try_from("0.005").unwrap());
  assert_eq!(serde_json::to_value(clamp).unwrap(), clamp_raw);

  let coin_oi_raw = json!(["xyz:AAPL", "200000000.0"]);
  let coin_oi: CoinOiCap = serde_json::from_value(coin_oi_raw.clone()).unwrap();
  assert_eq!(coin_oi.coin(), &market);
  assert_eq!(coin_oi.oi_cap(), &cap);
  assert_eq!(coin_oi.clone().into_coin(), market);
  assert_eq!(coin_oi.clone().into_oi_cap(), cap);
  assert_eq!(coin_oi.clone().into_parts(), (market, cap));
  assert_eq!(serde_json::to_value(coin_oi).unwrap(), coin_oi_raw);

  assert!(
    serde_json::from_value::<CoinOiCap>(json!({"coin": "xyz:AAPL", "oiCap": "1.0"})).is_err()
  );
  assert!(serde_json::from_value::<CoinOiCap>(json!(["xyz:AAPL", 1.0])).is_err());
  assert!(serde_json::from_value::<CoinOiCap>(json!(["@107", "1.0"])).is_err());
}

#[test]
fn perp_dex_limits_round_trips_and_validates_wire_shape() {
  let raw: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpDexLimits.json"
  ))
  .unwrap();
  let limits: DexLimits = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(
    limits.total_oi_cap(),
    &Decimal::try_from("10000000000.0").unwrap()
  );
  assert_eq!(
    limits.oi_sz_cap_per_perp(),
    &Decimal::try_from("20000000000.0").unwrap()
  );
  assert_eq!(
    limits.max_transfer_ntl(),
    &Decimal::try_from("3000000000.0").unwrap()
  );
  assert_eq!(
    limits.coin_to_oi_cap().len(),
    limits.coin_to_oi_cap_ref().len()
  );
  assert_eq!(limits.coin_to_oi_cap_ref()[0].coin(), "xyz:AAOI");
  assert_eq!(
    limits.coin_to_oi_cap_ref()[0].oi_cap(),
    &Decimal::try_from("25000000.0").unwrap()
  );
  assert_eq!(serde_json::to_value(&limits).unwrap(), raw);

  let wrapped: ResponseData<Option<DexLimits>> = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(wrapped.as_inner().as_ref(), Some(&limits));
  assert_eq!(serde_json::to_value(&wrapped).unwrap(), raw);

  let missing: ResponseData<Option<DexLimits>> = serde_json::from_value(json!(null)).unwrap();
  assert!(missing.as_inner().is_none());
  assert_eq!(serde_json::to_value(&missing).unwrap(), json!(null));

  let empty_raw = json!({
    "totalOiCap": "10000000.0",
    "oiSzCapPerPerp": "5000000.0",
    "maxTransferNtl": "1000000.0",
    "coinToOiCap": []
  });
  let empty: DexLimits = serde_json::from_value(empty_raw.clone()).unwrap();
  assert!(empty.coin_to_oi_cap_ref().is_empty());
  assert_eq!(serde_json::to_value(&empty).unwrap(), empty_raw);

  let mut numeric_cap = empty_raw.clone();
  numeric_cap["totalOiCap"] = json!(10000000.0);
  assert!(serde_json::from_value::<DexLimits>(numeric_cap).is_err());

  let mut extra_field = empty_raw;
  extra_field["unexpected"] = json!(true);
  let extra_result = serde_json::from_value::<DexLimits>(extra_field);
  if cfg!(feature = "strict-serde") {
    assert!(extra_result.is_err());
  } else {
    assert_eq!(extra_result.unwrap(), empty);
  }
}

#[test]
fn perp_annotation_and_categories_round_trip_and_share_category_type() {
  use std::collections::HashMap;

  let full_raw = json!({
    "category": "stocks",
    "description": "Tesla, Inc.",
    "displayName": "TSLA",
    "keywords": ["tesla", "ev"]
  });
  let full: Annotation = serde_json::from_value(full_raw.clone()).unwrap();
  assert_eq!(full.category(), "stocks");
  assert_eq!(full.category_ref(), "stocks");
  assert_eq!(full.description(), "Tesla, Inc.");
  assert_eq!(full.description_ref(), "Tesla, Inc.");
  assert_eq!(full.display_name_ref(), Some("TSLA"));
  assert_eq!(full.keywords().unwrap().len(), 2);
  assert_eq!(full.keywords_ref(), ["tesla", "ev"]);
  assert_eq!(serde_json::to_value(&full).unwrap(), full_raw);

  let wrapped_full: ResponseData<Option<Annotation>> =
    serde_json::from_value(full_raw.clone()).unwrap();
  assert_eq!(wrapped_full.as_inner().as_ref(), Some(&full));
  assert_eq!(serde_json::to_value(&wrapped_full).unwrap(), full_raw);

  let missing: ResponseData<Option<Annotation>> = serde_json::from_value(json!(null)).unwrap();
  assert!(missing.as_inner().is_none());
  assert_eq!(serde_json::to_value(&missing).unwrap(), json!(null));

  let minimal_raw = json!({
    "category": "FX",
    "description": "Euro"
  });
  let minimal: Annotation = serde_json::from_value(minimal_raw.clone()).unwrap();
  assert_eq!(minimal.category(), "FX");
  assert_eq!(minimal.display_name(), None);
  assert_eq!(minimal.display_name_ref(), None);
  assert!(minimal.keywords().is_none());
  assert!(minimal.keywords_ref().is_empty());
  assert_eq!(serde_json::to_value(&minimal).unwrap(), minimal_raw);

  let with_nulls: Annotation = serde_json::from_value(json!({
    "category": "FX",
    "description": "Euro",
    "displayName": null,
    "keywords": null
  }))
  .unwrap();
  assert_eq!(with_nulls, minimal);
  assert_eq!(serde_json::to_value(&with_nulls).unwrap(), minimal_raw);

  let mut with_extra = minimal_raw;
  with_extra["extra"] = json!(1);
  let extra_result = serde_json::from_value::<Annotation>(with_extra);
  if cfg!(feature = "strict-serde") {
    assert!(extra_result.is_err());
  } else {
    assert_eq!(extra_result.unwrap(), minimal);
  }

  let coin: PerpsMarketIdentifier = "xyz:TSLA".parse().unwrap();
  let category: Category = "stocks".parse().unwrap();
  assert_eq!(full.category(), &category);
  let mut by_category: HashMap<Category, usize> = HashMap::new();
  by_category.insert(category.clone(), 1);
  assert_eq!(by_category.get("stocks"), Some(&1));

  let entry_raw = json!(["xyz:TSLA", "stocks"]);
  let entry: CoinCategory = serde_json::from_value(entry_raw.clone()).unwrap();
  assert_eq!(entry.coin(), &coin);
  assert_eq!(entry.category(), &category);
  assert_eq!(
    CoinCategory::from((coin.clone(), category.clone())),
    CoinCategory::new(coin.clone(), category.clone())
  );
  assert_eq!(
    <(PerpsMarketIdentifier, Category)>::from(entry.clone()),
    (coin.clone(), category.clone())
  );
  assert_eq!(entry.clone().into_coin(), coin);
  assert_eq!(entry.clone().into_category(), category);
  assert_eq!(serde_json::to_value(&entry).unwrap(), entry_raw);

  assert!(
    serde_json::from_value::<CoinCategory>(json!({"coin": "xyz:TSLA", "category": "stocks"}))
      .is_err()
  );
  assert!(serde_json::from_value::<CoinCategory>(json!(["@107", "stocks"])).is_err());

  let raw_categories: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpCategories.json"
  ))
  .unwrap();
  let categories: ResponseData<Vec<CoinCategory>> =
    serde_json::from_value(raw_categories.clone()).unwrap();
  assert_eq!(categories.len(), raw_categories.as_array().unwrap().len());
  assert_eq!(categories[0].coin(), "flx:BTC");
  assert_eq!(categories[0].category(), "crypto");
  assert_eq!(serde_json::to_value(&categories).unwrap(), raw_categories);

  let concise_from_full = ConciseAnnotation::from(full);
  assert_eq!(concise_from_full.category(), "stocks");
  assert_eq!(concise_from_full.category_ref(), "stocks");
  assert_eq!(concise_from_full.display_name_ref(), Some("TSLA"));
  assert_eq!(concise_from_full.keywords().unwrap().len(), 2);
  assert_eq!(concise_from_full.keywords_ref(), ["tesla", "ev"]);
  assert_eq!(
    serde_json::to_value(&concise_from_full).unwrap(),
    json!({
      "category": "stocks",
      "displayName": "TSLA",
      "keywords": ["tesla", "ev"]
    })
  );

  let concise_minimal_raw = json!({"category": "crypto"});
  let concise_minimal: ConciseAnnotation =
    serde_json::from_value(concise_minimal_raw.clone()).unwrap();
  assert_eq!(concise_minimal.display_name(), None);
  assert!(concise_minimal.keywords().is_none());
  assert!(concise_minimal.keywords_ref().is_empty());
  assert_eq!(
    serde_json::to_value(&concise_minimal).unwrap(),
    concise_minimal_raw
  );

  let concise_with_nulls: ConciseAnnotation = serde_json::from_value(json!({
    "category": "crypto",
    "displayName": null,
    "keywords": null
  }))
  .unwrap();
  assert_eq!(concise_with_nulls, concise_minimal);

  let mut concise_extra = concise_minimal_raw;
  concise_extra["description"] = json!("not allowed here");
  let concise_extra_res = serde_json::from_value::<ConciseAnnotation>(concise_extra);
  if cfg!(feature = "strict-serde") {
    assert!(concise_extra_res.is_err());
  } else {
    assert_eq!(concise_extra_res.unwrap(), concise_minimal);
  }

  let concise_entry_raw = json!([
    "xyz:TSLA",
    {
      "category": "stocks",
      "displayName": "TSLA",
      "keywords": ["tesla", "ev"]
    }
  ]);
  let concise_entry: CoinConciseAnnotation =
    serde_json::from_value(concise_entry_raw.clone()).unwrap();
  assert_eq!(concise_entry.coin(), &coin);
  assert_eq!(concise_entry.annotation(), &concise_from_full);
  assert_eq!(
    CoinConciseAnnotation::from((coin.clone(), concise_from_full.clone())),
    CoinConciseAnnotation::new(coin.clone(), concise_from_full.clone())
  );
  assert_eq!(
    <(PerpsMarketIdentifier, ConciseAnnotation)>::from(concise_entry.clone()),
    (coin.clone(), concise_from_full.clone())
  );
  assert_eq!(concise_entry.clone().into_coin(), coin);
  assert_eq!(concise_entry.clone().into_annotation(), concise_from_full);
  assert_eq!(
    serde_json::to_value(&concise_entry).unwrap(),
    concise_entry_raw
  );

  assert!(
    serde_json::from_value::<CoinConciseAnnotation>(
      json!({"coin": "xyz:TSLA", "annotation": {"category": "stocks"}})
    )
    .is_err()
  );
  assert!(
    serde_json::from_value::<CoinConciseAnnotation>(json!(["@107", {"category": "stocks"}]))
      .is_err()
  );
}

#[test]
fn perp_dex_index_and_margin_table_entry_round_trip() {
  assert_eq!(PerpDexIndex::MAINNET, PerpDexIndex::new(0));
  assert!(PerpDexIndex::MAINNET.is_mainnet());
  assert!(!PerpDexIndex::MAINNET.is_hip3());
  assert_eq!(PerpDexIndex::MAINNET.to_string(), "0");
  assert_eq!("1".parse::<PerpDexIndex>().unwrap(), PerpDexIndex::new(1));
  assert!(PerpDexIndex::new(1).is_hip3());
  assert!(!PerpDexIndex::new(1).is_mainnet());
  assert_round_trip(json!(u64::MAX), PerpDexIndex::new(u64::MAX));
  assert!(serde_json::from_value::<PerpDexIndex>(json!(-1)).is_err());

  let market_idx = PerpsMarketIndex::new(7);
  assert_eq!(market_idx.to_asset_id(PerpDexIndex::MAINNET), 7);
  assert_eq!(market_idx.to_asset_id(PerpDexIndex::new(1)), 110_007);
  assert_eq!(market_idx.to_asset_id(PerpDexIndex::new(2)), 120_007);

  let raw_table: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/marginTable.json"
  ))
  .unwrap();
  let table: MarginTable = serde_json::from_value(raw_table.clone()).unwrap();
  assert_eq!(table.description_ref(), "");
  assert_eq!(table.margin_tiers().len(), 1);
  assert_eq!(
    table.margin_tiers_ref()[0].max_leverage(),
    MaxLeverage::new(1)
  );
  assert_eq!(serde_json::to_value(&table).unwrap(), raw_table);

  let mut extra = raw_table.clone();
  extra["unexpected"] = json!(true);
  let extra_res = serde_json::from_value::<MarginTable>(extra);
  if cfg!(feature = "strict-serde") {
    assert!(extra_res.is_err());
  } else {
    assert_eq!(extra_res.unwrap(), table);
  }

  let entry_raw = json!([1, raw_table]);
  let entry: MarginTableEntry = serde_json::from_value(entry_raw.clone()).unwrap();
  let id: MarginTableId = entry.id();
  assert_eq!(id, MarginTableId::new(1));
  assert_eq!(entry.table(), &table);
  assert_eq!(
    MarginTableEntry::from((id, table.clone())),
    MarginTableEntry::new(id, table.clone())
  );
  assert_eq!(
    <(MarginTableId, MarginTable)>::from(entry.clone()),
    (id, table.clone())
  );
  assert_eq!(entry.clone().into_id(), id);
  assert_eq!(entry.clone().into_table(), table);
  assert_eq!(serde_json::to_value(&entry).unwrap(), entry_raw);
  assert!(
    serde_json::from_value::<MarginTableEntry>(json!({"id": 1, "table": raw_table})).is_err()
  );
}

#[test]
fn funding_models_time_range_and_ledger_update_round_trip() {
  use core::time::Duration;
  use jiff::Timestamp;

  let start = Timestamp::from_millisecond(1_795_929_226_591).unwrap();
  let end = Timestamp::from_millisecond(1_795_932_826_591).unwrap();

  let since = TimeRange::since(start);
  assert_eq!(since.start_time(), start);
  assert_eq!(since.end_time(), None);
  assert_eq!(TimeRange::from(start), since);
  assert_eq!(TimeRange::from(start..), since);
  assert_round_trip(json!({"startTime": 1_795_929_226_591_i64}), since);

  let bounded = TimeRange::between(start, end);
  assert_eq!(bounded.start_time(), start);
  assert_eq!(bounded.end_time(), Some(end));
  assert_eq!(TimeRange::new(start, Some(end)), bounded);
  assert_eq!(TimeRange::from(start..=end), bounded);
  assert_round_trip(
    json!({"startTime": 1_795_929_226_591_i64, "endTime": 1_795_932_826_591_i64}),
    bounded,
  );

  // FundingIntervalHours newtype
  assert_eq!(FundingIntervalHours::ONE_HOUR.hours(), 1);
  assert_eq!(
    FundingIntervalHours::FOUR_HOURS.as_duration(),
    Duration::from_secs(4 * 3_600)
  );
  assert_eq!(FundingIntervalHours::EIGHT_HOURS.to_string(), "8");
  assert_eq!(
    "4".parse::<FundingIntervalHours>().unwrap(),
    FundingIntervalHours::FOUR_HOURS
  );
  assert_round_trip(json!(u8::MAX), FundingIntervalHours::new(u8::MAX));

  // FundingVenue open enum
  for (wire, expected) in [
    ("BinPerp", FundingVenue::BinancePerp),
    ("HlPerp", FundingVenue::HyperliquidPerp),
    ("BybitPerp", FundingVenue::BybitPerp),
  ] {
    assert_round_trip(json!(wire), expected.clone());
    assert_eq!(expected.as_str(), wire);
    assert_eq!(expected.to_string(), wire);
    assert_eq!(expected, wire);
    assert!(!expected.is_other());
  }
  let other_venue = FundingVenue::from("OkxPerp");
  assert!(other_venue.is_other());
  assert_eq!(other_venue.as_str(), "OkxPerp");
  assert_eq!(
    serde_json::to_value(&other_venue).unwrap(),
    json!("OkxPerp")
  );
  let other_venue_de = serde_json::from_value::<FundingVenue>(json!("OkxPerp"));
  if cfg!(feature = "strict-serde") {
    assert!(other_venue_de.is_err());
  } else {
    assert_eq!(other_venue_de.unwrap(), other_venue);
  }

  // FundingHistory (both native and HIP-3 coins)
  let raw_history = json!({
    "coin": "xyz:TSLA",
    "fundingRate": "-0.000000128",
    "premium": "-0.0005010243",
    "time": 1_795_932_000_102_i64
  });
  let history: FundingHistory = serde_json::from_value(raw_history.clone()).unwrap();
  assert_eq!(history.coin_ref(), "xyz:TSLA");
  assert_eq!(history.coin().split_dex(), (Some("xyz"), "TSLA"));
  assert_eq!(
    history.funding_rate(),
    &"-0.000000128".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    history.premium(),
    &"-0.0005010243".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    history.time(),
    Timestamp::from_millisecond(1_795_932_000_102).unwrap()
  );
  assert_eq!(serde_json::to_value(&history).unwrap(), raw_history);

  let mut history_extra = raw_history.clone();
  history_extra["unexpected"] = json!(true);
  let history_extra_res = serde_json::from_value::<FundingHistory>(history_extra);
  if cfg!(feature = "strict-serde") {
    assert!(history_extra_res.is_err());
  } else {
    assert_eq!(history_extra_res.unwrap(), history);
  }

  // PredictedFundings nested array-kv structure (including null venue and omitted interval)
  let raw_predicted = json!([
    "AI",
    [
      [
        "BinPerp",
        {
          "fundingRate": "0.0",
          "nextFundingTime": 1_795_939_200_000_i64
        }
      ],
      [
        "HlPerp",
        {
          "fundingRate": "0.0000125",
          "nextFundingTime": 1_795_932_000_000_i64,
          "fundingIntervalHours": 1
        }
      ],
      ["BybitPerp", null]
    ]
  ]);
  let predicted: CoinPredictedFundings = serde_json::from_value(raw_predicted.clone()).unwrap();
  assert_eq!(predicted.coin().as_str(), "AI");
  assert_eq!(predicted.venues_ref().len(), 3);
  let bin = predicted.funding_for(&FundingVenue::BinancePerp).unwrap();
  assert_eq!(bin.funding_interval_hours(), None);
  assert_eq!(
    bin.next_funding_time(),
    Timestamp::from_millisecond(1_795_939_200_000).unwrap()
  );
  let hl = predicted
    .funding_for(&FundingVenue::HyperliquidPerp)
    .unwrap();
  assert_eq!(
    hl.funding_interval_hours(),
    Some(FundingIntervalHours::ONE_HOUR)
  );
  assert!(predicted.funding_for(&FundingVenue::BybitPerp).is_none());
  assert_eq!(serde_json::to_value(&predicted).unwrap(), raw_predicted);

  // Tuple conversions on VenuePredictedFunding with @option value mode
  let venue_entry = VenuePredictedFunding::new(FundingVenue::HyperliquidPerp, Some(*hl));
  assert_eq!(venue_entry.funding(), Some(hl));
  assert_eq!(
    <(FundingVenue, Option<PredictedFunding>)>::from(venue_entry.clone()),
    (FundingVenue::HyperliquidPerp, Some(*hl))
  );
  assert_eq!(
    VenuePredictedFunding::from((FundingVenue::HyperliquidPerp, Some(*hl))),
    venue_entry
  );

  // LedgerUpdate<FundingDelta> (UserFundingUpdate): recent (nSamples: null) and folded (nSamples: 24)
  let raw_recent = json!({
    "time": 1_795_975_200_033_i64,
    "hash": "0x0000000000000000000000000000000000000000000000000000000000000000",
    "delta": {
      "type": "funding",
      "coin": "BTC",
      "usdc": "-0.007718",
      "szi": "0.01028",
      "fundingRate": "0.0000125",
      "nSamples": null
    }
  });
  let recent: UserFundingUpdate = serde_json::from_value(raw_recent).unwrap();
  assert_eq!(
    recent.time(),
    Timestamp::from_millisecond(1_795_975_200_033).unwrap()
  );
  assert_eq!(recent.hash(), &B256::ZERO);
  assert_eq!(recent.delta().coin_ref(), "BTC");
  assert_eq!(
    recent.delta().usdc(),
    &"-0.007718".parse::<Decimal>().unwrap()
  );
  assert_eq!(recent.delta().szi(), &"0.01028".parse::<Decimal>().unwrap());
  assert_eq!(
    recent.delta().funding_rate(),
    &"0.0000125".parse::<Decimal>().unwrap()
  );
  assert_eq!(recent.delta().n_samples(), None);
  let recent_reencoded = serde_json::to_value(&recent).unwrap();
  assert_eq!(recent_reencoded["delta"]["type"], json!("funding"));
  assert!(recent_reencoded["delta"].get("nSamples").is_none());
  assert_eq!(
    serde_json::from_value::<UserFundingUpdate>(recent_reencoded).unwrap(),
    recent
  );

  let raw_folded = json!({
    "time": 1_790_899_200_000_i64,
    "hash": "0x0000000000000000000000000000000000000000000000000000000000000000",
    "delta": {
      "type": "funding",
      "coin": "0G",
      "usdc": "13.826386",
      "szi": "-109191.6666666667",
      "fundingRate": "0.0000175476",
      "nSamples": 24
    }
  });
  let folded: LedgerUpdate<FundingDelta> = serde_json::from_value(raw_folded.clone()).unwrap();
  assert_eq!(folded.delta().coin_ref(), "0G");
  assert_eq!(folded.delta().n_samples(), Some(24));
  assert_eq!(serde_json::to_value(&folded).unwrap(), raw_folded);
  let (t, h, delta) = folded.clone().into_parts();
  assert_eq!(t, folded.time());
  assert_eq!(h, B256::ZERO);
  assert_eq!(delta, folded.into_delta());

  // FundingDelta strictly validates `"type": "funding"` and rejects other ledger delta types.
  let mut wrong_type = raw_folded.clone();
  wrong_type["delta"]["type"] = json!("deposit");
  assert!(serde_json::from_value::<UserFundingUpdate>(wrong_type).is_err());

  let mut missing_type = raw_folded.clone();
  missing_type["delta"]
    .as_object_mut()
    .unwrap()
    .remove("type");
  assert!(serde_json::from_value::<UserFundingUpdate>(missing_type).is_err());

  let mut extra_delta = raw_folded.clone();
  extra_delta["delta"]["unexpected"] = json!(1);
  let extra_delta_res = serde_json::from_value::<UserFundingUpdate>(extra_delta);
  if cfg!(feature = "strict-serde") {
    assert!(extra_delta_res.is_err());
  } else {
    assert!(extra_delta_res.is_ok());
  }
}

#[test]
fn perp_clearinghouse_state_and_leverage_round_trip() {
  use jiff::Timestamp;

  // Leverage newtype & conversion from MaxLeverage
  assert_eq!(Leverage::from(MaxLeverage::new(50)), Leverage::new(50));
  assert_eq!(Leverage::new(20).value(), 20);
  assert_eq!(Leverage::new(20).to_string(), "20");
  assert_eq!("20".parse::<Leverage>().unwrap(), Leverage::new(20));
  assert_round_trip(json!(u32::MAX), Leverage::new(u32::MAX));

  let raw = json!({
    "marginSummary": {
      "accountValue": "1000.5",
      "totalNtlPos": "1420.943377",
      "totalRawUsd": "950.25",
      "totalMarginUsed": "81.258959"
    },
    "crossMarginSummary": {
      "accountValue": "990.25",
      "totalNtlPos": "1404.514237",
      "totalRawUsd": "923.609069",
      "totalMarginUsed": "71.047168"
    },
    "crossMaintenanceMarginUsed": "14.2",
    "withdrawable": "909.0",
    "assetPositions": [
      {
        "type": "oneWay",
        "position": {
          "coin": "BTC",
          "szi": "-0.02357",
          "leverage": {
            "type": "cross",
            "value": 20
          },
          "entryPx": "59921.8",
          "positionValue": "1420.943377",
          "unrealizedPnl": "-8.585924",
          "returnOnEquity": "-0.1215828752",
          "liquidationPx": "132077598.6012593508",
          "marginUsed": "71.047168",
          "maxLeverage": 50,
          "cumFunding": {
            "allTime": "-612218.8889669999",
            "sinceOpen": "-0.153881",
            "sinceChange": "0.0"
          }
        }
      },
      {
        "type": "oneWay",
        "position": {
          "coin": "xyz:TSLA",
          "szi": "-0.078",
          "leverage": {
            "type": "isolated",
            "value": 3,
            "rawUsd": "26.640931"
          },
          "entryPx": null,
          "positionValue": "16.42914",
          "unrealizedPnl": "3.45384",
          "returnOnEquity": "0.521125103",
          "liquidationPx": null,
          "marginUsed": "10.211791",
          "maxLeverage": 10,
          "cumFunding": {
            "allTime": "1.50205",
            "sinceOpen": "1.50205",
            "sinceChange": "1.50205"
          }
        }
      }
    ],
    "time": 1_795_932_870_778_i64
  });

  let mut state: ClearinghouseState = serde_json::from_value(raw.clone()).unwrap();
  let margin: MarginSummary = *state.margin_summary();
  assert_eq!(
    margin.account_value(),
    &"1000.5".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    margin.total_ntl_pos(),
    &"1420.943377".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    margin.total_raw_usd(),
    &"950.25".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    margin.total_margin_used(),
    &"81.258959".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    state.cross_margin_summary().account_value(),
    &"990.25".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    state.cross_maintenance_margin_used(),
    &"14.2".parse::<Decimal>().unwrap()
  );
  assert_eq!(state.withdrawable(), &"909.0".parse::<Decimal>().unwrap());
  assert_eq!(
    state.time(),
    Timestamp::from_millisecond(1_795_932_870_778).unwrap()
  );
  assert_eq!(state.asset_positions().len(), 2);

  let cross_entry: &AssetPosition = &state.asset_positions_ref()[0];
  assert!(cross_entry.is_one_way());
  let cross_pos: &Position = cross_entry.position().unwrap();
  assert_eq!(cross_pos, cross_entry.unwrap_one_way_ref());
  assert_eq!(cross_pos.coin_ref(), "BTC");
  assert_eq!(cross_pos.szi(), &"-0.02357".parse::<Decimal>().unwrap());
  assert!(cross_pos.leverage().is_cross());
  assert_eq!(
    cross_pos.leverage().unwrap_cross_ref(),
    &CrossLeverage::new(Leverage::new(20))
  );
  assert_eq!(
    PositionLeverage::from(CrossLeverage::new(Leverage::new(20))),
    *cross_pos.leverage()
  );
  assert_eq!(cross_pos.leverage().value(), Some(Leverage::new(20)));
  assert_eq!(cross_pos.leverage().raw_usd(), None);
  assert_eq!(
    cross_pos.entry_px(),
    Some(&"59921.8".parse::<Decimal>().unwrap())
  );
  assert_eq!(
    cross_pos.liquidation_px(),
    Some(&"132077598.6012593508".parse::<Decimal>().unwrap())
  );
  assert_eq!(cross_pos.max_leverage(), MaxLeverage::new(50));
  let cum: CumulativeFunding = *cross_pos.cum_funding();
  assert_eq!(
    cum.all_time(),
    &"-612218.8889669999".parse::<Decimal>().unwrap()
  );
  assert_eq!(cum.since_open(), &"-0.153881".parse::<Decimal>().unwrap());
  assert_eq!(cum.since_change(), &"0.0".parse::<Decimal>().unwrap());

  let iso_pos = state.asset_positions_ref()[1].position().unwrap();
  assert_eq!(iso_pos.coin_ref(), "xyz:TSLA");
  assert_eq!(iso_pos.coin().split_dex(), (Some("xyz"), "TSLA"));
  assert!(iso_pos.leverage().is_isolated());
  assert_eq!(
    iso_pos.leverage().unwrap_isolated_ref(),
    &IsolatedLeverage::new(Leverage::new(3), "26.640931".parse::<Decimal>().unwrap())
  );
  assert_eq!(
    PositionLeverage::from(IsolatedLeverage::new(
      Leverage::new(3),
      "26.640931".parse::<Decimal>().unwrap()
    )),
    *iso_pos.leverage()
  );
  assert_eq!(
    AssetPosition::from(iso_pos.clone()),
    state.asset_positions_ref()[1]
  );
  assert_eq!(iso_pos.leverage().value(), Some(Leverage::new(3)));
  assert_eq!(
    iso_pos.leverage().raw_usd(),
    Some(&"26.640931".parse::<Decimal>().unwrap())
  );
  assert_eq!(iso_pos.entry_px(), None);
  assert_eq!(iso_pos.liquidation_px(), None);
  assert_eq!(
    state.asset_positions_ref()[1].clone().into_position(),
    Some(iso_pos.clone())
  );

  // Round-trip preserves all populated fields and omits null optionals cleanly.
  let encoded = serde_json::to_value(&state).unwrap();
  assert_eq!(
    serde_json::from_value::<ClearinghouseState>(encoded).unwrap(),
    state
  );

  let taken = state.take_asset_positions();
  assert_eq!(taken.len(), 2);
  assert!(state.asset_positions_ref().is_empty());
  assert!(state.into_asset_positions().is_empty());

  // strict-serde rejects unknown fields on PositionLeverage, AssetPosition, and ClearinghouseState.
  let cross_with_raw_usd = json!({"type": "cross", "value": 20, "rawUsd": "1.0"});
  let cross_res = serde_json::from_value::<PositionLeverage>(cross_with_raw_usd);
  if cfg!(feature = "strict-serde") {
    assert!(cross_res.is_err());
  } else {
    assert_eq!(
      cross_res.unwrap(),
      PositionLeverage::Cross(CrossLeverage::new(Leverage::new(20)))
    );
  }

  let mut extra_wrapper = raw["assetPositions"][0].clone();
  extra_wrapper["unexpected"] = json!(true);
  let wrapper_res = serde_json::from_value::<AssetPosition>(extra_wrapper);
  if cfg!(feature = "strict-serde") {
    assert!(wrapper_res.is_err());
  } else {
    assert!(wrapper_res.is_ok());
  }

  let mut extra_state = raw;
  extra_state["unexpected"] = json!(true);
  let state_res = serde_json::from_value::<ClearinghouseState>(extra_state);
  if cfg!(feature = "strict-serde") {
    assert!(state_res.is_err());
  } else {
    assert!(state_res.is_ok());
  }
}

#[test]
fn non_funding_ledger_updates_cover_all_variants_key_orders_and_strict_serde() {
  // TransferDex enum (lossless round-trip in both default and strict-serde)
  for (wire, expected) in [
    ("", TransferDex::MainPerp),
    ("spot", TransferDex::Spot),
    ("xyz", TransferDex::Hip3(DexName::from("xyz"))),
  ] {
    assert_round_trip(json!(wire), expected.clone());
    assert_eq!(expected.as_str(), wire);
    assert_eq!(expected.to_string(), wire);
    assert_eq!(expected, wire);
    assert_eq!(TransferDex::from(wire), expected);
    assert_eq!(wire.parse::<TransferDex>().unwrap(), expected);
  }
  assert_eq!(TransferDex::from(DexName::from("")), TransferDex::MainPerp);
  assert_eq!(TransferDex::from(DexName::from("spot")), TransferDex::Spot);
  assert_eq!(
    TransferDex::from(DexName::from("hb")).hip3(),
    Some(&DexName::from("hb"))
  );
  assert_eq!(TransferDex::MainPerp.hip3(), None);

  // LiquidationLeverageType open PascalCase enum with strict-serde enforcement
  for (wire, expected) in [
    ("Cross", LiquidationLeverageType::Cross),
    ("Isolated", LiquidationLeverageType::Isolated),
  ] {
    assert_round_trip(json!(wire), expected.clone());
    assert_eq!(expected.as_str(), wire);
    assert_eq!(wire.parse::<LiquidationLeverageType>().unwrap(), expected);
  }
  assert!(
    "cross"
      .parse::<LiquidationLeverageType>()
      .unwrap()
      .is_other()
  );
  let other_lev = serde_json::from_value::<LiquidationLeverageType>(json!("cross"));
  if cfg!(feature = "strict-serde") {
    assert!(other_lev.is_err());
  } else {
    let lev = other_lev.unwrap();
    assert!(lev.is_other());
    assert_eq!(lev.as_str(), "cross");
  }

  // BorrowLendOperation open enum with strict-serde enforcement
  for (wire, expected) in [
    ("supply", BorrowLendOperation::Supply),
    ("withdraw", BorrowLendOperation::Withdraw),
    ("borrow", BorrowLendOperation::Borrow),
    ("repay", BorrowLendOperation::Repay),
  ] {
    assert_round_trip(json!(wire), expected.clone());
    assert!(!expected.is_other());
  }
  let other_op = BorrowLendOperation::from("liquidate");
  assert!(other_op.is_other());
  assert_eq!(serde_json::to_value(&other_op).unwrap(), json!("liquidate"));
  let other_op_de = serde_json::from_value::<BorrowLendOperation>(json!("liquidate"));
  if cfg!(feature = "strict-serde") {
    assert!(other_op_de.is_err());
  } else {
    assert_eq!(other_op_de.unwrap(), other_op);
  }

  let addr1 = "0x5e9ee1089755c3435139848e47e6635505d5a13a";
  let addr2 = "0x677d831aef5328190852e24f13c46cac05f984e7";
  let vault = "0x010461c14e146ac35fe42271bdc1134ee31c703a";

  // All 19 known variants tested on BOTH streaming fast path (`"type"` first) AND sorted Value slow path.
  let fast_path_cases: [(&str, &str); 19] = [
    ("deposit", r#"{"type":"deposit","usdc":"4.0"}"#),
    (
      "withdraw",
      r#"{"type":"withdraw","usdc":"1.1","nonce":0,"fee":"0.0"}"#,
    ),
    (
      "internalTransfer",
      r#"{"type":"internalTransfer","usdc":"1000.0","user":"0x5e9ee1089755c3435139848e47e6635505d5a13a","destination":"0x677d831aef5328190852e24f13c46cac05f984e7","fee":"0.0"}"#,
    ),
    (
      "subAccountTransfer",
      r#"{"type":"subAccountTransfer","usdc":"100.0","user":"0x5e9ee1089755c3435139848e47e6635505d5a13a","destination":"0x677d831aef5328190852e24f13c46cac05f984e7"}"#,
    ),
    (
      "accountClassTransfer",
      r#"{"type":"accountClassTransfer","usdc":"99.53","toPerp":false}"#,
    ),
    (
      "spotTransfer",
      r#"{"type":"spotTransfer","token":"USDC","amount":"1.0","usdcValue":"1.0","user":"0x5e9ee1089755c3435139848e47e6635505d5a13a","destination":"0x677d831aef5328190852e24f13c46cac05f984e7","fee":"0.0","nativeTokenFee":"0.0","nonce":null,"feeToken":""}"#,
    ),
    (
      "send",
      r#"{"type":"send","user":"0x5e9ee1089755c3435139848e47e6635505d5a13a","destination":"0x677d831aef5328190852e24f13c46cac05f984e7","sourceDex":"","destinationDex":"xyz","token":"USDC","amount":"10.0","usdcValue":"10.0","fee":"0.0","nativeTokenFee":"0.0","nonce":1770629452350,"feeToken":""}"#,
    ),
    (
      "spotGenesis",
      r#"{"type":"spotGenesis","token":"MAX","amount":"0.0"}"#,
    ),
    (
      "cStakingTransfer",
      r#"{"type":"cStakingTransfer","token":"HYPE","amount":"9.0","isDeposit":true}"#,
    ),
    (
      "deployGasAuction",
      r#"{"type":"deployGasAuction","token":"HYPE","amount":"500.0"}"#,
    ),
    (
      "rewardsClaim",
      r#"{"type":"rewardsClaim","amount":"14.972807","token":""}"#,
    ),
    (
      "liquidation",
      r#"{"type":"liquidation","liquidatedNtlPos":"356.80015","accountValue":"2.956494","leverageType":"Cross","liquidatedPositions":[{"coin":"ATOM","szi":"29.21"}]}"#,
    ),
    (
      "vaultCreate",
      r#"{"type":"vaultCreate","vault":"0x010461c14e146ac35fe42271bdc1134ee31c703a","usdc":"100.0","fee":"0.0"}"#,
    ),
    (
      "vaultDeposit",
      r#"{"type":"vaultDeposit","vault":"0x010461c14e146ac35fe42271bdc1134ee31c703a","usdc":"2966.666666"}"#,
    ),
    (
      "vaultDistribution",
      r#"{"type":"vaultDistribution","vault":"0x010461c14e146ac35fe42271bdc1134ee31c703a","usdc":"100.0"}"#,
    ),
    (
      "vaultWithdraw",
      r#"{"type":"vaultWithdraw","vault":"0x010461c14e146ac35fe42271bdc1134ee31c703a","user":"0x5e9ee1089755c3435139848e47e6635505d5a13a","requestedUsd":"2673.99446","commission":"0.0","closingCost":"-0.000001","basis":"3013.719287","netWithdrawnUsd":"2673.994461"}"#,
    ),
    (
      "vaultLeaderCommission",
      r#"{"type":"vaultLeaderCommission","user":"0x677d831aef5328190852e24f13c46cac05f984e7","usdc":"12.5"}"#,
    ),
    (
      "activateDexAbstraction",
      r#"{"type":"activateDexAbstraction","dex":"xyz","token":"USDC","amount":"50.0"}"#,
    ),
    (
      "borrowLend",
      r#"{"type":"borrowLend","token":"USDC","operation":"withdraw","amount":"5.05000023","interestAmount":"0.00000023"}"#,
    ),
  ];

  for (expected_kind, raw_str) in fast_path_cases {
    let from_str: NonFundingLedgerDelta = serde_json::from_str(raw_str).unwrap();
    assert_eq!(from_str.kind(), expected_kind);

    let as_value: Value = serde_json::from_str(raw_str).unwrap();
    let from_value: NonFundingLedgerDelta = serde_json::from_value(as_value.clone()).unwrap();
    assert_eq!(from_value, from_str);

    let reencoded = serde_json::to_value(&from_str).unwrap();
    assert_eq!(reencoded["type"], json!(expected_kind));
    assert_eq!(
      serde_json::from_value::<NonFundingLedgerDelta>(reencoded).unwrap(),
      from_str
    );
  }

  // Spot-check concrete payload getters & From conversions across key variants.
  let deposit: DepositDelta = serde_json::from_value(json!({"usdc": "4.0"})).unwrap();
  assert_eq!(deposit.usdc(), &"4.0".parse::<Decimal>().unwrap());
  assert!(NonFundingLedgerDelta::from(deposit).is_deposit());

  let withdraw: WithdrawDelta =
    serde_json::from_value(json!({"usdc": "1.1", "nonce": 7, "fee": "1.0"})).unwrap();
  assert_eq!(withdraw.nonce(), 7);
  assert_eq!(withdraw.fee(), &"1.0".parse::<Decimal>().unwrap());
  assert!(NonFundingLedgerDelta::from(withdraw).is_withdraw());

  let internal: InternalTransferDelta = serde_json::from_value(json!({
    "usdc": "10.0", "user": addr1, "destination": addr2, "fee": "0.0"
  }))
  .unwrap();
  assert_eq!(internal.user(), &addr1.parse::<Address>().unwrap());
  assert_eq!(internal.destination(), &addr2.parse::<Address>().unwrap());
  assert!(NonFundingLedgerDelta::from(internal).is_internal_transfer());

  let sub: SubAccountTransferDelta = serde_json::from_value(json!({
    "usdc": "100.0", "user": addr1, "destination": addr2
  }))
  .unwrap();
  assert!(NonFundingLedgerDelta::from(sub).is_sub_account_transfer());

  let acct: AccountClassTransferDelta =
    serde_json::from_value(json!({"usdc": "99.53", "toPerp": true})).unwrap();
  assert!(acct.to_perp());
  assert!(NonFundingLedgerDelta::from(acct).is_account_class_transfer());

  let spot_tx: SpotTransferDelta = serde_json::from_str(
    r#"{"token":"USDC","amount":"1.0","usdcValue":"1.0","user":"0x5e9ee1089755c3435139848e47e6635505d5a13a","destination":"0x677d831aef5328190852e24f13c46cac05f984e7","fee":"0.0","nativeTokenFee":"0.0","nonce":null,"feeToken":""}"#,
  )
  .unwrap();
  assert_eq!(spot_tx.token_ref(), "USDC");
  assert_eq!(spot_tx.nonce(), None);
  assert_eq!(spot_tx.fee_token_ref(), "");
  assert!(NonFundingLedgerDelta::from(spot_tx).is_spot_transfer());

  let send_delta: SendDelta = serde_json::from_str(
    r#"{"user":"0x5e9ee1089755c3435139848e47e6635505d5a13a","destination":"0x677d831aef5328190852e24f13c46cac05f984e7","sourceDex":"spot","destinationDex":"xyz","token":"USDC","amount":"10.0","usdcValue":"10.0","fee":"0.0","nativeTokenFee":"0.0","nonce":1770629452350,"feeToken":"USDC"}"#,
  )
  .unwrap();
  assert_eq!(send_delta.source_dex(), &TransferDex::Spot);
  assert_eq!(
    send_delta.destination_dex(),
    &TransferDex::Hip3(DexName::from("xyz"))
  );
  assert_eq!(send_delta.nonce(), Some(1_770_629_452_350));
  assert_eq!(send_delta.fee_token_ref(), "USDC");
  assert!(NonFundingLedgerDelta::from(send_delta).is_send());

  let genesis: SpotGenesisDelta =
    serde_json::from_value(json!({"token": "PURR", "amount": "1.0"})).unwrap();
  assert_eq!(genesis.token_ref(), "PURR");
  assert!(NonFundingLedgerDelta::from(genesis).is_spot_genesis());

  let staking: CStakingTransferDelta =
    serde_json::from_value(json!({"token": "HYPE", "amount": "9.0", "isDeposit": true})).unwrap();
  assert!(staking.is_deposit());
  assert!(NonFundingLedgerDelta::from(staking).is_c_staking_transfer());

  let gas: DeployGasAuctionDelta =
    serde_json::from_value(json!({"token": "HYPE", "amount": "500.0"})).unwrap();
  assert_eq!(gas.token_ref(), "HYPE");
  assert!(NonFundingLedgerDelta::from(gas).is_deploy_gas_auction());

  let rewards: RewardsClaimDelta =
    serde_json::from_value(json!({"amount": "14.972807", "token": ""})).unwrap();
  assert_eq!(rewards.token_ref(), "");
  assert!(NonFundingLedgerDelta::from(rewards).is_rewards_claim());

  let liq: LiquidationDelta = serde_json::from_value(json!({
    "liquidatedNtlPos": "1114.07868",
    "accountValue": "7.134771",
    "leverageType": "Isolated",
    "liquidatedPositions": [{"coin": "RLB", "szi": "9581.0"}]
  }))
  .unwrap();
  assert_eq!(liq.leverage_type(), &LiquidationLeverageType::Isolated);
  let pos: &LiquidatedPosition = &liq.liquidated_positions_ref()[0];
  assert_eq!(pos.coin_ref(), "RLB");
  assert_eq!(pos.szi(), &"9581.0".parse::<Decimal>().unwrap());
  assert!(NonFundingLedgerDelta::from(liq).is_liquidation());

  let vc: VaultCreateDelta =
    serde_json::from_value(json!({"vault": vault, "usdc": "100.0", "fee": "0.0"})).unwrap();
  assert_eq!(vc.vault(), &vault.parse::<Address>().unwrap());
  assert!(NonFundingLedgerDelta::from(vc).is_vault_create());

  let vd: VaultDepositDelta =
    serde_json::from_value(json!({"vault": vault, "usdc": "5.0"})).unwrap();
  assert!(NonFundingLedgerDelta::from(vd).is_vault_deposit());

  let vdist: VaultDistributionDelta =
    serde_json::from_value(json!({"vault": vault, "usdc": "5.0"})).unwrap();
  assert!(NonFundingLedgerDelta::from(vdist).is_vault_distribution());

  let vw: VaultWithdrawDelta = serde_json::from_value(json!({
    "vault": vault,
    "user": addr1,
    "requestedUsd": "5.0",
    "commission": "0.0",
    "closingCost": "0.0",
    "basis": "5.0",
    "netWithdrawnUsd": "5.0"
  }))
  .unwrap();
  assert_eq!(vw.net_withdrawn_usd(), &"5.0".parse::<Decimal>().unwrap());
  assert!(NonFundingLedgerDelta::from(vw).is_vault_withdraw());

  let vlc: VaultLeaderCommissionDelta =
    serde_json::from_value(json!({"user": addr2, "usdc": "12.5"})).unwrap();
  assert!(NonFundingLedgerDelta::from(vlc).is_vault_leader_commission());

  let ada: ActivateDexAbstractionDelta = serde_json::from_value(json!({
    "dex": "xyz", "token": "USDC", "amount": "50.0"
  }))
  .unwrap();
  assert_eq!(ada.dex_ref(), "xyz");
  assert_eq!(ada.token_ref(), "USDC");
  assert!(NonFundingLedgerDelta::from(ada).is_activate_dex_abstraction());

  let bl: BorrowLendDelta = serde_json::from_value(json!({
    "token": "USDC", "operation": "supply", "amount": "2.02", "interestAmount": "0.0"
  }))
  .unwrap();
  assert_eq!(bl.operation(), &BorrowLendOperation::Supply);
  assert!(NonFundingLedgerDelta::from(bl).is_borrow_lend());

  // Unknown delta `"type"` on BOTH fast path and slow path
  let unknown_fast = r#"{"type":"futureEvent","nested":[1,{"k":"secret-payload"}]}"#;
  let unknown_slow = r#"{"a":1,"type":"futureEvent","z":true}"#;
  for raw_unknown in [unknown_fast, unknown_slow] {
    let res = serde_json::from_str::<NonFundingLedgerDelta>(raw_unknown);
    if cfg!(feature = "strict-serde") {
      assert!(res.is_err());
    } else {
      let delta = res.unwrap();
      assert!(delta.is_other());
      assert_eq!(delta.kind(), "futureEvent");
      let unknown = delta.unwrap_other_ref();
      assert_eq!(unknown.name(), "futureEvent");
      assert_eq!(
        serde_json::from_slice::<Value>(unknown.raw()).unwrap(),
        serde_json::from_str::<Value>(raw_unknown).unwrap()
      );
      let debug_repr = format!("{unknown:?}");
      assert!(debug_repr.contains("futureEvent"));
      assert!(!debug_repr.contains("secret-payload"));
      assert_eq!(
        serde_json::to_value(&delta).unwrap(),
        json!({"type": "futureEvent"})
      );
    }
  }

  // Malformed objects (including malformed known variants that must NOT fall through to `Other`)
  assert!(serde_json::from_str::<NonFundingLedgerDelta>(r#"{}"#).is_err());
  assert!(serde_json::from_str::<NonFundingLedgerDelta>(r#"{"usdc":"4.0"}"#).is_err());
  assert!(serde_json::from_str::<NonFundingLedgerDelta>(r#"{"type":"deposit"}"#).is_err());
  assert!(
    serde_json::from_str::<NonFundingLedgerDelta>(r#"{"type":"deposit","usdc":123}"#).is_err()
  );
  assert!(serde_json::from_str::<NonFundingLedgerDelta>(r#"{"type":123,"usdc":"4.0"}"#).is_err());
  assert!(
    serde_json::from_str::<NonFundingLedgerDelta>(
      r#"{"usdc":"4.0","type":"deposit","type":"deposit"}"#
    )
    .is_err()
  );

  for extra_known in [
    r#"{"type":"deposit","usdc":"4.0","extra":true}"#,
    r#"{"extra":true,"type":"deposit","usdc":"4.0"}"#,
  ] {
    let res = serde_json::from_str::<NonFundingLedgerDelta>(extra_known);
    if cfg!(feature = "strict-serde") {
      assert!(res.is_err());
    } else {
      assert!(res.unwrap().is_deposit());
    }
  }

  // Full UserNonFundingLedgerUpdate wrapper round-trip
  let raw_update = r#"{"time":1762508758804,"hash":"0x91baedca0349964b9334042f02c35302024d00af9e4cb51d3583991cc24d7036","delta":{"type":"deposit","usdc":"4.0"}}"#;
  let update: UserNonFundingLedgerUpdate = serde_json::from_str(raw_update).unwrap();
  assert_eq!(update.time().as_millisecond(), 1_762_508_758_804);
  assert!(update.delta().is_deposit());
  assert_eq!(
    serde_json::to_value(&update).unwrap(),
    serde_json::from_str::<Value>(raw_update).unwrap()
  );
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
  let slash_and_unicode_in_hip3_coin: PerpsMarketIdentifier =
    "tndex:A B:C/../../../../../../../中".parse().unwrap();
  let ratio_hip3: PerpsMarketIdentifier = "xyz:ETH/BTC".parse().unwrap();
  assert_eq!(btc, "BTC");
  assert_eq!(hip3.to_string(), "xyz:AAPL");
  assert_eq!(hip3.split_dex(), (Some("xyz"), "AAPL"));
  assert_eq!(colon_in_coin.split_dex(), (Some("tndex"), "A B:C"));
  assert_eq!(
    slash_and_unicode_in_hip3_coin.split_dex(),
    (Some("tndex"), "A B:C/../../../../../../../中")
  );
  assert_eq!(ratio_hip3.split_dex(), (Some("xyz"), "ETH/BTC"));
  for invalid in [
    "",
    "@1",
    "#10",
    "+10",
    "PURR/USDC",
    "PURR/USDC:AAPL",
    ":AAPL",
    "xyz:",
  ] {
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
    assert_round_trip(raw, expected.clone());
    assert_eq!(expected.as_str(), text);
    assert_eq!(expected.to_string(), text);
  }
  let unknown_growth = serde_json::from_value::<GrowthMode>(json!("unknown"));
  if cfg!(feature = "strict-serde") {
    assert!(unknown_growth.is_err());
  } else {
    let mode = unknown_growth.unwrap();
    assert!(mode.is_other());
    assert_eq!(mode.as_str(), "unknown");
  }

  for (raw, expected, text) in [
    (json!("normal"), MarginMode::Normal, "normal"),
    (
      json!("strictIsolated"),
      MarginMode::StrictIsolated,
      "strictIsolated",
    ),
    (json!("noCross"), MarginMode::NoCross, "noCross"),
  ] {
    assert_round_trip(raw, expected.clone());
    assert_eq!(expected.as_str(), text);
    assert_eq!(expected.to_string(), text);
  }
  let unknown_margin = serde_json::from_value::<MarginMode>(json!("unknown"));
  if cfg!(feature = "strict-serde") {
    assert!(unknown_margin.is_err());
  } else {
    let mode = unknown_margin.unwrap();
    assert!(mode.is_other());
    assert_eq!(mode.as_str(), "unknown");
  }
}

#[test]
fn info_request_variants_serialize_cleanly_and_match_static_fast_paths() {
  let user: Address = "0x051dbfc562d44e4a01ebb986da35a47ab4f346db"
    .parse()
    .unwrap();
  let token_id: B128 = "0x6d1e7cde53ba9467b783cb7c530ce054".parse().unwrap();

  let static_cases = [
    InfoRequest::Meta(None),
    InfoRequest::AllPerpMetas,
    InfoRequest::MetaAndAssetCtxs(None),
    InfoRequest::PerpDexs,
    InfoRequest::PerpCategories,
    InfoRequest::PerpConciseAnnotations,
    InfoRequest::PredictedFundings,
    InfoRequest::PerpsAtOpenInterestCap(None),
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
    serde_json::to_value(InfoRequest::PerpDexStatus("xyz")).unwrap(),
    json!({"type": "perpDexStatus", "dex": "xyz"})
  );
  assert_eq!(
    InfoRequest::PerpDexStatus("xyz").request_type(),
    "perpDexStatus"
  );
  assert!(InfoRequest::PerpDexStatus("xyz").as_static_json().is_none());
  assert_eq!(
    serde_json::to_value(InfoRequest::PerpDexLimits("xyz")).unwrap(),
    json!({"type": "perpDexLimits", "dex": "xyz"})
  );
  assert_eq!(
    InfoRequest::PerpDexLimits("xyz").request_type(),
    "perpDexLimits"
  );
  assert!(InfoRequest::PerpDexLimits("xyz").as_static_json().is_none());
  assert!(InfoRequest::PerpDexLimits("xyz").is_perp_dex_limits());
  assert_eq!(
    InfoRequest::PerpDexLimits("xyz")
      .try_unwrap_perp_dex_limits()
      .unwrap(),
    "xyz"
  );
  assert_eq!(
    serde_json::to_value(InfoRequest::PerpAnnotation("xyz:TSLA")).unwrap(),
    json!({"type": "perpAnnotation", "coin": "xyz:TSLA"})
  );
  let funding_start = jiff::Timestamp::from_millisecond(1_795_929_226_591).unwrap();
  let funding_end = jiff::Timestamp::from_millisecond(1_795_932_826_591).unwrap();
  let fh_open = InfoRequest::FundingHistory(FundingHistoryRequest::new("BTC", funding_start..));
  assert_eq!(fh_open.request_type(), "fundingHistory");
  assert!(fh_open.as_static_json().is_none());
  assert!(fh_open.is_funding_history());
  assert_eq!(fh_open.try_unwrap_funding_history().unwrap().coin(), "BTC");
  assert_eq!(
    serde_json::to_value(fh_open).unwrap(),
    json!({
      "type": "fundingHistory",
      "coin": "BTC",
      "startTime": 1_795_929_226_591_i64
    })
  );
  let fh_bounded = InfoRequest::FundingHistory(FundingHistoryRequest::new(
    "xyz:TSLA",
    funding_start..=funding_end,
  ));
  assert_eq!(
    serde_json::to_value(fh_bounded).unwrap(),
    json!({
      "type": "fundingHistory",
      "coin": "xyz:TSLA",
      "startTime": 1_795_929_226_591_i64,
      "endTime": 1_795_932_826_591_i64
    })
  );

  let uf_open = InfoRequest::UserFunding(UserFundingRequest::new(user, funding_start));
  assert_eq!(uf_open.request_type(), "userFunding");
  assert!(uf_open.as_static_json().is_none());
  assert!(uf_open.is_user_funding());
  assert_eq!(uf_open.try_unwrap_user_funding().unwrap().user(), &user);
  assert_eq!(
    serde_json::to_value(uf_open).unwrap(),
    json!({
      "type": "userFunding",
      "user": user,
      "startTime": 1_795_929_226_591_i64
    })
  );
  let uf_bounded =
    InfoRequest::UserFunding(UserFundingRequest::new(user, funding_start..=funding_end));
  assert_eq!(
    serde_json::to_value(uf_bounded).unwrap(),
    json!({
      "type": "userFunding",
      "user": user,
      "startTime": 1_795_929_226_591_i64,
      "endTime": 1_795_932_826_591_i64
    })
  );
  let unflu_open = InfoRequest::UserNonFundingLedgerUpdates(
    UserNonFundingLedgerUpdatesRequest::new(user, funding_start..),
  );
  assert_eq!(unflu_open.request_type(), "userNonFundingLedgerUpdates");
  assert!(unflu_open.as_static_json().is_none());
  assert!(unflu_open.is_user_non_funding_ledger_updates());
  assert_eq!(
    unflu_open
      .try_unwrap_user_non_funding_ledger_updates()
      .unwrap()
      .user(),
    &user
  );
  assert_eq!(
    serde_json::to_value(unflu_open).unwrap(),
    json!({
      "type": "userNonFundingLedgerUpdates",
      "user": user,
      "startTime": 1_795_929_226_591_i64
    })
  );
  let unflu_bounded =
    InfoRequest::UserNonFundingLedgerUpdates(UserNonFundingLedgerUpdatesRequest::from_range(
      user,
      TimeRange::between(funding_start, funding_end),
    ));
  assert_eq!(
    serde_json::to_value(unflu_bounded).unwrap(),
    json!({
      "type": "userNonFundingLedgerUpdates",
      "user": user,
      "startTime": 1_795_929_226_591_i64,
      "endTime": 1_795_932_826_591_i64
    })
  );
  let oi_dex = InfoRequest::PerpsAtOpenInterestCap(Some("xyz"));
  assert_eq!(oi_dex.request_type(), "perpsAtOpenInterestCap");
  assert!(oi_dex.as_static_json().is_none());
  assert_eq!(
    serde_json::to_value(oi_dex).unwrap(),
    json!({"type": "perpsAtOpenInterestCap", "dex": "xyz"})
  );
  let chs_default = InfoRequest::ClearinghouseState(ClearinghouseStateRequest::new(user));
  assert_eq!(chs_default.request_type(), "clearinghouseState");
  assert!(chs_default.as_static_json().is_none());
  assert!(chs_default.is_clearinghouse_state());
  assert_eq!(
    chs_default.try_unwrap_clearinghouse_state().unwrap().dex(),
    None
  );
  assert_eq!(
    serde_json::to_value(chs_default).unwrap(),
    json!({"type": "clearinghouseState", "user": user})
  );
  let chs_dex = InfoRequest::ClearinghouseState(ClearinghouseStateRequest::with_dex(user, "xyz"));
  assert_eq!(
    chs_dex,
    InfoRequest::ClearinghouseState(ClearinghouseStateRequest::from_parts(user, Some("xyz")))
  );
  assert_eq!(
    serde_json::to_value(chs_dex).unwrap(),
    json!({"type": "clearinghouseState", "user": user, "dex": "xyz"})
  );
  assert_eq!(
    InfoRequest::PerpAnnotation("xyz:TSLA").request_type(),
    "perpAnnotation"
  );
  assert!(
    InfoRequest::PerpAnnotation("xyz:TSLA")
      .as_static_json()
      .is_none()
  );
  assert!(InfoRequest::PerpAnnotation("xyz:TSLA").is_perp_annotation());
  assert_eq!(
    InfoRequest::PerpAnnotation("xyz:TSLA")
      .try_unwrap_perp_annotation()
      .unwrap(),
    "xyz:TSLA"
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

#[test]
fn domain_string_identifiers_round_trip_and_interoperate_with_str() {
  use std::collections::HashMap;

  let dex: DexName = "xyz".into();
  assert_eq!(dex, "xyz");
  assert_eq!("xyz", dex);
  assert_eq!(dex.to_string(), "xyz");
  assert_eq!(dex.as_ref(), "xyz");
  assert_round_trip(json!("i<3fl"), DexName::from("i<3fl"));

  let venue: VenueName = "skew".parse().unwrap();
  assert_eq!(venue, "skew");
  assert_eq!(venue.as_str(), "skew");
  assert_round_trip(json!("out"), VenueName::from("out"));

  let template_id = TemplateId::from("awardWinner");
  assert_eq!(template_id, "awardWinner");
  assert_round_trip(json!("binaryPrice"), TemplateId::from("binaryPrice"));

  let mut by_template: HashMap<TemplateId, u8> = HashMap::new();
  by_template.insert(template_id, 1);
  assert_eq!(by_template.get("awardWinner"), Some(&1));

  let outcome: prediction::Outcome = serde_json::from_value(json!({
    "outcome": 1,
    "name": "template:awardWinner",
    "description": "",
    "sideSpecs": [{"name": "Yes"}, {"name": "No"}],
    "quoteToken": "USDC",
    "venue": "skew"
  }))
  .unwrap();
  assert_eq!(outcome.venue(), Some(&venue));
  assert_eq!(outcome.venue_ref(), Some("skew"));
  assert_eq!(outcome.name().template_name(), Some("awardWinner"));
  assert_eq!(
    by_template.get(outcome.name().template_name().unwrap()),
    Some(&1)
  );
}

#[test]
fn spot_market_identifier_covers_spot_pairs_and_outcome_markets() {
  const PURR: SpotMarketIdentifier = SpotMarketIdentifier::Spot(SpotPairIdentifier::PURR_USDC);
  const PAIR_107: SpotMarketIdentifier =
    SpotMarketIdentifier::Spot(SpotPairIdentifier::from_index(SpotPairIndex::new(107)));
  const OUTCOME_512040: SpotMarketIdentifier =
    SpotMarketIdentifier::Outcome(OutcomeId::new(51204).market_identifier(OutcomeSide::Yes));

  assert_round_trip(json!("PURR/USDC"), PURR);
  assert_round_trip(json!("@107"), PAIR_107);
  assert_round_trip(json!("#512040"), OUTCOME_512040);
  assert_eq!(PURR.to_string(), "PURR/USDC");
  assert_eq!(PAIR_107.to_string(), "@107");
  assert_eq!(OUTCOME_512040.to_string(), "#512040");
  assert_eq!(
    MarketIdentifier::from(PURR),
    MarketIdentifier::Spot(SpotPairIdentifier::PURR_USDC)
  );
  assert_eq!(
    MarketIdentifier::from(OUTCOME_512040),
    MarketIdentifier::Outcome(OutcomeId::new(51204).market_identifier(OutcomeSide::Yes))
  );
  assert!(PURR.is_spot());
  assert!(OUTCOME_512040.is_outcome());

  assert!(matches!(
    "".parse::<SpotMarketIdentifier>(),
    Err(ParseSpotMarketIdentifierError::Empty)
  ));
  assert!(matches!(
    "@0".parse::<SpotMarketIdentifier>(),
    Err(ParseSpotMarketIdentifierError::Spot(_))
  ));
  assert!(matches!(
    "#12".parse::<SpotMarketIdentifier>(),
    Err(ParseSpotMarketIdentifierError::Outcome(_))
  ));
  for invalid in ["BTC", "xyz:AAPL", "+10", "o10"] {
    assert!(
      matches!(
        invalid.parse::<SpotMarketIdentifier>(),
        Err(ParseSpotMarketIdentifierError::Invalid(_))
      ),
      "{invalid}"
    );
    assert!(
      serde_json::from_value::<SpotMarketIdentifier>(json!(invalid)).is_err(),
      "{invalid}"
    );
  }

  for (coin, expected) in [
    ("PURR/USDC", PURR),
    ("@107", PAIR_107),
    ("#512040", OUTCOME_512040),
  ] {
    let raw = json!({
      "prevDayPx": "1.0",
      "dayNtlVlm": "100.0",
      "markPx": "1.05",
      "midPx": "1.04",
      "circulatingSupply": "1000.0",
      "coin": coin,
      "totalSupply": "1000.0",
      "dayBaseVlm": "95.0"
    });
    let ctx: spot::AssetContext = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(ctx.coin(), &expected);
    assert_eq!(serde_json::to_value(ctx).unwrap(), raw);
  }

  let invalid_ctx = json!({
    "prevDayPx": "1.0",
    "dayNtlVlm": "100.0",
    "markPx": "1.05",
    "circulatingSupply": "1000.0",
    "coin": "BTC",
    "totalSupply": "1000.0",
    "dayBaseVlm": "95.0"
  });
  assert!(serde_json::from_value::<spot::AssetContext>(invalid_ctx).is_err());
}

#[test]
fn outcome_balance_identifier_blocks_asset_balance_fallthrough() {
  const ACTIVE_ZERO: OutcomeBalanceIdentifier =
    OutcomeBalanceIdentifier::Active(OutcomeId::new(0).token_identifier(OutcomeSide::Yes));
  const ACTIVE_459410: OutcomeBalanceIdentifier =
    OutcomeBalanceIdentifier::Active(OutcomeId::new(45941).token_identifier(OutcomeSide::Yes));
  const SETTLED_ZERO: OutcomeBalanceIdentifier =
    OutcomeBalanceIdentifier::Settled(OutcomeId::new(0));
  const SETTLED_10970: OutcomeBalanceIdentifier =
    OutcomeBalanceIdentifier::Settled(OutcomeId::new(10970));
  const SETTLED_MAX: OutcomeBalanceIdentifier =
    OutcomeBalanceIdentifier::Settled(OutcomeId::new(u64::MAX));

  assert_round_trip(json!("+0"), ACTIVE_ZERO);
  assert_round_trip(json!("+459410"), ACTIVE_459410);
  assert_round_trip(json!("o0"), SETTLED_ZERO);
  assert_round_trip(json!("o10970"), SETTLED_10970);
  assert_round_trip(json!(format!("o{}", u64::MAX)), SETTLED_MAX);

  assert_eq!(ACTIVE_459410.outcome(), OutcomeId::new(45941));
  assert_eq!(ACTIVE_459410.side(), Some(OutcomeSide::Yes));
  assert_eq!(ACTIVE_459410.to_string(), "+459410");
  assert_eq!(SETTLED_10970.outcome(), OutcomeId::new(10970));
  assert_eq!(SETTLED_10970.side(), None);
  assert_eq!(SETTLED_10970.to_string(), "o10970");
  assert!(ACTIVE_459410.is_active());
  assert!(SETTLED_10970.is_settled());

  for invalid in [
    "",
    "+",
    "+00",
    "+01",
    "+12",
    "o",
    "o00",
    "o01",
    "o-1",
    "oabc",
    "o18446744073709551616",
    "USDC",
    "#10",
    "@1",
  ] {
    assert!(
      invalid.parse::<OutcomeBalanceIdentifier>().is_err(),
      "{invalid}"
    );
    assert!(
      serde_json::from_value::<OutcomeBalanceIdentifier>(json!(invalid)).is_err(),
      "{invalid}"
    );
  }

  for (coin, expected) in [("+459410", ACTIVE_459410), ("o10970", SETTLED_10970)] {
    let raw = json!({
      "coin": coin,
      "total": "10.0",
      "hold": "0.0",
      "entryNtl": "4.5"
    });
    let balance: spot::AssetOrMarketBalance = serde_json::from_value(raw.clone()).unwrap();
    let market = balance.try_unwrap_market_ref().unwrap();
    assert_eq!(market.coin(), &expected);
    assert_eq!(serde_json::to_value(&balance).unwrap(), raw);
  }

  let valid_asset = json!({
    "coin": "USDC",
    "token": 0,
    "total": "100.0",
    "hold": "0.0",
    "entryNtl": "0.0"
  });
  let asset: spot::AssetOrMarketBalance = serde_json::from_value(valid_asset.clone()).unwrap();
  assert!(asset.is_asset());
  assert_eq!(serde_json::to_value(&asset).unwrap(), valid_asset);

  // A malformed optional field on an asset balance must fail rather than fall through
  // into MarketBalance when `strict-serde` is disabled.
  let malformed_asset = json!({
    "coin": "USDC",
    "token": 0,
    "total": "100.0",
    "hold": "0.0",
    "entryNtl": "0.0",
    "ltv": 123
  });
  assert!(serde_json::from_value::<spot::AssetOrMarketBalance>(malformed_asset).is_err());
}

#[test]
fn outcome_sub_deployer_operation_covers_known_variants_and_unknown_fallback() {
  let known = [
    (
      "registerStandaloneOutcomeFromTemplate",
      OutcomeSubDeployerOperation::RegisterStandaloneOutcomeFromTemplate,
    ),
    (
      "registerQuestionFromTemplate",
      OutcomeSubDeployerOperation::RegisterQuestionFromTemplate,
    ),
    (
      "registerAndAssociateNamedOutcomeFromTemplate",
      OutcomeSubDeployerOperation::RegisterAndAssociateNamedOutcomeFromTemplate,
    ),
    ("settleOutcome", OutcomeSubDeployerOperation::SettleOutcome),
    (
      "settleQuestion",
      OutcomeSubDeployerOperation::SettleQuestion,
    ),
  ];

  for (wire, expected) in known {
    assert_round_trip(json!(wire), expected.clone());
    assert_eq!(expected.as_str(), wire);
    assert_eq!(expected.to_string(), wire);
    assert_eq!(expected, wire);
    assert_eq!(wire, expected);
    assert_eq!(OutcomeSubDeployerOperation::from(wire), expected);
    assert!(!expected.is_other());
  }

  let unknown = OutcomeSubDeployerOperation::from("futureTemplateOp");
  assert!(unknown.is_other());
  assert_eq!(unknown.as_str(), "futureTemplateOp");
  assert_eq!(
    serde_json::to_value(&unknown).unwrap(),
    json!("futureTemplateOp")
  );
  let unknown_de = serde_json::from_value::<OutcomeSubDeployerOperation>(json!("futureTemplateOp"));
  if cfg!(feature = "strict-serde") {
    assert!(unknown_de.is_err());
  } else {
    assert_eq!(unknown_de.unwrap(), unknown);
  }

  let raw_grant = json!([
    "futureTemplateOp",
    ["0x051dbfc562d44e4a01ebb986da35a47ab4f346db"]
  ]);
  let grant_de = serde_json::from_value::<OutcomeSubDeployerGrant>(raw_grant.clone());
  if cfg!(feature = "strict-serde") {
    assert!(grant_de.is_err());
  } else {
    let grant = grant_de.unwrap();
    assert!(grant.operation().is_other());
    assert_eq!(grant.operation_ref(), "futureTemplateOp");
    assert_eq!(serde_json::to_value(&grant).unwrap(), raw_grant);
  }

  assert!(serde_json::from_value::<OutcomeSubDeployerOperation>(json!(123)).is_err());
}

#[test]
fn perps_sub_deployer_permission_models_functions_grants_and_unknowns() {
  let known_functions = [
    ("registerAsset", SubDeployerFunction::RegisterAsset),
    ("registerAsset2", SubDeployerFunction::RegisterAsset2),
    ("setOracle", SubDeployerFunction::SetOracle),
    (
      "setFundingMultipliers",
      SubDeployerFunction::SetFundingMultipliers,
    ),
    (
      "setFundingInterestRates",
      SubDeployerFunction::SetFundingInterestRates,
    ),
    ("setFundingClamps", SubDeployerFunction::SetFundingClamps),
    ("haltTrading", SubDeployerFunction::HaltTrading),
    ("insertMarginTable", SubDeployerFunction::InsertMarginTable),
    ("setMarginTableIds", SubDeployerFunction::SetMarginTableIds),
    ("setFeeRecipient", SubDeployerFunction::SetFeeRecipient),
    (
      "setOpenInterestCaps",
      SubDeployerFunction::SetOpenInterestCaps,
    ),
    ("setMarginModes", SubDeployerFunction::SetMarginModes),
    ("setDeployerFees", SubDeployerFunction::SetDeployerFees),
    ("setPerpAnnotation", SubDeployerFunction::SetPerpAnnotation),
    ("disableDex", SubDeployerFunction::DisableDex),
  ];

  for (wire, expected) in known_functions {
    assert_round_trip(json!(wire), expected.clone());
    assert_eq!(expected.as_str(), wire);
    assert_eq!(expected.to_string(), wire);
    assert_eq!(expected, wire);
    assert!(!expected.is_other());
  }

  let unknown_fn = SubDeployerFunction::from("setGrowthModes");
  assert!(unknown_fn.is_other());
  assert_eq!(
    serde_json::to_value(&unknown_fn).unwrap(),
    json!("setGrowthModes")
  );
  let unknown_fn_de = serde_json::from_value::<SubDeployerFunction>(json!("setGrowthModes"));
  if cfg!(feature = "strict-serde") {
    assert!(unknown_fn_de.is_err());
  } else {
    assert_eq!(unknown_fn_de.unwrap(), unknown_fn);
  }

  let known_grants = [
    ("modifyApproval", SubDeployerGrantOperation::ModifyApproval),
    (
      "modifyBackstopLiquidatorApproval",
      SubDeployerGrantOperation::ModifyBackstopLiquidatorApproval,
    ),
    ("setReduceOnly", SubDeployerGrantOperation::SetReduceOnly),
    ("cancel", SubDeployerGrantOperation::Cancel),
    ("cancelAll", SubDeployerGrantOperation::CancelAll),
    ("order", SubDeployerGrantOperation::Order),
    ("sendAsset", SubDeployerGrantOperation::SendAsset),
    ("setOracle", SubDeployerGrantOperation::SetOracle),
  ];

  for (wire, expected) in known_grants {
    assert_round_trip(json!(wire), expected.clone());
    assert_eq!(expected.as_str(), wire);
    assert_eq!(expected.to_string(), wire);
    assert_eq!(expected, wire);
    assert!(!expected.is_other());
  }

  let unknown_grant_op = SubDeployerGrantOperation::from("futureHip3StarOp");
  assert!(unknown_grant_op.is_other());
  assert_eq!(
    serde_json::to_value(&unknown_grant_op).unwrap(),
    json!("futureHip3StarOp")
  );
  let unknown_grant_de =
    serde_json::from_value::<SubDeployerGrantOperation>(json!("futureHip3StarOp"));
  if cfg!(feature = "strict-serde") {
    assert!(unknown_grant_de.is_err());
  } else {
    assert_eq!(unknown_grant_de.unwrap(), unknown_grant_op);
  }

  let fn_perm_raw = json!(["setOracle", ["0x051dbfc562d44e4a01ebb986da35a47ab4f346db"]]);
  let fn_perm: SubDeployerPermission = serde_json::from_value(fn_perm_raw.clone()).unwrap();
  assert!(fn_perm.target().is_function());
  assert_eq!(fn_perm.function(), Some(&SubDeployerFunction::SetOracle));
  assert_eq!(fn_perm.function_name(), Some("setOracle"));
  assert!(fn_perm.grant().is_none());
  assert_eq!(serde_json::to_value(&fn_perm).unwrap(), fn_perm_raw);

  let unknown_fn_perm_raw = json!([
    "setGrowthModes",
    ["0x051dbfc562d44e4a01ebb986da35a47ab4f346db"]
  ]);
  let unknown_fn_perm_de =
    serde_json::from_value::<SubDeployerPermission>(unknown_fn_perm_raw.clone());
  if cfg!(feature = "strict-serde") {
    assert!(unknown_fn_perm_de.is_err());
  } else {
    let unknown_fn_perm = unknown_fn_perm_de.unwrap();
    assert_eq!(unknown_fn_perm.function(), Some(&unknown_fn));
    assert_eq!(unknown_fn_perm.function_name(), Some("setGrowthModes"));
    assert_eq!(
      serde_json::to_value(&unknown_fn_perm).unwrap(),
      unknown_fn_perm_raw
    );
  }

  let grant_perm_raw = json!([
    {"hip3Star": "futureHip3StarOp"},
    ["0x051dbfc562d44e4a01ebb986da35a47ab4f346db"]
  ]);
  let grant_perm_de = serde_json::from_value::<SubDeployerPermission>(grant_perm_raw.clone());
  if cfg!(feature = "strict-serde") {
    assert!(grant_perm_de.is_err());
  } else {
    let grant_perm = grant_perm_de.unwrap();
    assert!(grant_perm.target().is_grant());
    assert!(grant_perm.function().is_none());
    assert!(grant_perm.function_name().is_none());
    let grant: &SubDeployerGrant = grant_perm.grant().unwrap();
    assert_eq!(grant.hip3_star(), &unknown_grant_op);
    assert_eq!(grant.hip3_star_ref(), "futureHip3StarOp");
    assert_eq!(serde_json::to_value(&grant_perm).unwrap(), grant_perm_raw);
  }

  for invalid in [json!(123), json!([]), json!(null), json!({})] {
    assert!(serde_json::from_value::<SubDeployerTarget>(invalid).is_err());
  }

  let with_extra =
    serde_json::from_value::<SubDeployerTarget>(json!({"hip3Star": "order", "extra": true}));
  if cfg!(feature = "strict-serde") {
    assert!(with_extra.is_err());
  } else {
    assert_eq!(
      with_extra.unwrap().try_unwrap_grant().unwrap().hip3_star(),
      &SubDeployerGrantOperation::Order
    );
  }
}

#[test]
fn open_enums_support_from_str_and_from_conversions() {
  for (wire, expected) in [
    ("enabled", GrowthMode::Enabled),
    ("disabled", GrowthMode::Disabled),
  ] {
    assert_eq!(wire.parse::<GrowthMode>().unwrap(), expected);
    assert_eq!(GrowthMode::from(wire), expected);
    assert_eq!(
      GrowthMode::from(hypercurl::Utf8Bytes::copy_from_str(wire)),
      expected
    );
    assert_eq!(GrowthMode::from(wire.to_string()), expected);
    assert_eq!(expected.as_ref(), wire);
    assert_eq!(expected, wire);
    assert_eq!(wire, expected);
  }
  assert!("unknown".parse::<GrowthMode>().unwrap().is_other());
  assert!(GrowthMode::from("unknown").is_other());

  for (wire, expected) in [
    ("normal", MarginMode::Normal),
    ("strictIsolated", MarginMode::StrictIsolated),
    ("noCross", MarginMode::NoCross),
  ] {
    assert_eq!(wire.parse::<MarginMode>().unwrap(), expected);
    assert_eq!(MarginMode::from(wire), expected);
    assert_eq!(
      MarginMode::from(hypercurl::Utf8Bytes::copy_from_str(wire)),
      expected
    );
    assert_eq!(MarginMode::from(wire.to_string()), expected);
    assert_eq!(expected.as_ref(), wire);
    assert_eq!(expected, wire);
  }
  assert!("unknown".parse::<MarginMode>().unwrap().is_other());
  assert!(MarginMode::from("unknown").is_other());

  for (wire, expected) in [
    ("dateTime", ValueFormat::DateTime),
    ("date", ValueFormat::Date),
    ("string", ValueFormat::String),
    ("shortString", ValueFormat::ShortString),
    ("hlPerp", ValueFormat::HlPerp),
    ("uInt", ValueFormat::UInt),
    ("uDecimal", ValueFormat::UDecimal),
  ] {
    assert_eq!(wire.parse::<ValueFormat>().unwrap(), expected);
    assert_eq!(ValueFormat::from(wire), expected);
    assert_eq!(
      ValueFormat::from(hypercurl::Utf8Bytes::copy_from_str(wire)),
      expected
    );
    assert_eq!(ValueFormat::from(wire.to_string()), expected);
    assert_eq!(expected.as_ref(), wire);
    assert_eq!(expected, wire);
  }
  assert!("unknown".parse::<ValueFormat>().unwrap().is_other());
  assert!(ValueFormat::from("unknown").is_other());

  assert_eq!(u8::from(OutcomeSide::Yes), 0);
  assert_eq!(u8::from(OutcomeSide::No), 1);
  assert_eq!(OutcomeSide::try_from(0).unwrap(), OutcomeSide::Yes);
  assert_eq!(OutcomeSide::try_from(1).unwrap(), OutcomeSide::No);
  assert!(OutcomeSide::try_from(2).is_err());
}

#[test]
fn identifiers_and_newtypes_support_try_from_from_str_and_display() {
  use std::collections::HashMap;

  assert_eq!(
    SpotPairIdentifier::try_from("PURR/USDC").unwrap(),
    SpotPairIdentifier::PURR_USDC
  );
  assert_eq!(
    SpotPairIdentifier::try_from(String::from("@107")).unwrap(),
    SpotPairIdentifier::from_index(SpotPairIndex::new(107))
  );
  assert_eq!(
    SpotMarketIdentifier::try_from("#512040").unwrap(),
    SpotMarketIdentifier::Outcome(OutcomeId::new(51204).market_identifier(OutcomeSide::Yes))
  );
  assert_eq!(
    SpotMarketIdentifier::try_from(String::from("@107")).unwrap(),
    SpotMarketIdentifier::Spot(SpotPairIdentifier::from_index(SpotPairIndex::new(107)))
  );
  assert_eq!(
    PerpsMarketIdentifier::try_from("xyz:AAPL").unwrap(),
    PerpsMarketIdentifier::try_from(String::from("xyz:AAPL")).unwrap()
  );
  assert_eq!(
    OutcomeMarketIdentifier::try_from("#10").unwrap(),
    OutcomeId::new(1).market_identifier(OutcomeSide::Yes)
  );
  assert_eq!(
    OutcomeTokenIdentifier::try_from(String::from("+11")).unwrap(),
    OutcomeId::new(1).token_identifier(OutcomeSide::No)
  );
  assert_eq!(
    OutcomeBalanceIdentifier::try_from("o42").unwrap(),
    OutcomeBalanceIdentifier::Settled(OutcomeId::new(42))
  );
  assert_eq!(
    OutcomeBalanceIdentifier::try_from(String::from("+420")).unwrap(),
    OutcomeBalanceIdentifier::Active(OutcomeId::new(42).token_identifier(OutcomeSide::Yes))
  );

  let spot_mkt = MarketIdentifier::try_from("@107").unwrap();
  assert_eq!(
    SpotMarketIdentifier::try_from(spot_mkt).unwrap(),
    SpotMarketIdentifier::Spot(SpotPairIdentifier::from_index(SpotPairIndex::new(107)))
  );
  let perp_mkt = MarketIdentifier::try_from(String::from("BTC")).unwrap();
  assert_eq!(SpotMarketIdentifier::try_from(perp_mkt).unwrap_err(), "BTC");

  let mut by_perp: HashMap<PerpsMarketIdentifier, u8> = HashMap::new();
  by_perp.insert(PerpsMarketIdentifier::try_from("xyz:AAPL").unwrap(), 1);
  assert_eq!(by_perp.get("xyz:AAPL"), Some(&1));

  assert_eq!("8".parse::<SizeDecimals>().unwrap(), SizeDecimals::new(8));
  assert_eq!(SizeDecimals::new(8).to_string(), "8");
  assert_eq!("18".parse::<WeiDecimals>().unwrap(), WeiDecimals::new(18));
  assert_eq!(
    "-5".parse::<EvmExtraWeiDecimals>().unwrap(),
    EvmExtraWeiDecimals::new(-5)
  );
  assert_eq!(EvmExtraWeiDecimals::new(-5).to_string(), "-5");
  assert_eq!("50".parse::<MaxLeverage>().unwrap(), MaxLeverage::new(50));
  assert_eq!("42".parse::<TokenIndex>().unwrap(), TokenIndex::new(42));
  assert_eq!(
    "107".parse::<SpotPairIndex>().unwrap(),
    SpotPairIndex::new(107)
  );
  assert_eq!(
    "7".parse::<PerpsMarketIndex>().unwrap(),
    PerpsMarketIndex::new(7)
  );
  assert_eq!(
    "30".parse::<MarginTableId>().unwrap(),
    MarginTableId::new(30)
  );
  assert_eq!("823".parse::<QuestionId>().unwrap(), QuestionId::new(823));
  assert_eq!("10970".parse::<OutcomeId>().unwrap(), OutcomeId::new(10970));
  assert_eq!(
    "99".parse::<OutcomeSideTokenId>().unwrap(),
    OutcomeSideTokenId::new(99)
  );
  assert_eq!(OutcomeId::new(10970).to_string(), "10970");
  assert!("not-a-number".parse::<OutcomeId>().is_err());

  let fee = DeployerFeeScale::try_from("0.25").unwrap();
  assert_eq!(
    fee,
    DeployerFeeScale::try_from(String::from("0.25")).unwrap()
  );
  assert_eq!(
    fee,
    DeployerFeeScale::try_from(hypercurl::Utf8Bytes::from_static("0.25")).unwrap()
  );
  assert_eq!(fee.to_string(), "0.25");
  assert!(DeployerFeeScale::try_from("bad").is_err());

  let sym: TokenSymbol = "HYPE".parse().unwrap();
  assert_eq!(sym, "HYPE");
  assert_eq!(sym.to_string(), "HYPE");
  assert_eq!(TokenSymbol::from(String::from("HYPE")), sym);
  let mut by_sym: HashMap<TokenSymbol, u8> = HashMap::new();
  by_sym.insert(sym, 1);
  assert_eq!(by_sym.get("HYPE"), Some(&1));

  let desc: DescriptionText = "a:1|b:2".parse().unwrap();
  assert_eq!(desc, "a:1|b:2");
  assert_eq!(desc.to_string(), "a:1|b:2");
  assert_eq!(desc.get_param("b"), Some("2"));

  let tmpl: TemplatedText = "template:binaryPrice".parse().unwrap();
  assert_eq!(tmpl, "template:binaryPrice");
  assert_eq!(tmpl.to_string(), "template:binaryPrice");
  assert_eq!(tmpl.template_name(), Some("binaryPrice"));
}

#[test]
fn spot_models_and_outcome_question_reuse_token_symbol_and_description_text() {
  let token_info: spot::TokenInfo = serde_json::from_value(json!({
    "name": "USDC",
    "szDecimals": 8,
    "weiDecimals": 0,
    "index": 0,
    "tokenId": "0x00000000000000000000000000000001",
    "isCanonical": true,
    "deployerTradingFeeShare": "0"
  }))
  .unwrap();
  let usdc = TokenSymbol::USDC;
  let symbol: &TokenSymbol = token_info.name();
  assert_eq!(symbol, &usdc);
  assert_eq!(token_info.name_ref(), "USDC");

  let spec: spot::TokenSpecification = serde_json::from_value(json!({
    "name": "HYPE",
    "szDecimals": 2,
    "weiDecimals": 8
  }))
  .unwrap();
  let spec_symbol: &TokenSymbol = spec.name();
  assert_eq!(spec_symbol, "HYPE");
  assert_eq!(spec.name_ref(), "HYPE");

  let details: spot::TokenDetails = serde_json::from_value(json!({
    "name": "USDC",
    "maxSupply": "1000.0",
    "totalSupply": "1000.0",
    "circulatingSupply": "1000.0",
    "szDecimals": 8,
    "weiDecimals": 0,
    "midPx": "1.0",
    "markPx": "1.0",
    "prevDayPx": "1.0",
    "seededUsdc": "0.0",
    "nonCirculatingUserBalances": [],
    "futureEmissions": "0.0"
  }))
  .unwrap();
  let details_symbol: &TokenSymbol = details.name();
  assert_eq!(details_symbol, &usdc);
  assert_eq!(details.name_ref(), "USDC");

  let state: spot::ClearinghouseState = serde_json::from_value(json!({
    "balances": [{
      "coin": "USDC",
      "token": 0,
      "total": "10.0",
      "hold": "0.0",
      "entryNtl": "0.0"
    }],
    "evmEscrows": [{
      "coin": "HYPE",
      "token": 150,
      "total": "2.5"
    }]
  }))
  .unwrap();
  let asset_coin: &TokenSymbol = state.balances_ref()[0]
    .try_unwrap_asset_ref()
    .unwrap()
    .coin();
  assert_eq!(asset_coin, &usdc);
  let escrow_coin: &TokenSymbol = state.evm_escrows_ref()[0].coin();
  assert_eq!(escrow_coin, "HYPE");

  let question: prediction::OutcomeQuestion = serde_json::from_value(json!({
    "question": 42,
    "name": "template:awardWinner",
    "description": "award:MVP|year:2026",
    "fallbackOutcome": 100,
    "namedOutcomes": [101],
    "settledNamedOutcomes": []
  }))
  .unwrap();
  let desc: &DescriptionText = question.description();
  assert_eq!(desc.get_param("award"), Some("MVP"));
  assert_eq!(desc.get_param("year"), Some("2026"));
  assert_eq!(question.description_ref(), "award:MVP|year:2026");
}

#[test]
fn decimal_wrapper_preserves_wire_scale_and_rejects_json_numbers() {
  let zero_point_zero: Decimal = "0.0".parse().unwrap();
  assert_eq!(zero_point_zero, Decimal::ZERO);
  assert!(zero_point_zero.is_zero());
  assert!(!zero_point_zero.is_negative());
  assert!(!zero_point_zero.is_positive());
  assert_eq!(zero_point_zero.to_string(), "0.0");
  assert_round_trip(json!("0.0"), zero_point_zero);

  let neg_zero: Decimal = "-0.0".parse().unwrap();
  assert!(neg_zero.is_zero());
  assert!(!neg_zero.is_negative());

  let neg = Decimal::try_from("-0.00280339").unwrap();
  assert!(neg.is_negative());
  assert!(!neg.is_positive());
  assert_eq!(neg.abs(), Decimal::try_from("0.00280339").unwrap());
  assert_eq!(-neg, neg.abs());
  assert_round_trip(json!("-0.00280339"), neg);

  let wide = Decimal::try_from(String::from("184467440737095.53125")).unwrap();
  assert!(wide.is_positive());
  assert_round_trip(json!("184467440737095.53125"), wide);

  assert_eq!(
    Decimal::try_from(hypercurl::Utf8Bytes::from_static("1.50")).unwrap(),
    Decimal::try_from("1.5").unwrap()
  );
  assert_eq!(Decimal::from(10u64), Decimal::TEN);
  assert_eq!(Decimal::ONE + Decimal::ONE, Decimal::from(2i32));
  assert_eq!(Decimal::TEN - Decimal::ONE, Decimal::from(9u8));
  assert_eq!(
    Decimal::from(3u8).checked_mul(Decimal::from(4u8)),
    Some(Decimal::from(12u8))
  );
  assert_eq!(Decimal::ONE.checked_div(Decimal::ZERO), None);

  assert!(matches!(
    "not-a-decimal".parse::<Decimal>(),
    Err(ParseDecimalError { .. })
  ));
  for bare_number in [json!(0), json!(1.0), json!(-5), json!(true)] {
    assert!(serde_json::from_value::<Decimal>(bare_number).is_err());
  }
}

#[test]
fn spot_clearinghouse_and_token_details_decimals_round_trip_strictly() {
  let state_raw = json!({
    "balances": [],
    "evmEscrows": [{"coin": "HYPE", "token": 150, "total": "2.50"}],
    "portfolioMarginRatio": "0.125",
    "tokenToPortfolioBorrowRatio": [[0, "0.0"]],
    "tokenToPortfolioSupplyRatio": [[1, "0.75"]],
    "tokenToAvailableAfterMaintenance": [[0, "10.1003657"]]
  });
  let state: spot::ClearinghouseState = serde_json::from_value(state_raw.clone()).unwrap();
  assert_eq!(
    state.evm_escrows_ref()[0].total(),
    &Decimal::try_from("2.50").unwrap()
  );
  assert_eq!(
    state.portfolio_margin_ratio(),
    Some(&Decimal::try_from("0.125").unwrap())
  );
  let ratio: spot::TokenRatio = state.token_to_portfolio_borrow_ratio_ref()[0];
  let ratio_copy: spot::TokenRatio = ratio;
  assert_eq!(ratio_copy.ratio(), &Decimal::ZERO);
  let avail: spot::TokenToAvailableAfterMaintenance =
    state.token_to_available_after_maintenance_ref()[0];
  let avail_copy: spot::TokenToAvailableAfterMaintenance = avail;
  assert_eq!(
    avail_copy.amount(),
    &Decimal::try_from("10.1003657").unwrap()
  );
  assert_eq!(serde_json::to_value(&state).unwrap(), state_raw);

  for mut invalid in [
    {
      let mut v = state_raw.clone();
      v["portfolioMarginRatio"] = json!(0.125);
      v
    },
    {
      let mut v = state_raw.clone();
      v["evmEscrows"][0]["total"] = json!(2.5);
      v
    },
    {
      let mut v = state_raw.clone();
      v["tokenToPortfolioBorrowRatio"][0][1] = json!(0.0);
      v
    },
    {
      let mut v = state_raw.clone();
      v["tokenToAvailableAfterMaintenance"][0][1] = json!(10.1);
      v
    },
  ] {
    assert!(serde_json::from_value::<spot::ClearinghouseState>(invalid.take()).is_err());
  }

  let base_details = json!({
    "name": "NEWTOK",
    "maxSupply": "1000000.0",
    "totalSupply": "500000.0",
    "circulatingSupply": "250000.5",
    "szDecimals": 2,
    "weiDecimals": 8,
    "midPx": null,
    "markPx": "1.25",
    "prevDayPx": "1.0",
    "deployGas": "0.0",
    "seededUsdc": "1000.0",
    "nonCirculatingUserBalances": [],
    "futureEmissions": "0.0"
  });
  let parsed: spot::TokenDetails = serde_json::from_value(base_details.clone()).unwrap();
  assert_eq!(parsed.mid_price(), None);
  assert_eq!(parsed.mark_price(), &Decimal::try_from("1.25").unwrap());
  assert_eq!(parsed.deploy_gas(), Some(&Decimal::ZERO));
  assert_eq!(parsed.seeded_usdc(), &Decimal::from(1000u64));
  let encoded = serde_json::to_value(&parsed).unwrap();
  assert!(encoded.get("midPx").is_none());
  assert_eq!(encoded["deployGas"], "0.0");

  let mut with_mid = base_details.clone();
  with_mid["midPx"] = json!("1.245");
  let parsed_with_mid: spot::TokenDetails = serde_json::from_value(with_mid.clone()).unwrap();
  assert_eq!(
    parsed_with_mid.mid_price(),
    Some(&Decimal::try_from("1.245").unwrap())
  );
  assert_eq!(serde_json::to_value(&parsed_with_mid).unwrap(), with_mid);

  let mut numeric_mid = base_details;
  numeric_mid["midPx"] = json!(1.245);
  assert!(serde_json::from_value::<spot::TokenDetails>(numeric_mid).is_err());
}

#[test]
fn spot_deploy_state_balances_and_outcome_meta_fee_scale_use_typed_numerics() {
  let share = DeployerTradingFeeShare::try_from("0.22").unwrap();
  assert!(share.is_valid());
  assert_eq!(share.to_string(), "0.22");
  assert_eq!(share.value(), Decimal::try_from("0.22").unwrap());
  assert!(DeployerTradingFeeShare::try_from("0.0").unwrap().is_valid());
  assert!(DeployerTradingFeeShare::try_from("1.0").unwrap().is_valid());
  assert!(
    !DeployerTradingFeeShare::try_from("-0.01")
      .unwrap()
      .is_valid()
  );
  assert!(
    !DeployerTradingFeeShare::try_from("1.01")
      .unwrap()
      .is_valid()
  );
  assert!(serde_json::from_value::<DeployerTradingFeeShare>(json!(0.22)).is_err());

  let deploy_raw = json!({
    "token": 1000,
    "spec": {"name": "TEST", "szDecimals": 3, "weiDecimals": 8},
    "deployerTradingFeeShare": "0.22",
    "spots": [],
    "maxSupply": "100000000000.0",
    "hyperliquidityGenesisBalance": "1000000000.0",
    "totalGenesisBalanceWei": "10000000000000000000",
    "userGenesisBalances": [],
    "existingTokenGenesisBalances": [],
    "blacklistUsers": []
  });
  let deploy: spot::TokenDeployState = serde_json::from_value(deploy_raw.clone()).unwrap();
  assert_eq!(deploy.deployer_trading_fee_share(), &share);
  assert_eq!(
    deploy.max_supply(),
    Some(&Decimal::try_from("100000000000.0").unwrap())
  );
  assert_eq!(
    deploy.hyperliquidity_genesis_balance(),
    &Decimal::try_from("1000000000.0").unwrap()
  );
  assert_eq!(
    deploy.total_genesis_balance_wei(),
    10_000_000_000_000_000_000_u128
  );
  assert_eq!(serde_json::to_value(&deploy).unwrap(), deploy_raw);

  let mut max_wei = deploy_raw.clone();
  max_wei["totalGenesisBalanceWei"] = json!(u128::MAX.to_string());
  let max_deploy: spot::TokenDeployState = serde_json::from_value(max_wei.clone()).unwrap();
  assert_eq!(max_deploy.total_genesis_balance_wei(), u128::MAX);
  assert_eq!(serde_json::to_value(&max_deploy).unwrap(), max_wei);

  for bad_wei in [
    json!(0),
    json!(""),
    json!("00"),
    json!("01"),
    json!("-1"),
    json!("1.0"),
    json!("340282366920938463463374607431768211456"),
  ] {
    let mut invalid = deploy_raw.clone();
    invalid["totalGenesisBalanceWei"] = bad_wei;
    assert!(serde_json::from_value::<spot::TokenDeployState>(invalid).is_err());
  }

  let asset_raw = json!({
    "coin": "USDC",
    "token": 0,
    "total": "10.1003657",
    "hold": "0.0",
    "entryNtl": "0.0",
    "spotHold": "1.25",
    "ltv": "0.0",
    "borrowed": "2.5",
    "supplied": "10.1003657"
  });
  let asset: spot::AssetBalance = serde_json::from_value(asset_raw.clone()).unwrap();
  assert_eq!(asset.total(), &Decimal::try_from("10.1003657").unwrap());
  assert_eq!(asset.hold(), &Decimal::ZERO);
  assert_eq!(asset.entry_ntl(), &Decimal::ZERO);
  assert_eq!(asset.spot_hold(), Some(&Decimal::try_from("1.25").unwrap()));
  assert_eq!(asset.ltv(), Some(&Decimal::ZERO));
  assert_eq!(asset.borrowed(), Some(&Decimal::try_from("2.5").unwrap()));
  assert_eq!(
    asset.supplied(),
    Some(&Decimal::try_from("10.1003657").unwrap())
  );
  assert_eq!(serde_json::to_value(&asset).unwrap(), asset_raw);

  let market_raw = json!({
    "coin": "+459410",
    "total": "10.0",
    "hold": "1.5",
    "entryNtl": "4.25"
  });
  let market: spot::MarketBalance = serde_json::from_value(market_raw.clone()).unwrap();
  let market_copy: spot::MarketBalance = market;
  assert_eq!(market_copy.total(), &Decimal::from(10u64));
  assert_eq!(market_copy.hold(), &Decimal::try_from("1.5").unwrap());
  assert_eq!(market_copy.entry_ntl(), &Decimal::try_from("4.25").unwrap());
  assert_eq!(serde_json::to_value(market_copy).unwrap(), market_raw);

  let meta_raw = json!({
    "outcomes": [],
    "questions": [],
    "deployers": [],
    "feeScale": "1.0"
  });
  let meta: prediction::OutcomeMeta = serde_json::from_value(meta_raw.clone()).unwrap();
  assert_eq!(meta.fee_scale(), &Decimal::ONE);
  assert_eq!(serde_json::to_value(&meta).unwrap(), meta_raw);

  let mut numeric_fee = meta_raw;
  numeric_fee["feeScale"] = json!(1.0);
  assert!(serde_json::from_value::<prediction::OutcomeMeta>(numeric_fee).is_err());
}

#[test]
fn all_mids_and_perp_dexs_deserialize_directly_with_decimal_values() {
  let mids_raw = json!({
    "BTC": "68000.5",
    "@107": "15.25",
    "#512040": "0.60"
  });
  let mids: AllMids = serde_json::from_value(mids_raw.clone()).unwrap();
  assert_eq!(mids.len(), 3);
  assert_eq!(
    mids
      .iter()
      .find(|entry| entry.name() == &MarketIdentifier::try_from("BTC").unwrap())
      .unwrap()
      .value(),
    &Decimal::try_from("68000.5").unwrap()
  );
  assert_eq!(serde_json::to_value(&mids).unwrap(), mids_raw);
  assert_eq!(mids.clone().into_vec().len(), 3);
  assert!(serde_json::from_value::<AllMids>(json!({"BTC": 68000.5})).is_err());
  let wrong_type_err = serde_json::from_value::<AllMids>(json!([])).unwrap_err();
  assert!(
    wrong_type_err
      .to_string()
      .contains("a map of market identifiers to mid prices"),
    "{wrong_type_err}"
  );

  let dexs_raw = json!([
    null,
    {
      "name": "xyz",
      "fullName": "XYZ Exchange",
      "deployer": "0x051dbfc562d44e4a01ebb986da35a47ab4f346db",
      "assetToStreamingOiCap": [["xyz:AAPL", "25000000.0"]],
      "subDeployers": [],
      "assetToFundingMultiplier": [["xyz:AAPL", "0.5"]],
      "assetToFundingInterestRate": [["xyz:AAPL", "-0.00280339"]],
      "assetToFundingClamp": [["xyz:AAPL", "0.0003"]]
    }
  ]);
  let dexs: ResponseData<Vec<Dex>> = serde_json::from_value(dexs_raw.clone()).unwrap();
  assert_eq!(dexs.len(), 1);
  assert_eq!(
    dexs[0].asset_to_streaming_oi_cap_ref()[0].oi_cap(),
    &Decimal::try_from("25000000.0").unwrap()
  );
  assert_eq!(
    dexs[0].asset_to_funding_multiplier_ref()[0].multiplier(),
    &Decimal::try_from("0.5").unwrap()
  );
  assert_eq!(
    dexs[0].asset_to_funding_interest_rate_ref()[0].rate(),
    &Decimal::try_from("-0.00280339").unwrap()
  );
  assert_eq!(
    dexs[0].asset_to_funding_clamp_ref()[0].clamp(),
    &Decimal::try_from("0.0003").unwrap()
  );
  assert!(dexs[0].asset_to_funding_premium_formula().is_none());
  assert!(dexs[0].asset_to_funding_premium_formula_ref().is_empty());
  assert!(dexs[0].asset_to_external_perp_px_bound().is_none());
  assert!(dexs[0].asset_to_external_perp_px_bound_ref().is_empty());
  assert_eq!(serde_json::to_value(&dexs).unwrap(), dexs_raw);
  // Plain `Vec<Dex>` serializes as a normal array without the API's leading `null`.
  let plain_dexs: Vec<Dex> = dexs.into_inner();
  assert_eq!(
    serde_json::to_value(&plain_dexs).unwrap(),
    json!([dexs_raw[1].clone()])
  );

  // Live perpDexs payloads include `assetToFundingPremiumFormula` and `assetToExternalPerpPxBound`
  // (either empty arrays or populated per-asset mappings).
  let mut live_dexs_raw = dexs_raw.clone();
  live_dexs_raw[1]["assetToFundingPremiumFormula"] = json!([["stt:ETH", "m"], ["stt:SOL", "s"]]);
  live_dexs_raw[1]["assetToExternalPerpPxBound"] = json!([["xyz:AAPL", "0.05"]]);
  let live_dexs: ResponseData<Vec<Dex>> = serde_json::from_value(live_dexs_raw.clone()).unwrap();
  assert_eq!(live_dexs[0].asset_to_funding_premium_formula_ref().len(), 2);
  assert_eq!(
    live_dexs[0].asset_to_funding_premium_formula_ref()[0]
      .formula()
      .as_str(),
    "m"
  );
  assert_eq!(
    live_dexs[0].asset_to_funding_premium_formula_ref()[1]
      .formula()
      .as_str(),
    "s"
  );
  assert_eq!(live_dexs[0].asset_to_external_perp_px_bound_ref().len(), 1);
  assert_eq!(
    live_dexs[0].asset_to_external_perp_px_bound_ref()[0].bound(),
    &Decimal::try_from("0.05").unwrap()
  );
  assert_eq!(serde_json::to_value(&live_dexs).unwrap(), live_dexs_raw);

  let mut empty_live_dexs_raw = dexs_raw.clone();
  empty_live_dexs_raw[1]["assetToFundingPremiumFormula"] = json!([]);
  empty_live_dexs_raw[1]["assetToExternalPerpPxBound"] = json!([]);
  let empty_live_dexs: ResponseData<Vec<Dex>> =
    serde_json::from_value(empty_live_dexs_raw.clone()).unwrap();
  assert!(
    empty_live_dexs[0]
      .asset_to_funding_premium_formula()
      .is_some()
  );
  assert!(
    empty_live_dexs[0]
      .asset_to_external_perp_px_bound()
      .is_some()
  );
  assert_eq!(
    serde_json::to_value(&empty_live_dexs).unwrap(),
    empty_live_dexs_raw
  );

  assert!(serde_json::from_value::<ResponseData<Vec<Dex>>>(json!([])).is_err());
  assert!(serde_json::from_value::<ResponseData<Vec<Dex>>>(json!([dexs_raw[1].clone()])).is_err());
  let mut numeric_rate = dexs_raw;
  numeric_rate[1]["assetToFundingInterestRate"][0][1] = json!(-0.0028);
  assert!(serde_json::from_value::<ResponseData<Vec<Dex>>>(numeric_rate).is_err());
}

#[test]
fn auction_status_and_market_contexts_are_copy_and_handle_non_borrowed_inputs() {
  let auction_raw = json!({
    "startTimeSeconds": 1795867200,
    "durationSeconds": 111600,
    "startGas": "500.0",
    "currentGas": "250.5",
    "endGas": "100.0"
  });
  let auction: spot::PairDeployAuctionStatus = serde_json::from_value(auction_raw.clone()).unwrap();
  let auction_copy: spot::PairDeployAuctionStatus = auction;
  assert_eq!(
    auction_copy.start_time().to_string(),
    "2026-11-28T12:00:00Z"
  );
  assert_eq!(auction_copy.duration_seconds().as_secs(), 111600);
  assert_eq!(
    auction_copy.start_gas(),
    &Decimal::try_from("500.0").unwrap()
  );
  assert_eq!(
    auction_copy.current_gas(),
    Some(&Decimal::try_from("250.5").unwrap())
  );
  assert_eq!(
    auction_copy.end_gas(),
    Some(&Decimal::try_from("100.0").unwrap())
  );
  assert_eq!(serde_json::to_value(auction_copy).unwrap(), auction_raw);

  let tier: perps::MarginTier =
    serde_json::from_value(json!({"lowerBound": "3000000.0", "maxLeverage": 50})).unwrap();
  let tier_copy: perps::MarginTier = tier;
  assert_eq!(
    tier_copy.lower_bound(),
    &Decimal::try_from("3000000.0").unwrap()
  );

  let perp_ctx_raw = json!({
    "prevDayPx": "67000.0",
    "dayNtlVlm": "123456789.5",
    "markPx": "68000.0",
    "midPx": "68000.5",
    "funding": "-0.0000053753",
    "openInterest": "1234.56",
    "premium": "-0.0004874113",
    "oraclePx": "68010.0",
    "impactPxs": ["67999.5", "68001.5"],
    "dayBaseVlm": "1800.25"
  });
  // `from_value`, `from_reader`, and escaped strings cannot lend `&str` to serde.
  let from_val: perps::AssetContext = serde_json::from_value(perp_ctx_raw.clone()).unwrap();
  let from_val_copy: perps::AssetContext = from_val;
  let escaped_json = br#"{"prevDayPx":"67000.0","dayNtlVlm":"123456789.5","markPx":"68000.0","midPx":"68000.5","funding":"-0.0000053753","openInterest":"1234.56","premium":"-0.0004874113","oraclePx":"68010.0","impactPxs":["67999\u002e5","68001\u002e5"],"dayBaseVlm":"1800.25"}"#;
  let from_reader: perps::AssetContext = serde_json::from_reader(&escaped_json[..]).unwrap();
  assert_eq!(from_val_copy, from_reader);
  let impact: perps::ImpactPrices = *from_val_copy.impact_pxs().unwrap();
  assert_eq!(impact.bid(), &Decimal::try_from("67999.5").unwrap());
  assert_eq!(impact.ask(), &Decimal::try_from("68001.5").unwrap());
  assert_eq!(
    from_val_copy.funding(),
    &Decimal::try_from("-0.0000053753").unwrap()
  );
  assert_eq!(serde_json::to_value(from_val_copy).unwrap(), perp_ctx_raw);

  let spot_ctx_raw = json!({
    "prevDayPx": "1.0",
    "dayNtlVlm": "100.0",
    "markPx": "1.05",
    "midPx": "1.04",
    "circulatingSupply": "1000.0",
    "coin": "@107",
    "totalSupply": "1000.0",
    "dayBaseVlm": "95.0"
  });
  let spot_ctx: spot::AssetContext = serde_json::from_value(spot_ctx_raw.clone()).unwrap();
  let spot_ctx_copy: spot::AssetContext = spot_ctx;
  assert_eq!(spot_ctx_copy.mark_px(), &Decimal::try_from("1.05").unwrap());
  assert_eq!(serde_json::to_value(spot_ctx_copy).unwrap(), spot_ctx_raw);

  let user_bal: spot::UserBalance = serde_json::from_value(json!([
    "0x051dbfc562d44e4a01ebb986da35a47ab4f346db",
    "42.5"
  ]))
  .unwrap();
  let user_bal_copy: spot::UserBalance = user_bal;
  assert_eq!(user_bal_copy.balance(), &Decimal::try_from("42.5").unwrap());

  let tok_bal: spot::TokenBalance = serde_json::from_value(json!([1, "100.0"])).unwrap();
  let tok_bal_copy: spot::TokenBalance = tok_bal;
  assert_eq!(tok_bal_copy.balance(), &Decimal::try_from("100.0").unwrap());

  let token_info: spot::TokenInfo = serde_json::from_value(json!({
    "name": "HYPE",
    "szDecimals": 2,
    "weiDecimals": 8,
    "index": 150,
    "tokenId": "0x00000000000000000000000000000001",
    "isCanonical": true,
    "deployerTradingFeeShare": "0.5"
  }))
  .unwrap();
  assert_eq!(
    token_info.deployer_trading_fee_share(),
    &DeployerTradingFeeShare::try_from("0.5").unwrap()
  );
  assert!(token_info.deployer_trading_fee_share().is_valid());
}

#[test]
fn market_order_fill_and_active_asset_models_validate_strict_serde() {
  use core::time::Duration;
  use hypercurl::{
    error::ParseCandleIntervalError,
    info::{
      BasicOpenOrder, CandleInterval, FillDirection, FillLiquidationMethod, L2Book, OrderId,
      OrderLookupId, OrderSide, OrderStatusKind, OrderStatusResponse, OrderType, TimeInForce,
      TradeId, TwapId, TwapSliceFill, perps::ActiveAssetData,
    },
  };

  // CandleInterval closed enum (all 14 intervals)
  let intervals = [
    (
      "1m",
      CandleInterval::OneMinute,
      Some(Duration::from_secs(60)),
    ),
    (
      "3m",
      CandleInterval::ThreeMinutes,
      Some(Duration::from_secs(180)),
    ),
    (
      "5m",
      CandleInterval::FiveMinutes,
      Some(Duration::from_secs(300)),
    ),
    (
      "15m",
      CandleInterval::FifteenMinutes,
      Some(Duration::from_secs(900)),
    ),
    (
      "30m",
      CandleInterval::ThirtyMinutes,
      Some(Duration::from_secs(1800)),
    ),
    (
      "1h",
      CandleInterval::OneHour,
      Some(Duration::from_secs(3600)),
    ),
    (
      "2h",
      CandleInterval::TwoHours,
      Some(Duration::from_secs(7200)),
    ),
    (
      "4h",
      CandleInterval::FourHours,
      Some(Duration::from_secs(14_400)),
    ),
    (
      "8h",
      CandleInterval::EightHours,
      Some(Duration::from_secs(28_800)),
    ),
    (
      "12h",
      CandleInterval::TwelveHours,
      Some(Duration::from_secs(43_200)),
    ),
    (
      "1d",
      CandleInterval::OneDay,
      Some(Duration::from_secs(86_400)),
    ),
    (
      "3d",
      CandleInterval::ThreeDays,
      Some(Duration::from_secs(259_200)),
    ),
    (
      "1w",
      CandleInterval::OneWeek,
      Some(Duration::from_secs(604_800)),
    ),
    ("1M", CandleInterval::OneMonth, None),
  ];
  for (wire, expected, dur) in intervals {
    assert_round_trip(json!(wire), expected);
    assert_eq!(expected.as_str(), wire);
    assert_eq!(expected.as_duration(), dur);
    assert_eq!(wire.parse::<CandleInterval>().unwrap(), expected);
  }
  let bad_interval: ParseCandleIntervalError = "2m".parse::<CandleInterval>().unwrap_err();
  assert!(bad_interval.to_string().contains("2m"));
  assert!(serde_json::from_value::<CandleInterval>(json!("2m")).is_err());

  // OrderSide open enum with strict-serde enforcement
  assert_round_trip(json!("B"), OrderSide::Bid);
  assert_round_trip(json!("A"), OrderSide::Ask);
  assert!(OrderSide::Bid.is_buy() && !OrderSide::Bid.is_sell());
  assert!(OrderSide::Ask.is_sell() && !OrderSide::Ask.is_buy());
  let unknown_side = OrderSide::from("X");
  assert!(unknown_side.is_other() && !unknown_side.is_buy() && !unknown_side.is_sell());
  assert_eq!(unknown_side.as_str(), "X");
  let parsed_unknown_side = serde_json::from_value::<OrderSide>(json!("X"));
  if cfg!(feature = "strict-serde") {
    assert!(parsed_unknown_side.is_err());
  } else {
    assert_eq!(parsed_unknown_side.unwrap(), unknown_side);
  }

  // OrderLookupId (oid integer vs cloid B128 string)
  let oid_lookup = OrderLookupId::from(987_654_321_u64);
  assert_round_trip(json!(987_654_321_u64), oid_lookup);
  let cloid: B128 = "0x021300280100000000000000000000c7".parse().unwrap();
  let cloid_lookup = OrderLookupId::from(cloid);
  assert_round_trip(json!("0x021300280100000000000000000000c7"), cloid_lookup);

  // Open enum strict-serde checks
  for (res, expected_other) in [
    (
      serde_json::from_value::<OrderType>(json!("FutureOrderType")).map(|v| v.is_other()),
      true,
    ),
    (
      serde_json::from_value::<TimeInForce>(json!("FutureTif")).map(|v| v.is_other()),
      true,
    ),
    (
      serde_json::from_value::<OrderStatusKind>(json!("futureStatus")).map(|v| v.is_other()),
      true,
    ),
    (
      serde_json::from_value::<FillDirection>(json!("FutureDir")).map(|v| v.is_other()),
      true,
    ),
    (
      serde_json::from_value::<FillLiquidationMethod>(json!("auction")).map(|v| v.is_other()),
      true,
    ),
  ] {
    if cfg!(feature = "strict-serde") {
      assert!(res.is_err());
    } else {
      assert_eq!(res.unwrap(), expected_other);
    }
  }

  // BasicOpenOrder minimal and extended shapes
  let minimal_open = json!({
    "coin": "@107",
    "side": "B",
    "limitPx": "12.5",
    "sz": "10.0",
    "oid": 42,
    "timestamp": 1_700_000_000_000_i64
  });
  let parsed_min: BasicOpenOrder = serde_json::from_value(minimal_open.clone()).unwrap();
  assert!(parsed_min.coin().is_spot());
  assert_eq!(parsed_min.oid(), OrderId::new(42));
  assert!(parsed_min.orig_sz().is_none());
  assert!(parsed_min.cloid().is_none());
  assert!(parsed_min.reduce_only().is_none());
  assert_eq!(serde_json::to_value(&parsed_min).unwrap(), minimal_open);

  let full_open = json!({
    "coin": "BTC",
    "side": "A",
    "limitPx": "95000.0",
    "sz": "0.5",
    "oid": 99,
    "timestamp": 1_700_000_000_000_i64,
    "origSz": "1.0",
    "cloid": "0x021300280100000000000000000000c7",
    "reduceOnly": true
  });
  let parsed_full: BasicOpenOrder = serde_json::from_value(full_open.clone()).unwrap();
  assert_eq!(
    parsed_full.orig_sz(),
    Some(&"1.0".parse::<Decimal>().unwrap())
  );
  assert_eq!(parsed_full.cloid(), Some(&cloid));
  assert_eq!(parsed_full.reduce_only(), Some(true));
  assert_eq!(serde_json::to_value(&parsed_full).unwrap(), full_open);

  // L2Book without optional spread field + strict-serde unknown field check
  let minimal_book = json!({
    "coin": "BTC",
    "time": 1_700_000_000_000_i64,
    "levels": [[], []]
  });
  let parsed_book: L2Book = serde_json::from_value(minimal_book.clone()).unwrap();
  assert!(parsed_book.best_bid().is_none());
  assert!(parsed_book.best_ask().is_none());
  assert!(parsed_book.spread().is_none());
  assert_eq!(serde_json::to_value(&parsed_book).unwrap(), minimal_book);

  let mut extra_book = minimal_book;
  extra_book["unexpected"] = json!(1);
  let extra_book_res = serde_json::from_value::<L2Book>(extra_book);
  if cfg!(feature = "strict-serde") {
    assert!(extra_book_res.is_err());
  } else {
    assert!(extra_book_res.is_ok());
  }

  // TwapSliceFill with liquidation metadata
  let twap_raw = json!({
    "fill": {
      "coin": "BTC",
      "px": "92500.0",
      "sz": "0.1",
      "side": "B",
      "time": 1_717_171_717_171_i64,
      "startPosition": "1.5",
      "dir": "Open Long",
      "closedPnl": "0.0",
      "hash": "0x0000000000000000000000000000000000000000000000000000000000000000",
      "oid": 987_654_321_u64,
      "crossed": false,
      "fee": "0.15",
      "builderFee": "0.01",
      "tid": 456_789_u64,
      "cloid": "0x021300280100000000000000000000c7",
      "feeToken": "USDC",
      "twapId": 123_456_789_u64,
      "liquidation": {
        "liquidatedUser": "0x0000000000000000000000000000000000000001",
        "markPx": "92450.0",
        "method": "backstop"
      }
    },
    "twapId": 123_456_789_u64
  });
  let twap: TwapSliceFill = serde_json::from_value(twap_raw.clone()).unwrap();
  assert_eq!(twap.twap_id(), TwapId::new(123_456_789));
  assert_eq!(twap.fill().tid(), TradeId::new(456_789));
  assert_eq!(twap.fill().twap_id(), Some(TwapId::new(123_456_789)));
  let liq = twap.fill().liquidation().unwrap();
  assert_eq!(liq.method(), &FillLiquidationMethod::Backstop);
  assert_eq!(liq.mark_px(), &"92450.0".parse::<Decimal>().unwrap());
  assert_eq!(serde_json::to_value(&twap).unwrap(), twap_raw);

  // OrderStatusResponse strict-serde check on unknownOid with extra field
  let unknown_extra = json!({"status": "unknownOid", "extra": 1});
  let unknown_extra_res = serde_json::from_value::<OrderStatusResponse>(unknown_extra);
  if cfg!(feature = "strict-serde") {
    assert!(unknown_extra_res.is_err());
  } else {
    assert!(unknown_extra_res.unwrap().is_unknown_oid());
  }

  // ActiveAssetData with isolated leverage
  let active_isolated_raw = json!({
    "user": "0x0000000000000000000000000000000000000001",
    "coin": "xyz:TSLA",
    "leverage": {
      "type": "isolated",
      "value": 5,
      "rawUsd": "-125.5"
    },
    "maxTradeSzs": ["10.0", "12.0"],
    "availableToTrade": ["500.0", "600.0"],
    "markPx": "250.25"
  });
  let active_iso: ActiveAssetData = serde_json::from_value(active_isolated_raw.clone()).unwrap();
  assert!(active_iso.leverage().is_isolated());
  assert_eq!(active_iso.leverage().value(), Some(Leverage::new(5)));
  assert_eq!(
    active_iso.leverage().raw_usd(),
    Some(&"-125.5".parse::<Decimal>().unwrap())
  );
  assert_eq!(
    serde_json::to_value(&active_iso).unwrap(),
    active_isolated_raw
  );
}

#[test]
fn account_vault_staking_and_borrow_lend_models_validate_strict_serde() {
  use alloy_primitives::address;
  use hypercurl::info::{
    AgentRole, BorrowLendHealth, BorrowLendUserState, ChildVaultRelationship, Delegation,
    DelegatorDelta, DelegatorHistoryUpdate, DelegatorReward, DelegatorRewardSource,
    NeedToTradeReferrerState, PortfolioPeriod, ReferralInfo, ReferrerState, StakingLink,
    StakingWithdrawalPhase, SubAccount, SubAccountRole, UserAbstraction, UserRole, UserStarState,
    VaultEquity, VaultRelationship,
  };

  let addr_a = address!("0x1111111111111111111111111111111111111111");
  let addr_b = address!("0x2222222222222222222222222222222222222222");

  // UserRole all 5 variants + From / TryUnwrap / Unwrap + strict-serde unknown field checks
  for (raw, expected) in [
    (json!({"role": "missing"}), UserRole::Missing),
    (json!({"role": "user"}), UserRole::User),
    (json!({"role": "vault"}), UserRole::Vault),
    (
      json!({"role": "agent", "data": {"user": "0x1111111111111111111111111111111111111111"}}),
      UserRole::from(AgentRole::new(addr_a)),
    ),
    (
      json!({"role": "subAccount", "data": {"master": "0x2222222222222222222222222222222222222222"}}),
      UserRole::from(SubAccountRole::new(addr_b)),
    ),
  ] {
    assert_round_trip(raw, expected);
  }
  let agent_role = UserRole::Agent(AgentRole::new(addr_a));
  assert_eq!(agent_role.agent_user(), Some(&addr_a));
  assert_eq!(agent_role.unwrap_agent_ref().user(), &addr_a);
  assert!(agent_role.try_unwrap_sub_account_ref().is_err());
  let sub_role = UserRole::SubAccount(SubAccountRole::new(addr_b));
  assert_eq!(sub_role.sub_account_master(), Some(&addr_b));
  assert_eq!(sub_role.unwrap_sub_account_ref().master(), &addr_b);
  let role_extra = serde_json::from_value::<UserRole>(json!({"role": "user", "extra": 1}));
  if cfg!(feature = "strict-serde") {
    assert!(role_extra.is_err());
  } else {
    assert_eq!(role_extra.unwrap(), UserRole::User);
  }

  // StakingLink variants
  let requested_link =
    json!({"type": "requested", "stakingUser": "0x1111111111111111111111111111111111111111"});
  let parsed_rl: StakingLink = serde_json::from_value(requested_link.clone()).unwrap();
  assert!(parsed_rl.is_requested());
  assert_eq!(parsed_rl.unwrap_requested_ref().staking_user(), &addr_a);
  assert_eq!(serde_json::to_value(parsed_rl).unwrap(), requested_link);

  let trading_link =
    json!({"type": "tradingUser", "stakingUser": "0x1111111111111111111111111111111111111111"});
  let parsed_tl: StakingLink = serde_json::from_value(trading_link.clone()).unwrap();
  assert!(parsed_tl.is_trading_user());
  assert_eq!(parsed_tl.unwrap_trading_user_ref().staking_user(), &addr_a);
  assert_eq!(serde_json::to_value(parsed_tl).unwrap(), trading_link);

  let staking_link =
    json!({"type": "stakingUser", "tradingUser": "0x2222222222222222222222222222222222222222"});
  let parsed_sl: StakingLink = serde_json::from_value(staking_link.clone()).unwrap();
  assert!(parsed_sl.is_staking_user());
  assert_eq!(parsed_sl.unwrap_staking_user_ref().trading_user(), &addr_b);
  assert_eq!(serde_json::to_value(parsed_sl).unwrap(), staking_link);

  // TokenFeeTrialEscrowEntry tuple format
  let escrow_raw = json!([0, "250.5"]);
  let escrow: hypercurl::info::TokenFeeTrialEscrowEntry =
    serde_json::from_value(escrow_raw.clone()).unwrap();
  assert_eq!(escrow.token(), TokenIndex::new(0));
  assert_eq!(escrow.amount(), &"250.5".parse::<Decimal>().unwrap());
  assert_eq!(serde_json::to_value(&escrow).unwrap(), escrow_raw);

  // UserStarState with Some and None permissions
  let star_raw = json!({
    "dexToState": [
      ["xyz", {"isReduceOnly": false, "isBackstopLiquidatorDepositAllowed": true}],
      ["demo", null]
    ]
  });
  let star: UserStarState = serde_json::from_value(star_raw.clone()).unwrap();
  assert_eq!(star.dex_to_state_ref().len(), 2);
  assert!(!star.dex_to_state_ref()[0].state().unwrap().is_reduce_only());
  assert!(
    star.dex_to_state_ref()[0]
      .state()
      .unwrap()
      .is_backstop_liquidator_deposit_allowed()
  );
  assert!(star.dex_to_state_ref()[1].state().is_none());
  assert_eq!(serde_json::to_value(&star).unwrap(), star_raw);

  // SubAccount round-trip
  let sub_raw = json!({
    "name": "Strategy Alpha",
    "subAccountUser": "0x1111111111111111111111111111111111111111",
    "master": "0x2222222222222222222222222222222222222222",
    "clearinghouseState": {
      "marginSummary": {
        "accountValue": "29.78",
        "totalNtlPos": "0.0",
        "totalRawUsd": "29.78",
        "totalMarginUsed": "0.0"
      },
      "crossMarginSummary": {
        "accountValue": "29.78",
        "totalNtlPos": "0.0",
        "totalRawUsd": "29.78",
        "totalMarginUsed": "0.0"
      },
      "crossMaintenanceMarginUsed": "0.0",
      "withdrawable": "29.78",
      "assetPositions": [],
      "time": 1_733_968_369_395_i64
    },
    "spotState": {
      "balances": [
        {
          "coin": "USDC",
          "token": 0,
          "total": "0.22",
          "hold": "0.0",
          "entryNtl": "0.0"
        }
      ]
    }
  });
  let sub: SubAccount = serde_json::from_value(sub_raw.clone()).unwrap();
  assert_eq!(sub.name_ref(), "Strategy Alpha");
  assert_eq!(sub.sub_account_user(), &addr_a);
  assert_eq!(sub.master(), &addr_b);
  assert_eq!(sub.spot_state().balances_ref().len(), 1);
  assert_eq!(serde_json::to_value(&sub).unwrap(), sub_raw);

  // ReferrerState all 4 stages + ReferralInfo with referredBy & rewardHistory
  let ready_ref = json!({
    "referredBy": {
      "referrer": "0x1111111111111111111111111111111111111111",
      "code": "AXIOM"
    },
    "cumVlm": "15420.50",
    "unclaimedRewards": "12.50",
    "claimedRewards": "45.00",
    "builderRewards": "0.0",
    "referrerState": {
      "stage": "ready",
      "data": {
        "code": "MYCODE",
        "referralStates": [
          {
            "cumVlm": "2500.00",
            "cumRewardedFeesSinceReferred": "10.0",
            "cumFeesRewardedToReferrer": "1.0",
            "timeJoined": 1_730_000_000_000_i64,
            "user": "0x2222222222222222222222222222222222222222"
          }
        ]
      }
    },
    "rewardHistory": [
      {
        "earned": "5.0",
        "vlm": "1000.0",
        "referralVlm": "500.0",
        "time": 1_730_100_000_000_i64
      }
    ],
    "tokenToState": []
  });
  let ref_info: ReferralInfo = serde_json::from_value(ready_ref.clone()).unwrap();
  assert_eq!(ref_info.referred_by().unwrap().code_ref(), "AXIOM");
  assert!(ref_info.referrer_state().is_ready());
  let ready_state = ref_info.referrer_state().unwrap_ready_ref();
  assert_eq!(ready_state.code_ref(), "MYCODE");
  assert_eq!(ready_state.referral_states_ref().len(), 1);
  assert_eq!(ref_info.reward_history_ref().len(), 1);
  assert_eq!(serde_json::to_value(&ref_info).unwrap(), ready_ref);

  assert_round_trip(
    json!({"stage": "needToCreateCode"}),
    ReferrerState::NeedToCreateCode,
  );
  assert_round_trip(
    json!({"stage": "needToTrade", "data": {"required": "10000.0"}}),
    ReferrerState::from(NeedToTradeReferrerState::new(
      "10000.0".parse::<Decimal>().unwrap(),
    )),
  );
  assert_round_trip(json!({"stage": "disabled"}), ReferrerState::Disabled);

  // VaultRelationship all 3 variants + strict-serde + VaultEquity
  assert_round_trip(json!({"type": "normal"}), VaultRelationship::Normal);
  let child_rel = VaultRelationship::from(ChildVaultRelationship::new(addr_a));
  assert_eq!(child_rel.unwrap_child_ref().parent_address(), &addr_a);
  assert_round_trip(
    json!({"type": "child", "data": {"parentAddress": "0x1111111111111111111111111111111111111111"}}),
    child_rel,
  );
  let rel_extra =
    serde_json::from_value::<VaultRelationship>(json!({"type": "normal", "extra": 1}));
  if cfg!(feature = "strict-serde") {
    assert!(rel_extra.is_err());
  } else {
    assert_eq!(rel_extra.unwrap(), VaultRelationship::Normal);
  }

  let ve_raw = json!({
    "vaultAddress": "0x1111111111111111111111111111111111111111",
    "equity": "1000.5",
    "lockedUntilTimestamp": 1_750_000_000_000_i64
  });
  let ve: VaultEquity = serde_json::from_value(ve_raw.clone()).unwrap();
  assert_eq!(ve.vault_address(), &addr_a);
  assert!(ve.locked_until_timestamp().is_some());
  assert_eq!(serde_json::to_value(ve).unwrap(), ve_raw);

  // Staking: Delegation, DelegatorHistoryUpdate (all 3 delta variants), DelegatorReward
  let del_raw = json!({
    "validator": "0x1111111111111111111111111111111111111111",
    "amount": "12060.16529862",
    "lockedUntilTimestamp": 1_735_466_781_353_i64
  });
  let del: Delegation = serde_json::from_value(del_raw.clone()).unwrap();
  assert_eq!(del.validator(), &addr_a);
  assert_eq!(serde_json::to_value(del).unwrap(), del_raw);

  let hist_raw = json!([
    {
      "time": 1_735_380_381_353_i64,
      "hash": "0x0000000000000000000000000000000000000000000000000000000000000000",
      "delta": {
        "delegate": {
          "validator": "0x1111111111111111111111111111111111111111",
          "amount": "10000.0",
          "isUndelegate": false
        }
      }
    },
    {
      "time": 1_735_400_000_000_i64,
      "hash": "0x0000000000000000000000000000000000000000000000000000000000000000",
      "delta": {
        "cDeposit": {
          "amount": "500.0"
        }
      }
    },
    {
      "time": 1_735_500_000_000_i64,
      "hash": "0x0000000000000000000000000000000000000000000000000000000000000000",
      "delta": {
        "withdrawal": {
          "amount": "250.0",
          "phase": "initiated"
        }
      }
    }
  ]);
  let hist: Vec<DelegatorHistoryUpdate> = serde_json::from_value(hist_raw.clone()).unwrap();
  assert!(matches!(hist[0].delta(), DelegatorDelta::Delegate(d) if !d.is_undelegate()));
  assert!(matches!(hist[1].delta(), DelegatorDelta::CDeposit(_)));
  assert!(matches!(
    hist[2].delta(),
    DelegatorDelta::Withdrawal(w) if w.phase() == &StakingWithdrawalPhase::Initiated
  ));
  assert_eq!(serde_json::to_value(&hist).unwrap(), hist_raw);

  let reward_raw = json!({
    "time": 1_735_560_015_000_i64,
    "source": "commission",
    "totalAmount": "0.59429787"
  });
  let reward: DelegatorReward = serde_json::from_value(reward_raw.clone()).unwrap();
  assert_eq!(reward.source(), &DelegatorRewardSource::Commission);
  assert_eq!(serde_json::to_value(&reward).unwrap(), reward_raw);

  // BorrowLendUserState with populated tokenToState & non-null healthFactor
  let blu_raw = json!({
    "tokenToState": [
      [
        0,
        {
          "borrow": {"basis": "0.0", "value": "0.0"},
          "supply": {"basis": "44.69295862", "value": "44.69295862"}
        }
      ]
    ],
    "health": "atRisk",
    "healthFactor": "1.25"
  });
  let blu: BorrowLendUserState = serde_json::from_value(blu_raw.clone()).unwrap();
  assert_eq!(blu.token_to_state_ref().len(), 1);
  assert_eq!(blu.health(), &BorrowLendHealth::AtRisk);
  assert_eq!(
    blu.health_factor(),
    Some(&"1.25".parse::<Decimal>().unwrap())
  );
  assert_eq!(serde_json::to_value(&blu).unwrap(), blu_raw);

  // Open enum strict-serde checks across Batch 1B-2
  for res in [
    serde_json::from_value::<UserAbstraction>(json!("futureMode")).map(|v| v.is_other()),
    serde_json::from_value::<PortfolioPeriod>(json!("year")).map(|v| v.is_other()),
    serde_json::from_value::<StakingWithdrawalPhase>(json!("pending")).map(|v| v.is_other()),
    serde_json::from_value::<DelegatorRewardSource>(json!("bonus")).map(|v| v.is_other()),
    serde_json::from_value::<BorrowLendHealth>(json!("warning")).map(|v| v.is_other()),
  ] {
    if cfg!(feature = "strict-serde") {
      assert!(res.is_err());
    } else {
      assert!(res.unwrap());
    }
  }
}

#[test]
fn open_receive_wire_word_unknown_messages_and_optional_ws_fields_matrix() {
  use hypercurl::{
    WireWord,
    info::{
      Candle, CandleInterval, DelegatorDelta, DelegatorHistoryUpdate, FillLiquidation,
      OrderStatusResponse, ReferrerState, StakingLink, UserRole, VaultRelationship,
      perps::ActiveAssetData, prediction::TemplateRole,
    },
  };

  // Candle uses WireWord<CandleInterval> on receive; outbound CandleInterval stays closed.
  let known_candle_raw = json!({
    "t": 1_717_171_717_000_i64,
    "T": 1_717_171_776_999_i64,
    "s": "BTC",
    "i": "1m",
    "o": "67000.0",
    "c": "67050.0",
    "h": "67100.0",
    "l": "66950.0",
    "v": "12.5",
    "n": 42
  });
  let known_candle: Candle = serde_json::from_value(known_candle_raw).unwrap();
  assert_eq!(
    known_candle.interval(),
    &WireWord::Known(CandleInterval::OneMinute)
  );
  let mut unknown_candle_raw = serde_json::to_value(&known_candle).unwrap();
  unknown_candle_raw["i"] = json!("2m");
  let unknown_candle_res = serde_json::from_value::<Candle>(unknown_candle_raw);
  if cfg!(feature = "strict-serde") {
    assert!(unknown_candle_res.is_err());
  } else {
    let candle = unknown_candle_res.unwrap();
    assert!(candle.interval().is_other());
    assert_eq!(candle.interval().as_other(), Some("2m"));
  }
  assert!(serde_json::from_value::<CandleInterval>(json!("2m")).is_err());

  // FillLiquidation allows omitted or null liquidatedUser (per WebSocket subscriptions docs).
  let no_user_liq: FillLiquidation = serde_json::from_value(json!({
    "markPx": "92450.0",
    "method": "market"
  }))
  .unwrap();
  assert_eq!(no_user_liq.liquidated_user(), None);
  assert!(
    serde_json::to_value(&no_user_liq)
      .unwrap()
      .get("liquidatedUser")
      .is_none()
  );
  let null_user_liq: FillLiquidation = serde_json::from_value(json!({
    "liquidatedUser": null,
    "markPx": "92450.0",
    "method": "backstop"
  }))
  .unwrap();
  assert_eq!(null_user_liq.liquidated_user(), None);

  // Outcome allows omitted quoteToken (per WebSocket OutcomeSpec schema).
  let ws_outcome: prediction::Outcome = serde_json::from_value(json!({
    "outcome": 42,
    "name": "Example",
    "description": "Desc",
    "sideSpecs": [{"name": "Yes"}, {"name": "No"}]
  }))
  .unwrap();
  assert_eq!(ws_outcome.quote_token(), None);
  assert_eq!(ws_outcome.quote_token_ref(), None);

  // ActiveAssetData allows omitted markPx (per WebSocket WsActiveAssetData schema).
  let ws_active: ActiveAssetData = serde_json::from_value(json!({
    "user": "0x0000000000000000000000000000000000000001",
    "coin": "BTC",
    "leverage": {"type": "cross", "value": 20},
    "maxTradeSzs": ["1.0", "1.0"],
    "availableToTrade": ["100.0", "100.0"]
  }))
  .unwrap();
  assert_eq!(ws_active.mark_px(), None);

  // Open receive tagged unions: unknown tags yield Other(UnknownMessage) by default and error
  // under strict-serde; known tags with malformed payloads ALWAYS error.
  macro_rules! check_open_tagged {
    ($ty:ty, $unknown_raw:expr, $expected_name:expr, $bad_known:expr) => {{
      assert!(serde_json::from_str::<$ty>($bad_known).is_err());
      let res = serde_json::from_str::<$ty>($unknown_raw);
      if cfg!(feature = "strict-serde") {
        assert!(res.is_err(), "strict-serde must reject {}", stringify!($ty));
      } else {
        let val = res.unwrap();
        assert!(val.is_other(), "expected Other for {}", stringify!($ty));
        let u = val.unwrap_other_ref();
        assert_eq!(u.name(), $expected_name);
        assert_eq!(
          serde_json::from_slice::<Value>(u.raw()).unwrap(),
          serde_json::from_str::<Value>($unknown_raw).unwrap()
        );
        let dbg = format!("{u:?}");
        assert!(dbg.contains($expected_name));
        assert!(!dbg.contains("sentinel-body"));
      }
    }};
  }

  check_open_tagged!(
    OrderStatusResponse,
    r#"{"status":"futureStatus","extra":"sentinel-body"}"#,
    "futureStatus",
    r#"{"status":"order","order":"not-an-object"}"#
  );
  check_open_tagged!(
    UserRole,
    r#"{"role":"futureRole","data":{"note":"sentinel-body"}}"#,
    "futureRole",
    r#"{"role":"agent","data":{"user":"bad"}}"#
  );
  check_open_tagged!(
    StakingLink,
    r#"{"type":"futureLink","note":"sentinel-body"}"#,
    "futureLink",
    r#"{"type":"requested","stakingUser":"bad"}"#
  );
  check_open_tagged!(
    ReferrerState,
    r#"{"stage":"futureStage","data":{"note":"sentinel-body"}}"#,
    "futureStage",
    r#"{"stage":"ready","data":{"code":123}}"#
  );
  check_open_tagged!(
    VaultRelationship,
    r#"{"type":"futureRel","data":{"note":"sentinel-body"}}"#,
    "futureRel",
    r#"{"type":"child","data":{"parentAddress":"bad"}}"#
  );
  check_open_tagged!(
    DelegatorDelta,
    r#"{"futureDelta":{"note":"sentinel-body"}}"#,
    "futureDelta",
    r#"{"cDeposit":{"amount":123}}"#
  );
  check_open_tagged!(
    PositionLeverage,
    r#"{"type":"portfolio","value":10,"note":"sentinel-body"}"#,
    "portfolio",
    r#"{"type":"cross","value":"not-a-number"}"#
  );
  check_open_tagged!(
    AssetPosition,
    r#"{"type":"hedge","position":{"note":"sentinel-body"}}"#,
    "hedge",
    r#"{"type":"oneWay","position":"bad"}"#
  );
  check_open_tagged!(
    TemplateRole,
    r#"{"futureRole":{"note":"sentinel-body"}}"#,
    "futureRole",
    r#"{"standaloneOutcome":{"sideNames":["onlyOne"]}}"#
  );

  // List resilience: an unknown element does not break sibling known entries under default serde.
  let mixed_deltas = r#"[
    {"time":1735400000000,"hash":"0x0000000000000000000000000000000000000000000000000000000000000000","delta":{"cDeposit":{"amount":"500.0"}}},
    {"time":1735400001000,"hash":"0x0000000000000000000000000000000000000000000000000000000000000000","delta":{"futureDelta":{"x":1}}}
  ]"#;
  let mixed_res = serde_json::from_str::<Vec<DelegatorHistoryUpdate>>(mixed_deltas);
  if cfg!(feature = "strict-serde") {
    assert!(mixed_res.is_err());
  } else {
    let entries = mixed_res.unwrap();
    assert_eq!(entries.len(), 2);
    assert!(entries[0].delta().is_c_deposit());
    assert!(entries[1].delta().is_other());
  }
}
