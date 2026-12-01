use hypercurl_proto::{DecodeError, EncodeError};

/// Error returned by an HTTP transport adapter executing an
/// [`HttpOperation`](super::HttpOperation).
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ClientError<T> {
  /// Encoding the protocol request body failed before any I/O occurred.
  #[error(transparent)]
  Encode(#[from] EncodeError),

  /// The underlying HTTP transport failed (DNS, TLS, connection, timeout, or invalid URI).
  #[error("HTTP transport error: {0}")]
  Transport(T),

  /// Decoding the HTTP response (status check or JSON parsing) failed.
  #[error(transparent)]
  Decode(#[from] DecodeError),
}

impl<T> ClientError<T> {
  /// Returns `true` if this error occurred while encoding the request.
  #[inline(always)]
  pub const fn is_encode(&self) -> bool {
    matches!(self, Self::Encode(_))
  }

  /// Returns `true` if this error came from the underlying HTTP transport.
  #[inline(always)]
  pub const fn is_transport(&self) -> bool {
    matches!(self, Self::Transport(_))
  }

  /// Returns `true` if this error occurred while decoding the response.
  #[inline(always)]
  pub const fn is_decode(&self) -> bool {
    matches!(self, Self::Decode(_))
  }

  /// Returns the request encoding error if this is [`ClientError::Encode`].
  #[inline(always)]
  pub const fn as_encode(&self) -> Option<&EncodeError> {
    match self {
      Self::Encode(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the transport error if this is [`ClientError::Transport`].
  #[inline(always)]
  pub const fn as_transport(&self) -> Option<&T> {
    match self {
      Self::Transport(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the response decoding error if this is [`ClientError::Decode`].
  #[inline(always)]
  pub const fn as_decode(&self) -> Option<&DecodeError> {
    match self {
      Self::Decode(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the HTTP status code if this is [`ClientError::Decode`] containing
  /// [`DecodeError::HttpStatus`].
  #[inline(always)]
  pub const fn status(&self) -> Option<u16> {
    match self {
      Self::Decode(err) => err.status(),
      _ => None,
    }
  }
}
