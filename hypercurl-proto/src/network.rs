/// Official Hyperliquid mainnet HTTP/WebSocket host authority.
pub const MAINNET_HOST: &str = "api.hyperliquid.xyz";

/// Official Hyperliquid testnet HTTP/WebSocket host authority.
pub const TESTNET_HOST: &str = "api.hyperliquid-testnet.xyz";

/// Path for Hyperliquid Core read-only `/info` HTTP requests.
pub const INFO_PATH: &str = "/info";

/// Path for Hyperliquid Core signed `/exchange` HTTP requests.
pub const EXCHANGE_PATH: &str = "/exchange";

/// Path for Hyperliquid Core WebSocket connections.
pub const WS_PATH: &str = "/ws";

/// Official mainnet `/info` endpoint URL.
pub const OFFICIAL_MAINNET_INFO_URL: &str = "https://api.hyperliquid.xyz/info";

/// Official testnet `/info` endpoint URL.
pub const OFFICIAL_TESTNET_INFO_URL: &str = "https://api.hyperliquid-testnet.xyz/info";

/// Official mainnet `/exchange` endpoint URL.
pub const OFFICIAL_MAINNET_EXCHANGE_URL: &str = "https://api.hyperliquid.xyz/exchange";

/// Official testnet `/exchange` endpoint URL.
pub const OFFICIAL_TESTNET_EXCHANGE_URL: &str = "https://api.hyperliquid-testnet.xyz/exchange";

/// Official mainnet WebSocket endpoint URL.
pub const OFFICIAL_MAINNET_WS_URL: &str = "wss://api.hyperliquid.xyz/ws";

/// Official testnet WebSocket endpoint URL.
pub const OFFICIAL_TESTNET_WS_URL: &str = "wss://api.hyperliquid-testnet.xyz/ws";

/// Target Hyperliquid network.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default)]
pub enum Network {
  /// Hyperliquid production mainnet (`api.hyperliquid.xyz`).
  #[default]
  Mainnet,
  /// Hyperliquid public testnet (`api.hyperliquid-testnet.xyz`).
  Testnet,
}

impl Network {
  /// Returns `true` if this is [`Network::Mainnet`].
  #[inline(always)]
  pub const fn is_mainnet(self) -> bool {
    matches!(self, Self::Mainnet)
  }

  /// Returns `true` if this is [`Network::Testnet`].
  #[inline(always)]
  pub const fn is_testnet(self) -> bool {
    matches!(self, Self::Testnet)
  }

  /// Returns the official host authority for this network.
  #[inline(always)]
  pub const fn host(self) -> &'static str {
    match self {
      Self::Mainnet => MAINNET_HOST,
      Self::Testnet => TESTNET_HOST,
    }
  }

  /// Returns the Hyperliquid chain name used in EIP-712 user-signed actions (`"Mainnet"` / `"Testnet"`).
  #[inline(always)]
  pub const fn hyperliquid_chain(self) -> &'static str {
    match self {
      Self::Mainnet => "Mainnet",
      Self::Testnet => "Testnet",
    }
  }

  /// Returns the official `/info` URL for this network.
  #[inline(always)]
  pub const fn info_url(self) -> &'static str {
    match self {
      Self::Mainnet => OFFICIAL_MAINNET_INFO_URL,
      Self::Testnet => OFFICIAL_TESTNET_INFO_URL,
    }
  }

  /// Returns the official `/exchange` URL for this network.
  #[inline(always)]
  pub const fn exchange_url(self) -> &'static str {
    match self {
      Self::Mainnet => OFFICIAL_MAINNET_EXCHANGE_URL,
      Self::Testnet => OFFICIAL_TESTNET_EXCHANGE_URL,
    }
  }

  /// Returns the official `/ws` URL for this network.
  #[inline(always)]
  pub const fn ws_url(self) -> &'static str {
    match self {
      Self::Mainnet => OFFICIAL_MAINNET_WS_URL,
      Self::Testnet => OFFICIAL_TESTNET_WS_URL,
    }
  }

  /// Returns the official HTTP URL for the given [`EndpointKind`].
  #[inline(always)]
  pub const fn http_url(self, endpoint: EndpointKind) -> &'static str {
    match endpoint {
      EndpointKind::Info => self.info_url(),
      EndpointKind::Exchange => self.exchange_url(),
    }
  }
}

/// Which Hyperliquid Core HTTP endpoint an operation targets.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum EndpointKind {
  /// Read-only `/info` endpoint.
  Info,
  /// Signed `/exchange` endpoint.
  Exchange,
}

impl EndpointKind {
  /// Returns the HTTP request path (`"/info"` or `"/exchange"`).
  #[inline(always)]
  pub const fn path(self) -> &'static str {
    match self {
      Self::Info => INFO_PATH,
      Self::Exchange => EXCHANGE_PATH,
    }
  }

  /// Returns the HTTP method (`"POST"`).
  #[inline(always)]
  pub const fn method(self) -> &'static str {
    "POST"
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn network_urls_and_paths() {
    assert!(Network::Mainnet.is_mainnet());
    assert!(!Network::Mainnet.is_testnet());
    assert!(Network::Testnet.is_testnet());
    assert_eq!(Network::Mainnet.host(), MAINNET_HOST);
    assert_eq!(Network::Testnet.host(), TESTNET_HOST);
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
    assert_eq!(Network::Mainnet.ws_url(), OFFICIAL_MAINNET_WS_URL);
    assert_eq!(Network::Testnet.ws_url(), OFFICIAL_TESTNET_WS_URL);
    assert_eq!(EndpointKind::Info.path(), "/info");
    assert_eq!(EndpointKind::Exchange.path(), "/exchange");
    assert_eq!(EndpointKind::Info.method(), "POST");
  }
}
