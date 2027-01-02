use core::fmt;

use alloy_primitives::{Address, B128};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, Utf8Bytes, info::OrderLookupId};

#[cfg(feature = "serde")]
#[inline]
fn is_not_true(value: &Option<bool>) -> bool {
  !matches!(value, Some(true))
}

/// Time-in-force policy for a limit order.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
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

/// Take-profit or stop-loss discriminator for trigger orders.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "camelCase",
  is(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum Tpsl {
  /// Take profit (`"tp"`).
  Tp,
  /// Stop loss (`"sl"`).
  Sl,
}

/// Parameters for a limit order (`{"tif":"Gtc"}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct LimitOrderType {
  /// The time-in-force policy.
  tif: Tif,
}

/// Parameters for a trigger order (`{"isMarket":true,"triggerPx":"100","tpsl":"sl"}`).
///
/// Field declaration order matches Hyperliquid's canonical MsgPack serialization order.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct TriggerOrderType {
  /// Whether the order executes as a market order when triggered.
  is_market: bool,
  /// The trigger price.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  trigger_px: Decimal,
  /// Whether this is a take-profit or stop-loss trigger.
  tpsl: Tpsl,
}

/// Order execution type (`{"limit":...}` or `{"trigger":...}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline)),
)]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct OrderWire {
  /// The numeric asset index (`a`).
  #[view(rename = asset)]
  a: u32,
  /// `true` for a buy/bid order (`b`).
  #[view(rename = is_buy)]
  b: bool,
  /// The limit price (`p`).
  #[view(rename = limit_px, new(fn = Decimal::normalize), get(by = copy))]
  p: Decimal,
  /// The order size (`s`).
  #[view(rename = sz, new(fn = Decimal::normalize), get(by = copy))]
  s: Decimal,
  /// `true` if the order is reduce-only (`r`).
  #[view(rename = reduce_only)]
  r: bool,
  /// The order execution type (`t`).
  #[view(rename = order_type)]
  t: OrderType,
  /// The optional 128-bit client order ID (`c`).
  #[view(
    rename = cloid,
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    get(by = copy),
    with(const, attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  c: Option<B128>,
}

/// Grouping semantics for batch orders inside [`OrderAction`].
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum OrderGrouping {
  /// Independent orders (`"na"`).
  #[default]
  Na,
  /// Normal entry + TP/SL bracket (`"normalTpsl"`).
  NormalTpsl,
  /// Position-level TP/SL (`"positionTpsl"`).
  PositionTpsl,
  /// Priority-fee grouping (`{"p": <rate>}` where the fee rate is `p / 100_000_000`).
  #[cfg_attr(feature = "serde", serde(rename = "p"))]
  Priority(u64),
}

impl fmt::Display for OrderGrouping {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Self::Na => f.write_str("na"),
      Self::NormalTpsl => f.write_str("normalTpsl"),
      Self::PositionTpsl => f.write_str("positionTpsl"),
      Self::Priority(p) => write!(f, "{{\"p\":{p}}}"),
    }
  }
}

/// Sub-builder fee split entry inside [`BuilderFee`] (`{"b": "0x...", "s": 50000}`).
///
/// `s` is the sub-builder's share of the builder fee in units of `0.001%` (e.g., `50000` = `50%`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SubBuilderFee {
  /// The sub-builder address (`b`).
  #[view(rename = builder, get(by = copy))]
  b: Address,
  /// The share of the builder fee in units of `0.001%` (`s`).
  #[view(rename = share)]
  s: u32,
}

/// Optional builder fee attached to [`OrderAction`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct BuilderFee {
  /// The builder address (`b`).
  #[view(rename = builder, get(by = copy))]
  b: Address,
  /// The fee in tenths of a basis point (`f`).
  #[view(rename = fee_tenths_bps)]
  f: u32,
  /// Optional sub-builder fee splits (`s`, up to 5 entries).
  #[view(
    rename = sub_builders,
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    get(by = as_ref),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  s: Option<Vec<SubBuilderFee>>,
}

/// L1 action for placing one or more orders (`"type": "order"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct OrderAction {
  /// The orders to submit.
  orders: Vec<OrderWire>,
  /// The order grouping mode.
  #[view(new(init(value = OrderGrouping::Na)), with(const, attrs(inline)))]
  grouping: OrderGrouping,
  /// The optional builder fee.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    get(by = as_ref),
    with(attrs(inline)),
  )]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder: Option<BuilderFee>,
}

/// Single cancel-by-oid entry (`{"a":0,"o":1}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct CancelWire {
  /// The asset index (`a`).
  #[view(rename = asset)]
  a: u32,
  /// The exchange order ID (`o`).
  #[view(rename = oid)]
  o: u64,
}

