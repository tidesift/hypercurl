#[cfg(feature = "signing")]
use hypercurl_proto::signing::SigningError;
#[cfg(feature = "deflate")]
use hypercurl_proto::ws::WsDecompressError;
#[cfg(feature = "serde")]
use hypercurl_proto::ws::{WsPostDecodeError, WsPostFailure, WsSessionError};
use vitrina::View;

use super::WsOptionsError;

/// A direct post submission failed while writing a frame to the transport.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[derive(Debug, thiserror::Error)]
#[error("{failure}: {cause}")]
pub struct WsPostTransportError<T> {
  failure: WsPostFailure,
  cause: T,
}

#[cfg(feature = "serde")]
impl<T> WsPostTransportError<T> {
  pub(crate) fn new(failure: WsPostFailure, cause: T) -> Self {
    Self { failure, cause }
  }

  /// Returns the initiating post's ID and disposition.
  pub const fn failure(&self) -> &WsPostFailure {
    &self.failure
  }

  /// Returns the original transport error.
  pub const fn cause(&self) -> &T {
    &self.cause
  }

  fn into_parts(self) -> (WsPostFailure, T) {
    (self.failure, self.cause)
  }
}

/// Error returned by a WebSocket client or transport adapter.
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsError<T> {
  /// Client or endpoint configuration validation failed.
  #[error(transparent)]
  Options(#[from] WsOptionsError),

  /// Sans-I/O [`WsSession`](hypercurl_proto::ws::WsSession) state or wire error.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde")))))
  )]
  #[error(transparent)]
  Session(#[from] WsSessionError),

  /// Decoding a correlated `"channel": "post"` response into an `HttpOperation::Output` failed.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde")))))
  )]
  #[error(transparent)]
  PostDecode(#[from] WsPostDecodeError),

  /// Inflating or decoding a compressed WebSocket feed payload failed.
  #[cfg(feature = "deflate")]
  #[cfg_attr(docsrs, doc(cfg(feature = "deflate")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "deflate"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "deflate"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "deflate")))))
  )]
  #[error(transparent)]
  Decompress(#[from] WsDecompressError),

  /// Signing an `/exchange` action failed before transmission.
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "signing"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "signing"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "signing")))))
  )]
  #[error(transparent)]
  Signing(#[from] SigningError),

  /// Building the HTTP WebSocket upgrade handshake request failed.
  #[error("failed to build WebSocket handshake request: {0}")]
  InvalidHandshakeRequest(#[from] ::http::Error),

  /// Underlying WebSocket transport failure (DNS, TCP, TLS, handshake, or I/O).
  #[error(transparent)]
  Transport(T),

  /// A post submission failed during a direct write, retaining its ID, disposition and cause.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde")))))
  )]
  #[error(transparent)]
  PostTransport(WsPostTransportError<T>),

  /// The WebSocket connection closed and reconnection is disabled or exhausted.
  #[error("WebSocket connection closed")]
  Closed,

  /// An inflight `"method": "post"` request failed due to timeout or disconnect.
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[view(
    is(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde"))))),
    try_unwrap(attrs(cfg_attr(docsrs, doc(cfg(feature = "serde")))))
  )]
  #[error(transparent)]
  PostFailed(#[from] WsPostFailure),
}

impl<T> WsError<T> {
  /// Returns the configuration error if this is [`WsError::Options`].
  #[inline(always)]
  pub const fn as_options(&self) -> Option<&WsOptionsError> {
    match self {
      Self::Options(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the session error if this is [`WsError::Session`].
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[inline(always)]
  pub const fn as_session(&self) -> Option<&WsSessionError> {
    match self {
      Self::Session(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the post decode error if this is [`WsError::PostDecode`].
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[inline(always)]
  pub const fn as_post_decode(&self) -> Option<&WsPostDecodeError> {
    match self {
      Self::PostDecode(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the decompression error if this is [`WsError::Decompress`].
  #[cfg(feature = "deflate")]
  #[cfg_attr(docsrs, doc(cfg(feature = "deflate")))]
  #[inline(always)]
  pub const fn as_decompress(&self) -> Option<&WsDecompressError> {
    match self {
      Self::Decompress(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the signing error if this is [`WsError::Signing`].
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  #[inline(always)]
  pub const fn as_signing(&self) -> Option<&SigningError> {
    match self {
      Self::Signing(err) => Some(err),
      _ => None,
    }
  }

  /// Returns the underlying transport error if this is [`WsError::Transport`].
  #[inline(always)]
  pub const fn as_transport(&self) -> Option<&T> {
    match self {
      Self::Transport(err) => Some(err),
      #[cfg(feature = "serde")]
      Self::PostTransport(err) => Some(err.cause()),
      _ => None,
    }
  }

  /// Returns the local post failure details if this is [`WsError::PostFailed`].
  #[cfg(feature = "serde")]
  #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
  #[inline(always)]
  pub const fn as_post_failed(&self) -> Option<&WsPostFailure> {
    match self {
      Self::PostFailed(failure) => Some(failure),
      Self::PostTransport(err) => Some(err.failure()),
      _ => None,
    }
  }

  /// Transforms the inner transport error type `T` into `U`.
  pub fn map_transport<U>(self, f: impl FnOnce(T) -> U) -> WsError<U> {
    match self {
      Self::Options(err) => WsError::Options(err),
      #[cfg(feature = "serde")]
      Self::Session(err) => WsError::Session(err),
      #[cfg(feature = "serde")]
      Self::PostDecode(err) => WsError::PostDecode(err),
      #[cfg(feature = "deflate")]
      Self::Decompress(err) => WsError::Decompress(err),
      #[cfg(feature = "signing")]
      Self::Signing(err) => WsError::Signing(err),
      Self::InvalidHandshakeRequest(err) => WsError::InvalidHandshakeRequest(err),
      Self::Transport(err) => WsError::Transport(f(err)),
      #[cfg(feature = "serde")]
      Self::PostTransport(err) => {
        let (failure, cause) = err.into_parts();
        WsError::PostTransport(WsPostTransportError::new(failure, f(cause)))
      }
      Self::Closed => WsError::Closed,
      #[cfg(feature = "serde")]
      Self::PostFailed(failure) => WsError::PostFailed(failure),
    }
  }
}

impl<T> From<tidecurl_transport::WsOptionsError> for WsError<T> {
  #[inline]
  fn from(err: tidecurl_transport::WsOptionsError) -> Self {
    Self::Options(WsOptionsError::Connect(err))
  }
}
