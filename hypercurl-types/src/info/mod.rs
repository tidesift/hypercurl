use core::str::FromStr;

use derive_more::{AsRef, Deref, From, Into, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{
  Decimal,
  error::{ParseDecimalError, ParseMarketIdentifierError},
};

macro_rules! numeric_str_impls {
  ($name:ident, $inner:ty) => {
    impl core::fmt::Display for $name {
      #[inline]
      fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.0.fmt(f)
      }
    }

    impl core::str::FromStr for $name {
      type Err = core::num::ParseIntError;

      #[inline]
      fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<$inner>().map(Self)
      }
    }
  };
}

macro_rules! numeric_value {
  ($name:ident, $inner:ty, $description:literal) => {
    #[doc = $description]
    #[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[derive(derive_more::From, derive_more::Into)]
    #[repr(transparent)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(feature = "serde", serde(transparent))]
    pub struct $name($inner);

    impl $name {
      /// Creates a value from its underlying integer.
      #[inline(always)]
      pub const fn new(value: $inner) -> Self {
        Self(value)
      }

      /// Returns the underlying integer.
      #[inline(always)]
      pub const fn value(&self) -> $inner {
        self.0
      }
    }

    numeric_str_impls!($name, $inner);
  };
}

macro_rules! string_newtype_impls {
  ($name:ident) => {
    impl core::fmt::Display for $name {
      #[inline]
      fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
      }
    }

    impl AsRef<str> for $name {
      #[inline(always)]
      fn as_ref(&self) -> &str {
        &self.0
      }
    }

    impl core::borrow::Borrow<str> for $name {
      #[inline(always)]
      fn borrow(&self) -> &str {
        &self.0
      }
    }

    impl From<&str> for $name {
      #[inline(always)]
      fn from(s: &str) -> Self {
        Self(smol_str::SmolStr::new(s))
      }
    }

    impl From<String> for $name {
      #[inline(always)]
      fn from(s: String) -> Self {
        Self(smol_str::SmolStr::from(s))
      }
    }

    impl core::str::FromStr for $name {
      type Err = core::convert::Infallible;

      #[inline(always)]
      fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(s))
      }
    }

    impl PartialEq<str> for $name {
      #[inline(always)]
      fn eq(&self, other: &str) -> bool {
        self.0 == other
      }
    }

    impl PartialEq<&str> for $name {
      #[inline(always)]
      fn eq(&self, other: &&str) -> bool {
        self.0 == *other
      }
    }

    impl PartialEq<$name> for str {
      #[inline(always)]
      fn eq(&self, other: &$name) -> bool {
        other.0 == self
      }
    }

    impl PartialEq<$name> for &str {
      #[inline(always)]
      fn eq(&self, other: &$name) -> bool {
        other.0 == *self
      }
    }
  };
}

macro_rules! string_value {
  ($name:ident, $description:literal) => {
    #[doc = $description]
    #[derive(
      Debug,
      Clone,
      PartialEq,
      Eq,
      PartialOrd,
      Ord,
      Hash,
      derive_more::From,
      derive_more::Into,
      derive_more::Deref,
    )]
    #[repr(transparent)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(feature = "serde", serde(transparent))]
    pub struct $name(smol_str::SmolStr);

    impl $name {
      /// Creates a value from its underlying `SmolStr`.
      #[inline(always)]
      pub const fn new(value: smol_str::SmolStr) -> Self {
        Self(value)
      }

      /// Returns the underlying string slice.
      #[inline(always)]
      pub fn as_str(&self) -> &str {
        &self.0
      }
    }

    string_newtype_impls!($name);
  };
}

macro_rules! try_from_str_impls {
  ($name:ident, $err:ty) => {
    impl TryFrom<&str> for $name {
      type Error = $err;

      #[inline(always)]
      fn try_from(s: &str) -> Result<Self, Self::Error> {
        Self::from_str_inner(s)
      }
    }

    impl TryFrom<smol_str::SmolStr> for $name {
      type Error = $err;

      #[inline(always)]
      fn try_from(s: smol_str::SmolStr) -> Result<Self, Self::Error> {
        Self::from_str_inner(s)
      }
    }

    impl TryFrom<String> for $name {
      type Error = $err;

      #[inline(always)]
      fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::from_str_inner(s)
      }
    }

    impl core::str::FromStr for $name {
      type Err = $err;

      #[inline(always)]
      fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_str_inner(s)
      }
    }
  };
}