/// L1 action for canceling orders by numeric exchange order ID (`"type": "cancel"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct CancelAction {
  /// The cancel entries.
  cancels: Vec<CancelWire>,
  /// Optional fast-cancel mempool priority flag (`f`); omitted unless `Some(true)` because
  /// actions hashed with `"f": false` are rejected by Hyperliquid.
  #[view(
    rename = fast,
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(const, attrs(inline)),
  )]
  #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_not_true"))]
  f: Option<bool>,
}

/// Single cancel-by-cloid entry (`{"asset":0,"cloid":"0x..."}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct CancelByCloidWire {
  /// The asset index.
  asset: u32,
  /// The 128-bit client order ID.
  #[view(get(by = copy))]
  cloid: B128,
}

/// L1 action for canceling orders by client order ID (`"type": "cancelByCloid"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct CancelByCloidAction {
  /// The cancel entries.
  cancels: Vec<CancelByCloidWire>,
  /// Optional fast-cancel mempool priority flag (`f`); omitted unless `Some(true)` because
  /// actions hashed with `"f": false` are rejected by Hyperliquid.
  #[view(
    rename = fast,
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(const, attrs(inline)),
  )]
  #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_not_true"))]
  f: Option<bool>,
}

/// L1 dead-man's-switch action (`"type": "scheduleCancel"`).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct ScheduleCancelAction {
  /// The scheduled cancel timestamp in milliseconds, if set.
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
}

/// L1 single-order modification action (`"type": "modify"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct ModifyAction {
  /// The target order identifier (`oid` or `cloid`).
  #[view(new(into))]
  oid: OrderLookupId,
  /// The replacement wire order.
  order: OrderWire,
  /// The optional `always_place` (`a`) flag; omitted unless `Some(true)` because actions hashed
  /// with `"a": false` are rejected by Hyperliquid.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(const, attrs(inline)),
  )]
  #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_not_true"))]
  a: Option<bool>,
}

/// Single entry inside [`BatchModifyAction`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct ModifyWire {
  /// The target order identifier.
  #[view(new(into))]
  oid: OrderLookupId,
  /// The replacement wire order.
  order: OrderWire,
}

/// L1 batch order modification action (`"type": "batchModify"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct BatchModifyAction {
  /// The modification entries.
  modifies: Vec<ModifyWire>,
  /// The optional `always_place` (`a`) flag; omitted unless `Some(true)` because actions hashed
  /// with `"a": false` are rejected by Hyperliquid.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    with(const, attrs(inline)),
  )]
  #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_not_true"))]
  a: Option<bool>,
}

/// Wire TWAP order specification (`{"a":0,"b":true,"s":"0.01","r":false,"m":10,"t":false}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct TwapWire {
  /// The asset index (`a`).
  #[view(rename = asset)]
  a: u32,
  /// `true` for a buy TWAP (`b`).
  #[view(rename = is_buy)]
  b: bool,
  /// The total TWAP size (`s`).
  #[view(rename = sz, new(fn = Decimal::normalize), get(by = copy))]
  s: Decimal,
  /// `true` if reduce-only (`r`).
  #[view(rename = reduce_only)]
  r: bool,
  /// The duration in minutes (`m`).
  #[view(rename = minutes)]
  m: u64,
  /// `true` if slice timing/sizing is randomized (`t`).
  #[view(rename = randomize)]
  t: bool,
}

/// L1 TWAP order action (`"type": "twapOrder"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct TwapOrderAction {
  /// The TWAP wire payload.
  twap: TwapWire,
}

/// L1 TWAP cancellation action (`"type": "twapCancel"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct TwapCancelAction {
  /// The asset index (`a`).
  #[view(rename = asset)]
  a: u32,
  /// The TWAP order identifier (`t`).
  #[view(rename = twap_id)]
  t: u64,
}

/// Retracement specification for [`TrailingStopAction`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum TrailingStopRetracement {
  /// Percentage retracement string (e.g., `"1%"`).
  Pct(Utf8Bytes),
  /// Fixed price-distance retracement (e.g., `"1"`).
  Px(Decimal),
}

/// L1 trailing stop action (`"type": "trailingStop"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct TrailingStopAction {
  /// The asset index.
  asset: u32,
  /// `true` for a buy trailing stop.
  is_buy: bool,
  /// The order size.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  sz: Decimal,
  /// `true` if reduce-only.
  reduce_only: bool,
  /// The retracement parameter.
  retracement: TrailingStopRetracement,
  /// The optional activation price.
  #[view(
    option,
    skip(ref, ref_mut),
    new(init(value = None)),
    get(by = copy),
    with(fn = Decimal::normalize, attrs(inline)),
  )]
  activation_px: Option<Decimal>,
}
