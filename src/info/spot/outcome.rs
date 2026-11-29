use alloy_primitives::Address;
use derive_more::{From, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use triomphe::Arc;

use super::{OutcomeId, OutcomeSideTokenId, QuestionId};

#[cfg(feature = "serde")]
use crate::utils::serde_arc_array;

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

/// Side specification for the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SideSpecification {
  name: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  token: Option<OutcomeSideTokenId>,
}

impl SideSpecification {
  /// Returns the name of the side.
  #[inline(always)]
  pub const fn name(&self) -> &SmolStr {
    &self.name
  }

  /// Returns the token ID associated with the side, if any.
  #[inline(always)]
  pub const fn token(&self) -> Option<OutcomeSideTokenId> {
    self.token
  }
}

/// Outcome specification for the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeSpecification {
  outcome: OutcomeId,
  name: SmolStr,
  description: SmolStr,
  #[cfg_attr(feature = "serde", serde(with = "serde_arc_array"))]
  side_specs: Arc<[SideSpecification]>,
  quote_token: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  deployer: Option<Address>,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  venue: Option<SmolStr>,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  deployer_fee_scale: Option<SmolStr>,
}

impl OutcomeSpecification {
  /// Returns the outcome ID.
  #[inline(always)]
  pub const fn outcome(&self) -> OutcomeId {
    self.outcome
  }

  /// Returns the name of the outcome.
  #[inline(always)]
  pub const fn name(&self) -> &SmolStr {
    &self.name
  }

  /// Returns the description of the outcome.
  #[inline(always)]
  pub const fn description(&self) -> &SmolStr {
    &self.description
  }

  /// Returns the side specifications for the outcome.
  #[inline(always)]
  pub const fn side_specs(&self) -> &Arc<[SideSpecification]> {
    &self.side_specs
  }

  /// Returns a reference to the side specifications as a slice.
  #[inline(always)]
  pub fn side_specs_ref(&self) -> &[SideSpecification] {
    &self.side_specs
  }

  /// Returns the quote token for the outcome.
  #[inline(always)]
  pub const fn quote_token(&self) -> &SmolStr {
    &self.quote_token
  }

  /// Returns the deployer address for the outcome, if any.
  #[inline(always)]
  pub const fn deployer(&self) -> Option<&Address> {
    self.deployer.as_ref()
  }

  /// Returns the venue for the outcome, if any.
  #[inline(always)]
  pub const fn venue(&self) -> Option<&SmolStr> {
    self.venue.as_ref()
  }

  /// Returns the deployer fee scale for the outcome, if any.
  #[inline(always)]
  pub const fn deployer_fee_scale(&self) -> Option<&SmolStr> {
    self.deployer_fee_scale.as_ref()
  }
}

/// Identifier for an active question in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ActiveQuestionIdentifier {
  active: QuestionId,
}

impl ActiveQuestionIdentifier {
  /// Returns the active question ID.
  #[inline(always)]
  pub const fn active(&self) -> QuestionId {
    self.active
  }
}

/// Identifier for a settled question in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SettledQuestionIdentifier {
  settled: QuestionId,
}

impl SettledQuestionIdentifier {
  /// Returns the settled question ID.
  #[inline(always)]
  pub const fn settled(&self) -> QuestionId {
    self.settled
  }
}

/// Identifier for a question in the Hyperliquid Core API, which can be either active or settled.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum QuestionIdentifier {
  /// Active question identifier.
  /// Contains the ID of an active question.
  Active(ActiveQuestionIdentifier),
  /// Settled question identifier.
  /// Contains the ID of a settled question.
  Settled(SettledQuestionIdentifier),
}

/// Represents a question in the Hyperliquid Core API, including its identifier, name, and description.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Question {
  question: QuestionIdentifier,
  name: SmolStr,
  description: SmolStr,
}

impl Question {
  /// Returns the question identifier.
  #[inline(always)]
  pub const fn question(&self) -> &QuestionIdentifier {
    &self.question
  }

  /// Returns the name of the question.
  #[inline(always)]
  pub const fn name(&self) -> &SmolStr {
    &self.name
  }

  /// Returns the description of the question.
  #[inline(always)]
  pub const fn description(&self) -> &SmolStr {
    &self.description
  }
}

/// Represents a settled outcome in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SettledOutcome {
  spec: OutcomeSpecification,
  settle_fraction: SmolStr,
  details: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  question: Option<Question>,
}

impl SettledOutcome {
  /// Returns the outcome specification.
  #[inline(always)]
  pub const fn spec(&self) -> &OutcomeSpecification {
    &self.spec
  }

  /// Returns the settle fraction.
  #[inline(always)]
  pub const fn settle_fraction(&self) -> &SmolStr {
    &self.settle_fraction
  }

  /// Returns the details of the settled outcome.
  #[inline(always)]
  pub const fn details(&self) -> &SmolStr {
    &self.details
  }

  /// Returns the associated question, if any.
  #[inline(always)]
  pub const fn question(&self) -> Option<&Question> {
    self.question.as_ref()
  }
}
