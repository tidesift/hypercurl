use alloy_primitives::Address;
use hypercurl::{
  http::{AsyncClient, ResponseData},
  info::spot::{OutcomeId, QuestionId, QuestionIdentifier, SettledOutcome},
};

async fn outcome_deployer_limits_valid(client: AsyncClient, venue: &str) {
  let resp = client.info().outcome_deployer_limits(&venue).await.unwrap();
  assert_eq!(resp.status(), http::StatusCode::OK);
  assert!(resp.body().is_some());
}

async fn outcome_deployer_limits_reserved(client: AsyncClient) {
  let resp = client
    .info()
    .outcome_deployer_limits(&"spot")
    .await
    .unwrap();
  assert!(!resp.status().is_success());
  assert!(resp.body().is_none());
}

#[tokio::test]
async fn test_outcome_deployer_limits_mainnet_reserved_venue() {
  outcome_deployer_limits_reserved(AsyncClient::mainnet()).await;
}

#[tokio::test]
async fn test_outcome_deployer_limits_mainnet_exist() {
  outcome_deployer_limits_valid(AsyncClient::mainnet(), "out").await;
}

#[tokio::test]
async fn test_outcome_deployer_limits_testnet_reserved_venue() {
  outcome_deployer_limits_reserved(AsyncClient::testnet()).await;
}

#[tokio::test]
async fn test_outcome_deployer_limits_testnet_exist() {
  outcome_deployer_limits_valid(AsyncClient::testnet(), "ao").await;
}

async fn settled_outcome(client: &AsyncClient, outcome: u32) -> Option<SettledOutcome> {
  let outcome = OutcomeId::new(outcome);
  let resp = client
    .clone()
    .info()
    .settled_outcome(outcome)
    .await
    .unwrap();
  assert_eq!(resp.status(), http::StatusCode::OK);
  if let Some(data) = resp.body().as_inner() {
    assert_eq!(data.spec().outcome(), outcome);
    assert!(!data.spec().name().is_empty());
    assert!(!data.spec().side_specs_ref().is_empty());
    assert!(!data.settle_fraction().is_empty());
  }
  resp.into_data().into_inner()
}

#[tokio::test]
async fn test_settled_outcome_mainnet() {
  let client = AsyncClient::mainnet();
  assert!(settled_outcome(&client, 999_999_999).await.is_none());

  let outcome = settled_outcome(&client, 100).await.unwrap();
  let QuestionIdentifier::Settled(question) = outcome.question().unwrap().question() else {
    panic!("expected a settled question");
  };
  assert_eq!(question.settled(), QuestionId::new(19));

  let outcome = settled_outcome(&client, 10970).await.unwrap();
  assert!(outcome.question().is_none());
  assert_eq!(
    outcome.spec().venue().map(|venue| venue.as_str()),
    Some("skew")
  );
  assert_eq!(
    outcome
      .spec()
      .deployer_fee_scale()
      .map(|scale| scale.as_str()),
    Some("1.0")
  );
  if let Some(deployer) = outcome.spec().deployer() {
    let expected: Address = "0x08e9c89f46dccee91bdb85c6532eb93a4c335efe"
      .parse()
      .unwrap();
    assert_eq!(*deployer, expected);
  }
}

#[tokio::test]
async fn test_settled_outcome_testnet() {
  let client = AsyncClient::testnet();
  assert!(settled_outcome(&client, 999_999_999).await.is_none());

  let outcome = settled_outcome(&client, 10200).await.unwrap();
  assert!(outcome.question().is_none());

  let outcome = settled_outcome(&client, 10207).await.unwrap();
  let QuestionIdentifier::Settled(question) = outcome.question().unwrap().question() else {
    panic!("expected a settled question");
  };
  assert_eq!(question.settled(), QuestionId::new(818));

  let outcome = settled_outcome(&client, 10970).await.unwrap();
  assert!(outcome.question().is_none());
  assert_eq!(
    outcome.spec().venue().map(|venue| venue.as_str()),
    Some("am")
  );
  if let Some(deployer) = outcome.spec().deployer() {
    let expected: Address = "0x8a7d7deb55c7e3ddf34c9243ce2fe5895975a550"
      .parse()
      .unwrap();
    assert_eq!(*deployer, expected);
  }
}

#[test]
fn test_settled_outcome_active_question_fixture() {
  let resp: ResponseData<Option<SettledOutcome>> = serde_json::from_str(include_str!(
    "../../fixtures/testnet/settled_outcome_active_10235.json"
  ))
  .unwrap();
  let outcome = resp.into_inner().unwrap();
  assert_eq!(outcome.spec().outcome(), OutcomeId::new(10235));
  let QuestionIdentifier::Active(question) = outcome.question().unwrap().question() else {
    panic!("expected an active question");
  };
  assert_eq!(question.active(), QuestionId::new(823));
}

#[test]
fn test_settled_outcome_constructed_deployer() {
  let mut response: serde_json::Value = serde_json::from_str(include_str!(
    "../../fixtures/testnet/settled_outcome_10970.json"
  ))
  .unwrap();
  let captured: ResponseData<Option<SettledOutcome>> =
    serde_json::from_value(response.clone()).unwrap();
  let spec = captured.as_inner().as_ref().unwrap().spec();
  let deployer: serde_json::Value = serde_json::from_str(include_str!(
    "../../fixtures/testnet/outcome_meta_deployer_am.json"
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
