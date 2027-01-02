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
pub use packvec::Utf8Bytes;
pub use tidecurl_utils::{Bytes, UnknownMessage, WireWord};

#[cfg(all(feature = "serde", not(feature = "strict-serde")))]
#[inline]
pub(crate) fn bytes_from_vec(v: Vec<u8>) -> Bytes {
  #[cfg(target_has_atomic = "ptr")]
  {
    Bytes::from(v)
  }
  #[cfg(not(target_has_atomic = "ptr"))]
  {
    Bytes::copy_from_slice(v.as_slice())
  }
}

#[inline]
pub(crate) fn utf8_from_string(s: String) -> Utf8Bytes {
  #[cfg(target_has_atomic = "ptr")]
  {
    Utf8Bytes::from(s)
  }
  #[cfg(not(target_has_atomic = "ptr"))]
  {
    Utf8Bytes::copy_from_str(s.as_str())
  }
}

pub(crate) trait IntoUtf8Bytes: AsRef<str> {
  fn into_utf8_bytes(self) -> Utf8Bytes;
}

impl IntoUtf8Bytes for &str {
  #[inline(always)]
  fn into_utf8_bytes(self) -> Utf8Bytes {
    Utf8Bytes::copy_from_str(self)
  }
}

impl IntoUtf8Bytes for Utf8Bytes {
  #[inline(always)]
  fn into_utf8_bytes(self) -> Utf8Bytes {
    self
  }
}

impl IntoUtf8Bytes for String {
  #[inline(always)]
  fn into_utf8_bytes(self) -> Utf8Bytes {
    utf8_from_string(self)
  }
}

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

#[cfg(test)]
mod tests;
