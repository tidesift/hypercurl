use alloy_primitives::Address;
use derive_more::{AsRef, Deref, Display, From, Into, IsVariant, TryUnwrap, Unwrap};
use rust_decimal::Decimal;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use triomphe::Arc;

use super::{
  super::TokenSymbol, OutcomeId, OutcomeSideTokenId, QuestionId, TemplateId, VenueName,
  error::ParseValueFormatError,
};

use crate::info::DeployerFeeScale;
#[cfg(feature = "serde")]
use crate::utils::serde::arc_array;

/// Description text for the Hyperliquid Core API.
///
/// May contain either a plain human-readable text or pipe-delimited `key:value` pairs
/// when the associated `name` field is a `template:` directive.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, Into, AsRef, Deref)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct DescriptionText(SmolStr);

impl DescriptionText {
  /// Returns the description text as a string slice.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    &self.0
  }

  /// Returns an iterator over the `key:value` pairs in a pipe-delimited description text.
  #[inline]
  pub fn pairs(&self) -> impl Iterator<Item = (&str, &str)> {
    self
      .0
      .split('|')
      .filter_map(|segment| segment.split_once(':'))
  }

  /// Looks up a specific parameter value by key (zero allocation).
  #[inline]
  pub fn get_param(&self, key: &str) -> Option<&str> {
    self.pairs().find_map(|(k, v)| (k == key).then_some(v))
  }
}

string_newtype_impls!(DescriptionText);

/// Outcome deployer limits for the Hyperliquid Core API.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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
  name: TemplatedText,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  token: Option<OutcomeSideTokenId>,
}

impl SideSpecification {
  /// Creates a new `SideSpecification`.
  #[inline(always)]
  pub const fn new(name: TemplatedText, token: Option<OutcomeSideTokenId>) -> Self {
    Self { name, token }
  }

  /// Returns the name of the side.
  #[inline(always)]
  pub const fn name(&self) -> &TemplatedText {
    &self.name
  }

  /// Returns the name of the side as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    self.name.as_str()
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
pub struct Outcome {
  outcome: OutcomeId,
  name: TemplatedText,
  description: DescriptionText,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  side_specs: Arc<[SideSpecification]>,
  quote_token: TokenSymbol,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  deployer: Option<Address>,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  venue: Option<VenueName>,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  deployer_fee_scale: Option<DeployerFeeScale>,
}

impl Outcome {
  /// Returns the outcome ID.
  #[inline(always)]
  pub const fn outcome(&self) -> OutcomeId {
    self.outcome
  }

  /// Returns the name of the outcome.
  #[inline(always)]
  pub const fn name(&self) -> &TemplatedText {
    &self.name
  }

  /// Returns the name of the outcome as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the description of the outcome.
  #[inline(always)]
  pub const fn description(&self) -> &DescriptionText {
    &self.description
  }

  /// Returns the description text as a string slice.
  #[inline(always)]
  pub fn description_ref(&self) -> &str {
    self.description.as_str()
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
  pub const fn quote_token(&self) -> &TokenSymbol {
    &self.quote_token
  }

  /// Returns the quote token for the outcome as a string slice.
  #[inline(always)]
  pub fn quote_token_ref(&self) -> &str {
    self.quote_token.as_str()
  }

  /// Returns the deployer address for the outcome, if any.
  #[inline(always)]
  pub const fn deployer(&self) -> Option<&Address> {
    self.deployer.as_ref()
  }

  /// Returns the venue for the outcome, if any.
  #[inline(always)]
  pub const fn venue(&self) -> Option<&VenueName> {
    self.venue.as_ref()
  }

  /// Returns the venue for the outcome as a string slice, if any.
  #[inline(always)]
  pub fn venue_ref(&self) -> Option<&str> {
    self.venue.as_ref().map(VenueName::as_str)
  }

  /// Returns the deployer fee scale for the outcome, if any.
  #[inline(always)]
  pub const fn deployer_fee_scale(&self) -> Option<&DeployerFeeScale> {
    self.deployer_fee_scale.as_ref()
  }
}

/// Identifier for an active question in the Hyperliquid Core API.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
pub enum QuestionIdentifier {
  /// Active question identifier.
  /// Contains the ID of an active question.
  Active(ActiveQuestionIdentifier),
  /// Settled question identifier.
  /// Contains the ID of a settled question.
  Settled(SettledQuestionIdentifier),
}

impl QuestionIdentifier {
  /// Returns the underlying question ID regardless of whether it is active or settled.
  #[inline(always)]
  pub const fn id(&self) -> QuestionId {
    match self {
      Self::Active(id) => id.active(),
      Self::Settled(id) => id.settled(),
    }
  }
}

/// Summary of a parent question associated with a settled outcome.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ParentQuestionSummary {
  question: QuestionIdentifier,
  name: TemplatedText,
  description: DescriptionText,
}

impl ParentQuestionSummary {
  /// Returns the parent question identifier (active or settled).
  #[inline(always)]
  pub const fn question(&self) -> &QuestionIdentifier {
    &self.question
  }

