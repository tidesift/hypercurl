use hypercurl::http::AsyncClient;

async fn outcome_meta(client: AsyncClient) {
  let response = client.info().outcome_meta().await.unwrap();
  assert_eq!(response.status(), http::StatusCode::OK);
  let meta = response.into_data().into_inner();
  assert!(!meta.fee_scale_ref().is_empty());
  assert!(
    meta
      .outcomes_ref()
      .iter()
      .any(|outcome| { !outcome.name().is_empty() && !outcome.side_specs_ref().is_empty() }),
    "no usable outcome entry in the response"
  );
}

#[tokio::test]
async fn outcome_meta_mainnet() {
  outcome_meta(AsyncClient::mainnet()).await;
}

#[tokio::test]
async fn outcome_meta_testnet() {
  outcome_meta(AsyncClient::testnet()).await;
}
