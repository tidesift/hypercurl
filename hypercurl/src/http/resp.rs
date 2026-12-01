use core::net::SocketAddr;

pub use hypercurl_proto::http::ResponseData;

/// The HTTP response.
#[derive(Debug, Clone)]
pub struct Response<D> {
  resp: ::http::Response<ResponseData<D>>,
  remote_addr: Option<SocketAddr>,
}

impl<D> From<Response<D>> for ::http::Response<ResponseData<D>> {
  #[inline(always)]
  fn from(resp: Response<D>) -> Self {
    resp.resp
  }
}

impl<D> core::ops::Deref for Response<D> {
  type Target = ::http::Response<ResponseData<D>>;

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    &self.resp
  }
}

impl<D> core::ops::DerefMut for Response<D> {
  #[inline(always)]
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.resp
  }
}

impl<D> AsRef<::http::Response<ResponseData<D>>> for Response<D> {
  #[inline(always)]
  fn as_ref(&self) -> &::http::Response<ResponseData<D>> {
    &self.resp
  }
}

impl<D> AsMut<::http::Response<ResponseData<D>>> for Response<D> {
  #[inline(always)]
  fn as_mut(&mut self) -> &mut ::http::Response<ResponseData<D>> {
    &mut self.resp
  }
}

impl<D> AsRef<D> for Response<D> {
  #[inline(always)]
  fn as_ref(&self) -> &D {
    self.resp.body().as_inner()
  }
}

impl<D> AsMut<D> for Response<D> {
  #[inline(always)]
  fn as_mut(&mut self) -> &mut D {
    self.resp.body_mut().as_inner_mut()
  }
}

impl<D> Response<D> {
  /// Creates a new `Response` from an [`::http::Response<ResponseData<D>>`].
  #[inline(always)]
  pub const fn new(resp: ::http::Response<ResponseData<D>>) -> Self {
    Self {
      remote_addr: None,
      resp,
    }
  }

  /// Returns the remote address of the HTTP response, if available.
  #[inline(always)]
  pub const fn remote_addr(&self) -> Option<SocketAddr> {
    self.remote_addr
  }

  /// Sets the remote address on this response.
  #[must_use]
  #[inline(always)]
  pub const fn with_remote_addr(mut self, remote_addr: Option<SocketAddr>) -> Self {
    self.remote_addr = remote_addr;
    self
  }

  /// Consumes the response and returns the inner response body.
  #[inline(always)]
  pub fn into_data(self) -> ResponseData<D> {
    self.resp.into_body()
  }
}
