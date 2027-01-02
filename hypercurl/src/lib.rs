#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![deny(missing_docs)]

/// The version of this crate, as `Cargo.toml` declares it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Transport-blind Sans-I/O protocol layer for Hyperliquid's Core API.
pub use hypercurl_proto as proto;
/// Pure-Rust EIP-712 & canonical MsgPack signing engine for `/exchange` actions.
#[cfg(feature = "signing")]
#[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
pub use hypercurl_proto::signing;
/// Pure Hyperliquid Core API data models.
pub use hypercurl_types as types;
pub use hypercurl_types::{
  Bytes, Decimal, ImmutableSlice, UnknownMessage, Utf8Bytes, WireWord, error, exchange, explorer,
  info,
};
/// Shared HTTP and WebSocket transport adapters from [`tidecurl_transport`].
pub use tidecurl_transport as transport;

/// The HTTP request/response types, client, and related utilities for the Hyperliquid Core API.
pub mod http;

pub mod ws;

/// Command-line interface (`hypercurl`) for Hyperliquid Core's `/info`, `/exchange`, and
/// `/explorer` endpoints.
#[cfg(feature = "cli")]
#[cfg_attr(docsrs, doc(cfg(feature = "cli")))]
pub mod cli;

#[cfg(test)]
mod tests;
