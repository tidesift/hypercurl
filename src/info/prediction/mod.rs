use core::str::FromStr;

use derive_more::{From, Into};
use error::*;
use smol_str::SmolStr;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use outcome::*;

mod outcome;

/// The error types for prediction-related operations.
pub mod error;

/// The ID of a parent question grouping multiple outcomes.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct QuestionId(u64);

impl QuestionId {
  /// Creates a new ID of a question with the specified value.
  #[inline(always)]
  pub const fn new(value: u64) -> Self {
    Self(value)
  }

  /// Returns the value of the ID of a question.
  #[inline(always)]
  pub const fn id(&self) -> u64 {
    self.0
  }
}

/// Binary side of an outcome (`0` for Yes/Primary, `1` for No/Secondary).
///
/// This is used to distinguish between the two possible sides of a prediction outcome.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
#[non_exhaustive]
pub enum OutcomeSide {
  /// The "Yes" or primary side of the outcome.
  Yes = 0,
  /// The "No" or secondary side of the outcome.
  No = 1,
}

impl OutcomeSide {
  /// Creates an `OutcomeSide` from a raw `u8` value.
  /// Returns `None` if the value does not correspond to a valid side.
  #[inline(always)]
  pub const fn from_u8(val: u8) -> Option<Self> {
    match val {
      0 => Some(Self::Yes),
      1 => Some(Self::No),
      _ => None,
    }
  }

  /// Returns the raw `u8` value of the outcome side.
  #[inline(always)]
  pub const fn as_u8(self) -> u8 {
    self as u8
  }
}

impl TryFrom<u8> for OutcomeSide {
  type Error = UnknownOutcomeSideValue;

  fn try_from(value: u8) -> Result<Self, Self::Error> {
    OutcomeSide::from_u8(value).ok_or(UnknownOutcomeSideValue(value))
  }
}

/// The raw ID of an outcome in `outcomeMeta`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct OutcomeId(u64);

impl OutcomeId {
  /// Creates a new outcome ID with the specified value.
  #[inline(always)]
  pub const fn new(value: u64) -> Self {
    Self(value)
  }

  /// Returns the raw value of the outcome ID.
  #[inline(always)]
  pub const fn id(&self) -> u64 {
    self.0
  }

  /// Computes `encoding = 10 * outcome + side`.
  #[inline(always)]
  pub const fn encoding(&self, side: OutcomeSide) -> u64 {
    self.0 * 10 + (side.as_u8() as u64)
  }

  /// Computes the order `asset` ID (`100_000_000 + encoding`).
  #[inline(always)]
  pub const fn to_asset_id(&self, side: OutcomeSide) -> u64 {
    100_000_000 + self.encoding(side)
  }

  /// Returns the market identifier (`#<encoding>`) for orderbook/mids queries.
  #[inline(always)]
  pub const fn market_identifier(&self, side: OutcomeSide) -> OutcomeMarketIdentifier {
    OutcomeMarketIdentifier::new(*self, side)
  }

  /// Returns the spot balance token identifier (`+<encoding>`) for `spotClearinghouseState`.
  #[inline(always)]
  pub const fn token_identifier(&self, side: OutcomeSide) -> OutcomeTokenIdentifier {
    OutcomeTokenIdentifier::new(*self, side)
  }
}

fn parse_prefixed_outcome<S>(
  prefix: u8,
  src: S,
) -> Result<(OutcomeId, OutcomeSide), ParseOutcomeIdentifierError>
where
  S: AsRef<str> + Into<SmolStr>,
{
  let bytes = src.as_ref().as_bytes();
  if bytes.len() < 2 || bytes[0] != prefix {
    return Err(ParseOutcomeIdentifierError(src.into()));
  }
  let remaining = &bytes[1..];
  if remaining.len() > 1 && remaining[0] == b'0' {
    return Err(ParseOutcomeIdentifierError(src.into()));
  }
  let Ok(encoding) = atoi_simd::parse::<u64, false, false>(remaining) else {
    return Err(ParseOutcomeIdentifierError(src.into()));
  };
  let Some(side) = OutcomeSide::from_u8((encoding % 10) as u8) else {
    return Err(ParseOutcomeIdentifierError(src.into()));
  };
  Ok((OutcomeId::new(encoding / 10), side))
}

/// The market identifier of an outcome side (`#<encoding>`, e.g. `"#10"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutcomeMarketIdentifier {
  outcome: OutcomeId,
  side: OutcomeSide,
}

impl OutcomeMarketIdentifier {
  /// Creates a new outcome market identifier from an [`OutcomeId`] and [`OutcomeSide`].
  #[inline(always)]
  pub const fn new(outcome: OutcomeId, side: OutcomeSide) -> Self {
    Self { outcome, side }
  }

  /// Returns the underlying outcome ID.
  #[inline(always)]
  pub const fn outcome(&self) -> OutcomeId {
    self.outcome
  }

  /// Returns the underlying outcome side.
  #[inline(always)]
  pub const fn side(&self) -> OutcomeSide {
    self.side
  }

  /// Computes `encoding = 10 * outcome + side`.
  #[inline(always)]
  pub const fn encoding(&self) -> u64 {
    self.outcome.encoding(self.side)
  }

  /// Returns `(OutcomeId, OutcomeSide)`.
  #[inline(always)]
  pub const fn decode(&self) -> (OutcomeId, OutcomeSide) {
    (self.outcome, self.side)
  }

  #[inline(always)]
  const fn encoding_u128(&self) -> u128 {
    self.outcome.id() as u128 * 10 + self.side.as_u8() as u128
  }

