use alloy_primitives::B256;
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

mod non_funding;

pub use non_funding::*;

/// A timestamped user ledger update entry returned by Hyperliquid ledger info endpoints
/// (such as `userFunding` and `userNonFundingLedgerUpdates`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LedgerUpdate<D> {
  /// The UTC timestamp when the ledger update occurred.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  /// The transaction hash associated with the ledger update.
  #[view(get(by = ref))]
  hash: B256,
  /// The ledger update delta payload.
  #[view(get(by = ref), into(attrs(inline)))]
  delta: D,
}

impl<D> LedgerUpdate<D> {
  /// Consumes the ledger update and returns its `(time, hash, delta)` parts.
  #[inline(always)]
  pub fn into_parts(self) -> (Timestamp, B256, D) {
    (self.time, self.hash, self.delta)
  }
}
