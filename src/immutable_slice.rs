use core::{
  borrow::Borrow,
  cmp::Ordering,
  fmt,
  hash::{Hash, Hasher},
  marker::PhantomData,
  mem::ManuallyDrop,
  num::NonZeroUsize,
  ops::{Deref, Index},
  panic::{RefUnwindSafe, UnwindSafe},
  ptr::NonNull,
};

use triomphe::ThinArc;

/// Tagged non-null sentinel representing an empty slice without heap allocation.
///
/// Every live `triomphe::ThinArc<(), T>` allocation begins with `ArcInner`'s `AtomicUsize`
/// reference count, so its address is aligned to at least `align_of::<usize>() >= 2` and can
/// never equal `1`.
const EMPTY_SENTINEL: NonNull<()> = NonNull::without_provenance(NonZeroUsize::MIN);

/// A compact, reference-counted, immutable slice backed by a thin pointer.
///
/// - Occupies a single pointer word (`size_of::<ImmutableSlice<T>>() == size_of::<usize>()`).
/// - Preserves null-pointer niche optimization (`size_of::<Option<ImmutableSlice<T>>>() == size_of::<usize>()`).
/// - Represents empty slices with zero heap allocation and zero atomic operations.
/// - Cloning a non-empty slice is `O(1)` (an atomic reference-count increment).
#[repr(transparent)]
pub struct ImmutableSlice<T> {
  ptr: NonNull<()>,
  _marker: PhantomData<ThinArc<(), T>>,
}

// SAFETY: Matches `triomphe::ThinArc<(), T>`:
// - `Send`: moving an `ImmutableSlice<T>` across threads may drop `T` on another thread and
//   share reads with clones on other threads, requiring `T: Send + Sync`.
// - `Sync`: sharing `&ImmutableSlice<T>` allows cloning to another thread and reading `&[T]`
//   concurrently, requiring `T: Send + Sync`.
unsafe impl<T: Send + Sync> Send for ImmutableSlice<T> {}
unsafe impl<T: Send + Sync> Sync for ImmutableSlice<T> {}

impl<T: RefUnwindSafe> UnwindSafe for ImmutableSlice<T> {}
impl<T: RefUnwindSafe> RefUnwindSafe for ImmutableSlice<T> {}

impl<T> ImmutableSlice<T> {
  /// Creates an empty `ImmutableSlice` without allocating.
  #[inline(always)]
  pub const fn new() -> Self {
    Self {
      ptr: EMPTY_SENTINEL,
      _marker: PhantomData,
    }
  }

  /// Creates an `ImmutableSlice` from an exact-size iterator.
  ///
  /// Does not allocate when the iterator is empty.
  #[inline]
  pub fn from_exact_iter<I>(iter: I) -> Self
  where
    I: IntoIterator<Item = T>,
    I::IntoIter: ExactSizeIterator,
  {
    let iter = iter.into_iter();
    if iter.len() == 0 {
      Self::new()
    } else {
      Self::from_thin_arc(ThinArc::from_header_and_iter((), iter))
    }
  }

  /// Creates an `ImmutableSlice` by cloning the elements of `slice`.
  ///
  /// Does not allocate when `slice` is empty.
  #[inline]
  pub fn from_slice(slice: &[T]) -> Self
  where
    T: Clone,
  {
    if slice.is_empty() {
      Self::new()
    } else {
      Self::from_thin_arc(ThinArc::from_header_and_iter((), slice.iter().cloned()))
    }
  }

  #[inline]
  fn from_thin_arc(arc: ThinArc<(), T>) -> Self {
    const {
      assert!(core::mem::align_of::<usize>() >= 2);
    }

    if arc.slice.is_empty() {
      return Self::new();
    }

    let raw = ThinArc::into_raw(arc).cast::<()>().cast_mut();
    // SAFETY: `ThinArc::into_raw` returns a non-null heap pointer aligned to at least
    // `align_of::<usize>() >= 2`, so its address is non-zero and never `1`.
    let ptr = unsafe { NonNull::new_unchecked(raw) };
    debug_assert_ne!(ptr.addr(), NonZeroUsize::MIN);
    Self {
      ptr,
      _marker: PhantomData,
    }
  }

  /// Returns `true` if the slice contains no elements.
  ///
  /// Does not dereference the heap allocation.
  #[inline(always)]
  pub fn is_empty(&self) -> bool {
    self.ptr.addr() == NonZeroUsize::MIN
  }

