use core::time::Duration;

use ::http::{
  HeaderMap, HeaderName, HeaderValue,
  header::{AUTHORIZATION, InvalidHeaderName, InvalidHeaderValue, USER_AGENT},
};
use derive_more::{Display, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use hypercurl_proto::ws::WsSessionConfig;
use hypercurl_proto::{EndpointConfigError, EndpointOptions, Endpoints, Network, Url};
use smol_str::{SmolStr, format_smolstr};

/// Default TCP/TLS + WebSocket handshake timeout (`10` seconds).
pub const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Default bounded event channel capacity for asynchronous WebSocket clients (`1024`).
pub const DEFAULT_EVENT_BUFFER: usize = 1_024;

/// Default initial reconnect delay for [`ReconnectPolicy::default_exponential`] (`500` ms).
pub const DEFAULT_RECONNECT_INITIAL_DELAY: Duration = Duration::from_millis(500);

/// Default maximum reconnect backoff delay for [`ReconnectPolicy::default_exponential`] (`30` s).
pub const DEFAULT_RECONNECT_MAX_DELAY: Duration = Duration::from_secs(30);

/// Identifies which timeout option in [`WsOptions`] was invalid.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum WsTimeoutField {
  /// TCP/TLS + handshake connection timeout (`connect_timeout`).
  Connect,
  /// Maximum single read-poll duration (`read_timeout`).
  Read,
}

impl WsTimeoutField {
  /// Returns the canonical option name for diagnostics.
  #[inline(always)]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Connect => "connectTimeout",
      Self::Read => "readTimeout",
    }
  }
}

/// Error payload returned when [`ReconnectPolicy::exponential`] receives a `max_delay` smaller
/// than `initial_delay`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("reconnect `maxDelay` ({max:?}) must be >= `initialDelay` ({initial:?})")]
pub struct ReconnectBoundsError {
  initial: Duration,
  max: Duration,
}

impl ReconnectBoundsError {
  /// Creates a new [`ReconnectBoundsError`].
  #[inline(always)]
  pub const fn new(initial: Duration, max: Duration) -> Self {
    Self { initial, max }
  }

  /// Returns the configured initial reconnect delay.
  #[inline(always)]
  pub const fn initial(&self) -> Duration {
    self.initial
  }

  /// Returns the configured maximum reconnect delay.
  #[inline(always)]
  pub const fn max(&self) -> Duration {
    self.max
  }
}

