use alloy_primitives::B128;
use derive_more::{Display, From};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, ImmutableSlice, IntoUtf8Bytes, UnknownMessage, Utf8Bytes, info::MarketIdentifier,
};

numeric_value!(
  OrderId,
  u64,
  "Unique exchange-assigned order identifier (`oid`)."
);

/// Order identifier accepted by the `orderStatus` info endpoint: either a numeric
/// exchange [`OrderId`] (`oid`) or a 16-byte client order identifier (`cloid`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum OrderLookupId {
  /// Exchange-assigned numeric order ID (`u64`).
  Oid(OrderId),
  /// Client-assigned 16-byte order ID (`0x`-prefixed 32-hex-character string).
  Cloid(B128),
}

impl From<u64> for OrderLookupId {
  #[inline(always)]
  fn from(oid: u64) -> Self {
    Self::Oid(OrderId::new(oid))
  }
}

/// Direction of an order or fill on the order book (`"B"` for bid/buy, `"A"` for ask/sell).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum OrderSide {
  /// Bid / buy side (`"B"`).
  Bid,
  /// Ask / sell side (`"A"`).
  Ask,
  /// An order side string not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl OrderSide {
  /// Returns the wire-format order side string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Bid => "B",
      Self::Ask => "A",
      Self::Other(s) => s.as_str(),
    }
  }

  /// Returns `true` if this is the buy (`"B"`) side.
  #[inline(always)]
  pub const fn is_buy(&self) -> bool {
    matches!(self, Self::Bid)
  }

  /// Returns `true` if this is the sell (`"A"`) side.
  #[inline(always)]
  pub const fn is_sell(&self) -> bool {
    matches!(self, Self::Ask)
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "B" => Self::Bid,
      "A" => Self::Ask,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(OrderSide, "an order side string");

/// Human-readable order type reported by `frontendOpenOrders`, `historicalOrders`, and `orderStatus`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum OrderType {
  /// Standard limit order (`"Limit"`).
  Limit,
  /// Market order (`"Market"`).
  Market,
  /// Stop limit trigger order (`"Stop Limit"`).
  StopLimit,
  /// Stop market trigger order (`"Stop Market"`).
  StopMarket,
  /// Take-profit limit trigger order (`"Take Profit Limit"`).
  TakeProfitLimit,
  /// Take-profit market trigger order (`"Take Profit Market"`).
  TakeProfitMarket,
  /// Time-weighted average price order (`"TWAP"`).
  Twap,
  /// An order type not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl OrderType {
  /// Returns the wire-format order type string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Limit => "Limit",
      Self::Market => "Market",
      Self::StopLimit => "Stop Limit",
      Self::StopMarket => "Stop Market",
      Self::TakeProfitLimit => "Take Profit Limit",
      Self::TakeProfitMarket => "Take Profit Market",
      Self::Twap => "TWAP",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "Limit" => Self::Limit,
      "Market" => Self::Market,
      "Stop Limit" => Self::StopLimit,
      "Stop Market" => Self::StopMarket,
      "Take Profit Limit" => Self::TakeProfitLimit,
      "Take Profit Market" => Self::TakeProfitMarket,
      "TWAP" => Self::Twap,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(OrderType, "an order type string");

/// Time-in-force policy reported on orders by `frontendOpenOrders`, `historicalOrders`, and `orderStatus`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum TimeInForce {
  /// Good-til-canceled (`"Gtc"`).
  Gtc,
  /// Immediate-or-cancel (`"Ioc"`).
  Ioc,
  /// Add-liquidity-only / post-only (`"Alo"`).
  Alo,
  /// Frontend market order (`"FrontendMarket"`).
  FrontendMarket,
  /// Liquidation market order (`"LiquidationMarket"`).
  LiquidationMarket,
  /// A time-in-force policy not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl TimeInForce {
  /// Returns the wire-format time-in-force string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Gtc => "Gtc",
      Self::Ioc => "Ioc",
      Self::Alo => "Alo",
      Self::FrontendMarket => "FrontendMarket",
      Self::LiquidationMarket => "LiquidationMarket",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "Gtc" => Self::Gtc,
      "Ioc" => Self::Ioc,
      "Alo" => Self::Alo,
      "FrontendMarket" => Self::FrontendMarket,
      "LiquidationMarket" => Self::LiquidationMarket,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(TimeInForce, "a time-in-force string");

/// Lifecycle status of an order reported by `historicalOrders` and `orderStatus`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum OrderStatusKind {
  /// Placed and currently resting on the book (`"open"`).
  Open,
  /// Completely filled (`"filled"`).
  Filled,
  /// Canceled by the user (`"canceled"`).
  Canceled,
  /// Conditional trigger order has been triggered (`"triggered"`).
  Triggered,
  /// Rejected at placement (`"rejected"`).
  Rejected,
  /// Canceled due to insufficient margin (`"marginCanceled"`).
  MarginCanceled,
  /// Canceled due to a vault withdrawal (`"vaultWithdrawalCanceled"`).
  VaultWithdrawalCanceled,
  /// Canceled because open interest was at its hard cap (`"openInterestCapCanceled"`).
  OpenInterestCapCanceled,
  /// Canceled by self-trade prevention (`"selfTradeCanceled"`).
  SelfTradeCanceled,
  /// Reduce-only order canceled because it could no longer reduce the position (`"reduceOnlyCanceled"`).
  ReduceOnlyCanceled,
  /// Bracket/TP-SL order canceled because its sibling filled (`"siblingFilledCanceled"`).
  SiblingFilledCanceled,
  /// Canceled because the asset was delisted (`"delistedCanceled"`).
  DelistedCanceled,
  /// Canceled due to account liquidation (`"liquidatedCanceled"`).
  LiquidatedCanceled,
  /// Canceled by a scheduled cancel dead-man's switch (`"scheduledCancel"`).
  ScheduledCancel,
  /// Rejected because limit price did not conform to tick size (`"tickRejected"`).
  TickRejected,
  /// Rejected because order notional was below the minimum trade size (`"minTradeNtlRejected"`).
  MinTradeNtlRejected,
  /// Rejected due to insufficient perpetual margin (`"perpMarginRejected"`).
  PerpMarginRejected,
  /// Rejected because a reduce-only order would have increased or opened a position (`"reduceOnlyRejected"`).
  ReduceOnlyRejected,
  /// Rejected because an ALO (post-only) order would have crossed the book (`"badAloPxRejected"`).
  BadAloPxRejected,
  /// Rejected because an IOC order could not immediately match (`"iocCancelRejected"`).
  IocCancelRejected,
  /// Rejected due to an invalid trigger price (`"badTriggerPxRejected"`).
  BadTriggerPxRejected,
  /// Rejected because a market order encountered no liquidity (`"marketOrderNoLiquidityRejected"`).
  MarketOrderNoLiquidityRejected,
  /// Rejected because increasing a position is disallowed at the OI cap (`"positionIncreaseAtOpenInterestCapRejected"`).
  PositionIncreaseAtOpenInterestCapRejected,
  /// Rejected because flipping a position is disallowed at the OI cap (`"positionFlipAtOpenInterestCapRejected"`).
  PositionFlipAtOpenInterestCapRejected,
  /// Rejected because the order was too aggressive at the OI cap (`"tooAggressiveAtOpenInterestCapRejected"`).
  TooAggressiveAtOpenInterestCapRejected,
  /// Rejected because open interest increase was disallowed (`"openInterestIncreaseRejected"`).
  OpenInterestIncreaseRejected,
  /// Rejected due to insufficient spot balance (`"insufficientSpotBalanceRejected"`).
  InsufficientSpotBalanceRejected,
  /// Rejected because order price was too far from the oracle price (`"oracleRejected"`).
  OracleRejected,
  /// Rejected because the order exceeded the perpetual max position limit (`"perpMaxPositionRejected"`).
  PerpMaxPositionRejected,
  /// An order status not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl OrderStatusKind {
  /// Returns the wire-format order status string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Open => "open",
      Self::Filled => "filled",
      Self::Canceled => "canceled",
      Self::Triggered => "triggered",
      Self::Rejected => "rejected",
      Self::MarginCanceled => "marginCanceled",
      Self::VaultWithdrawalCanceled => "vaultWithdrawalCanceled",
      Self::OpenInterestCapCanceled => "openInterestCapCanceled",
      Self::SelfTradeCanceled => "selfTradeCanceled",
      Self::ReduceOnlyCanceled => "reduceOnlyCanceled",
      Self::SiblingFilledCanceled => "siblingFilledCanceled",
      Self::DelistedCanceled => "delistedCanceled",
      Self::LiquidatedCanceled => "liquidatedCanceled",
      Self::ScheduledCancel => "scheduledCancel",
      Self::TickRejected => "tickRejected",
      Self::MinTradeNtlRejected => "minTradeNtlRejected",
      Self::PerpMarginRejected => "perpMarginRejected",
      Self::ReduceOnlyRejected => "reduceOnlyRejected",
      Self::BadAloPxRejected => "badAloPxRejected",
      Self::IocCancelRejected => "iocCancelRejected",
      Self::BadTriggerPxRejected => "badTriggerPxRejected",
      Self::MarketOrderNoLiquidityRejected => "marketOrderNoLiquidityRejected",
      Self::PositionIncreaseAtOpenInterestCapRejected => {
        "positionIncreaseAtOpenInterestCapRejected"
      }
      Self::PositionFlipAtOpenInterestCapRejected => "positionFlipAtOpenInterestCapRejected",
      Self::TooAggressiveAtOpenInterestCapRejected => "tooAggressiveAtOpenInterestCapRejected",
      Self::OpenInterestIncreaseRejected => "openInterestIncreaseRejected",
      Self::InsufficientSpotBalanceRejected => "insufficientSpotBalanceRejected",
      Self::OracleRejected => "oracleRejected",
      Self::PerpMaxPositionRejected => "perpMaxPositionRejected",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "open" => Self::Open,
      "filled" => Self::Filled,
      "canceled" => Self::Canceled,
      "triggered" => Self::Triggered,
      "rejected" => Self::Rejected,
      "marginCanceled" => Self::MarginCanceled,
      "vaultWithdrawalCanceled" => Self::VaultWithdrawalCanceled,
      "openInterestCapCanceled" => Self::OpenInterestCapCanceled,
      "selfTradeCanceled" => Self::SelfTradeCanceled,
      "reduceOnlyCanceled" => Self::ReduceOnlyCanceled,
      "siblingFilledCanceled" => Self::SiblingFilledCanceled,
      "delistedCanceled" => Self::DelistedCanceled,
      "liquidatedCanceled" => Self::LiquidatedCanceled,
      "scheduledCancel" => Self::ScheduledCancel,
      "tickRejected" => Self::TickRejected,
      "minTradeNtlRejected" => Self::MinTradeNtlRejected,
      "perpMarginRejected" => Self::PerpMarginRejected,
      "reduceOnlyRejected" => Self::ReduceOnlyRejected,
      "badAloPxRejected" => Self::BadAloPxRejected,
      "iocCancelRejected" => Self::IocCancelRejected,
      "badTriggerPxRejected" => Self::BadTriggerPxRejected,
      "marketOrderNoLiquidityRejected" => Self::MarketOrderNoLiquidityRejected,
      "positionIncreaseAtOpenInterestCapRejected" => {
        Self::PositionIncreaseAtOpenInterestCapRejected
      }
      "positionFlipAtOpenInterestCapRejected" => Self::PositionFlipAtOpenInterestCapRejected,
      "tooAggressiveAtOpenInterestCapRejected" => Self::TooAggressiveAtOpenInterestCapRejected,
      "openInterestIncreaseRejected" => Self::OpenInterestIncreaseRejected,
      "insufficientSpotBalanceRejected" => Self::InsufficientSpotBalanceRejected,
      "oracleRejected" => Self::OracleRejected,
      "perpMaxPositionRejected" => Self::PerpMaxPositionRejected,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(OrderStatusKind, "an order status string");

/// Basic resting open order returned by the `openOrders` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BasicOpenOrder {
  /// The market identifier for this order.
  coin: MarketIdentifier,
  /// The order side (`"B"` or `"A"`).
  side: OrderSide,
  /// The limit price of the order.
  limit_px: Decimal,
  /// The remaining unfilled size of the order.
  sz: Decimal,
  /// The exchange-assigned order ID.
  oid: OrderId,
  /// The UTC creation timestamp of the order.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  timestamp: Timestamp,
  /// The original order size at placement, if provided.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  orig_sz: Option<Decimal>,
  /// The client order ID, if supplied at placement.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cloid: Option<B128>,
  /// Whether the order is reduce-only, if provided.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reduce_only: Option<bool>,
}

