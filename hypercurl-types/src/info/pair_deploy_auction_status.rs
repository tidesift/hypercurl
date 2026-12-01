use core::time::Duration;

use jiff::Timestamp;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::Decimal;

/// Represents the status of a pair deploy auction.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PairDeployAuctionStatus {
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_seconds")
  )]
  start_time_seconds: Timestamp,
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::seconds"))]
  duration_seconds: Duration,
  start_gas: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  current_gas: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  end_gas: Option<Decimal>,
}

impl PairDeployAuctionStatus {
  /// Returns the UTC start timestamp of the auction.
  #[inline(always)]
  pub const fn start_time(&self) -> Timestamp {
    self.start_time_seconds
  }

  /// Returns the duration of the auction.
  #[inline(always)]
  pub const fn duration_seconds(&self) -> Duration {
    self.duration_seconds
  }

  /// Returns the starting gas value.
  #[inline(always)]
  pub const fn start_gas(&self) -> &Decimal {
    &self.start_gas
  }

  /// Returns the current gas value, if available.
  #[inline(always)]
  pub const fn current_gas(&self) -> Option<&Decimal> {
    self.current_gas.as_ref()
  }

  /// Returns the ending gas value, if available.
  #[inline(always)]
  pub const fn end_gas(&self) -> Option<&Decimal> {
    self.end_gas.as_ref()
  }
}
