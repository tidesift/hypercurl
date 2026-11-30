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

async fn perp_annotation(client: AsyncClient, coin: &str) {
  let _ = client.info().perp_annotation(coin).await.unwrap();
}

const fn annotated_coins() -> &'static [&'static str] {
  &["BTC", "xyz:TSLA", "flx:BTC"]
}

#[tokio::test]
async fn perp_annotation_mainnet() {
  for &coin in annotated_coins() {
    perp_annotation(AsyncClient::mainnet(), coin).await;
  }
}

#[tokio::test]
async fn perp_annotation_testnet() {
  for &coin in annotated_coins() {
    perp_annotation(AsyncClient::testnet(), coin).await;
  }
}

#[tokio::test]
async fn perp_categories_mainnet() {
  AsyncClient::mainnet()
    .info()
    .perp_categories()
    .await
    .unwrap();
}

#[tokio::test]
async fn perp_categories_testnet() {
  AsyncClient::testnet()
    .info()
    .perp_categories()
    .await
    .unwrap();
}

#[tokio::test]
async fn perp_concise_annotations_mainnet() {
  AsyncClient::mainnet()
    .info()
    .perp_concise_annotations()
    .await
    .unwrap();
}

#[tokio::test]
async fn perp_concise_annotations_testnet() {
  AsyncClient::testnet()
    .info()
    .perp_concise_annotations()
    .await
    .unwrap();
}