/// Detailed order representation returned by `frontendOpenOrders`, `historicalOrders`,
/// and `orderStatus`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FrontendOpenOrder {
  /// The market identifier for this order.
  coin: MarketIdentifier,
  /// The order side (`"B"` or `"A"`).
  side: OrderSide,
  /// The limit price of the order.
  limit_px: Decimal,
  /// The remaining unfilled size of the order.
  sz: Decimal,
  /// The exchange-assigned order ID.
  oid: OrderId,
  /// The UTC creation timestamp of the order.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  timestamp: Timestamp,
  /// The human-readable trigger condition string (e.g., `"N/A"`, `"Price below 59157"`).
  #[view(get(by = ref), get(name = trigger_condition_ref, attrs(inline)))]
  trigger_condition: Utf8Bytes,
  /// `true` if this is a conditional trigger order.
  is_trigger: bool,
  /// The trigger price (`0.0` for non-trigger orders).
  trigger_px: Decimal,
  /// Attached child orders (such as TP/SL bracket legs).
  #[view(
    get(by = ref),
    get(name = children_ref, attrs(inline)),
    take(attrs(inline)),
  )]
  children: ImmutableSlice<FrontendOpenOrder>,
  /// `true` if this order is a position-level take-profit or stop-loss order.
  is_position_tpsl: bool,
  /// `true` if this order is reduce-only.
  reduce_only: bool,
  /// The order type.
  order_type: OrderType,
  /// The original order size at placement.
  orig_sz: Decimal,
  /// The time-in-force policy, if applicable (`None` for trigger orders without TIF).
  #[cfg_attr(feature = "serde", serde(default))]
  tif: Option<TimeInForce>,
  /// The client order ID, if one was supplied at placement.
  #[view(get(by = as_ref))]
  #[cfg_attr(feature = "serde", serde(default))]
  cloid: Option<B128>,
}

