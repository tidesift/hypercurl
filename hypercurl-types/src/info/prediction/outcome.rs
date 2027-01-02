use alloy_primitives::Address;
use derive_more::{AsRef, Deref, Display, From, Into};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use super::{super::TokenSymbol, OutcomeId, OutcomeSideTokenId, QuestionId, TemplateId, VenueName};

use crate::{
  Decimal, ImmutableSlice, IntoUtf8Bytes, UnknownMessage, Utf8Bytes, info::DeployerFeeScale,
};

/// Description text for the Hyperliquid Core API.
///
/// May contain either a plain human-readable text or pipe-delimited `key:value` pairs
/// when the associated `name` field is a `template:` directive.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, Into, AsRef, Deref, View)]
#[view(get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct DescriptionText(
  /// The description text as a string slice.
  #[view(get(rename = as_str))]
  Utf8Bytes,
);

impl DescriptionText {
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeDeployerLimits {
  /// The number of daily outcomes remaining for the deployer.
  n_daily_outcomes_remaining: u64,
  /// The number of active outcomes remaining for the deployer.
  n_active_outcomes_remaining: u64,
}

/// Side specification for the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SideSpecification {
  /// The name of the side.
  #[view(get(name = name_ref, type = &str, fn = TemplatedText::as_str, attrs(inline)))]
  name: TemplatedText,
  /// The token ID associated with the side, if any.
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  token: Option<OutcomeSideTokenId>,
}

/// Outcome specification for the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Outcome {
  /// The outcome ID.
  outcome: OutcomeId,
  /// The name of the outcome.
  #[view(get(name = name_ref, type = &str, fn = TemplatedText::as_str, attrs(inline)))]
  name: TemplatedText,
  /// The description of the outcome.
  #[view(get(name = description_ref, type = &str, fn = DescriptionText::as_str, attrs(inline)))]
  description: DescriptionText,
  /// The side specifications for the outcome.
  #[view(get(by = ref), get(name = side_specs_ref, attrs(inline)))]
  side_specs: ImmutableSlice<SideSpecification>,
  /// The quote token for the outcome, when reported (omitted in the WebSocket `OutcomeSpec`
  /// schema).
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  quote_token: Option<TokenSymbol>,
  /// The deployer address for the outcome, if any.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  deployer: Option<Address>,
  /// The venue for the outcome, if any.
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  venue: Option<VenueName>,
  /// The deployer fee scale for the outcome, if any.
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  deployer_fee_scale: Option<DeployerFeeScale>,
}

impl Outcome {
  /// Returns the quote token for the outcome as a string slice, if any.
  #[inline(always)]
  pub fn quote_token_ref(&self) -> Option<&str> {
    self.quote_token.as_ref().map(TokenSymbol::as_str)
  }

  /// Returns the venue for the outcome as a string slice, if any.
  #[inline(always)]
  pub fn venue_ref(&self) -> Option<&str> {
    self.venue.as_ref().map(VenueName::as_str)
  }
}

/// Identifier for an active question in the Hyperliquid Core API.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ActiveQuestionIdentifier {
  /// The active question ID.
  active: QuestionId,
}

/// Identifier for a settled question in the Hyperliquid Core API.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SettledQuestionIdentifier {
  /// The settled question ID.
  settled: QuestionId,
}

/// Identifier for a question in the Hyperliquid Core API, which can be either active or settled.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ParentQuestionSummary {
  /// The parent question identifier (active or settled).
  question: QuestionIdentifier,
  /// The name of the parent question.
  #[view(get(name = name_ref, type = &str, fn = TemplatedText::as_str, attrs(inline)))]
  name: TemplatedText,
  /// The description of the parent question.
  #[view(get(name = description_ref, type = &str, fn = DescriptionText::as_str, attrs(inline)))]
  description: DescriptionText,
}

/// Represents a settled outcome in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SettledOutcome {
  /// The outcome specification.
  spec: Outcome,
  /// The settle fraction.
  settle_fraction: Decimal,
  /// The details of the settled outcome.
  #[view(get(name = details_ref, type = &str, fn = DescriptionText::as_str, attrs(inline)))]
  details: DescriptionText,
  /// The associated question, if any.
  #[view(get(rename = parent_question))]
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  question: Option<ParentQuestionSummary>,
}

/// Details for a standalone outcome template role.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StandaloneOutcomeRole {
  /// The side names of the standalone outcome.
  #[view(get(type = &[Utf8Bytes], fn = <[Utf8Bytes; 2]>::as_slice))]
  side_names: [Utf8Bytes; 2],
}

