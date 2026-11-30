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
  use hypercurl::{http::ResponseData, info::perps::PerpDexs};
  use serde_json::{Value, json};

  let raw: Value = serde_json::from_str(include_str!("fixtures/testnet/perp_dexs.json")).unwrap();
  let dexes: ResponseData<PerpDexs> = serde_json::from_value(raw.clone()).unwrap();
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
  assert!(serde_json::from_value::<ResponseData<PerpDexs>>(json!([])).is_err());
  assert!(serde_json::from_value::<ResponseData<PerpDexs>>(json!([raw[1].clone()])).is_err());
  assert!(serde_json::from_value::<ResponseData<PerpDexs>>(json!([null, null])).is_err());
}

#[test]
fn test_settled_outcome_active_question_fixture() {
  let resp: ResponseData<Option<SettledOutcome>> = serde_json::from_str(include_str!(
    "fixtures/testnet/settled_outcome_active_10235.json"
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
  let mut response: serde_json::Value =
    serde_json::from_str(include_str!("fixtures/testnet/settled_outcome_10970.json")).unwrap();
  let captured: ResponseData<Option<SettledOutcome>> =
    serde_json::from_value(response.clone()).unwrap();
  let spec = captured.as_inner().as_ref().unwrap().spec();
  let deployer: serde_json::Value = serde_json::from_str(include_str!(
    "fixtures/testnet/outcome_meta_deployer_am.json"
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
