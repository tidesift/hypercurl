#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::Decimal;

/// The status of a perpetual DEX in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "snake_case"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DexStatus {
  total_net_deposit: Decimal,
}

impl DexStatus {
  /// Returns the total net deposit of the perpetual DEX.
  #[inline(always)]
  pub const fn total_net_deposit(&self) -> &Decimal {
    &self.total_net_deposit
  }
}
