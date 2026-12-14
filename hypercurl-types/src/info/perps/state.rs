use derive_more::From;
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use super::{Leverage, MaxLeverage, PerpsMarketIdentifier};
use crate::{Decimal, ImmutableSlice};

/// Account margin summary for perpetual trading (used for both total and cross margin summaries).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarginSummary {
  /// The total account equity value in USD.
  account_value: Decimal,
  /// The total notional position value across open positions.
  total_ntl_pos: Decimal,
  /// The total raw USD balance (collateral plus realized PnL, excluding unrealized PnL).
  total_raw_usd: Decimal,
  /// The total initial margin currently used.
  total_margin_used: Decimal,
}

/// Cumulative funding paid or received for a perpetual position.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CumulativeFunding {
  /// The cumulative funding across the lifetime of the account for this market.
  all_time: Decimal,
  /// The cumulative funding accrued since the current position was opened.
  since_open: Decimal,
  /// The cumulative funding accrued since the last position size change.
  since_change: Decimal,
}

/// Cross-margin leverage parameters (`{"type": "cross", "value": ...}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CrossLeverage {
  /// The configured leverage multiplier.
  value: Leverage,
}

/// Isolated-margin leverage parameters (`{"type": "isolated", "value": ..., "rawUsd": ...}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct IsolatedLeverage {
  /// The configured leverage multiplier.
  value: Leverage,
  /// The raw USD collateral allocated to the isolated position.
  raw_usd: Decimal,
}

/// Leverage mode and parameters configured for an open perpetual position.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "type", rename_all = "camelCase"))]
pub enum PositionLeverage {
  /// Cross-margin leverage (`{"type": "cross", "value": ...}`).
  Cross(CrossLeverage),
  /// Isolated-margin leverage (`{"type": "isolated", "value": ..., "rawUsd": ...}`).
  Isolated(IsolatedLeverage),
}

impl PositionLeverage {
  /// Returns the configured leverage multiplier.
  #[inline(always)]
  pub const fn value(&self) -> Leverage {
    match self {
      Self::Cross(cross) => cross.value(),
      Self::Isolated(isolated) => isolated.value(),
    }
  }

  /// Returns the raw USD collateral allocated to an isolated position, or `None` for cross margin.
  #[inline(always)]
  pub const fn raw_usd(&self) -> Option<&Decimal> {
    match self {
      Self::Cross(_) => None,
      Self::Isolated(isolated) => Some(isolated.raw_usd()),
    }
  }
}

/// Open perpetual position details within a [`ClearinghouseState`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Position {
  /// The perpetual market identifier.
  #[view(get(name = coin_ref, type = &str, fn = PerpsMarketIdentifier::as_str, attrs(inline)))]
  coin: PerpsMarketIdentifier,
  /// The signed position size (positive for long, negative for short).
  szi: Decimal,
  /// The leverage configuration for this position.
  leverage: PositionLeverage,
  /// The average entry price, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  entry_px: Option<Decimal>,
  /// The current notional position value.
  position_value: Decimal,
  /// The unrealized profit and loss.
  unrealized_pnl: Decimal,
  /// The return on equity for this position.
  return_on_equity: Decimal,
  /// The estimated liquidation price, if applicable.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidation_px: Option<Decimal>,
  /// The margin currently used by this position.
  margin_used: Decimal,
  /// The maximum leverage allowed for this market.
  max_leverage: MaxLeverage,
  /// The cumulative funding breakdown for this position.
  cum_funding: CumulativeFunding,
}

/// Position entry wrapper in [`ClearinghouseState::asset_positions`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(
  feature = "serde",
  serde(tag = "type", content = "position", rename_all = "camelCase")
)]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub enum AssetPosition {
  /// Standard one-way perpetual position (`{"type": "oneWay", "position": {...}}`).
  OneWay(Position),
}

impl AssetPosition {
  /// Returns a reference to the underlying perpetual position.
  #[inline(always)]
  pub const fn position(&self) -> &Position {
    match self {
      Self::OneWay(position) => position,
    }
  }

  /// Consumes the wrapper and returns the underlying perpetual position.
  #[inline(always)]
  pub fn into_position(self) -> Position {
    match self {
      Self::OneWay(position) => position,
    }
  }
}

/// Perpetual account summary and open positions returned by `clearinghouseState`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ClearinghouseState {
  /// The overall account margin summary (cross and isolated combined).
  margin_summary: MarginSummary,
  /// The cross-margin account summary.
  cross_margin_summary: MarginSummary,
  /// The maintenance margin required for cross-margin positions.
  cross_maintenance_margin_used: Decimal,
  /// The balance currently available for withdrawal.
  withdrawable: Decimal,
  /// The open perpetual positions.
  #[view(
    get(by = ref),
    get(name = asset_positions_ref, attrs(inline)),
    take(attrs(inline)),
    into(attrs(inline)),
  )]
  asset_positions: ImmutableSlice<AssetPosition>,
  /// The UTC server snapshot timestamp.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
}
