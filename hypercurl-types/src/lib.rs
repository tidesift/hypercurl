#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![deny(missing_docs)]

/// The version of this crate, as `Cargo.toml` declares it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

mod decimal;
mod immutable_slice;

pub use decimal::Decimal;
pub use immutable_slice::ImmutableSlice;

/// Error types for parsing and conversions in the Hyperliquid Core API.
pub mod error;

/// The data structures for the Hyperliquid Core API info endpoint.
pub mod info;

/// The data structures for the Hyperliquid Core API exchange endpoint.
pub mod exchange;

/// The data structures for the Hyperliquid Core API explorer endpoint.
pub mod explorer;

/// The data structures for the Hyperliquid Core WebSocket API.
pub mod ws;

mod utils;
