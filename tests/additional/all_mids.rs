use hypercurl::http::AsyncClient;

async fn all_mids(client: AsyncClient, user: &str, empty: bool) {
  let resp = client
    .info()
    .all_mids(user)
    .await
    .unwrap()
    .into_data()
    .into_inner();
  assert_eq!(resp.is_none(), empty);
}

#[tokio::test]
async fn test_all_mids_mainnet_unknown_dex() {
  all_mids(AsyncClient::mainnet(), "this must not be a dex name", true).await;
}

#[tokio::test]
async fn test_all_mids_testnet_unknown_dex() {
  all_mids(AsyncClient::testnet(), "this must not be a dex name", true).await;
}

#[tokio::test]
async fn test_all_mids_mainnet() {
  all_mids(AsyncClient::mainnet(), "", false).await;
}

#[tokio::test]
async fn test_all_mids_testnet() {
  all_mids(AsyncClient::testnet(), "", false).await;
}

#[tokio::test]
async fn test_all_mids_mainnet_xyz() {
  all_mids(AsyncClient::mainnet(), "xyz", false).await;
}

#[tokio::test]
async fn test_all_mids_testnet_xyz() {
  all_mids(AsyncClient::testnet(), "xyz", false).await;
}
