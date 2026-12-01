//! Configurable and resolved endpoint URLs for official Hyperliquid networks,
//! privately deployed HyperCore nodes, and third-party RPC gateways.

use derive_more::{Display, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::{SmolStr, format_smolstr};
pub use url::{ParseError as UrlParseError, Url};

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

/// Payload for [`EndpointConfigError::InvalidUrl`].
///
/// Intentionally omits the raw URL string so embedded gateway API keys or query tokens
/// are never leaked into diagnostics or logs.
#[derive(Debug, Copy, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid endpoint URL `{field}`: {source}")]
pub struct InvalidEndpointUrl {
  field: EndpointUrlField,
  #[source]
  source: url::ParseError,
}

impl InvalidEndpointUrl {
  /// Returns the configuration field whose URL failed to parse.
  #[inline(always)]
  pub const fn field(&self) -> EndpointUrlField {
    self.field
  }

  /// Returns the underlying [`url::ParseError`].
  #[inline(always)]
  pub const fn source_error(&self) -> url::ParseError {
    self.source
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, thiserror::Error, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum EndpointConfigError {
  /// The configured URL for `0` was empty or whitespace-only.
  #[error("endpoint URL `{0}` must not be empty")]
  EmptyUrl(EndpointUrlField),

  /// The configured URL could not be parsed as a valid URL.
  #[error(transparent)]
  InvalidUrl(#[from] InvalidEndpointUrl),

  /// The configured URL did not use an accepted scheme (`http`/`https` or `ws`/`wss`).
  #[error("endpoint URL `{}` must use {}", .0.field(), .0.expected())]
  InvalidScheme(InvalidEndpointScheme),

  /// The configured URL had no host authority.
  #[error("endpoint URL `{0}` must include a host authority")]
  MissingHost(EndpointUrlField),
}

/// Raw, user-supplied endpoint configuration for official Hyperliquid networks,
/// self-hosted HyperCore nodes, or third-party RPC gateways.
///
/// Precedence during [`resolve`](Self::resolve) (highest to lowest):
/// 1. Explicit per-endpoint override (`info_url`, `exchange_url`, `explorer_url`, `ws_url`)
/// 2. Shared private-node `base_url` (`{base_url}/info`, `{base_url}/exchange`,
///    `{base_url}/explorer`, and `ws://`/`wss://` `{base_url}/ws`, preserving any base path
///    prefix or query string)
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
  base_url: Option<SmolStr>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  info_url: Option<SmolStr>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  exchange_url: Option<SmolStr>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  explorer_url: Option<SmolStr>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  ws_url: Option<SmolStr>,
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
  pub fn private_node(network: Network, base_url: impl AsRef<str>) -> Self {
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
  pub fn with_base_url(mut self, url: impl AsRef<str>) -> Self {
    self.base_url = Some(SmolStr::new(url.as_ref()));
    self
  }

  /// Overrides the `/info` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_info_url(mut self, url: impl AsRef<str>) -> Self {
    self.info_url = Some(SmolStr::new(url.as_ref()));
    self
  }

  /// Overrides the `/exchange` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_exchange_url(mut self, url: impl AsRef<str>) -> Self {
    self.exchange_url = Some(SmolStr::new(url.as_ref()));
    self
  }

  /// Overrides the `/explorer` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_explorer_url(mut self, url: impl AsRef<str>) -> Self {
    self.explorer_url = Some(SmolStr::new(url.as_ref()));
    self
  }

  /// Overrides the WebSocket `/ws` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_ws_url(mut self, url: impl AsRef<str>) -> Self {
    self.ws_url = Some(SmolStr::new(url.as_ref()));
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
  pub fn set_base_url(&mut self, url: impl AsRef<str>) -> &mut Self {
    self.base_url = Some(SmolStr::new(url.as_ref()));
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
  pub fn set_info_url(&mut self, url: impl AsRef<str>) -> &mut Self {
    self.info_url = Some(SmolStr::new(url.as_ref()));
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
  pub fn set_exchange_url(&mut self, url: impl AsRef<str>) -> &mut Self {
    self.exchange_url = Some(SmolStr::new(url.as_ref()));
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
  pub fn set_explorer_url(&mut self, url: impl AsRef<str>) -> &mut Self {
    self.explorer_url = Some(SmolStr::new(url.as_ref()));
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
  pub fn set_ws_url(&mut self, url: impl AsRef<str>) -> &mut Self {
    self.ws_url = Some(SmolStr::new(url.as_ref()));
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
      Some(raw) => Some(parse_http_url(raw, EndpointUrlField::Base)?),
      None => None,
    };

    let info_url = match self.info_url.as_deref() {
      Some(raw) => parse_http_url(raw, EndpointUrlField::Info)?,
      None => match &base {
        Some(base_url) => with_endpoint_path(base_url, INFO_PATH),
        None => parse_official_url(self.network.info_url()),
      },
    };

    let exchange_url = match self.exchange_url.as_deref() {
      Some(raw) => parse_http_url(raw, EndpointUrlField::Exchange)?,
      None => match &base {
        Some(base_url) => with_endpoint_path(base_url, EXCHANGE_PATH),
        None => parse_official_url(self.network.exchange_url()),
      },
    };

    let explorer_url = match self.explorer_url.as_deref() {
      Some(raw) => parse_http_url(raw, EndpointUrlField::Explorer)?,
      None => match &base {
        Some(base_url) => with_endpoint_path(base_url, EXPLORER_PATH),
        None => parse_official_url(self.network.explorer_url()),
      },
    };

    let ws_url = match self.ws_url.as_deref() {
      Some(raw) => parse_ws_url(raw, EndpointUrlField::Ws)?,
      None => match &base {
        Some(base_url) => derive_ws_url(base_url),
        None => parse_official_url(self.network.ws_url()),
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
  info_url: Url,
  exchange_url: Url,
  explorer_url: Url,
  ws_url: Url,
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
      info_url: parse_official_url(network.info_url()),
      exchange_url: parse_official_url(network.exchange_url()),
      explorer_url: parse_official_url(network.explorer_url()),
      ws_url: parse_official_url(network.ws_url()),
    }
  }

  /// Returns the target Hyperliquid [`Network`].
  #[inline(always)]
  pub const fn network(&self) -> Network {
    self.network
  }

  /// Returns the resolved `/info` HTTP [`Url`].
  #[inline(always)]
  pub const fn info_url(&self) -> &Url {
    &self.info_url
  }

  /// Returns the resolved `/exchange` HTTP [`Url`].
  #[inline(always)]
  pub const fn exchange_url(&self) -> &Url {
    &self.exchange_url
  }

  /// Returns the resolved `/explorer` HTTP RPC [`Url`].
  #[inline(always)]
  pub const fn explorer_url(&self) -> &Url {
    &self.explorer_url
  }

  /// Returns the resolved WebSocket `/ws` [`Url`].
  #[inline(always)]
  pub const fn ws_url(&self) -> &Url {
    &self.ws_url
  }

  /// Returns the resolved HTTP [`Url`] for the given [`EndpointKind`].
  #[inline(always)]
  pub const fn http_url(&self, kind: EndpointKind) -> &Url {
    match kind {
      EndpointKind::Info => self.info_url(),
      EndpointKind::Exchange => self.exchange_url(),
      EndpointKind::Explorer => self.explorer_url(),
    }
  }
}

#[inline]
fn parse_official_url(raw: &'static str) -> Url {
  Url::parse(raw).expect("official Hyperliquid endpoint URL must be valid")
}

fn parse_raw_url(raw: &str, field: EndpointUrlField) -> Result<Url, EndpointConfigError> {
  let trimmed = raw.trim();
  if trimmed.is_empty() {
    return Err(EndpointConfigError::EmptyUrl(field));
  }
  Url::parse(trimmed).map_err(|source| match source {
    url::ParseError::EmptyHost => EndpointConfigError::MissingHost(field),
    other => EndpointConfigError::InvalidUrl(InvalidEndpointUrl {
      field,
      source: other,
    }),
  })
}

fn parse_http_url(raw: &str, field: EndpointUrlField) -> Result<Url, EndpointConfigError> {
  let url = parse_raw_url(raw, field)?;
  if !matches!(url.scheme(), "http" | "https") {
    return Err(EndpointConfigError::InvalidScheme(InvalidEndpointScheme {
      field,
      expected: "http:// or https://",
    }));
  }
  if !url.has_host() {
    return Err(EndpointConfigError::MissingHost(field));
  }
  Ok(url)
}

fn parse_ws_url(raw: &str, field: EndpointUrlField) -> Result<Url, EndpointConfigError> {
  let url = parse_raw_url(raw, field)?;
  if !matches!(url.scheme(), "ws" | "wss") {
    return Err(EndpointConfigError::InvalidScheme(InvalidEndpointScheme {
      field,
      expected: "ws:// or wss://",
    }));
  }
  if !url.has_host() {
    return Err(EndpointConfigError::MissingHost(field));
  }
  Ok(url)
}

fn with_endpoint_path(base: &Url, endpoint_path: &str) -> Url {
  let mut url = base.clone();
  let prefix = url.path().trim_end_matches('/');
  if prefix.is_empty() {
    url.set_path(endpoint_path);
  } else {
    let joined = format_smolstr!("{prefix}{endpoint_path}");
    url.set_path(joined.as_str());
  }
  url
}

fn derive_ws_url(http_base: &Url) -> Url {
  let mut url = with_endpoint_path(http_base, WS_PATH);
  let ws_scheme = match url.scheme() {
    "https" => Some("wss"),
    "http" => Some("ws"),
    _ => None,
  };
  if let Some(scheme) = ws_scheme {
    let _ = url.set_scheme(scheme);
  }
  url
}

#[cfg(test)]
mod tests;
