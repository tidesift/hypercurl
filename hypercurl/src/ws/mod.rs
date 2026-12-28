//! WebSocket wire models, Sans-I/O session protocol, and sync/async clients for
//! Hyperliquid Core (`wss://api.hyperliquid.xyz/ws`).
//!
//! This module mirrors [`crate::http`]:
//! - Re-exports all wire models from [`hypercurl_types::ws`] and Sans-I/O protocol utilities
//!   from [`hypercurl_proto::ws`] (`WsSession`, `L2BookState`, codecs, and optional `deflate`
//!   decoders).
//! - Re-exports transport-agnostic traits and adapters from [`tidecurl_transport::ws`]
//!   ([`SyncWsTransport`], [`SyncWsConnector`], [`AsyncWsTransport`], [`AsyncWsConnector`],
//!   [`WsFrame`], [`ReconnectPolicy`], `TungsteniteConnector`, and `TokioTungsteniteConnector`)
//!   alongside Hyperliquid-aware [`WsOptions`] and [`ResolvedWsOptions`].
//! - Provides a synchronous blocking `Client` (`feature = "tungstenite"`, zero async runtime)
//!   and an asynchronous actor-driven `AsyncClient` (`feature = "tokio-tungstenite"`).

mod error;
mod options;

#[cfg(feature = "serde")]
mod client;

#[cfg(feature = "tokio-tungstenite")]
mod async_client;

/// The official mainnet WebSocket endpoint URL (`wss://api.hyperliquid.xyz/ws`).
pub const OFFICIAL_WS_ENDPOINT: &str = hypercurl_proto::OFFICIAL_MAINNET_WS_URL;

/// The official testnet WebSocket endpoint URL (`wss://api.hyperliquid-testnet.xyz/ws`).
pub const OFFICIAL_WS_TESTNET_ENDPOINT: &str = hypercurl_proto::OFFICIAL_TESTNET_WS_URL;

pub use error::WsError;
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use error::WsPostTransportError;
pub use hypercurl_proto::ws::*;
pub use hypercurl_types::ws::*;
pub use options::{ResolvedWsOptions, WsOptions, WsOptionsError};
#[cfg(any(feature = "tungstenite", feature = "tokio-tungstenite"))]
#[cfg_attr(
  docsrs,
  doc(cfg(any(feature = "tungstenite", feature = "tokio-tungstenite")))
)]
pub use tidecurl_transport::ws::shared_rustls_config;
pub use tidecurl_transport::ws::{
  AsyncWsConnector, AsyncWsTransport, BoxWsFuture, DEFAULT_CONNECT_TIMEOUT, DEFAULT_EVENT_BUFFER,
  DEFAULT_RECONNECT_INITIAL_DELAY, DEFAULT_RECONNECT_MAX_DELAY, ReconnectBoundsError,
  ReconnectPolicy, ResolvedWsConnectOptions, SyncWsConnector, SyncWsTransport, WsConnectOptions,
  WsFrame, WsOptionsError as WsConnectOptionsError, WsTimeoutField,
};
#[cfg(feature = "tokio-tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tokio-tungstenite")))]
pub use tidecurl_transport::ws::{TokioTungsteniteConnector, TokioTungsteniteTransport};
#[cfg(feature = "tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tungstenite")))]
pub use tidecurl_transport::ws::{TungsteniteConnector, TungsteniteTransport};

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use client::Client;

#[cfg(feature = "tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tungstenite")))]
pub use client::WsClientError;

#[cfg(feature = "tokio-tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tokio-tungstenite")))]
pub use async_client::{AsyncClient, AsyncClientHandle, WsAsyncClientError, WsEventStream};

#[cfg(test)]
mod tests;

#[cfg(all(test, feature = "tokio-tungstenite"))]
mod async_tests;