macro_rules! closed_str_enum_impls {
  ($name:ident, $err:ty) => {
    try_from_str_impls!($name, $err);

    impl AsRef<str> for $name {
      #[inline(always)]
      fn as_ref(&self) -> &str {
        self.as_str()
      }
    }

    impl PartialEq<str> for $name {
      #[inline(always)]
      fn eq(&self, other: &str) -> bool {
        self.as_str() == other
      }
    }

    impl PartialEq<&str> for $name {
      #[inline(always)]
      fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
      }
    }

    impl PartialEq<$name> for str {
      #[inline(always)]
      fn eq(&self, other: &$name) -> bool {
        other.as_str() == self
      }
    }

    impl PartialEq<$name> for &str {
      #[inline(always)]
      fn eq(&self, other: &$name) -> bool {
        other.as_str() == *self
      }
    }
  };
}

macro_rules! open_str_enum_impls {
  ($name:ident, $expecting:literal) => {
    impl AsRef<str> for $name {
      #[inline(always)]
      fn as_ref(&self) -> &str {
        self.as_str()
      }
    }

    impl From<&str> for $name {
      #[inline(always)]
      fn from(s: &str) -> Self {
        Self::from_str_inner(s)
      }
    }

    impl From<smol_str::SmolStr> for $name {
      #[inline(always)]
      fn from(s: smol_str::SmolStr) -> Self {
        Self::from_str_inner(s)
      }
    }

    impl From<String> for $name {
      #[inline(always)]
      fn from(s: String) -> Self {
        Self::from_str_inner(s)
      }
    }

    impl core::str::FromStr for $name {
      type Err = core::convert::Infallible;

      #[inline(always)]
      fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self::from_str_inner(s))
      }
    }

    impl PartialEq<str> for $name {
      #[inline(always)]
      fn eq(&self, other: &str) -> bool {
        self.as_str() == other
      }
    }

    impl PartialEq<&str> for $name {
      #[inline(always)]
      fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
      }
    }

    impl PartialEq<$name> for str {
      #[inline(always)]
      fn eq(&self, other: &$name) -> bool {
        other.as_str() == self
      }
    }

    impl PartialEq<$name> for &str {
      #[inline(always)]
      fn eq(&self, other: &$name) -> bool {
        other.as_str() == *self
      }
    }

    #[cfg(feature = "serde")]
    const _: () = {
      use serde::{
        Deserialize, Deserializer, Serialize, Serializer,
        de::{Error, Visitor},
      };

      impl Serialize for $name {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
          S: Serializer,
        {
          serializer.serialize_str(self.as_str())
        }
      }

      impl<'de> Deserialize<'de> for $name {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
          D: Deserializer<'de>,
        {
          struct EnumVisitor;

          impl Visitor<'_> for EnumVisitor {
            type Value = $name;

            fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
              formatter.write_str($expecting)
            }

            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
              E: Error,
            {
              let parsed = $name::from_str_inner(value);
              #[cfg(feature = "strict-serde")]
              if parsed.is_other() {
                return Err(Error::custom(format_args!(
                  "unknown variant `{value}` for {}",
                  $expecting
                )));
              }
              Ok(parsed)
            }

            fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
            where
              E: Error,
            {
              let parsed = $name::from_str_inner(value);
              #[cfg(feature = "strict-serde")]
              if parsed.is_other() {
                return Err(Error::custom(format_args!(
                  "unknown variant `{}` for {}",
                  parsed.as_str(),
                  $expecting
                )));
              }
              Ok(parsed)
            }
          }

          deserializer.deserialize_str(EnumVisitor)
        }
      }
    };
  };
}

pub(crate) use open_str_enum_impls;

numeric_value!(
  SizeDecimals,
  u8,
  "The maximum number of decimal places allowed in an order quantity."
);

/// The data structures for the hyperliquid core API spot market info.
pub mod spot;

/// The data structures for the hyperliquid core API perpetuals market info.
pub mod perps;

/// The data structures for the hyperliquid core API prediction market info.
pub mod prediction;

/// Account, fee, permission, sub-account, and referral models.
mod account;

/// L2 order book snapshot models.
mod book;

/// Borrow/lend reserve and user state models.
mod borrow_lend;

/// Candlestick snapshot models.
mod candle;

/// Trade execution fill and TWAP slice fill models.
mod fill;

/// Generic timestamped user ledger updates.
mod ledger;

/// Open order, historical order, and order status models.
mod order;

/// The status of pair deploy auctions within the Hyperliquid Core API.
mod pair_deploy_auction_status;

/// Request payloads for the Hyperliquid Core `/info` endpoint.
mod req;

/// Staking delegation, history, summary, and reward models.
mod staking;

/// Inclusive millisecond time windows for time-ranged `/info` queries.
mod time_range;

/// Portfolio performance history and vault models.
mod vault;

