use alloy_primitives::{Address, B128};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, UnknownMessage, Utf8Bytes, info::OrderId};

/// Wire response envelope returned by `POST /exchange`.
///
/// Hyperliquid returns either `{"status":"ok","response":...}` or
/// `{"status":"err","response":"<error message>"}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum ExchangeResponse<D = ExchangeResponseData> {
  /// The exchange accepted and processed the signed action.
  Ok(D),
  /// The exchange rejected the request with an error message.
  Err(Utf8Bytes),
}

impl<D> ExchangeResponse<D> {
  /// Converts this exchange envelope into a standard `Result`.
  #[inline]
  pub fn into_result(self) -> Result<D, Utf8Bytes> {
    match self {
      Self::Ok(data) => Ok(data),
      Self::Err(err) => Err(err),
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use serde::{
    Deserializer, Serializer,
    de::{
      DeserializeSeed, MapAccess, Visitor,
      value::{MapAccessDeserializer, StrDeserializer},
    },
    ser::SerializeMap,
  };

  struct StringStatusMap<A> {
    inner: A,
    is_status: bool,
  }

  impl<'de, A: MapAccess<'de>> MapAccess<'de> for StringStatusMap<A> {
    type Error = A::Error;

    fn next_key_seed<K>(&mut self, seed: K) -> Result<Option<K::Value>, Self::Error>
    where
      K: DeserializeSeed<'de>,
    {
      let Some(key) = self.inner.next_key::<Utf8Bytes>()? else {
        return Ok(None);
      };
      self.is_status = key.as_str() == "status";
      seed
        .deserialize(StrDeserializer::<A::Error>::new(key.as_str()))
        .map(Some)
    }

    fn next_value_seed<V>(&mut self, seed: V) -> Result<V::Value, Self::Error>
    where
      V: DeserializeSeed<'de>,
    {
      if self.is_status {
        let tag = self.inner.next_value::<Utf8Bytes>()?;
        seed.deserialize(StrDeserializer::<A::Error>::new(tag.as_str()))
      } else {
        self.inner.next_value_seed(seed)
      }
    }

    fn size_hint(&self) -> Option<usize> {
      self.inner.size_hint()
    }
  }

  // The response field is required even when the success payload is an Option.
  #[derive(Deserialize)]
  struct Required<D>(D);

  #[derive(Deserialize)]
  #[serde(tag = "status", content = "response", rename_all = "lowercase")]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  enum ResponseEnvelope<D> {
    Ok(Required<D>),
    Err(Utf8Bytes),
  }

  impl<D: Serialize> Serialize for ExchangeResponse<D> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut map = serializer.serialize_map(Some(2))?;
      match self {
        Self::Ok(data) => {
          map.serialize_entry("status", "ok")?;
          map.serialize_entry("response", data)?;
        }
        Self::Err(msg) => {
          map.serialize_entry("status", "err")?;
          map.serialize_entry("response", msg)?;
        }
      }
      map.end()
    }
  }

  impl<'de, D: Deserialize<'de>> Deserialize<'de> for ExchangeResponse<D> {
    fn deserialize<De>(deserializer: De) -> Result<Self, De::Error>
    where
      De: Deserializer<'de>,
    {
      struct EnvelopeVisitor<D>(core::marker::PhantomData<D>);

      impl<'de, D: Deserialize<'de>> Visitor<'de> for EnvelopeVisitor<D> {
        type Value = ExchangeResponse<D>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
          f.write_str("a Hyperliquid /exchange response object with `status` and `response`")
        }

        fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let map = StringStatusMap {
            inner: map,
            is_status: false,
          };
          match ResponseEnvelope::deserialize(MapAccessDeserializer::new(map))? {
            ResponseEnvelope::Ok(Required(data)) => Ok(ExchangeResponse::Ok(data)),
            ResponseEnvelope::Err(message) => Ok(ExchangeResponse::Err(message)),
          }
        }
      }

      deserializer.deserialize_map(EnvelopeVisitor(core::marker::PhantomData))
    }
  }
};

/// Resting limit order confirmation inside [`OrderStatus::Resting`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RestingOrderStatus {
  /// The assigned exchange order ID.
  oid: OrderId,
  /// The client order ID, if one was supplied.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cloid: Option<B128>,
}

