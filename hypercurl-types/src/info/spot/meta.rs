use alloy_primitives::{Address, B128};
use smol_str::SmolStr;
use vitrina::View;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{
  Decimal, ImmutableSlice,
  info::{
    SizeDecimals, TokenSymbol,
    spot::{
      DeployerTradingFeeShare, EvmExtraWeiDecimals, SpotMarketIdentifier, SpotPairIdentifier,
      SpotPairIndex, TokenIndex, TokenSpecification, WeiDecimals,
    },
  },
};

/// The metadata for a spot trading pair in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PairMeta {
  /// The tokens associated with the spot pair.
  #[view(get(by = ref))]
  tokens: [TokenIndex; 2],
  /// The name of the spot pair.
  name: SpotPairIdentifier,
  /// The index of the spot pair.
  index: SpotPairIndex,
  /// Whether the spot pair is canonical.
  is_canonical: bool,
}

/// Evm contract information.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EvmContract {
  /// The address of the EVM contract.
  #[view(get(by = copy))]
  address: Address,
  /// The extra wei decimals of the EVM contract.
  #[cfg_attr(feature = "serde", serde(rename = "evm_extra_wei_decimals"))]
  extra_wei_decimals: EvmExtraWeiDecimals,
}

/// The token information for a spot.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenInfo {
  #[view(skip)]
  #[cfg_attr(feature = "serde", serde(flatten))]
  meta: TokenSpecification,
  /// The index of the token.
  index: TokenIndex,
  /// The token ID.
  #[view(get(by = copy))]
  token_id: B128,
  /// Whether the token is canonical.
  is_canonical: bool,
  /// The EVM contract associated with the token, if any.
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  evm_contract: Option<EvmContract>,
  /// The full name of the token, if any.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  full_name: Option<SmolStr>,
  /// The deployer trading fee share associated with the token.
  deployer_trading_fee_share: DeployerTradingFeeShare,
  /// The deployer label associated with the token, if any.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  deployer_label: Option<SmolStr>,
}

impl TokenInfo {
  /// Returns the symbol of the token.
  #[inline(always)]
  pub const fn name(&self) -> &TokenSymbol {
    self.meta.name()
  }

  /// Returns the symbol of the token as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    self.meta.name_ref()
  }

  /// Returns the size decimals of the token.
  #[inline(always)]
  pub const fn sz_decimals(&self) -> SizeDecimals {
    self.meta.sz_decimals()
  }

  /// Returns the wei decimals of the token.
  #[inline(always)]
  pub const fn wei_decimals(&self) -> WeiDecimals {
    self.meta.wei_decimals()
  }
}

/// The metadata associated with a spot.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)), take(attrs(inline)), into(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Meta {
  /// The universe of spot pair metadata.
  #[view(get(by = ref), get(name = universe_ref, attrs(inline)))]
  universe: ImmutableSlice<PairMeta>,
  /// The spot's base asset metadata.
  #[view(get(by = ref), get(name = tokens_ref, attrs(inline)))]
  tokens: ImmutableSlice<TokenInfo>,
}

impl From<Meta> for ImmutableSlice<TokenInfo> {
  #[inline(always)]
  fn from(spot_meta: Meta) -> Self {
    spot_meta.tokens
  }
}

impl From<Meta> for ImmutableSlice<PairMeta> {
  #[inline(always)]
  fn from(spot_meta: Meta) -> Self {
    spot_meta.universe
  }
}

impl From<Meta> for (ImmutableSlice<PairMeta>, ImmutableSlice<TokenInfo>) {
  #[inline(always)]
  fn from(spot_meta: Meta) -> Self {
    (spot_meta.universe, spot_meta.tokens)
  }
}

impl Meta {
  /// Consumes the `Meta` instance and returns both the universe and the spot's base asset metadata.
  #[inline(always)]
  pub fn into_parts(self) -> (ImmutableSlice<PairMeta>, ImmutableSlice<TokenInfo>) {
    self.into()
  }
}

/// The asset context for a spot asset.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AssetContext {
  /// The previous day's price.
  prev_day_px: Decimal,
  /// The day notional volume.
  day_ntl_vlm: Decimal,
  /// The mark price.
  mark_px: Decimal,
  /// The mid price, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mid_px: Option<Decimal>,
  /// The circulating supply.
  circulating_supply: Decimal,
  /// The spot or outcome market identifier.
  coin: SpotMarketIdentifier,
  /// The total supply.
  total_supply: Decimal,
  /// The day base volume.
  day_base_vlm: Decimal,
}

/// Represents the metadata and asset contexts for spot markets.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)), into(attrs(inline)))]
pub struct MetaAndAssetContexts {
  /// Represents spot metadata.
  #[view(mut(attrs(inline)))]
  meta: Meta,
  /// Represents spot asset contexts.
  #[view(
    get(by = ref),
    get(name = contexts_ref, attrs(inline)),
    take(attrs(inline))
  )]
  contexts: ImmutableSlice<AssetContext>,
}

impl From<MetaAndAssetContexts> for Meta {
  #[inline(always)]
  fn from(value: MetaAndAssetContexts) -> Self {
    value.meta
  }
}

impl From<MetaAndAssetContexts> for ImmutableSlice<AssetContext> {
  #[inline(always)]
  fn from(value: MetaAndAssetContexts) -> Self {
    value.contexts
  }
}

impl From<MetaAndAssetContexts> for (Meta, ImmutableSlice<AssetContext>) {
  #[inline(always)]
  fn from(value: MetaAndAssetContexts) -> Self {
    (value.meta, value.contexts)
  }
}

impl MetaAndAssetContexts {
  /// Consumes the `MetaAndAssetContexts` instance and returns both the contained `Meta` and asset contexts.
  #[inline(always)]
  pub fn into_parts(self) -> (Meta, ImmutableSlice<AssetContext>) {
    self.into()
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer};

  impl<'de> Deserialize<'de> for MetaAndAssetContexts {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      <(Meta, ImmutableSlice<AssetContext>)>::deserialize(deserializer)
        .map(|(meta, contexts)| Self { meta, contexts })
    }
  }

  impl Serialize for MetaAndAssetContexts {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      (&self.meta, self.contexts_ref()).serialize(serializer)
    }
  }
};
