use hypercurl::http::AsyncClient;

async fn outcome_deployer_limits(client: AsyncClient, venue: &str, exist: bool) {
  let resp = client.info().outcome_deployer_limits(&venue).await.unwrap();
  assert_eq!(resp.body().is_some(), exist);
}

#[tokio::test]
async fn test_outcome_deployer_limits_mainnet_no_exist() {
  outcome_deployer_limits(AsyncClient::mainnet(), "ao", false).await;
}

#[tokio::test]
async fn test_outcome_deployer_limits_mainnet_exist() {
  outcome_deployer_limits(AsyncClient::mainnet(), "out", false).await;
}

#[tokio::test]
async fn test_outcome_deployer_limits_testnet_no_exist() {
  outcome_deployer_limits(AsyncClient::testnet(), "out", true).await;
}

#[tokio::test]
async fn test_outcome_deployer_limits_testnet_exist() {
  outcome_deployer_limits(AsyncClient::testnet(), "ao", true).await;
}
