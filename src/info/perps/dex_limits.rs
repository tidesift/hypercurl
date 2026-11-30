use triomphe::Arc;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::PerpsMarketIdentifier;
use crate::Decimal;
#[cfg(feature = "serde")]
use crate::utils::serde::arc_array;

crate::utils::array_key_value_newtype!(
  (
    /// Per-coin open interest cap entry (`[coin, oiCap]`).
    CoinOiCap {
      coin: PerpsMarketIdentifier => "perpetual market identifier",
      oi_cap: Decimal => "open interest cap",
    }
  ),
);

/// Open interest and transfer limits for a builder-deployed perpetual DEX.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DexLimits {
  total_oi_cap: Decimal,
  oi_sz_cap_per_perp: Decimal,
  max_transfer_ntl: Decimal,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  coin_to_oi_cap: Arc<[CoinOiCap]>,
}

impl DexLimits {
  /// Returns the total aggregate open interest cap across the perpetual DEX.
  #[inline(always)]
  pub const fn total_oi_cap(&self) -> &Decimal {
    &self.total_oi_cap
  }

  /// Returns the maximum open interest size cap per individual perpetual contract.
  #[inline(always)]
  pub const fn oi_sz_cap_per_perp(&self) -> &Decimal {
    &self.oi_sz_cap_per_perp
  }

  /// Returns the maximum notional transfer limit for the perpetual DEX.
  #[inline(always)]
  pub const fn max_transfer_ntl(&self) -> &Decimal {
    &self.max_transfer_ntl
  }

  /// Returns the per-coin open interest caps as an `Arc` slice.
  #[inline(always)]
  pub const fn coin_to_oi_cap(&self) -> &Arc<[CoinOiCap]> {
    &self.coin_to_oi_cap
  }

  /// Returns the per-coin open interest caps as a slice.
  #[inline(always)]
  pub fn coin_to_oi_cap_ref(&self) -> &[CoinOiCap] {
    self.coin_to_oi_cap.as_ref()
  }
}
