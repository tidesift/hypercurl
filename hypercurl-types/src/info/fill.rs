use alloy_primitives::{Address, B128, B256};
use derive_more::Display;
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, IntoUtf8Bytes, Utf8Bytes,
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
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
  Other(Utf8Bytes),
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
    S: IntoUtf8Bytes,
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
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(FillDirection, "a fill direction string");

/// Liquidation execution mechanism reported inside [`FillLiquidation`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum FillLiquidationMethod {
  /// Standard market-order liquidation (`"market"`).
  Market,
  /// Backstop liquidator vault takeover (`"backstop"`).
  Backstop,
  /// A liquidation method not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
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
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "market" => Self::Market,
      "backstop" => Self::Backstop,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(FillLiquidationMethod, "a fill liquidation method string");

/// Liquidation metadata attached to a [`UserFill`] produced by a liquidation event.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FillLiquidation {
  /// The address of the liquidated user, when reported (`liquidatedUser?: string`).
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidated_user: Option<Address>,
  /// The mark price at the time of liquidation.
  mark_px: Decimal,
  /// The liquidation execution mechanism (`"market"` or `"backstop"`).
  method: FillLiquidationMethod,
}

/// Trade execution record returned by `userFills`, `userFillsByTime`, and inside `userTwapSliceFills`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserFill {
  /// The market identifier of the fill.
  coin: MarketIdentifier,
  /// The execution price.
  px: Decimal,
  /// The executed size.
  sz: Decimal,
  /// The execution side (`"B"` or `"A"`).
  side: OrderSide,
  /// The UTC execution timestamp.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  /// The signed position size immediately before this fill.
  start_position: Decimal,
  /// The trade/position direction label.
  dir: FillDirection,
  /// The realized PnL from this fill.
  closed_pnl: Decimal,
  /// The transaction hash associated with this fill.
  #[view(get(by = ref))]
  hash: B256,
  /// The order ID that produced this fill.
  oid: OrderId,
  /// `true` if the fill crossed the spread (taker); `false` if resting (maker).
  crossed: bool,
  /// The trading fee paid (or rebate if negative) denominated in [`fee_token`](Self::fee_token).
  fee: Decimal,
  /// The builder fee paid on this fill, if any.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  builder_fee: Option<Decimal>,
  /// The unique trade ID for this fill.
  tid: TradeId,
  /// The client order ID of the order that produced this fill, if supplied.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  cloid: Option<B128>,
  /// The token symbol in which [`fee`](Self::fee) is denominated.
  #[view(get(name = fee_token_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  fee_token: TokenSymbol,
  /// The parent TWAP order ID if this fill came from a TWAP order.
  #[cfg_attr(feature = "serde", serde(default))]
  twap_id: Option<TwapId>,
  /// The liquidation metadata if this fill resulted from a liquidation.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidation: Option<FillLiquidation>,
}

/// Individual TWAP slice fill returned by the `userTwapSliceFills` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapSliceFill {
  /// The underlying fill details.
  #[view(into(attrs(inline)))]
  fill: UserFill,
  /// The parent TWAP order identifier.
  twap_id: TwapId,
}

impl TwapSliceFill {
  /// Consumes the entry and returns `(fill, twap_id)`.
  #[inline(always)]
  pub fn into_parts(self) -> (UserFill, TwapId) {
    (self.fill, self.twap_id)
  }
}
