use core::time::Duration;

use ::http::{
  HeaderMap, HeaderName, HeaderValue,
  header::{AUTHORIZATION, InvalidHeaderName, InvalidHeaderValue},
};
use hypercurl_proto::{EndpointConfigError, EndpointOptions, Endpoints, Network};
use packvec::{Utf8Bytes, format_utf8bytes};
use vitrina::View;

/// Identifies which timeout option in [`ClientOptions`] was invalid.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[non_exhaustive]
pub enum TimeoutField {
  /// Overall per-request timeout (`timeout`).
  #[view(str = "timeout")]
  Request,
  /// TCP/TLS connection establishment timeout (`connect_timeout`).
  #[view(str = "connectTimeout")]
  Connect,
}

/// Error returned when configuring, validating, or building a client from [`ClientOptions`].
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum ClientOptionsError {
  /// Endpoint URL resolution or validation failed.
  #[error(transparent)]
  Endpoint(#[from] EndpointConfigError),

  /// A custom default header name was not a valid HTTP header name.
  #[error("invalid default header name: {0}")]
  InvalidHeaderName(#[from] InvalidHeaderName),

  /// A custom default header value or bearer token was not a valid HTTP header value.
  #[error("invalid default header value: {0}")]
  InvalidHeaderValue(#[from] InvalidHeaderValue),

  /// A configured timeout duration was zero.
  #[error("`{0}` must be greater than zero")]
  ZeroTimeout(TimeoutField),

  /// A configured `User-Agent` string was empty or whitespace-only.
  #[error("`userAgent` must not be empty")]
  EmptyUserAgent,

  /// Building the underlying `reqwest::Client` failed.
  #[cfg(feature = "reqwest")]
  #[cfg_attr(docsrs, doc(cfg(feature = "reqwest")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "reqwest"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "reqwest"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "reqwest")))))
  )]
  #[error("failed to build reqwest client: {0}")]
  Reqwest(#[from] reqwest::Error),
}

/// Composable configuration for constructing Hyperliquid HTTP clients against official
/// networks, self-hosted HyperCore nodes, or authenticated third-party RPC gateways.
///
/// Follows a two-stage configuration pipeline:
/// 1. Build raw user options (`ClientOptions`) via deterministic constructors and builders.
/// 2. Validate and resolve into [`ResolvedClientOptions`] via [`resolve`](Self::resolve) (or
///    pass directly into `AsyncClient::from_options` / `Client::from_options`).
///
/// Header precedence on every outgoing request (highest to lowest):
/// 1. Per-request headers set on [`Request`](super::Request)
/// 2. Default headers configured on `ClientOptions` (e.g., `x-api-key`, `Authorization`)
/// 3. Implicit `Content-Type: application/json`
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(
  new(name = from_endpoints, attrs(inline)),
  get(const, attrs(inline))
)]
pub struct ClientOptions {
  /// The nested endpoint options.
  #[view(mut(attrs(inline)), with(attrs(inline)))]
  endpoints: EndpointOptions,
  /// The default HTTP headers attached to every request unless overridden per request.
  #[view(
    new(init(value = HeaderMap::new())),
    get(by = ref),
    mut(by = ref, attrs(inline))
  )]
  default_headers: HeaderMap,
  /// The configured per-request timeout, if any.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline)),
    clear(attrs(inline))
  )]
  timeout: Option<Duration>,
  /// The configured connection timeout, if any.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline)),
    clear(attrs(inline))
  )]
  connect_timeout: Option<Duration>,
  /// The configured custom `User-Agent` string, if any.
  #[view(
    new(init(value = None)),
    get(const = false),
    option,
    skip(ref, ref_mut),
    with(into, attrs(inline)),
    clear(attrs(inline))
  )]
  user_agent: Option<Utf8Bytes>,
}

impl Default for ClientOptions {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

impl ClientOptions {
  /// Creates deterministic default options targeting official [`Network::Mainnet`].
  #[inline]
  pub fn new() -> Self {
    Self::from_endpoints(EndpointOptions::new())
  }

  /// Creates options targeting official [`Network::Mainnet`].
  #[inline]
  pub fn mainnet() -> Self {
    Self::from_endpoints(EndpointOptions::mainnet())
  }

  /// Creates options targeting official [`Network::Testnet`].
  #[inline]
  pub fn testnet() -> Self {
    Self::from_endpoints(EndpointOptions::testnet())
  }

  /// Creates options targeting `network` with no custom endpoint overrides.
  #[inline]
  pub fn for_network(network: Network) -> Self {
    Self::from_endpoints(EndpointOptions::for_network(network))
  }

  /// Creates options targeting a privately deployed HyperCore node or RPC gateway under `base_url`.
  #[inline]
  pub fn private_node(network: Network, base_url: impl AsRef<str>) -> Self {
    Self::from_endpoints(EndpointOptions::private_node(network, base_url))
  }

  /// Returns the target Hyperliquid [`Network`].
  #[inline(always)]
  pub const fn network(&self) -> Network {
    self.endpoints.network()
  }