/// Identifies the kind of market deployed from an outcome template.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum TemplateRole {
  /// Deploys a standalone outcome with fixed side names.
  StandaloneOutcome(StandaloneOutcomeRole),
  /// Deploys a question that can contain outcomes.
  Question,
  /// Deploys an outcome under a parent question template.
  QuestionOutcome(QuestionOutcomeRole),
  /// A template role not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// role value written anew as JSON.
  Other(UnknownMessage),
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct QuestionOutcomeRole {
  /// The parent question template ID.
  #[view(
    rename = parent_template_id,
    get(name = parent_template_id_ref, type = &str, fn = TemplateId::as_str, attrs(inline))
  )]
  parent: TemplateId,
}

/// Represents the value format of an outcome template in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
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
  /// A value format string not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl ValueFormat {
  /// Returns the wire-format value format string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::DateTime => "dateTime",
      Self::Date => "date",
      Self::String => "string",
      Self::ShortString => "shortString",
      Self::HlPerp => "hlPerp",
      Self::UInt => "uInt",
      Self::UDecimal => "uDecimal",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "dateTime" => Self::DateTime,
      "date" => Self::Date,
      "string" => Self::String,
      "shortString" => Self::ShortString,
      "hlPerp" => Self::HlPerp,
      "uInt" => Self::UInt,
      "uDecimal" => Self::UDecimal,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

crate::info::open_str_enum_impls!(ValueFormat, "a value format string");

/// Represents a keyword in the outcome template of the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct Keyword {
  /// The key of the keyword.
  #[view(get(by = ref), get(name = key_ref, attrs(inline)))]
  key: Utf8Bytes,
  /// The value format of the keyword.
  #[view(get(rename = format))]
  value: ValueFormat,
}

/// Represents a text field in the Hyperliquid HIP-4 API that can either be
/// a raw string or a structured template directive (prefixed with `"template:"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, Into, Deref, AsRef, View)]
#[view(get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct TemplatedText(
  /// The underlying string slice.
  #[view(get(rename = as_str))]
  Utf8Bytes,
);

string_newtype_impls!(TemplatedText);

impl TemplatedText {
  const TEMPLATE_PREFIX: &str = "template:";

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
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeTemplate {
  /// The ID of the outcome template.
  #[view(get(name = id_ref, type = &str, fn = TemplateId::as_str, attrs(inline)))]
  id: TemplateId,
  /// The role of the outcome template.
  role: TemplateRole,
  /// The name of the outcome template.
  #[view(get(by = ref), get(name = name_ref, attrs(inline)))]
  name: Utf8Bytes,
  /// The description of the outcome template.
  #[view(get(by = ref), get(name = description_ref, attrs(inline)))]
  description: Utf8Bytes,
  /// The keywords of the outcome template.
  #[view(get(by = ref), get(name = keywords_ref, attrs(inline)))]
  keywords: ImmutableSlice<Keyword>,
}

/// Prediction market question in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeQuestion {
  /// The question ID of the prediction market question.
  #[view(get(rename = question_id))]
  question: QuestionId,
  /// The name of the prediction market question.
  #[view(get(name = name_ref, type = &str, fn = TemplatedText::as_str, attrs(inline)))]
  name: TemplatedText,
  /// The description of the prediction market question.
  #[view(get(name = description_ref, type = &str, fn = DescriptionText::as_str, attrs(inline)))]
  description: DescriptionText,
  /// The fallback outcome of the prediction market question.
  fallback_outcome: OutcomeId,
  /// The named outcomes of the prediction market question.
  #[view(get(by = ref), get(name = named_outcomes_ref, attrs(inline)))]
  named_outcomes: ImmutableSlice<OutcomeId>,
  /// The settled named outcomes of the prediction market question.
  #[view(get(by = ref), get(name = settled_named_outcomes_ref, attrs(inline)))]
  settled_named_outcomes: ImmutableSlice<OutcomeId>,
}

/// Delegated HIP-4 outcome-deployer operation name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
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
  Other(Utf8Bytes),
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
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "registerStandaloneOutcomeFromTemplate" => Self::RegisterStandaloneOutcomeFromTemplate,
      "registerQuestionFromTemplate" => Self::RegisterQuestionFromTemplate,
      "registerAndAssociateNamedOutcomeFromTemplate" => {
        Self::RegisterAndAssociateNamedOutcomeFromTemplate
      }
      "settleOutcome" => Self::SettleOutcome,
      "settleQuestion" => Self::SettleQuestion,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(
  OutcomeSubDeployerOperation,
  "an outcome sub-deployer operation name string"
);

/// A delegated outcome-deployer operation and its authorized addresses.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
pub struct OutcomeSubDeployerGrant {
  /// The delegated operation.
  #[view(get(name = operation_ref, type = &str, fn = OutcomeSubDeployerOperation::as_str, attrs(inline)))]
  operation: OutcomeSubDeployerOperation,
  /// The authorized executor addresses.
  #[view(get(by = ref), get(name = executors_ref, attrs(inline)))]
  executors: ImmutableSlice<Address>,
}

