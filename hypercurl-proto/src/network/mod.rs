use derive_more::{Display, IsVariant};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Official Hyperliquid mainnet HTTP/WebSocket host authority.
pub const MAINNET_HOST: &str = "api.hyperliquid.xyz";

/// Official Hyperliquid testnet HTTP/WebSocket host authority.
pub const TESTNET_HOST: &str = "api.hyperliquid-testnet.xyz";

/// Official Hyperliquid mainnet Explorer RPC host authority.
pub const MAINNET_RPC_HOST: &str = "rpc.hyperliquid.xyz";

/// Official Hyperliquid testnet Explorer RPC host authority.
pub const TESTNET_RPC_HOST: &str = "rpc.hyperliquid-testnet.xyz";

/// Path for Hyperliquid Core read-only `/info` HTTP requests.
pub const INFO_PATH: &str = "/info";

/// Path for Hyperliquid Core signed `/exchange` HTTP requests.
pub const EXCHANGE_PATH: &str = "/exchange";

/// Path for Hyperliquid Core `/explorer` RPC requests.
pub const EXPLORER_PATH: &str = "/explorer";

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

/// Official mainnet `/explorer` endpoint URL.
pub const OFFICIAL_MAINNET_EXPLORER_URL: &str = "https://rpc.hyperliquid.xyz/explorer";

/// Official testnet `/explorer` endpoint URL.
pub const OFFICIAL_TESTNET_EXPLORER_URL: &str = "https://rpc.hyperliquid-testnet.xyz/explorer";

/// Official mainnet WebSocket endpoint URL.
pub const OFFICIAL_MAINNET_WS_URL: &str = "wss://api.hyperliquid.xyz/ws";

/// Official testnet WebSocket endpoint URL.
pub const OFFICIAL_TESTNET_WS_URL: &str = "wss://api.hyperliquid-testnet.xyz/ws";

/// Target Hyperliquid network.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[display("{}", self.as_str())]
pub enum Network {
  /// Hyperliquid production mainnet (`api.hyperliquid.xyz`).
  #[default]
  Mainnet,
  /// Hyperliquid public testnet (`api.hyperliquid-testnet.xyz`).
  Testnet,
}

impl Network {
  /// Returns the canonical lowercase network identifier (`"mainnet"` or `"testnet"`).
  #[inline(always)]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Mainnet => "mainnet",
      Self::Testnet => "testnet",
    }
  }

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

  /// Returns the official Explorer RPC host authority for this network.
  #[inline(always)]
  pub const fn rpc_host(self) -> &'static str {
    match self {
      Self::Mainnet => MAINNET_RPC_HOST,
      Self::Testnet => TESTNET_RPC_HOST,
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

  /// Returns the typed [`HyperliquidChain`](hypercurl_types::exchange::HyperliquidChain)
  /// corresponding to this network.
  #[inline(always)]
  pub const fn chain(self) -> hypercurl_types::exchange::HyperliquidChain {
    match self {
      Self::Mainnet => hypercurl_types::exchange::HyperliquidChain::Mainnet,
      Self::Testnet => hypercurl_types::exchange::HyperliquidChain::Testnet,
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

  /// Returns the official `/explorer` RPC URL for this network.
  #[inline(always)]
  pub const fn explorer_url(self) -> &'static str {
    match self {
      Self::Mainnet => OFFICIAL_MAINNET_EXPLORER_URL,
      Self::Testnet => OFFICIAL_TESTNET_EXPLORER_URL,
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
      EndpointKind::Explorer => self.explorer_url(),
    }
  }
}

impl From<Network> for hypercurl_types::exchange::HyperliquidChain {
  #[inline(always)]
  fn from(network: Network) -> Self {
    network.chain()
  }
}

impl From<hypercurl_types::exchange::HyperliquidChain> for Network {
  #[inline(always)]
  fn from(chain: hypercurl_types::exchange::HyperliquidChain) -> Self {
    match chain {
      hypercurl_types::exchange::HyperliquidChain::Mainnet => Self::Mainnet,
      hypercurl_types::exchange::HyperliquidChain::Testnet => Self::Testnet,
    }
  }
}

/// Which Hyperliquid Core HTTP endpoint an operation targets.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum EndpointKind {
  /// Read-only `/info` endpoint.
  Info,
  /// Signed `/exchange` endpoint.
  Exchange,
  /// Read-only `/explorer` RPC endpoint.
  Explorer,
}

impl EndpointKind {
  /// Returns the HTTP request path (`"/info"`, `"/exchange"`, or `"/explorer"`).
  #[inline(always)]
  pub const fn path(self) -> &'static str {
    match self {
      Self::Info => INFO_PATH,
      Self::Exchange => EXCHANGE_PATH,
      Self::Explorer => EXPLORER_PATH,
    }
  }

  /// Returns the HTTP method (`"POST"`).
  #[inline(always)]
  pub const fn method(self) -> &'static str {
    "POST"
  }
}

#[cfg(test)]
mod tests;
