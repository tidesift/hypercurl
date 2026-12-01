use derive_more::{From, IsVariant, TryUnwrap, Unwrap};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::{Leverage, MaxLeverage, PerpsMarketIdentifier};
use crate::{Decimal, ImmutableSlice};

/// Account margin summary for perpetual trading (used for both total and cross margin summaries).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarginSummary {
  account_value: Decimal,
  total_ntl_pos: Decimal,
  total_raw_usd: Decimal,
  total_margin_used: Decimal,
}

impl MarginSummary {
  /// Returns the total account equity value in USD.
  #[inline(always)]
  pub const fn account_value(&self) -> &Decimal {
    &self.account_value
  }

  /// Returns the total notional position value across open positions.
  #[inline(always)]
  pub const fn total_ntl_pos(&self) -> &Decimal {
    &self.total_ntl_pos
  }

  /// Returns the total raw USD balance (collateral plus realized PnL, excluding unrealized PnL).
  #[inline(always)]
  pub const fn total_raw_usd(&self) -> &Decimal {
    &self.total_raw_usd
  }

  /// Returns the total initial margin currently used.
  #[inline(always)]
  pub const fn total_margin_used(&self) -> &Decimal {
    &self.total_margin_used
  }
}

/// Cumulative funding paid or received for a perpetual position.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CumulativeFunding {
  all_time: Decimal,
  since_open: Decimal,
  since_change: Decimal,
}

impl CumulativeFunding {
  /// Returns cumulative funding across the lifetime of the account for this market.
  #[inline(always)]
  pub const fn all_time(&self) -> &Decimal {
    &self.all_time
  }

  /// Returns cumulative funding accrued since the current position was opened.
  #[inline(always)]
  pub const fn since_open(&self) -> &Decimal {
    &self.since_open
  }

  /// Returns cumulative funding accrued since the last position size change.
  #[inline(always)]
  pub const fn since_change(&self) -> &Decimal {
    &self.since_change
  }
}

/// Cross-margin leverage parameters (`{"type": "cross", "value": ...}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CrossLeverage {
  value: Leverage,
}

impl CrossLeverage {
  /// Creates cross-margin leverage parameters from a leverage multiplier.
  #[inline(always)]
  pub const fn new(value: Leverage) -> Self {
    Self { value }
  }

  /// Returns the configured leverage multiplier.
  #[inline(always)]
  pub const fn value(&self) -> Leverage {
    self.value
  }
}

/// Isolated-margin leverage parameters (`{"type": "isolated", "value": ..., "rawUsd": ...}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct IsolatedLeverage {
  value: Leverage,
  raw_usd: Decimal,
}

impl IsolatedLeverage {
  /// Creates isolated-margin leverage parameters from a leverage multiplier and raw USD collateral.
  #[inline(always)]
  pub const fn new(value: Leverage, raw_usd: Decimal) -> Self {
    Self { value, raw_usd }
  }

  /// Returns the configured leverage multiplier.
  #[inline(always)]
  pub const fn value(&self) -> Leverage {
    self.value
  }

  /// Returns the raw USD collateral allocated to the isolated position.
  #[inline(always)]
  pub const fn raw_usd(&self) -> &Decimal {
    &self.raw_usd
  }
}

/// Leverage mode and parameters configured for an open perpetual position.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Position {
  coin: PerpsMarketIdentifier,
  szi: Decimal,
  leverage: PositionLeverage,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  entry_px: Option<Decimal>,
  position_value: Decimal,
  unrealized_pnl: Decimal,
  return_on_equity: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidation_px: Option<Decimal>,
  margin_used: Decimal,
  max_leverage: MaxLeverage,
  cum_funding: CumulativeFunding,
}

impl Position {
  /// Returns the perpetual market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &PerpsMarketIdentifier {
    &self.coin
  }

  /// Returns the perpetual market identifier as a string slice.
  #[inline(always)]
  pub fn coin_ref(&self) -> &str {
    self.coin.as_str()
  }

  /// Returns the signed position size (positive for long, negative for short).
  #[inline(always)]
  pub const fn szi(&self) -> &Decimal {
    &self.szi
  }

  /// Returns the leverage configuration for this position.
  #[inline(always)]
  pub const fn leverage(&self) -> &PositionLeverage {
    &self.leverage
  }

  /// Returns the average entry price, if available.
  #[inline(always)]
  pub const fn entry_px(&self) -> Option<&Decimal> {
    self.entry_px.as_ref()
  }

  /// Returns the current notional position value.
  #[inline(always)]
  pub const fn position_value(&self) -> &Decimal {
    &self.position_value
  }

  /// Returns the unrealized profit and loss.
  #[inline(always)]
  pub const fn unrealized_pnl(&self) -> &Decimal {
    &self.unrealized_pnl
  }

  /// Returns the return on equity for this position.
  #[inline(always)]
  pub const fn return_on_equity(&self) -> &Decimal {
    &self.return_on_equity
  }

  /// Returns the estimated liquidation price, if applicable.
  #[inline(always)]
  pub const fn liquidation_px(&self) -> Option<&Decimal> {
    self.liquidation_px.as_ref()
  }

  /// Returns the margin currently used by this position.
  #[inline(always)]
  pub const fn margin_used(&self) -> &Decimal {
    &self.margin_used
  }

  /// Returns the maximum leverage allowed for this market.
  #[inline(always)]
  pub const fn max_leverage(&self) -> MaxLeverage {
    self.max_leverage
  }

  /// Returns the cumulative funding breakdown for this position.
  #[inline(always)]
  pub const fn cum_funding(&self) -> &CumulativeFunding {
    &self.cum_funding
  }
}

/// Position entry wrapper in [`ClearinghouseState::asset_positions`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ClearinghouseState {
  margin_summary: MarginSummary,
  cross_margin_summary: MarginSummary,
  cross_maintenance_margin_used: Decimal,
  withdrawable: Decimal,
  asset_positions: ImmutableSlice<AssetPosition>,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
}

impl ClearinghouseState {
  /// Returns the overall account margin summary (cross and isolated combined).
  #[inline(always)]
  pub const fn margin_summary(&self) -> &MarginSummary {
    &self.margin_summary
  }

  /// Returns the cross-margin account summary.
  #[inline(always)]
  pub const fn cross_margin_summary(&self) -> &MarginSummary {
    &self.cross_margin_summary
  }

  /// Returns the maintenance margin required for cross-margin positions.
  #[inline(always)]
  pub const fn cross_maintenance_margin_used(&self) -> &Decimal {
    &self.cross_maintenance_margin_used
  }

  /// Returns the balance currently available for withdrawal.
  #[inline(always)]
  pub const fn withdrawable(&self) -> &Decimal {
    &self.withdrawable
  }

  /// Returns the open perpetual positions as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn asset_positions(&self) -> &ImmutableSlice<AssetPosition> {
    &self.asset_positions
  }

  /// Returns the open perpetual positions as a slice.
  #[inline(always)]
  pub fn asset_positions_ref(&self) -> &[AssetPosition] {
    self.asset_positions.as_ref()
  }

  /// Takes the open perpetual positions, replacing them with an empty slice.
  #[inline(always)]
  pub fn take_asset_positions(&mut self) -> ImmutableSlice<AssetPosition> {
    self.asset_positions.take()
  }

  /// Consumes the state and returns its open perpetual positions.
  #[inline(always)]
  pub fn into_asset_positions(self) -> ImmutableSlice<AssetPosition> {
    self.asset_positions
  }

  /// Returns the UTC server snapshot timestamp.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }
}
