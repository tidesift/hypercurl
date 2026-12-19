use core::time::Duration;

use ::http::header::AUTHORIZATION;

use super::*;

#[test]
fn client_options_resolves_private_hypercore_node_and_auth_headers() {
  let opts = ClientOptions::private_node(Network::Mainnet, "http://127.0.0.1:3001")
    .with_exchange_url("https://api.hyperliquid.xyz/exchange")
    .try_with_header("x-api-key", "node-secret")
    .unwrap()
    .try_with_bearer_token("jwt-token")
    .unwrap()
    .with_timeout(Duration::from_secs(10))
    .with_connect_timeout(Duration::from_secs(3))
    .with_user_agent("hypercurl-bot/1.0");

  let resolved = opts.resolve().unwrap();
  assert_eq!(resolved.network(), Network::Mainnet);
  assert_eq!(
    resolved.endpoints().info_url().as_str(),
    "http://127.0.0.1:3001/info"
  );
  assert_eq!(
    resolved.endpoints().explorer_url().as_str(),
    "http://127.0.0.1:3001/explorer"
  );
  assert_eq!(
    resolved.endpoints().exchange_url().as_str(),
    "https://api.hyperliquid.xyz/exchange"
  );
  assert_eq!(
    resolved.endpoints().ws_url().as_str(),
    "ws://127.0.0.1:3001/ws"
  );
  assert_eq!(
    resolved.default_headers().get("x-api-key").unwrap(),
    "node-secret"
  );
  let auth = resolved.default_headers().get(AUTHORIZATION).unwrap();
  assert!(auth.is_sensitive());
  assert_eq!(auth.to_str().unwrap(), "Bearer jwt-token");
  assert_eq!(resolved.timeout(), Some(Duration::from_secs(10)));
  assert_eq!(resolved.connect_timeout(), Some(Duration::from_secs(3)));
  assert_eq!(resolved.user_agent(), Some("hypercurl-bot/1.0"));
}

#[test]
fn client_options_rejects_zero_timeouts_and_empty_user_agent() {
  let zero_req = ClientOptions::mainnet()
    .with_timeout(Duration::ZERO)
    .resolve()
    .unwrap_err();
  assert_eq!(
    zero_req.unwrap_transport().unwrap_zero_timeout(),
    TimeoutField::Request
  );

  let zero_conn = ClientOptions::mainnet()
    .with_connect_timeout(Duration::ZERO)
    .resolve()
    .unwrap_err();
  assert_eq!(
    zero_conn.unwrap_transport().unwrap_zero_timeout(),
    TimeoutField::Connect
  );

  let empty_ua = ClientOptions::mainnet()
    .with_user_agent("   ")
    .resolve()
    .unwrap_err();
  assert!(empty_ua.unwrap_transport().is_empty_user_agent());

  let bad_hdr = ClientOptions::mainnet()
    .try_with_header("bad header name", "val")
    .unwrap_err();
  assert!(bad_hdr.unwrap_transport().is_invalid_header_name());
}
