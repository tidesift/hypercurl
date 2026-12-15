use alloy_primitives::Address;
use derive_more::{AsRef, Deref, From, Into};
use packvec::format_utf8bytes;
use vitrina::View;

use crate::{
  Decimal, IntoUtf8Bytes, Utf8Bytes,
  error::{ParseDecimalError, ParseSpotMarketIdentifierError, ParseSpotPairIdentifierError},
  info::prediction::OutcomeMarketIdentifier,
};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use meta::*;
pub use state::*;
pub use token::*;

mod meta;

mod state;
mod token;

pub use super::pair_deploy_auction_status::PairDeployAuctionStatus;
use super::{SizeDecimals, TokenSymbol};

/// The official default endpoint for the Hyperliquid Core info API.
pub const DEFAULT_ENDPOINT: &str = "https://api.hyperliquid.xyz/info";

/// The numeric index used to reference a spot token in balances and pairs.
///
/// This is distinct from the 16-byte [`TokenInfo::token_id`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct TokenIndex(
  /// The value of the index of a spot token.
  #[view(rename = value)]
  u64,
);

numeric_str_impls!(TokenIndex, u64);

/// The raw index of a spot pair in the spot universe.
///
/// The [asset ID used for orders] is derived from this index and is a different value.
///
/// [asset ID used for orders]: https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/asset-ids
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct SpotPairIndex(
  /// The value of the index of a spot trading pair.
  #[view(rename = value, get(rename = index))]
  u64,
);

impl SpotPairIndex {
  /// The `PURR/USDC` pair index.
  pub const PURR_USDC: Self = Self(0);

  /// Returns the identifier of the spot pair corresponding to this index.
  #[inline(always)]
  pub const fn name(&self) -> SpotPairIdentifier {
    SpotPairIdentifier::from_index(*self)
  }
}

numeric_str_impls!(SpotPairIndex, u64);

impl From<SpotPairIndex> for SpotPairIdentifier {
  #[inline(always)]
  fn from(index: SpotPairIndex) -> Self {
    Self::from_index(index)
  }
}

impl From<SpotPairIdentifier> for SpotPairIndex {
  #[inline(always)]
  fn from(id: SpotPairIdentifier) -> Self {
    id.0
  }
}

/// The identifier of a spot pair within the Hyperliquid Core API
/// (`"PURR/USDC"` for index `0`, or `"@<index>"` for index `> 0`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(new(name = from_index, const, attrs(inline)), get(const, attrs(inline)))]
#[repr(transparent)]
pub struct SpotPairIdentifier(
  /// The index of the spot trading pair corresponding to this identifier.
  #[view(rename = index, get(rename = id))]
  SpotPairIndex,
);

impl core::fmt::Display for SpotPairIdentifier {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    let idx = self.0.index();
    if idx == 0 {
      f.write_str("PURR/USDC")
    } else {
      let mut buf = itoa::Buffer::new();
      f.write_str("@")?;
      f.write_str(buf.format(idx))
    }
  }
}

impl From<SpotPairIdentifier> for Utf8Bytes {
  #[inline]
  fn from(id: SpotPairIdentifier) -> Self {
    let idx = id.0.index();
    if idx == 0 {
      Utf8Bytes::from_static("PURR/USDC")
    } else {
      format_utf8bytes!("@{idx}")
    }
  }
}

try_from_str_impls!(SpotPairIdentifier, ParseSpotPairIdentifierError);

impl SpotPairIdentifier {
  /// The spot pair identifier for the `PURR/USDC` trading pair.
  pub const PURR_USDC: Self = Self(SpotPairIndex::PURR_USDC);

  pub(crate) fn from_str_inner<S>(src: S) -> Result<Self, ParseSpotPairIdentifierError>
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref().as_bytes() {
      b"PURR/USDC" => Ok(Self::PURR_USDC),
      [b'@', remaining @ ..] if !remaining.is_empty() && remaining[0] != b'0' => {
        match atoi_simd::parse::<u64, false, false>(remaining) {
          Ok(idx) => Ok(Self(SpotPairIndex::new(idx))),
          Err(_) => Err(ParseSpotPairIdentifierError(src.into_utf8_bytes())),
        }
      }
      _ => Err(ParseSpotPairIdentifierError(src.into_utf8_bytes())),
    }
  }
}

/// Market identifier appearing in `spotMetaAndAssetCtxs` asset contexts.
///
/// Covers standard spot pairs (`"PURR/USDC"`, `"@<index>"`) and HIP-4
/// prediction outcome markets (`"#<encoding>"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum SpotMarketIdentifier {
  /// Spot trading pair (`"PURR/USDC"` or `"@<index>"`).
  Spot(SpotPairIdentifier),
  /// HIP-4 outcome side market (`"#<encoding>"`).
  Outcome(OutcomeMarketIdentifier),
}

impl core::fmt::Display for SpotMarketIdentifier {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    match self {
      Self::Spot(id) => id.fmt(f),
      Self::Outcome(id) => id.fmt(f),
    }
  }
}

impl From<SpotMarketIdentifier> for Utf8Bytes {
  #[inline]
  fn from(id: SpotMarketIdentifier) -> Self {
    match id {
      SpotMarketIdentifier::Spot(v) => v.into(),
      SpotMarketIdentifier::Outcome(v) => v.into(),
    }
  }
}

