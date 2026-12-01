use alloy_primitives::Address;
use derive_more::{Display, From, IsVariant, TryUnwrap, Unwrap};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{Decimal, info::LedgerUpdate};

/// Active validator staking delegation returned by the `delegations` info endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Delegation {
  validator: Address,
  amount: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  locked_until_timestamp: Timestamp,
}

impl Delegation {
  /// Returns the validator address receiving this delegation.
  #[inline(always)]
  pub const fn validator(&self) -> &Address {
    &self.validator
  }

  /// Returns the delegated HYPE amount.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }

  /// Returns the UTC timestamp until which this delegation is locked.
  #[inline(always)]
  pub const fn locked_until_timestamp(&self) -> Timestamp {
    self.locked_until_timestamp
  }
}

/// Summary of a user's staking balances and pending withdrawals returned by `delegatorSummary`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DelegatorSummary {
  delegated: Decimal,
  undelegated: Decimal,
  total_pending_withdrawal: Decimal,
  n_pending_withdrawals: u64,
}

impl DelegatorSummary {
  /// Returns total HYPE currently delegated to validators.
  #[inline(always)]
  pub const fn delegated(&self) -> &Decimal {
    &self.delegated
  }

  /// Returns total undelegated HYPE held in the staking account.
  #[inline(always)]
  pub const fn undelegated(&self) -> &Decimal {
    &self.undelegated
  }

  /// Returns total HYPE currently queued in unbonding withdrawals.
  #[inline(always)]
  pub const fn total_pending_withdrawal(&self) -> &Decimal {
    &self.total_pending_withdrawal
  }

  /// Returns the number of pending staking withdrawals.
  #[inline(always)]
  pub const fn n_pending_withdrawals(&self) -> u64 {
    self.n_pending_withdrawals
  }
}

/// Delegation or undelegation event payload inside [`DelegatorDelta::Delegate`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DelegateDelta {
  validator: Address,
  amount: Decimal,
  is_undelegate: bool,
}

impl DelegateDelta {
  /// Returns the target validator address.
  #[inline(always)]
  pub const fn validator(&self) -> &Address {
    &self.validator
  }

  /// Returns the delegated or undelegated token amount.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }

  /// Returns `true` for an undelegation, or `false` for a delegation.
  #[inline(always)]
  pub const fn is_undelegate(&self) -> bool {
    self.is_undelegate
  }
}

/// Staking account deposit payload inside [`DelegatorDelta::CDeposit`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CDepositDelta {
  amount: Decimal,
}

impl CDepositDelta {
  /// Returns the deposited HYPE amount.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }
}

/// Lifecycle phase of a staking unbonding withdrawal inside [`StakingWithdrawalDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum StakingWithdrawalPhase {
  /// Withdrawal entered the unbonding queue (`"initiated"`).
  Initiated,
  /// Unbonding period completed and tokens returned to spot (`"finalized"`).
  Finalized,
  /// A withdrawal phase not yet explicitly modeled by this crate.
  Other(SmolStr),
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
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "initiated" => Self::Initiated,
      "finalized" => Self::Finalized,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(StakingWithdrawalPhase, "a staking withdrawal phase string");

/// Staking unbonding withdrawal payload inside [`DelegatorDelta::Withdrawal`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StakingWithdrawalDelta {
  amount: Decimal,
  phase: StakingWithdrawalPhase,
}

impl StakingWithdrawalDelta {
  /// Returns the withdrawal token amount.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }

  /// Returns the unbonding phase (`"initiated"` or `"finalized"`).
  #[inline(always)]
  pub const fn phase(&self) -> &StakingWithdrawalPhase {
    &self.phase
  }
}

/// Externally tagged staking history delta inside [`DelegatorHistoryUpdate`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum DelegatorRewardSource {
  /// Reward earned from delegating stake to a validator (`"delegation"`).
  Delegation,
  /// Commission earned as a validator operator (`"commission"`).
  Commission,
  /// A reward source not yet explicitly modeled by this crate.
  Other(SmolStr),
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
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "delegation" => Self::Delegation,
      "commission" => Self::Commission,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(DelegatorRewardSource, "a delegator reward source string");

/// Historical staking reward credit returned by the `delegatorRewards` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DelegatorReward {
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  source: DelegatorRewardSource,
  total_amount: Decimal,
}

impl DelegatorReward {
  /// Returns the UTC timestamp when the reward was credited.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the reward source (`"delegation"` or `"commission"`).
  #[inline(always)]
  pub const fn source(&self) -> &DelegatorRewardSource {
    &self.source
  }

  /// Returns the total token amount rewarded.
  #[inline(always)]
  pub const fn total_amount(&self) -> &Decimal {
    &self.total_amount
  }
}
