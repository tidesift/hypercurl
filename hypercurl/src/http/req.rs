use ::http::{HeaderName, HeaderValue, Method, Uri};

pub use hypercurl_proto::http::{Json, RawJson, RequestData};

/// The HTTP request wrapper, symmetric to [`Response`](super::Response).
///
/// Wraps an [`::http::Request<RequestData<B>>`] so callers (including users running
/// self-hosted Hyperliquid nodes or custom proxies) can customize headers, URI,
/// method, extensions, and request body before sending.
#[derive(Debug, Clone)]
pub struct Request<B> {
  req: ::http::Request<RequestData<B>>,
}

impl<B> From<::http::Request<RequestData<B>>> for Request<B> {
  #[inline(always)]
  fn from(req: ::http::Request<RequestData<B>>) -> Self {
    Self { req }
  }
}

impl<B> From<Request<B>> for ::http::Request<RequestData<B>> {
  #[inline(always)]
  fn from(req: Request<B>) -> Self {
    req.req
  }
}

impl<B> core::ops::Deref for Request<B> {
  type Target = ::http::Request<RequestData<B>>;

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    &self.req
  }
}

impl<B> core::ops::DerefMut for Request<B> {
  #[inline(always)]
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.req
  }
}

impl<B> AsRef<::http::Request<RequestData<B>>> for Request<B> {
  #[inline(always)]
  fn as_ref(&self) -> &::http::Request<RequestData<B>> {
    &self.req
  }
}

impl<B> AsMut<::http::Request<RequestData<B>>> for Request<B> {
  #[inline(always)]
  fn as_mut(&mut self) -> &mut ::http::Request<RequestData<B>> {
    &mut self.req
  }
}

impl<B> AsRef<B> for Request<B> {
  #[inline(always)]
  fn as_ref(&self) -> &B {
    self.req.body().as_inner()
  }
}

impl<B> AsMut<B> for Request<B> {
  #[inline(always)]
  fn as_mut(&mut self) -> &mut B {
    self.req.body_mut().as_inner_mut()
  }
}

impl<B> Request<B> {
  /// Creates a new HTTP `POST` request with the given payload.
  ///
  /// The URI defaults to empty/relative so that an HTTP client sends the request
  /// to its configured endpoint URL unless overridden via [`with_uri`](Self::with_uri)
  /// or `uri_mut()`.
  #[inline]
  pub fn post(data: B) -> Self {
    let mut req = ::http::Request::new(RequestData::new(data));
    *req.method_mut() = Method::POST;
    Self { req }
  }

  /// Creates a `Request` from a pre-built [`::http::Request<RequestData<B>>`].
  #[inline(always)]
  pub const fn from_http(req: ::http::Request<RequestData<B>>) -> Self {
    Self { req }
  }

  /// Sets a custom URI on this request, overriding the client's default endpoint URL.
  #[must_use]
  #[inline]
  pub fn with_uri(mut self, uri: Uri) -> Self {
    *self.req.uri_mut() = uri;
    self
  }

  /// Inserts an HTTP header on this request (e.g., auth tokens for self-hosted nodes or gateways).
  #[must_use]
  #[inline]
  pub fn with_header(mut self, name: HeaderName, value: HeaderValue) -> Self {
    self.req.headers_mut().insert(name, value);
    self
  }

  /// Consumes the request and returns the wrapped [`RequestData`].
  #[inline(always)]
  pub fn into_data(self) -> RequestData<B> {
    self.req.into_body()
  }

  /// Consumes the request and returns the inner payload.
  #[inline(always)]
  pub fn into_inner(self) -> B {
    self.req.into_body().into_inner()
  }

  /// Maps the inner request payload to a new value while preserving HTTP parts (URI, headers, method, extensions).
  #[inline]
  pub fn map_data<F, U>(self, f: F) -> Request<U>
  where
    F: FnOnce(B) -> U,
  {
    let req = self.req.map(|data| RequestData::new(f(data.into_inner())));
    Request { req }
  }
}

impl<T> Request<Json<T>> {
  /// Creates a new HTTP `POST` request whose body is an arbitrary JSON-serializable payload.
  #[inline]
  pub fn json(data: T) -> Self {
    Self::post(Json(data))
  }
}

impl<B> Request<RawJson<B>> {
  /// Creates a new HTTP `POST` request whose body is a pre-encoded raw JSON payload.
  #[inline]
  pub fn raw(body: B) -> Self {
    Self::post(RawJson(body))
  }
}
