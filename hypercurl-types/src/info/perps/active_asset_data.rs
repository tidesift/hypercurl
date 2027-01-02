use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use super::{PerpsMarketIdentifier, PositionLeverage};
use crate::Decimal;

/// User-specific active trading parameters for a perpetual market returned by `activeAssetData`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ActiveAssetData {
  /// The queried user address.
  #[view(get(by = ref))]
  user: Address,
  /// The perpetual market identifier.
  #[view(get(name = coin_ref, type = &str, fn = PerpsMarketIdentifier::as_str, attrs(inline)))]
  coin: PerpsMarketIdentifier,
  /// The user's configured leverage parameters for this market.
  leverage: PositionLeverage,
  /// The maximum trade sizes `[long, short]` allowed for this user and market.
  #[view(get(by = ref))]
  max_trade_szs: [Decimal; 2],
  /// The available margin to trade `[long, short]` for this user and market.
  #[view(get(by = ref))]
  available_to_trade: [Decimal; 2],
  /// The current mark price for this market, when reported (omitted in the WebSocket
  /// `WsActiveAssetData` schema).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_px: Option<Decimal>,
}

impl ActiveAssetData {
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
}
