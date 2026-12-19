use core::time::Duration;

use ::http::{
  HeaderMap, HeaderName, HeaderValue,
  header::{InvalidHeaderName, InvalidHeaderValue},
};
use hypercurl_proto::{EndpointConfigError, EndpointOptions, Endpoints, Network};
pub use tidecurl_transport::{
  HttpClientOptions, HttpOptionsError, ResolvedHttpClientOptions, TimeoutField,
};
use vitrina::View;

/// Error returned when configuring, validating, or building a client from [`ClientOptions`].
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum ClientOptionsError {
  /// Endpoint URL resolution or validation failed.
  #[error(transparent)]
  Endpoint(#[from] EndpointConfigError),

  /// Underlying HTTP transport option validation or client construction failed.
  #[error(transparent)]
  Transport(#[from] HttpOptionsError),
}

impl From<InvalidHeaderName> for ClientOptionsError {
  #[inline]
  fn from(err: InvalidHeaderName) -> Self {
    Self::Transport(err.into())
  }
}

impl From<InvalidHeaderValue> for ClientOptionsError {
  #[inline]
  fn from(err: InvalidHeaderValue) -> Self {
    Self::Transport(err.into())
  }
}

#[cfg(feature = "reqwest")]
#[cfg_attr(docsrs, doc(cfg(feature = "reqwest")))]
impl From<reqwest::Error> for ClientOptionsError {
  #[inline]
  fn from(err: reqwest::Error) -> Self {
    Self::Transport(HttpOptionsError::Reqwest(err))
  }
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
#[view(skip)]
pub struct ClientOptions {
  endpoints: EndpointOptions,
  http: HttpClientOptions,
}

impl Default for ClientOptions {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

impl ClientOptions {
  /// Creates options from explicit [`EndpointOptions`].
  #[inline]
  pub fn from_endpoints(endpoints: EndpointOptions) -> Self {
    Self {
      endpoints,
      http: HttpClientOptions::new(),
    }
  }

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

  /// Returns the nested [`EndpointOptions`].
  #[inline]
  pub const fn endpoints(&self) -> &EndpointOptions {
    &self.endpoints
  }

  /// Returns a mutable reference to the nested [`EndpointOptions`].
  #[inline]
  pub const fn endpoints_mut(&mut self) -> &mut EndpointOptions {
    &mut self.endpoints
  }

  /// Replaces the nested [`EndpointOptions`].
  #[must_use]
  #[inline]
  pub fn with_endpoints(mut self, endpoints: EndpointOptions) -> Self {
    self.endpoints = endpoints;
    self
  }

  /// Returns the underlying transport [`HttpClientOptions`].
  #[inline]
  pub const fn http(&self) -> &HttpClientOptions {
    &self.http
  }

  /// Returns a mutable reference to the underlying transport [`HttpClientOptions`].
  #[inline]
  pub const fn http_mut(&mut self) -> &mut HttpClientOptions {
    &mut self.http
  }

  /// Replaces the underlying transport [`HttpClientOptions`].
  #[must_use]
  #[inline]
  pub fn with_http(mut self, http: HttpClientOptions) -> Self {
    self.http = http;
    self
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

  /// Returns the default HTTP headers attached to every request unless overridden per request.
  #[inline]
  pub const fn default_headers(&self) -> &HeaderMap {
    self.http.default_headers()
  }

  /// Returns a mutable reference to the default HTTP headers.
  #[inline]
  pub const fn default_headers_mut(&mut self) -> &mut HeaderMap {
    self.http.default_headers_mut()
  }

  /// Returns the configured per-request timeout, if any.
  #[inline]
  pub const fn timeout(&self) -> Option<Duration> {
    self.http.timeout()
  }

  /// Sets the per-request timeout.
  #[must_use]
  #[inline]
  pub fn with_timeout(mut self, timeout: Duration) -> Self {
    self.http = self.http.with_timeout(timeout);
    self
  }

  /// Clears any configured per-request timeout.
  #[must_use]
  #[inline]
  pub fn clear_timeout(mut self) -> Self {
    self.http = self.http.without_timeout();
    self
  }

  /// Returns the configured connection timeout, if any.
  #[inline]
  pub const fn connect_timeout(&self) -> Option<Duration> {
    self.http.connect_timeout()
  }

  /// Sets the connection timeout.
  #[must_use]
  #[inline]
  pub fn with_connect_timeout(mut self, timeout: Duration) -> Self {
    self.http = self.http.with_connect_timeout(timeout);
    self
  }

  /// Clears any configured connection timeout.
  #[must_use]
  #[inline]
  pub fn clear_connect_timeout(mut self) -> Self {
    self.http = self.http.without_connect_timeout();
    self
  }

  /// Returns the configured custom `User-Agent` string, if any.
  #[inline]
  pub fn user_agent(&self) -> Option<&str> {
    self.http.user_agent()
  }

  /// Sets a custom `User-Agent` string attached to every request.
  #[must_use]
  #[inline]
  pub fn with_user_agent(mut self, user_agent: impl AsRef<str>) -> Self {
    self.http = self.http.with_user_agent(user_agent);
    self
  }

  /// Clears any configured custom `User-Agent` string.
  #[must_use]
  #[inline]
  pub fn clear_user_agent(mut self) -> Self {
    self.http = self.http.without_user_agent();
    self
  }

  /// Inserts a default HTTP header applied to every request.
  #[must_use]
  #[inline]
  pub fn with_header(mut self, name: HeaderName, value: HeaderValue) -> Self {
    self.http = self.http.with_header(name, value);
    self
  }

  /// Replaces or merges default HTTP headers applied to every request.
  #[must_use]
  #[inline]
  pub fn with_headers(mut self, headers: HeaderMap) -> Self {
    self.http = self.http.with_headers(headers);
    self
  }

  /// Parses and inserts a default HTTP header from string slices.
  pub fn try_with_header(mut self, name: &str, value: &str) -> Result<Self, ClientOptionsError> {
    self.http = self.http.try_with_header(name, value)?;
    Ok(self)
  }

  /// Inserts a sensitive `Authorization: Bearer <token>` default header for authenticated
  /// private HyperCore nodes or RPC gateways.
  pub fn try_with_bearer_token(mut self, token: &str) -> Result<Self, ClientOptionsError> {
    self.http = self.http.try_with_bearer_token(token)?;
    Ok(self)
  }

  /// Validates all fields and resolves endpoint URLs into [`ResolvedClientOptions`].
  pub fn resolve(&self) -> Result<ResolvedClientOptions, ClientOptionsError> {
    let endpoints = self.endpoints.resolve()?;
    let http = self.http.resolve()?;
    Ok(ResolvedClientOptions { endpoints, http })
  }
}

/// Validated, resolved client configuration produced by [`ClientOptions::resolve`].
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(skip)]
pub struct ResolvedClientOptions {
  endpoints: Endpoints,
  http: ResolvedHttpClientOptions,
}

impl ResolvedClientOptions {
  /// Returns the validated, concrete Hyperliquid [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns the validated underlying transport [`ResolvedHttpClientOptions`].
  #[inline]
  pub const fn http(&self) -> &ResolvedHttpClientOptions {
    &self.http
  }

  /// Returns the target Hyperliquid [`Network`].
  #[inline(always)]
  pub const fn network(&self) -> Network {
    self.endpoints.network()
  }

  /// Returns the default HTTP headers attached to every request.
  #[inline]
  pub const fn default_headers(&self) -> &HeaderMap {
    self.http.default_headers()
  }

  /// Returns the validated per-request timeout, if configured.
  #[inline]
  pub const fn timeout(&self) -> Option<Duration> {
    self.http.timeout()
  }

  /// Returns the validated connection timeout, if configured.
  #[inline]
  pub const fn connect_timeout(&self) -> Option<Duration> {
    self.http.connect_timeout()
  }

  /// Returns the validated custom `User-Agent` string, if configured.
  #[inline]
  pub fn user_agent(&self) -> Option<&str> {
    self.http.user_agent()
  }
}

#[cfg(test)]
mod tests;
