use alloy_primitives::Address;
use derive_more::{Display, From};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, IntoUtf8Bytes, Utf8Bytes, info::LedgerUpdate};

/// Active validator staking delegation returned by the `delegations` info endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Delegation {
  /// The validator address receiving this delegation.
  #[view(get(by = ref))]
  validator: Address,
  /// The delegated HYPE amount.
  amount: Decimal,
  /// The UTC timestamp until which this delegation is locked.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  locked_until_timestamp: Timestamp,
}

/// Summary of a user's staking balances and pending withdrawals returned by `delegatorSummary`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DelegatorSummary {
  /// The total HYPE currently delegated to validators.
  delegated: Decimal,
  /// The total undelegated HYPE held in the staking account.
  undelegated: Decimal,
  /// The total HYPE currently queued in unbonding withdrawals.
  total_pending_withdrawal: Decimal,
  /// The number of pending staking withdrawals.
  n_pending_withdrawals: u64,
}

/// Delegation or undelegation event payload inside [`DelegatorDelta::Delegate`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DelegateDelta {
  /// The target validator address.
  #[view(get(by = ref))]
  validator: Address,
  /// The delegated or undelegated token amount.
  amount: Decimal,
  /// `true` for an undelegation, or `false` for a delegation.
  is_undelegate: bool,
}

/// Staking account deposit payload inside [`DelegatorDelta::CDeposit`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CDepositDelta {
  /// The deposited HYPE amount.
  amount: Decimal,
}

/// Lifecycle phase of a staking unbonding withdrawal inside [`StakingWithdrawalDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum StakingWithdrawalPhase {
  /// Withdrawal entered the unbonding queue (`"initiated"`).
  Initiated,
  /// Unbonding period completed and tokens returned to spot (`"finalized"`).
  Finalized,
  /// A withdrawal phase not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl StakingWithdrawalPhase {
  /// Returns the wire-format withdrawal phase string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Initiated => "initiated",
      Self::Finalized => "finalized",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "initiated" => Self::Initiated,
      "finalized" => Self::Finalized,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(StakingWithdrawalPhase, "a staking withdrawal phase string");

/// Staking unbonding withdrawal payload inside [`DelegatorDelta::Withdrawal`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StakingWithdrawalDelta {
  /// The withdrawal token amount.
  amount: Decimal,
  /// The unbonding phase (`"initiated"` or `"finalized"`).
  phase: StakingWithdrawalPhase,
}

/// Externally tagged staking history delta inside [`DelegatorHistoryUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum DelegatorDelta {
  /// Validator delegation or undelegation (`{"delegate": {...}}`).
  Delegate(DelegateDelta),
  /// Deposit into the staking account (`{"cDeposit": {"amount": "..."}}`).
  #[cfg_attr(feature = "serde", serde(rename = "cDeposit"))]
  CDeposit(CDepositDelta),
  /// Withdrawal from the staking account (`{"withdrawal": {"amount": "...", "phase": "..."}}`).
  Withdrawal(StakingWithdrawalDelta),
}

/// Type alias for a staking history entry returned by `delegatorHistory`.
pub type DelegatorHistoryUpdate = LedgerUpdate<DelegatorDelta>;

/// Origin of a staking reward reported inside [`DelegatorReward`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum DelegatorRewardSource {
  /// Reward earned from delegating stake to a validator (`"delegation"`).
  Delegation,
  /// Commission earned as a validator operator (`"commission"`).
  Commission,
  /// A reward source not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl DelegatorRewardSource {
  /// Returns the wire-format reward source string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Delegation => "delegation",
      Self::Commission => "commission",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "delegation" => Self::Delegation,
      "commission" => Self::Commission,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(DelegatorRewardSource, "a delegator reward source string");

/// Historical staking reward credit returned by the `delegatorRewards` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DelegatorReward {
  /// The UTC timestamp when the reward was credited.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  /// The reward source (`"delegation"` or `"commission"`).
  source: DelegatorRewardSource,
  /// The total token amount rewarded.
  total_amount: Decimal,
}
