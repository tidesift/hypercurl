use alloy_primitives::{Address, B128};
use derive_more::{IsVariant, TryUnwrap, Unwrap};

use crate::info::{TimeRange, prediction::OutcomeId};

/// The body of the spot metadata request.
pub const SPOT_META_REQUEST_BODY: &str = r#"{"type":"spotMeta"}"#;
/// The body of the spot meta and asset contexts request.
pub const SPOT_META_AND_ASSET_CTXS_REQUEST_BODY: &str = r#"{"type":"spotMetaAndAssetCtxs"}"#;
/// The body of the meta request.
pub const META_REQUEST_BODY: &str = r#"{"type":"meta"}"#;
/// The body of the all perpetual metas request.
pub const ALL_PERP_METAS_REQUEST_BODY: &str = r#"{"type":"allPerpMetas"}"#;
/// The body of the meta and asset contexts request.
pub const META_AND_ASSET_CTXS_REQUEST_BODY: &str = r#"{"type":"metaAndAssetCtxs"}"#;
/// The body of the perpetual DEXs request.
pub const PERP_DEXS_REQUEST_BODY: &str = r#"{"type":"perpDexs"}"#;
/// The body of the perpetual categories request.
pub const PERP_CATEGORIES_REQUEST_BODY: &str = r#"{"type":"perpCategories"}"#;
/// The body of the perpetual concise annotations request.
pub const PERP_CONCISE_ANNOTATIONS_REQUEST_BODY: &str = r#"{"type":"perpConciseAnnotations"}"#;
/// The body of the predicted fundings request.
pub const PREDICTED_FUNDINGS_REQUEST_BODY: &str = r#"{"type":"predictedFundings"}"#;
/// The body of the perpetuals at open interest cap request (default DEX).
pub const PERPS_AT_OPEN_INTEREST_CAP_REQUEST_BODY: &str = r#"{"type":"perpsAtOpenInterestCap"}"#;
/// The body of the spot pair deploy auction status request.
pub const SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY: &str =
  r#"{"type":"spotPairDeployAuctionStatus"}"#;
/// The body of the perps pair deploy auction status request.
pub const PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY: &str =
  r#"{"type":"perpDeployAuctionStatus"}"#;
/// The body of the outcome templates request.
pub const OUTCOME_TEMPLATES_REQUEST_BODY: &str = r#"{"type":"outcomeTemplates"}"#;
/// The body of the outcome meta request.
pub const OUTCOME_META_REQUEST_BODY: &str = r#"{"type":"outcomeMeta"}"#;
/// The body of the all mids request (default DEX).
pub const ALL_MIDS_REQUEST_BODY: &str = r#"{"type":"allMids"}"#;

/// Parameters for the `clearinghouseState` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct ClearinghouseStateRequest<'a> {
  user: Address,
  dex: Option<&'a str>,
}

impl<'a> ClearinghouseStateRequest<'a> {
  /// Creates a new `clearinghouseState` request for `user` on the native perpetual DEX.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self { user, dex: None }
  }

  /// Creates a new `clearinghouseState` request for `user` scoped to a HIP-3 DEX name.
  #[inline(always)]
  pub const fn with_dex(user: Address, dex: &'a str) -> Self {
    Self {
      user,
      dex: Some(dex),
    }
  }

  /// Creates a new `clearinghouseState` request with an optional HIP-3 DEX name.
  #[inline(always)]
  pub const fn from_parts(user: Address, dex: Option<&'a str>) -> Self {
    Self { user, dex }
  }

  /// Returns the requested user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the optional HIP-3 DEX name.
  #[inline(always)]
  pub const fn dex(&self) -> Option<&'a str> {
    self.dex
  }
}

/// Parameters for the `fundingHistory` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct FundingHistoryRequest<'a> {
  coin: &'a str,
  range: TimeRange,
}

impl<'a> FundingHistoryRequest<'a> {
  /// Creates a new `fundingHistory` request for `coin` over `range`.
  #[inline(always)]
  pub fn new(coin: &'a str, range: impl Into<TimeRange>) -> Self {
    Self {
      coin,
      range: range.into(),
    }
  }

  /// Creates a new `fundingHistory` request from a `const`-compatible [`TimeRange`].
  #[inline(always)]
  pub const fn from_range(coin: &'a str, range: TimeRange) -> Self {
    Self { coin, range }
  }

  /// Returns the requested perpetual market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &'a str {
    self.coin
  }

  /// Returns the requested time window.
  #[inline(always)]
  pub const fn range(&self) -> TimeRange {
    self.range
  }
}

/// Parameters for the `userFunding` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct UserFundingRequest {
  user: Address,
  range: TimeRange,
}

impl UserFundingRequest {
  /// Creates a new `userFunding` request for `user` over `range`.
  #[inline(always)]
  pub fn new(user: Address, range: impl Into<TimeRange>) -> Self {
    Self {
      user,
      range: range.into(),
    }
  }

  /// Creates a new `userFunding` request from a `const`-compatible [`TimeRange`].
  #[inline(always)]
  pub const fn from_range(user: Address, range: TimeRange) -> Self {
    Self { user, range }
  }