  /// Returns the underlying slice.
  #[inline(always)]
  pub fn as_slice(&self) -> &[T] {
    if self.is_empty() {
      &[]
    } else {
      // SAFETY: When `self.ptr` is not `EMPTY_SENTINEL`, it is a live raw pointer previously
      // returned by `ThinArc::<(), T>::into_raw` and owned by `self`. Wrapping in
      // `ManuallyDrop` avoids decrementing the refcount, and `&arc.slice` borrows directly
      // from the heap allocation that remains valid for at least the lifetime of `&self`.
      let arc = ManuallyDrop::new(unsafe { ThinArc::<(), T>::from_raw(self.ptr.as_ptr().cast()) });
      let slice: *const [T] = &arc.slice;
      unsafe { &*slice }
    }
  }

  /// Returns the number of elements in the slice.
  #[inline(always)]
  pub fn len(&self) -> usize {
    self.as_slice().len()
  }

  /// Returns an iterator over the elements of the slice.
  #[inline(always)]
  pub fn iter(&self) -> core::slice::Iter<'_, T> {
    self.as_slice().iter()
  }

  /// Replaces `self` with an empty slice without allocating and returns the previous value.
  #[inline(always)]
  pub fn take(&mut self) -> Self {
    core::mem::take(self)
  }

  /// Returns the number of strong references to the backing allocation, or `0` for an empty slice.
  #[inline]
  pub fn strong_count(&self) -> usize {
    if self.is_empty() {
      0
    } else {
      // SAFETY: `self.ptr` is a live `ThinArc<(), T>` raw pointer owned by `self`.
      let arc = ManuallyDrop::new(unsafe { ThinArc::<(), T>::from_raw(self.ptr.as_ptr().cast()) });
      ThinArc::strong_count(&arc)
    }
  }
}

impl<T> Default for ImmutableSlice<T> {
  #[inline(always)]
  fn default() -> Self {
    Self::new()
  }
}

impl<T> Clone for ImmutableSlice<T> {
  #[inline]
  fn clone(&self) -> Self {
    if self.is_empty() {
      Self::new()
    } else {
      // SAFETY: `self.ptr` is a live `ThinArc<(), T>` raw pointer owned by `self`.
      let arc = ManuallyDrop::new(unsafe { ThinArc::<(), T>::from_raw(self.ptr.as_ptr().cast()) });
      Self::from_thin_arc(ThinArc::clone(&arc))
    }
  }
}

impl<T> Drop for ImmutableSlice<T> {
  #[inline]
  fn drop(&mut self) {
    if !self.is_empty() {
      // SAFETY: `self.ptr` was produced by `ThinArc::<(), T>::into_raw` and is owned by `self`.
      unsafe {
        drop(ThinArc::<(), T>::from_raw(self.ptr.as_ptr().cast()));
      }
    }
  }
}

impl<T> Deref for ImmutableSlice<T> {
  type Target = [T];

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    self.as_slice()
  }
}

impl<T> AsRef<[T]> for ImmutableSlice<T> {
  #[inline(always)]
  fn as_ref(&self) -> &[T] {
    self.as_slice()
  }
}

impl<T> Borrow<[T]> for ImmutableSlice<T> {
  #[inline(always)]
  fn borrow(&self) -> &[T] {
    self.as_slice()
  }
}

impl<T, I> Index<I> for ImmutableSlice<T>
where
  [T]: Index<I>,
{
  type Output = <[T] as Index<I>>::Output;

  #[inline(always)]
  fn index(&self, index: I) -> &Self::Output {
    &self.as_slice()[index]
  }
}

impl<'a, T> IntoIterator for &'a ImmutableSlice<T> {
  type Item = &'a T;
  type IntoIter = core::slice::Iter<'a, T>;

  #[inline(always)]
  fn into_iter(self) -> Self::IntoIter {
    self.iter()
  }
}

impl<T: fmt::Debug> fmt::Debug for ImmutableSlice<T> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    self.as_slice().fmt(f)
  }
}

impl<T: PartialEq> PartialEq for ImmutableSlice<T> {
  #[inline]
  fn eq(&self, other: &Self) -> bool {
    self.as_slice() == other.as_slice()
  }
}

impl<T: Eq> Eq for ImmutableSlice<T> {}

impl<T: PartialEq> PartialEq<[T]> for ImmutableSlice<T> {
  #[inline]
  fn eq(&self, other: &[T]) -> bool {
    self.as_slice() == other
  }
}

impl<T: PartialEq> PartialEq<&[T]> for ImmutableSlice<T> {
  #[inline]
  fn eq(&self, other: &&[T]) -> bool {
    self.as_slice() == *other
  }
}

