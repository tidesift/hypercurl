use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::{PerpsMarketIdentifier, PositionLeverage};
use crate::Decimal;

/// User-specific active trading parameters for a perpetual market returned by `activeAssetData`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ActiveAssetData {
  user: Address,
  coin: PerpsMarketIdentifier,
  leverage: PositionLeverage,
  max_trade_szs: [Decimal; 2],
  available_to_trade: [Decimal; 2],
  mark_px: Decimal,
}

impl ActiveAssetData {
  /// Returns the queried user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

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

  /// Returns the user's configured leverage parameters for this market.
  #[inline(always)]
  pub const fn leverage(&self) -> &PositionLeverage {
    &self.leverage
  }

  /// Returns the maximum trade sizes `[long, short]` allowed for this user and market.
  #[inline(always)]
  pub const fn max_trade_szs(&self) -> &[Decimal; 2] {
    &self.max_trade_szs
  }

  /// Returns the maximum long trade size (`max_trade_szs()[0]`).
  #[inline(always)]
  pub const fn max_long_sz(&self) -> &Decimal {
    &self.max_trade_szs[0]
  }

  /// Returns the maximum short trade size (`max_trade_szs()[1]`).
  #[inline(always)]
  pub const fn max_short_sz(&self) -> &Decimal {
    &self.max_trade_szs[1]
  }

  /// Returns the available margin to trade `[long, short]` for this user and market.
  #[inline(always)]
  pub const fn available_to_trade(&self) -> &[Decimal; 2] {
    &self.available_to_trade
  }

  /// Returns the available margin to trade on the long/buy side (`available_to_trade()[0]`).
  #[inline(always)]
  pub const fn available_to_trade_long(&self) -> &Decimal {
    &self.available_to_trade[0]
  }

  /// Returns the available margin to trade on the short/sell side (`available_to_trade()[1]`).
  #[inline(always)]
  pub const fn available_to_trade_short(&self) -> &Decimal {
    &self.available_to_trade[1]
  }

  /// Returns the current mark price for this market.
  #[inline(always)]
  pub const fn mark_px(&self) -> &Decimal {
    &self.mark_px
  }
}