  /// Returns the name of the parent question.
  #[inline(always)]
  pub const fn name(&self) -> &TemplatedText {
    &self.name
  }

  /// Returns the name of the parent question as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the description of the parent question.
  #[inline(always)]
  pub const fn description(&self) -> &DescriptionText {
    &self.description
  }

  /// Returns the description text as a string slice.
  #[inline(always)]
  pub fn description_ref(&self) -> &str {
    self.description.as_str()
  }
}

/// Represents a settled outcome in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SettledOutcome {
  spec: Outcome,
  #[cfg_attr(feature = "serde", serde(with = "rust_decimal::serde::str"))]
  settle_fraction: Decimal,
  details: DescriptionText,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  question: Option<ParentQuestionSummary>,
}

impl SettledOutcome {
  /// Returns the outcome specification.
  #[inline(always)]
  pub const fn spec(&self) -> &Outcome {
    &self.spec
  }

  /// Returns the settle fraction.
  #[inline(always)]
  pub const fn settle_fraction(&self) -> &Decimal {
    &self.settle_fraction
  }

  /// Returns the details of the settled outcome.
  #[inline(always)]
  pub const fn details(&self) -> &DescriptionText {
    &self.details
  }

  /// Returns the details of the settled outcome as a string slice.
  #[inline(always)]
  pub fn details_ref(&self) -> &str {
    self.details.as_str()
  }

  /// Returns the associated question, if any.
  #[inline(always)]
  pub const fn parent_question(&self) -> Option<&ParentQuestionSummary> {
    self.question.as_ref()
  }
}

/// Details for a standalone outcome template role.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StandaloneOutcomeRole {
  side_names: [SmolStr; 2],
}

impl StandaloneOutcomeRole {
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
  StandaloneOutcome(StandaloneOutcomeRole),
  /// Deploys a question that can contain outcomes.
  Question,
  /// Deploys an outcome under a parent question template.
  QuestionOutcome(QuestionOutcomeRole),
}

impl TemplateRole {
  /// Returns the standalone outcome details, if this role deploys one.
  #[inline(always)]
  pub const fn standalone_outcome(&self) -> Option<&StandaloneOutcomeRole> {
    match self {
      Self::StandaloneOutcome(outcome) => Some(outcome),
      _ => None,
    }
  }

  /// Returns the question outcome details, if this role deploys one.
  #[inline(always)]
  pub const fn question_outcome(&self) -> Option<&QuestionOutcomeRole> {
    match self {
      Self::QuestionOutcome(outcome) => Some(outcome),
      _ => None,
    }
  }
}

/// Details for a question outcome template role, including its parent template ID.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct QuestionOutcomeRole {
  parent: TemplateId,
}

impl QuestionOutcomeRole {
  /// Returns the parent question template ID.
  #[inline(always)]
  pub const fn parent_template_id(&self) -> &TemplateId {
    &self.parent
  }

  /// Returns the parent question template ID as a string slice.
  #[inline(always)]
  pub fn parent_template_id_ref(&self) -> &str {
    self.parent.as_str()
  }
}

