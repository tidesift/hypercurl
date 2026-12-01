use core::fmt;

/// Error returned while encoding a Hyperliquid protocol request payload.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum EncodeError {
  /// JSON serialization failed.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[error("failed to serialize request body: {0}")]
  Json(#[from] serde_json::Error),

  /// Request parameters violated a protocol invariant before encoding.
  #[error("invalid request: {0}")]
  InvalidInput(&'static str),
}

/// Error returned while decoding a Hyperliquid HTTP response.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum DecodeError {
  /// The server returned a non-success HTTP status code not accepted by the operation.
  #[error("unexpected HTTP status {status}{}", HttpBodyPreview(body))]
  HttpStatus {
    /// HTTP status code returned by the server.
    status: u16,
    /// Raw response body bytes returned alongside the error status.
    body: Vec<u8>,
  },

  /// JSON deserialization of the response body failed.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[error("failed to deserialize response body: {0}")]
  Json(#[from] serde_json::Error),

  /// The response body did not match the expected protocol shape.
  #[error("unexpected response: {0}")]
  UnexpectedResponse(&'static str),
}

impl DecodeError {
  /// Creates an [`DecodeError::HttpStatus`] from a status code and raw response body.
  #[inline]
  pub fn http_status(status: u16, body: impl Into<Vec<u8>>) -> Self {
    Self::HttpStatus {
      status,
      body: body.into(),
    }
  }

  /// Returns the HTTP status code if this is [`DecodeError::HttpStatus`].
  #[inline]
  pub const fn status(&self) -> Option<u16> {
    match self {
      Self::HttpStatus { status, .. } => Some(*status),
      _ => None,
    }
  }

  /// Returns the raw response body bytes if this is [`DecodeError::HttpStatus`].
  #[inline]
  pub fn body(&self) -> Option<&[u8]> {
    match self {
      Self::HttpStatus { body, .. } => Some(body.as_slice()),
      _ => None,
    }
  }

  /// Returns the response body as UTF-8 text if this is [`DecodeError::HttpStatus`] and valid UTF-8.
  #[inline]
  pub fn body_text(&self) -> Option<&str> {
    self.body().and_then(|b| core::str::from_utf8(b).ok())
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
mod tests {
  use super::*;

  #[test]
  fn http_status_error_helpers_and_display() {
    let err = DecodeError::http_status(429, b"rate limit exceeded".to_vec());
    assert_eq!(err.status(), Some(429));
    assert_eq!(err.body(), Some(&b"rate limit exceeded"[..]));
    assert_eq!(err.body_text(), Some("rate limit exceeded"));
    assert_eq!(
      err.to_string(),
      "unexpected HTTP status 429: rate limit exceeded"
    );

    let empty = DecodeError::http_status(502, Vec::new());
    assert_eq!(empty.to_string(), "unexpected HTTP status 502");

    let binary = DecodeError::http_status(500, vec![0xff, 0xfe]);
    assert_eq!(binary.body_text(), None);
    assert_eq!(
      binary.to_string(),
      "unexpected HTTP status 500 (2 non-UTF-8 bytes)"
    );
  }
}
