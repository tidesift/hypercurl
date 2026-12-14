#[cfg(feature = "signing")]
use hypercurl_proto::signing::SigningError;
use hypercurl_proto::{DecodeError, EncodeError};
use vitrina::View;

/// Error returned by an HTTP transport adapter executing an
/// [`HttpOperation`](super::HttpOperation).
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum Error<T> {
  /// Encoding the protocol request body failed before any I/O occurred.
  #[error(transparent)]
  Encode(#[from] EncodeError),

  /// Signing an `/exchange` action failed before any I/O occurred.
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "signing"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "signing"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "signing")))))
  )]
  #[error(transparent)]
  Signing(#[from] SigningError),

  /// The underlying HTTP transport failed (DNS, TLS, connection, timeout, or invalid URI).
  #[error(transparent)]
  Transport(T),

  /// Decoding the HTTP response (status check or JSON parsing) failed.
  #[error(transparent)]
  Decode(#[from] DecodeError),
}

impl<T> Error<T> {
  /// Returns the request encoding error if this is [`Error::Encode`].
  #[inline(always)]
  pub const fn as_encode(&self) -> Option<&EncodeError> {
    match self {
      Self::Encode(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the signing error if this is [`Error::Signing`].
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  #[inline(always)]
  pub const fn as_signing(&self) -> Option<&SigningError> {
    match self {
      Self::Signing(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the transport error if this is [`Error::Transport`].
  #[inline(always)]
  pub const fn as_transport(&self) -> Option<&T> {
    match self {
      Self::Transport(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the response decoding error if this is [`Error::Decode`].
  #[inline(always)]
  pub const fn as_decode(&self) -> Option<&DecodeError> {
    match self {
      Self::Decode(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the HTTP status code if this is [`Error::Decode`] containing
  /// [`DecodeError::HttpStatus`].
  #[inline(always)]
  pub const fn status(&self) -> Option<u16> {
    match self {
      Self::Decode(err) => err.status(),
      _ => None,
    }
  }
}
