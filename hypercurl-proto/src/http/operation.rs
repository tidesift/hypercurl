use crate::{
  error::{DecodeError, EncodeError},
  http::EncodedBody,
  network::{EndpointKind, Network},
};

#[cfg(feature = "serde")]
use crate::http::ResponseData;

/// Content-Type header value used by all Hyperliquid Core JSON endpoints.
pub const JSON_CONTENT_TYPE: &str = "application/json";

/// Wire-ready HTTP request produced by an [`HttpOperation`].
///
/// Carries everything an I/O driver (`reqwest`, `ureq`, future Sans-I/O `fulmar`
/// drivers, Browser WASM `fetch()`, Python `httpx`, etc.) needs to execute the request
/// without duplicating Hyperliquid's endpoint routing or JSON serialization.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EncodedRequest {
  endpoint: EndpointKind,
  content_type: &'static str,
  body: EncodedBody,
  weight: u32,
}

impl EncodedRequest {
  /// Creates a new `application/json` request targeting `endpoint`.
  #[inline(always)]
  pub const fn new(endpoint: EndpointKind, body: EncodedBody, weight: u32) -> Self {
    Self {
      endpoint,
      content_type: JSON_CONTENT_TYPE,
      body,
      weight,
    }
  }

  /// Overrides the `Content-Type` header value on this encoded request.
  #[must_use]
  #[inline(always)]
  pub const fn with_content_type(mut self, content_type: &'static str) -> Self {
    self.content_type = content_type;
    self
  }

  /// Returns the target Hyperliquid endpoint (`/info` or `/exchange`).
  #[inline(always)]
  pub const fn endpoint(&self) -> EndpointKind {
    self.endpoint
  }

  /// Returns the HTTP method (`"POST"`).
  #[inline(always)]
  pub const fn method(&self) -> &'static str {
    self.endpoint.method()
  }

  /// Returns the HTTP request path (`"/info"` or `"/exchange"`).
  #[inline(always)]
  pub const fn path(&self) -> &'static str {
    self.endpoint.path()
  }

  /// Returns the official Hyperliquid URL for this request on `network`.
  #[inline(always)]
  pub const fn url(&self, network: Network) -> &'static str {
    network.http_url(self.endpoint)
  }

  /// Returns the `Content-Type` header value.
  #[inline(always)]
  pub const fn content_type(&self) -> &'static str {
    self.content_type
  }

  /// Returns a reference to the encoded request body.
  #[inline(always)]
  pub const fn body(&self) -> &EncodedBody {
    &self.body
  }

  /// Returns the encoded request body bytes.
  #[inline(always)]
  pub fn body_bytes(&self) -> &[u8] {
    self.body.as_bytes()
  }

  /// Consumes this request and returns its encoded body.
  #[inline(always)]
  pub fn into_body(self) -> EncodedBody {
    self.body
  }

  /// Returns the effective REST rate-limit weight of this request.
  #[inline(always)]
  pub const fn weight(&self) -> u32 {
    self.weight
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

/// Checks for a `2xx` HTTP status and decodes `body` via [`ResponseData<T>`].
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[inline]
pub fn decode_response_data<T>(status: u16, body: &[u8]) -> Result<T, DecodeError>
where
  ResponseData<T>: serde::de::DeserializeOwned,
{
  if !(200..=299).contains(&status) {
    return Err(DecodeError::http_status(status, body));
  }
  serde_json::from_slice::<ResponseData<T>>(body)
    .map(ResponseData::into_inner)
    .map_err(DecodeError::from)
}

/// Checks for a `2xx` HTTP status and decodes `body` directly as JSON into `T`.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
#[inline]
pub fn decode_json_response<T>(status: u16, body: &[u8]) -> Result<T, DecodeError>
where
  T: serde::de::DeserializeOwned,
{
  if !(200..=299).contains(&status) {
    return Err(DecodeError::http_status(status, body));
  }
  serde_json::from_slice::<T>(body).map_err(DecodeError::from)
}

/// Raw pre-encoded `/info` operation returning the raw response body bytes.
///
/// Useful for proxies, experimental endpoints, custom codecs, or FFI callers that
/// handle JSON parsing in a host language.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RawInfoOp {
  body: EncodedBody,
  weight: u32,
}

