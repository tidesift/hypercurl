use core::time::Duration;

use ::http::{
  HeaderMap, HeaderName, HeaderValue,
  header::{AUTHORIZATION, InvalidHeaderName, InvalidHeaderValue, USER_AGENT},
};
#[cfg(feature = "serde")]
use hypercurl_proto::ws::WsSessionConfig;
use hypercurl_proto::{EndpointConfigError, EndpointOptions, Endpoints, Network, Url};
use packvec::{Utf8Bytes, format_utf8bytes};
use vitrina::View;

/// Default TCP/TLS + WebSocket handshake timeout (`10` seconds).
pub const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Default bounded event channel capacity for asynchronous WebSocket clients (`1024`).
pub const DEFAULT_EVENT_BUFFER: usize = 1_024;

/// Default initial reconnect delay for [`ReconnectPolicy::default_exponential`] (`500` ms).
pub const DEFAULT_RECONNECT_INITIAL_DELAY: Duration = Duration::from_millis(500);

/// Default maximum reconnect backoff delay for [`ReconnectPolicy::default_exponential`] (`30` s).
pub const DEFAULT_RECONNECT_MAX_DELAY: Duration = Duration::from_secs(30);

/// Identifies which timeout option in [`WsOptions`] was invalid.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[non_exhaustive]
pub enum WsTimeoutField {
  /// TCP/TLS + handshake connection timeout (`connect_timeout`).
  #[view(str = "connectTimeout")]
  Connect,
  /// Maximum single read-poll duration (`read_timeout`).
  #[view(str = "readTimeout")]
  Read,
}

/// Error payload returned when [`ReconnectPolicy::exponential`] receives a `max_delay` smaller
/// than `initial_delay`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[error("reconnect `maxDelay` ({max:?}) must be >= `initialDelay` ({initial:?})")]
pub struct ReconnectBoundsError {
  /// The configured initial reconnect delay.
  initial: Duration,
  /// The configured maximum reconnect delay.
  max: Duration,
}

/// Error returned while configuring or resolving [`WsOptions`] or [`ReconnectPolicy`].
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
pub struct ReconnectPolicy {
  /// Whether automatic reconnection is enabled.
  #[view(get(rename = is_enabled))]
  enabled: bool,
  #[view(skip)]
  initial_delay: Duration,
  #[view(skip)]
  max_delay: Duration,
  /// The configured maximum consecutive reconnect attempts (`None` = unlimited).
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
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(
  new(name = from_endpoints, attrs(inline)),
  get(const, attrs(inline))
)]
pub struct WsOptions {
  /// The nested endpoint options.
  #[view(mut(attrs(inline)))]
  endpoints: EndpointOptions,
  /// The configured handshake headers.
  #[view(
    new(init(value = HeaderMap::new())),
    get(by = ref),
    mut(by = ref, attrs(inline))
  )]
  default_headers: HeaderMap,
  /// The configured connection/handshake timeout, if any.
  #[view(
    new(init(value = Some(DEFAULT_CONNECT_TIMEOUT))),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline)),
    without(const, attrs(inline))
  )]
  connect_timeout: Option<Duration>,
  /// The configured synchronous read poll timeout cap, if any.
  #[view(
    new(init(value = None)),
    option,
    skip(ref, ref_mut),
    with(const, attrs(inline))
  )]
  read_timeout: Option<Duration>,
  /// The configured custom `User-Agent` string, if any.
  #[view(
    new(init(value = None)),
    get(const = false),
    option,
    skip(ref, ref_mut),
    with(into, attrs(inline))
  )]
  user_agent: Option<Utf8Bytes>,
  /// The configured reconnect policy.
  #[view(
    rename = reconnect_policy,
    new(init(value = ReconnectPolicy::disabled())),
    with(const, attrs(inline))
  )]
  reconnect: ReconnectPolicy,
  /// The configured event buffer capacity.
  #[view(
    new(init(value = DEFAULT_EVENT_BUFFER)),
    with(const, attrs(inline))
  )]
  event_buffer: usize,
  /// The configured Sans-I/O [`WsSessionConfig`].
  #[cfg(feature = "serde")]
  #[view(
    new(init(value = WsSessionConfig::public_default())),
    get(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    with(const, attrs(inline, cfg_attr(docsrs, doc(cfg(feature = "serde")))))
  )]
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
    let raw = format_utf8bytes!("Bearer {}", token.as_ref());
    let mut value = HeaderValue::from_str(raw.as_str())?;
    value.set_sensitive(true);
    self.default_headers.insert(AUTHORIZATION, value);
    Ok(self)
  }

  /// Returns the target Hyperliquid [`Network`].
  #[inline(always)]
  pub const fn network(&self) -> Network {
    self.endpoints.network()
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
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
pub struct ResolvedWsOptions {
  /// The resolved Hyperliquid [`Endpoints`].
  endpoints: Endpoints,
  /// The configured custom handshake headers.
  #[view(get(by = ref))]
  default_headers: HeaderMap,
  /// The connection/handshake timeout, if configured.
  connect_timeout: Option<Duration>,
  /// The synchronous read poll timeout cap, if configured.
  read_timeout: Option<Duration>,
  /// The configured `User-Agent` string, if any.
  #[view(get(const = false))]
  user_agent: Option<Utf8Bytes>,
  /// The automatic reconnect backoff policy.
  #[view(rename = reconnect_policy)]
  reconnect: ReconnectPolicy,
  /// The bounded event buffer capacity for async clients.
  event_buffer: usize,
  /// The Sans-I/O [`WsSessionConfig`].
  #[cfg(feature = "serde")]
  #[view(get(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))))]
  session_config: WsSessionConfig,
}

impl ResolvedWsOptions {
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
}
