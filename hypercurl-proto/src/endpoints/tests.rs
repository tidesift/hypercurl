use super::*;
use crate::network::{
  OFFICIAL_MAINNET_EXCHANGE_URL, OFFICIAL_MAINNET_EXPLORER_URL, OFFICIAL_MAINNET_INFO_URL,
  OFFICIAL_MAINNET_WS_URL, OFFICIAL_TESTNET_EXCHANGE_URL, OFFICIAL_TESTNET_EXPLORER_URL,
  OFFICIAL_TESTNET_INFO_URL, OFFICIAL_TESTNET_WS_URL,
};

#[test]
fn defaults_resolve_to_official_network_urls() {
  let mainnet = EndpointOptions::default().resolve().unwrap();
  assert_eq!(mainnet.network(), Network::Mainnet);
  assert_eq!(mainnet.info_url().as_str(), OFFICIAL_MAINNET_INFO_URL);
  assert_eq!(
    mainnet.exchange_url().as_str(),
    OFFICIAL_MAINNET_EXCHANGE_URL
  );
  assert_eq!(
    mainnet.explorer_url().as_str(),
    OFFICIAL_MAINNET_EXPLORER_URL
  );
  assert_eq!(mainnet.ws_url().as_str(), OFFICIAL_MAINNET_WS_URL);
  assert_eq!(
    mainnet.http_url(EndpointKind::Explorer).as_str(),
    OFFICIAL_MAINNET_EXPLORER_URL
  );

  let testnet = EndpointOptions::testnet().resolve().unwrap();
  assert_eq!(testnet.network(), Network::Testnet);
  assert_eq!(testnet.info_url().as_str(), OFFICIAL_TESTNET_INFO_URL);
  assert_eq!(
    testnet.exchange_url().as_str(),
    OFFICIAL_TESTNET_EXCHANGE_URL
  );
  assert_eq!(
    testnet.explorer_url().as_str(),
    OFFICIAL_TESTNET_EXPLORER_URL
  );
  assert_eq!(testnet.ws_url().as_str(), OFFICIAL_TESTNET_WS_URL);
}

#[test]
fn private_hypercore_node_precedence_and_split_routing() {
  // Base URL derives all four endpoints (stripping trailing slash & mapping http -> ws).
  let local = EndpointOptions::private_node(Network::Mainnet, "http://127.0.0.1:3001/")
    .resolve()
    .unwrap();
  assert_eq!(local.network(), Network::Mainnet);
  assert_eq!(local.info_url().as_str(), "http://127.0.0.1:3001/info");
  assert_eq!(
    local.exchange_url().as_str(),
    "http://127.0.0.1:3001/exchange"
  );
  assert_eq!(
    local.explorer_url().as_str(),
    "http://127.0.0.1:3001/explorer"
  );
  assert_eq!(local.ws_url().as_str(), "ws://127.0.0.1:3001/ws");

  // Gateway base URL with path prefix and query parameter preserves query cleanly on all endpoints.
  let gateway = EndpointOptions::private_node(
    Network::Mainnet,
    "HTTPS://RPC.Gateway.Example/hl/?apiKey=abc",
  )
  .resolve()
  .unwrap();
  assert_eq!(
    gateway.info_url().as_str(),
    "https://rpc.gateway.example/hl/info?apiKey=abc"
  );
  assert_eq!(
    gateway.exchange_url().as_str(),
    "https://rpc.gateway.example/hl/exchange?apiKey=abc"
  );
  assert_eq!(
    gateway.explorer_url().as_str(),
    "https://rpc.gateway.example/hl/explorer?apiKey=abc"
  );
  assert_eq!(
    gateway.ws_url().as_str(),
    "wss://rpc.gateway.example/hl/ws?apiKey=abc"
  );

  // Split topology: accepts both &str and url::Url inputs cleanly.
  let official_exchange = Url::parse(OFFICIAL_MAINNET_EXCHANGE_URL).unwrap();
  let split = EndpointOptions::mainnet()
    .with_base_url("https://rpc.private-node.internal/hl")
    .with_exchange_url(&official_exchange)
    .with_ws_url("wss://stream.private-node.internal/ws")
    .resolve()
    .unwrap();
  assert_eq!(
    split.info_url().as_str(),
    "https://rpc.private-node.internal/hl/info"
  );
  assert_eq!(
    split.explorer_url().as_str(),
    "https://rpc.private-node.internal/hl/explorer"
  );
  assert_eq!(split.exchange_url(), &official_exchange);
  assert_eq!(
    split.ws_url().as_str(),
    "wss://stream.private-node.internal/ws"
  );

  // Mutators & clearers revert back to base_url or network default cleanly.
  let mut opts = EndpointOptions::testnet()
    .with_base_url("http://10.0.0.2:3001")
    .with_info_url("http://10.0.0.9:3001/info");
  assert_eq!(opts.info_url(), Some("http://10.0.0.9:3001/info"));
  opts.clear_info_url();
  assert_eq!(
    opts.resolve().unwrap().info_url().as_str(),
    "http://10.0.0.2:3001/info"
  );
  opts.clear_base_url();
  assert_eq!(
    opts.resolve().unwrap().info_url().as_str(),
    OFFICIAL_TESTNET_INFO_URL
  );
}

