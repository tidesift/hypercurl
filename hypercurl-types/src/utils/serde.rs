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

#[cfg(not(feature = "strict-serde"))]
pub(crate) mod unknown_json {
  use core::fmt::Write as _;

  use tidecurl_utils::serde_ext::BufferedValue;

  use crate::{Bytes, UnknownMessage, Utf8Bytes, bytes_from_vec};

  const HEX_LOWER: &[u8; 16] = b"0123456789abcdef";

  fn write_json_str(s: &str, out: &mut Vec<u8>) {
    out.push(b'"');
    for b in s.bytes() {
      match b {
        b'"' => out.extend_from_slice(b"\\\""),
        b'\\' => out.extend_from_slice(b"\\\\"),
        0x08 => out.extend_from_slice(b"\\b"),
        0x0c => out.extend_from_slice(b"\\f"),
        b'\n' => out.extend_from_slice(b"\\n"),
        b'\r' => out.extend_from_slice(b"\\r"),
        b'\t' => out.extend_from_slice(b"\\t"),
        0x00..=0x1f => {
          out.extend_from_slice(b"\\u00");
          out.push(HEX_LOWER[(b >> 4) as usize]);
          out.push(HEX_LOWER[(b & 0x0f) as usize]);
        }
        _ => out.push(b),
      }
    }
    out.push(b'"');
  }

  fn write_json_value(value: &BufferedValue, out: &mut Vec<u8>) {
    match value {
      BufferedValue::Null => out.extend_from_slice(b"null"),
      BufferedValue::Bool(v) => out.extend_from_slice(if *v { b"true" } else { b"false" }),
      BufferedValue::I64(v) => {
        let mut buf = itoa::Buffer::new();
        out.extend_from_slice(buf.format(*v).as_bytes());
      }
      BufferedValue::U64(v) => {
        let mut buf = itoa::Buffer::new();
        out.extend_from_slice(buf.format(*v).as_bytes());
      }
      BufferedValue::I128(v) => {
        let mut buf = itoa::Buffer::new();
        out.extend_from_slice(buf.format(*v).as_bytes());
      }
      BufferedValue::U128(v) => {
        let mut buf = itoa::Buffer::new();
        out.extend_from_slice(buf.format(*v).as_bytes());
      }
      BufferedValue::F64(v) => {
        if v.is_finite() {
          let mut buf = String::new();
          let _ = write!(buf, "{v}");
          out.extend_from_slice(buf.as_bytes());
        } else {
          out.extend_from_slice(b"null");
        }
      }
      BufferedValue::Char(c) => {
        let mut buf = [0u8; 4];
        write_json_str(c.encode_utf8(&mut buf), out);
      }
      BufferedValue::Str(s) => write_json_str(s, out),
      BufferedValue::Bytes(bytes) => {
        out.push(b'[');
        for (idx, &b) in bytes.iter().enumerate() {
          if idx > 0 {
            out.push(b',');
          }
          let mut buf = itoa::Buffer::new();
          out.extend_from_slice(buf.format(b).as_bytes());
        }
        out.push(b']');
      }
      BufferedValue::Seq(items) => {
        out.push(b'[');
        for (idx, item) in items.iter().enumerate() {
          if idx > 0 {
            out.push(b',');
          }
          write_json_value(item, out);
        }
        out.push(b']');
      }
      BufferedValue::Map(entries) => {
        out.push(b'{');
        for (idx, (k, v)) in entries.iter().enumerate() {
          if idx > 0 {
            out.push(b',');
          }
          match k {
            BufferedValue::Str(s) => write_json_str(s, out),
            BufferedValue::Char(c) => {
              let mut buf = [0u8; 4];
              write_json_str(c.encode_utf8(&mut buf), out);
            }
            other => {
              let mut key_bytes = Vec::new();
              write_json_value(other, &mut key_bytes);
              let key_str = core::str::from_utf8(&key_bytes).unwrap_or("");
              write_json_str(key_str, out);
            }
          }
          out.push(b':');
          write_json_value(v, out);
        }
        out.push(b'}');
      }
    }
  }

  /// Re-encodes a buffered serde value as compact JSON bytes.
  pub(crate) fn buffered_value_to_json_bytes(value: &BufferedValue) -> Bytes {
    let mut out = Vec::with_capacity(64);
    write_json_value(value, &mut out);
    bytes_from_vec(out)
  }

  /// Constructs an [`UnknownMessage`] from a discriminator name and a standalone buffered value.
  pub(crate) fn unknown_from_buffered(name: Utf8Bytes, value: &BufferedValue) -> UnknownMessage {
    UnknownMessage::new(name, buffered_value_to_json_bytes(value))
  }

  /// Constructs an [`UnknownMessage`] from a discriminator name and buffered map entries.
  pub(crate) fn unknown_from_map_entries(
    name: Utf8Bytes,
    entries: Vec<(BufferedValue, BufferedValue)>,
  ) -> UnknownMessage {
    unknown_from_buffered(name, &BufferedValue::Map(entries))
  }
}
