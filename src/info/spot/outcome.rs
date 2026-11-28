#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Outcome deployer limits for the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeDeployerLimits {
  n_daily_outcomes_remaining: u64,
  n_active_outcomes_remaining: u64,
}

impl OutcomeDeployerLimits {
  /// Returns the number of daily outcomes remaining for the deployer.
  #[inline(always)]
  pub const fn n_daily_outcomes_remaining(&self) -> u64 {
    self.n_daily_outcomes_remaining
  }

  /// Returns the number of active outcomes remaining for the deployer.
  #[inline(always)]
  pub const fn n_active_outcomes_remaining(&self) -> u64 {
    self.n_active_outcomes_remaining
  }
}

crate::http::serde_response_data!(@forward OutcomeDeployerLimits);
