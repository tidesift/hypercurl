use alloy_primitives::{Address, B128};
use smol_str::SmolStr;

#[cfg(feature = "serde")]
use crate::utils::serde::arc_array;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use triomphe::Arc;

use crate::{
  Decimal,
  info::{
    SizeDecimals, TokenSymbol,
    spot::{
      DeployerTradingFeeShare, EvmExtraWeiDecimals, SpotMarketIdentifier, SpotPairIdentifier,
      SpotPairIndex, TokenIndex, TokenSpecification, WeiDecimals,
    },
  },
  utils::TakeArc,
};

/// The metadata for a spot trading pair in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PairMeta {
  tokens: [TokenIndex; 2],
  name: SpotPairIdentifier,
  index: SpotPairIndex,
  is_canonical: bool,
}

impl PairMeta {
  /// Returns the tokens associated with the spot pair.
  #[inline(always)]
  pub const fn tokens(&self) -> &[TokenIndex; 2] {
    &self.tokens
  }

  /// Returns the name of the spot pair.
  #[inline(always)]
  pub const fn name(&self) -> &SpotPairIdentifier {
    &self.name
  }

  /// Returns the index of the spot pair.
  #[inline(always)]
  pub const fn index(&self) -> SpotPairIndex {
    self.index
  }

  /// Returns whether the spot pair is canonical.
  #[inline(always)]
  pub const fn is_canonical(&self) -> bool {
    self.is_canonical
  }
}

/// Evm contract information.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EvmContract {
  address: Address,
  #[cfg_attr(feature = "serde", serde(rename = "evm_extra_wei_decimals"))]
  extra_wei_decimals: EvmExtraWeiDecimals,
}

impl EvmContract {
  /// Returns the address of the EVM contract.
  #[inline(always)]
  pub const fn address(&self) -> Address {
    self.address
  }

  /// Returns the extra wei decimals of the EVM contract.
  #[inline(always)]
  pub const fn extra_wei_decimals(&self) -> EvmExtraWeiDecimals {
    self.extra_wei_decimals
  }
}

/// The token information for a spot.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenInfo {
  #[cfg_attr(feature = "serde", serde(flatten))]
  meta: TokenSpecification,
  index: TokenIndex,
  token_id: B128,
  is_canonical: bool,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  evm_contract: Option<EvmContract>,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  full_name: Option<SmolStr>,
  deployer_trading_fee_share: DeployerTradingFeeShare,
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

  /// Returns the index of the token.
  #[inline(always)]
  pub const fn index(&self) -> TokenIndex {
    self.index
  }

  /// Returns the token ID.
  #[inline(always)]
  pub const fn token_id(&self) -> B128 {
    self.token_id
  }

  /// Returns whether the token is canonical.
  #[inline(always)]
  pub const fn is_canonical(&self) -> bool {
    self.is_canonical
  }

  /// Returns the EVM contract associated with the token, if any.
  #[inline(always)]
  pub const fn evm_contract(&self) -> Option<&EvmContract> {
    self.evm_contract.as_ref()
  }

  /// Returns the full name of the token, if any.
  #[inline(always)]
  pub const fn full_name(&self) -> Option<&SmolStr> {
    self.full_name.as_ref()
  }

  /// Returns the deployer trading fee share associated with the token.
  #[inline(always)]
  pub const fn deployer_trading_fee_share(&self) -> &DeployerTradingFeeShare {
    &self.deployer_trading_fee_share
  }

  /// Returns the deployer label associated with the token, if any.
  #[inline(always)]
  pub const fn deployer_label(&self) -> Option<&SmolStr> {
    self.deployer_label.as_ref()
  }
}

/// The metadata associated with a spot.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Meta {
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  universe: Arc<[PairMeta]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  tokens: Arc<[TokenInfo]>,
}

impl From<Meta> for Arc<[TokenInfo]> {
  #[inline(always)]
  fn from(spot_meta: Meta) -> Self {
    spot_meta.tokens
  }
}

impl From<Meta> for Arc<[PairMeta]> {
  #[inline(always)]
  fn from(spot_meta: Meta) -> Self {
    spot_meta.universe
  }
}

impl From<Meta> for (Arc<[PairMeta]>, Arc<[TokenInfo]>) {
  #[inline(always)]
  fn from(spot_meta: Meta) -> Self {
    (spot_meta.universe, spot_meta.tokens)
  }
}

impl Meta {
  /// Returns the universe of spot pair metadata.
  #[inline(always)]
  pub fn universe_ref(&self) -> &[PairMeta] {
    self.universe.as_ref()
  }

  /// Returns the universe of spot pair metadata as an `Arc` slice.
  #[inline(always)]
  pub const fn universe(&self) -> &Arc<[PairMeta]> {
    &self.universe
  }

  /// Returns the spot's base asset metadata.
  #[inline(always)]
  pub const fn tokens(&self) -> &Arc<[TokenInfo]> {
    &self.tokens
  }

  /// Returns the spot's base asset metadata as a slice.
  #[inline(always)]
  pub fn tokens_ref(&self) -> &[TokenInfo] {
    self.tokens.as_ref()
  }