/// Represents the value format of an outcome template in the Hyperliquid Core API.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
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
  pub const fn as_str(&self) -> &'static str {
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

  fn from_str_inner<S>(src: S) -> Result<Self, ParseValueFormatError>
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "dateTime" => Ok(Self::DateTime),
      "date" => Ok(Self::Date),
      "string" => Ok(Self::String),
      "shortString" => Ok(Self::ShortString),
      "hlPerp" => Ok(Self::HlPerp),
      "uInt" => Ok(Self::UInt),
      "uDecimal" => Ok(Self::UDecimal),
      _ => Err(ParseValueFormatError(src.into())),
    }
  }
}

closed_str_enum_impls!(ValueFormat, ParseValueFormatError);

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

/// Represents a text field in the Hyperliquid HIP-4 API that can either be
/// a raw string or a structured template directive (prefixed with `"template:"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, Into, Deref, AsRef)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct TemplatedText(SmolStr);

string_newtype_impls!(TemplatedText);

impl TemplatedText {
  const TEMPLATE_PREFIX: &str = "template:";

  /// Returns the underlying string slice.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    &self.0
  }

  /// Returns `true` if this text represents a template directive.
  #[inline(always)]
  pub fn is_template(&self) -> bool {
    self.0.starts_with(Self::TEMPLATE_PREFIX)
  }

  /// Returns the template identifier without the `"template:"` prefix if it is a template,
  /// or `None` if it is a plain text string.
  #[inline]
  pub fn template_name(&self) -> Option<&str> {
    self.0.strip_prefix(Self::TEMPLATE_PREFIX)
  }
}

/// Represents an outcome template in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeTemplate {
  id: TemplateId,
  role: TemplateRole,
  name: SmolStr,
  description: SmolStr,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  keywords: Arc<[Keyword]>,
}

impl OutcomeTemplate {
  /// Returns the ID of the outcome template.
  #[inline(always)]
  pub const fn id(&self) -> &TemplateId {
    &self.id
  }

  /// Returns the ID of the outcome template as a string slice.
  #[inline(always)]
  pub fn id_ref(&self) -> &str {
    self.id.as_str()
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

/// Prediction market question in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeQuestion {
  question: QuestionId,
  name: TemplatedText,
  description: DescriptionText,
  fallback_outcome: OutcomeId,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  named_outcomes: Arc<[OutcomeId]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  settled_named_outcomes: Arc<[OutcomeId]>,
}

impl OutcomeQuestion {
  /// Returns the question ID of the prediction market question.
  #[inline(always)]
  pub const fn question_id(&self) -> QuestionId {
    self.question
  }

  /// Returns the name of the prediction market question.
  #[inline(always)]
  pub const fn name(&self) -> &TemplatedText {
    &self.name
  }

  /// Returns the name of the prediction market question as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the description of the prediction market question.
  #[inline(always)]
  pub const fn description(&self) -> &DescriptionText {
    &self.description
  }

  /// Returns the description of the prediction market question as a string slice.
  #[inline(always)]
  pub fn description_ref(&self) -> &str {
    self.description.as_str()
  }

  /// Returns the fallback outcome of the prediction market question.
  #[inline(always)]
  pub const fn fallback_outcome(&self) -> OutcomeId {
    self.fallback_outcome
  }

  /// Returns the named outcomes of the prediction market question.
  #[inline(always)]
  pub const fn named_outcomes(&self) -> &Arc<[OutcomeId]> {
    &self.named_outcomes
  }

  /// Returns the named outcomes of the prediction market question as a slice.
  #[inline(always)]
  pub fn named_outcomes_ref(&self) -> &[OutcomeId] {
    &self.named_outcomes
  }

  /// Returns the settled named outcomes of the prediction market question.
  #[inline(always)]
  pub const fn settled_named_outcomes(&self) -> &Arc<[OutcomeId]> {
    &self.settled_named_outcomes
  }