pub use account::*;
pub use book::*;
pub use borrow_lend::*;
pub use candle::*;
pub use fill::*;
pub use ledger::*;
pub use order::*;
pub use req::{
  ALL_BORROW_LEND_RESERVE_STATES_REQUEST_BODY, ALL_MIDS_REQUEST_BODY, ALL_PERP_METAS_REQUEST_BODY,
  ActiveAssetDataRequest, CandleSnapshotRequest, ClearinghouseStateRequest,
  FrontendOpenOrdersRequest, FundingHistoryRequest, InfoRequest, L2BookRequest,
  META_AND_ASSET_CTXS_REQUEST_BODY, META_REQUEST_BODY, MaxBuilderFeeRequest,
  OUTCOME_META_REQUEST_BODY, OUTCOME_TEMPLATES_REQUEST_BODY, OpenOrdersRequest, OrderStatusRequest,
  PERP_CATEGORIES_REQUEST_BODY, PERP_CONCISE_ANNOTATIONS_REQUEST_BODY, PERP_DEXS_REQUEST_BODY,
  PERPS_AT_OPEN_INTEREST_CAP_REQUEST_BODY, PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
  PREDICTED_FUNDINGS_REQUEST_BODY, SPOT_META_AND_ASSET_CTXS_REQUEST_BODY, SPOT_META_REQUEST_BODY,
  SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY, UserFillsByTimeRequest, UserFillsRequest,
  UserFundingRequest, UserNonFundingLedgerUpdatesRequest, VaultDetailsRequest,
};
pub use staking::*;
pub use time_range::TimeRange;
pub use vault::*;

/// Represents a single spot token symbol on Hyperliquid (e.g., `"USDC"`, `"USDH"`, `"HYPE"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, Into, Deref, AsRef)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct TokenSymbol(SmolStr);

impl TokenSymbol {
  /// Constant for the primary USDC quote token.
  pub const USDC: Self = Self(SmolStr::new_inline("USDC"));

  /// Returns the token symbol as a string slice.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    &self.0
  }
}

string_newtype_impls!(TokenSymbol);

/// Multiplier for deployer fees in HIP-3 / HIP-4 markets (valid range: `0` to `10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into, Deref, AsRef)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct DeployerFeeScale(Decimal);

impl core::fmt::Display for DeployerFeeScale {
  #[inline]
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    self.0.fmt(f)
  }
}

impl FromStr for DeployerFeeScale {
  type Err = ParseDecimalError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    s.parse().map(Self)
  }
}

impl TryFrom<&str> for DeployerFeeScale {
  type Error = ParseDecimalError;

  #[inline]
  fn try_from(s: &str) -> Result<Self, Self::Error> {
    s.parse()
  }
}

impl TryFrom<SmolStr> for DeployerFeeScale {
  type Error = ParseDecimalError;

  #[inline]
  fn try_from(s: SmolStr) -> Result<Self, Self::Error> {
    s.as_str().parse()
  }
}

impl TryFrom<String> for DeployerFeeScale {
  type Error = ParseDecimalError;

  #[inline]
  fn try_from(s: String) -> Result<Self, Self::Error> {
    s.as_str().parse()
  }
}

impl DeployerFeeScale {
  /// Returns the underlying `Decimal` multiplier.
  #[inline(always)]
  pub const fn value(&self) -> Decimal {
    self.0
  }

  /// Checks whether the scale is within the protocol-allowed `[0, 10]` range.
  #[inline]
  pub fn is_valid(&self) -> bool {
    self.0 >= Decimal::ZERO && self.0 <= Decimal::TEN
  }
}

/// The mid price within the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MidPrice {
  name: MarketIdentifier,
  value: Decimal,
}

impl MidPrice {
  /// Returns the market identifier of the mid price.
  #[inline(always)]
  pub const fn name(&self) -> &MarketIdentifier {
    &self.name
  }

  /// Returns the mid price value.
  #[inline(always)]
  pub const fn value(&self) -> &Decimal {
    &self.value
  }
}

/// Collection of market mid prices returned by the `allMids` info endpoint.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, From, Into)]
#[repr(transparent)]
pub struct AllMids(Vec<MidPrice>);

impl AllMids {
  /// Returns the mid prices as a slice.
  #[inline(always)]
  pub fn as_slice(&self) -> &[MidPrice] {
    &self.0
  }

  /// Consumes the collection and returns the underlying `Vec<MidPrice>`.
  #[inline(always)]
  pub fn into_vec(self) -> Vec<MidPrice> {
    self.0
  }
}

impl core::ops::Deref for AllMids {
  type Target = [MidPrice];

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

impl AsRef<[MidPrice]> for AllMids {
  #[inline(always)]
  fn as_ref(&self) -> &[MidPrice] {
    &self.0
  }
}

impl IntoIterator for AllMids {
  type Item = MidPrice;
  type IntoIter = std::vec::IntoIter<MidPrice>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    self.0.into_iter()
  }
}

impl<'a> IntoIterator for &'a AllMids {
  type Item = &'a MidPrice;
  type IntoIter = core::slice::Iter<'a, MidPrice>;

