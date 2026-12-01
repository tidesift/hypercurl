#[cfg(feature = "serde")]
pub(crate) mod serde;

/// A key-value pair serialized on the wire as a 2-element JSON array `[key, value]`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ArrayKeyValue<K, V> {
  key: K,
  value: V,
}

impl<K, V> ArrayKeyValue<K, V> {
  #[inline(always)]
  pub(crate) const fn new(key: K, value: V) -> Self {
    Self { key, value }
  }

  #[inline(always)]
  pub(crate) const fn key(&self) -> &K {
    &self.key
  }

  #[inline(always)]
  pub(crate) const fn value(&self) -> &V {
    &self.value
  }

  #[inline(always)]
  pub(crate) fn into_key(self) -> K {
    self.key
  }

  #[inline(always)]
  pub(crate) fn into_value(self) -> V {
    self.value
  }

  #[inline(always)]
  pub(crate) fn into_parts(self) -> (K, V) {
    (self.key, self.value)
  }
}

impl<K, V> From<(K, V)> for ArrayKeyValue<K, V> {
  #[inline(always)]
  fn from((key, value): (K, V)) -> Self {
    Self::new(key, value)
  }
}

impl<K, V> From<ArrayKeyValue<K, V>> for (K, V) {
  #[inline(always)]
  fn from(entry: ArrayKeyValue<K, V>) -> Self {
    entry.into_parts()
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use ::serde::{Deserialize, Deserializer, Serialize, Serializer};

  impl<K, V> Serialize for ArrayKeyValue<K, V>
  where
    K: Serialize,
    V: Serialize,
  {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      (&self.key, &self.value).serialize(serializer)
    }
  }

  impl<'de, K, V> Deserialize<'de> for ArrayKeyValue<K, V>
  where
    K: Deserialize<'de>,
    V: Deserialize<'de>,
  {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      <(K, V)>::deserialize(deserializer).map(Self::from)
    }
  }
};

