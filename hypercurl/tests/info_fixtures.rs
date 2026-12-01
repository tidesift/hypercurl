#![cfg(any(feature = "reqwest", feature = "ureq"))]

use alloy_primitives::Address;
use hypercurl::{
  http::ResponseData,
  info::prediction::{
    OutcomeId, ParentQuestionSummary, QuestionId, QuestionIdentifier, SettledOutcome,
  },
};

#[test]
fn perp_dexs_serde_preserves_leading_null() {
  use hypercurl::{http::ResponseData, info::perps::Dex};
  use serde_json::{Value, json};

  let raw: Value =
    serde_json::from_str(include_str!("../../tests/fixtures/testnet/perp_dexs.json")).unwrap();
  let dexes: ResponseData<Vec<Dex>> = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(dexes.as_inner()[0].name(), "test");
  let dex = dexes
    .as_inner()
    .iter()
    .find(|dex| !dex.sub_deployer_permissions_ref().is_empty())
    .unwrap();
  let permissions: &[hypercurl::info::perps::SubDeployerPermission] =
    dex.sub_deployer_permissions_ref();
  assert_eq!(dex.sub_deployer_permissions().len(), permissions.len());
  assert!(permissions[0].function_name().is_some() || permissions[0].grant().is_some());
  let encoded = serde_json::to_value(dexes).unwrap();
  assert!(encoded[0].is_null());
  assert_eq!(encoded[1]["name"], "test");
  assert_eq!(
    encoded.as_array().unwrap().len(),
    raw.as_array().unwrap().len()
  );
  assert!(serde_json::from_value::<ResponseData<Vec<Dex>>>(json!([])).is_err());
  assert!(serde_json::from_value::<ResponseData<Vec<Dex>>>(json!([raw[1].clone()])).is_err());
  assert!(serde_json::from_value::<ResponseData<Vec<Dex>>>(json!([null, null])).is_err());
}

#[test]
fn perp_dex_limits_mainnet_fixture_round_trips() {
  use hypercurl::{Decimal, http::ResponseData, info::perps::DexLimits};
  use serde_json::{Value, json};

  let raw: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpDexLimits.json"
  ))
  .unwrap();
  let resp: ResponseData<Option<DexLimits>> = serde_json::from_value(raw.clone()).unwrap();
  let limits = resp.as_inner().as_ref().unwrap();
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
  assert!(!limits.coin_to_oi_cap_ref().is_empty());
  assert_eq!(serde_json::to_value(&resp).unwrap(), raw);

  let null_resp: ResponseData<Option<DexLimits>> = serde_json::from_value(json!(null)).unwrap();
  assert!(null_resp.into_inner().is_none());
}

#[test]
fn perp_annotation_and_categories_mainnet_fixtures_round_trip() {
  use hypercurl::{
    http::ResponseData,
    info::perps::{Annotation, CoinCategory},
  };
  use serde_json::{Value, json};

  let raw_annotation: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpAnnotation.json"
  ))
  .unwrap();
  assert!(raw_annotation.is_null());
  let null_annotation: ResponseData<Option<Annotation>> =
    serde_json::from_value(raw_annotation).unwrap();
  assert!(null_annotation.as_inner().is_none());
  assert_eq!(serde_json::to_value(&null_annotation).unwrap(), json!(null));

  let raw_categories: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpCategories.json"
  ))
  .unwrap();
  let categories: ResponseData<Vec<CoinCategory>> =
    serde_json::from_value(raw_categories.clone()).unwrap();
  assert_eq!(categories.len(), 241);
  assert!(categories.iter().any(|entry| entry.category() == "FX"));
  assert!(categories.iter().any(|entry| entry.category() == "fx"));
  assert!(categories.iter().any(|entry| entry.category() == "stock"));
  assert!(categories.iter().any(|entry| entry.category() == "stocks"));
  assert_eq!(serde_json::to_value(&categories).unwrap(), raw_categories);
}

#[test]
fn perp_concise_annotations_mainnet_fixture_round_trips() {
  use hypercurl::{http::ResponseData, info::perps::CoinConciseAnnotation};
  use serde_json::Value;

  let raw: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpConciseAnnotations.json"
  ))
  .unwrap();
  let entries: ResponseData<Vec<CoinConciseAnnotation>> =
    serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(entries.len(), 241);
  assert!(
    entries
      .iter()
      .any(|entry| entry.annotation().display_name().is_none()
        && entry.annotation().keywords().is_none())
  );
  assert!(
    entries
      .iter()
      .any(|entry| entry.annotation().display_name().is_some()
        && entry.annotation().keywords().is_none())
  );
  assert!(
    entries
      .iter()
      .any(|entry| entry.annotation().display_name().is_none()
        && entry.annotation().keywords().is_some())
  );
  assert!(
    entries
      .iter()
      .any(|entry| entry.annotation().display_name().is_some()
        && entry.annotation().keywords().is_some())
  );
  assert_eq!(serde_json::to_value(&entries).unwrap(), raw);
}

