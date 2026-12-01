use core::ops::{RangeFrom, RangeInclusive};

use jiff::Timestamp;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// Inclusive millisecond time window (`[startTime, endTime]`) for time-ranged Hyperliquid `/info` queries.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TimeRange {
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  start_time: Timestamp,
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  end_time: Option<Timestamp>,
}

impl TimeRange {
  /// Creates a time range from a required inclusive start timestamp and an optional inclusive end timestamp.
  #[inline(always)]
  pub const fn new(start_time: Timestamp, end_time: Option<Timestamp>) -> Self {
    Self {
      start_time,
      end_time,
    }
  }

  /// Creates an open-ended time range starting at `start_time` (inclusive) up to the server's current time.
  #[inline(always)]
  pub const fn since(start_time: Timestamp) -> Self {
    Self {
      start_time,
      end_time: None,
    }
  }

  /// Creates a bounded inclusive time range `[start_time, end_time]`.
  #[inline(always)]
  pub const fn between(start_time: Timestamp, end_time: Timestamp) -> Self {
    Self {
      start_time,
      end_time: Some(end_time),
    }
  }

  /// Returns the inclusive start timestamp.
  #[inline(always)]
  pub const fn start_time(&self) -> Timestamp {
    self.start_time
  }

  /// Returns the optional inclusive end timestamp.
  #[inline(always)]
  pub const fn end_time(&self) -> Option<Timestamp> {
    self.end_time
  }
}

impl From<Timestamp> for TimeRange {
  #[inline(always)]
  fn from(start_time: Timestamp) -> Self {
    Self::since(start_time)
  }
}

impl From<RangeFrom<Timestamp>> for TimeRange {
  #[inline(always)]
  fn from(range: RangeFrom<Timestamp>) -> Self {
    Self::since(range.start)
  }
}

impl From<RangeInclusive<Timestamp>> for TimeRange {
  #[inline(always)]
  fn from(range: RangeInclusive<Timestamp>) -> Self {
    Self::between(*range.start(), *range.end())
  }
}
