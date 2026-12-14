use core::time::Duration;

use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::Decimal;

/// Represents the status of a pair deploy auction.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PairDeployAuctionStatus {
  /// The UTC start timestamp of the auction.
  #[view(get(rename = start_time, by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_seconds")
  )]
  start_time_seconds: Timestamp,
  /// The duration of the auction.
  #[cfg_attr(feature = "serde", serde(with = "crate::utils::serde::seconds"))]
  duration_seconds: Duration,
  /// The starting gas value.
  start_gas: Decimal,
  /// The current gas value, if available.
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  current_gas: Option<Decimal>,
  /// The ending gas value, if available.
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  end_gas: Option<Decimal>,
}
