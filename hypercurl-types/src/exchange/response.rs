use alloy_primitives::{Address, B128};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, Utf8Bytes, info::OrderId};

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
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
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
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum CancelStatus {
  /// The order was canceled successfully.
  Success,
  /// The cancel failed with an exchange error string.
  Error(Utf8Bytes),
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
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum TwapOrderStatus {
  /// The TWAP order is running.
  Running(TwapRunningStatus),
  /// The TWAP order was rejected with an error message.
  Error(Utf8Bytes),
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
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum TwapCancelStatus {
  /// The TWAP order was canceled successfully.
  Success,
  /// The TWAP cancel failed with an error message.
  Error(Utf8Bytes),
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
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(
  feature = "serde",
  serde(tag = "type", content = "data", rename_all = "camelCase")
)]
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
}
