use core::time::Duration;

use ::http::{
  HeaderMap, HeaderName, HeaderValue,
  header::{InvalidHeaderName, InvalidHeaderValue},
};
#[cfg(feature = "serde")]
use hypercurl_proto::ws::WsSessionConfig;
use hypercurl_proto::{EndpointConfigError, EndpointOptions, Endpoints, Network, Url};
use tidecurl_transport::ws::{
  ReconnectPolicy, ResolvedWsConnectOptions, WsConnectOptions,
  WsOptionsError as WsConnectOptionsError,
};
use vitrina::View;

/// Error returned while configuring or resolving [`WsOptions`].
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsOptionsError {
  /// Endpoint URL resolution or validation failed.
  #[error(transparent)]
  Endpoint(#[from] EndpointConfigError),

  /// Underlying WebSocket transport connection option validation failed.
  #[error(transparent)]
  Connect(#[from] WsConnectOptionsError),
}

impl From<InvalidHeaderName> for WsOptionsError {
  #[inline]
  fn from(err: InvalidHeaderName) -> Self {
    Self::Connect(err.into())
  }
}

impl From<InvalidHeaderValue> for WsOptionsError {
  #[inline]
  fn from(err: InvalidHeaderValue) -> Self {
    Self::Connect(err.into())
  }
}

/// Composable configuration for constructing Hyperliquid WebSocket clients against
/// official networks, self-hosted HyperCore nodes, or authenticated WebSocket gateways.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(skip)]
pub struct WsOptions {
  endpoints: EndpointOptions,
  connect: WsConnectOptions,
  #[cfg(feature = "serde")]
  session_config: WsSessionConfig,
}

impl Default for WsOptions {
  #[inline]
  fn default() -> Self {
    Self::new()
  }
}

impl WsOptions {
  /// Creates WebSocket options from explicit [`EndpointOptions`].
  #[inline]
  pub fn from_endpoints(endpoints: EndpointOptions) -> Self {
    let connect = WsConnectOptions::new(endpoints.network().ws_url());
    Self {
      endpoints,
      connect,
      #[cfg(feature = "serde")]
      session_config: WsSessionConfig::public_default(),
    }
  }

  /// Creates default options targeting official [`Network::Mainnet`] WebSocket endpoint.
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

  /// Creates options targeting `network`.
  #[inline]
  pub fn for_network(network: Network) -> Self {
    Self::from_endpoints(EndpointOptions::for_network(network))
  }

  /// Creates options targeting a privately deployed HyperCore node under `base_url`.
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

  /// Returns the underlying transport [`WsConnectOptions`].
  #[inline]
  pub const fn connect_options(&self) -> &WsConnectOptions {
    &self.connect
  }

  /// Returns a mutable reference to the underlying transport [`WsConnectOptions`].
  #[inline]
  pub const fn connect_options_mut(&mut self) -> &mut WsConnectOptions {
    &mut self.connect
  }

  /// Replaces the underlying transport [`WsConnectOptions`].
  ///
  /// The target URL is still populated from [`endpoints`](Self::endpoints) when
  /// [`resolve`](Self::resolve) is called.
  #[must_use]
  #[inline]
  pub fn with_connect_options(mut self, connect: WsConnectOptions) -> Self {
    self.connect = connect;
    self
  }

  /// Overrides the resolved WebSocket URL (`ws://` or `wss://`).
  #[must_use]
  #[inline]
  pub fn with_ws_url(mut self, url: impl AsRef<str>) -> Self {
    self.endpoints = self.endpoints.with_ws_url(url);
    self
  }

  /// Returns the configured handshake headers.
  #[inline]
  pub const fn default_headers(&self) -> &HeaderMap {
    self.connect.default_headers()
  }

  /// Returns a mutable reference to the configured handshake headers.
  #[inline]
  pub const fn default_headers_mut(&mut self) -> &mut HeaderMap {
    self.connect.default_headers_mut()
  }

  /// Inserts a custom HTTP header sent on the WebSocket upgrade handshake request.
  pub fn with_header(
    mut self,
    name: impl TryInto<HeaderName, Error = InvalidHeaderName>,
    value: impl TryInto<HeaderValue, Error = InvalidHeaderValue>,
  ) -> Result<Self, WsOptionsError> {
    let name = name.try_into()?;
    let value = value.try_into()?;
    self.connect = self.connect.with_header(name, value);
    Ok(self)
  }

  /// Configures an `Authorization: Bearer <token>` header on the WebSocket handshake request.
  pub fn with_bearer_token(mut self, token: impl AsRef<str>) -> Result<Self, WsOptionsError> {
    self.connect = self.connect.try_with_bearer_token(token.as_ref())?;
    Ok(self)
  }

  /// Returns the configured connection/handshake timeout, if any.
  #[inline]
  pub const fn connect_timeout(&self) -> Option<Duration> {
    self.connect.connect_timeout()
  }

  /// Sets the connection/handshake timeout.
  #[must_use]
  #[inline]
  pub fn with_connect_timeout(mut self, timeout: Duration) -> Self {
    self.connect = self.connect.with_connect_timeout(timeout);
    self
  }

  /// Disables the connection/handshake timeout.
  #[must_use]
  #[inline]
  pub fn without_connect_timeout(mut self) -> Self {
    self.connect = self.connect.without_connect_timeout();
    self
  }

  /// Returns the configured synchronous read poll timeout cap, if any.
  #[inline]
  pub const fn read_timeout(&self) -> Option<Duration> {
    self.connect.read_timeout()
  }

  /// Sets the synchronous read poll timeout cap.
  #[must_use]
  #[inline]
  pub fn with_read_timeout(mut self, timeout: Duration) -> Self {
    self.connect = self.connect.with_read_timeout(timeout);
    self
  }

  /// Clears any configured synchronous read poll timeout cap.
  #[must_use]
  #[inline]
  pub fn without_read_timeout(mut self) -> Self {
    self.connect = self.connect.without_read_timeout();
    self
  }

  /// Returns the configured custom `User-Agent` string, if any.
  #[inline]
  pub fn user_agent(&self) -> Option<&str> {
    self.connect.user_agent()
  }

  /// Sets a custom `User-Agent` string attached to the handshake request.
  #[must_use]
  #[inline]
  pub fn with_user_agent(mut self, user_agent: impl AsRef<str>) -> Self {
    self.connect = self.connect.with_user_agent(user_agent);
    self
  }

  /// Clears any configured custom `User-Agent` string.
  #[must_use]
  #[inline]
  pub fn without_user_agent(mut self) -> Self {
    self.connect = self.connect.without_user_agent();
    self
  }

  /// Returns the configured [`ReconnectPolicy`].
  #[inline]
  pub const fn reconnect_policy(&self) -> ReconnectPolicy {
    self.connect.reconnect_policy()
  }

  /// Sets the [`ReconnectPolicy`].
  #[must_use]
  #[inline]
  pub fn with_reconnect_policy(mut self, reconnect: ReconnectPolicy) -> Self {
    self.connect = self.connect.with_reconnect_policy(reconnect);
    self
  }

  /// Returns the configured event buffer capacity.
  #[inline]
  pub const fn event_buffer(&self) -> usize {
    self.connect.event_buffer()
  }

  /// Sets the bounded event channel capacity for asynchronous WebSocket clients.
  #[must_use]
  #[inline]
  pub fn with_event_buffer(mut self, event_buffer: usize) -> Self {
    self.connect = self.connect.with_event_buffer(event_buffer);
    self
  }

  /// Returns the configured Sans-I/O [`WsSessionConfig`].
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[inline]
  pub const fn session_config(&self) -> WsSessionConfig {
    self.session_config
  }

  /// Sets the Sans-I/O [`WsSessionConfig`].
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[must_use]
  #[inline]
  pub const fn with_session_config(mut self, session_config: WsSessionConfig) -> Self {
    self.session_config = session_config;
    self
  }

  /// Returns the target Hyperliquid [`Network`].
  #[inline(always)]
  pub const fn network(&self) -> Network {
    self.endpoints.network()
  }

  /// Validates and resolves these options into [`ResolvedWsOptions`].
  pub fn resolve(&self) -> Result<ResolvedWsOptions, WsOptionsError> {
    let endpoints = self.endpoints.resolve()?;
    let connect = self
      .connect
      .clone()
      .with_url(endpoints.ws_url().as_str())
      .resolve()?;

    Ok(ResolvedWsOptions {
      endpoints,
      connect,
      #[cfg(feature = "serde")]
      session_config: self.session_config,
    })
  }
}

/// Validated, immutable WebSocket client configuration produced by [`WsOptions::resolve`].
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(skip)]
pub struct ResolvedWsOptions {
  endpoints: Endpoints,
  connect: ResolvedWsConnectOptions,
  #[cfg(feature = "serde")]
  session_config: WsSessionConfig,
}

impl ResolvedWsOptions {
  /// Returns the resolved Hyperliquid [`Endpoints`].
  #[inline]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
  }

  /// Returns the validated underlying transport [`ResolvedWsConnectOptions`].
  #[inline]
  pub const fn connect_options(&self) -> &ResolvedWsConnectOptions {
    &self.connect
  }

  /// Returns the target Hyperliquid [`Network`].
  #[inline(always)]
  pub const fn network(&self) -> Network {
    self.endpoints.network()
  }

  /// Returns the resolved WebSocket [`Url`] (`ws://` or `wss://`).
  #[inline(always)]
  pub const fn ws_url(&self) -> &Url {
    self.endpoints.ws_url()
  }

  /// Returns the configured custom handshake headers.
  #[inline]
  pub const fn default_headers(&self) -> &HeaderMap {
    self.connect.default_headers()
  }

  /// Returns the connection/handshake timeout, if configured.
  #[inline]
  pub const fn connect_timeout(&self) -> Option<Duration> {
    self.connect.connect_timeout()
  }

  /// Returns the synchronous read poll timeout cap, if configured.
  #[inline]
  pub const fn read_timeout(&self) -> Option<Duration> {
    self.connect.read_timeout()
  }

  /// Returns the configured `User-Agent` string, if any.
  #[inline]
  pub fn user_agent(&self) -> Option<&str> {
    self.connect.user_agent()
  }

  /// Returns the automatic reconnect backoff policy.
  #[inline]
  pub const fn reconnect_policy(&self) -> ReconnectPolicy {
    self.connect.reconnect_policy()
  }

  /// Returns the bounded event buffer capacity for async clients.
  #[inline]
  pub const fn event_buffer(&self) -> usize {
    self.connect.event_buffer()
  }

  /// Returns the Sans-I/O [`WsSessionConfig`].
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[inline]
  pub const fn session_config(&self) -> WsSessionConfig {
    self.session_config
  }

  /// Builds the merged HTTP handshake header map (including `User-Agent` if configured and not
  /// explicitly overridden in [`default_headers`](Self::default_headers)).
  #[inline]
  pub fn build_handshake_headers(&self) -> HeaderMap {
    self.connect.build_handshake_headers()
  }
}