  /// Returns the settled named outcomes of the prediction market question as a slice.
  #[inline(always)]
  pub fn settled_named_outcomes_ref(&self) -> &[OutcomeId] {
    &self.settled_named_outcomes
  }
}

/// Delegated HIP-4 outcome-deployer operation name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum OutcomeSubDeployerOperation {
  /// Register a standalone outcome from an approved template.
  RegisterStandaloneOutcomeFromTemplate,
  /// Register a question from an approved template.
  RegisterQuestionFromTemplate,
  /// Register a named outcome and associate it with a question from an approved template.
  RegisterAndAssociateNamedOutcomeFromTemplate,
  /// Settle an individual outcome.
  SettleOutcome,
  /// Settle a parent question.
  SettleQuestion,
  /// An operation name not recognized by this version of the crate.
  Other(SmolStr),
}

impl OutcomeSubDeployerOperation {
  /// Returns the wire-format name of the delegated operation.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::RegisterStandaloneOutcomeFromTemplate => "registerStandaloneOutcomeFromTemplate",
      Self::RegisterQuestionFromTemplate => "registerQuestionFromTemplate",
      Self::RegisterAndAssociateNamedOutcomeFromTemplate => {
        "registerAndAssociateNamedOutcomeFromTemplate"
      }
      Self::SettleOutcome => "settleOutcome",
      Self::SettleQuestion => "settleQuestion",
      Self::Other(other) => other.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "registerStandaloneOutcomeFromTemplate" => Self::RegisterStandaloneOutcomeFromTemplate,
      "registerQuestionFromTemplate" => Self::RegisterQuestionFromTemplate,
      "registerAndAssociateNamedOutcomeFromTemplate" => {
        Self::RegisterAndAssociateNamedOutcomeFromTemplate
      }
      "settleOutcome" => Self::SettleOutcome,
      "settleQuestion" => Self::SettleQuestion,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(
  OutcomeSubDeployerOperation,
  "an outcome sub-deployer operation name string"
);

/// A delegated outcome-deployer operation and its authorized addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutcomeSubDeployerGrant {
  operation: OutcomeSubDeployerOperation,
  executors: Arc<[Address]>,
}

impl OutcomeSubDeployerGrant {
  /// Returns the delegated operation.
  #[inline(always)]
  pub const fn operation(&self) -> &OutcomeSubDeployerOperation {
    &self.operation
  }

  /// Returns the delegated operation name as a string slice.
  #[inline(always)]
  pub fn operation_ref(&self) -> &str {
    self.operation.as_str()
  }

  /// Returns the authorized executor addresses.
  #[inline(always)]
  pub const fn executors(&self) -> &Arc<[Address]> {
    &self.executors
  }

  /// Returns the authorized executor addresses as a slice.
  #[inline(always)]
  pub fn executors_ref(&self) -> &[Address] {
    &self.executors
  }
}

/// An outcome deployer and the operations it has delegated.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeDeployer {
  deployer: Address,
  venue: VenueName,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  sub_deployers: Arc<[OutcomeSubDeployerGrant]>,
}

impl OutcomeDeployer {
  /// Returns the deployer address.
  #[inline(always)]
  pub const fn deployer(&self) -> &Address {
    &self.deployer
  }

  /// Returns the deployer's venue.
  #[inline(always)]
  pub const fn venue(&self) -> &VenueName {
    &self.venue
  }

  /// Returns the deployer's venue as a string slice.
  #[inline(always)]
  pub fn venue_ref(&self) -> &str {
    self.venue.as_str()
  }

  /// Returns the delegated operations.
  #[inline(always)]
  pub const fn sub_deployers(&self) -> &Arc<[OutcomeSubDeployerGrant]> {
    &self.sub_deployers
  }

  /// Returns the delegated operations as a slice.
  #[inline(always)]
  pub fn sub_deployers_ref(&self) -> &[OutcomeSubDeployerGrant] {
    &self.sub_deployers
  }
}

/// Prediction market outcomes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeMeta {
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  outcomes: Arc<[Outcome]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  questions: Arc<[OutcomeQuestion]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  deployers: Arc<[OutcomeDeployer]>,
  fee_scale: SmolStr,
}

impl OutcomeMeta {
  /// Returns the outcomes of the prediction market.
  #[inline(always)]
  pub const fn outcomes(&self) -> &Arc<[Outcome]> {
    &self.outcomes
  }

