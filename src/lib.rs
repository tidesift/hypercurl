#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![deny(missing_docs)]

/// The version of this crate, as `Cargo.toml` declares it.
///
/// This is the core tier: it needs neither `std` nor `alloc`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

mod decimal;
mod immutable_slice;

pub use decimal::Decimal;
pub use immutable_slice::ImmutableSlice;

/// Error types for parsing and conversions in the Hyperliquid Core API.
pub mod error;

/// The data structures for the hyperliquid core API info.
pub mod info;

/// The data structures for the hyperliquid core API exchange.
pub mod exchange;

/// The http request/response types, client, and related utilities for the hyperliquid core API.
pub mod http;

mod utils;

#[cfg(test)]
mod tests;
