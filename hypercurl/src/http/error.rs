#[cfg(feature = "signing")]
use hypercurl_proto::signing::SigningError;
use hypercurl_proto::{DecodeError, EncodeError};
use tidecurl_transport::FailedResponse;
use vitrina::View;

/// Whether a failed HTTP request was handed to the transport.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RequestDisposition {
  /// The request failed locally before it was handed to the transport.
  NotSent,
  /// The request was handed to the transport, but no usable answer was received.
  Unknown,
}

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

  /// Constructing the HTTP request failed before it was handed to the transport.
  #[error(transparent)]
  Request(T),

  /// The underlying HTTP transport failed (DNS, TLS, connection, timeout, or invalid URI).
  #[error(transparent)]
  Transport(T),

  /// Decoding the HTTP response (status check, JSON parsing, or protocol validation) failed.
  ///
  /// Wraps both the [`DecodeError`] and the full [`RawHttpResponse`](super::RawHttpResponse)
  /// inside [`FailedResponse`], preserving the HTTP status, version, headers, and raw body.
  #[error(transparent)]
  Decode(#[from] FailedResponse<DecodeError>),
}

impl<T> Error<T> {
  /// Returns whether the request was handed to the transport.
  ///
  /// An undecodable exchange response is unknown even when an HTTP status was received.
  /// The disposition does not itself authorize retrying a request.
  #[inline]
  pub const fn disposition(&self) -> RequestDisposition {
    match self {
      Self::Encode(_) | Self::Request(_) => RequestDisposition::NotSent,
      #[cfg(feature = "signing")]
      Self::Signing(_) => RequestDisposition::NotSent,
      Self::Transport(_) | Self::Decode(_) => RequestDisposition::Unknown,
    }
  }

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

  /// Returns the transport or local request-construction error, if present.
  #[inline(always)]
  pub const fn as_transport(&self) -> Option<&T> {
    match self {
      Self::Request(err) | Self::Transport(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the failed response and decoding error if this is [`Error::Decode`].
  #[inline(always)]
  pub const fn as_decode(&self) -> Option<&FailedResponse<DecodeError>> {
    match self {
      Self::Decode(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the HTTP status code of the failed response if this is [`Error::Decode`].
  #[inline(always)]
  pub fn status(&self) -> Option<u16> {
    match self {
      Self::Decode(failed) => Some(failed.response().status_code()),
      _ => None,
    }
  }
}
