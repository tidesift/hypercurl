use derive_more::{From, Into};
use smol_str::SmolStr;
use vitrina::View;

use crate::error::{ParseOutcomeIdentifierError, UnknownOutcomeSideValue};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use outcome::*;

mod outcome;

/// The ID of a parent question grouping multiple outcomes.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct QuestionId(
  /// The value of the ID of a question.
  #[view(rename = value, get(rename = id))]
  u64,
);

numeric_str_impls!(QuestionId, u64);

/// Binary side of an outcome (`0` for Yes/Primary, `1` for No/Secondary).
///
/// This is used to distinguish between the two possible sides of a prediction outcome.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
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

impl From<OutcomeSide> for u8 {
  #[inline(always)]
  fn from(side: OutcomeSide) -> Self {
    side.as_u8()
  }
}

impl TryFrom<u8> for OutcomeSide {
  type Error = UnknownOutcomeSideValue;

  fn try_from(value: u8) -> Result<Self, Self::Error> {
    OutcomeSide::from_u8(value).ok_or(UnknownOutcomeSideValue(value))
  }
}

/// The raw ID of an outcome in `outcomeMeta`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct OutcomeId(
  /// The raw value of the outcome ID.
  #[view(rename = value, get(rename = id))]
  u64,
);

impl OutcomeId {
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

numeric_str_impls!(OutcomeId, u64);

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
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct OutcomeMarketIdentifier {
  /// The underlying outcome ID.
  outcome: OutcomeId,
  /// The underlying outcome side.
  side: OutcomeSide,
}

impl OutcomeMarketIdentifier {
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

try_from_str_impls!(OutcomeMarketIdentifier, ParseOutcomeIdentifierError);

/// The wallet balance token identifier of an outcome side (`+<encoding>`, e.g. `"+10"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct OutcomeTokenIdentifier {
  /// The underlying outcome ID.
  outcome: OutcomeId,
  /// The underlying outcome side.
  side: OutcomeSide,
}

impl OutcomeTokenIdentifier {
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

try_from_str_impls!(OutcomeTokenIdentifier, ParseOutcomeIdentifierError);

/// Wallet balance identifier for a HIP-4 outcome position in `spotClearinghouseState`.
///
/// - `+<encoding>` ([`Self::Active`]): an active outcome side position, where
///   `encoding = 10 * outcome + side`.
/// - `o<outcome>` ([`Self::Settled`]): a settled outcome position keyed by [`OutcomeId`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum OutcomeBalanceIdentifier {
  /// Active outcome side balance (`+<encoding>`).
  Active(OutcomeTokenIdentifier),
  /// Settled outcome balance (`o<outcome>`).
  Settled(OutcomeId),
}

impl OutcomeBalanceIdentifier {
  /// Returns the underlying outcome ID for either an active or settled balance.
  #[inline(always)]
  pub const fn outcome(&self) -> OutcomeId {
    match self {
      Self::Active(token) => token.outcome(),
      Self::Settled(outcome) => *outcome,
    }
  }

  /// Returns the outcome side if this balance is active, or `None` if settled.
  #[inline(always)]
  pub const fn side(&self) -> Option<OutcomeSide> {
    match self {
      Self::Active(token) => Some(token.side()),
      Self::Settled(_) => None,
    }
  }

  pub(crate) fn from_str_inner<S>(src: S) -> Result<Self, ParseOutcomeIdentifierError>
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref().as_bytes() {
      [b'+', ..] => OutcomeTokenIdentifier::from_str_inner(src).map(Self::Active),
      [b'o', remaining @ ..]
        if !remaining.is_empty() && !(remaining.len() > 1 && remaining[0] == b'0') =>
      {
        match atoi_simd::parse::<u64, false, false>(remaining) {
          Ok(id) => Ok(Self::Settled(OutcomeId::new(id))),
          Err(_) => Err(ParseOutcomeIdentifierError(src.into())),
        }
      }
      _ => Err(ParseOutcomeIdentifierError(src.into())),
    }
  }
}

impl core::fmt::Display for OutcomeBalanceIdentifier {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    match self {
      Self::Active(id) => id.fmt(f),
      Self::Settled(id) => {
        let mut buf = itoa::Buffer::new();
        f.write_str("o")?;
        f.write_str(buf.format(id.id()))
      }
    }
  }
}

impl From<OutcomeBalanceIdentifier> for SmolStr {
  #[inline]
  fn from(id: OutcomeBalanceIdentifier) -> Self {
    match id {
      OutcomeBalanceIdentifier::Active(token) => token.into(),
      OutcomeBalanceIdentifier::Settled(outcome) => smol_str::format_smolstr!("o{}", outcome.id()),
    }
  }
}

try_from_str_impls!(OutcomeBalanceIdentifier, ParseOutcomeIdentifierError);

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

  impl Serialize for OutcomeBalanceIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Active(id) => id.serialize(serializer),
        Self::Settled(id) => {
          let mut buf = [0u8; 40];
          let s = crate::utils::serde::format_prefixed_u128(b'o', u128::from(id.id()), &mut buf);
          serializer.serialize_str(s)
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for OutcomeBalanceIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct OutcomeBalanceIdentifierVisitor;

      impl Visitor<'_> for OutcomeBalanceIdentifierVisitor {
        type Value = OutcomeBalanceIdentifier;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("an outcome balance identifier string (\"+<encoding>\" or \"o<id>\")")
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

      deserializer.deserialize_str(OutcomeBalanceIdentifierVisitor)
    }
  }
};

numeric_value!(
  OutcomeSideTokenId,
  u64,
  "The numeric token ID reported for an outcome side."
);

string_value!(
  VenueName,
  "The short venue identifier of a HIP-4 outcome deployer (e.g., `\"out\"`, `\"skew\"`)."
);

string_value!(
  TemplateId,
  "The identifier of a HIP-4 outcome template (e.g., `\"binaryPrice\"`, `\"awardWinner\"`)."
);
