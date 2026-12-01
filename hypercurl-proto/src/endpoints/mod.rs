//! Configurable and resolved endpoint URLs for official Hyperliquid networks,
//! privately deployed HyperCore nodes, and third-party RPC gateways.

use derive_more::{Display, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::network::{EXCHANGE_PATH, EXPLORER_PATH, EndpointKind, INFO_PATH, Network, WS_PATH};

/// Identifies which endpoint field in [`EndpointOptions`] failed validation.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum EndpointUrlField {
  /// Shared node base URL (`base_url`).
  Base,
  /// Read-only `/info` endpoint URL (`info_url`).
  Info,
  /// Signed `/exchange` endpoint URL (`exchange_url`).
  Exchange,
  /// Read-only `/explorer` RPC endpoint URL (`explorer_url`).
  Explorer,
  /// WebSocket `/ws` endpoint URL (`ws_url`).
  Ws,
}

impl EndpointUrlField {
  /// Returns the canonical field name used in diagnostics and configuration files.
  #[inline(always)]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Base => "baseUrl",
      Self::Info => "infoUrl",
      Self::Exchange => "exchangeUrl",
      Self::Explorer => "explorerUrl",
      Self::Ws => "wsUrl",
    }
  }
}

/// Payload for [`EndpointConfigError::InvalidScheme`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct InvalidEndpointScheme {
  field: EndpointUrlField,
  expected: &'static str,
}

impl InvalidEndpointScheme {
  /// Returns the configuration field whose URL scheme was rejected.
  #[inline(always)]
  pub const fn field(&self) -> EndpointUrlField {
    self.field
  }

  /// Returns a short description of the expected URL schemes (e.g., `"http:// or https://"`).
  #[inline(always)]
  pub const fn expected(&self) -> &'static str {
    self.expected
  }
}

/// Error returned when resolving [`EndpointOptions`] into validated [`Endpoints`] fails.
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, IsVariant, TryUnwrap, Unwrap,
)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum EndpointConfigError {
  /// The configured URL for `0` was empty or whitespace-only.
  #[error("endpoint URL `{0}` must not be empty")]
  EmptyUrl(EndpointUrlField),

  /// The configured URL did not begin with an accepted scheme (`http://`/`https://` or `ws://`/`wss://`).
  #[error("endpoint URL `{}` must start with {}", .0.field(), .0.expected())]
  InvalidScheme(InvalidEndpointScheme),

  /// The configured URL had no host authority after its scheme prefix.
  #[error("endpoint URL `{0}` must include a host authority")]
  MissingHost(EndpointUrlField),
}

/// Raw, user-supplied endpoint configuration for official Hyperliquid networks,
/// self-hosted HyperCore nodes, or third-party RPC gateways.
///
/// Precedence during [`resolve`](Self::resolve) (highest to lowest):
/// 1. Explicit per-endpoint override (`info_url`, `exchange_url`, `explorer_url`, `ws_url`)
/// 2. Shared private-node `base_url` (`{base_url}/info`, `{base_url}/exchange`,
///    `{base_url}/explorer`, and `ws://`/`wss://` `{base_url}/ws`)
/// 3. Official [`Network`] default URLs (`Mainnet` or `Testnet`)
///
/// This allows common private-node topologies such as routing `/info` and `/explorer` to a
/// local HyperCore node while keeping `/exchange` pointed at official mainnet (or vice versa),
/// while still preserving [`Network`] metadata for chain-specific signing (`Mainnet` / `Testnet`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EndpointOptions {
  #[cfg_attr(feature = "serde", serde(default))]
  network: Network,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  base_url: Option<String>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  info_url: Option<String>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  exchange_url: Option<String>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  explorer_url: Option<String>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  ws_url: Option<String>,
}

impl Default for EndpointOptions {
  #[inline(always)]
  fn default() -> Self {
    Self::new()
  }
}

impl EndpointOptions {
  /// Creates deterministic default options targeting official [`Network::Mainnet`] with no overrides.
  #[inline(always)]
  pub const fn new() -> Self {
    Self::for_network(Network::Mainnet)
  }

  /// Creates options targeting official [`Network::Mainnet`].
  #[inline(always)]
  pub const fn mainnet() -> Self {
    Self::for_network(Network::Mainnet)
  }

  /// Creates options targeting official [`Network::Testnet`].
  #[inline(always)]
  pub const fn testnet() -> Self {
    Self::for_network(Network::Testnet)
  }

  /// Creates options targeting the given [`Network`] with no custom URL overrides.
  #[inline(always)]
  pub const fn for_network(network: Network) -> Self {
    Self {
      network,
      base_url: None,
      info_url: None,
      exchange_url: None,
      explorer_url: None,
      ws_url: None,
    }
  }

  /// Creates options targeting a privately deployed HyperCore node or RPC gateway under `base_url`.
  #[inline]
  pub fn private_node(network: Network, base_url: impl Into<String>) -> Self {
    Self::for_network(network).with_base_url(base_url)
  }

  /// Returns the target Hyperliquid [`Network`].
  #[inline(always)]
  pub const fn network(&self) -> Network {
    self.network
  }

