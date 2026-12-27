use tidecurl_utils::http::is_success_status;
use vitrina::View;

use crate::{
  endpoints::{Endpoints, Url},
  error::{DecodeError, EncodeError},
  http::EncodedBody,
  network::{EndpointKind, Network},
};

#[cfg(feature = "serde")]
use crate::http::{DefaultJsonCodec, JsonCodec, ResponseData};

/// Content-Type header value used by all Hyperliquid Core JSON endpoints.
pub const JSON_CONTENT_TYPE: &str = tidecurl_utils::CONTENT_TYPE_JSON;

/// Wire-ready HTTP request produced by an [`HttpOperation`].
///
/// Carries everything an I/O driver (`reqwest`, `ureq`, future Sans-I/O `fulmar`
/// drivers, Browser WASM `fetch()`, Python `httpx`, etc.) needs to execute the request
/// without duplicating Hyperliquid's endpoint routing or JSON serialization.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct EncodedRequest {
  /// The target Hyperliquid endpoint (`/info` or `/exchange`).
  endpoint: EndpointKind,
  /// The `Content-Type` header value.
  #[view(new(init(value = JSON_CONTENT_TYPE)), with(const, attrs(inline)))]
  content_type: &'static str,
  /// The encoded request body.
  #[view(
    get(name = body_bytes, type = &[u8], fn = EncodedBody::as_bytes, attrs(inline)),
    into(attrs(inline))
  )]
  body: EncodedBody,
  /// The effective REST rate-limit weight of this request.
  weight: u32,
}

impl EncodedRequest {
  /// Returns the HTTP method (`"POST"`).
  #[inline(always)]
  pub const fn method(&self) -> &'static str {
    self.endpoint.method()
  }

  /// Returns the HTTP request path (`"/info"`, `"/exchange"`, or `"/explorer"`).
  #[inline(always)]
  pub const fn path(&self) -> &'static str {
    self.endpoint.path()
  }

  /// Returns the official Hyperliquid URL for this request on `network`.
  #[inline(always)]
  pub const fn url(&self, network: Network) -> &'static str {
    network.http_url(self.endpoint)
  }

  /// Returns the resolved HTTP [`Url`] for this request using `endpoints`
  /// (supporting privately deployed HyperCore nodes and per-endpoint overrides).
  #[inline(always)]
  pub const fn url_for<'a>(&self, endpoints: &'a Endpoints) -> &'a Url {
    endpoints.http_url(self.endpoint)
  }
}

/// A transport-blind Hyperliquid Core HTTP operation.
///
/// Each concrete operation pairs a Hyperliquid `/info` or `/exchange` request with:
/// - its target [`EndpointKind`] (`Info` or `Exchange`),
/// - its documented REST rate-limit [`WEIGHT`](Self::WEIGHT) (and dynamic [`weight`](Self::weight)),
/// - a wire body encoder ([`encode_body`](Self::encode_body)), and
/// - a wire response decoder ([`decode_response`](Self::decode_response)) that handles HTTP
///   status validation and Hyperliquid-specific wire quirks in one place.
pub trait HttpOperation {
  /// Target Hyperliquid HTTP endpoint (`/info` or `/exchange`).
  const ENDPOINT: EndpointKind;

  /// Base Hyperliquid REST IP rate-limit weight for this operation.
  const WEIGHT: u32;

  /// Typed Rust output returned after decoding the HTTP response.
  type Output;

  /// Effective REST IP rate-limit weight for this specific request instance.
  ///
  /// Defaults to [`Self::WEIGHT`]. Batch operations (such as multi-order `/exchange`
  /// actions) override this to account for batch-size weight scaling.
  #[inline]
  fn weight(&self) -> u32 {
    Self::WEIGHT
  }

  /// Encodes the request payload into wire bytes.
  fn encode_body(&self) -> Result<EncodedBody, EncodeError>;

  /// Builds a complete wire-ready [`EncodedRequest`].
  #[inline]
  fn encode_request(&self) -> Result<EncodedRequest, EncodeError> {
    Ok(EncodedRequest::new(
      Self::ENDPOINT,
      self.encode_body()?,
      self.weight(),
    ))
  }

  /// Decodes the raw HTTP status code and response body bytes into [`Self::Output`].
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError>;
}

impl<T: HttpOperation + ?Sized> HttpOperation for &T {
  const ENDPOINT: EndpointKind = T::ENDPOINT;
  const WEIGHT: u32 = T::WEIGHT;
  type Output = T::Output;

  #[inline]
  fn weight(&self) -> u32 {
    (**self).weight()
  }

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    (**self).encode_body()
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    (**self).decode_response(status, body)
  }
}

