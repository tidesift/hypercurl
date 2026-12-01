use hypercurl::http::AsyncClient;

async fn outcome_templates(client: AsyncClient, network: &str) {
  let response = client.info().outcome_templates().await.unwrap();
  assert_eq!(response.status(), http::StatusCode::OK, "{network}");

  // Both deployed networks currently expose templates, though an empty array is valid on the wire.
  let templates = response.body().as_inner();
  assert!(
    !templates.is_empty(),
    "{network}: expected deployed templates"
  );
  assert!(
    templates
      .iter()
      .any(|template| !template.id_ref().is_empty()),
    "{network}: no template has a usable ID"
  );
}

#[tokio::test]
async fn outcome_templates_mainnet() {
  outcome_templates(AsyncClient::mainnet(), "mainnet").await;
}

#[tokio::test]
async fn outcome_templates_testnet() {
  outcome_templates(AsyncClient::testnet(), "testnet").await;
}
