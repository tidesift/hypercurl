use alloy_primitives::{Address, B128};
use derive_more::{Display, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{Decimal, info::OrderLookupId};

/// Time-in-force policy for a limit order.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[display("{}", self.as_str())]
pub enum Tif {
  /// Add Liquidity Only (post-only).
  Alo,
  /// Immediate or Cancel.
  Ioc,
  /// Good til Canceled.
  Gtc,
  /// Frontend market order TIF.
  FrontendMarket,
}

impl Tif {
  /// Returns the canonical Hyperliquid wire string.
  #[inline(always)]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Alo => "Alo",
      Self::Ioc => "Ioc",
      Self::Gtc => "Gtc",
      Self::FrontendMarket => "FrontendMarket",
    }
  }
}

/// Take-profit or stop-loss discriminator for trigger orders.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[display("{}", self.as_str())]
pub enum Tpsl {
  /// Take profit (`"tp"`).
  Tp,
  /// Stop loss (`"sl"`).
  Sl,
}

impl Tpsl {
  /// Returns the canonical wire string (`"tp"` or `"sl"`).
  #[inline(always)]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Tp => "tp",
      Self::Sl => "sl",
    }
  }
}

/// Parameters for a limit order (`{"tif":"Gtc"}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LimitOrderType {
  tif: Tif,
}

impl LimitOrderType {
  /// Creates a limit order type with time-in-force `tif`.
  #[inline(always)]
  pub const fn new(tif: Tif) -> Self {
    Self { tif }
  }

  /// Returns the time-in-force policy.
  #[inline(always)]
  pub const fn tif(&self) -> Tif {
    self.tif
  }
}

/// Parameters for a trigger order (`{"isMarket":true,"triggerPx":"100","tpsl":"sl"}`).
///
/// Field declaration order matches Hyperliquid's canonical MsgPack serialization order.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TriggerOrderType {
  is_market: bool,
  trigger_px: Decimal,
  tpsl: Tpsl,
}

impl TriggerOrderType {
  /// Creates a trigger order type, normalizing `trigger_px` to strip trailing zeros.
  #[inline]
  pub fn new(is_market: bool, trigger_px: Decimal, tpsl: Tpsl) -> Self {
    Self {
      is_market,
      trigger_px: trigger_px.normalize(),
      tpsl,
    }
  }

  /// Returns whether the order executes as a market order when triggered.
  #[inline(always)]
  pub const fn is_market(&self) -> bool {
    self.is_market
  }

  /// Returns the trigger price.
  #[inline(always)]
  pub const fn trigger_px(&self) -> Decimal {
    self.trigger_px
  }

  /// Returns whether this is a take-profit or stop-loss trigger.
  #[inline(always)]
  pub const fn tpsl(&self) -> Tpsl {
    self.tpsl
  }
}

/// Order execution type (`{"limit":...}` or `{"trigger":...}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum OrderType {
  /// Standard limit order.
  Limit(LimitOrderType),
  /// Conditional trigger order (TP/SL).
  Trigger(TriggerOrderType),
}

impl OrderType {
  /// Convenience constructor for a limit order with the given [`Tif`].
  #[inline(always)]
  pub const fn limit(tif: Tif) -> Self {
    Self::Limit(LimitOrderType::new(tif))
  }

  /// Convenience constructor for a trigger order.
  #[inline]
  pub fn trigger(is_market: bool, trigger_px: Decimal, tpsl: Tpsl) -> Self {
    Self::Trigger(TriggerOrderType::new(is_market, trigger_px, tpsl))
  }
}

/// Single wire-ready order entry inside [`OrderAction`] / [`ModifyAction`].
///
/// Field declaration order (`a`, `b`, `p`, `s`, `r`, `t`, `c`) is significant for
/// Hyperliquid's canonical MsgPack L1 action hash.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderWire {
  a: u32,
  b: bool,
  p: Decimal,
  s: Decimal,
  r: bool,
  t: OrderType,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  c: Option<B128>,
}

impl OrderWire {
  /// Creates a wire order with normalized price and size strings.
  #[inline]
  pub fn new(
    asset: u32,
    is_buy: bool,
    limit_px: Decimal,
    sz: Decimal,
    reduce_only: bool,
    order_type: OrderType,
  ) -> Self {
    Self {
      a: asset,
      b: is_buy,
      p: limit_px.normalize(),
      s: sz.normalize(),
      r: reduce_only,
      t: order_type,
      c: None,
    }
  }

  /// Attaches an optional 128-bit client order ID (`cloid`).
  #[must_use]
  #[inline(always)]
  pub const fn with_cloid(mut self, cloid: B128) -> Self {
    self.c = Some(cloid);
    self
  }

