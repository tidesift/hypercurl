use alloy_primitives::B256;
use jiff::Timestamp;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

mod non_funding;

pub use non_funding::*;

/// A timestamped user ledger update entry returned by Hyperliquid ledger info endpoints
/// (such as `userFunding` and `userNonFundingLedgerUpdates`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LedgerUpdate<D> {
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  hash: B256,
  delta: D,
}

impl<D> LedgerUpdate<D> {
  /// Returns the UTC timestamp when the ledger update occurred.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the transaction hash associated with the ledger update.
  #[inline(always)]
  pub const fn hash(&self) -> &B256 {
    &self.hash
  }

  /// Returns a reference to the ledger update delta payload.
  #[inline(always)]
  pub const fn delta(&self) -> &D {
    &self.delta
  }

  /// Consumes the ledger update and returns its delta payload.
  #[inline(always)]
  pub fn into_delta(self) -> D {
    self.delta
  }

  /// Consumes the ledger update and returns its `(time, hash, delta)` parts.
  #[inline(always)]
  pub fn into_parts(self) -> (Timestamp, B256, D) {
    (self.time, self.hash, self.delta)
  }
}