#[test]
fn all_perp_metas_mainnet_fixture_round_trips() {
  use hypercurl::{
    http::ResponseData,
    info::perps::{Dex, Meta, PerpDexIndex, PerpsMarketIndex},
  };
  use serde_json::Value;

  let raw: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/allPerpMetas.json"
  ))
  .unwrap();
  let metas: ResponseData<Vec<Meta>> = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(metas.len(), 11);
  assert_eq!(metas[0].universe()[0].name_ref(), "BTC");
  assert_eq!(metas[1].universe()[0].name_ref(), "xyz:XYZ100");
  assert_eq!(
    PerpsMarketIndex::new(0).to_asset_id(PerpDexIndex::MAINNET),
    0
  );
  assert_eq!(
    PerpsMarketIndex::new(0).to_asset_id(PerpDexIndex::new(1)),
    110_000
  );

  // Builder DEXs at indices 1.. align 1-to-1 with `perpDexs`.
  let dexs: ResponseData<Vec<Dex>> = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpDexs.json"
  ))
  .unwrap();
  assert_eq!(metas.len(), dexs.len() + 1);
  for (offset, dex) in dexs.iter().enumerate() {
    let meta = &metas[offset + 1];
    assert_eq!(
      meta.universe()[0].name().split_dex().0,
      Some(dex.name_ref())
    );
  }

  let encoded = serde_json::to_value(&metas).unwrap();
  assert_eq!(
    encoded.as_array().unwrap().len(),
    raw.as_array().unwrap().len()
  );
  let redecoded: ResponseData<Vec<Meta>> = serde_json::from_value(encoded.clone()).unwrap();
  assert_eq!(redecoded, metas);
  assert_eq!(serde_json::to_value(&redecoded).unwrap(), encoded);
}

#[test]
fn funding_mainnet_fixtures_round_trip() {
  use hypercurl::{
    Decimal,
    info::perps::{
      CoinPredictedFundings, FundingHistory, FundingIntervalHours, FundingVenue, UserFundingUpdate,
    },
  };
  use serde_json::Value;

  // fundingHistory
  let raw_history: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/fundingHistory.json"
  ))
  .unwrap();
  let history: ResponseData<Vec<FundingHistory>> =
    serde_json::from_value(raw_history.clone()).unwrap();
  assert_eq!(history.len(), 1);
  assert_eq!(history[0].coin_ref(), "BTC");
  assert_eq!(
    history[0].funding_rate(),
    &"-0.000000128".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    history[0].premium(),
    &"-0.0005010243".parse::<Decimal>().unwrap()
  );
  assert_eq!(history[0].time().as_millisecond(), 1_795_932_000_102);
  assert_eq!(serde_json::to_value(&history).unwrap(), raw_history);

  // predictedFundings (all 235 mainnet coins, including null venues and omitted fundingIntervalHours)
  let raw_predicted: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/predictedFundings.json"
  ))
  .unwrap();
  let predicted: ResponseData<Vec<CoinPredictedFundings>> =
    serde_json::from_value(raw_predicted.clone()).unwrap();
  assert_eq!(predicted.len(), 235);
  let mut null_venues = 0usize;
  let mut missing_intervals = 0usize;
  let mut saw_other = false;
  for coin in predicted.iter() {
    for venue in coin.venues_ref() {
      if venue.venue().is_other() {
        saw_other = true;
      }
      match venue.funding() {
        None => null_venues += 1,
        Some(f) if f.funding_interval_hours().is_none() => missing_intervals += 1,
        Some(_) => {}
      }
    }
  }
  assert!(!saw_other);
  assert_eq!(null_venues, 74);
  assert_eq!(missing_intervals, 21);
  let zero_g = predicted
    .iter()
    .find(|c| c.coin().as_str() == "0G")
    .unwrap();
  assert_eq!(
    zero_g
      .funding_for(&FundingVenue::HyperliquidPerp)
      .unwrap()
      .funding_interval_hours(),
    Some(FundingIntervalHours::ONE_HOUR)
  );
  assert_eq!(
    zero_g
      .funding_for(&FundingVenue::BinancePerp)
      .unwrap()
      .funding_interval_hours(),
    Some(FundingIntervalHours::FOUR_HOURS)
  );
  assert_eq!(serde_json::to_value(&predicted).unwrap(), raw_predicted);

  // userFunding empty fixture
  let raw_user_funding: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userFunding.json"
  ))
  .unwrap();
  let user_funding: ResponseData<Vec<UserFundingUpdate>> =
    serde_json::from_value(raw_user_funding.clone()).unwrap();
  assert!(user_funding.is_empty());
  assert_eq!(
    serde_json::to_value(&user_funding).unwrap(),
    raw_user_funding
  );
}