  /// Returns the numeric asset index (`a`).
  #[inline(always)]
  pub const fn asset(&self) -> u32 {
    self.a
  }

  /// Returns `true` for a buy/bid order (`b`).
  #[inline(always)]
  pub const fn is_buy(&self) -> bool {
    self.b
  }

  /// Returns the limit price (`p`).
  #[inline(always)]
  pub const fn limit_px(&self) -> Decimal {
    self.p
  }

  /// Returns the order size (`s`).
  #[inline(always)]
  pub const fn sz(&self) -> Decimal {
    self.s
  }

  /// Returns `true` if the order is reduce-only (`r`).
  #[inline(always)]
  pub const fn reduce_only(&self) -> bool {
    self.r
  }

  /// Returns the order execution type (`t`).
  #[inline(always)]
  pub const fn order_type(&self) -> OrderType {
    self.t
  }

  /// Returns the optional client order ID (`c`).
  #[inline(always)]
  pub const fn cloid(&self) -> Option<B128> {
    self.c
  }
}

/// Grouping semantics for batch orders inside [`OrderAction`].
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[display("{}", self.as_str())]
pub enum OrderGrouping {
  /// Independent orders (`"na"`).
  #[default]
  Na,
  /// Normal entry + TP/SL bracket (`"normalTpsl"`).
  NormalTpsl,
  /// Position-level TP/SL (`"positionTpsl"`).
  PositionTpsl,
}

impl OrderGrouping {
  /// Returns the canonical wire string.
  #[inline(always)]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Na => "na",
      Self::NormalTpsl => "normalTpsl",
      Self::PositionTpsl => "positionTpsl",
    }
  }
}

/// Optional builder fee attached to [`OrderAction`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BuilderFee {
  b: Address,
  f: u32,
}

impl BuilderFee {
  /// Creates a builder fee specification (`fee_tenths_bps` is in tenths of a basis point).
  #[inline(always)]
  pub const fn new(builder: Address, fee_tenths_bps: u32) -> Self {
    Self {
      b: builder,
      f: fee_tenths_bps,
    }
  }

  /// Returns the builder address (`b`).
  #[inline(always)]
  pub const fn builder(&self) -> Address {
    self.b
  }

  /// Returns the fee in tenths of a basis point (`f`).
  #[inline(always)]
  pub const fn fee_tenths_bps(&self) -> u32 {
    self.f
  }
}

/// L1 action for placing one or more orders (`"type": "order"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OrderAction {
  orders: Vec<OrderWire>,
  grouping: OrderGrouping,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder: Option<BuilderFee>,
}

impl OrderAction {
  /// Creates an order action with default [`OrderGrouping::Na`].
  #[inline(always)]
  pub const fn new(orders: Vec<OrderWire>) -> Self {
    Self {
      orders,
      grouping: OrderGrouping::Na,
      builder: None,
    }
  }

  /// Sets the order grouping mode.
  #[must_use]
  #[inline(always)]
  pub const fn with_grouping(mut self, grouping: OrderGrouping) -> Self {
    self.grouping = grouping;
    self
  }

  /// Attaches an optional builder fee.
  #[must_use]
  #[inline(always)]
  pub const fn with_builder(mut self, builder: BuilderFee) -> Self {
    self.builder = Some(builder);
    self
  }

  /// Returns the orders to submit.
  #[inline(always)]
  pub fn orders(&self) -> &[OrderWire] {
    self.orders.as_slice()
  }

  /// Returns the order grouping mode.
  #[inline(always)]
  pub const fn grouping(&self) -> OrderGrouping {
    self.grouping
  }

  /// Returns the optional builder fee.
  #[inline(always)]
  pub const fn builder(&self) -> Option<BuilderFee> {
    self.builder
  }
}

/// Single cancel-by-oid entry (`{"a":0,"o":1}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelWire {
  a: u32,
  o: u64,
}

impl CancelWire {
  /// Creates a cancel entry for `asset` and `oid`.
  #[inline(always)]
  pub const fn new(asset: u32, oid: u64) -> Self {
    Self { a: asset, o: oid }
  }

  /// Returns the asset index (`a`).
  #[inline(always)]
  pub const fn asset(&self) -> u32 {
    self.a
  }

  /// Returns the exchange order ID (`o`).
  #[inline(always)]
  pub const fn oid(&self) -> u64 {
    self.o
  }
}

/// L1 action for canceling orders by numeric exchange order ID (`"type": "cancel"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelAction {
  cancels: Vec<CancelWire>,
}

impl CancelAction {
  /// Creates a cancel action.
  #[inline(always)]
  pub const fn new(cancels: Vec<CancelWire>) -> Self {
    Self { cancels }
  }

