//! Typed Sans-I/O HTTP operations for Hyperliquid Core's `/explorer` endpoint.

use core::{fmt, hash, marker::PhantomData};

use alloy_primitives::{Address, B256};
use hypercurl_types::explorer::{ActionTag, BlockHeight, ExplorerRequest};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{DefaultJsonCodec, EncodedBody, HttpOperation, JsonCodec, RawExplorerOp},
  network::EndpointKind,
};
#[cfg(feature = "serde")]
use hypercurl_types::explorer::{self, ExplorerResponse};

/// Decodes a raw `/explorer` HTTP response using explicit [`JsonCodec`] `C`.
///
/// Handles non-2xx HTTP status errors, HTTP 200 `null` responses (`Ok(None)`), and
/// HTTP 200 `{"type": "error", "message": "..."}` payloads (`Err(DecodeError::Explorer(..))`).
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[inline]
pub fn decode_explorer_envelope_with<A, C>(
  status: u16,
  body: &[u8],
) -> Result<Option<ExplorerResponse<A>>, DecodeError>
where
  A: serde::de::DeserializeOwned,
  C: JsonCodec,
{
  if !tidecurl_utils::http::is_success_status(status) {
    return Err(DecodeError::http_status(status, body));
  }
  match C::from_slice::<Option<ExplorerResponse<A>>>(body)? {
    None => Ok(None),
    Some(ExplorerResponse::Error(err)) => Err(DecodeError::Explorer(err)),
    Some(resp) => Ok(Some(resp)),
  }
}

/// Decodes a raw `/explorer` HTTP response using [`DefaultJsonCodec`].
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[inline]
pub fn decode_explorer_envelope<A>(
  status: u16,
  body: &[u8],
) -> Result<Option<ExplorerResponse<A>>, DecodeError>
where
  A: serde::de::DeserializeOwned,
{
  decode_explorer_envelope_with::<A, DefaultJsonCodec>(status, body)
}

/// Typed `POST /explorer` operation for `blockDetails`.
///
/// Generic over the transaction action payload type `A` (defaults to [`ActionTag`];
/// specify `serde_json::Value` or a custom action type via turbofish).
#[derive(View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct BlockDetails<A = ActionTag> {
  /// The requested L1 block height.
  #[view(new(into))]
  height: BlockHeight,
  #[view(new(init(value = PhantomData)), skip(get))]
  _action: PhantomData<fn() -> A>,
}

impl<A> fmt::Debug for BlockDetails<A> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("BlockDetails")
      .field("height", &self.height)
      .finish()
  }
}

impl<A> Copy for BlockDetails<A> {}

impl<A> Clone for BlockDetails<A> {
  #[inline(always)]
  fn clone(&self) -> Self {
    *self
  }
}

impl<A> PartialEq for BlockDetails<A> {
  #[inline(always)]
  fn eq(&self, other: &Self) -> bool {
    self.height == other.height
  }
}

impl<A> Eq for BlockDetails<A> {}

impl<A> hash::Hash for BlockDetails<A> {
  #[inline(always)]
  fn hash<H: hash::Hasher>(&self, state: &mut H) {
    self.height.hash(state);
  }
}

impl<A> BlockDetails<A> {
  /// Returns the corresponding [`ExplorerRequest`] value.
  #[inline(always)]
  pub fn as_request(&self) -> ExplorerRequest {
    ExplorerRequest::block_details(self.height)
  }
}

impl<A> From<BlockDetails<A>> for ExplorerRequest {
  #[inline(always)]
  fn from(op: BlockDetails<A>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<A> HttpOperation for BlockDetails<A>
where
  A: serde::de::DeserializeOwned,
{
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const WEIGHT: u32 = RawExplorerOp::DEFAULT_WEIGHT;
  type Output = Option<explorer::BlockDetails<A>>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    crate::http::encode_json(&self.as_request()).map(EncodedBody::Owned)
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    match decode_explorer_envelope::<A>(status, body)? {
      None => Ok(None),
      Some(ExplorerResponse::BlockDetails(block)) => Ok(Some(block)),
      Some(_) => Err(DecodeError::UnexpectedResponse(
        "expected `blockDetails` explorer response",
      )),
    }
  }
}

/// Typed `POST /explorer` operation for `txDetails`.
///
/// Generic over the transaction action payload type `A` (defaults to [`ActionTag`]).
#[derive(View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct TxDetails<A = ActionTag> {
  /// The requested transaction hash.
  #[view(get(by = ref))]
  hash: B256,
  #[view(new(init(value = PhantomData)), skip(get))]
  _action: PhantomData<fn() -> A>,
}

