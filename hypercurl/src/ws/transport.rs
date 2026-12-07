use core::{future::Future, pin::Pin, time::Duration};

use derive_more::{IsVariant, TryUnwrap, Unwrap};

use super::ResolvedWsOptions;

/// Transport-agnostic WebSocket frame exchanged between WebSocket clients and a backing transport
/// (`tungstenite`, `tokio-tungstenite`, future `fulmar-ws`, `fastwebsockets`, or test mocks).
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
pub enum WsFrame {
  /// UTF-8 text message frame (used by all Hyperliquid WebSocket JSON messages).
  Text(String),
  /// Binary message frame.
  Binary(Vec<u8>),
  /// RFC 6455 Ping control frame.
  Ping(Vec<u8>),
  /// RFC 6455 Pong control frame.
  Pong(Vec<u8>),
  /// RFC 6455 Close control frame.
  Close,
}

/// Synchronous WebSocket transport abstraction consumed by `Client` (when the `serde` /
/// `tungstenite` features are enabled) or custom blocking drivers.
pub trait SyncWsTransport {
  /// Transport-specific error type.
  type Error;

  /// Transmits a single WebSocket frame.
  fn send_frame(&mut self, frame: WsFrame) -> Result<(), Self::Error>;

  /// Reads the next WebSocket frame, waiting at most `timeout` if provided.
  ///
  /// Returning `Ok(None)` signals that `timeout` elapsed without a frame so the client driver
  /// can advance `WsSession::handle_timeout` (for keepalive pings, post timeouts, and outbound
  /// rate-limit unblocking).
  fn read_frame(&mut self, timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error>;

  /// Initiates a clean WebSocket close handshake.
  fn close(&mut self) -> Result<(), Self::Error>;
}

/// Factory establishing synchronous [`SyncWsTransport`] connections from [`ResolvedWsOptions`].
pub trait SyncWsConnector {
  /// Connected transport produced by [`connect`](Self::connect).
  type Transport: SyncWsTransport;

  /// Establishes a new synchronous WebSocket connection.
  fn connect(
    &self,
    options: &ResolvedWsOptions,
  ) -> Result<Self::Transport, <Self::Transport as SyncWsTransport>::Error>;
}

/// Boxed `Send` future returned by [`AsyncWsTransport`] and [`AsyncWsConnector`] methods.
pub type BoxWsFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Asynchronous WebSocket transport abstraction consumed by `AsyncClient` (`tokio-tungstenite`),
/// future `fulmar-ws` drivers, or custom async backends.
pub trait AsyncWsTransport: Send {
  /// Transport-specific error type.
  type Error: Send + 'static;

  /// Transmits a single WebSocket frame asynchronously.
  fn send_frame(&mut self, frame: WsFrame) -> BoxWsFuture<'_, Result<(), Self::Error>>;

  /// Reads the next WebSocket frame asynchronously.
  ///
  /// Returning `Ok(None)` signals EOF / clean stream termination.
  fn read_frame(&mut self) -> BoxWsFuture<'_, Result<Option<WsFrame>, Self::Error>>;

  /// Initiates a clean WebSocket close handshake asynchronously.
  fn close(&mut self) -> BoxWsFuture<'_, Result<(), Self::Error>>;
}

/// Factory establishing asynchronous [`AsyncWsTransport`] connections from [`ResolvedWsOptions`].
pub trait AsyncWsConnector: Send + Sync + 'static {
  /// Connected transport produced by [`connect`](Self::connect).
  type Transport: AsyncWsTransport + 'static;

  /// Establishes a new asynchronous WebSocket connection.
  fn connect<'a>(
    &'a self,
    options: &'a ResolvedWsOptions,
  ) -> BoxWsFuture<'a, Result<Self::Transport, <Self::Transport as AsyncWsTransport>::Error>>;
}
