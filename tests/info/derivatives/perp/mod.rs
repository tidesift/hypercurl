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

async fn funding_history(client: AsyncClient) {
  use jiff::{SignedDuration, Timestamp};

  let info = client.info();
  let now = Timestamp::now();
  let start = now - SignedDuration::from_hours(6);
  for coin in ["BTC", "xyz:TSLA"] {
    let open = info.funding_history(coin, start..).await.unwrap();
    assert!(!open.body().is_empty());
    let bounded = info.funding_history(coin, start..=now).await.unwrap();
    assert!(!bounded.body().is_empty());
  }
}

#[tokio::test]
async fn funding_history_mainnet() {
  funding_history(AsyncClient::mainnet()).await;
}

#[tokio::test]
async fn funding_history_testnet() {
  funding_history(AsyncClient::testnet()).await;
}

async fn predicted_fundings(client: AsyncClient) {
  let resp = client.info().predicted_fundings().await.unwrap();
  assert!(!resp.body().is_empty());
}

#[tokio::test]
async fn predicted_fundings_mainnet() {
  predicted_fundings(AsyncClient::mainnet()).await;
}

#[tokio::test]
async fn predicted_fundings_testnet() {
  predicted_fundings(AsyncClient::testnet()).await;
}

async fn user_funding(client: AsyncClient, user: alloy_primitives::Address) {
  use jiff::{SignedDuration, Timestamp};

  let info = client.info();
  let now = Timestamp::now();
  let recent = info
    .user_funding(user, (now - SignedDuration::from_hours(24))..)
    .await
    .unwrap();
  assert!(!recent.body().is_empty());
  let old_start = now - SignedDuration::from_hours(24 * 60);
  let old_end = now - SignedDuration::from_hours(24 * 30);
  let historical = info.user_funding(user, old_start..=old_end).await.unwrap();
  assert!(!historical.body().is_empty());
}

#[tokio::test]
async fn user_funding_mainnet() {
  let user = "0x010461c14e146ac35fe42271bdc1134ee31c703a"
    .parse()
    .unwrap();
  user_funding(AsyncClient::mainnet(), user).await;
}

#[tokio::test]
async fn user_funding_testnet() {
  let user = "0x563C175E6f11582f65D6d9E360A618699DEe14a9"
    .parse()
    .unwrap();
  user_funding(AsyncClient::testnet(), user).await;
}

async fn perps_at_open_interest_cap(client: AsyncClient) {
  let info = client.info();
  let _ = info.perps_at_open_interest_cap().await.unwrap();
  let _ = info
    .perps_at_open_interest_cap_with_dex("xyz")
    .await
    .unwrap();
}

#[tokio::test]
async fn perps_at_open_interest_cap_mainnet() {
  perps_at_open_interest_cap(AsyncClient::mainnet()).await;
}

#[tokio::test]
async fn perps_at_open_interest_cap_testnet() {
  perps_at_open_interest_cap(AsyncClient::testnet()).await;
}

#[tokio::test]
async fn clearinghouse_state_mainnet() {
  let info = AsyncClient::mainnet().info();
  let native_user = "0x010461c14e146ac35fe42271bdc1134ee31c703a"
    .parse()
    .unwrap();
  let native = info.clearinghouse_state(native_user).await.unwrap();
  assert!(!native.body().asset_positions_ref().is_empty());

  let hip3_user = "0x9d81a3adf84bd66528b62f2bda03e2e24bed3416"
    .parse()
    .unwrap();
  let _ = info
    .clearinghouse_state_with_dex(hip3_user, "xyz")
    .await
    .unwrap();
}

#[tokio::test]
async fn clearinghouse_state_testnet() {
  let info = AsyncClient::testnet().info();
  let native_user = "0x563C175E6f11582f65D6d9E360A618699DEe14a9"
    .parse()
    .unwrap();
  let native = info.clearinghouse_state(native_user).await.unwrap();
  assert!(!native.body().asset_positions_ref().is_empty());

  let hip3_user = "0xd1cfee82c4c74539417f3bc38ffe756b1e15da4a"
    .parse()
    .unwrap();
  let _ = info
    .clearinghouse_state_with_dex(hip3_user, "xyz")
    .await
    .unwrap();
}

#[tokio::test]
async fn user_non_funding_ledger_updates_mainnet() {
  use jiff::Timestamp;

  let info = AsyncClient::mainnet().info();
  for addr in [
    "0x677d831aef5328190852e24f13c46cac05f984e7",
    "0x010461c14e146ac35fe42271bdc1134ee31c703a",
  ] {
    let user = addr.parse().unwrap();
    let resp = info
      .user_non_funding_ledger_updates(user, Timestamp::UNIX_EPOCH..)
      .await
      .unwrap();
    assert!(!resp.body().is_empty());
  }
}

#[tokio::test]
async fn user_non_funding_ledger_updates_testnet() {
  use jiff::Timestamp;

  let info = AsyncClient::testnet().info();
  for addr in [
    "0x563C175E6f11582f65D6d9E360A618699DEe14a9",
    "0xe5a98580141e63b236dd0d075ed17339801172fe",
  ] {
    let user = addr.parse().unwrap();
    let resp = info
      .user_non_funding_ledger_updates(user, Timestamp::UNIX_EPOCH..)
      .await
      .unwrap();
    assert!(!resp.body().is_empty());
  }
}
