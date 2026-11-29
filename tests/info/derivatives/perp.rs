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
    .perps_pair_deploy_auction_status()
    .await
    .unwrap();
}

#[tokio::test]
async fn perps_pair_deploy_auction_status_testnet() {
  AsyncClient::testnet()
    .info()
    .perps_pair_deploy_auction_status()
    .await
    .unwrap();
}

#[test]
fn perp_dexs_serde_preserves_leading_null() {
  use hypercurl::{http::ResponseData, info::derivatives::Dex};
  use serde_json::{Value, json};

  let raw: Value = serde_json::from_str(crate::TESTNET_PERP_DEXS_JSON).unwrap();
  let dexes: ResponseData<Vec<Dex>> = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(dexes.as_inner()[0].name(), "test");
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
