use alloy_primitives::{Address, B128, B256};
use derive_more::{Display, IsVariant};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{
  Decimal,
  info::{MarketIdentifier, OrderId, OrderSide, TokenSymbol},
};

numeric_value!(
  TradeId,
  u64,
  "Unique trade identifier (`tid`) assigned to an executed fill."
);

numeric_value!(
  TwapId,
  u64,
  "Unique TWAP order identifier (`twapId`) associated with a TWAP execution."
);

/// Position/trade direction label reported on a [`UserFill`] (`dir`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum FillDirection {
  /// Opening a long perpetual position (`"Open Long"`).
  OpenLong,
  /// Opening a short perpetual position (`"Open Short"`).
  OpenShort,
  /// Closing a long perpetual position (`"Close Long"`).
  CloseLong,
  /// Closing a short perpetual position (`"Close Short"`).
  CloseShort,
  /// Spot buy (`"Buy"`).
  Buy,
  /// Spot sell (`"Sell"`).
  Sell,
  /// Flipping directly from long to short (`"Long > Short"`).
  LongToShort,
  /// Flipping directly from short to long (`"Short > Long"`).
  ShortToLong,
  /// Automatic spot dust conversion (`"Spot Dust Conversion"`).
  SpotDustConversion,
  /// Auto-deleveraging execution (`"Auto-Deleveraging"`).
  AutoDeleveraging,
  /// Isolated long position liquidation (`"Liquidated Isolated Long"`).
  LiquidatedIsolatedLong,
  /// Isolated short position liquidation (`"Liquidated Isolated Short"`).
  LiquidatedIsolatedShort,
  /// Market settlement fill (`"Settlement"`).
  Settlement,
  /// Vault netting fill across child vaults (`"Net Child Vaults"`).
  NetChildVaults,
  /// A fill direction not yet explicitly modeled by this crate.
  Other(SmolStr),
}

impl FillDirection {
  /// Returns the wire-format direction string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::OpenLong => "Open Long",
      Self::OpenShort => "Open Short",
      Self::CloseLong => "Close Long",
      Self::CloseShort => "Close Short",
      Self::Buy => "Buy",
      Self::Sell => "Sell",
      Self::LongToShort => "Long > Short",
      Self::ShortToLong => "Short > Long",
      Self::SpotDustConversion => "Spot Dust Conversion",
      Self::AutoDeleveraging => "Auto-Deleveraging",
      Self::LiquidatedIsolatedLong => "Liquidated Isolated Long",
      Self::LiquidatedIsolatedShort => "Liquidated Isolated Short",
      Self::Settlement => "Settlement",
      Self::NetChildVaults => "Net Child Vaults",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "Open Long" => Self::OpenLong,
      "Open Short" => Self::OpenShort,
      "Close Long" => Self::CloseLong,
      "Close Short" => Self::CloseShort,
      "Buy" => Self::Buy,
      "Sell" => Self::Sell,
      "Long > Short" => Self::LongToShort,
      "Short > Long" => Self::ShortToLong,
      "Spot Dust Conversion" => Self::SpotDustConversion,
      "Auto-Deleveraging" => Self::AutoDeleveraging,
      "Liquidated Isolated Long" => Self::LiquidatedIsolatedLong,
      "Liquidated Isolated Short" => Self::LiquidatedIsolatedShort,
      "Settlement" => Self::Settlement,
      "Net Child Vaults" => Self::NetChildVaults,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(FillDirection, "a fill direction string");

/// Liquidation execution mechanism reported inside [`FillLiquidation`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum FillLiquidationMethod {
  /// Standard market-order liquidation (`"market"`).
  Market,
  /// Backstop liquidator vault takeover (`"backstop"`).
  Backstop,
  /// A liquidation method not yet explicitly modeled by this crate.
  Other(SmolStr),
}

impl FillLiquidationMethod {
  /// Returns the wire-format liquidation method string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Market => "market",
      Self::Backstop => "backstop",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "market" => Self::Market,
      "backstop" => Self::Backstop,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(FillLiquidationMethod, "a fill liquidation method string");

/// Liquidation metadata attached to a [`UserFill`] produced by a liquidation event.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FillLiquidation {
  liquidated_user: Address,
  mark_px: Decimal,
  method: FillLiquidationMethod,
}

impl FillLiquidation {
  /// Returns the address of the liquidated user.
  #[inline(always)]
  pub const fn liquidated_user(&self) -> &Address {
    &self.liquidated_user
  }

  /// Returns the mark price at the time of liquidation.
  #[inline(always)]
  pub const fn mark_px(&self) -> &Decimal {
    &self.mark_px
  }

