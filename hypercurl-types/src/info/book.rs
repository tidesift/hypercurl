use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, ImmutableSlice, info::MarketIdentifier};

/// A single aggregated price level in an L2 order book snapshot.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct L2Level {
  /// The price of this book level.
  px: Decimal,
  /// The total resting size at this price level.
  sz: Decimal,
  /// The number of resting orders at this price level.
  n: u64,
}

/// Aggregated L2 order book snapshot returned by the `l2Book` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct L2Book {
  /// The market identifier for this order book snapshot.
  coin: MarketIdentifier,
  /// The UTC snapshot timestamp.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  /// The raw `[bids, asks]` level arrays.
  #[view(get(by = ref))]
  levels: [ImmutableSlice<L2Level>; 2],
  /// The reported spread, if present in the server response.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  spread: Option<Decimal>,
}

impl L2Book {
  /// Returns the bid levels ordered from highest price to lowest price.
  #[inline(always)]
  pub fn bids(&self) -> &[L2Level] {
    self.levels[0].as_ref()
  }

  /// Returns the ask levels ordered from lowest price to highest price.
  #[inline(always)]
  pub fn asks(&self) -> &[L2Level] {
    self.levels[1].as_ref()
  }

  /// Returns the best (highest-priced) bid level, if the bid side is non-empty.
  #[inline(always)]
  pub fn best_bid(&self) -> Option<&L2Level> {
    self.bids().first()
  }

  /// Returns the best (lowest-priced) ask level, if the ask side is non-empty.
  #[inline(always)]
  pub fn best_ask(&self) -> Option<&L2Level> {
    self.asks().first()
  }
}
