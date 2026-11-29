use alloy_primitives::Address;
use derive_more::{Display, From, IsVariant, TryUnwrap, Unwrap};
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

/// Represents a standalone outcome in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StandaloneOutcome {
  side_names: [SmolStr; 2],
}

impl StandaloneOutcome {
  /// Returns the side names of the standalone outcome.
  #[inline(always)]
  pub const fn side_names(&self) -> &[SmolStr] {
    self.side_names.as_slice()
  }
}

/// Identifies the kind of market deployed from an outcome template.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub enum TemplateRole {
  /// Deploys a standalone outcome with fixed side names.
  StandaloneOutcome(StandaloneOutcome),
  /// Deploys a question that can contain outcomes.
  Question,
  /// Deploys an outcome under a parent question template.
  QuestionOutcome(QuestionOutcome),
}

impl TemplateRole {
  /// Returns the standalone outcome details, if this role deploys one.
  #[inline(always)]
  pub const fn standalone_outcome(&self) -> Option<&StandaloneOutcome> {
    match self {
      Self::StandaloneOutcome(outcome) => Some(outcome),
      _ => None,
    }
  }

  /// Returns the question outcome details, if this role deploys one.
  #[inline(always)]
  pub const fn question_outcome(&self) -> Option<&QuestionOutcome> {
    match self {
      Self::QuestionOutcome(outcome) => Some(outcome),
      _ => None,
    }
  }
}

/// Identifies the parent question template for a question outcome.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct QuestionOutcome {
  parent: SmolStr,
}

impl QuestionOutcome {
  /// Returns the parent question template ID.
  #[inline(always)]
  pub const fn parent(&self) -> &SmolStr {
    &self.parent
  }

  /// Returns the parent question template ID as a string slice.
  #[inline(always)]
  pub fn parent_ref(&self) -> &str {
    &self.parent
  }
}

/// Represents the value format of an outcome template in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum ValueFormat {
  /// `%Y%m%d-%H%M`, within the next year; e.g. `20260712-1830`.
  DateTime,
  /// `YYYYMMDD` (end of day), within the next year; e.g. `20260712`.
  Date,
  /// Arbitrary string value.
  String,
  /// Free text of at most ten characters.
  ShortString,
  /// Coin name of an existing perp; e.g. `ABC` or `test:ABC`.
  HlPerp,
  /// Nonnegative integer that fits in a `u64`.
  UInt,
  /// Nonnegative decimal value.
  UDecimal,
}

impl ValueFormat {
  /// Returns the string representation of the value format.
  #[inline(always)]
  pub const fn as_str(&self) -> &str {
    match self {
      Self::DateTime => "dateTime",
      Self::Date => "date",
      Self::String => "string",
      Self::ShortString => "shortString",
      Self::HlPerp => "hlPerp",
      Self::UInt => "uInt",
      Self::UDecimal => "uDecimal",
    }
  }
}

/// Represents a keyword in the outcome template of the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Keyword {
  key: SmolStr,
  value: ValueFormat,
}

impl Keyword {
  /// Returns the key of the keyword.
  #[inline(always)]
  pub const fn key(&self) -> &SmolStr {
    &self.key
  }

  /// Returns the key of the keyword as a string slice.
  #[inline(always)]
  pub fn key_ref(&self) -> &str {
    &self.key
  }

  /// Returns the value format of the keyword.
  #[inline(always)]
  pub const fn format(&self) -> &ValueFormat {
    &self.value
  }
}

/// Represents an outcome template in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeTemplate {
  id: SmolStr,
  role: TemplateRole,
  name: SmolStr,
  description: SmolStr,
  #[cfg_attr(feature = "serde", serde(with = "serde_arc_array"))]
  keywords: Arc<[Keyword]>,
}

impl OutcomeTemplate {
  /// Returns the ID of the outcome template.
  #[inline(always)]
  pub const fn id(&self) -> &SmolStr {
    &self.id
  }

  /// Returns the ID of the outcome template as a string slice.
  #[inline(always)]
  pub fn id_ref(&self) -> &str {
    &self.id
  }

  /// Returns the role of the outcome template.
  #[inline(always)]
  pub const fn role(&self) -> &TemplateRole {
    &self.role
  }

  /// Returns the name of the outcome template.
  #[inline(always)]
  pub const fn name(&self) -> &SmolStr {
    &self.name
  }

  /// Returns the name of the outcome template as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    &self.name
  }

  /// Returns the description of the outcome template.
  #[inline(always)]
  pub const fn description(&self) -> &SmolStr {
    &self.description
  }

  /// Returns the description of the outcome template as a string slice.
  #[inline(always)]
  pub fn description_ref(&self) -> &str {
    &self.description
  }

  /// Returns the keywords of the outcome template as a slice.
  #[inline(always)]
  pub fn keywords_ref(&self) -> &[Keyword] {
    &self.keywords
  }

  /// Returns the keywords of the outcome template.
  #[inline(always)]
  pub const fn keywords(&self) -> &Arc<[Keyword]> {
    &self.keywords
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer};

  impl Serialize for Keyword {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      (self.key_ref(), self.format()).serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for Keyword {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let (key, format) = <(SmolStr, ValueFormat)>::deserialize(deserializer)?;
      Ok(Keyword { key, value: format })
    }
  }
};