impl RawInfoOp {
  /// Default rate-limit weight assigned to untyped `/info` operations.
  pub const DEFAULT_WEIGHT: u32 = 20;

  /// Creates a raw `/info` operation with the default weight (`20`).
  #[inline]
  pub fn new(body: impl Into<EncodedBody>) -> Self {
    Self {
      body: body.into(),
      weight: Self::DEFAULT_WEIGHT,
    }
  }

  /// Overrides the REST rate-limit weight for this operation.
  #[must_use]
  #[inline(always)]
  pub const fn with_weight(mut self, weight: u32) -> Self {
    self.weight = weight;
    self
  }

  /// Returns a reference to the pre-encoded request body.
  #[inline(always)]
  pub const fn body(&self) -> &EncodedBody {
    &self.body
  }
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
    if !(200..=299).contains(&status) {
      return Err(DecodeError::http_status(status, body));
    }
    Ok(body.to_vec())
  }
}

/// Raw pre-encoded `/exchange` operation returning the raw response body bytes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RawExchangeOp {
  body: EncodedBody,
  weight: u32,
}

impl RawExchangeOp {
  /// Default rate-limit weight assigned to `/exchange` operations.
  pub const DEFAULT_WEIGHT: u32 = 1;

  /// Creates a raw `/exchange` operation with the default weight (`1`).
  #[inline]
  pub fn new(body: impl Into<EncodedBody>) -> Self {
    Self {
      body: body.into(),
      weight: Self::DEFAULT_WEIGHT,
    }
  }

  /// Overrides the REST rate-limit weight for this operation.
  #[must_use]
  #[inline(always)]
  pub const fn with_weight(mut self, weight: u32) -> Self {
    self.weight = weight;
    self
  }

  /// Returns a reference to the pre-encoded request body.
  #[inline(always)]
  pub const fn body(&self) -> &EncodedBody {
    &self.body
  }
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
    if !(200..=299).contains(&status) {
      return Err(DecodeError::http_status(status, body));
    }
    Ok(body.to_vec())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn raw_operations_encode_and_decode() {
    let op = RawInfoOp::new(r#"{"type":"meta"}"#).with_weight(2);
    let req = op.encode_request().unwrap();
    assert_eq!(req.endpoint(), EndpointKind::Info);
    assert_eq!(req.method(), "POST");
    assert_eq!(req.path(), "/info");
    assert_eq!(
      req.url(Network::Mainnet),
      "https://api.hyperliquid.xyz/info"
    );
    assert_eq!(req.content_type(), JSON_CONTENT_TYPE);
    assert_eq!(req.weight(), 2);
    assert_eq!(req.body_bytes(), br#"{"type":"meta"}"#);

    assert_eq!(op.decode_response(200, b"{}").unwrap(), b"{}");
    let err = op.decode_response(429, b"slow down").unwrap_err();
    assert_eq!(err.status(), Some(429));
    assert_eq!(err.body_text(), Some("slow down"));

    let ex = RawExchangeOp::new(b"{}".as_slice());
    fn encode_via_trait<Op: HttpOperation>(op: Op) -> EncodedRequest {
      op.encode_request().unwrap()
    }
    let ex_req = encode_via_trait(&ex);
    assert_eq!(ex_req.endpoint(), EndpointKind::Exchange);
    assert_eq!(ex_req.weight(), 1);
    assert_eq!(ex_req.path(), "/exchange");
    assert_eq!(
      ex_req.url(Network::Testnet),
      "https://api.hyperliquid-testnet.xyz/exchange"
    );
  }
}