  /// Sets the target [`Network`].
  #[must_use]
  #[inline]
  pub fn with_network(mut self, network: Network) -> Self {
    self.endpoints.set_network(network);
    self
  }

  /// Sets a shared HTTP/HTTPS base URL for a private HyperCore node or RPC gateway.
  #[must_use]
  #[inline]
  pub fn with_base_url(mut self, url: impl AsRef<str>) -> Self {
    self.endpoints.set_base_url(url);
    self
  }

  /// Overrides the `/info` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_info_url(mut self, url: impl AsRef<str>) -> Self {
    self.endpoints.set_info_url(url);
    self
  }

  /// Overrides the `/exchange` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_exchange_url(mut self, url: impl AsRef<str>) -> Self {
    self.endpoints.set_exchange_url(url);
    self
  }

  /// Overrides the `/explorer` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_explorer_url(mut self, url: impl AsRef<str>) -> Self {
    self.endpoints.set_explorer_url(url);
    self
  }

  /// Overrides the WebSocket `/ws` endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_ws_url(mut self, url: impl AsRef<str>) -> Self {
    self.endpoints.set_ws_url(url);
    self
  }

  /// Inserts a default HTTP header applied to every request.
  #[must_use]
  #[inline]
  pub fn with_header(mut self, name: HeaderName, value: HeaderValue) -> Self {
    self.default_headers.insert(name, value);
    self
  }

  /// Replaces or merges default HTTP headers applied to every request.
  #[must_use]
  #[inline]
  pub fn with_headers(mut self, headers: HeaderMap) -> Self {
    for (name, value) in headers {
      if let Some(name) = name {
        self.default_headers.insert(name, value);
      }
    }
    self
  }

  /// Parses and inserts a default HTTP header from string slices.
  pub fn try_with_header(mut self, name: &str, value: &str) -> Result<Self, ClientOptionsError> {
    let name = HeaderName::from_bytes(name.as_bytes())?;
    let value = HeaderValue::from_str(value)?;
    self.default_headers.insert(name, value);
    Ok(self)
  }

  /// Inserts a sensitive `Authorization: Bearer <token>` default header for authenticated
  /// private HyperCore nodes or RPC gateways.
  pub fn try_with_bearer_token(mut self, token: &str) -> Result<Self, ClientOptionsError> {
    let header_value = format_utf8bytes!("Bearer {token}");
    let mut value = HeaderValue::from_str(header_value.as_str())?;
    value.set_sensitive(true);
    self.default_headers.insert(AUTHORIZATION, value);
    Ok(self)
  }

  /// Validates all fields and resolves endpoint URLs into [`ResolvedClientOptions`].
  pub fn resolve(&self) -> Result<ResolvedClientOptions, ClientOptionsError> {
    let endpoints = self.endpoints.resolve()?;

    if matches!(self.timeout, Some(d) if d.is_zero()) {
      return Err(ClientOptionsError::ZeroTimeout(TimeoutField::Request));
    }
    if matches!(self.connect_timeout, Some(d) if d.is_zero()) {
      return Err(ClientOptionsError::ZeroTimeout(TimeoutField::Connect));
    }
    let user_agent = match self.user_agent.as_deref() {
      Some(ua) => {
        let trimmed = ua.trim();
        if trimmed.is_empty() {
          return Err(ClientOptionsError::EmptyUserAgent);
        }
        Some(Utf8Bytes::copy_from_str(trimmed))
      }
      None => None,
    };

    Ok(ResolvedClientOptions {
      endpoints,
      default_headers: self.default_headers.clone(),
      timeout: self.timeout,
      connect_timeout: self.connect_timeout,
      user_agent,
    })
  }
}

/// Validated, resolved client configuration produced by [`ClientOptions::resolve`].
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
pub struct ResolvedClientOptions {
  /// The validated, concrete Hyperliquid endpoints.
  endpoints: Endpoints,
  /// The default HTTP headers attached to every request.
  #[view(get(by = ref))]
  default_headers: HeaderMap,
  /// The validated per-request timeout, if configured.
  timeout: Option<Duration>,
  /// The validated connection timeout, if configured.
  connect_timeout: Option<Duration>,
  /// The validated custom `User-Agent` string, if configured.
  #[view(get(const = false))]
  user_agent: Option<Utf8Bytes>,
}

impl ResolvedClientOptions {
  /// Returns the target Hyperliquid [`Network`].
  #[inline(always)]
  pub const fn network(&self) -> Network {
    self.endpoints.network()
  }
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
pub(super) fn apply_default_headers(defaults: Option<&HeaderMap>, target: &mut HeaderMap) {
  let Some(defaults) = defaults else {
    return;
  };
  for name in defaults.keys() {
    if !target.contains_key(name) {
      for value in defaults.get_all(name) {
        target.append(name.clone(), value.clone());
      }
    }
  }
}

#[cfg(test)]
mod tests;
