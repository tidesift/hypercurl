use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{Decimal, ImmutableSlice, info::MarketIdentifier};

/// A single aggregated price level in an L2 order book snapshot.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct L2Level {
  px: Decimal,
  sz: Decimal,
  n: u64,
}

impl L2Level {
  /// Returns the price of this book level.
  #[inline(always)]
  pub const fn px(&self) -> &Decimal {
    &self.px
  }

  /// Returns the total resting size at this price level.
  #[inline(always)]
  pub const fn sz(&self) -> &Decimal {
    &self.sz
  }

  /// Returns the number of resting orders at this price level.
  #[inline(always)]
  pub const fn n(&self) -> u64 {
    self.n
  }
}

/// Aggregated L2 order book snapshot returned by the `l2Book` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct L2Book {
  coin: MarketIdentifier,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  levels: [ImmutableSlice<L2Level>; 2],
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  spread: Option<Decimal>,
}

impl L2Book {
  /// Returns the market identifier for this order book snapshot.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the UTC snapshot timestamp.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the raw `[bids, asks]` level arrays.
  #[inline(always)]
  pub const fn levels(&self) -> &[ImmutableSlice<L2Level>; 2] {
    &self.levels
  }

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

  /// Returns the reported spread, if present in the server response.
  #[inline(always)]
  pub const fn spread(&self) -> Option<&Decimal> {
    self.spread.as_ref()
  }
}
