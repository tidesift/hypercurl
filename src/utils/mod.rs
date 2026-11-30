#[cfg(feature = "serde")]
pub(crate) mod serde;

pub(crate) trait TakeArc<T> {
  fn take_arc(&mut self) -> triomphe::Arc<[T]>;
}

impl<T> TakeArc<T> for triomphe::Arc<[T]> {
  #[inline(always)]
  fn take_arc(&mut self) -> triomphe::Arc<[T]> {
    core::mem::replace(self, triomphe::Arc::from_iter([]))
  }
}