  /// Returns the configured custom base URL, if set.
  #[inline(always)]
  pub fn base_url(&self) -> Option<&str> {
    self.base_url.as_deref()
  }

  /// Returns the explicit `/info` URL override, if set.
  #[inline(always)]
  pub fn info_url(&self) -> Option<&str> {
    self.info_url.as_deref()
  }

  /// Returns the explicit `/exchange` URL override, if set.
  #[inline(always)]
  pub fn exchange_url(&self) -> Option<&str> {
    self.exchange_url.as_deref()
  }

  /// Returns the explicit `/explorer` URL override, if set.
  #[inline(always)]
  pub fn explorer_url(&self) -> Option<&str> {
    self.explorer_url.as_deref()
  }

  /// Returns the explicit WebSocket `/ws` URL override, if set.
  #[inline(always)]
  pub fn ws_url(&self) -> Option<&str> {
    self.ws_url.as_deref()
  }

  /// Sets the target [`Network`] (used for default URLs and signing chain metadata).
  #[must_use]
  #[inline(always)]
  pub const fn with_network(mut self, network: Network) -> Self {
    self.network = network;
    self
  }

  /// Sets a shared HTTP/HTTPS base URL for a private HyperCore node or RPC gateway
  /// (e.g., `"http://127.0.0.1:3001"` or `"https://rpc.example.com/key"`).
  #[must_use]
  #[inline]
  pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
    self.base_url = Some(url.into());
    self
  }

  /// Overrides the `/info` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_info_url(mut self, url: impl Into<String>) -> Self {
    self.info_url = Some(url.into());
    self
  }

  /// Overrides the `/exchange` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_exchange_url(mut self, url: impl Into<String>) -> Self {
    self.exchange_url = Some(url.into());
    self
  }

  /// Overrides the `/explorer` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_explorer_url(mut self, url: impl Into<String>) -> Self {
    self.explorer_url = Some(url.into());
    self
  }

  /// Overrides the WebSocket `/ws` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_ws_url(mut self, url: impl Into<String>) -> Self {
    self.ws_url = Some(url.into());
    self
  }

  /// Updates the target [`Network`] in place.
  #[inline(always)]
  pub fn set_network(&mut self, network: Network) -> &mut Self {
    self.network = network;
    self
  }

  /// Updates the shared base URL override in place.
  #[inline]
  pub fn set_base_url(&mut self, url: impl Into<String>) -> &mut Self {
    self.base_url = Some(url.into());
    self
  }

  /// Clears the shared base URL override.
  #[inline]
  pub fn clear_base_url(&mut self) -> &mut Self {
    self.base_url = None;
    self
  }

  /// Updates the `/info` URL override in place.
  #[inline]
  pub fn set_info_url(&mut self, url: impl Into<String>) -> &mut Self {
    self.info_url = Some(url.into());
    self
  }

  /// Clears the `/info` URL override.
  #[inline]
  pub fn clear_info_url(&mut self) -> &mut Self {
    self.info_url = None;
    self
  }

  /// Updates the `/exchange` URL override in place.
  #[inline]
  pub fn set_exchange_url(&mut self, url: impl Into<String>) -> &mut Self {
    self.exchange_url = Some(url.into());
    self
  }

  /// Clears the `/exchange` URL override.
  #[inline]
  pub fn clear_exchange_url(&mut self) -> &mut Self {
    self.exchange_url = None;
    self
  }

  /// Updates the `/explorer` URL override in place.
  #[inline]
  pub fn set_explorer_url(&mut self, url: impl Into<String>) -> &mut Self {
    self.explorer_url = Some(url.into());
    self
  }

  /// Clears the `/explorer` URL override.
  #[inline]
  pub fn clear_explorer_url(&mut self) -> &mut Self {
    self.explorer_url = None;
    self
  }

  /// Updates the WebSocket `/ws` URL override in place.
  #[inline]
  pub fn set_ws_url(&mut self, url: impl Into<String>) -> &mut Self {
    self.ws_url = Some(url.into());
    self
  }

  /// Clears the WebSocket `/ws` URL override.
  #[inline]
  pub fn clear_ws_url(&mut self) -> &mut Self {
    self.ws_url = None;
    self
  }

  /// Validates and resolves all endpoint URLs according to the precedence order:
  /// `per-endpoint override > base_url + path > network default`.
  pub fn resolve(&self) -> Result<Endpoints, EndpointConfigError> {
    let base = match self.base_url.as_deref() {
      Some(raw) => Some(validate_http_url(raw, EndpointUrlField::Base)?.trim_end_matches('/')),
      None => None,
    };

    let info_url = match self.info_url.as_deref() {
      Some(raw) => validate_http_url(raw, EndpointUrlField::Info)?.to_owned(),
      None => match base {
        Some(prefix) => format!("{prefix}{INFO_PATH}"),
        None => self.network.info_url().to_owned(),
      },
    };

    let exchange_url = match self.exchange_url.as_deref() {
      Some(raw) => validate_http_url(raw, EndpointUrlField::Exchange)?.to_owned(),
      None => match base {
        Some(prefix) => format!("{prefix}{EXCHANGE_PATH}"),
        None => self.network.exchange_url().to_owned(),
      },
    };

    let explorer_url = match self.explorer_url.as_deref() {
      Some(raw) => validate_http_url(raw, EndpointUrlField::Explorer)?.to_owned(),
      None => match base {
        Some(prefix) => format!("{prefix}{EXPLORER_PATH}"),
        None => self.network.explorer_url().to_owned(),
      },
    };

    let ws_url = match self.ws_url.as_deref() {
      Some(raw) => validate_ws_url(raw, EndpointUrlField::Ws)?.to_owned(),
      None => match base {
        Some(prefix) => derive_ws_url(prefix),
        None => self.network.ws_url().to_owned(),
      },
    };

    Ok(Endpoints {
      network: self.network,
      info_url,
      exchange_url,
      explorer_url,
      ws_url,
    })
  }
}