  /// Returns the cancel entries.
  #[inline(always)]
  pub fn cancels(&self) -> &[CancelWire] {
    self.cancels.as_slice()
  }
}

/// Single cancel-by-cloid entry (`{"asset":0,"cloid":"0x..."}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelByCloidWire {
  asset: u32,
  cloid: B128,
}

impl CancelByCloidWire {
  /// Creates a cancel-by-cloid entry.
  #[inline(always)]
  pub const fn new(asset: u32, cloid: B128) -> Self {
    Self { asset, cloid }
  }

  /// Returns the asset index.
  #[inline(always)]
  pub const fn asset(&self) -> u32 {
    self.asset
  }

  /// Returns the 128-bit client order ID.
  #[inline(always)]
  pub const fn cloid(&self) -> B128 {
    self.cloid
  }
}

/// L1 action for canceling orders by client order ID (`"type": "cancelByCloid"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CancelByCloidAction {
  cancels: Vec<CancelByCloidWire>,
}

impl CancelByCloidAction {
  /// Creates a cancel-by-cloid action.
  #[inline(always)]
  pub const fn new(cancels: Vec<CancelByCloidWire>) -> Self {
    Self { cancels }
  }

  /// Returns the cancel entries.
  #[inline(always)]
  pub fn cancels(&self) -> &[CancelByCloidWire] {
    self.cancels.as_slice()
  }
}

/// L1 dead-man's-switch action (`"type": "scheduleCancel"`).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ScheduleCancelAction {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  time: Option<u64>,
}

impl ScheduleCancelAction {
  /// Creates a `scheduleCancel` action clearing any existing scheduled cancel time.
  #[inline(always)]
  pub const fn clear() -> Self {
    Self { time: None }
  }

  /// Creates a `scheduleCancel` action canceling all open orders at `time_ms` (Unix ms).
  #[inline(always)]
  pub const fn at(time_ms: u64) -> Self {
    Self {
      time: Some(time_ms),
    }
  }

  /// Returns the scheduled cancel timestamp in milliseconds, if set.
  #[inline(always)]
  pub const fn time(&self) -> Option<u64> {
    self.time
  }
}

/// L1 single-order modification action (`"type": "modify"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ModifyAction {
  oid: OrderLookupId,
  order: OrderWire,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  a: Option<bool>,
}

impl ModifyAction {
  /// Creates a single-order modify action.
  #[inline]
  pub fn new(oid: impl Into<OrderLookupId>, order: OrderWire) -> Self {
    Self {
      oid: oid.into(),
      order,
      a: None,
    }
  }

  /// Sets the optional `a` flag on the modify action.
  #[must_use]
  #[inline(always)]
  pub const fn with_a(mut self, a: bool) -> Self {
    self.a = Some(a);
    self
  }

  /// Returns the target order identifier (`oid` or `cloid`).
  #[inline(always)]
  pub const fn oid(&self) -> OrderLookupId {
    self.oid
  }

  /// Returns the replacement wire order.
  #[inline(always)]
  pub const fn order(&self) -> &OrderWire {
    &self.order
  }

  /// Returns the optional `a` flag.
  #[inline(always)]
  pub const fn a(&self) -> Option<bool> {
    self.a
  }
}

/// Single entry inside [`BatchModifyAction`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ModifyWire {
  oid: OrderLookupId,
  order: OrderWire,
}

impl ModifyWire {
  /// Creates a batch-modify entry.
  #[inline]
  pub fn new(oid: impl Into<OrderLookupId>, order: OrderWire) -> Self {
    Self {
      oid: oid.into(),
      order,
    }
  }

  /// Returns the target order identifier.
  #[inline(always)]
  pub const fn oid(&self) -> OrderLookupId {
    self.oid
  }

  /// Returns the replacement wire order.
  #[inline(always)]
  pub const fn order(&self) -> &OrderWire {
    &self.order
  }
}

/// L1 batch order modification action (`"type": "batchModify"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BatchModifyAction {
  modifies: Vec<ModifyWire>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  a: Option<bool>,
}

impl BatchModifyAction {
  /// Creates a batch-modify action.
  #[inline(always)]
  pub const fn new(modifies: Vec<ModifyWire>) -> Self {
    Self { modifies, a: None }
  }

  /// Sets the optional `a` flag.
  #[must_use]
  #[inline(always)]
  pub const fn with_a(mut self, a: bool) -> Self {
    self.a = Some(a);
    self
  }

  /// Returns the modification entries.
  #[inline(always)]
  pub fn modifies(&self) -> &[ModifyWire] {
    self.modifies.as_slice()
  }

  /// Returns the optional `a` flag.
  #[inline(always)]
  pub const fn a(&self) -> Option<bool> {
    self.a
  }
}

