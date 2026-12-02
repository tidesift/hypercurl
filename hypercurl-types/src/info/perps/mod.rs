numeric_value!(
  MaxLeverage,
  u8,
  "The maximum leverage reported for a perpetual asset or margin tier."
);

numeric_value!(
  Leverage,
  u32,
  "The leverage multiplier configured for a perpetual position."
);

impl From<MaxLeverage> for Leverage {
  #[inline(always)]
  fn from(max_leverage: MaxLeverage) -> Self {
    Self::new(u32::from(max_leverage.value()))
  }
}

string_value!(
  DexName,
  "The short identifier of a builder-deployed HIP-3 perpetual DEX (e.g., `\"xyz\"`, `\"flx\"`)."
);

use derive_more::{AsRef, Deref, From, Into};
use smol_str::SmolStr;

use crate::error::ParsePerpsMarketIdentifierError;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use active_asset_data::*;
pub use annotation::*;
pub use dex_limits::*;
pub use dex_status::*;
pub use dexs::*;
pub use funding::*;
pub use meta::*;
pub use state::*;
pub use sub_deployer::*;

mod active_asset_data;
mod annotation;
mod dex_limits;
mod dex_status;
mod dexs;
mod funding;
mod meta;
mod state;
mod sub_deployer;

pub use super::pair_deploy_auction_status::PairDeployAuctionStatus;

/// The index of a perpetual DEX within `allPerpMetas` (`0` for the native mainnet DEX,
/// `1..` for builder-deployed HIP-3 DEXs matching `perpDexs[1..]`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PerpDexIndex(u64);

impl PerpDexIndex {
  /// Index of the native mainnet perpetual DEX (`0`).
  pub const MAINNET: Self = Self(0);

  /// Creates a new perpetual DEX index.
  #[inline(always)]
  pub const fn new(value: u64) -> Self {
    Self(value)
  }

  /// Returns the raw perpetual DEX index.
  #[inline(always)]
  pub const fn index(&self) -> u64 {
    self.0
  }

  /// Returns `true` if this index refers to the native mainnet perpetual DEX (`0`).
  #[inline(always)]
  pub const fn is_mainnet(&self) -> bool {
    self.0 == 0
  }

  /// Returns `true` if this index refers to a builder-deployed HIP-3 perpetual DEX (`> 0`).
  #[inline(always)]
  pub const fn is_hip3(&self) -> bool {
    self.0 > 0
  }
}

numeric_str_impls!(PerpDexIndex, u64);

/// The raw index of a perpetual market within its DEX's `meta` universe.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct PerpsMarketIndex(u64);

impl PerpsMarketIndex {
  /// Creates a new perpetual market index.
  #[inline(always)]
  pub const fn new(value: u64) -> Self {
    Self(value)
  }

  /// Returns the raw index within the DEX's meta universe.
  #[inline(always)]
  pub const fn index(&self) -> u64 {
    self.0
  }

  /// Calculates the order `asset` ID for the native mainnet DEX ([`PerpDexIndex::MAINNET`])
  /// or a builder-deployed HIP-3 DEX (`perp_dex_index.is_hip3()`).
  #[inline(always)]
  pub const fn to_asset_id(&self, perp_dex_index: PerpDexIndex) -> u64 {
    if perp_dex_index.is_mainnet() {
      self.0
    } else {
      100_000 + perp_dex_index.index() * 10_000 + self.0
    }
  }
}

numeric_str_impls!(PerpsMarketIndex, u64);

/// The identifier of a perpetual market in the Hyperliquid Core API
/// (e.g., `"BTC"` for mainnet or `"xyz:AAPL"` for HIP-3 DEXs).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Into, AsRef, Deref)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(try_from = "SmolStr", into = "SmolStr"))]
pub struct PerpsMarketIdentifier(SmolStr);

impl core::fmt::Display for PerpsMarketIdentifier {
  #[inline]
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.write_str(&self.0)
  }
}

impl AsRef<str> for PerpsMarketIdentifier {
  #[inline(always)]
  fn as_ref(&self) -> &str {
    &self.0
  }
}

impl core::borrow::Borrow<str> for PerpsMarketIdentifier {
  #[inline(always)]
  fn borrow(&self) -> &str {
    &self.0
  }
}

impl PartialEq<str> for PerpsMarketIdentifier {
  #[inline(always)]
  fn eq(&self, other: &str) -> bool {
    self.0 == other
  }
}

impl PartialEq<&str> for PerpsMarketIdentifier {
  #[inline(always)]
  fn eq(&self, other: &&str) -> bool {
    self.0 == *other
  }
}

impl PartialEq<PerpsMarketIdentifier> for str {
  #[inline(always)]
  fn eq(&self, other: &PerpsMarketIdentifier) -> bool {
    other.0 == self
  }
}

impl PartialEq<PerpsMarketIdentifier> for &str {
  #[inline(always)]
  fn eq(&self, other: &PerpsMarketIdentifier) -> bool {
    other.0 == *self
  }
}

impl PerpsMarketIdentifier {
  /// Returns the underlying string slice.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    &self.0
  }

  /// Returns `true` if this market belongs to a builder-deployed HIP-3 DEX.
  #[inline(always)]
  pub fn is_hip3(&self) -> bool {
    self.0.contains(':')
  }

  /// Splits the identifier into `(Some(dex), coin)` for HIP-3 markets,
  /// or `(None, coin)` for mainnet markets.
  #[inline]
  pub fn split_dex(&self) -> (Option<&str>, &str) {
    match self.0.split_once(':') {
      Some((dex, coin)) => (Some(dex), coin),
      None => (None, self.0.as_str()),
    }
  }

  pub(crate) fn from_str_inner<S>(src: S) -> Result<Self, ParsePerpsMarketIdentifierError>
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    let s = src.as_ref();

    let bytes = s.as_bytes();
    if bytes.is_empty() || matches!(bytes[0], b'@' | b'#' | b'+') {
      return Err(ParsePerpsMarketIdentifierError(src.into()));
    }
    match s.split_once(':') {
      Some((dex, coin)) => {
        if dex.is_empty() || coin.is_empty() || dex.as_bytes().contains(&b'/') {
          return Err(ParsePerpsMarketIdentifierError(src.into()));
        }
      }
      None => {
        if bytes.contains(&b'/') {
          return Err(ParsePerpsMarketIdentifierError(src.into()));
        }
      }
    }
    Ok(Self(src.into()))
  }
}

try_from_str_impls!(PerpsMarketIdentifier, ParsePerpsMarketIdentifierError);