impl<A> fmt::Debug for TxDetails<A> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("TxDetails")
      .field("hash", &self.hash)
      .finish()
  }
}

impl<A> Copy for TxDetails<A> {}

impl<A> Clone for TxDetails<A> {
  #[inline(always)]
  fn clone(&self) -> Self {
    *self
  }
}

impl<A> PartialEq for TxDetails<A> {
  #[inline(always)]
  fn eq(&self, other: &Self) -> bool {
    self.hash == other.hash
  }
}

impl<A> Eq for TxDetails<A> {}

impl<A> hash::Hash for TxDetails<A> {
  #[inline(always)]
  fn hash<H: hash::Hasher>(&self, state: &mut H) {
    self.hash.hash(state);
  }
}

impl<A> TxDetails<A> {
  /// Returns the corresponding [`ExplorerRequest`] value.
  #[inline(always)]
  pub const fn as_request(&self) -> ExplorerRequest {
    ExplorerRequest::tx_details(self.hash)
  }
}

impl<A> From<TxDetails<A>> for ExplorerRequest {
  #[inline(always)]
  fn from(op: TxDetails<A>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<A> HttpOperation for TxDetails<A>
where
  A: serde::de::DeserializeOwned,
{
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const WEIGHT: u32 = RawExplorerOp::DEFAULT_WEIGHT;
  type Output = Option<explorer::TxDetails<A>>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    crate::http::encode_json(&self.as_request()).map(EncodedBody::Owned)
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    match decode_explorer_envelope::<A>(status, body)? {
      None => Ok(None),
      Some(ExplorerResponse::TxDetails(tx)) => Ok(Some(*tx)),
      Some(_) => Err(DecodeError::UnexpectedResponse(
        "expected `txDetails` explorer response",
      )),
    }
  }
}

/// Typed `POST /explorer` operation for `userDetails`.
///
/// Generic over the transaction action payload type `A` (defaults to [`ActionTag`]).
#[derive(View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct UserDetails<A = ActionTag> {
  /// The requested user wallet address.
  #[view(get(by = ref))]
  user: Address,
  #[view(new(init(value = PhantomData)), skip(get))]
  _action: PhantomData<fn() -> A>,
}

impl<A> fmt::Debug for UserDetails<A> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("UserDetails")
      .field("user", &self.user)
      .finish()
  }
}

impl<A> Copy for UserDetails<A> {}

impl<A> Clone for UserDetails<A> {
  #[inline(always)]
  fn clone(&self) -> Self {
    *self
  }
}

impl<A> PartialEq for UserDetails<A> {
  #[inline(always)]
  fn eq(&self, other: &Self) -> bool {
    self.user == other.user
  }
}

impl<A> Eq for UserDetails<A> {}

impl<A> hash::Hash for UserDetails<A> {
  #[inline(always)]
  fn hash<H: hash::Hasher>(&self, state: &mut H) {
    self.user.hash(state);
  }
}

impl<A> UserDetails<A> {
  /// Returns the corresponding [`ExplorerRequest`] value.
  #[inline(always)]
  pub const fn as_request(&self) -> ExplorerRequest {
    ExplorerRequest::user_details(self.user)
  }
}

impl<A> From<UserDetails<A>> for ExplorerRequest {
  #[inline(always)]
  fn from(op: UserDetails<A>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<A> HttpOperation for UserDetails<A>
where
  A: serde::de::DeserializeOwned,
{
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const WEIGHT: u32 = RawExplorerOp::DEFAULT_WEIGHT;
  type Output = Option<explorer::UserDetails<A>>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    crate::http::encode_json(&self.as_request()).map(EncodedBody::Owned)
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    match decode_explorer_envelope::<A>(status, body)? {
      None => Ok(None),
      Some(ExplorerResponse::UserDetails(user)) => Ok(Some(user)),
      Some(_) => Err(DecodeError::UnexpectedResponse(
        "expected `userDetails` explorer response",
      )),
    }
  }
}

#[cfg(all(test, feature = "serde"))]
mod tests;