/// Validated, concrete Hyperliquid endpoint URLs produced by [`EndpointOptions::resolve`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Endpoints {
  network: Network,
  info_url: String,
  exchange_url: String,
  explorer_url: String,
  ws_url: String,
}

impl Default for Endpoints {
  #[inline]
  fn default() -> Self {
    Self::mainnet()
  }
}

impl Endpoints {
  /// Returns resolved official [`Network::Mainnet`] endpoints.
  #[inline]
  pub fn mainnet() -> Self {
    Self::for_network(Network::Mainnet)
  }

  /// Returns resolved official [`Network::Testnet`] endpoints.
  #[inline]
  pub fn testnet() -> Self {
    Self::for_network(Network::Testnet)
  }

  /// Returns resolved official endpoints for `network`.
  #[inline]
  pub fn for_network(network: Network) -> Self {
    Self {
      network,
      info_url: network.info_url().to_owned(),
      exchange_url: network.exchange_url().to_owned(),
      explorer_url: network.explorer_url().to_owned(),
      ws_url: network.ws_url().to_owned(),
    }
  }

  /// Returns the target Hyperliquid [`Network`].
  #[inline(always)]
  pub const fn network(&self) -> Network {
    self.network
  }

  /// Returns the resolved `/info` HTTP URL.
  #[inline(always)]
  pub fn info_url(&self) -> &str {
    self.info_url.as_str()
  }

  /// Returns the resolved `/exchange` HTTP URL.
  #[inline(always)]
  pub fn exchange_url(&self) -> &str {
    self.exchange_url.as_str()
  }

  /// Returns the resolved `/explorer` HTTP RPC URL.
  #[inline(always)]
  pub fn explorer_url(&self) -> &str {
    self.explorer_url.as_str()
  }

  /// Returns the resolved WebSocket `/ws` URL.
  #[inline(always)]
  pub fn ws_url(&self) -> &str {
    self.ws_url.as_str()
  }

  /// Returns the resolved HTTP URL for the given [`EndpointKind`].
  #[inline(always)]
  pub fn http_url(&self, kind: EndpointKind) -> &str {
    match kind {
      EndpointKind::Info => self.info_url(),
      EndpointKind::Exchange => self.exchange_url(),
      EndpointKind::Explorer => self.explorer_url(),
    }
  }
}

fn validate_http_url(raw: &str, field: EndpointUrlField) -> Result<&str, EndpointConfigError> {
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    return Err(EndpointConfigError::EmptyUrl(field));
  }
  let rest = trimmed
    .strip_prefix("https://")
    .or_else(|| trimmed.strip_prefix("http://"))
    .ok_or(EndpointConfigError::InvalidScheme(InvalidEndpointScheme {
      field,
      expected: "http:// or https://",
    }))?;
  validate_authority(rest, field)?;
  Ok(trimmed)
}

fn validate_ws_url(raw: &str, field: EndpointUrlField) -> Result<&str, EndpointConfigError> {
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    return Err(EndpointConfigError::EmptyUrl(field));
  }
  let rest = trimmed
    .strip_prefix("wss://")
    .or_else(|| trimmed.strip_prefix("ws://"))
    .ok_or(EndpointConfigError::InvalidScheme(InvalidEndpointScheme {
      field,
      expected: "ws:// or wss://",
    }))?;
  validate_authority(rest, field)?;
  Ok(trimmed)
}

fn validate_authority(rest: &str, field: EndpointUrlField) -> Result<(), EndpointConfigError> {
  let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
  if authority.is_empty() {
    return Err(EndpointConfigError::MissingHost(field));
  }
  Ok(())
}

fn derive_ws_url(http_base_without_trailing_slash: &str) -> String {
  if let Some(rest) = http_base_without_trailing_slash.strip_prefix("https://") {
    format!("wss://{rest}{WS_PATH}")
  } else if let Some(rest) = http_base_without_trailing_slash.strip_prefix("http://") {
    format!("ws://{rest}{WS_PATH}")
  } else {
    format!("{http_base_without_trailing_slash}{WS_PATH}")
  }
}

#[cfg(test)]
mod tests;