/// Historical or tracked order record pairing a [`FrontendOpenOrder`] with its lifecycle status
/// and last status-change timestamp (returned by `historicalOrders` and inside `orderStatus`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct HistoricalOrder {
  /// The underlying order details.
  #[view(into(attrs(inline)))]
  order: FrontendOpenOrder,
  /// The order's current or final lifecycle status.
  status: OrderStatusKind,
  /// The UTC timestamp when `status` was recorded.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  status_timestamp: Timestamp,
}

/// Response returned by the `orderStatus` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum OrderStatusResponse {
  /// The queried order was found (`{"status": "order", "order": {...}}`).
  Order(Box<HistoricalOrder>),
  /// No order matching the supplied `oid` or `cloid` was found (`{"status": "unknownOid"}`).
  UnknownOid,
  /// An `orderStatus` response `"status"` not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// response object written anew as JSON.
  Other(UnknownMessage),
}

impl From<HistoricalOrder> for OrderStatusResponse {
  #[inline(always)]
  fn from(order: HistoricalOrder) -> Self {
    Self::Order(Box::new(order))
  }
}

impl OrderStatusResponse {
  /// Returns a reference to the matched [`HistoricalOrder`], or `None` if `UnknownOid` or `Other`.
  #[inline(always)]
  pub fn order(&self) -> Option<&HistoricalOrder> {
    match self {
      Self::Order(order) => Some(order),
      Self::UnknownOid | Self::Other(_) => None,
    }
  }

