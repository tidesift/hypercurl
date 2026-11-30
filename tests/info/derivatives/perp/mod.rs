use hypercurl::http::AsyncClient;

async fn perp_dexs(client: AsyncClient) {
  let _ = client.info().perp_dexs().await.unwrap();
}

#[tokio::test]
async fn perp_dexs_mainnet() {
  perp_dexs(AsyncClient::mainnet()).await;
}

#[tokio::test]
async fn perp_dexs_testnet() {
  perp_dexs(AsyncClient::testnet()).await;
}

#[tokio::test]
async fn perps_pair_deploy_auction_status_mainnet() {
  AsyncClient::mainnet()
    .info()
    .perp_deploy_auction_status()
    .await
    .unwrap();
}

#[tokio::test]
async fn perps_pair_deploy_auction_status_testnet() {
  AsyncClient::testnet()
    .info()
    .perp_deploy_auction_status()
    .await
    .unwrap();
}

async fn perp_dex_status(client: AsyncClient, dex: &str) {
  let _ = client.info().perp_dex_status(dex).await.unwrap();
}

const fn dexes() -> &'static [&'static str] {
  &["", "io", "xyz", "flx"]
}

#[tokio::test]
async fn perp_dex_status_mainnet() {
  for &dex in dexes() {
    perp_dex_status(AsyncClient::mainnet(), dex).await;
  }
}

#[tokio::test]
async fn perp_dex_status_testnet() {
  for &dex in dexes() {
    perp_dex_status(AsyncClient::testnet(), dex).await;
  }
}

async fn perp_dex_limits(client: AsyncClient, dex: &str) {
  let _ = client.info().perp_dex_limits(dex).await.unwrap();
}

#[tokio::test]
async fn perp_dex_limits_mainnet() {
  for &dex in dexes() {
    perp_dex_limits(AsyncClient::mainnet(), dex).await;
  }
}

#[tokio::test]
async fn perp_dex_limits_testnet() {
  for &dex in dexes() {
    perp_dex_limits(AsyncClient::testnet(), dex).await;
  }
}