#[test]
fn resolve_rejects_empty_invalid_url_scheme_and_missing_host() {
  let empty = EndpointOptions::mainnet()
    .with_base_url("   ")
    .resolve()
    .unwrap_err();
  assert!(empty.is_empty_url());
  assert_eq!(empty.unwrap_empty_url(), EndpointUrlField::Base);

  let bad_port = EndpointOptions::mainnet()
    .with_base_url("https://node.internal:99999")
    .resolve()
    .unwrap_err();
  assert!(bad_port.is_invalid_url());
  let invalid = bad_port.unwrap_invalid_url();
  assert_eq!(invalid.field(), EndpointUrlField::Base);
  assert_eq!(invalid.source_error(), url::ParseError::InvalidPort);

  let relative = EndpointOptions::mainnet()
    .with_info_url("node.internal/info")
    .resolve()
    .unwrap_err();
  assert!(relative.is_invalid_url());
  assert_eq!(
    relative.unwrap_invalid_url().source_error(),
    url::ParseError::RelativeUrlWithoutBase
  );

  let bad_http = EndpointOptions::mainnet()
    .with_info_url("ftp://node.internal/info")
    .resolve()
    .unwrap_err();
  assert!(bad_http.is_invalid_scheme());
  assert_eq!(
    bad_http.unwrap_invalid_scheme().field(),
    EndpointUrlField::Info
  );

  let bad_ws = EndpointOptions::mainnet()
    .with_ws_url("https://node.internal/ws")
    .resolve()
    .unwrap_err();
  assert!(bad_ws.is_invalid_scheme());
  assert_eq!(bad_ws.unwrap_invalid_scheme().field(), EndpointUrlField::Ws);

  let no_host = EndpointOptions::mainnet()
    .with_explorer_url("https://:8080/explorer")
    .resolve()
    .unwrap_err();
  assert!(no_host.is_missing_host());
  assert_eq!(no_host.unwrap_missing_host(), EndpointUrlField::Explorer);
}

#[cfg(feature = "serde")]
#[test]
fn endpoint_options_serde_preserves_omission_and_strict_serde() {
  let minimal: EndpointOptions = serde_json::from_str("{}").unwrap();
  assert_eq!(minimal, EndpointOptions::mainnet());
  assert_eq!(
    serde_json::to_string(&minimal).unwrap(),
    r#"{"network":"mainnet"}"#
  );

  let custom = EndpointOptions::testnet()
    .with_base_url("https://hl-testnet.internal")
    .with_exchange_url("https://api.hyperliquid-testnet.xyz/exchange");
  let encoded = serde_json::to_string(&custom).unwrap();
  let decoded: EndpointOptions = serde_json::from_str(&encoded).unwrap();
  assert_eq!(decoded, custom);

  let extra = serde_json::from_str::<EndpointOptions>(r#"{"network":"mainnet","unknown":true}"#);
  if cfg!(feature = "strict-serde") {
    assert!(extra.is_err());
  } else {
    assert_eq!(extra.unwrap(), EndpointOptions::mainnet());
  }
}