  /// Returns the requested user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the requested time window.
  #[inline(always)]
  pub const fn range(&self) -> TimeRange {
    self.range
  }
}

/// Parameters for the `userNonFundingLedgerUpdates` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct UserNonFundingLedgerUpdatesRequest {
  user: Address,
  range: TimeRange,
}

impl UserNonFundingLedgerUpdatesRequest {
  /// Creates a new `userNonFundingLedgerUpdates` request for `user` over `range`.
  #[inline(always)]
  pub fn new(user: Address, range: impl Into<TimeRange>) -> Self {
    Self {
      user,
      range: range.into(),
    }
  }

  /// Creates a new `userNonFundingLedgerUpdates` request from a `const`-compatible [`TimeRange`].
  #[inline(always)]
  pub const fn from_range(user: Address, range: TimeRange) -> Self {
    Self { user, range }
  }

  /// Returns the requested user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the requested time window.
  #[inline(always)]
  pub const fn range(&self) -> TimeRange {
    self.range
  }
}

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
  /// Retrieves historical funding rates for a perpetual coin (`"fundingHistory"`).
  FundingHistory(FundingHistoryRequest<'a>),
  /// Retrieves predicted funding rates across venues (`"predictedFundings"`).
  PredictedFundings,
  /// Retrieves a user's historical perpetual funding payments (`"userFunding"`).
  UserFunding(UserFundingRequest),
  /// Retrieves a user's non-funding ledger updates (`"userNonFundingLedgerUpdates"`).
  UserNonFundingLedgerUpdates(UserNonFundingLedgerUpdatesRequest),
  /// Retrieves perpetual coins currently at their open interest caps (`"perpsAtOpenInterestCap"`),
  /// optionally scoped to a HIP-3 DEX name.
  PerpsAtOpenInterestCap(Option<&'a str>),
  /// Retrieves a user's perpetual clearinghouse account state (`"clearinghouseState"`).
  ClearinghouseState(ClearinghouseStateRequest<'a>),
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
      Self::FundingHistory(_) => "fundingHistory",
      Self::PredictedFundings => "predictedFundings",
      Self::UserFunding(_) => "userFunding",
      Self::UserNonFundingLedgerUpdates(_) => "userNonFundingLedgerUpdates",
      Self::PerpsAtOpenInterestCap(_) => "perpsAtOpenInterestCap",
      Self::ClearinghouseState(_) => "clearinghouseState",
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
      Self::PredictedFundings => Some(PREDICTED_FUNDINGS_REQUEST_BODY),
      Self::PerpsAtOpenInterestCap(None) => Some(PERPS_AT_OPEN_INTEREST_CAP_REQUEST_BODY),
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
        Self::FundingHistory(req) => {
          let field_count = 3 + usize::from(req.range().end_time().is_some());
          let mut state = serializer.serialize_struct("InfoRequest", field_count)?;
          state.serialize_field("type", "fundingHistory")?;
          state.serialize_field("coin", req.coin())?;
          state.serialize_field("startTime", &req.range().start_time().as_millisecond())?;
          if let Some(end_time) = req.range().end_time() {
            state.serialize_field("endTime", &end_time.as_millisecond())?;
          }
          state.end()
        }
        Self::UserFunding(req) => {
          let field_count = 3 + usize::from(req.range().end_time().is_some());
          let mut state = serializer.serialize_struct("InfoRequest", field_count)?;
          state.serialize_field("type", "userFunding")?;
          state.serialize_field("user", req.user())?;
          state.serialize_field("startTime", &req.range().start_time().as_millisecond())?;
          if let Some(end_time) = req.range().end_time() {
            state.serialize_field("endTime", &end_time.as_millisecond())?;
          }
          state.end()
        }
        Self::UserNonFundingLedgerUpdates(req) => {
          let field_count = 3 + usize::from(req.range().end_time().is_some());
          let mut state = serializer.serialize_struct("InfoRequest", field_count)?;
          state.serialize_field("type", "userNonFundingLedgerUpdates")?;
          state.serialize_field("user", req.user())?;
          state.serialize_field("startTime", &req.range().start_time().as_millisecond())?;
          if let Some(end_time) = req.range().end_time() {
            state.serialize_field("endTime", &end_time.as_millisecond())?;
          }
          state.end()
        }
        Self::PerpsAtOpenInterestCap(Some(dex)) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "perpsAtOpenInterestCap")?;
          state.serialize_field("dex", dex)?;
          state.end()
        }
        Self::ClearinghouseState(req) => {
          let field_count = 2 + usize::from(req.dex().is_some());
          let mut state = serializer.serialize_struct("InfoRequest", field_count)?;
          state.serialize_field("type", "clearinghouseState")?;
          state.serialize_field("user", req.user())?;
          if let Some(dex) = req.dex() {
            state.serialize_field("dex", dex)?;
          }
          state.end()
        }
        Self::Meta(None)
        | Self::AllPerpMetas
        | Self::MetaAndAssetCtxs(None)
        | Self::PerpDexs
        | Self::PerpCategories
        | Self::PerpConciseAnnotations
        | Self::PredictedFundings
        | Self::PerpsAtOpenInterestCap(None)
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
