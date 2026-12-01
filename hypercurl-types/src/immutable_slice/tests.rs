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
