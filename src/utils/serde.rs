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

pub(crate) mod timestamp_seconds {
  use ::serde::{Deserialize, Deserializer, Serializer, de::Error};
  use jiff::Timestamp;

  pub fn serialize<S>(value: &Timestamp, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_i64(value.as_second())
  }

  pub fn deserialize<'de, D>(deserializer: D) -> Result<Timestamp, D::Error>
  where
    D: Deserializer<'de>,
  {
    let secs = i64::deserialize(deserializer)?;
    Timestamp::from_second(secs).map_err(Error::custom)
  }
}

pub(crate) mod timestamp_millis {
  use ::serde::{Deserialize, Deserializer, Serializer, de::Error};
  use jiff::Timestamp;

  pub fn serialize<S>(value: &Timestamp, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    serializer.serialize_i64(value.as_millisecond())
  }

  pub fn deserialize<'de, D>(deserializer: D) -> Result<Timestamp, D::Error>
  where
    D: Deserializer<'de>,
  {
    let millis = i64::deserialize(deserializer)?;
    Timestamp::from_millisecond(millis).map_err(Error::custom)
  }
}

pub(crate) mod optional_timestamp_millis {
  use ::serde::{Deserialize, Deserializer, Serializer, de::Error};
  use jiff::Timestamp;

  pub fn serialize<S>(value: &Option<Timestamp>, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    match value {
      Some(ts) => serializer.serialize_i64(ts.as_millisecond()),
      None => serializer.serialize_none(),
    }
  }

  pub fn deserialize<'de, D>(deserializer: D) -> Result<Option<Timestamp>, D::Error>
  where
    D: Deserializer<'de>,
  {
    match Option::<i64>::deserialize(deserializer)? {
      Some(millis) => Timestamp::from_millisecond(millis)
        .map(Some)
        .map_err(Error::custom),
      None => Ok(None),
    }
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

pub(crate) mod str_u128 {
  use ::serde::{
    Deserializer, Serializer,
    de::{Error, Visitor},
  };

  pub fn serialize<S>(value: &u128, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: Serializer,
  {
    let mut buf = itoa::Buffer::new();
    serializer.serialize_str(buf.format(*value))
  }

  pub fn deserialize<'de, D>(deserializer: D) -> Result<u128, D::Error>
  where
    D: Deserializer<'de>,
  {
    struct StrU128Visitor;

    impl Visitor<'_> for StrU128Visitor {
      type Value = u128;

      fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str("a base-10 unsigned integer string")
      }

      fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
      where
        E: Error,
      {
        let bytes = value.as_bytes();
        if bytes.is_empty() || (bytes.len() > 1 && bytes[0] == b'0') {
          return Err(Error::custom("invalid unsigned integer string"));
        }
        atoi_simd::parse::<u128, false, false>(bytes).map_err(Error::custom)
      }
    }

    deserializer.deserialize_str(StrU128Visitor)
  }
}