impl<T: PartialEq> PartialEq<Vec<T>> for ImmutableSlice<T> {
  #[inline]
  fn eq(&self, other: &Vec<T>) -> bool {
    self.as_slice() == other.as_slice()
  }
}

impl<T: PartialEq, const N: usize> PartialEq<[T; N]> for ImmutableSlice<T> {
  #[inline]
  fn eq(&self, other: &[T; N]) -> bool {
    self.as_slice() == other.as_slice()
  }
}

impl<T: PartialOrd> PartialOrd for ImmutableSlice<T> {
  #[inline]
  fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
    self.as_slice().partial_cmp(other.as_slice())
  }
}

impl<T: Ord> Ord for ImmutableSlice<T> {
  #[inline]
  fn cmp(&self, other: &Self) -> Ordering {
    self.as_slice().cmp(other.as_slice())
  }
}

impl<T: Hash> Hash for ImmutableSlice<T> {
  #[inline]
  fn hash<H: Hasher>(&self, state: &mut H) {
    self.as_slice().hash(state);
  }
}

impl<T> From<Vec<T>> for ImmutableSlice<T> {
  #[inline]
  fn from(vec: Vec<T>) -> Self {
    Self::from_exact_iter(vec)
  }
}

impl<T> From<Box<[T]>> for ImmutableSlice<T> {
  #[inline]
  fn from(boxed: Box<[T]>) -> Self {
    Self::from(Vec::from(boxed))
  }
}

impl<T: Clone> From<&[T]> for ImmutableSlice<T> {
  #[inline]
  fn from(slice: &[T]) -> Self {
    Self::from_slice(slice)
  }
}

impl<T, const N: usize> From<[T; N]> for ImmutableSlice<T> {
  #[inline]
  fn from(array: [T; N]) -> Self {
    Self::from_exact_iter(array)
  }
}

impl<T> FromIterator<T> for ImmutableSlice<T> {
  #[inline]
  fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
    let vec: Vec<T> = iter.into_iter().collect();
    Self::from(vec)
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserialize, Deserializer, Serialize, Serializer};

  impl<T: Serialize> Serialize for ImmutableSlice<T> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.as_slice().serialize(serializer)
    }
  }

  impl<'de, T: Deserialize<'de>> Deserialize<'de> for ImmutableSlice<T> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      Vec::<T>::deserialize(deserializer).map(Self::from)
    }
  }
};

#[cfg(test)]
mod tests {
  use core::mem::size_of;
  use std::sync::{
    Arc as StdArc,
    atomic::{AtomicUsize, Ordering},
  };

  use super::ImmutableSlice;

  #[repr(align(64))]
  #[derive(Debug, Clone, PartialEq, Eq)]
  struct OverAligned(u8);

  #[derive(Debug)]
  struct DropCounter(StdArc<AtomicUsize>);

  impl Drop for DropCounter {
    fn drop(&mut self) {
      self.0.fetch_add(1, Ordering::SeqCst);
    }
  }

  #[test]
  fn layout_is_one_word_and_preserves_option_niche() {
    assert_eq!(size_of::<ImmutableSlice<u8>>(), size_of::<usize>());
    assert_eq!(size_of::<Option<ImmutableSlice<u8>>>(), size_of::<usize>());
    assert_eq!(size_of::<ImmutableSlice<String>>(), size_of::<usize>());
    assert_eq!(
      size_of::<Option<ImmutableSlice<String>>>(),
      size_of::<usize>()
    );
    assert_eq!(size_of::<ImmutableSlice<()>>(), size_of::<usize>());
    assert_eq!(size_of::<Option<ImmutableSlice<()>>>(), size_of::<usize>());
    assert_eq!(size_of::<ImmutableSlice<OverAligned>>(), size_of::<usize>());
    assert_eq!(
      size_of::<Option<ImmutableSlice<OverAligned>>>(),
      size_of::<usize>()
    );
  }