/// An outcome deployer and the operations it has delegated.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeDeployer {
  /// The deployer address.
  #[view(get(by = ref))]
  deployer: Address,
  /// The deployer's venue.
  #[view(get(name = venue_ref, type = &str, fn = VenueName::as_str, attrs(inline)))]
  venue: VenueName,
  /// The delegated operations.
  #[view(get(by = ref), get(name = sub_deployers_ref, attrs(inline)))]
  sub_deployers: ImmutableSlice<OutcomeSubDeployerGrant>,
}

/// Prediction market outcomes.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct OutcomeMeta {
  /// The outcomes of the prediction market.
  #[view(get(by = ref), get(name = outcomes_ref, attrs(inline)))]
  outcomes: ImmutableSlice<Outcome>,
  /// The questions of the prediction market.
  #[view(get(by = ref), get(name = questions_ref, attrs(inline)))]
  questions: ImmutableSlice<OutcomeQuestion>,
  /// The outcome deployers.
  #[view(get(by = ref), get(name = deployers_ref, attrs(inline)))]
  deployers: ImmutableSlice<OutcomeDeployer>,
  /// The root outcome fee scale.
  fee_scale: Decimal,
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
        <(OutcomeSubDeployerOperation, ImmutableSlice<Address>)>::deserialize(deserializer)?;
      Ok(Self {
        operation,
        executors,
      })
    }
  }

  impl Serialize for TemplateRole {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      use serde::ser::SerializeMap;

      match self {
        Self::StandaloneOutcome(role) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("standaloneOutcome", role)?;
          map.end()
        }
        Self::Question => serializer.serialize_str("question"),
        Self::QuestionOutcome(role) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("questionOutcome", role)?;
          map.end()
        }
        Self::Other(unknown) => serializer.serialize_str(unknown.name()),
      }
    }
  }

  impl<'de> Deserialize<'de> for TemplateRole {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      #[cfg(not(feature = "strict-serde"))]
      use crate::utils::serde::unknown_json::{unknown_from_buffered, unknown_from_map_entries};
      #[cfg(not(feature = "strict-serde"))]
      use tidecurl_utils::serde_ext::BufferedValue;

      #[cfg(feature = "strict-serde")]
      const KNOWN: &[&str] = &["standaloneOutcome", "question", "questionOutcome"];

      struct TemplateRoleVisitor;

      impl<'de> Visitor<'de> for TemplateRoleVisitor {
        type Value = TemplateRole;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("an outcome template role string or externally tagged object")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: de::Error,
        {
          match value {
            "question" => Ok(TemplateRole::Question),
            "standaloneOutcome" | "questionOutcome" => Err(de::Error::custom(format_args!(
              "template role `{value}` requires an object payload"
            ))),
            unknown => {
              #[cfg(feature = "strict-serde")]
              return Err(de::Error::unknown_variant(unknown, KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              Ok(TemplateRole::Other(unknown_from_buffered(
                Utf8Bytes::copy_from_str(unknown),
                &BufferedValue::Str(unknown.to_owned()),
              )))
            }
          }
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let Some(key) = map.next_key::<Utf8Bytes>()? else {
            return Err(de::Error::custom("empty template role object"));
          };
          let result = match key.as_str() {
            "standaloneOutcome" => {
              let role: StandaloneOutcomeRole = map.next_value()?;
              TemplateRole::StandaloneOutcome(role)
            }
            "questionOutcome" => {
              let role: QuestionOutcomeRole = map.next_value()?;
              TemplateRole::QuestionOutcome(role)
            }
            "question" => {
              return Err(de::Error::custom(
                "template role `question` must be encoded as a string",
              ));
            }
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(de::Error::unknown_variant(key.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              {
                let first_val: BufferedValue = map.next_value()?;
                let mut entries = vec![(BufferedValue::Str(key.as_str().to_owned()), first_val)];
                while let Some((k, v)) = map.next_entry::<Utf8Bytes, BufferedValue>()? {
                  entries.push((BufferedValue::Str(k.as_str().to_owned()), v));
                }
                return Ok(TemplateRole::Other(unknown_from_map_entries(key, entries)));
              }
            }
          };
          if map.next_key::<de::IgnoredAny>()?.is_some() {
            return Err(de::Error::custom(
              "expected a single-entry object for TemplateRole",
            ));
          }
          Ok(result)
        }
      }

      deserializer.deserialize_any(TemplateRoleVisitor)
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
      let (key, format) = <(Utf8Bytes, ValueFormat)>::deserialize(deserializer)?;
      Ok(Keyword { key, value: format })
    }
  }
};