  /// Consumes the response and returns the matched [`HistoricalOrder`], or `None` if `UnknownOid` or `Other`.
  #[inline(always)]
  pub fn into_order(self) -> Option<HistoricalOrder> {
    match self {
      Self::Order(order) => Some(*order),
      Self::UnknownOid | Self::Other(_) => None,
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  #[cfg(not(feature = "strict-serde"))]
  use crate::utils::serde::unknown_json::unknown_from_map_entries;
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, MapAccess, Visitor},
    ser::SerializeStruct,
  };
  use tidecurl_utils::serde_ext::{BufferedDeserializer, BufferedValue};

  impl Serialize for OrderStatusResponse {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Order(order) => {
          let mut state = serializer.serialize_struct("OrderStatusResponse", 2)?;
          state.serialize_field("status", "order")?;
          state.serialize_field("order", order)?;
          state.end()
        }
        Self::UnknownOid => {
          let mut state = serializer.serialize_struct("OrderStatusResponse", 1)?;
          state.serialize_field("status", "unknownOid")?;
          state.end()
        }
        Self::Other(unknown) => {
          let mut state = serializer.serialize_struct("OrderStatusResponse", 1)?;
          state.serialize_field("status", unknown.name())?;
          state.end()
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for OrderStatusResponse {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct OrderStatusResponseVisitor;

      impl<'de> Visitor<'de> for OrderStatusResponseVisitor {
        type Value = OrderStatusResponse;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("an orderStatus response object")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let mut status: Option<Utf8Bytes> = None;
          let mut order: Option<Box<HistoricalOrder>> = None;
          let mut buffered_order: Option<BufferedValue> = None;
          #[cfg(not(feature = "strict-serde"))]
          let mut extra_entries: Vec<(BufferedValue, BufferedValue)> = Vec::new();

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            match key.as_str() {
              "status" => {
                if status.is_some() {
                  return Err(Error::duplicate_field("status"));
                }
                let st: Utf8Bytes = map.next_value()?;
                #[cfg(feature = "strict-serde")]
                if !matches!(st.as_str(), "order" | "unknownOid") {
                  return Err(Error::unknown_variant(
                    st.as_str(),
                    &["order", "unknownOid"],
                  ));
                }
                status = Some(st);
              }
              "order" => {
                if order.is_some() || buffered_order.is_some() {
                  return Err(Error::duplicate_field("order"));
                }
                match status.as_deref() {
                  Some("order") => order = Some(map.next_value()?),
                  Some("unknownOid") => {
                    return Err(Error::custom("unexpected `order` field for `unknownOid`"));
                  }
                  _ => buffered_order = Some(map.next_value()?),
                }
              }
              #[cfg(feature = "strict-serde")]
              unknown => {
                return Err(Error::unknown_field(unknown, &["status", "order"]));
              }
              #[cfg(not(feature = "strict-serde"))]
              other_key => match status.as_deref() {
                Some("order" | "unknownOid") => {
                  let _ = map.next_value::<serde::de::IgnoredAny>()?;
                }
                _ => {
                  let val: BufferedValue = map.next_value()?;
                  extra_entries.push((BufferedValue::Str(other_key.to_owned()), val));
                }
              },
            }
          }

          match status {
            None => Err(Error::missing_field("status")),
            Some(st) if st.as_str() == "order" => {
              let order = match (order, buffered_order) {
                (Some(o), _) => o,
                (None, Some(buf)) => {
                  Box::<HistoricalOrder>::deserialize(BufferedDeserializer::<A::Error>::new(buf))?
                }
                (None, None) => return Err(Error::missing_field("order")),
              };
              Ok(OrderStatusResponse::Order(order))
            }
            Some(st) if st.as_str() == "unknownOid" => {
              if order.is_some() || buffered_order.is_some() {
                return Err(Error::custom("unexpected `order` field for `unknownOid`"));
              }
              Ok(OrderStatusResponse::UnknownOid)
            }
            Some(st) => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(
                st.as_str(),
                &["order", "unknownOid"],
              ));
              #[cfg(not(feature = "strict-serde"))]
              {
                let mut entries = Vec::with_capacity(2 + extra_entries.len());
                entries.push((
                  BufferedValue::Str(String::from("status")),
                  BufferedValue::Str(st.as_str().to_owned()),
                ));
                if let Some(buf) = buffered_order {
                  entries.push((BufferedValue::Str(String::from("order")), buf));
                }
                entries.extend(extra_entries);
                Ok(OrderStatusResponse::Other(unknown_from_map_entries(
                  st, entries,
                )))
              }
            }
          }
        }
      }

      deserializer.deserialize_map(OrderStatusResponseVisitor)
    }
  }
};
