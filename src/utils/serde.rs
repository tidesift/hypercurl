pub(crate) mod arc_array {
  use ::serde::{Deserialize, Deserializer, Serialize, Serializer};

  pub fn serialize<T, S>(value: &triomphe::Arc<[T]>, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
    T: Serialize,
  {
    let slice: &[T] = value.as_ref();
    slice.serialize(serializer)
  }

  pub fn deserialize<'de, T, D>(deserializer: D) -> Result<triomphe::Arc<[T]>, D::Error>
  where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
  {
    Vec::<T>::deserialize(deserializer).map(Into::into)
  }
}

pub(crate) mod optional_arc_array {
  use ::serde::{Deserialize, Deserializer, Serialize, Serializer};

  pub fn serialize<T, S>(
    value: &Option<triomphe::Arc<[T]>>,
    serializer: S,
  ) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
    T: Serialize,
  {
    if let Some(value) = value {
      let slice: &[T] = value.as_ref();
      slice.serialize(serializer)
    } else {
      serializer.serialize_none()
    }
  }

  pub fn deserialize<'de, T, D>(deserializer: D) -> Result<Option<triomphe::Arc<[T]>>, D::Error>
  where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
  {
    Option::<Vec<T>>::deserialize(deserializer).map(|opt| opt.map(Into::into))
  }
}

pub(crate) mod seconds {
  use ::serde::{Deserialize, Deserializer, Serializer};
  use core::time::Duration;

  pub fn serialize<S>(value: &Duration, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_u64(value.as_secs())
  }

  pub fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
  where
    D: Deserializer<'de>,
  {
    let secs = u64::deserialize(deserializer)?;
    Ok(Duration::from_secs(secs))
  }
}

pub(crate) mod optional_utc_timestamp {
  use ::serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
  use jiff::{Timestamp, civil::DateTime, tz::Offset};

  pub fn serialize<S>(value: &Option<Timestamp>, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    match value {
      Some(ts) => Offset::UTC.to_datetime(*ts).serialize(serializer),
      None => serializer.serialize_none(),
    }
  }

  pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Timestamp>, D::Error>
  where
    D: Deserializer<'de>,
  {
    match Option::<DateTime>::deserialize(deserializer)? {
      Some(dt) => Offset::UTC
        .to_timestamp(dt)
        .map(Some)
        .map_err(Error::custom),
      None => Ok(None),
    }
  }
}

#[inline]
pub(crate) fn format_prefixed_u128(prefix: u8, value: u128, out: &mut [u8; 40]) -> &str {
  debug_assert!(prefix.is_ascii());
  out[0] = prefix;
  let mut buf = itoa::Buffer::new();
  let digits = buf.format(value).as_bytes();
  let len = 1 + digits.len();
  out[1..len].copy_from_slice(digits);

  // SAFETY: The output buffer contains an ASCII prefix followed by decimal digits, which is valid UTF-8.
  unsafe { core::str::from_utf8_unchecked(&out[..len]) }
}