/// Immediate fill confirmation inside [`OrderStatus::Filled`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FilledOrderStatus {
  /// The total filled size.
  #[view(get(by = copy))]
  total_sz: Decimal,
  /// The volume-weighted average fill price.
  #[view(get(by = copy))]
  avg_px: Decimal,
  /// The assigned exchange order ID.
  oid: OrderId,
  /// The client order ID, if one was supplied.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cloid: Option<B128>,
}

/// Per-order result returned in `order` / `modify` / `batchModify` responses.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum OrderStatus {
  /// The order is resting on the book.
  Resting(RestingOrderStatus),
  /// The order filled immediately.
  Filled(FilledOrderStatus),
  /// The order failed with an exchange error string.
  Error(Utf8Bytes),
  /// The order is waiting for fill.
  WaitingForFill,
  /// Conditional trigger order accepted and waiting for trigger price.
  WaitingForTrigger,
  /// An order status variant not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// status value written anew as JSON.
  Other(UnknownMessage),
}

/// Payload for [`ExchangeResponseData::Order`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  get(const, attrs(inline)),
  into(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderStatuses {
  /// The per-order statuses in request order.
  statuses: Vec<OrderStatus>,
}

/// Per-cancel result returned in `cancel` / `cancelByCloid` responses.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum CancelStatus {
  /// The order was canceled successfully.
  Success,
  /// The cancel failed with an exchange error string.
  Error(Utf8Bytes),
  /// A cancel status variant not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// status value written anew as JSON.
  Other(UnknownMessage),
}

/// Payload for [`ExchangeResponseData::Cancel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  get(const, attrs(inline)),
  into(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelStatuses {
  /// The per-cancel statuses in request order.
  statuses: Vec<CancelStatus>,
}

/// Running TWAP confirmation inside [`TwapOrderStatus::Running`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapRunningStatus {
  /// The assigned TWAP identifier.
  twap_id: u64,
}

/// Status returned inside a `twapOrder` exchange response.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum TwapOrderStatus {
  /// The TWAP order is running.
  Running(TwapRunningStatus),
  /// The TWAP order was rejected with an error message.
  Error(Utf8Bytes),
  /// A TWAP order status variant not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// status value written anew as JSON.
  Other(UnknownMessage),
}

/// Payload for [`ExchangeResponseData::TwapOrder`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapOrderStatusData {
  /// The TWAP order status.
  status: TwapOrderStatus,
}

/// Status returned inside a `twapCancel` exchange response.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum TwapCancelStatus {
  /// The TWAP order was canceled successfully.
  Success,
  /// The TWAP cancel failed with an error message.
  Error(Utf8Bytes),
  /// A TWAP cancel status variant not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// status value written anew as JSON.
  Other(UnknownMessage),
}

/// Payload for [`ExchangeResponseData::TwapCancel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapCancelStatusData {
  /// The TWAP cancel status.
  status: TwapCancelStatus,
}

/// Typed payload carried inside [`ExchangeResponse::Ok`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum ExchangeResponseData {
  /// Empty success confirmation (`{"type":"default"}`).
  Default,
  /// Order placement / modification response (`{"type":"order","data":{"statuses":[...]}}`).
  Order(OrderStatuses),
  /// Order cancellation response (`{"type":"cancel","data":{"statuses":[...]}}`).
  Cancel(CancelStatuses),
  /// TWAP order submission response (`{"type":"twapOrder","data":{"status":...}}`).
  TwapOrder(TwapOrderStatusData),
  /// TWAP cancellation response (`{"type":"twapCancel","data":{"status":...}}`).
  TwapCancel(TwapCancelStatusData),
  /// Trailing-stop submission response containing the assigned order ID.
  #[view(skip)]
  TrailingStop(RestingOrderStatus),
  /// Sub-account creation response returning the created sub-account address.
  CreateSubAccount(Address),
  /// Vault creation response returning the created vault address.
  CreateVault(Address),
  /// An exchange response `"type"` not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// response object written anew as JSON.
  Other(UnknownMessage),
}

