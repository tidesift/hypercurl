use derive_more::{IsVariant, TryUnwrap, Unwrap};

/// Tri-state field for incremental WebSocket diff feeds (`fastAssetCtxs`, `pac`, `sac`)
/// that distinguish between an **omitted** (unchanged) JSON field, an explicit JSON `null`
/// (field cleared, e.g. a book with no mid price), and a new value.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
pub enum PatchField<T> {
  /// The field was omitted from the JSON object (unchanged since the previous update).
  #[default]
  Unchanged,
  /// The field was explicitly set to `null` (cleared).
  Clear,
  /// The field was updated to a new value.
  Set(T),
}

impl<T> PatchField<T> {
  /// Returns `Some(&T)` when [`PatchField::Set`], otherwise `None`.
  #[inline(always)]
  pub const fn as_set(&self) -> Option<&T> {
    match self {
      Self::Set(value) => Some(value),
      Self::Unchanged | Self::Clear => None,
    }
  }

  /// Applies this patch in place to an `Option<T>` state slot.
  #[inline(always)]
  pub fn apply_to(self, target: &mut Option<T>) {
    match self {
      Self::Unchanged => {}
      Self::Clear => *target = None,
      Self::Set(value) => *target = Some(value),
    }
  }

  /// Applies a cloned patch to an `Option<T>` state slot.
  #[inline(always)]
  pub fn apply_ref_to(&self, target: &mut Option<T>)
  where
    T: Clone,
  {
    match self {
      Self::Unchanged => {}
      Self::Clear => *target = None,
      Self::Set(value) => *target = Some(value.clone()),
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserialize, Deserializer, Serialize, Serializer};

  impl<T: Serialize> Serialize for PatchField<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Unchanged | Self::Clear => serializer.serialize_none(),
        Self::Set(value) => serializer.serialize_some(value),
      }
    }
  }

  impl<'de, T: Deserialize<'de>> Deserialize<'de> for PatchField<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      match Option::<T>::deserialize(deserializer)? {
        Some(value) => Ok(Self::Set(value)),
        None => Ok(Self::Clear),
      }
    }
  }
};
