use alloy_primitives::Address;
use derive_more::{From, Into};
use smol_str::SmolStr;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

pub use meta::*;
pub use outcome::*;
pub use state::*;
pub use token::*;

mod meta;
mod outcome;
mod state;
mod token;

use super::SizeDecimals;
pub use super::pair_deploy_auction_status::PairDeployAuctionStatus;

/// The official default endpoint for the Hyperliquid Core info API.
pub const DEFAULT_ENDPOINT: &str = "https://api.hyperliquid.xyz/info";

/// The numeric index used to reference a spot token in balances and pairs.
///
/// This is distinct from the 16-byte [`TokenInfo::token_id`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct TokenIndex(u64);

impl TokenIndex {
  /// Creates a new index of a spot token with the specified value.
  #[inline(always)]
  pub const fn new(value: u64) -> Self {
    Self(value)
  }

  /// Returns the value of the index of a spot token.
  #[inline(always)]
  pub const fn value(&self) -> u64 {
    self.0
  }
}

/// The raw index of a spot pair in the spot universe.
///
/// The [asset ID used for orders] is derived from this index and is a different value.
///
/// [asset ID used for orders]: https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/asset-ids
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct SpotPairIndex(u64);

impl SpotPairIndex {
  /// Creates a new index of a spot trading pair with the specified value.
  #[inline(always)]
  pub const fn new(value: u64) -> Self {
    Self(value)
  }

  /// Returns the value of the index of a spot trading pair.
  #[inline(always)]
  pub const fn value(&self) -> u64 {
    self.0
  }
}

/// The ID of an outcome contract, distinct from its parent [`QuestionId`].
///
/// See [asset IDs] for how outcome IDs identify tradable sides.
///
/// [asset IDs]: https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/asset-ids
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct OutcomeId(u32);

impl OutcomeId {
  /// Creates a new ID of an outcome with the specified value.
  #[inline(always)]
  pub const fn new(value: u32) -> Self {
    Self(value)
  }

  /// Returns the value of the ID of an outcome.
  #[inline(always)]
  pub const fn value(&self) -> u32 {
    self.0
  }
}

/// Identifies the parent question shared by related outcome contracts.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct QuestionId(u32);

impl QuestionId {
  /// Creates a new ID of an outcome question with the specified value.
  #[inline(always)]
  pub const fn new(value: u32) -> Self {
    Self(value)
  }

  /// Returns the value of the ID of an outcome question.
  #[inline(always)]
  pub const fn value(&self) -> u32 {
    self.0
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
numeric_value!(
  OutcomeSideTokenId,
  u64,
  "The numeric token ID reported for an outcome side."
);

/// The metadata for a token in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenSpecification {
  name: SmolStr,
  sz_decimals: SizeDecimals,
  wei_decimals: WeiDecimals,
}

impl TokenSpecification {
  /// Returns the name of the token.
  #[inline(always)]
  pub const fn name(&self) -> &SmolStr {
    &self.name
  }

  /// Returns the maximum number of decimal places allowed in an order quantity.
  #[inline(always)]
  pub const fn sz_decimals(&self) -> SizeDecimals {
    self.sz_decimals
  }

  /// Returns the number of wei decimals for the token.
  #[inline(always)]
  pub const fn wei_decimals(&self) -> WeiDecimals {
    self.wei_decimals
  }
}

/// User genesis balances for the token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserBalance {
  address: Address,
  balance: SmolStr,
}

impl UserBalance {
  /// Returns the address of the user.
  #[inline(always)]
  pub const fn address(&self) -> &Address {
    &self.address
  }

  /// Returns the balance of the user.
  #[inline(always)]
  pub const fn balance(&self) -> &SmolStr {
    &self.balance
  }
}

/// User genesis balances for the token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenBalance {
  token: TokenIndex,
  balance: SmolStr,
}

impl TokenBalance {
  /// Returns the token identifier.
  #[inline(always)]
  pub const fn token(&self) -> TokenIndex {
    self.token
  }

  /// Returns the balance of the token.
  #[inline(always)]
  pub const fn balance(&self) -> &SmolStr {
    &self.balance
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer};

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
      let (address, balance) = <(Address, SmolStr)>::deserialize(deserializer)?;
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
      let (token, balance) = <(TokenIndex, SmolStr)>::deserialize(deserializer)?;
      Ok(TokenBalance { token, balance })
    }
  }
};