/// Error returned while configuring or resolving [`WsOptions`] or [`ReconnectPolicy`].
#[derive(Debug, thiserror::Error, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum WsOptionsError {
  /// Endpoint URL resolution or validation failed.
  #[error(transparent)]
  Endpoint(#[from] EndpointConfigError),

  /// A custom handshake header name was not a valid HTTP header name.
  #[error("invalid WebSocket handshake header name: {0}")]
  InvalidHeaderName(#[from] InvalidHeaderName),

  /// A custom handshake header value or bearer token was not a valid HTTP header value.
  #[error("invalid WebSocket handshake header value: {0}")]
  InvalidHeaderValue(#[from] InvalidHeaderValue),

  /// A configured timeout duration was zero.
  #[error("`{0}` must be greater than zero")]
  ZeroTimeout(WsTimeoutField),

  /// A configured `User-Agent` string was empty or whitespace-only.
  #[error("`userAgent` must not be empty")]
  EmptyUserAgent,

  /// The configured event channel buffer capacity was zero.
  #[error("`eventBuffer` must be greater than zero")]
  ZeroEventBuffer,

  /// Initial reconnect delay must be greater than zero.
  #[error("reconnect `initialDelay` must be greater than zero")]
  ZeroReconnectDelay,

  /// Maximum reconnect delay was smaller than initial reconnect delay.
  #[error(transparent)]
  InvalidReconnectBounds(#[from] ReconnectBoundsError),
}

/// Deterministic reconnect backoff policy for WebSocket clients.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct ReconnectPolicy {
  enabled: bool,
  initial_delay: Duration,
  max_delay: Duration,
  max_attempts: Option<u32>,
}

impl Default for ReconnectPolicy {
  #[inline(always)]
  fn default() -> Self {
    Self::disabled()
  }
}

impl ReconnectPolicy {
  /// Disables automatic reconnection; disconnects return [`WsError::Closed`](super::WsError::Closed)
  /// or the underlying transport error immediately.
  #[inline(always)]
  pub const fn disabled() -> Self {
    Self {
      enabled: false,
      initial_delay: DEFAULT_RECONNECT_INITIAL_DELAY,
      max_delay: DEFAULT_RECONNECT_MAX_DELAY,
      max_attempts: Some(0),
    }
  }

  /// Creates an exponential backoff policy (`500ms` initial, `30s` cap, unlimited attempts).
  #[inline(always)]
  pub const fn default_exponential() -> Self {
    Self {
      enabled: true,
      initial_delay: DEFAULT_RECONNECT_INITIAL_DELAY,
      max_delay: DEFAULT_RECONNECT_MAX_DELAY,
      max_attempts: None,
    }
  }

  /// Creates a validated exponential backoff reconnect policy.
  ///
  /// - `initial_delay`: delay before reconnect attempt `0` (must be non-zero).
  /// - `max_delay`: upper cap on doubled backoff delays (must be `>= initial_delay`).
  /// - `max_attempts`: optional limit on consecutive reconnect attempts before giving up
  ///   (`None` = retry indefinitely).
  pub fn exponential(
    initial_delay: Duration,
    max_delay: Duration,
    max_attempts: Option<u32>,
  ) -> Result<Self, WsOptionsError> {
    if initial_delay.is_zero() {
      return Err(WsOptionsError::ZeroReconnectDelay);
    }
    if max_delay < initial_delay {
      return Err(ReconnectBoundsError::new(initial_delay, max_delay).into());
    }
    Ok(Self {
      enabled: true,
      initial_delay,
      max_delay,
      max_attempts,
    })
  }

  /// Returns `true` if automatic reconnection is enabled.
  #[inline(always)]
  pub const fn is_enabled(&self) -> bool {
    self.enabled
  }

  /// Returns the initial reconnect delay when enabled.
  #[inline(always)]
  pub const fn initial_delay(&self) -> Option<Duration> {
    if self.enabled {
      Some(self.initial_delay)
    } else {
      None
    }
  }

  /// Returns the maximum reconnect delay cap when enabled.
  #[inline(always)]
  pub const fn max_delay(&self) -> Option<Duration> {
    if self.enabled {
      Some(self.max_delay)
    } else {
      None
    }
  }

  /// Returns the configured maximum consecutive reconnect attempts (`None` = unlimited).
  #[inline(always)]
  pub const fn max_attempts(&self) -> Option<u32> {
    self.max_attempts
  }

  /// Returns the delay to sleep before zero-indexed consecutive reconnect `attempt`, or `None`
  /// if reconnection is disabled or `max_attempts` has been reached.
  #[inline]
  pub fn delay_for_attempt(&self, attempt: u32) -> Option<Duration> {
    if !self.enabled {
      return None;
    }
    if let Some(max) = self.max_attempts
      && attempt >= max
    {
      return None;
    }
    let mult = 1u32.checked_shl(attempt);
    let scaled = mult
      .and_then(|m| self.initial_delay.checked_mul(m))
      .unwrap_or(self.max_delay);
    Some(scaled.min(self.max_delay))
  }
}

/// Composable configuration for constructing Hyperliquid WebSocket clients against
/// official networks, self-hosted HyperCore nodes, or authenticated WebSocket gateways.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WsOptions {
  endpoints: EndpointOptions,
  default_headers: HeaderMap,
  connect_timeout: Option<Duration>,
  read_timeout: Option<Duration>,
  user_agent: Option<SmolStr>,
  reconnect: ReconnectPolicy,
  event_buffer: usize,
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

  /// Creates options wrapping an explicit [`EndpointOptions`].
  #[inline]
  pub fn from_endpoints(endpoints: EndpointOptions) -> Self {
    Self {
      endpoints,
      default_headers: HeaderMap::new(),
      connect_timeout: Some(DEFAULT_CONNECT_TIMEOUT),
      read_timeout: None,
      user_agent: None,
      reconnect: ReconnectPolicy::disabled(),
      event_buffer: DEFAULT_EVENT_BUFFER,
      #[cfg(feature = "serde")]
      session_config: WsSessionConfig::public_default(),
    }
  }

  /// Overrides the resolved WebSocket URL (`ws://` or `wss://`).
  #[must_use]
  #[inline]
  pub fn with_ws_url(mut self, url: impl AsRef<str>) -> Self {
    self.endpoints = self.endpoints.with_ws_url(url);
    self
  }

  /// Inserts a custom HTTP header sent on the WebSocket upgrade handshake request.
  pub fn with_header(
    mut self,
    name: impl TryInto<HeaderName, Error = InvalidHeaderName>,
    value: impl TryInto<HeaderValue, Error = InvalidHeaderValue>,
  ) -> Result<Self, WsOptionsError> {
    let name = name.try_into()?;
    let value = value.try_into()?;
    self.default_headers.insert(name, value);
    Ok(self)
  }

  /// Configures an `Authorization: Bearer <token>` header on the WebSocket handshake request.
  pub fn with_bearer_token(mut self, token: impl AsRef<str>) -> Result<Self, WsOptionsError> {
    let raw = format_smolstr!("Bearer {}", token.as_ref());
    let mut value = HeaderValue::from_str(raw.as_str())?;
    value.set_sensitive(true);
    self.default_headers.insert(AUTHORIZATION, value);
    Ok(self)
  }

  /// Sets a custom `User-Agent` header sent on the WebSocket handshake request.
  #[must_use]
  #[inline]
  pub fn with_user_agent(mut self, user_agent: impl Into<SmolStr>) -> Self {
    self.user_agent = Some(user_agent.into());
    self
  }

  /// Sets the TCP/TLS + WebSocket handshake connection timeout.
  #[must_use]
  #[inline(always)]
  pub const fn with_connect_timeout(mut self, timeout: Duration) -> Self {
    self.connect_timeout = Some(timeout);
    self
  }

  /// Clears the connection timeout (no connect deadline).
  #[must_use]
  #[inline(always)]
  pub const fn without_connect_timeout(mut self) -> Self {
    self.connect_timeout = None;
    self
  }

  /// Sets an upper bound on each synchronous socket read poll interval.
  #[must_use]
  #[inline(always)]
  pub const fn with_read_timeout(mut self, timeout: Duration) -> Self {
    self.read_timeout = Some(timeout);
    self
  }

  /// Sets the automatic reconnect backoff policy.
  #[must_use]
  #[inline(always)]
  pub const fn with_reconnect_policy(mut self, reconnect: ReconnectPolicy) -> Self {
    self.reconnect = reconnect;
    self
  }

  /// Sets the bounded event channel buffer capacity used by async WebSocket clients.
  #[must_use]
  #[inline(always)]
  pub const fn with_event_buffer(mut self, capacity: usize) -> Self {
    self.event_buffer = capacity;
    self
  }

  /// Overrides the underlying Sans-I/O [`WsSessionConfig`].
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[must_use]
  #[inline(always)]
  pub const fn with_session_config(mut self, config: WsSessionConfig) -> Self {
    self.session_config = config;
    self
  }

  /// Returns the nested endpoint options.
  #[inline(always)]
  pub const fn endpoints(&self) -> &EndpointOptions {
    &self.endpoints
  }

  /// Returns a mutable reference to the nested endpoint options.
  #[inline(always)]
  pub fn endpoints_mut(&mut self) -> &mut EndpointOptions {
    &mut self.endpoints
  }

  /// Returns the target Hyperliquid [`Network`].
  #[inline(always)]
  pub const fn network(&self) -> Network {
    self.endpoints.network()
  }

  /// Returns the configured handshake headers.
  #[inline(always)]
  pub const fn default_headers(&self) -> &HeaderMap {
    &self.default_headers
  }

  /// Returns a mutable reference to the configured handshake headers.
  #[inline(always)]
  pub fn default_headers_mut(&mut self) -> &mut HeaderMap {
    &mut self.default_headers
  }

  /// Returns the configured connection/handshake timeout, if any.
  #[inline(always)]
  pub const fn connect_timeout(&self) -> Option<Duration> {
    self.connect_timeout
  }

  /// Returns the configured synchronous read poll timeout cap, if any.
  #[inline(always)]
  pub const fn read_timeout(&self) -> Option<Duration> {
    self.read_timeout
  }

  /// Returns the configured custom `User-Agent` string, if any.
  #[inline(always)]
  pub fn user_agent(&self) -> Option<&str> {
    self.user_agent.as_deref()
  }

  /// Returns the configured reconnect policy.
  #[inline(always)]
  pub const fn reconnect_policy(&self) -> ReconnectPolicy {
    self.reconnect
  }

  /// Returns the configured event buffer capacity.
  #[inline(always)]
  pub const fn event_buffer(&self) -> usize {
    self.event_buffer
  }

  /// Returns the configured Sans-I/O [`WsSessionConfig`].
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[inline(always)]
  pub const fn session_config(&self) -> WsSessionConfig {
    self.session_config
  }

  /// Validates and resolves these options into [`ResolvedWsOptions`].
  pub fn resolve(&self) -> Result<ResolvedWsOptions, WsOptionsError> {
    if let Some(timeout) = self.connect_timeout
      && timeout.is_zero()
    {
      return Err(WsOptionsError::ZeroTimeout(WsTimeoutField::Connect));
    }
    if let Some(timeout) = self.read_timeout
      && timeout.is_zero()
    {
      return Err(WsOptionsError::ZeroTimeout(WsTimeoutField::Read));
    }
    if let Some(ref ua) = self.user_agent {
      if ua.trim().is_empty() {
        return Err(WsOptionsError::EmptyUserAgent);
      }
      HeaderValue::from_str(ua.as_str())?;
    }
    if self.event_buffer == 0 {
      return Err(WsOptionsError::ZeroEventBuffer);
    }

    let endpoints = self.endpoints.resolve()?;

    Ok(ResolvedWsOptions {
      endpoints,
      default_headers: self.default_headers.clone(),
      connect_timeout: self.connect_timeout,
      read_timeout: self.read_timeout,
      user_agent: self.user_agent.clone(),
      reconnect: self.reconnect,
      event_buffer: self.event_buffer,
      #[cfg(feature = "serde")]
      session_config: self.session_config,
    })
  }
}

/// Validated, immutable WebSocket client configuration produced by [`WsOptions::resolve`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedWsOptions {
  endpoints: Endpoints,
  default_headers: HeaderMap,
  connect_timeout: Option<Duration>,
  read_timeout: Option<Duration>,
  user_agent: Option<SmolStr>,
  reconnect: ReconnectPolicy,
  event_buffer: usize,
  #[cfg(feature = "serde")]
  session_config: WsSessionConfig,
}

