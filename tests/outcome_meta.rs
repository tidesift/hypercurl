#![cfg(feature = "serde")]

use alloy_primitives::Address;
use hypercurl::info::spot::{OutcomeMeta, OutcomeQuestion, QuestionId};
use serde_json::{Value, json};

const MAINNET: &[u8] = include_bytes!("fixtures/mainnet/raw/outcomeMeta.json");
const TESTNET: &[u8] = include_bytes!("fixtures/testnet/raw/outcomeMeta.json");

fn decode(raw: &[u8]) -> (OutcomeMeta, Value) {
  let captured: Value = serde_json::from_slice(raw).unwrap();
  let meta: OutcomeMeta = serde_json::from_slice(raw).unwrap();
  (meta, captured)
}

#[test]
fn both_networks_preserve_the_complete_outcome_meta_response() {
  for (network, raw) in [("mainnet", MAINNET), ("testnet", TESTNET)] {
    let (meta, captured) = decode(raw);
    assert_eq!(
      meta.fee_scale_ref(),
      captured["feeScale"].as_str().unwrap(),
      "{network}"
    );
    assert_eq!(
      meta.deployers_ref().len(),
      captured["deployers"].as_array().unwrap().len()
    );
    let encoded = serde_json::to_value(&meta).unwrap();
    assert_eq!(
      encoded.get("feeScale"),
      captured.get("feeScale"),
      "{network}"
    );
    assert!(
      encoded.get("deployers") == captured.get("deployers"),
      "{network}: deployers changed"
    );
    assert!(
      encoded == captured,
      "{network}: outcomeMeta wire data changed"
    );
    assert_eq!(
      meta.outcomes_ref().len(),
      captured["outcomes"].as_array().unwrap().len()
    );
    assert_eq!(
      meta.questions_ref().len(),
      captured["questions"].as_array().unwrap().len()
    );
    assert!(
      meta
        .deployers_ref()
        .iter()
        .any(|deployer| meta.outcomes_ref().iter().any(|outcome| {
          outcome
            .venue()
            .is_some_and(|venue| venue.as_str() == deployer.venue_ref())
        })),
      "{network}: no outcome matches a deployer venue from the same response"
    );
  }
}

#[test]
fn testnet_questions_and_same_network_deployer_relationships() {
  let (meta, captured) = decode(TESTNET);
  let source_question = captured["questions"]
    .as_array()
    .unwrap()
    .iter()
    .find(|question| {
      !question["namedOutcomes"].as_array().unwrap().is_empty()
        && !question["settledNamedOutcomes"]
          .as_array()
          .unwrap()
          .is_empty()
    })
    .unwrap();
  let id = u32::try_from(source_question["question"].as_u64().unwrap()).unwrap();
  let question: &OutcomeQuestion = meta
    .questions_ref()
    .iter()
    .find(|question| *question.question_id() == QuestionId::new(id))
    .unwrap();
  assert_eq!(serde_json::to_value(question).unwrap(), *source_question);
  assert!(!question.named_outcomes_ref().is_empty());
  assert!(!question.settled_named_outcomes_ref().is_empty());
  assert_eq!(
    u64::from(question.fallback_outcome().value()),
    source_question["fallbackOutcome"].as_u64().unwrap()
  );

  let deployers = captured["deployers"].as_array().unwrap();
  assert!(
    deployers
      .iter()
      .any(|item| item["subDeployers"].as_array().unwrap().is_empty())
  );
  let populated = deployers
    .iter()
    .find(|item| {
      item["subDeployers"]
        .as_array()
        .unwrap()
        .iter()
        .any(|entry| entry[1].as_array().unwrap().len() > 1)
    })
    .unwrap();
  let venue = populated["venue"].as_str().unwrap();
  let deployer = meta
    .deployers_ref()
    .iter()
    .find(|item| item.venue_ref() == venue)
    .unwrap();
  let expected_address: Address = populated["deployer"].as_str().unwrap().parse().unwrap();
  assert_eq!(deployer.deployer(), &expected_address);
  let source_grant = populated["subDeployers"]
    .as_array()
    .unwrap()
    .iter()
    .find(|entry| entry[1].as_array().unwrap().len() > 1)
    .unwrap();
  let operation = source_grant[0].as_str().unwrap();
  let grant = deployer
    .sub_deployers_ref()
    .iter()
    .find(|grant| grant.operation_ref() == operation)
    .unwrap();
  let addresses: Vec<Address> = source_grant[1]
    .as_array()
    .unwrap()
    .iter()
    .map(|address| address.as_str().unwrap().parse().unwrap())
    .collect();
  assert_eq!(grant.executors_ref(), addresses.as_slice());
  assert!(
    meta
      .deployers_ref()
      .iter()
      .any(|item| item.sub_deployers_ref().is_empty())
  );
  let matching = meta
    .outcomes_ref()
    .iter()
    .find(|outcome| outcome.venue().is_some_and(|value| value.as_str() == venue));
  assert!(
    matching.is_some(),
    "same-network deployer venue {venue} has no matching outcome"
  );
  let encoded = serde_json::to_value(&meta).unwrap();
  assert!(
    encoded["deployers"] == captured["deployers"],
    "sub-deployer tuples changed"
  );
}

#[test]
fn root_fee_scale_and_per_outcome_fee_scale_remain_distinct_strings() {
  let mut raw: Value = serde_json::from_slice(TESTNET).unwrap();
  raw["feeScale"] = json!("1.234567890123456789");
  raw["outcomes"][0]["deployerFeeScale"] = json!("0.250000000000000001");
  let meta: OutcomeMeta = serde_json::from_value(raw).unwrap();
  assert_eq!(meta.fee_scale_ref(), "1.234567890123456789");
  assert_eq!(
    meta.outcomes_ref()[0]
      .deployer_fee_scale()
      .map(|value| value.as_str()),
    Some("0.250000000000000001")
  );
  let encoded = serde_json::to_value(meta).unwrap();
  assert_eq!(encoded["feeScale"], "1.234567890123456789");
  assert_eq!(
    encoded["outcomes"][0]["deployerFeeScale"],
    "0.250000000000000001"
  );
}

#[test]
fn invalid_question_id_is_rejected() {
  let mut raw: Value = serde_json::from_slice(TESTNET).unwrap();
  let _: OutcomeMeta = serde_json::from_value(raw.clone()).unwrap();
  raw["questions"][0]["question"] = json!(u64::from(u32::MAX) + 1);
  assert!(serde_json::from_value::<OutcomeMeta>(raw).is_err());
}

#[test]
fn malformed_sub_deployer_grants_are_rejected() {
  let raw: Value = serde_json::from_slice(TESTNET).unwrap();
  let _: OutcomeMeta = serde_json::from_value(raw.clone()).unwrap();
  for grants in [
    json!([["settleOutcome", ["not-an-address"]]]),
    json!([["settleOutcome"]]),
    json!([["settleOutcome", [], "extra"]]),
    json!([[123, []]]),
  ] {
    let mut invalid = raw.clone();
    invalid["deployers"][0]["subDeployers"] = grants;
    assert!(serde_json::from_value::<OutcomeMeta>(invalid).is_err());
  }
}
