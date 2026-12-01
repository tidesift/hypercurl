use alloy_primitives::{Address, address};
use hypercurl::http::AsyncClient;

async fn is_vip(client: AsyncClient, user: Address, vip: bool) {
  let resp = client.info().is_vip(user).await.unwrap();
  assert_eq!(resp.into_data().into_inner(), vip);
}

#[tokio::test]
async fn test_is_vip_mainnet() {
  is_vip(
    AsyncClient::mainnet(),
    address!("0x563C175E6f11582f65D6d9E360A618699DEe14a9"),
    false,
  )
  .await;
}

#[tokio::test]
async fn test_is_vip_testnet() {
  is_vip(
    AsyncClient::testnet(),
    address!("0x563C175E6f11582f65D6d9E360A618699DEe14a9"),
    false,
  )
  .await;
}