impl ResolvedWsOptions {
  /// Returns the resolved Hyperliquid [`Endpoints`].
  #[inline(always)]
  pub const fn endpoints(&self) -> &Endpoints {
    &self.endpoints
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
  #[inline(always)]
  pub const fn default_headers(&self) -> &HeaderMap {
    &self.default_headers
  }

  /// Builds the merged HTTP handshake header map (including `User-Agent` if configured and not
  /// explicitly overridden in [`default_headers`](Self::default_headers)).
  pub fn build_handshake_headers(&self) -> HeaderMap {
    let mut headers = self.default_headers.clone();
    if let Some(ref ua) = self.user_agent
      && !headers.contains_key(USER_AGENT)
      && let Ok(val) = HeaderValue::from_str(ua.as_str())
    {
      headers.insert(USER_AGENT, val);
    }
    headers
  }

  /// Returns the connection/handshake timeout, if configured.
  #[inline(always)]
  pub const fn connect_timeout(&self) -> Option<Duration> {
    self.connect_timeout
  }

  /// Returns the synchronous read poll timeout cap, if configured.
  #[inline(always)]
  pub const fn read_timeout(&self) -> Option<Duration> {
    self.read_timeout
  }

  /// Returns the configured `User-Agent` string, if any.
  #[inline(always)]
  pub fn user_agent(&self) -> Option<&str> {
    self.user_agent.as_deref()
  }

  /// Returns the automatic reconnect backoff policy.
  #[inline(always)]
  pub const fn reconnect_policy(&self) -> ReconnectPolicy {
    self.reconnect
  }

  /// Returns the bounded event buffer capacity for async clients.
  #[inline(always)]
  pub const fn event_buffer(&self) -> usize {
    self.event_buffer
  }

  /// Returns the Sans-I/O [`WsSessionConfig`].
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[inline(always)]
  pub const fn session_config(&self) -> WsSessionConfig {
    self.session_config
  }
}