  #[inline]
  fn into_iter(self) -> Self::IntoIter {
    self.0.iter()
  }
}

/// Unified market identifier across Spot, Perpetuals (Main & HIP-3), and HIP-4 Outcomes.
///
/// Directly usable as the key type in `allMids` responses (`HashMap<MarketIdentifier, Decimal>`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
pub enum MarketIdentifier {
  /// Spot trading pair (`"@107"` or `"PURR/USDC"`).
  Spot(spot::SpotPairIdentifier),
  /// Perpetual contract (`"BTC"` or `"xyz:AAPL"`).
  Perps(perps::PerpsMarketIdentifier),
  /// HIP-4 outcome side market (`"#459410"`).
  Outcome(prediction::OutcomeMarketIdentifier),
}

impl core::fmt::Display for MarketIdentifier {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    match self {
      Self::Spot(id) => id.fmt(f),
      Self::Perps(id) => id.fmt(f),
      Self::Outcome(id) => id.fmt(f),
    }
  }
}

impl MarketIdentifier {
  fn from_str_inner<S>(src: S) -> Result<Self, ParseMarketIdentifierError>
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref().as_bytes() {
      [] => Err(ParseMarketIdentifierError::Empty),
      b"PURR/USDC" | [b'@', ..] => spot::SpotPairIdentifier::from_str_inner(src)
        .map(Self::Spot)
        .map_err(Into::into),
      [b'#', ..] => prediction::OutcomeMarketIdentifier::from_str_inner(src)
        .map(Self::Outcome)
        .map_err(Into::into),
      _ => perps::PerpsMarketIdentifier::from_str_inner(src)
        .map(Self::Perps)
        .map_err(Into::into),
    }
  }
}

impl From<spot::SpotMarketIdentifier> for MarketIdentifier {
  #[inline(always)]
  fn from(id: spot::SpotMarketIdentifier) -> Self {
    match id {
      spot::SpotMarketIdentifier::Spot(v) => Self::Spot(v),
      spot::SpotMarketIdentifier::Outcome(v) => Self::Outcome(v),
    }
  }
}

impl TryFrom<MarketIdentifier> for spot::SpotMarketIdentifier {
  type Error = perps::PerpsMarketIdentifier;

  #[inline(always)]
  fn try_from(id: MarketIdentifier) -> Result<Self, Self::Error> {
    match id {
      MarketIdentifier::Spot(v) => Ok(Self::Spot(v)),
      MarketIdentifier::Outcome(v) => Ok(Self::Outcome(v)),
      MarketIdentifier::Perps(v) => Err(v),
    }
  }
}

impl From<MarketIdentifier> for SmolStr {
  #[inline(always)]
  fn from(id: MarketIdentifier) -> Self {
    match id {
      MarketIdentifier::Spot(v) => v.into(),
      MarketIdentifier::Perps(v) => v.into(),
      MarketIdentifier::Outcome(v) => v.into(),
    }
  }
}

try_from_str_impls!(MarketIdentifier, ParseMarketIdentifierError);

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{Error, Visitor},
  };

  impl Serialize for MarketIdentifier {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Spot(id) => id.serialize(serializer),
        Self::Perps(id) => id.serialize(serializer),
        Self::Outcome(id) => id.serialize(serializer),
      }
    }
  }

  impl<'de> Deserialize<'de> for MarketIdentifier {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct MarketIdentifierVisitor;

      impl Visitor<'_> for MarketIdentifierVisitor {
        type Value = MarketIdentifier;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a market identifier string")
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

      deserializer.deserialize_str(MarketIdentifierVisitor)
    }
  }
};

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer, ser::SerializeMap};

  impl Serialize for AllMids {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut state = serializer.serialize_map(Some(self.len()))?;
      for mid_price in &self.0 {
        state.serialize_entry(mid_price.name(), mid_price.value())?;
      }
      state.end()
    }
  }

  impl<'de> Deserialize<'de> for AllMids {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      use core::fmt;
      use serde::de::{MapAccess, Visitor};

      struct AllMidsVisitor;

      impl<'de> Visitor<'de> for AllMidsVisitor {
        type Value = AllMids;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a map of market identifiers to mid prices")
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
          M: MapAccess<'de>,
        {
          let max_initial = (1024 * 1024usize)
            .checked_div(core::mem::size_of::<MidPrice>())
            .unwrap_or(0);
          let capacity = map.size_hint().unwrap_or_default().min(max_initial);
          let mut mid_prices = Vec::with_capacity(capacity);
          while let Some((name, value)) = map.next_entry()? {
            mid_prices.push(MidPrice { name, value });
          }
          Ok(AllMids(mid_prices))
        }
      }

      deserializer.deserialize_map(AllMidsVisitor)
    }
  }
};