  /// Returns the outcomes of the prediction market as a slice.
  #[inline(always)]
  pub fn outcomes_ref(&self) -> &[Outcome] {
    &self.outcomes
  }

  /// Returns the questions of the prediction market.
  #[inline(always)]
  pub const fn questions(&self) -> &Arc<[OutcomeQuestion]> {
    &self.questions
  }

  /// Returns the questions of the prediction market as a slice.
  #[inline(always)]
  pub fn questions_ref(&self) -> &[OutcomeQuestion] {
    &self.questions
  }

  /// Returns the outcome deployers.
  #[inline(always)]
  pub const fn deployers(&self) -> &Arc<[OutcomeDeployer]> {
    &self.deployers
  }

  /// Returns the outcome deployers as a slice.
  #[inline(always)]
  pub fn deployers_ref(&self) -> &[OutcomeDeployer] {
    &self.deployers
  }

  /// Returns the root outcome fee scale.
  #[inline(always)]
  pub const fn fee_scale(&self) -> &SmolStr {
    &self.fee_scale
  }

  /// Returns the root outcome fee scale as a string slice.
  #[inline(always)]
  pub fn fee_scale_ref(&self) -> &str {
    &self.fee_scale
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{self, MapAccess, Visitor},
  };

  impl Serialize for QuestionIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Active(id) => id.serialize(serializer),
        Self::Settled(id) => id.serialize(serializer),
      }
    }
  }

  impl<'de> Deserialize<'de> for QuestionIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      enum Field {
        Active,
        Settled,
        #[cfg(not(feature = "strict-serde"))]
        Ignore,
      }

      impl<'de> Deserialize<'de> for Field {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
          D: Deserializer<'de>,
        {
          struct FieldVisitor;

          impl Visitor<'_> for FieldVisitor {
            type Value = Field;

            fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
              formatter.write_str("`active` or `settled`")
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
              E: de::Error,
            {
              match value {
                "active" => Ok(Field::Active),
                "settled" => Ok(Field::Settled),
                #[cfg(feature = "strict-serde")]
                _ => Err(de::Error::unknown_field(value, &["active", "settled"])),
                #[cfg(not(feature = "strict-serde"))]
                _ => Ok(Field::Ignore),
              }
            }
          }

          deserializer.deserialize_identifier(FieldVisitor)
        }
      }

      struct QuestionIdentifierVisitor;

      impl<'de> Visitor<'de> for QuestionIdentifierVisitor {
        type Value = QuestionIdentifier;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a map with either `active` or `settled` question ID")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let mut result: Option<QuestionIdentifier> = None;
          while let Some(key) = map.next_key::<Field>()? {
            match key {
              Field::Active => {
                if result.is_some() {
                  return Err(de::Error::custom(
                    "duplicate or conflicting `active`/`settled` field in QuestionIdentifier",
                  ));
                }
                let active = map.next_value::<QuestionId>()?;
                result = Some(QuestionIdentifier::Active(ActiveQuestionIdentifier {
                  active,
                }));
              }
              Field::Settled => {
                if result.is_some() {
                  return Err(de::Error::custom(
                    "duplicate or conflicting `active`/`settled` field in QuestionIdentifier",
                  ));
                }
                let settled = map.next_value::<QuestionId>()?;
                result = Some(QuestionIdentifier::Settled(SettledQuestionIdentifier {
                  settled,
                }));
              }
              #[cfg(not(feature = "strict-serde"))]
              Field::Ignore => {
                let _ = map.next_value::<de::IgnoredAny>()?;
              }
            }
          }

          result.ok_or_else(|| de::Error::custom("missing `active` or `settled` field"))
        }
      }

      deserializer.deserialize_map(QuestionIdentifierVisitor)
    }
  }

  impl Serialize for OutcomeSubDeployerGrant {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      (self.operation(), self.executors_ref()).serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for OutcomeSubDeployerGrant {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let (operation, executors) =
        <(OutcomeSubDeployerOperation, Vec<Address>)>::deserialize(deserializer)?;
      Ok(Self {
        operation,
        executors: executors.into(),
      })
    }
  }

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
