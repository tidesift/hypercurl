//! WebSocket wire models, Sans-I/O session protocol, and Layer 2 sync/async clients for
//! Hyperliquid Core (`wss://api.hyperliquid.xyz/ws`).
//!
//! This module mirrors [`crate::http`]:
//! - Re-exports all Layer 0 wire models from [`hypercurl_types::ws`] and Layer 1A Sans-I/O
//!   protocol utilities from [`hypercurl_proto::ws`] (`WsSession`, `L2BookState`, codecs, and
//!   optional `deflate` decoders).
//! - Provides Layer 2 configuration ([`WsOptions`], [`ResolvedWsOptions`], [`ReconnectPolicy`]),
//!   errors ([`WsError`]), and transport-agnostic traits ([`SyncWsTransport`],
//!   [`SyncWsConnector`], [`AsyncWsTransport`], [`AsyncWsConnector`]) ready for `tungstenite`,
//!   `tokio-tungstenite`, future `fulmar` WebSocket drivers, or custom backends.
//! - Provides a synchronous blocking `Client` (`feature = "tungstenite"`, zero async runtime)
//!   and an asynchronous actor-driven `AsyncClient` (`feature = "tokio-tungstenite"`).

mod error;
mod options;
mod transport;

#[cfg(feature = "serde")]
mod client;

#[cfg(feature = "tokio-tungstenite")]
mod async_client;

#[cfg(any(feature = "tungstenite", feature = "tokio-tungstenite"))]
mod tls;

/// The official mainnet WebSocket endpoint URL (`wss://api.hyperliquid.xyz/ws`).
pub const OFFICIAL_WS_ENDPOINT: &str = hypercurl_proto::OFFICIAL_MAINNET_WS_URL;

/// The official testnet WebSocket endpoint URL (`wss://api.hyperliquid-testnet.xyz/ws`).
pub const OFFICIAL_WS_TESTNET_ENDPOINT: &str = hypercurl_proto::OFFICIAL_TESTNET_WS_URL;

pub use error::WsError;
pub use hypercurl_proto::ws::*;
pub use hypercurl_types::ws::*;
pub use options::{
  DEFAULT_CONNECT_TIMEOUT, DEFAULT_EVENT_BUFFER, DEFAULT_RECONNECT_INITIAL_DELAY,
  DEFAULT_RECONNECT_MAX_DELAY, ReconnectPolicy, ResolvedWsOptions, WsOptions, WsOptionsError,
  WsTimeoutField,
};
pub use transport::{
  AsyncWsConnector, AsyncWsTransport, BoxWsFuture, SyncWsConnector, SyncWsTransport, WsFrame,
};

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use client::Client;

#[cfg(feature = "tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tungstenite")))]
pub use client::{TungsteniteConnector, TungsteniteTransport, WsClientError};

#[cfg(feature = "tokio-tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tokio-tungstenite")))]
pub use async_client::{
  AsyncClient, AsyncClientHandle, TokioTungsteniteConnector, TokioTungsteniteTransport,
  WsAsyncClientError, WsEventStream,
};

#[cfg(test)]
mod tests;