try_from_str_impls!(SpotMarketIdentifier, ParseSpotMarketIdentifierError);

impl SpotMarketIdentifier {
  pub(crate) fn from_str_inner<S>(src: S) -> Result<Self, ParseSpotMarketIdentifierError>
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref().as_bytes() {
      [] => Err(ParseSpotMarketIdentifierError::Empty),
      b"PURR/USDC" | [b'@', ..] => SpotPairIdentifier::from_str_inner(src)
        .map(Self::Spot)
        .map_err(Into::into),
      [b'#', ..] => OutcomeMarketIdentifier::from_str_inner(src)
        .map(Self::Outcome)
        .map_err(Into::into),
      _ => Err(ParseSpotMarketIdentifierError::Invalid(
        src.into_utf8_bytes(),
      )),
    }
  }
}

numeric_value!(
  WeiDecimals,
  u8,
  "The number of decimal places `n` where one whole HyperCore token equals `10^n` smallest units."
);
numeric_value!(
  EvmExtraWeiDecimals,
  i8,
  "The signed difference in decimal places between a token's EVM and HyperCore representations."
);

/// Share of spot trading fees retained by a HIP-1 token deployer (valid range: `0` to `1`).
#[derive(
  Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into, Deref, AsRef, View,
)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct DeployerTradingFeeShare(
  /// The underlying `Decimal` share.
  #[view(get(rename = value, by = copy))]
  Decimal,
);

impl core::fmt::Display for DeployerTradingFeeShare {
  #[inline]
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    self.0.fmt(f)
  }
}

impl core::str::FromStr for DeployerTradingFeeShare {
  type Err = ParseDecimalError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    s.parse().map(Self)
  }
}

impl TryFrom<&str> for DeployerTradingFeeShare {
  type Error = ParseDecimalError;

  #[inline]
  fn try_from(s: &str) -> Result<Self, Self::Error> {
    s.parse()
  }
}

impl TryFrom<Utf8Bytes> for DeployerTradingFeeShare {
  type Error = ParseDecimalError;

  #[inline]
  fn try_from(s: Utf8Bytes) -> Result<Self, Self::Error> {
    s.as_str().parse()
  }
}

impl TryFrom<String> for DeployerTradingFeeShare {
  type Error = ParseDecimalError;

  #[inline]
  fn try_from(s: String) -> Result<Self, Self::Error> {
    s.as_str().parse()
  }
}

impl DeployerTradingFeeShare {
  /// Checks whether the fee share is within the protocol-allowed `[0, 1]` range.
  #[inline]
  pub fn is_valid(&self) -> bool {
    self.0 >= Decimal::ZERO && self.0 <= Decimal::ONE
  }
}

/// The metadata for a token in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenSpecification {
  /// The symbol of the token.
  #[view(get(name = name_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  name: TokenSymbol,
  /// The maximum number of decimal places allowed in an order quantity.
  sz_decimals: SizeDecimals,
  /// The number of wei decimals for the token.
  wei_decimals: WeiDecimals,
}

/// User genesis balances for the token.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct UserBalance {
  /// The address of the user.
  #[view(get(by = ref))]
  address: Address,
  /// The balance of the user.
  balance: Decimal,
}

/// Token genesis balances for the token.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct TokenBalance {
  /// The token identifier.
  token: TokenIndex,
  /// The balance of the token.
  balance: Decimal,
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{Error, Visitor},
  };

  impl Serialize for UserBalance {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      (&self.address, self.balance()).serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for UserBalance {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let (address, balance) = <(Address, Decimal)>::deserialize(deserializer)?;
      Ok(UserBalance { address, balance })
    }
  }

  impl Serialize for TokenBalance {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      (&self.token, self.balance()).serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for TokenBalance {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let (token, balance) = <(TokenIndex, Decimal)>::deserialize(deserializer)?;
      Ok(TokenBalance { token, balance })
    }
  }

  impl Serialize for SpotPairIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let idx = self.0.index();
      if idx == 0 {
        serializer.serialize_str("PURR/USDC")
      } else {
        let mut buf = [0u8; 40];
        let s = crate::utils::serde::format_prefixed_u128(b'@', u128::from(idx), &mut buf);
        serializer.serialize_str(s)
      }
    }
  }

  impl<'de> Deserialize<'de> for SpotPairIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct SpotPairIdentifierVisitor;

      impl Visitor<'_> for SpotPairIdentifierVisitor {
        type Value = SpotPairIdentifier;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a spot pair identifier string (\"PURR/USDC\" or \"@<index>\")")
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
          Self::Value::try_from(v).map_err(Error::custom)
        }
      }

      deserializer.deserialize_str(SpotPairIdentifierVisitor)
    }
  }

  impl Serialize for SpotMarketIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Spot(id) => id.serialize(serializer),
        Self::Outcome(id) => id.serialize(serializer),
      }
    }
  }

  impl<'de> Deserialize<'de> for SpotMarketIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct SpotMarketIdentifierVisitor;

      impl Visitor<'_> for SpotMarketIdentifierVisitor {
        type Value = SpotMarketIdentifier;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str(
            "a spot market identifier string (\"PURR/USDC\", \"@<index>\", or \"#<encoding>\")",
          )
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
          Self::Value::try_from(v).map_err(Error::custom)
        }
      }

      deserializer.deserialize_str(SpotMarketIdentifierVisitor)
    }
  }
};