/// Wire TWAP order specification (`{"a":0,"b":true,"s":"0.01","r":false,"m":10,"t":false}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapWire {
  a: u32,
  b: bool,
  s: Decimal,
  r: bool,
  m: u64,
  t: bool,
}

impl TwapWire {
  /// Creates a TWAP order specification with normalized size.
  #[inline]
  pub fn new(
    asset: u32,
    is_buy: bool,
    sz: Decimal,
    reduce_only: bool,
    minutes: u64,
    randomize: bool,
  ) -> Self {
    Self {
      a: asset,
      b: is_buy,
      s: sz.normalize(),
      r: reduce_only,
      m: minutes,
      t: randomize,
    }
  }

  /// Returns the asset index (`a`).
  #[inline(always)]
  pub const fn asset(&self) -> u32 {
    self.a
  }

  /// Returns `true` for a buy TWAP (`b`).
  #[inline(always)]
  pub const fn is_buy(&self) -> bool {
    self.b
  }

  /// Returns the total TWAP size (`s`).
  #[inline(always)]
  pub const fn sz(&self) -> Decimal {
    self.s
  }

  /// Returns `true` if reduce-only (`r`).
  #[inline(always)]
  pub const fn reduce_only(&self) -> bool {
    self.r
  }

  /// Returns the duration in minutes (`m`).
  #[inline(always)]
  pub const fn minutes(&self) -> u64 {
    self.m
  }

  /// Returns `true` if slice timing/sizing is randomized (`t`).
  #[inline(always)]
  pub const fn randomize(&self) -> bool {
    self.t
  }
}

/// L1 TWAP order action (`"type": "twapOrder"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapOrderAction {
  twap: TwapWire,
}

impl TwapOrderAction {
  /// Creates a `twapOrder` action.
  #[inline(always)]
  pub const fn new(twap: TwapWire) -> Self {
    Self { twap }
  }

  /// Returns the TWAP wire payload.
  #[inline(always)]
  pub const fn twap(&self) -> &TwapWire {
    &self.twap
  }
}

/// L1 TWAP cancellation action (`"type": "twapCancel"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapCancelAction {
  a: u32,
  t: u64,
}

impl TwapCancelAction {
  /// Creates a `twapCancel` action for `asset` and `twap_id`.
  #[inline(always)]
  pub const fn new(asset: u32, twap_id: u64) -> Self {
    Self {
      a: asset,
      t: twap_id,
    }
  }

  /// Returns the asset index (`a`).
  #[inline(always)]
  pub const fn asset(&self) -> u32 {
    self.a
  }

  /// Returns the TWAP order identifier (`t`).
  #[inline(always)]
  pub const fn twap_id(&self) -> u64 {
    self.t
  }
}

/// Retracement specification for [`TrailingStopAction`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum TrailingStopRetracement {
  /// Percentage retracement string (e.g., `"1%"`).
  Pct(SmolStr),
  /// Fixed price-distance retracement (e.g., `"1"`).
  Px(Decimal),
}

/// L1 trailing stop action (`"type": "trailingStop"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TrailingStopAction {
  asset: u32,
  is_buy: bool,
  sz: Decimal,
  reduce_only: bool,
  retracement: TrailingStopRetracement,
  activation_px: Option<Decimal>,
}

impl TrailingStopAction {
  /// Creates a `trailingStop` action.
  #[inline]
  pub fn new(
    asset: u32,
    is_buy: bool,
    sz: Decimal,
    reduce_only: bool,
    retracement: TrailingStopRetracement,
  ) -> Self {
    Self {
      asset,
      is_buy,
      sz: sz.normalize(),
      reduce_only,
      retracement,
      activation_px: None,
    }
  }

  /// Sets an optional activation price.
  #[must_use]
  #[inline]
  pub fn with_activation_px(mut self, activation_px: Decimal) -> Self {
    self.activation_px = Some(activation_px.normalize());
    self
  }

  /// Returns the asset index.
  #[inline(always)]
  pub const fn asset(&self) -> u32 {
    self.asset
  }

  /// Returns `true` for a buy trailing stop.
  #[inline(always)]
  pub const fn is_buy(&self) -> bool {
    self.is_buy
  }

  /// Returns the order size.
  #[inline(always)]
  pub const fn sz(&self) -> Decimal {
    self.sz
  }

  /// Returns `true` if reduce-only.
  #[inline(always)]
  pub const fn reduce_only(&self) -> bool {
    self.reduce_only
  }

  /// Returns the retracement parameter.
  #[inline(always)]
  pub const fn retracement(&self) -> &TrailingStopRetracement {
    &self.retracement
  }

  /// Returns the optional activation price.
  #[inline(always)]
  pub const fn activation_px(&self) -> Option<Decimal> {
    self.activation_px
  }
}