#[cfg(feature = "serde")]
const _: () = {
  #[cfg(not(feature = "strict-serde"))]
  use crate::utils::serde::unknown_json::{unknown_from_buffered, unknown_from_map_entries};
  use core::fmt;
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, IgnoredAny, MapAccess, Visitor},
    ser::{SerializeMap, SerializeStruct},
  };
  use tidecurl_utils::serde_ext::{BufferedDeserializer, BufferedValue};

  impl Serialize for OrderStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Resting(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("resting", v)?;
          map.end()
        }
        Self::Filled(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("filled", v)?;
          map.end()
        }
        Self::Error(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("error", v)?;
          map.end()
        }
        Self::WaitingForFill => serializer.serialize_str("waitingForFill"),
        Self::WaitingForTrigger => serializer.serialize_str("waitingForTrigger"),
        Self::Other(unknown) => serializer.serialize_str(unknown.name()),
      }
    }
  }

  impl<'de> Deserialize<'de> for OrderStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      #[cfg(feature = "strict-serde")]
      const KNOWN: &[&str] = &[
        "resting",
        "filled",
        "error",
        "waitingForFill",
        "waitingForTrigger",
      ];

      struct OrderStatusVisitor;

      impl<'de> Visitor<'de> for OrderStatusVisitor {
        type Value = OrderStatus;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
          f.write_str("an order status string or externally tagged object")
        }

        fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
          match value {
            "waitingForFill" => Ok(OrderStatus::WaitingForFill),
            "waitingForTrigger" => Ok(OrderStatus::WaitingForTrigger),
            "resting" | "filled" | "error" => Err(Error::custom(format_args!(
              "order status `{value}` requires a payload object"
            ))),
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(value, KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              Ok(OrderStatus::Other(unknown_from_buffered(
                Utf8Bytes::copy_from_str(value),
                &BufferedValue::Str(value.to_owned()),
              )))
            }
          }
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(key) = map.next_key::<Utf8Bytes>()? else {
            return Err(Error::custom("empty OrderStatus object"));
          };
          let parsed = match key.as_str() {
            "resting" => OrderStatus::Resting(map.next_value()?),
            "filled" => OrderStatus::Filled(map.next_value()?),
            "error" => OrderStatus::Error(map.next_value()?),
            "waitingForFill" | "waitingForTrigger" => {
              return Err(Error::custom(format_args!(
                "order status `{key}` must be encoded as a string"
              )));
            }
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(key.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              {
                let first_val: BufferedValue = map.next_value()?;
                let mut entries = vec![(BufferedValue::Str(key.as_str().to_owned()), first_val)];
                while let Some((k, v)) = map.next_entry::<Utf8Bytes, BufferedValue>()? {
                  entries.push((BufferedValue::Str(k.as_str().to_owned()), v));
                }
                return Ok(OrderStatus::Other(unknown_from_map_entries(key, entries)));
              }
            }
          };
          if map.next_key::<IgnoredAny>()?.is_some() {
            return Err(Error::custom("expected single-entry OrderStatus object"));
          }
          Ok(parsed)
        }
      }

      deserializer.deserialize_any(OrderStatusVisitor)
    }
  }

  impl Serialize for CancelStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Success => serializer.serialize_str("success"),
        Self::Error(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("error", v)?;
          map.end()
        }
        Self::Other(unknown) => serializer.serialize_str(unknown.name()),
      }
    }
  }

  impl<'de> Deserialize<'de> for CancelStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      #[cfg(feature = "strict-serde")]
      const KNOWN: &[&str] = &["success", "error"];

      struct CancelStatusVisitor;

      impl<'de> Visitor<'de> for CancelStatusVisitor {
        type Value = CancelStatus;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
          f.write_str("a cancel status string or externally tagged object")
        }

        fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
          match value {
            "success" => Ok(CancelStatus::Success),
            "error" => Err(Error::custom("cancel status `error` requires a payload")),
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(value, KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              Ok(CancelStatus::Other(unknown_from_buffered(
                Utf8Bytes::copy_from_str(value),
                &BufferedValue::Str(value.to_owned()),
              )))
            }
          }
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(key) = map.next_key::<Utf8Bytes>()? else {
            return Err(Error::custom("empty CancelStatus object"));
          };
          let parsed = match key.as_str() {
            "error" => CancelStatus::Error(map.next_value()?),
            "success" => {
              return Err(Error::custom(
                "cancel status `success` must be encoded as a string",
              ));
            }
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(key.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              {
                let first_val: BufferedValue = map.next_value()?;
                let mut entries = vec![(BufferedValue::Str(key.as_str().to_owned()), first_val)];
                while let Some((k, v)) = map.next_entry::<Utf8Bytes, BufferedValue>()? {
                  entries.push((BufferedValue::Str(k.as_str().to_owned()), v));
                }
                return Ok(CancelStatus::Other(unknown_from_map_entries(key, entries)));
              }
            }
          };
          if map.next_key::<IgnoredAny>()?.is_some() {
            return Err(Error::custom("expected single-entry CancelStatus object"));
          }
          Ok(parsed)
        }
      }

      deserializer.deserialize_any(CancelStatusVisitor)
    }
  }

  impl Serialize for TwapOrderStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Running(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("running", v)?;
          map.end()
        }
        Self::Error(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("error", v)?;
          map.end()
        }
        Self::Other(unknown) => serializer.serialize_str(unknown.name()),
      }
    }
  }

  impl<'de> Deserialize<'de> for TwapOrderStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      const KNOWN: &[&str] = &["running", "error"];

      struct TwapOrderStatusVisitor;

      impl<'de> Visitor<'de> for TwapOrderStatusVisitor {
        type Value = TwapOrderStatus;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
          f.write_str("a TWAP order status object")
        }

        fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
          if KNOWN.contains(&value) {
            return Err(Error::custom(format_args!(
              "TWAP order status `{value}` requires a payload object"
            )));
          }
          #[cfg(feature = "strict-serde")]
          return Err(Error::unknown_variant(value, KNOWN));
          #[cfg(not(feature = "strict-serde"))]
          Ok(TwapOrderStatus::Other(unknown_from_buffered(
            Utf8Bytes::copy_from_str(value),
            &BufferedValue::Str(value.to_owned()),
          )))
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(key) = map.next_key::<Utf8Bytes>()? else {
            return Err(Error::custom("empty TwapOrderStatus object"));
          };
          let parsed = match key.as_str() {
            "running" => TwapOrderStatus::Running(map.next_value()?),
            "error" => TwapOrderStatus::Error(map.next_value()?),
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(key.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              {
                let first_val: BufferedValue = map.next_value()?;
                let mut entries = vec![(BufferedValue::Str(key.as_str().to_owned()), first_val)];
                while let Some((k, v)) = map.next_entry::<Utf8Bytes, BufferedValue>()? {
                  entries.push((BufferedValue::Str(k.as_str().to_owned()), v));
                }
                return Ok(TwapOrderStatus::Other(unknown_from_map_entries(
                  key, entries,
                )));
              }
            }
          };
          if map.next_key::<IgnoredAny>()?.is_some() {
            return Err(Error::custom(
              "expected single-entry TwapOrderStatus object",
            ));
          }
          Ok(parsed)
        }
      }

      deserializer.deserialize_any(TwapOrderStatusVisitor)
    }
  }

  impl Serialize for TwapCancelStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Success => serializer.serialize_str("success"),
        Self::Error(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("error", v)?;
          map.end()
        }
        Self::Other(unknown) => serializer.serialize_str(unknown.name()),
      }
    }
  }

  impl<'de> Deserialize<'de> for TwapCancelStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      #[cfg(feature = "strict-serde")]
      const KNOWN: &[&str] = &["success", "error"];

      struct TwapCancelStatusVisitor;

      impl<'de> Visitor<'de> for TwapCancelStatusVisitor {
        type Value = TwapCancelStatus;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
          f.write_str("a TWAP cancel status string or externally tagged object")
        }

        fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
          match value {
            "success" => Ok(TwapCancelStatus::Success),
            "error" => Err(Error::custom(
              "TWAP cancel status `error` requires a payload",
            )),
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(value, KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              Ok(TwapCancelStatus::Other(unknown_from_buffered(
                Utf8Bytes::copy_from_str(value),
                &BufferedValue::Str(value.to_owned()),
              )))
            }
          }
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(key) = map.next_key::<Utf8Bytes>()? else {
            return Err(Error::custom("empty TwapCancelStatus object"));
          };
          let parsed = match key.as_str() {
            "error" => TwapCancelStatus::Error(map.next_value()?),
            "success" => {
              return Err(Error::custom(
                "TWAP cancel status `success` must be encoded as a string",
              ));
            }
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(key.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              {
                let first_val: BufferedValue = map.next_value()?;
                let mut entries = vec![(BufferedValue::Str(key.as_str().to_owned()), first_val)];
                while let Some((k, v)) = map.next_entry::<Utf8Bytes, BufferedValue>()? {
                  entries.push((BufferedValue::Str(k.as_str().to_owned()), v));
                }
                return Ok(TwapCancelStatus::Other(unknown_from_map_entries(
                  key, entries,
                )));
              }
            }
          };
          if map.next_key::<IgnoredAny>()?.is_some() {
            return Err(Error::custom(
              "expected single-entry TwapCancelStatus object",
            ));
          }
          Ok(parsed)
        }
      }

      deserializer.deserialize_any(TwapCancelStatusVisitor)
    }
  }

  impl Serialize for ExchangeResponseData {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Default => {
          let mut state = serializer.serialize_struct("ExchangeResponseData", 1)?;
          state.serialize_field("type", "default")?;
          state.end()
        }
        Self::Order(v) => {
          let mut state = serializer.serialize_struct("ExchangeResponseData", 2)?;
          state.serialize_field("type", "order")?;
          state.serialize_field("data", v)?;
          state.end()
        }
        Self::Cancel(v) => {
          let mut state = serializer.serialize_struct("ExchangeResponseData", 2)?;
          state.serialize_field("type", "cancel")?;
          state.serialize_field("data", v)?;
          state.end()
        }
        Self::TwapOrder(v) => {
          let mut state = serializer.serialize_struct("ExchangeResponseData", 2)?;
          state.serialize_field("type", "twapOrder")?;
          state.serialize_field("data", v)?;
          state.end()
        }
        Self::TwapCancel(v) => {
          let mut state = serializer.serialize_struct("ExchangeResponseData", 2)?;
          state.serialize_field("type", "twapCancel")?;
          state.serialize_field("data", v)?;
          state.end()
        }
        Self::TrailingStop(v) => {
          let mut state = serializer.serialize_struct("ExchangeResponseData", 2)?;
          state.serialize_field("type", "trailingStop")?;
          state.serialize_field("data", v)?;
          state.end()
        }
        Self::CreateSubAccount(v) => {
          let mut state = serializer.serialize_struct("ExchangeResponseData", 2)?;
          state.serialize_field("type", "createSubAccount")?;
          state.serialize_field("data", v)?;
          state.end()
        }
        Self::CreateVault(v) => {
          let mut state = serializer.serialize_struct("ExchangeResponseData", 2)?;
          state.serialize_field("type", "createVault")?;
          state.serialize_field("data", v)?;
          state.end()
        }
        Self::Other(unknown) => {
          let mut state = serializer.serialize_struct("ExchangeResponseData", 1)?;
          state.serialize_field("type", unknown.name())?;
          state.end()
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for ExchangeResponseData {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      const KNOWN: &[&str] = &[
        "default",
        "order",
        "cancel",
        "twapOrder",
        "twapCancel",
        "trailingStop",
        "createSubAccount",
        "createVault",
      ];

      struct ResponseDataVisitor;

      impl<'de> Visitor<'de> for ResponseDataVisitor {
        type Value = ExchangeResponseData;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
          f.write_str("a Hyperliquid /exchange response payload object with `type`")
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let mut kind: Option<Utf8Bytes> = None;
          let mut parsed: Option<ExchangeResponseData> = None;
          let mut buffered_data: Option<BufferedValue> = None;
          #[cfg(not(feature = "strict-serde"))]
          let mut extra_entries: Vec<(BufferedValue, BufferedValue)> = Vec::new();

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            match key.as_str() {
              "type" => {
                if kind.is_some() {
                  return Err(Error::duplicate_field("type"));
                }
                let k: Utf8Bytes = map.next_value()?;
                #[cfg(feature = "strict-serde")]
                if !KNOWN.contains(&k.as_str()) {
                  return Err(Error::unknown_variant(k.as_str(), KNOWN));
                }
                kind = Some(k);
              }
              "data" => {
                if parsed.is_some() || buffered_data.is_some() {
                  return Err(Error::duplicate_field("data"));
                }
                match kind.as_deref() {
                  Some("default") => {
                    return Err(Error::custom("unexpected `data` field for `default`"));
                  }
                  Some("order") => parsed = Some(ExchangeResponseData::Order(map.next_value()?)),
                  Some("cancel") => parsed = Some(ExchangeResponseData::Cancel(map.next_value()?)),
                  Some("twapOrder") => {
                    parsed = Some(ExchangeResponseData::TwapOrder(map.next_value()?));
                  }
                  Some("twapCancel") => {
                    parsed = Some(ExchangeResponseData::TwapCancel(map.next_value()?));
                  }
                  Some("trailingStop") => {
                    parsed = Some(ExchangeResponseData::TrailingStop(map.next_value()?));
                  }
                  Some("createSubAccount") => {
                    parsed = Some(ExchangeResponseData::CreateSubAccount(map.next_value()?));
                  }
                  Some("createVault") => {
                    parsed = Some(ExchangeResponseData::CreateVault(map.next_value()?));
                  }
                  _ => buffered_data = Some(map.next_value()?),
                }
              }
              #[cfg(feature = "strict-serde")]
              unknown => return Err(Error::unknown_field(unknown, &["type", "data"])),
              #[cfg(not(feature = "strict-serde"))]
              other_key => match kind.as_deref() {
                Some(k) if KNOWN.contains(&k) => {
                  let _ = map.next_value::<IgnoredAny>()?;
                }
                _ => {
                  let val: BufferedValue = map.next_value()?;
                  extra_entries.push((BufferedValue::Str(other_key.to_owned()), val));
                }
              },
            }
          }

          match kind {
            None => Err(Error::missing_field("type")),
            Some(k) if k.as_str() == "default" => {
              if buffered_data.is_some() {
                return Err(Error::custom("unexpected `data` field for `default`"));
              }
              Ok(ExchangeResponseData::Default)
            }
            Some(k) if KNOWN.contains(&k.as_str()) => {
              if let Some(p) = parsed {
                return Ok(p);
              }
              let buf = buffered_data.ok_or_else(|| Error::missing_field("data"))?;
              let de = BufferedDeserializer::<A::Error>::new(buf);
              match k.as_str() {
                "order" => OrderStatuses::deserialize(de).map(ExchangeResponseData::Order),
                "cancel" => CancelStatuses::deserialize(de).map(ExchangeResponseData::Cancel),
                "twapOrder" => {
                  TwapOrderStatusData::deserialize(de).map(ExchangeResponseData::TwapOrder)
                }
                "twapCancel" => {
                  TwapCancelStatusData::deserialize(de).map(ExchangeResponseData::TwapCancel)
                }
                "trailingStop" => {
                  RestingOrderStatus::deserialize(de).map(ExchangeResponseData::TrailingStop)
                }
                "createSubAccount" => {
                  Address::deserialize(de).map(ExchangeResponseData::CreateSubAccount)
                }
                "createVault" => Address::deserialize(de).map(ExchangeResponseData::CreateVault),
                _ => unreachable!(),
              }
            }
            Some(k) => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(k.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              {
                let mut entries = Vec::with_capacity(2 + extra_entries.len());
                entries.push((
                  BufferedValue::Str(String::from("type")),
                  BufferedValue::Str(k.as_str().to_owned()),
                ));
                if let Some(buf) = buffered_data {
                  entries.push((BufferedValue::Str(String::from("data")), buf));
                }
                entries.extend(extra_entries);
                Ok(ExchangeResponseData::Other(unknown_from_map_entries(
                  k, entries,
                )))
              }
            }
          }
        }
      }

      deserializer.deserialize_map(ResponseDataVisitor)
    }
  }
};
