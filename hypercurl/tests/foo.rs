#[test]
fn the_version_is_exposed() {
  assert_eq!(hypercurl::VERSION, env!("CARGO_PKG_VERSION"));
}

#[cfg(feature = "reqwest")]
#[tokio::test]
async fn exchange_endpoint_marker() {
  let _: hypercurl::http::AsyncClient<hypercurl::http::Exchange> =
    hypercurl::http::AsyncClient::mainnet().exchange();
}