macro_rules! array_key_value_newtype {
  (@key_getter copy $key_field:ident: $key_ty:ty => $key_desc:literal) => {
    #[doc = concat!("Returns the ", $key_desc, ".")]
    #[inline(always)]
    pub const fn $key_field(&self) -> $key_ty {
      *self.0.key()
    }
  };
  (@key_getter $key_field:ident: $key_ty:ty => $key_desc:literal) => {
    #[doc = concat!("Returns a reference to the ", $key_desc, ".")]
    #[inline(always)]
    pub const fn $key_field(&self) -> &$key_ty {
      self.0.key()
    }
  };
  (@value_ty option $value_ty:ty) => {
    Option<$value_ty>
  };
  (@value_ty $value_ty:ty) => {
    $value_ty
  };
  (@value_getter option $value_field:ident: $value_ty:ty => $value_desc:literal) => {
    #[doc = concat!("Returns a reference to the ", $value_desc, ", if available.")]
    #[inline(always)]
    pub const fn $value_field(&self) -> Option<&$value_ty> {
      self.0.value().as_ref()
    }
  };
  (@value_getter $value_field:ident: $value_ty:ty => $value_desc:literal) => {
    #[doc = concat!("Returns a reference to the ", $value_desc, ".")]
    #[inline(always)]
    pub const fn $value_field(&self) -> &$value_ty {
      self.0.value()
    }
  };
  ($((
    $(#[$meta:meta])*
    $name:ident {
      $(@$key_mode:ident)? $key_field:ident: $key_ty:ty => $key_desc:literal,
      $(@$value_mode:ident)? $value_field:ident: $value_ty:ty => $value_desc:literal $(,)?
    }
  )),+ $(,)?) => {
    paste::paste! {
      $(
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash)]
        #[repr(transparent)]
        #[cfg_attr(feature = "serde", derive(::serde::Serialize, ::serde::Deserialize))]
        #[cfg_attr(feature = "serde", serde(transparent))]
        pub struct $name(
          $crate::utils::ArrayKeyValue<
            $key_ty,
            $crate::utils::array_key_value_newtype!(@value_ty $($value_mode)? $value_ty),
          >,
        );

        impl $name {
          #[doc = concat!("Creates a new `", stringify!($name), "` entry from its ", $key_desc, " and ", $value_desc, ".")]
          #[inline(always)]
          pub const fn new(
            $key_field: $key_ty,
            $value_field: $crate::utils::array_key_value_newtype!(@value_ty $($value_mode)? $value_ty),
          ) -> Self {
            Self($crate::utils::ArrayKeyValue::new($key_field, $value_field))
          }

          $crate::utils::array_key_value_newtype!(@key_getter $($key_mode)? $key_field: $key_ty => $key_desc);

          $crate::utils::array_key_value_newtype!(@value_getter $($value_mode)? $value_field: $value_ty => $value_desc);

          #[doc = concat!("Consumes the `", stringify!($name), "` entry and returns the ", $key_desc, ".")]
          #[inline(always)]
          pub fn [<into_ $key_field>](self) -> $key_ty {
            self.0.into_key()
          }

          #[doc = concat!("Consumes the `", stringify!($name), "` entry and returns the ", $value_desc, ".")]
          #[inline(always)]
          pub fn [<into_ $value_field>](
            self,
          ) -> $crate::utils::array_key_value_newtype!(@value_ty $($value_mode)? $value_ty) {
            self.0.into_value()
          }

          #[doc = concat!("Consumes the `", stringify!($name), "` entry and returns its `(", stringify!($key_field), ", ", stringify!($value_field), ")` parts.")]
          #[inline(always)]
          pub fn into_parts(
            self,
          ) -> (
            $key_ty,
            $crate::utils::array_key_value_newtype!(@value_ty $($value_mode)? $value_ty),
          ) {
            self.0.into_parts()
          }
        }

        impl From<(
          $key_ty,
          $crate::utils::array_key_value_newtype!(@value_ty $($value_mode)? $value_ty),
        )> for $name {
          #[inline(always)]
          fn from(
            ($key_field, $value_field): (
              $key_ty,
              $crate::utils::array_key_value_newtype!(@value_ty $($value_mode)? $value_ty),
            ),
          ) -> Self {
            Self::new($key_field, $value_field)
          }
        }

        impl From<$name> for (
          $key_ty,
          $crate::utils::array_key_value_newtype!(@value_ty $($value_mode)? $value_ty),
        ) {
          #[inline(always)]
          fn from(entry: $name) -> Self {
            entry.into_parts()
          }
        }
      )*
    }
  };
}

pub(crate) use array_key_value_newtype;

#[cfg(test)]
mod tests {
  use super::ArrayKeyValue;

  #[test]
  fn array_key_value_supports_copy_and_tuple_conversions() {
    let entry = ArrayKeyValue::from((7_u32, 42_u64));
    let copied = entry;
    assert_eq!(copied.key(), &7_u32);
    assert_eq!(copied.value(), &42_u64);
    assert_eq!(copied.into_key(), 7_u32);
    assert_eq!(entry.into_value(), 42_u64);
    assert_eq!(<(u32, u64)>::from(entry), (7_u32, 42_u64));
  }

  #[cfg(feature = "serde")]
  #[test]
  fn array_key_value_round_trips_as_two_element_json_array() {
    let raw = serde_json::json!(["xyz:AAPL", "200000000.0"]);
    let entry: ArrayKeyValue<String, String> = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(entry.key(), "xyz:AAPL");
    assert_eq!(entry.value(), "200000000.0");
    assert_eq!(serde_json::to_value(entry).unwrap(), raw);
    assert!(
      serde_json::from_value::<ArrayKeyValue<String, String>>(
        serde_json::json!({"key": "a", "value": "b"})
      )
      .is_err()
    );
  }
}
