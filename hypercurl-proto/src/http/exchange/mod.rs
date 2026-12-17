//! Typed Sans-I/O HTTP operations for Hyperliquid Core's `POST /exchange` endpoint.

use core::{fmt, hash, marker::PhantomData};

#[cfg(feature = "serde")]
use hypercurl_types::exchange::ExchangeResponse;
use hypercurl_types::exchange::{ExchangeAction, ExchangeRequest, ExchangeResponseData};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{DefaultJsonCodec, EncodedBody, HttpOperation, JsonCodec, encode_json},
  network::EndpointKind,
};

/// Computes Hyperliquid's documented `/exchange` rate-limit weight for a batch of `batch_len`
/// orders/cancels/modifies: `1 + floor(batch_len / 40)`.
#[inline(always)]
pub const fn exchange_batch_weight(batch_len: usize) -> u32 {
  1 + (batch_len / 40) as u32
}

/// Typed `POST /exchange` operation wrapping a signed [`ExchangeRequest<A>`].
///
/// Generic over both the action type `A` (commonly [`ExchangeAction`]) and the expected
/// [`hypercurl_types::exchange::ExchangeResponse`] success payload `D` (defaults
/// to [`ExchangeResponseData`]).
#[derive(View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct ExchangeOp<A, D = ExchangeResponseData> {
  /// The signed request envelope.
  #[view(into(attrs(inline)))]
  request: ExchangeRequest<A>,
  /// The REST rate-limit weight for this operation (e.g., via [`exchange_batch_weight`]).
  #[view(new(init(value = 1)), skip(get), with(const, attrs(inline)))]
  weight: u32,
  #[view(new(init(value = PhantomData)), skip(get))]
  _response: PhantomData<fn() -> D>,
}

impl<A: fmt::Debug, D> fmt::Debug for ExchangeOp<A, D> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("ExchangeOp")
      .field("request", &self.request)
      .field("weight", &self.weight)
      .finish()
  }
}

impl<A: Clone, D> Clone for ExchangeOp<A, D> {
  #[inline]
  fn clone(&self) -> Self {
    Self {
      request: self.request.clone(),
      weight: self.weight,
      _response: PhantomData,
    }
  }
}

impl<A: PartialEq, D> PartialEq for ExchangeOp<A, D> {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.request == other.request && self.weight == other.weight
  }
}

impl<A: Eq, D> Eq for ExchangeOp<A, D> {}

impl<A: hash::Hash, D> hash::Hash for ExchangeOp<A, D> {
  #[inline]
  fn hash<H: hash::Hasher>(&self, state: &mut H) {
    self.request.hash(state);
    self.weight.hash(state);
  }
}

impl<D> ExchangeOp<ExchangeAction, D> {
  /// Creates a signed `POST /exchange` operation for an [`ExchangeAction`], automatically
  /// computing its Hyperliquid batch rate-limit weight (`1 + batch_len / 40`).
  #[inline]
  pub fn for_action(request: ExchangeRequest<ExchangeAction>) -> Self {
    let weight = exchange_batch_weight(request.action().batch_len());
    Self {
      request,
      weight,
      _response: PhantomData,
    }
  }
}

/// Decodes a raw `POST /exchange` HTTP response using explicit [`JsonCodec`] `C`.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[inline]
pub fn decode_exchange_response_with<D, C>(
  status: u16,
  body: &[u8],
) -> Result<ExchangeResponse<D>, DecodeError>
where
  D: serde::de::DeserializeOwned,
  C: JsonCodec,
{
  if !tidecurl_utils::http::is_success_status(status) {
    return Err(DecodeError::http_status(status, body));
  }
  C::from_slice::<ExchangeResponse<D>>(body)
}

/// Decodes a raw `POST /exchange` HTTP response using [`DefaultJsonCodec`].
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[inline]
pub fn decode_exchange_response<D>(
  status: u16,
  body: &[u8],
) -> Result<ExchangeResponse<D>, DecodeError>
where
  D: serde::de::DeserializeOwned,
{
  decode_exchange_response_with::<D, DefaultJsonCodec>(status, body)
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl<A, D> HttpOperation for ExchangeOp<A, D>
where
  A: serde::Serialize,
  D: serde::de::DeserializeOwned,
{
  const ENDPOINT: EndpointKind = EndpointKind::Exchange;
  const WEIGHT: u32 = 1;
  type Output = ExchangeResponse<D>;

  #[inline(always)]
  fn weight(&self) -> u32 {
    self.weight
  }

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_json(&self.request).map(EncodedBody::Owned)
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_exchange_response::<D>(status, body)
  }
}

#[cfg(test)]
mod tests;
