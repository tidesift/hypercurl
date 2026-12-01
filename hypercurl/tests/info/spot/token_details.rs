use hypercurl::http::AsyncClient;

#[tokio::test]
async fn token_details_testnet() {
  let client = AsyncClient::testnet().info();
  for (id, name, deployed, gas) in [
    (
      "0x3d8a82efa63e86d54a1922c2afdac61e",
      "CARSEA",
      true,
      Some("1718.332065"),
    ),
    (
      "0xc4bf3f870c0e9465323c0b6ed28096c2",
      "PURR",
      false,
      Some("0.0"),
    ),
    ("0xeb62eee3685fc4c43992febcd9e75443", "USDC", false, None),
  ] {
    let response = client.token_details(id.parse().unwrap()).await.unwrap();
    assert_eq!(response.status(), http::StatusCode::OK, "{id}");
    let details = response.body().as_inner().as_ref().unwrap();
    assert_eq!(details.name_ref(), name, "{id}");
    assert_eq!(details.genesis().is_some(), deployed, "{id}");
    assert_eq!(details.deployer().is_some(), deployed, "{id}");
    assert_eq!(details.deploy_time().is_some(), deployed, "{id}");
    assert_eq!(
      details.deploy_gas().map(ToString::to_string).as_deref(),
      gas,
      "{id}"
    );
  }
}

#[tokio::test]
async fn token_details_mainnet_usdc() {
  let response = AsyncClient::mainnet()
    .info()
    .token_details("0x6d1e7cde53ba9467b783cb7c530ce054".parse().unwrap())
    .await
    .unwrap();
  assert_eq!(response.status(), http::StatusCode::OK);
  assert_eq!(
    response.body().as_inner().as_ref().unwrap().name_ref(),
    "USDC"
  );
}

#[tokio::test]
async fn token_details_unknown_testnet() {
  let response = AsyncClient::testnet()
    .info()
    .token_details("0x00000000000000000000000000000000".parse().unwrap())
    .await
    .unwrap();
  assert!(!response.status().is_success());
  assert!(response.body().as_inner().is_none());
}
