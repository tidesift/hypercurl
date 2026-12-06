//! Bounded base64 + raw DEFLATE (RFC 1951) decoders for Hyperliquid's compressed WebSocket
//! feeds (`fastAssetCtxs`, `l2`, `pac`, `sac`).

use base64::{Engine as _, engine::general_purpose::STANDARD};
use derive_more::{IsVariant, TryUnwrap, Unwrap};
use hypercurl_types::{
  info::L2Book,
  ws::{WsFastAssetCtxs, WsL2, WsL2Diff, WsPac, WsSac},
};
use miniz_oxide::inflate::{TINFLStatus, decompress_to_vec_with_limit};

use super::limits::DEFAULT_MAX_DECOMPRESSED_BYTES;
use crate::{
  error::DecodeError,
  http::{DefaultJsonCodec, JsonCodec},
};

/// Error returned while base64-decoding, inflating, or JSON-parsing a compressed Hyperliquid
/// WebSocket feed payload.
#[derive(Debug, thiserror::Error, IsVariant)]
#[non_exhaustive]
pub enum WsDecompressError {
  /// Base64 decoding failed.
  #[error("failed to base64-decode compressed WebSocket payload: {0}")]
  Base64(#[from] base64::DecodeError),

  /// Decompressed output exceeded the configured safety byte limit.
  #[error("decompressed WebSocket payload exceeded limit of {max_bytes} bytes")]
  OutputLimitExceeded {
    /// Configured maximum decompressed output size in bytes.
    max_bytes: usize,
  },

  /// Raw DEFLATE (RFC 1951) decompression failed.
  #[error("failed to raw-DEFLATE decompress WebSocket payload: {0}")]
  Deflate(miniz_oxide::inflate::DecompressError),

  /// JSON decoding of the inflated UTF-8 bytes failed.
  #[error("failed to parse decompressed WebSocket JSON payload: {0}")]
  Json(#[from] DecodeError),
}

/// Decoded payload produced from a wire [`WsL2`] frame after inflating any compressed diff.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
pub enum DecodedWsL2 {
  /// Initial L2 book snapshot (`"s"`).
  Snapshot(L2Book),
  /// Incremental L2 book diff (either uncompressed `"u"` or inflated from `"c"`).
  Diff(WsL2Diff),
}

/// Base64-decodes and raw-DEFLATE inflates a compressed Hyperliquid WebSocket payload with an
/// explicit maximum decompressed size in bytes.
///
/// Hyperliquid's compressed WebSocket channels (`fastAssetCtxs`, `l2`, `pac`, `sac`) emit raw
/// RFC 1951 DEFLATE streams with no zlib or gzip framing.
pub fn decompress_raw_deflate_base64_with_limit(
  encoded: &str,
  max_bytes: usize,
) -> Result<Vec<u8>, WsDecompressError> {
  let compressed = STANDARD.decode(encoded.as_bytes())?;
  decompress_to_vec_with_limit(&compressed, max_bytes).map_err(|err| {
    if err.status == TINFLStatus::HasMoreOutput {
      WsDecompressError::OutputLimitExceeded { max_bytes }
    } else {
      WsDecompressError::Deflate(err)
    }
  })
}

/// Base64-decodes and raw-DEFLATE inflates a compressed Hyperliquid WebSocket payload using
/// [`DEFAULT_MAX_DECOMPRESSED_BYTES`] (`16 MiB`).
#[inline]
pub fn decompress_raw_deflate_base64(encoded: &str) -> Result<Vec<u8>, WsDecompressError> {
  decompress_raw_deflate_base64_with_limit(encoded, DEFAULT_MAX_DECOMPRESSED_BYTES)
}

/// Decompresses and decodes a `"channel": "fastAssetCtxs"` payload using explicit [`JsonCodec`] `C`
/// and byte limit `max_bytes`.
pub fn decode_fast_asset_ctxs_with<C: JsonCodec>(
  encoded: &str,
  max_bytes: usize,
) -> Result<WsFastAssetCtxs, WsDecompressError> {
  let bytes = decompress_raw_deflate_base64_with_limit(encoded, max_bytes)?;
  C::from_slice(&bytes).map_err(WsDecompressError::Json)
}

/// Decompresses and decodes a `"channel": "fastAssetCtxs"` payload using [`DefaultJsonCodec`]
/// and [`DEFAULT_MAX_DECOMPRESSED_BYTES`].
#[inline]
pub fn decode_fast_asset_ctxs(encoded: &str) -> Result<WsFastAssetCtxs, WsDecompressError> {
  decode_fast_asset_ctxs_with::<DefaultJsonCodec>(encoded, DEFAULT_MAX_DECOMPRESSED_BYTES)
}

/// Decompresses and decodes a `"channel": "pac"` payload using explicit [`JsonCodec`] `C`
/// and byte limit `max_bytes`.
pub fn decode_pac_with<C: JsonCodec>(
  encoded: &str,
  max_bytes: usize,
) -> Result<WsPac, WsDecompressError> {
  let bytes = decompress_raw_deflate_base64_with_limit(encoded, max_bytes)?;
  C::from_slice(&bytes).map_err(WsDecompressError::Json)
}

/// Decompresses and decodes a `"channel": "pac"` payload using [`DefaultJsonCodec`]
/// and [`DEFAULT_MAX_DECOMPRESSED_BYTES`].
#[inline]
pub fn decode_pac(encoded: &str) -> Result<WsPac, WsDecompressError> {
  decode_pac_with::<DefaultJsonCodec>(encoded, DEFAULT_MAX_DECOMPRESSED_BYTES)
}

/// Decompresses and decodes a `"channel": "sac"` payload using explicit [`JsonCodec`] `C`
/// and byte limit `max_bytes`.
pub fn decode_sac_with<C: JsonCodec>(
  encoded: &str,
  max_bytes: usize,
) -> Result<WsSac, WsDecompressError> {
  let bytes = decompress_raw_deflate_base64_with_limit(encoded, max_bytes)?;
  C::from_slice(&bytes).map_err(WsDecompressError::Json)
}

/// Decompresses and decodes a `"channel": "sac"` payload using [`DefaultJsonCodec`]
/// and [`DEFAULT_MAX_DECOMPRESSED_BYTES`].
#[inline]
pub fn decode_sac(encoded: &str) -> Result<WsSac, WsDecompressError> {
  decode_sac_with::<DefaultJsonCodec>(encoded, DEFAULT_MAX_DECOMPRESSED_BYTES)
}

/// Decompresses and decodes a compressed `"channel": "l2"` diff payload (`WsL2::CompressedDiff`)
/// using explicit [`JsonCodec`] `C` and byte limit `max_bytes`.
pub fn decode_l2_diff_with<C: JsonCodec>(
  encoded: &str,
  max_bytes: usize,
) -> Result<WsL2Diff, WsDecompressError> {
  let bytes = decompress_raw_deflate_base64_with_limit(encoded, max_bytes)?;
  C::from_slice(&bytes).map_err(WsDecompressError::Json)
}

/// Decompresses and decodes a compressed `"channel": "l2"` diff payload using [`DefaultJsonCodec`]
/// and [`DEFAULT_MAX_DECOMPRESSED_BYTES`].
#[inline]
pub fn decode_l2_diff(encoded: &str) -> Result<WsL2Diff, WsDecompressError> {
  decode_l2_diff_with::<DefaultJsonCodec>(encoded, DEFAULT_MAX_DECOMPRESSED_BYTES)
}

/// Decodes any [`WsL2`] wire payload (`Snapshot`, `UncompressedDiff`, or `CompressedDiff`)
/// into a [`DecodedWsL2`] using explicit [`JsonCodec`] `C` and byte limit `max_bytes`.
pub fn decode_l2_with<C: JsonCodec>(
  payload: WsL2,
  max_bytes: usize,
) -> Result<DecodedWsL2, WsDecompressError> {
  match payload {
    WsL2::Snapshot(book) => Ok(DecodedWsL2::Snapshot(book)),
    WsL2::UncompressedDiff(diff) => Ok(DecodedWsL2::Diff(diff)),
    WsL2::CompressedDiff(encoded) => {
      decode_l2_diff_with::<C>(&encoded, max_bytes).map(DecodedWsL2::Diff)
    }
  }
}

/// Decodes any [`WsL2`] wire payload using [`DefaultJsonCodec`] and
/// [`DEFAULT_MAX_DECOMPRESSED_BYTES`].
#[inline]
pub fn decode_l2(payload: WsL2) -> Result<DecodedWsL2, WsDecompressError> {
  decode_l2_with::<DefaultJsonCodec>(payload, DEFAULT_MAX_DECOMPRESSED_BYTES)
}