  /// Takes the spot's base asset metadata, leaving an empty vector in its place.
  #[inline(always)]
  pub fn take_tokens(&mut self) -> Arc<[TokenInfo]> {
    self.tokens.take_arc()
  }

  /// Takes the universe of spot pair metadata, leaving an empty vector in its place.
  #[inline(always)]
  pub fn take_universe(&mut self) -> Arc<[PairMeta]> {
    self.universe.take_arc()
  }

  /// Consumes the `Meta` instance and returns the spot's base asset metadata.
  #[inline(always)]
  pub fn into_tokens(self) -> Arc<[TokenInfo]> {
    self.into()
  }

  /// Consumes the `Meta` instance and returns the universe of spot pair metadata.
  #[inline(always)]
  pub fn into_universe(self) -> Arc<[PairMeta]> {
    self.into()
  }

  /// Consumes the `Meta` instance and returns both the universe and the spot's base asset metadata.
  #[inline(always)]
  pub fn into_parts(self) -> (Arc<[PairMeta]>, Arc<[TokenInfo]>) {
    self.into()
  }
}

/// The asset context for a spot asset.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AssetContext {
  prev_day_px: Decimal,
  day_ntl_vlm: Decimal,
  mark_px: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mid_px: Option<Decimal>,
  circulating_supply: Decimal,
  coin: SpotMarketIdentifier,
  total_supply: Decimal,
  day_base_vlm: Decimal,
}

impl AssetContext {
  /// Returns the day notional volume.
  #[inline(always)]
  pub const fn day_ntl_vlm(&self) -> &Decimal {
    &self.day_ntl_vlm
  }

  /// Returns the mark price.
  #[inline(always)]
  pub const fn mark_px(&self) -> &Decimal {
    &self.mark_px
  }

  /// Returns the mid price, if available.
  #[inline(always)]
  pub const fn mid_px(&self) -> Option<&Decimal> {
    self.mid_px.as_ref()
  }

  /// Returns the previous day's price.
  #[inline(always)]
  pub const fn prev_day_px(&self) -> &Decimal {
    &self.prev_day_px
  }

  /// Returns the circulating supply.
  #[inline(always)]
  pub const fn circulating_supply(&self) -> &Decimal {
    &self.circulating_supply
  }

  /// Returns the spot or outcome market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &SpotMarketIdentifier {
    &self.coin
  }

  /// Returns the total supply.
  #[inline(always)]
  pub const fn total_supply(&self) -> &Decimal {
    &self.total_supply
  }

  /// Returns the day base volume.
  #[inline(always)]
  pub const fn day_base_vlm(&self) -> &Decimal {
    &self.day_base_vlm
  }
}

/// Represents the metadata and asset contexts for spot markets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaAndAssetContexts {
  /// Represents spot metadata.
  meta: Meta,
  /// Represents spot asset contexts.
  contexts: Arc<[AssetContext]>,
}

impl From<MetaAndAssetContexts> for Meta {
  #[inline(always)]
  fn from(value: MetaAndAssetContexts) -> Self {
    value.meta
  }
}

impl From<MetaAndAssetContexts> for Arc<[AssetContext]> {
  #[inline(always)]
  fn from(value: MetaAndAssetContexts) -> Self {
    value.contexts
  }
}

impl From<MetaAndAssetContexts> for (Meta, Arc<[AssetContext]>) {
  #[inline(always)]
  fn from(value: MetaAndAssetContexts) -> Self {
    (value.meta, value.contexts)
  }
}

impl MetaAndAssetContexts {
  /// Returns a reference to the meta field.
  #[inline(always)]
  pub const fn meta(&self) -> &Meta {
    &self.meta
  }

  /// Returns a mutable reference to the meta field.
  #[inline(always)]
  pub fn meta_mut(&mut self) -> &mut Meta {
    &mut self.meta
  }

  /// Returns a reference to the contexts field.
  #[inline(always)]
  pub fn contexts_ref(&self) -> &[AssetContext] {
    self.contexts.as_ref()
  }

  /// Returns a reference to the contexts field.
  #[inline(always)]
  pub const fn contexts(&self) -> &Arc<[AssetContext]> {
    &self.contexts
  }

  /// Takes the asset contexts out of the `MetaAndAssetContexts` instance, leaving an empty vector in its place.
  #[inline(always)]
  pub fn take_contexts(&mut self) -> Arc<[AssetContext]> {
    self.contexts.take_arc()
  }

  /// Consumes the `MetaAndAssetContexts` instance and returns the contained `Meta`.
  #[inline(always)]
  pub fn into_meta(self) -> Meta {
    self.into()
  }

  /// Consumes the `MetaAndAssetContexts` instance and returns the contained asset contexts.
  #[inline(always)]
  pub fn into_contexts(self) -> Arc<[AssetContext]> {
    self.into()
  }

  /// Consumes the `MetaAndAssetContexts` instance and returns both the contained `Meta` and asset contexts.
  #[inline(always)]
  pub fn into_parts(self) -> (Meta, Arc<[AssetContext]>) {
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
      <(Meta, Vec<AssetContext>)>::deserialize(deserializer).map(|(meta, contexts)| Self {
        meta,
        contexts: contexts.into(),
      })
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
