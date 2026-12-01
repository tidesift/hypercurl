use alloy_primitives::B128;
use derive_more::{Display, From, IsVariant, TryUnwrap, Unwrap};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{Decimal, ImmutableSlice, error::ParseOrderSideError, info::MarketIdentifier};

numeric_value!(
  OrderId,
  u64,
  "Unique exchange-assigned order identifier (`oid`)."
);

/// Order identifier accepted by the `orderStatus` info endpoint: either a numeric
/// exchange [`OrderId`] (`oid`) or a 16-byte client order identifier (`cloid`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[display("{}", self.as_str())]
pub enum OrderSide {
  /// Bid / buy side (`"B"`).
  #[cfg_attr(feature = "serde", serde(rename = "B"))]
  Bid,
  /// Ask / sell side (`"A"`).
  #[cfg_attr(feature = "serde", serde(rename = "A"))]
  Ask,
}

impl OrderSide {
  /// Returns the wire-format side string (`"B"` or `"A"`).
  #[inline(always)]
  pub const fn as_str(&self) -> &'static str {
    match self {
      Self::Bid => "B",
      Self::Ask => "A",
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

  fn from_str_inner<S>(src: S) -> Result<Self, ParseOrderSideError>
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "B" => Ok(Self::Bid),
      "A" => Ok(Self::Ask),
      _ => Err(ParseOrderSideError(src.into())),
    }
  }
}

closed_str_enum_impls!(OrderSide, ParseOrderSideError);

/// Human-readable order type reported by `frontendOpenOrders`, `historicalOrders`, and `orderStatus`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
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
  Other(SmolStr),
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
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "Limit" => Self::Limit,
      "Market" => Self::Market,
      "Stop Limit" => Self::StopLimit,
      "Stop Market" => Self::StopMarket,
      "Take Profit Limit" => Self::TakeProfitLimit,
      "Take Profit Market" => Self::TakeProfitMarket,
      "TWAP" => Self::Twap,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(OrderType, "an order type string");

/// Time-in-force policy reported on orders by `frontendOpenOrders`, `historicalOrders`, and `orderStatus`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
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
  Other(SmolStr),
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
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "Gtc" => Self::Gtc,
      "Ioc" => Self::Ioc,
      "Alo" => Self::Alo,
      "FrontendMarket" => Self::FrontendMarket,
      "LiquidationMarket" => Self::LiquidationMarket,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(TimeInForce, "a time-in-force string");

/// Lifecycle status of an order reported by `historicalOrders` and `orderStatus`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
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
  Other(SmolStr),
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
    S: AsRef<str> + Into<SmolStr>,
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
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(OrderStatusKind, "an order status string");

/// Basic resting open order returned by the `openOrders` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BasicOpenOrder {
  coin: MarketIdentifier,
  side: OrderSide,
  limit_px: Decimal,
  sz: Decimal,
  oid: OrderId,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  timestamp: Timestamp,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  orig_sz: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cloid: Option<B128>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  reduce_only: Option<bool>,
}

impl BasicOpenOrder {
  /// Returns the market identifier for this order.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the order side (`"B"` or `"A"`).
  #[inline(always)]
  pub const fn side(&self) -> OrderSide {
    self.side
  }

  /// Returns the limit price of the order.
  #[inline(always)]
  pub const fn limit_px(&self) -> &Decimal {
    &self.limit_px
  }

  /// Returns the remaining unfilled size of the order.
  #[inline(always)]
  pub const fn sz(&self) -> &Decimal {
    &self.sz
  }

  /// Returns the exchange-assigned order ID.
  #[inline(always)]
  pub const fn oid(&self) -> OrderId {
    self.oid
  }

  /// Returns the UTC creation timestamp of the order.
  #[inline(always)]
  pub const fn timestamp(&self) -> Timestamp {
    self.timestamp
  }

  /// Returns the original order size at placement, if provided.
  #[inline(always)]
  pub const fn orig_sz(&self) -> Option<&Decimal> {
    self.orig_sz.as_ref()
  }