  #[test]
  fn empty_slice_does_not_allocate_and_supports_clone_drop_and_take() {
    const EMPTY: ImmutableSlice<u32> = ImmutableSlice::new();
    assert!(EMPTY.is_empty());
    assert_eq!(EMPTY.len(), 0);
    assert_eq!(EMPTY.strong_count(), 0);
    assert_eq!(EMPTY.as_slice(), &[] as &[u32]);

    let from_default: ImmutableSlice<u32> = Default::default();
    let from_vec: ImmutableSlice<u32> = Vec::new().into();
    let from_array: ImmutableSlice<u32> = [].into();
    let from_slice: ImmutableSlice<u32> = ImmutableSlice::from_slice(&[]);
    let from_iter: ImmutableSlice<u32> = core::iter::empty().collect();
    for empty in [
      &from_default,
      &from_vec,
      &from_array,
      &from_slice,
      &from_iter,
    ] {
      assert!(empty.is_empty());
      assert_eq!(empty.strong_count(), 0);
      assert_eq!(empty, &EMPTY);
    }
    let cloned = from_default.clone();
    assert!(cloned.is_empty());
    assert_eq!(cloned.strong_count(), 0);

    let mut non_empty = ImmutableSlice::from([1_u32, 2, 3]);
    assert_eq!(non_empty.strong_count(), 1);
    let taken = non_empty.take();
    assert!(non_empty.is_empty());
    assert_eq!(non_empty.strong_count(), 0);
    assert_eq!(taken, [1, 2, 3]);
    assert_eq!(taken.strong_count(), 1);
  }

  #[test]
  fn drop_counts_and_refcounts_are_exact_across_clones() {
    let drops = StdArc::new(AtomicUsize::new(0));
    let slice = ImmutableSlice::from([
      DropCounter(StdArc::clone(&drops)),
      DropCounter(StdArc::clone(&drops)),
      DropCounter(StdArc::clone(&drops)),
    ]);
    assert_eq!(slice.len(), 3);
    assert_eq!(slice.strong_count(), 1);

    let clone_a = slice.clone();
    let clone_b = clone_a.clone();
    assert_eq!(slice.strong_count(), 3);
    assert_eq!(drops.load(Ordering::SeqCst), 0);

    drop(slice);
    assert_eq!(clone_a.strong_count(), 2);
    assert_eq!(drops.load(Ordering::SeqCst), 0);

    drop(clone_a);
    assert_eq!(clone_b.strong_count(), 1);
    assert_eq!(drops.load(Ordering::SeqCst), 0);

    drop(clone_b);
    assert_eq!(drops.load(Ordering::SeqCst), 3);
  }

  #[test]
  fn supports_zst_and_over_aligned_elements() {
    let zst_empty = ImmutableSlice::<()>::from([]);
    assert!(zst_empty.is_empty());
    assert_eq!(zst_empty.strong_count(), 0);

    let zst = ImmutableSlice::from([(), (), (), ()]);
    assert!(!zst.is_empty());
    assert_eq!(zst.len(), 4);
    assert_eq!(zst.strong_count(), 1);
    assert_eq!(zst.clone().len(), 4);

    let aligned = ImmutableSlice::from([OverAligned(1), OverAligned(2)]);
    assert_eq!(aligned.len(), 2);
    assert_eq!(aligned[0], OverAligned(1));
    assert_eq!(aligned[1], OverAligned(2));
    assert_eq!(
      (aligned.as_slice().as_ptr() as usize) % core::mem::align_of::<OverAligned>(),
      0
    );
  }

  #[test]
  fn send_and_sync_bounds_hold() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<ImmutableSlice<String>>();
    assert_send_sync::<Option<ImmutableSlice<String>>>();

    // Cloned slices containing NaN must preserve element-wise `PartialEq` semantics.
    let nan = ImmutableSlice::from([f64::NAN]);
    assert_ne!(nan, nan.clone());
  }

  #[cfg(feature = "serde")]
  #[test]
  fn serde_distinguishes_none_empty_and_non_empty() {
    let empty: ImmutableSlice<u32> = serde_json::from_str("[]").unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.strong_count(), 0);
    assert_eq!(serde_json::to_string(&empty).unwrap(), "[]");

    let values: ImmutableSlice<u32> = serde_json::from_str("[1,2,3]").unwrap();
    assert_eq!(values, [1, 2, 3]);
    assert_eq!(serde_json::to_string(&values).unwrap(), "[1,2,3]");

    let none: Option<ImmutableSlice<u32>> = serde_json::from_str("null").unwrap();
    assert!(none.is_none());
    assert_eq!(serde_json::to_string(&none).unwrap(), "null");

    let some_empty: Option<ImmutableSlice<u32>> = serde_json::from_str("[]").unwrap();
    let inner = some_empty.as_ref().unwrap();
    assert!(inner.is_empty());
    assert_eq!(inner.strong_count(), 0);
    assert_eq!(serde_json::to_string(&some_empty).unwrap(), "[]");
  }
}