#[test]
fn perps_oi_cap_and_clearinghouse_state_mainnet_fixtures_round_trip() {
  use hypercurl::{
    Decimal,
    info::perps::{ClearinghouseState, PerpsMarketIdentifier},
  };
  use serde_json::Value;

  let raw_oi: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpsAtOpenInterestCap.json"
  ))
  .unwrap();
  let oi_coins: ResponseData<Vec<PerpsMarketIdentifier>> =
    serde_json::from_value(raw_oi.clone()).unwrap();
  assert_eq!(oi_coins.len(), 10);
  assert_eq!(oi_coins[0].as_str(), "ACE");
  assert_eq!(serde_json::to_value(&oi_coins).unwrap(), raw_oi);

  let raw_state: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/clearinghouseState.json"
  ))
  .unwrap();
  let state: ResponseData<ClearinghouseState> = serde_json::from_value(raw_state.clone()).unwrap();
  assert_eq!(
    state.margin_summary().account_value(),
    &"565.136441".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    state.cross_margin_summary().account_value(),
    &"565.136441".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    state.withdrawable(),
    &"565.136441".parse::<Decimal>().unwrap()
  );
  assert!(state.asset_positions_ref().is_empty());
  assert_eq!(state.time().as_millisecond(), 1_795_932_870_778);
  assert_eq!(serde_json::to_value(&state).unwrap(), raw_state);

  let raw_ledger: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userNonFundingLedgerUpdates.json"
  ))
  .unwrap();
  let ledger: ResponseData<Vec<hypercurl::info::UserNonFundingLedgerUpdate>> =
    serde_json::from_value(raw_ledger.clone()).unwrap();
  assert!(ledger.is_empty());
  assert_eq!(serde_json::to_value(&ledger).unwrap(), raw_ledger);
}

#[test]
fn test_settled_outcome_active_question_fixture() {
  let resp: ResponseData<Option<SettledOutcome>> = serde_json::from_str(include_str!(
    "../../tests/fixtures/testnet/settled_outcome_active_10235.json"
  ))
  .unwrap();
  let outcome = resp.into_inner().unwrap();
  assert_eq!(outcome.spec().outcome(), OutcomeId::new(10235));
  let parent: &ParentQuestionSummary = outcome.parent_question().unwrap();
  let QuestionIdentifier::Active(question) = parent.question() else {
    panic!("expected an active question");
  };
  assert_eq!(question.active(), QuestionId::new(823));
}

#[test]
fn test_settled_outcome_constructed_deployer() {
  let mut response: serde_json::Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/testnet/settled_outcome_10970.json"
  ))
  .unwrap();
  let captured: ResponseData<Option<SettledOutcome>> =
    serde_json::from_value(response.clone()).unwrap();
  let spec = captured.as_inner().as_ref().unwrap().spec();
  let deployer: serde_json::Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/testnet/outcome_meta_deployer_am.json"
  ))
  .unwrap();
  assert_eq!(
    spec.venue().map(|venue| venue.as_str()),
    deployer["venue"].as_str()
  );
  assert_eq!(spec.venue().map(|venue| venue.as_str()), Some("am"));
  assert!(spec.deployer().is_none());

  let address = deployer["deployer"].as_str().unwrap();
  assert_eq!(address, "0x8a7d7deb55c7e3ddf34c9243ce2fe5895975a550");

  // Construct the explicit address form using the deployer from the matching venue record;
  // the captured settled-outcome response does not contain this field.
  response["spec"]["deployer"] = address.into();
  let resp: ResponseData<Option<SettledOutcome>> = serde_json::from_value(response).unwrap();
  let expected: Address = address.parse().unwrap();
  assert_eq!(
    resp.as_inner().as_ref().unwrap().spec().deployer(),
    Some(&expected)
  );
}