  /// Returns the liquidation execution mechanism (`"market"` or `"backstop"`).
  #[inline(always)]
  pub const fn method(&self) -> &FillLiquidationMethod {
    &self.method
  }
}

/// Trade execution record returned by `userFills`, `userFillsByTime`, and inside `userTwapSliceFills`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserFill {
  coin: MarketIdentifier,
  px: Decimal,
  sz: Decimal,
  side: OrderSide,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  start_position: Decimal,
  dir: FillDirection,
  closed_pnl: Decimal,
  hash: B256,
  oid: OrderId,
  crossed: bool,
  fee: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder_fee: Option<Decimal>,
  tid: TradeId,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cloid: Option<B128>,
  fee_token: TokenSymbol,
  #[cfg_attr(feature = "serde", serde(default))]
  twap_id: Option<TwapId>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidation: Option<FillLiquidation>,
}

impl UserFill {
  /// Returns the market identifier of the fill.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the execution price.
  #[inline(always)]
  pub const fn px(&self) -> &Decimal {
    &self.px
  }

  /// Returns the executed size.
  #[inline(always)]
  pub const fn sz(&self) -> &Decimal {
    &self.sz
  }

  /// Returns the execution side (`"B"` or `"A"`).
  #[inline(always)]
  pub const fn side(&self) -> OrderSide {
    self.side
  }

  /// Returns the UTC execution timestamp.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the signed position size immediately before this fill.
  #[inline(always)]
  pub const fn start_position(&self) -> &Decimal {
    &self.start_position
  }

  /// Returns the trade/position direction label.
  #[inline(always)]
  pub const fn dir(&self) -> &FillDirection {
    &self.dir
  }

  /// Returns the realized PnL from this fill.
  #[inline(always)]
  pub const fn closed_pnl(&self) -> &Decimal {
    &self.closed_pnl
  }

  /// Returns the transaction hash associated with this fill.
  #[inline(always)]
  pub const fn hash(&self) -> &B256 {
    &self.hash
  }

  /// Returns the order ID that produced this fill.
  #[inline(always)]
  pub const fn oid(&self) -> OrderId {
    self.oid
  }

  /// Returns `true` if the fill crossed the spread (taker); `false` if resting (maker).
  #[inline(always)]
  pub const fn crossed(&self) -> bool {
    self.crossed
  }

  /// Returns the trading fee paid (or rebate if negative) denominated in [`fee_token`](Self::fee_token).
  #[inline(always)]
  pub const fn fee(&self) -> &Decimal {
    &self.fee
  }

  /// Returns the builder fee paid on this fill, if any.
  #[inline(always)]
  pub const fn builder_fee(&self) -> Option<&Decimal> {
    self.builder_fee.as_ref()
  }

  /// Returns the unique trade ID for this fill.
  #[inline(always)]
  pub const fn tid(&self) -> TradeId {
    self.tid
  }

  /// Returns the client order ID of the order that produced this fill, if supplied.
  #[inline(always)]
  pub const fn cloid(&self) -> Option<&B128> {
    self.cloid.as_ref()
  }

  /// Returns the token symbol in which [`fee`](Self::fee) is denominated.
  #[inline(always)]
  pub const fn fee_token(&self) -> &TokenSymbol {
    &self.fee_token
  }

  /// Returns the fee token symbol as a string slice.
  #[inline(always)]
  pub fn fee_token_ref(&self) -> &str {
    self.fee_token.as_str()
  }

  /// Returns the parent TWAP order ID if this fill came from a TWAP order.
  #[inline(always)]
  pub const fn twap_id(&self) -> Option<TwapId> {
    self.twap_id
  }

  /// Returns liquidation metadata if this fill resulted from a liquidation.
  #[inline(always)]
  pub const fn liquidation(&self) -> Option<&FillLiquidation> {
    self.liquidation.as_ref()
  }
}

/// Individual TWAP slice fill returned by the `userTwapSliceFills` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapSliceFill {
  fill: UserFill,
  twap_id: TwapId,
}

impl TwapSliceFill {
  /// Returns the underlying fill details.
  #[inline(always)]
  pub const fn fill(&self) -> &UserFill {
    &self.fill
  }

  /// Returns the parent TWAP order identifier.
  #[inline(always)]
  pub const fn twap_id(&self) -> TwapId {
    self.twap_id
  }

  /// Consumes the entry and returns the underlying [`UserFill`].
  #[inline(always)]
  pub fn into_fill(self) -> UserFill {
    self.fill
  }

  /// Consumes the entry and returns `(fill, twap_id)`.
  #[inline(always)]
  pub fn into_parts(self) -> (UserFill, TwapId) {
    (self.fill, self.twap_id)
  }
}
