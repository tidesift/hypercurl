#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use super::PerpsMarketIdentifier;
use crate::{Decimal, ImmutableSlice};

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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DexLimits {
  /// The total aggregate open interest cap across the perpetual DEX.
  total_oi_cap: Decimal,
  /// The maximum open interest size cap per individual perpetual contract.
  oi_sz_cap_per_perp: Decimal,
  /// The maximum notional transfer limit for the perpetual DEX.
  max_transfer_ntl: Decimal,
  /// The per-coin open interest caps.
  #[view(get(by = ref), get(name = coin_to_oi_cap_ref, attrs(inline)))]
  coin_to_oi_cap: ImmutableSlice<CoinOiCap>,
}