  /// Returns the client order ID, if supplied at placement.
  #[inline(always)]
  pub const fn cloid(&self) -> Option<&B128> {
    self.cloid.as_ref()
  }

  /// Returns whether the order is reduce-only, if provided.
  #[inline(always)]
  pub const fn reduce_only(&self) -> Option<bool> {
    self.reduce_only
  }
}

/// Detailed order representation returned by `frontendOpenOrders`, `historicalOrders`,
/// and `orderStatus`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FrontendOpenOrder {
  coin: MarketIdentifier,
  side: OrderSide,
  limit_px: Decimal,
  sz: Decimal,
  oid: OrderId,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  timestamp: Timestamp,
  trigger_condition: SmolStr,
  is_trigger: bool,
  trigger_px: Decimal,
  children: ImmutableSlice<FrontendOpenOrder>,
  is_position_tpsl: bool,
  reduce_only: bool,
  order_type: OrderType,
  orig_sz: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  tif: Option<TimeInForce>,
  #[cfg_attr(feature = "serde", serde(default))]
  cloid: Option<B128>,
}

impl FrontendOpenOrder {
  /// Returns the market identifier for this order.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the order side (`"B"` or `"A"`).
  #[inline(always)]
  pub const fn side(&self) -> OrderSide {
    self.side
  }

  /// Returns the limit price of the order.
  #[inline(always)]
  pub const fn limit_px(&self) -> &Decimal {
    &self.limit_px
  }

  /// Returns the remaining unfilled size of the order.
  #[inline(always)]
  pub const fn sz(&self) -> &Decimal {
    &self.sz
  }

  /// Returns the exchange-assigned order ID.
  #[inline(always)]
  pub const fn oid(&self) -> OrderId {
    self.oid
  }

  /// Returns the UTC creation timestamp of the order.
  #[inline(always)]
  pub const fn timestamp(&self) -> Timestamp {
    self.timestamp
  }

  /// Returns the human-readable trigger condition string (e.g., `"N/A"`, `"Price below 59157"`).
  #[inline(always)]
  pub const fn trigger_condition(&self) -> &SmolStr {
    &self.trigger_condition
  }

  /// Returns the trigger condition as a string slice.
  #[inline(always)]
  pub fn trigger_condition_ref(&self) -> &str {
    self.trigger_condition.as_str()
  }

  /// Returns `true` if this is a conditional trigger order.
  #[inline(always)]
  pub const fn is_trigger(&self) -> bool {
    self.is_trigger
  }

  /// Returns the trigger price (`0.0` for non-trigger orders).
  #[inline(always)]
  pub const fn trigger_px(&self) -> &Decimal {
    &self.trigger_px
  }

  /// Returns attached child orders (such as TP/SL bracket legs) as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn children(&self) -> &ImmutableSlice<FrontendOpenOrder> {
    &self.children
  }

  /// Returns attached child orders as a slice.
  #[inline(always)]
  pub fn children_ref(&self) -> &[FrontendOpenOrder] {
    self.children.as_ref()
  }

  /// Takes the attached child orders, replacing them with an empty slice.
  #[inline(always)]
  pub fn take_children(&mut self) -> ImmutableSlice<FrontendOpenOrder> {
    self.children.take()
  }

  /// Returns `true` if this order is a position-level take-profit or stop-loss order.
  #[inline(always)]
  pub const fn is_position_tpsl(&self) -> bool {
    self.is_position_tpsl
  }

  /// Returns `true` if this order is reduce-only.
  #[inline(always)]
  pub const fn reduce_only(&self) -> bool {
    self.reduce_only
  }

  /// Returns the order type.
  #[inline(always)]
  pub const fn order_type(&self) -> &OrderType {
    &self.order_type
  }

  /// Returns the original order size at placement.
  #[inline(always)]
  pub const fn orig_sz(&self) -> &Decimal {
    &self.orig_sz
  }

  /// Returns the time-in-force policy, if applicable (`None` for trigger orders without TIF).
  #[inline(always)]
  pub const fn tif(&self) -> Option<&TimeInForce> {
    self.tif.as_ref()
  }

  /// Returns the client order ID, if one was supplied at placement.
  #[inline(always)]
  pub const fn cloid(&self) -> Option<&B128> {
    self.cloid.as_ref()
  }
}

