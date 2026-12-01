use serde::{Serialize, de::DeserializeOwned};

use crate::error::{DecodeError, EncodeError};

/// Pluggable JSON wire codec used by [`HttpOperation`](super::HttpOperation) encoders and decoders.
///
/// By default the crate uses [`SerdeJson`] (portable, pure safe Rust, full `wasm32` support).
/// Enabling the optional `sonic-rs` feature exposes [`SonicJson`] and switches
/// [`DefaultJsonCodec`] to it on non-Miri targets.
pub trait JsonCodec {
  /// Encodes `value` into compact UTF-8 JSON bytes.
  fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, EncodeError>;

  /// Decodes UTF-8 JSON bytes from `body` into `T`.
  fn from_slice<T: DeserializeOwned>(body: &[u8]) -> Result<T, DecodeError>;
}

/// Default portable JSON codec backed by `serde_json`.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct SerdeJson;

impl JsonCodec for SerdeJson {
  #[inline]
  fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, EncodeError> {
    serde_json::to_vec(value).map_err(EncodeError::from)
  }

  #[inline]
  fn from_slice<T: DeserializeOwned>(body: &[u8]) -> Result<T, DecodeError> {
    serde_json::from_slice(body).map_err(DecodeError::from)
  }
}

/// Optional SIMD-accelerated JSON codec backed by `sonic-rs`.
#[cfg(feature = "sonic-rs")]
#[cfg_attr(docsrs, doc(cfg(feature = "sonic-rs")))]
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct SonicJson;

#[cfg(feature = "sonic-rs")]
impl JsonCodec for SonicJson {
  #[inline]
  fn to_vec<T: Serialize + ?Sized>(value: &T) -> Result<Vec<u8>, EncodeError> {
    sonic_rs::to_vec(value).map_err(EncodeError::from)
  }

  #[inline]
  fn from_slice<T: DeserializeOwned>(body: &[u8]) -> Result<T, DecodeError> {
    sonic_rs::from_slice(body).map_err(DecodeError::from)
  }
}

/// Active default JSON codec selected by crate features.
///
/// Resolves to [`SonicJson`] when `feature = "sonic-rs"` is enabled (except under Miri,
/// where [`SerdeJson`] is retained for strict-provenance compatibility), and [`SerdeJson`]
/// otherwise.
#[cfg(all(feature = "sonic-rs", not(miri)))]
pub type DefaultJsonCodec = SonicJson;

/// Active default JSON codec selected by crate features.
///
/// Resolves to [`SerdeJson`] unless `feature = "sonic-rs"` is enabled (or under Miri).
#[cfg(any(not(feature = "sonic-rs"), miri))]
pub type DefaultJsonCodec = SerdeJson;

/// Encodes `value` into JSON bytes using the explicit [`JsonCodec`] `C`.
#[inline]
pub fn encode_json_with<T, C>(value: &T) -> Result<Vec<u8>, EncodeError>
where
  T: Serialize + ?Sized,
  C: JsonCodec,
{
  C::to_vec(value)
}

/// Encodes `value` into JSON bytes using [`DefaultJsonCodec`].
#[inline]
pub fn encode_json<T>(value: &T) -> Result<Vec<u8>, EncodeError>
where
  T: Serialize + ?Sized,
{
  DefaultJsonCodec::to_vec(value)
}

/// Decodes `body` JSON bytes into `T` using the explicit [`JsonCodec`] `C`.
#[inline]
pub fn decode_json_with<T, C>(body: &[u8]) -> Result<T, DecodeError>
where
  T: DeserializeOwned,
  C: JsonCodec,
{
  C::from_slice(body)
}

/// Decodes `body` JSON bytes into `T` using [`DefaultJsonCodec`].
#[inline]
pub fn decode_json<T>(body: &[u8]) -> Result<T, DecodeError>
where
  T: DeserializeOwned,
{
  DefaultJsonCodec::from_slice(body)
}

#[cfg(test)]
mod tests;
