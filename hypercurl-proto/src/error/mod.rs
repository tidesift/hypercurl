use core::fmt;

use vitrina::View;

/// Error returned while serializing or deserializing JSON payloads.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum JsonError {
  /// Error reported by `serde_json`.
  #[error(transparent)]
  Serde(#[from] serde_json::Error),

  /// Error reported by `sonic-rs`.
  #[cfg(feature = "sonic-rs")]
  #[cfg_attr(docsrs, doc(cfg(feature = "sonic-rs")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "sonic-rs"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "sonic-rs"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "sonic-rs")))))
  )]
  #[error(transparent)]
  Sonic(#[from] sonic_rs::Error),
}

/// Error returned while encoding a Hyperliquid protocol request payload.
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum EncodeError {
  /// JSON serialization failed.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde")))))
  )]
  #[error("failed to serialize request body: {0}")]
  Json(#[from] JsonError),

  /// Request parameters violated a protocol invariant before encoding.
  #[error("invalid request: {0}")]
  InvalidInput(&'static str),
}

#[cfg(feature = "serde")]
impl From<serde_json::Error> for EncodeError {
  #[inline]
  fn from(err: serde_json::Error) -> Self {
    Self::Json(JsonError::Serde(err))
  }
}

#[cfg(feature = "sonic-rs")]
impl From<sonic_rs::Error> for EncodeError {
  #[inline]
  fn from(err: sonic_rs::Error) -> Self {
    Self::Json(JsonError::Sonic(err))
  }
}

/// Non-success HTTP status code and raw response body payload for [`DecodeError::HttpStatus`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[error("unexpected HTTP status {status}{}", HttpBodyPreview(body))]
pub struct HttpStatusError {
  /// The HTTP status code returned by the server.
  status: u16,
  /// The raw response body bytes returned alongside the error status.
  #[view(new(into), into(attrs(inline)))]
  body: Vec<u8>,
}

impl HttpStatusError {
  /// Returns the response body as UTF-8 text if it is valid UTF-8.
  #[inline]
  pub fn body_text(&self) -> Option<&str> {
    core::str::from_utf8(self.body.as_slice()).ok()
  }
}

/// Error returned while decoding a Hyperliquid HTTP response.
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum DecodeError {
  /// The server returned a non-success HTTP status code not accepted by the operation.
  #[error(transparent)]
  HttpStatus(#[from] HttpStatusError),

  /// JSON deserialization of the response body failed.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde")))))
  )]
  #[error("failed to deserialize response body: {0}")]
  Json(#[from] JsonError),

  /// The Hyperliquid `/explorer` RPC returned an application-level error payload
  /// (`{"type": "error", "message": "..."}`).
  #[error("explorer RPC error: {0}")]
  Explorer(#[from] hypercurl_types::explorer::ExplorerError),

  /// The response body did not match the expected protocol shape.
  #[error("unexpected response: {0}")]
  UnexpectedResponse(&'static str),
}

#[cfg(feature = "serde")]
impl From<serde_json::Error> for DecodeError {
  #[inline]
  fn from(err: serde_json::Error) -> Self {
    Self::Json(JsonError::Serde(err))
  }
}

#[cfg(feature = "sonic-rs")]
impl From<sonic_rs::Error> for DecodeError {
  #[inline]
  fn from(err: sonic_rs::Error) -> Self {
    Self::Json(JsonError::Sonic(err))
  }
}

impl DecodeError {
  /// Creates a [`DecodeError::HttpStatus`] from a status code and raw response body.
  #[inline]
  pub fn http_status(status: u16, body: impl Into<Vec<u8>>) -> Self {
    Self::HttpStatus(HttpStatusError::new(status, body))
  }

  /// Returns the HTTP status code if this is [`DecodeError::HttpStatus`].
  #[inline]
  pub const fn status(&self) -> Option<u16> {
    match self {
      Self::HttpStatus(err) => Some(err.status()),
      _ => None,
    }
  }

  /// Returns the raw response body bytes if this is [`DecodeError::HttpStatus`].
  #[inline]
  pub fn body(&self) -> Option<&[u8]> {
    match self {
      Self::HttpStatus(err) => Some(err.body()),
      _ => None,
    }
  }

  /// Returns the response body as UTF-8 text if this is [`DecodeError::HttpStatus`] and valid UTF-8.
  #[inline]
  pub fn body_text(&self) -> Option<&str> {
    match self {
      Self::HttpStatus(err) => err.body_text(),
      _ => None,
    }
  }
}

struct HttpBodyPreview<'a>(&'a [u8]);

impl fmt::Display for HttpBodyPreview<'_> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    if self.0.is_empty() {
      return Ok(());
    }
    const MAX_PREVIEW: usize = 256;
    if let Ok(text) = core::str::from_utf8(self.0) {
      let trimmed = text.trim();
      if trimmed.is_empty() {
        return Ok(());
      }
      if trimmed.len() <= MAX_PREVIEW {
        write!(f, ": {trimmed}")
      } else {
        let mut end = MAX_PREVIEW;
        while end > 0 && !trimmed.is_char_boundary(end) {
          end -= 1;
        }
        write!(f, ": {}...", &trimmed[..end])
      }
    } else {
      write!(f, " ({} non-UTF-8 bytes)", self.0.len())
    }
  }
}

#[cfg(test)]
mod tests;