/// Historical or tracked order record pairing a [`FrontendOpenOrder`] with its lifecycle status
/// and last status-change timestamp (returned by `historicalOrders` and inside `orderStatus`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct HistoricalOrder {
  order: FrontendOpenOrder,
  status: OrderStatusKind,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  status_timestamp: Timestamp,
}

impl HistoricalOrder {
  /// Returns the underlying order details.
  #[inline(always)]
  pub const fn order(&self) -> &FrontendOpenOrder {
    &self.order
  }

  /// Consumes the record and returns the underlying order details.
  #[inline(always)]
  pub fn into_order(self) -> FrontendOpenOrder {
    self.order
  }

  /// Returns the order's current or final lifecycle status.
  #[inline(always)]
  pub const fn status(&self) -> &OrderStatusKind {
    &self.status
  }

  /// Returns the UTC timestamp when `status` was recorded.
  #[inline(always)]
  pub const fn status_timestamp(&self) -> Timestamp {
    self.status_timestamp
  }
}

/// Response returned by the `orderStatus` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum OrderStatusResponse {
  /// The queried order was found (`{"status": "order", "order": {...}}`).
  Order(Box<HistoricalOrder>),
  /// No order matching the supplied `oid` or `cloid` was found (`{"status": "unknownOid"}`).
  UnknownOid,
}

impl From<HistoricalOrder> for OrderStatusResponse {
  #[inline(always)]
  fn from(order: HistoricalOrder) -> Self {
    Self::Order(Box::new(order))
  }
}

impl OrderStatusResponse {
  /// Returns a reference to the matched [`HistoricalOrder`], or `None` if `UnknownOid`.
  #[inline(always)]
  pub fn order(&self) -> Option<&HistoricalOrder> {
    match self {
      Self::Order(order) => Some(order),
      Self::UnknownOid => None,
    }
  }

  /// Consumes the response and returns the matched [`HistoricalOrder`], or `None` if `UnknownOid`.
  #[inline(always)]
  pub fn into_order(self) -> Option<HistoricalOrder> {
    match self {
      Self::Order(order) => Some(*order),
      Self::UnknownOid => None,
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, MapAccess, Visitor},
    ser::SerializeStruct,
  };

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
          let mut status: Option<SmolStr> = None;
          let mut order: Option<Box<HistoricalOrder>> = None;

          while let Some(key) = map.next_key::<SmolStr>()? {
            match key.as_str() {
              "status" => {
                if status.is_some() {
                  return Err(Error::duplicate_field("status"));
                }
                status = Some(map.next_value()?);
              }
              "order" => {
                if order.is_some() {
                  return Err(Error::duplicate_field("order"));
                }
                order = Some(map.next_value()?);
              }
              #[cfg(feature = "strict-serde")]
              unknown => {
                return Err(Error::unknown_field(unknown, &["status", "order"]));
              }
              #[cfg(not(feature = "strict-serde"))]
              _ => {
                let _ = map.next_value::<IgnoredAny>()?;
              }
            }
          }

          match status.as_deref() {
            Some("order") => {
              let order = order.ok_or_else(|| Error::missing_field("order"))?;
              Ok(OrderStatusResponse::Order(order))
            }
            Some("unknownOid") => {
              if order.is_some() {
                return Err(Error::custom("unexpected `order` field for `unknownOid`"));
              }
              Ok(OrderStatusResponse::UnknownOid)
            }
            Some(other) => Err(Error::unknown_variant(other, &["order", "unknownOid"])),
            None => Err(Error::missing_field("status")),
          }
        }
      }

      deserializer.deserialize_map(OrderStatusResponseVisitor)
    }
  }
};
