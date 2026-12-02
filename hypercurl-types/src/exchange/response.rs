use alloy_primitives::{Address, B128};
use derive_more::{IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{Decimal, info::OrderId};

/// Wire response envelope returned by `POST /exchange`.
///
/// Hyperliquid returns either `{"status":"ok","response":...}` or
/// `{"status":"err","response":"<error message>"}`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
pub enum ExchangeResponse<D = ExchangeResponseData> {
  /// The exchange accepted and processed the signed action.
  Ok(D),
  /// The exchange rejected the request with an error message.
  Err(SmolStr),
}

impl<D> ExchangeResponse<D> {
  /// Converts this exchange envelope into a standard `Result`.
  #[inline]
  pub fn into_result(self) -> Result<D, SmolStr> {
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
    de::{self, MapAccess, Visitor},
    ser::SerializeMap,
  };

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

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let mut status: Option<SmolStr> = None;
          let mut ok_response: Option<D> = None;
          let mut err_response: Option<SmolStr> = None;

          while let Some(key) = map.next_key::<SmolStr>()? {
            match key.as_str() {
              "status" => {
                if status.is_some() {
                  return Err(de::Error::duplicate_field("status"));
                }
                status = Some(map.next_value()?);
              }
              "response" => match status.as_deref() {
                Some("ok") => {
                  if ok_response.is_some() {
                    return Err(de::Error::duplicate_field("response"));
                  }
                  ok_response = Some(map.next_value()?);
                }
                Some("err") => {
                  if err_response.is_some() {
                    return Err(de::Error::duplicate_field("response"));
                  }
                  err_response = Some(map.next_value()?);
                }
                Some(other) => {
                  return Err(de::Error::unknown_variant(other, &["ok", "err"]));
                }
                None => {
                  return Err(de::Error::custom(
                    "`status` field must appear before `response` in /exchange envelope",
                  ));
                }
              },
              #[cfg(feature = "strict-serde")]
              other => {
                return Err(de::Error::unknown_field(other, &["status", "response"]));
              }
              #[cfg(not(feature = "strict-serde"))]
              _ => {
                let _ = map.next_value::<de::IgnoredAny>()?;
              }
            }
          }

          match status.as_deref() {
            Some("ok") => Ok(ExchangeResponse::Ok(
              ok_response.ok_or_else(|| de::Error::missing_field("response"))?,
            )),
            Some("err") => Ok(ExchangeResponse::Err(
              err_response.ok_or_else(|| de::Error::missing_field("response"))?,
            )),
            Some(other) => Err(de::Error::unknown_variant(other, &["ok", "err"])),
            None => Err(de::Error::missing_field("status")),
          }
        }
      }

      deserializer.deserialize_map(EnvelopeVisitor(core::marker::PhantomData))
    }
  }
};

/// Resting limit order confirmation inside [`OrderStatus::Resting`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RestingOrderStatus {
  oid: OrderId,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cloid: Option<B128>,
}

impl RestingOrderStatus {
  /// Creates a resting order status.
  #[inline(always)]
  pub const fn new(oid: OrderId, cloid: Option<B128>) -> Self {
    Self { oid, cloid }
  }

  /// Returns the assigned exchange order ID.
  #[inline(always)]
  pub const fn oid(&self) -> OrderId {
    self.oid
  }

  /// Returns the client order ID, if one was supplied.
  #[inline(always)]
  pub const fn cloid(&self) -> Option<B128> {
    self.cloid
  }
}

/// Immediate fill confirmation inside [`OrderStatus::Filled`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FilledOrderStatus {
  total_sz: Decimal,
  avg_px: Decimal,
  oid: OrderId,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cloid: Option<B128>,
}

impl FilledOrderStatus {
  /// Creates a filled order status.
  #[inline(always)]
  pub const fn new(total_sz: Decimal, avg_px: Decimal, oid: OrderId, cloid: Option<B128>) -> Self {
    Self {
      total_sz,
      avg_px,
      oid,
      cloid,
    }
  }

  /// Returns the total filled size.
  #[inline(always)]
  pub const fn total_sz(&self) -> Decimal {
    self.total_sz
  }

  /// Returns the volume-weighted average fill price.
  #[inline(always)]
  pub const fn avg_px(&self) -> Decimal {
    self.avg_px
  }

  /// Returns the assigned exchange order ID.
  #[inline(always)]
  pub const fn oid(&self) -> OrderId {
    self.oid
  }