  pub(crate) fn from_str_inner<S>(src: S) -> Result<Self, ParseOutcomeIdentifierError>
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    let (outcome, side) = parse_prefixed_outcome(b'#', src)?;
    Ok(Self { outcome, side })
  }
}

impl core::fmt::Display for OutcomeMarketIdentifier {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    let mut buf = itoa::Buffer::new();
    f.write_str("#")?;
    f.write_str(buf.format(self.encoding_u128()))
  }
}

impl From<OutcomeMarketIdentifier> for SmolStr {
  #[inline]
  fn from(id: OutcomeMarketIdentifier) -> Self {
    smol_str::format_smolstr!("#{}", id.encoding_u128())
  }
}

impl TryFrom<SmolStr> for OutcomeMarketIdentifier {
  type Error = ParseOutcomeIdentifierError;

  #[inline(always)]
  fn try_from(s: SmolStr) -> Result<Self, Self::Error> {
    Self::from_str_inner(s)
  }
}

impl FromStr for OutcomeMarketIdentifier {
  type Err = ParseOutcomeIdentifierError;

  #[inline(always)]
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    Self::from_str_inner(s)
  }
}

/// The wallet balance token identifier of an outcome side (`+<encoding>`, e.g. `"+10"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OutcomeTokenIdentifier {
  outcome: OutcomeId,
  side: OutcomeSide,
}

impl OutcomeTokenIdentifier {
  /// Creates a new outcome token identifier from an [`OutcomeId`] and [`OutcomeSide`].
  #[inline(always)]
  pub const fn new(outcome: OutcomeId, side: OutcomeSide) -> Self {
    Self { outcome, side }
  }

  /// Returns the underlying outcome ID.
  #[inline(always)]
  pub const fn outcome(&self) -> OutcomeId {
    self.outcome
  }

  /// Returns the underlying outcome side.
  #[inline(always)]
  pub const fn side(&self) -> OutcomeSide {
    self.side
  }

  /// Computes `encoding = 10 * outcome + side`.
  #[inline(always)]
  pub const fn encoding(&self) -> u64 {
    self.outcome.encoding(self.side)
  }

  /// Returns `(OutcomeId, OutcomeSide)`.
  #[inline(always)]
  pub const fn decode(&self) -> (OutcomeId, OutcomeSide) {
    (self.outcome, self.side)
  }

  #[inline(always)]
  const fn encoding_u128(&self) -> u128 {
    self.outcome.id() as u128 * 10 + self.side.as_u8() as u128
  }

  pub(crate) fn from_str_inner<S>(src: S) -> Result<Self, ParseOutcomeIdentifierError>
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    let (outcome, side) = parse_prefixed_outcome(b'+', src)?;
    Ok(Self { outcome, side })
  }
}

impl core::fmt::Display for OutcomeTokenIdentifier {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    let mut buf = itoa::Buffer::new();
    f.write_str("+")?;
    f.write_str(buf.format(self.encoding_u128()))
  }
}

impl From<OutcomeTokenIdentifier> for SmolStr {
  #[inline]
  fn from(id: OutcomeTokenIdentifier) -> Self {
    smol_str::format_smolstr!("+{}", id.encoding_u128())
  }
}

impl TryFrom<SmolStr> for OutcomeTokenIdentifier {
  type Error = ParseOutcomeIdentifierError;

  #[inline(always)]
  fn try_from(s: SmolStr) -> Result<Self, Self::Error> {
    Self::from_str_inner(s)
  }
}

impl FromStr for OutcomeTokenIdentifier {
  type Err = ParseOutcomeIdentifierError;

  #[inline(always)]
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    Self::from_str_inner(s)
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{Error, Visitor},
  };

  impl Serialize for OutcomeMarketIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut buf = [0u8; 40];
      let s = crate::utils::serde::format_prefixed_u128(b'#', self.encoding_u128(), &mut buf);
      serializer.serialize_str(s)
    }
  }

  impl<'de> Deserialize<'de> for OutcomeMarketIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct OutcomeMarketIdentifierVisitor;

      impl Visitor<'_> for OutcomeMarketIdentifierVisitor {
        type Value = OutcomeMarketIdentifier;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("an outcome market identifier string (\"#<encoding>\")")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: Error,
        {
          value.parse().map_err(Error::custom)
        }

        fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
        where
          E: Error,
        {
          Self::Value::try_from(SmolStr::from(v)).map_err(Error::custom)
        }
      }

      deserializer.deserialize_str(OutcomeMarketIdentifierVisitor)
    }
  }

  impl Serialize for OutcomeTokenIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut buf = [0u8; 40];
      let s = crate::utils::serde::format_prefixed_u128(b'+', self.encoding_u128(), &mut buf);
      serializer.serialize_str(s)
    }
  }

  impl<'de> Deserialize<'de> for OutcomeTokenIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct OutcomeTokenIdentifierVisitor;

      impl Visitor<'_> for OutcomeTokenIdentifierVisitor {
        type Value = OutcomeTokenIdentifier;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("an outcome token identifier string (\"+<encoding>\")")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: Error,
        {
          value.parse().map_err(Error::custom)
        }

        fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
        where
          E: Error,
        {
          Self::Value::try_from(SmolStr::from(v)).map_err(Error::custom)
        }
      }

      deserializer.deserialize_str(OutcomeTokenIdentifierVisitor)
    }
  }
};

numeric_value!(
  OutcomeSideTokenId,
  u64,
  "The numeric token ID reported for an outcome side."
);
