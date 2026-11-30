use alloy_primitives::{Address, B128};
use derive_more::{IsVariant, TryUnwrap, Unwrap};

use crate::{
  http::{
    ALL_MIDS_REQUEST_BODY, ALL_PERP_METAS_REQUEST_BODY, META_AND_ASSET_CTXS_REQUEST_BODY,
    META_REQUEST_BODY, OUTCOME_META_REQUEST_BODY, OUTCOME_TEMPLATES_REQUEST_BODY,
    PERP_CATEGORIES_REQUEST_BODY, PERP_CONCISE_ANNOTATIONS_REQUEST_BODY, PERP_DEXS_REQUEST_BODY,
    PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY, SPOT_META_AND_ASSET_CTXS_REQUEST_BODY,
    SPOT_META_REQUEST_BODY, SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
  },
  info::prediction::OutcomeId,
};

/// Request payload for the Hyperliquid Core `/info` endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum InfoRequest<'a> {
  /// Retrieves perpetuals metadata (`"meta"`), optionally scoped to a HIP-3 DEX name.
  Meta(Option<&'a str>),
  /// Retrieves perpetuals metadata across the native DEX and all HIP-3 DEXs (`"allPerpMetas"`).
  AllPerpMetas,
  /// Retrieves perpetuals metadata and asset contexts (`"metaAndAssetCtxs"`), optionally scoped to a HIP-3 DEX name.
  MetaAndAssetCtxs(Option<&'a str>),
  /// Retrieves all perpetual DEXs (`"perpDexs"`).
  PerpDexs,
  /// Retrieves the status of a perpetual DEX (`"perpDexStatus"`).
  PerpDexStatus(&'a str),
  /// Retrieves open interest and transfer limits for a builder-deployed perpetual DEX (`"perpDexLimits"`).
  PerpDexLimits(&'a str),
  /// Retrieves detailed annotation metadata for a perpetual coin (`"perpAnnotation"`).
  PerpAnnotation(&'a str),
  /// Retrieves category labels for all annotated perpetual coins (`"perpCategories"`).
  PerpCategories,
  /// Retrieves concise annotation metadata for all annotated perpetual coins (`"perpConciseAnnotations"`).
  PerpConciseAnnotations,
  /// Retrieves spot metadata (`"spotMeta"`).
  SpotMeta,
  /// Retrieves spot metadata and asset contexts (`"spotMetaAndAssetCtxs"`).
  SpotMetaAndAssetCtxs,
  /// Retrieves spot pair deploy auction status (`"spotPairDeployAuctionStatus"`).
  SpotPairDeployAuctionStatus,
  /// Retrieves perpetual deploy auction status (`"perpDeployAuctionStatus"`).
  PerpDeployAuctionStatus,
  /// Retrieves spot deploy state for a user address (`"spotDeployState"`).
  SpotDeployState(Address),
  /// Retrieves spot clearinghouse state for a user address (`"spotClearinghouseState"`).
  SpotClearinghouseState(Address),
  /// Retrieves settled outcome details for an outcome ID (`"settledOutcome"`).
  SettledOutcome(OutcomeId),
  /// Retrieves outcome deployer limits for a venue (`"outcomeDeployerLimits"`).
  OutcomeDeployerLimits(&'a str),
  /// Retrieves spot token details for a 16-byte token ID (`"tokenDetails"`).
  TokenDetails(B128),
  /// Retrieves all outcome templates (`"outcomeTemplates"`).
  OutcomeTemplates,
  /// Retrieves outcome metadata (`"outcomeMeta"`).
  OutcomeMeta,
  /// Checks whether a user address is VIP (`"isVip"`).
  IsVip(Address),
  /// Retrieves mid prices for all coins (`"allMids"`), optionally scoped to a DEX name.
  AllMids(Option<&'a str>),
}

impl InfoRequest<'_> {
  /// Returns the wire `"type"` discriminator for this info request.
  #[inline]
  pub const fn request_type(&self) -> &'static str {
    match self {
      Self::Meta(_) => "meta",
      Self::AllPerpMetas => "allPerpMetas",
      Self::MetaAndAssetCtxs(_) => "metaAndAssetCtxs",
      Self::PerpDexs => "perpDexs",
      Self::SpotMeta => "spotMeta",
      Self::SpotMetaAndAssetCtxs => "spotMetaAndAssetCtxs",
      Self::SpotPairDeployAuctionStatus => "spotPairDeployAuctionStatus",
      Self::PerpDeployAuctionStatus => "perpDeployAuctionStatus",
      Self::SpotDeployState(_) => "spotDeployState",
      Self::SpotClearinghouseState(_) => "spotClearinghouseState",
      Self::SettledOutcome(_) => "settledOutcome",
      Self::OutcomeDeployerLimits(_) => "outcomeDeployerLimits",
      Self::TokenDetails(_) => "tokenDetails",
      Self::OutcomeTemplates => "outcomeTemplates",
      Self::OutcomeMeta => "outcomeMeta",
      Self::IsVip(_) => "isVip",
      Self::PerpDexStatus(_) => "perpDexStatus",
      Self::PerpDexLimits(_) => "perpDexLimits",
      Self::PerpAnnotation(_) => "perpAnnotation",
      Self::PerpCategories => "perpCategories",
      Self::PerpConciseAnnotations => "perpConciseAnnotations",
      Self::AllMids(_) => "allMids",
    }
  }

  /// Returns a pre-encoded static JSON body when this request carries no dynamic parameters.
  #[inline]
  pub const fn as_static_json(&self) -> Option<&'static str> {
    match self {
      Self::Meta(None) => Some(META_REQUEST_BODY),
      Self::AllPerpMetas => Some(ALL_PERP_METAS_REQUEST_BODY),
      Self::MetaAndAssetCtxs(None) => Some(META_AND_ASSET_CTXS_REQUEST_BODY),
      Self::PerpDexs => Some(PERP_DEXS_REQUEST_BODY),
      Self::PerpCategories => Some(PERP_CATEGORIES_REQUEST_BODY),
      Self::PerpConciseAnnotations => Some(PERP_CONCISE_ANNOTATIONS_REQUEST_BODY),
      Self::SpotMeta => Some(SPOT_META_REQUEST_BODY),
      Self::SpotMetaAndAssetCtxs => Some(SPOT_META_AND_ASSET_CTXS_REQUEST_BODY),
      Self::SpotPairDeployAuctionStatus => Some(SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY),
      Self::PerpDeployAuctionStatus => Some(PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY),
      Self::OutcomeTemplates => Some(OUTCOME_TEMPLATES_REQUEST_BODY),
      Self::OutcomeMeta => Some(OUTCOME_META_REQUEST_BODY),
      Self::AllMids(None) => Some(ALL_MIDS_REQUEST_BODY),
      _ => None,
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Serialize, Serializer, ser::SerializeStruct};

  use super::InfoRequest;

  impl Serialize for InfoRequest<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Meta(Some(dex)) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "meta")?;
          state.serialize_field("dex", dex)?;
          state.end()
        }
        Self::MetaAndAssetCtxs(Some(dex)) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "metaAndAssetCtxs")?;
          state.serialize_field("dex", dex)?;
          state.end()
        }
        Self::SpotDeployState(user) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "spotDeployState")?;
          state.serialize_field("user", user)?;
          state.end()
        }
        Self::SpotClearinghouseState(user) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "spotClearinghouseState")?;
          state.serialize_field("user", user)?;
          state.end()
        }
        Self::SettledOutcome(outcome) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "settledOutcome")?;
          state.serialize_field("outcome", outcome)?;
          state.end()
        }
        Self::OutcomeDeployerLimits(venue) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "outcomeDeployerLimits")?;
          state.serialize_field("venue", venue)?;
          state.end()
        }
        Self::TokenDetails(token_id) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "tokenDetails")?;
          state.serialize_field("tokenId", token_id)?;
          state.end()
        }
        Self::IsVip(user) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "isVip")?;
          state.serialize_field("user", user)?;
          state.end()
        }
        Self::AllMids(Some(dex)) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "allMids")?;
          state.serialize_field("dex", dex)?;
          state.end()
        }
        Self::PerpDexStatus(dex) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "perpDexStatus")?;
          state.serialize_field("dex", dex)?;
          state.end()
        }
        Self::PerpDexLimits(dex) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "perpDexLimits")?;
          state.serialize_field("dex", dex)?;
          state.end()
        }
        Self::PerpAnnotation(coin) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "perpAnnotation")?;
          state.serialize_field("coin", coin)?;
          state.end()
        }
        Self::Meta(None)
        | Self::AllPerpMetas
        | Self::MetaAndAssetCtxs(None)
        | Self::PerpDexs
        | Self::PerpCategories
        | Self::PerpConciseAnnotations
        | Self::SpotMeta
        | Self::SpotMetaAndAssetCtxs
        | Self::SpotPairDeployAuctionStatus
        | Self::PerpDeployAuctionStatus
        | Self::OutcomeTemplates
        | Self::OutcomeMeta
        | Self::AllMids(None) => {
          let mut state = serializer.serialize_struct("InfoRequest", 1)?;
          state.serialize_field("type", self.request_type())?;
          state.end()
        }
      }
    }
  }
};
