#![cfg(feature = "serde")]

use hypercurl::info::{
  SizeDecimals,
  derivatives::{self, MarginTableId, MaxLeverage},
  spot::{
    self, EvmExtraWeiDecimals, OutcomeId, OutcomeSideTokenId, QuestionId, QuestionIdentifier,
    SpotPairIndex, TokenIndex, WeiDecimals,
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

#[test]
fn identifiers_preserve_their_wire_widths() {
  assert_round_trip(json!(u64::MAX), TokenIndex::new(u64::MAX));
  assert_round_trip(json!(u64::MAX), SpotPairIndex::new(u64::MAX));
  assert_round_trip(json!(u32::MAX), OutcomeId::new(u32::MAX));
  assert_round_trip(json!(u32::MAX), QuestionId::new(u32::MAX));
  assert_round_trip(json!(u32::MAX), MarginTableId::new(u32::MAX));
  assert_eq!(u64::from(SpotPairIndex::from(42)), 42);
  assert_eq!(u32::from(OutcomeId::from(42)), 42);

  let overflow = json!(u64::from(u32::MAX) + 1);
  assert!(serde_json::from_value::<OutcomeId>(overflow.clone()).is_err());
  assert!(serde_json::from_value::<QuestionId>(overflow.clone()).is_err());
  assert!(serde_json::from_value::<MarginTableId>(overflow).is_err());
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
    "universe": [{"szDecimals": 255, "name": "BTC", "maxLeverage": 255, "marginTableId": u32::MAX}],
    "marginTables": [[u32::MAX, {"description": "tier", "marginTiers": [{"lowerBound": "0", "maxLeverage": 50}]}]],
    "collateralToken": u64::from(u32::MAX) + 1
  });
  let meta: derivatives::Meta = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(meta.universe()[0].sz_decimals(), SizeDecimals::new(u8::MAX));
  assert_eq!(meta.universe()[0].max_leverage(), MaxLeverage::new(u8::MAX));
  assert_eq!(
    meta.universe()[0].margin_table_id(),
    MarginTableId::new(u32::MAX)
  );
  assert_eq!(meta.margin_tables()[0].id(), MarginTableId::new(u32::MAX));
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
    assert!(serde_json::from_value::<derivatives::Meta>(invalid).is_err());
  }
  let mut invalid = raw.clone();
  invalid["marginTables"][0][1]["marginTiers"][0]["maxLeverage"] = json!(256);
  assert!(serde_json::from_value::<derivatives::Meta>(invalid).is_err());
  let mut invalid = raw;
  invalid["marginTables"][0][0] = json!(u64::from(u32::MAX) + 1);
  assert!(serde_json::from_value::<derivatives::Meta>(invalid).is_err());
}

#[test]
fn outcome_question_and_raw_side_token_round_trip() {
  let raw = json!({"outcome": u32::MAX, "name": "outcome", "description": "",
    "sideSpecs": [{"name": "yes", "token": u64::MAX}, {"name": "no"}], "quoteToken": "USDC"});
  let outcome: spot::Outcome = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(outcome.outcome(), OutcomeId::new(u32::MAX));
  assert_eq!(
    outcome.side_specs_ref()[0].token(),
    Some(OutcomeSideTokenId::new(u64::MAX))
  );
  assert_eq!(outcome.side_specs_ref()[1].token(), None);
  assert_eq!(serde_json::to_value(outcome).unwrap(), raw);
  let mut invalid = raw;
  invalid["outcome"] = json!(u64::from(u32::MAX) + 1);
  assert!(serde_json::from_value::<spot::Outcome>(invalid).is_err());

  for field in ["active", "settled"] {
    let raw = json!({field: u32::MAX});
    let question: QuestionIdentifier = serde_json::from_value(raw.clone()).unwrap();
    match &question {
      QuestionIdentifier::Active(id) => assert_eq!(id.active(), QuestionId::new(u32::MAX)),
      QuestionIdentifier::Settled(id) => assert_eq!(id.settled(), QuestionId::new(u32::MAX)),
    }
    assert_eq!(serde_json::to_value(question).unwrap(), raw);
    assert!(
      serde_json::from_value::<QuestionIdentifier>(json!({field: u64::from(u32::MAX) + 1}))
        .is_err()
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
  let mapping: derivatives::AssetTo<String> = serde_json::from_value(raw.clone()).unwrap();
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
    let side: spot::SideSpecification = serde_json::from_value(raw).unwrap();
    assert_eq!(side.token(), None);
    assert_eq!(serde_json::to_value(side).unwrap(), json!({"name": "no"}));
  }
  for token in [0, u64::MAX] {
    let raw = json!({"name": "yes", "token": token});
    let side: spot::SideSpecification = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(side.token(), Some(OutcomeSideTokenId::new(token)));
    assert_eq!(serde_json::to_value(side).unwrap(), raw);
  }

  let limits: spot::OutcomeDeployerLimits = serde_json::from_value(json!({
    "nDailyOutcomesRemaining": u64::MAX, "nActiveOutcomesRemaining": u64::MAX
  }))
  .unwrap();
  let daily: u64 = limits.n_daily_outcomes_remaining();
  let active: u64 = limits.n_active_outcomes_remaining();
  assert_eq!((daily, active), (u64::MAX, u64::MAX));
}
