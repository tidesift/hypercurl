use super::*;

#[test]
fn network_urls_and_paths() {
  assert!(Network::Mainnet.is_mainnet());
  assert!(!Network::Mainnet.is_testnet());
  assert!(Network::Testnet.is_testnet());
  assert_eq!(Network::Mainnet.host(), MAINNET_HOST);
  assert_eq!(Network::Testnet.host(), TESTNET_HOST);
  assert_eq!(Network::Mainnet.rpc_host(), MAINNET_RPC_HOST);
  assert_eq!(Network::Testnet.rpc_host(), TESTNET_RPC_HOST);
  assert_eq!(Network::Mainnet.hyperliquid_chain(), "Mainnet");
  assert_eq!(Network::Testnet.hyperliquid_chain(), "Testnet");
  assert_eq!(
    Network::Mainnet.http_url(EndpointKind::Info),
    OFFICIAL_MAINNET_INFO_URL
  );
  assert_eq!(
    Network::Testnet.http_url(EndpointKind::Exchange),
    OFFICIAL_TESTNET_EXCHANGE_URL
  );
  assert_eq!(
    Network::Mainnet.http_url(EndpointKind::Explorer),
    OFFICIAL_MAINNET_EXPLORER_URL
  );
  assert_eq!(
    Network::Testnet.explorer_url(),
    OFFICIAL_TESTNET_EXPLORER_URL
  );
  assert_eq!(Network::Mainnet.ws_url(), OFFICIAL_MAINNET_WS_URL);
  assert_eq!(Network::Testnet.ws_url(), OFFICIAL_TESTNET_WS_URL);
  assert!(EndpointKind::Info.is_info());
  assert!(EndpointKind::Exchange.is_exchange());
  assert!(EndpointKind::Explorer.is_explorer());
  assert_eq!(EndpointKind::Info.path(), "/info");
  assert_eq!(EndpointKind::Exchange.path(), "/exchange");
  assert_eq!(EndpointKind::Explorer.path(), "/explorer");
  assert_eq!(EndpointKind::Info.method(), "POST");
}
