use core::net::SocketAddr;

pub use hypercurl_proto::http::ResponseData;
use vitrina::View;

/// The HTTP response.
#[derive(Debug, Clone, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct Response<D> {
  #[view(skip(get))]
  resp: ::http::Response<ResponseData<D>>,
  /// The remote address of the HTTP response, if available.
  #[view(new(init(value = None)), with(const, attrs(inline)))]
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
  /// Consumes the response and returns the inner response body.
  #[inline(always)]
  pub fn into_data(self) -> ResponseData<D> {
    self.resp.into_body()
  }
}