  /// Returns the client order ID, if one was supplied.
  #[inline(always)]
  pub const fn cloid(&self) -> Option<B128> {
    self.cloid
  }
}

/// Per-order result returned in `order` / `modify` / `batchModify` responses.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum OrderStatus {
  /// The order is resting on the book.
  Resting(RestingOrderStatus),
  /// The order filled immediately.
  Filled(FilledOrderStatus),
  /// The order failed with an exchange error string.
  Error(SmolStr),
  /// The order is waiting for fill.
  WaitingForFill,
  /// Conditional trigger order accepted and waiting for trigger price.
  WaitingForTrigger,
}

/// Payload for [`ExchangeResponseData::Order`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderStatuses {
  statuses: Vec<OrderStatus>,
}

impl OrderStatuses {
  /// Creates a new [`OrderStatuses`] payload.
  #[inline(always)]
  pub const fn new(statuses: Vec<OrderStatus>) -> Self {
    Self { statuses }
  }

  /// Returns the per-order statuses in request order.
  #[inline(always)]
  pub fn statuses(&self) -> &[OrderStatus] {
    self.statuses.as_slice()
  }

  /// Consumes this wrapper and returns the inner status vector.
  #[inline(always)]
  pub fn into_statuses(self) -> Vec<OrderStatus> {
    self.statuses
  }
}

/// Per-cancel result returned in `cancel` / `cancelByCloid` responses.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum CancelStatus {
  /// The order was canceled successfully.
  Success,
  /// The cancel failed with an exchange error string.
  Error(SmolStr),
}

/// Payload for [`ExchangeResponseData::Cancel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelStatuses {
  statuses: Vec<CancelStatus>,
}

impl CancelStatuses {
  /// Creates a new [`CancelStatuses`] payload.
  #[inline(always)]
  pub const fn new(statuses: Vec<CancelStatus>) -> Self {
    Self { statuses }
  }

  /// Returns the per-cancel statuses in request order.
  #[inline(always)]
  pub fn statuses(&self) -> &[CancelStatus] {
    self.statuses.as_slice()
  }

  /// Consumes this wrapper and returns the inner status vector.
  #[inline(always)]
  pub fn into_statuses(self) -> Vec<CancelStatus> {
    self.statuses
  }
}

/// Running TWAP confirmation inside [`TwapOrderStatus::Running`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapRunningStatus {
  twap_id: u64,
}

impl TwapRunningStatus {
  /// Creates a running TWAP status with the assigned `twap_id`.
  #[inline(always)]
  pub const fn new(twap_id: u64) -> Self {
    Self { twap_id }
  }

  /// Returns the assigned TWAP identifier.
  #[inline(always)]
  pub const fn twap_id(&self) -> u64 {
    self.twap_id
  }
}

/// Status returned inside a `twapOrder` exchange response.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum TwapOrderStatus {
  /// The TWAP order is running.
  Running(TwapRunningStatus),
  /// The TWAP order was rejected with an error message.
  Error(SmolStr),
}

/// Payload for [`ExchangeResponseData::TwapOrder`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapOrderStatusData {
  status: TwapOrderStatus,
}

impl TwapOrderStatusData {
  /// Creates a new [`TwapOrderStatusData`].
  #[inline(always)]
  pub const fn new(status: TwapOrderStatus) -> Self {
    Self { status }
  }

  /// Returns the TWAP order status.
  #[inline(always)]
  pub const fn status(&self) -> &TwapOrderStatus {
    &self.status
  }
}

/// Status returned inside a `twapCancel` exchange response.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum TwapCancelStatus {
  /// The TWAP order was canceled successfully.
  Success,
  /// The TWAP cancel failed with an error message.
  Error(SmolStr),
}

/// Payload for [`ExchangeResponseData::TwapCancel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapCancelStatusData {
  status: TwapCancelStatus,
}

impl TwapCancelStatusData {
  /// Creates a new [`TwapCancelStatusData`].
  #[inline(always)]
  pub const fn new(status: TwapCancelStatus) -> Self {
    Self { status }
  }

  /// Returns the TWAP cancel status.
  #[inline(always)]
  pub const fn status(&self) -> &TwapCancelStatus {
    &self.status
  }
}

/// Typed payload carried inside [`ExchangeResponse::Ok`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
  /// Sub-account creation response returning the created sub-account address.
  CreateSubAccount(Address),
  /// Vault creation response returning the created vault address.
  CreateVault(Address),
}