/// Checks for a `2xx` HTTP status and decodes `body` via [`ResponseData<T>`] using [`JsonCodec`] `C`.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[inline]
pub fn decode_response_data_with<T, C>(status: u16, body: &[u8]) -> Result<T, DecodeError>
where
  ResponseData<T>: serde::de::DeserializeOwned,
  C: JsonCodec,
{
  if !is_success_status(status) {
    return Err(DecodeError::http_status(status, body));
  }
  C::from_slice::<ResponseData<T>>(body).map(ResponseData::into_inner)
}

/// Checks for a `2xx` HTTP status and decodes `body` via [`ResponseData<T>`] using [`DefaultJsonCodec`].
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[inline]
pub fn decode_response_data<T>(status: u16, body: &[u8]) -> Result<T, DecodeError>
where
  ResponseData<T>: serde::de::DeserializeOwned,
{
  decode_response_data_with::<T, DefaultJsonCodec>(status, body)
}

/// Checks for a `2xx` HTTP status and decodes `body` directly as JSON into `T` using [`JsonCodec`] `C`.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[inline]
pub fn decode_json_response_with<T, C>(status: u16, body: &[u8]) -> Result<T, DecodeError>
where
  T: serde::de::DeserializeOwned,
  C: JsonCodec,
{
  if !is_success_status(status) {
    return Err(DecodeError::http_status(status, body));
  }
  C::from_slice::<T>(body)
}

/// Checks for a `2xx` HTTP status and decodes `body` directly as JSON into `T` using [`DefaultJsonCodec`].
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[inline]
pub fn decode_json_response<T>(status: u16, body: &[u8]) -> Result<T, DecodeError>
where
  T: serde::de::DeserializeOwned,
{
  decode_json_response_with::<T, DefaultJsonCodec>(status, body)
}

/// Raw pre-encoded `/info` operation returning the raw response body bytes.
///
/// Useful for proxies, experimental endpoints, custom codecs, or FFI callers that
/// handle JSON parsing in a host language.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct RawInfoOp {
  /// The pre-encoded request body.
  #[view(new(into))]
  body: EncodedBody,
  /// The REST rate-limit weight for this operation.
  #[view(
    new(init(value = Self::DEFAULT_WEIGHT)),
    skip(get),
    with(const, attrs(inline))
  )]
  weight: u32,
}

impl RawInfoOp {
  /// Default rate-limit weight assigned to untyped `/info` operations.
  pub const DEFAULT_WEIGHT: u32 = 20;
}

impl HttpOperation for RawInfoOp {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = Self::DEFAULT_WEIGHT;
  type Output = Vec<u8>;

  #[inline(always)]
  fn weight(&self) -> u32 {
    self.weight
  }

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    Ok(self.body.clone())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    if !is_success_status(status) {
      return Err(DecodeError::http_status(status, body));
    }
    Ok(body.to_vec())
  }
}

/// Raw pre-encoded `/exchange` operation returning the raw response body bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct RawExchangeOp {
  /// The pre-encoded request body.
  #[view(new(into))]
  body: EncodedBody,
  /// The REST rate-limit weight for this operation.
  #[view(
    new(init(value = Self::DEFAULT_WEIGHT)),
    skip(get),
    with(const, attrs(inline))
  )]
  weight: u32,
}

impl RawExchangeOp {
  /// Default rate-limit weight assigned to `/exchange` operations.
  pub const DEFAULT_WEIGHT: u32 = 1;
}

impl HttpOperation for RawExchangeOp {
  const ENDPOINT: EndpointKind = EndpointKind::Exchange;
  const WEIGHT: u32 = Self::DEFAULT_WEIGHT;
  type Output = Vec<u8>;

  #[inline(always)]
  fn weight(&self) -> u32 {
    self.weight
  }

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    Ok(self.body.clone())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    if !is_success_status(status) {
      return Err(DecodeError::http_status(status, body));
    }
    Ok(body.to_vec())
  }
}

/// Raw pre-encoded `/explorer` operation returning the raw response body bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct RawExplorerOp {
  /// The pre-encoded request body.
  #[view(new(into))]
  body: EncodedBody,
  /// The rate-limit weight for this operation.
  #[view(
    new(init(value = Self::DEFAULT_WEIGHT)),
    skip(get),
    with(const, attrs(inline))
  )]
  weight: u32,
}

impl RawExplorerOp {
  /// Default rate-limit weight assigned to `/explorer` operations.
  pub const DEFAULT_WEIGHT: u32 = 40;
}

impl HttpOperation for RawExplorerOp {
  const ENDPOINT: EndpointKind = EndpointKind::Explorer;
  const WEIGHT: u32 = Self::DEFAULT_WEIGHT;
  type Output = Vec<u8>;

  #[inline(always)]
  fn weight(&self) -> u32 {
    self.weight
  }

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    Ok(self.body.clone())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    if !is_success_status(status) {
      return Err(DecodeError::http_status(status, body));
    }
    Ok(body.to_vec())
  }
}

#[cfg(test)]
mod tests;
