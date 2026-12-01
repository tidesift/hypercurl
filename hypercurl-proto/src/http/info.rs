//! Typed Sans-I/O HTTP operations for Hyperliquid Core's `/info` endpoint.

use alloy_primitives::{Address, B128};
use hypercurl_types::info::{self, InfoRequest, TimeRange, prediction::OutcomeId};

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{EncodedBody, HttpOperation, decode_response_data},
  network::EndpointKind,
};
#[cfg(feature = "serde")]
use hypercurl_types::info::{perps, prediction, spot};

#[cfg(feature = "serde")]
#[inline]
fn encode_info_request(req: &InfoRequest<'_>) -> Result<EncodedBody, EncodeError> {
  if let Some(raw) = req.as_static_json() {
    Ok(EncodedBody::from_static_str(raw))
  } else {
    serde_json::to_vec(req)
      .map(EncodedBody::Owned)
      .map_err(EncodeError::from)
  }
}

macro_rules! static_info_op {
  (
    $(#[$meta:meta])*
    pub struct $name:ident {
      variant: $variant:expr,
      body: $body:expr,
      weight: $weight:expr,
      output: $output:ty,
    }
  ) => {
    $(#[$meta])*
    #[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
    pub struct $name;

    impl $name {
      /// Returns the corresponding [`InfoRequest`] enum value.
      #[inline(always)]
      pub const fn as_request(&self) -> InfoRequest<'static> {
        $variant
      }
    }

    impl From<$name> for InfoRequest<'static> {
      #[inline(always)]
      fn from(_: $name) -> Self {
        $variant
      }
    }

    #[cfg(feature = "serde")]
    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl HttpOperation for $name {
      const ENDPOINT: EndpointKind = EndpointKind::Info;
      const WEIGHT: u32 = $weight;
      type Output = $output;

      #[inline(always)]
      fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
        Ok(EncodedBody::from_static_str($body))
      }

      #[inline]
      fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
        decode_response_data::<Self::Output>(status, body)
      }
    }
  };
}

macro_rules! str_info_op {
  (
    $(#[$meta:meta])*
    pub struct $name:ident<'a> {
      field: $field:ident,
      variant: $variant:path,
      weight: $weight:expr,
      output: $output:ty,
    }
  ) => {
    $(#[$meta])*
    #[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
    pub struct $name<'a> {
      $field: &'a str,
    }

    impl<'a> $name<'a> {
      /// Creates a new operation instance.
      #[inline(always)]
      pub const fn new($field: &'a str) -> Self {
        Self { $field }
      }

      /// Returns the target string parameter.
      #[inline(always)]
      pub const fn $field(&self) -> &'a str {
        self.$field
      }

      /// Returns the corresponding [`InfoRequest`] enum value.
      #[inline(always)]
      pub const fn as_request(&self) -> InfoRequest<'a> {
        $variant(self.$field)
      }
    }

    impl<'a> From<$name<'a>> for InfoRequest<'a> {
      #[inline(always)]
      fn from(op: $name<'a>) -> Self {
        op.as_request()
      }
    }

    #[cfg(feature = "serde")]
    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl HttpOperation for $name<'_> {
      const ENDPOINT: EndpointKind = EndpointKind::Info;
      const WEIGHT: u32 = $weight;
      type Output = $output;

      #[inline]
      fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
        encode_info_request(&self.as_request())
      }

      #[inline]
      fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
        decode_response_data::<Self::Output>(status, body)
      }
    }
  };
}

// ── Static zero-parameter /info operations ───────────────────────────────────

static_info_op! {
  /// Retrieves native perpetuals metadata (`{"type":"meta"}`).
  pub struct Meta {
    variant: InfoRequest::Meta(None),
    body: info::META_REQUEST_BODY,
    weight: 20,
    output: perps::Meta,
  }
}

static_info_op! {
  /// Retrieves perpetuals metadata across the native DEX and all HIP-3 DEXs (`{"type":"allPerpMetas"}`).
  pub struct AllPerpMetas {
    variant: InfoRequest::AllPerpMetas,
    body: info::ALL_PERP_METAS_REQUEST_BODY,
    weight: 20,
    output: Vec<perps::Meta>,
  }
}

static_info_op! {
  /// Retrieves native perpetuals metadata and asset contexts (`{"type":"metaAndAssetCtxs"}`).
  pub struct MetaAndAssetCtxs {
    variant: InfoRequest::MetaAndAssetCtxs(None),
    body: info::META_AND_ASSET_CTXS_REQUEST_BODY,
    weight: 20,
    output: perps::MetaAndAssetContexts,
  }
}

static_info_op! {
  /// Retrieves all builder-deployed HIP-3 perpetual DEXs (`{"type":"perpDexs"}`).
  pub struct PerpDexs {
    variant: InfoRequest::PerpDexs,
    body: info::PERP_DEXS_REQUEST_BODY,
    weight: 20,
    output: Vec<perps::Dex>,
  }
}

static_info_op! {
  /// Retrieves category labels for all annotated perpetual coins (`{"type":"perpCategories"}`).
  pub struct PerpCategories {
    variant: InfoRequest::PerpCategories,
    body: info::PERP_CATEGORIES_REQUEST_BODY,
    weight: 20,
    output: Vec<perps::CoinCategory>,
  }
}

static_info_op! {
  /// Retrieves concise annotation metadata for all annotated perpetual coins (`{"type":"perpConciseAnnotations"}`).
  pub struct PerpConciseAnnotations {
    variant: InfoRequest::PerpConciseAnnotations,
    body: info::PERP_CONCISE_ANNOTATIONS_REQUEST_BODY,
    weight: 20,
    output: Vec<perps::CoinConciseAnnotation>,
  }
}

static_info_op! {
  /// Retrieves predicted funding rates across venues (`{"type":"predictedFundings"}`).
  pub struct PredictedFundings {
    variant: InfoRequest::PredictedFundings,
    body: info::PREDICTED_FUNDINGS_REQUEST_BODY,
    weight: 20,
    output: Vec<perps::CoinPredictedFundings>,
  }
}

static_info_op! {
  /// Retrieves native perpetual coins currently at their open interest caps (`{"type":"perpsAtOpenInterestCap"}`).
  pub struct PerpsAtOpenInterestCap {
    variant: InfoRequest::PerpsAtOpenInterestCap(None),
    body: info::PERPS_AT_OPEN_INTEREST_CAP_REQUEST_BODY,
    weight: 20,
    output: Vec<perps::PerpsMarketIdentifier>,
  }
}

static_info_op! {
  /// Retrieves spot metadata (`{"type":"spotMeta"}`).
  pub struct SpotMeta {
    variant: InfoRequest::SpotMeta,
    body: info::SPOT_META_REQUEST_BODY,
    weight: 20,
    output: spot::Meta,
  }
}

static_info_op! {
  /// Retrieves spot metadata and asset contexts (`{"type":"spotMetaAndAssetCtxs"}`).
  pub struct SpotMetaAndAssetCtxs {
    variant: InfoRequest::SpotMetaAndAssetCtxs,
    body: info::SPOT_META_AND_ASSET_CTXS_REQUEST_BODY,
    weight: 20,
    output: spot::MetaAndAssetContexts,
  }
}

static_info_op! {
  /// Retrieves spot pair deploy auction status (`{"type":"spotPairDeployAuctionStatus"}`).
  pub struct SpotPairDeployAuctionStatus {
    variant: InfoRequest::SpotPairDeployAuctionStatus,
    body: info::SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
    weight: 20,
    output: spot::PairDeployAuctionStatus,
  }
}

static_info_op! {
  /// Retrieves perpetual deploy auction status (`{"type":"perpDeployAuctionStatus"}`).
  pub struct PerpDeployAuctionStatus {
    variant: InfoRequest::PerpDeployAuctionStatus,
    body: info::PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
    weight: 20,
    output: perps::PairDeployAuctionStatus,
  }
}

static_info_op! {
  /// Retrieves all HIP-4 outcome templates (`{"type":"outcomeTemplates"}`).
  pub struct OutcomeTemplates {
    variant: InfoRequest::OutcomeTemplates,
    body: info::OUTCOME_TEMPLATES_REQUEST_BODY,
    weight: 20,
    output: Vec<prediction::OutcomeTemplate>,
  }
}

static_info_op! {
  /// Retrieves HIP-4 outcome metadata (`{"type":"outcomeMeta"}`).
  pub struct OutcomeMeta {
    variant: InfoRequest::OutcomeMeta,
    body: info::OUTCOME_META_REQUEST_BODY,
    weight: 20,
    output: prediction::OutcomeMeta,
  }
}

static_info_op! {
  /// Retrieves all mid prices on the native DEX (`{"type":"allMids"}`).
  pub struct AllMids {
    variant: InfoRequest::AllMids(None),
    body: info::ALL_MIDS_REQUEST_BODY,
    weight: 2,
    output: info::AllMids,
  }
}

// ── Parameterized /info operations ───────────────────────────────────────────

/// Retrieves perpetuals metadata scoped to a specific HIP-3 DEX (`{"type":"meta","dex":...}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct MetaWithDex<'a> {
  dex: &'a str,
}

impl<'a> MetaWithDex<'a> {
  /// Creates a new `meta` operation for the given HIP-3 `dex` name.
  #[inline(always)]
  pub const fn new(dex: &'a str) -> Self {
    Self { dex }
  }

  /// Returns the target HIP-3 DEX name.
  #[inline(always)]
  pub const fn dex(&self) -> &'a str {
    self.dex
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::Meta(Some(self.dex))
  }
}

impl<'a> From<MetaWithDex<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: MetaWithDex<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for MetaWithDex<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = perps::Meta;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves perpetuals metadata and asset contexts for a specific HIP-3 DEX
/// (`{"type":"metaAndAssetCtxs","dex":...}`).
///
/// Hyperliquid returns HTTP `500` with a JSON `null` body when queried with an unknown
/// DEX name; this operation decodes both `(200, null)` and `(500, null)` as `Ok(None)`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct MetaAndAssetCtxsWithDex<'a> {
  dex: &'a str,
}

impl<'a> MetaAndAssetCtxsWithDex<'a> {
  /// Creates a new `metaAndAssetCtxs` operation for the given HIP-3 `dex` name.
  #[inline(always)]
  pub const fn new(dex: &'a str) -> Self {
    Self { dex }
  }

  /// Returns the target HIP-3 DEX name.
  #[inline(always)]
  pub const fn dex(&self) -> &'a str {
    self.dex
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::MetaAndAssetCtxs(Some(self.dex))
  }
}

impl<'a> From<MetaAndAssetCtxsWithDex<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: MetaAndAssetCtxsWithDex<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for MetaAndAssetCtxsWithDex<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Option<perps::MetaAndAssetContexts>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    if status == 500 && body.trim_ascii() == b"null" {
      return Ok(None);
    }
    decode_response_data::<Self::Output>(status, body)
  }
}

str_info_op! {
  /// Retrieves the status of a builder-deployed perpetual DEX (`{"type":"perpDexStatus","dex":...}`).
  pub struct PerpDexStatus<'a> {
    field: dex,
    variant: InfoRequest::PerpDexStatus,
    weight: 20,
    output: Option<perps::DexStatus>,
  }
}

str_info_op! {
  /// Retrieves open interest and transfer limits for a builder-deployed perpetual DEX
  /// (`{"type":"perpDexLimits","dex":...}`).
  pub struct PerpDexLimits<'a> {
    field: dex,
    variant: InfoRequest::PerpDexLimits,
    weight: 20,
    output: Option<perps::DexLimits>,
  }
}

str_info_op! {
  /// Retrieves detailed annotation metadata for a perpetual coin (`{"type":"perpAnnotation","coin":...}`).
  pub struct PerpAnnotation<'a> {
    field: coin,
    variant: InfoRequest::PerpAnnotation,
    weight: 20,
    output: Option<perps::Annotation>,
  }
}

str_info_op! {
  /// Retrieves outcome deployer limits for a venue (`{"type":"outcomeDeployerLimits","venue":...}`).
  pub struct OutcomeDeployerLimits<'a> {
    field: venue,
    variant: InfoRequest::OutcomeDeployerLimits,
    weight: 20,
    output: Option<prediction::OutcomeDeployerLimits>,
  }
}

/// Retrieves perpetual coins currently at their open interest caps for a specific HIP-3 DEX
/// (`{"type":"perpsAtOpenInterestCap","dex":...}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct PerpsAtOpenInterestCapWithDex<'a> {
  dex: &'a str,
}

impl<'a> PerpsAtOpenInterestCapWithDex<'a> {
  /// Creates a new `perpsAtOpenInterestCap` operation for the given HIP-3 `dex` name.
  #[inline(always)]
  pub const fn new(dex: &'a str) -> Self {
    Self { dex }
  }

  /// Returns the target HIP-3 DEX name.
  #[inline(always)]
  pub const fn dex(&self) -> &'a str {
    self.dex
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::PerpsAtOpenInterestCap(Some(self.dex))
  }
}

impl<'a> From<PerpsAtOpenInterestCapWithDex<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: PerpsAtOpenInterestCapWithDex<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for PerpsAtOpenInterestCapWithDex<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<perps::PerpsMarketIdentifier>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves all mid prices for a specific DEX (`{"type":"allMids","dex":...}`).
///
/// Passing an empty string `""` targets the native DEX; passing an unknown DEX name
/// returns `Ok(None)`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct AllMidsWithDex<'a> {
  dex: &'a str,
}

impl<'a> AllMidsWithDex<'a> {
  /// Creates a new `allMids` operation for the given `dex` name.
  #[inline(always)]
  pub const fn new(dex: &'a str) -> Self {
    Self { dex }
  }

  /// Returns the target DEX name.
  #[inline(always)]
  pub const fn dex(&self) -> &'a str {
    self.dex
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::AllMids(Some(self.dex))
  }
}

impl<'a> From<AllMidsWithDex<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: AllMidsWithDex<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for AllMidsWithDex<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 2;
  type Output = Option<info::AllMids>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves historical funding rates for a perpetual market (`"fundingHistory"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct FundingHistory<'a> {
  inner: info::FundingHistoryRequest<'a>,
}

impl<'a> FundingHistory<'a> {
  /// Creates a new `fundingHistory` operation for `coin` over `range`.
  #[inline(always)]
  pub fn new(coin: &'a str, range: impl Into<TimeRange>) -> Self {
    Self {
      inner: info::FundingHistoryRequest::new(coin, range),
    }
  }

  /// Creates a new `fundingHistory` operation from a [`info::FundingHistoryRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::FundingHistoryRequest<'a>) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::FundingHistoryRequest<'a> {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::FundingHistory(self.inner)
  }
}

impl<'a> From<info::FundingHistoryRequest<'a>> for FundingHistory<'a> {
  #[inline(always)]
  fn from(inner: info::FundingHistoryRequest<'a>) -> Self {
    Self { inner }
  }
}

impl<'a> From<FundingHistory<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: FundingHistory<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for FundingHistory<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<perps::FundingHistory>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's historical perpetual funding payments (`"userFunding"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct UserFunding {
  inner: info::UserFundingRequest,
}

impl UserFunding {
  /// Creates a new `userFunding` operation for `user` over `range`.
  #[inline(always)]
  pub fn new(user: Address, range: impl Into<TimeRange>) -> Self {
    Self {
      inner: info::UserFundingRequest::new(user, range),
    }
  }

  /// Creates a new `userFunding` operation from a [`info::UserFundingRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::UserFundingRequest) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::UserFundingRequest {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::UserFunding(self.inner)
  }
}

impl From<info::UserFundingRequest> for UserFunding {
  #[inline(always)]
  fn from(inner: info::UserFundingRequest) -> Self {
    Self { inner }
  }
}

impl From<UserFunding> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: UserFunding) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for UserFunding {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<perps::UserFundingUpdate>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's non-funding ledger updates (`"userNonFundingLedgerUpdates"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct UserNonFundingLedgerUpdates {
  inner: info::UserNonFundingLedgerUpdatesRequest,
}

impl UserNonFundingLedgerUpdates {
  /// Creates a new `userNonFundingLedgerUpdates` operation for `user` over `range`.
  #[inline(always)]
  pub fn new(user: Address, range: impl Into<TimeRange>) -> Self {
    Self {
      inner: info::UserNonFundingLedgerUpdatesRequest::new(user, range),
    }
  }

  /// Creates a new `userNonFundingLedgerUpdates` operation from a [`info::UserNonFundingLedgerUpdatesRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::UserNonFundingLedgerUpdatesRequest) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::UserNonFundingLedgerUpdatesRequest {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::UserNonFundingLedgerUpdates(self.inner)
  }
}

impl From<info::UserNonFundingLedgerUpdatesRequest> for UserNonFundingLedgerUpdates {
  #[inline(always)]
  fn from(inner: info::UserNonFundingLedgerUpdatesRequest) -> Self {
    Self { inner }
  }
}

impl From<UserNonFundingLedgerUpdates> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: UserNonFundingLedgerUpdates) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for UserNonFundingLedgerUpdates {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<info::UserNonFundingLedgerUpdate>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's perpetual clearinghouse state (`"clearinghouseState"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct ClearinghouseState<'a> {
  inner: info::ClearinghouseStateRequest<'a>,
}

impl<'a> ClearinghouseState<'a> {
  /// Creates a `clearinghouseState` operation for `user` on the native perpetual DEX.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self {
      inner: info::ClearinghouseStateRequest::new(user),
    }
  }

  /// Creates a `clearinghouseState` operation for `user` scoped to a HIP-3 DEX name.
  #[inline(always)]
  pub const fn with_dex(user: Address, dex: &'a str) -> Self {
    Self {
      inner: info::ClearinghouseStateRequest::with_dex(user, dex),
    }
  }

  /// Creates a `clearinghouseState` operation from a [`info::ClearinghouseStateRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::ClearinghouseStateRequest<'a>) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::ClearinghouseStateRequest<'a> {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::ClearinghouseState(self.inner)
  }
}

impl<'a> From<info::ClearinghouseStateRequest<'a>> for ClearinghouseState<'a> {
  #[inline(always)]
  fn from(inner: info::ClearinghouseStateRequest<'a>) -> Self {
    Self { inner }
  }
}

impl<'a> From<ClearinghouseState<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: ClearinghouseState<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for ClearinghouseState<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 2;
  type Output = perps::ClearinghouseState;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves the spot deploy state for a specific user (`"spotDeployState"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct SpotDeployState {
  user: Address,
}

impl SpotDeployState {
  /// Creates a new `spotDeployState` operation for `user`.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self { user }
  }

  /// Returns the target user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::SpotDeployState(self.user)
  }
}

impl From<SpotDeployState> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: SpotDeployState) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for SpotDeployState {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = spot::DeployState;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's spot clearinghouse state (`"spotClearinghouseState"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct SpotClearinghouseState {
  user: Address,
}

impl SpotClearinghouseState {
  /// Creates a new `spotClearinghouseState` operation for `user`.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self { user }
  }

  /// Returns the target user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::SpotClearinghouseState(self.user)
  }
}

impl From<SpotClearinghouseState> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: SpotClearinghouseState) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for SpotClearinghouseState {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 2;
  type Output = spot::ClearinghouseState;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves the settled outcome for a specific HIP-4 outcome ID (`"settledOutcome"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct SettledOutcome {
  outcome: OutcomeId,
}

impl SettledOutcome {
  /// Creates a new `settledOutcome` operation for `outcome`.
  #[inline(always)]
  pub const fn new(outcome: OutcomeId) -> Self {
    Self { outcome }
  }

  /// Returns the target outcome identifier.
  #[inline(always)]
  pub const fn outcome(&self) -> OutcomeId {
    self.outcome
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::SettledOutcome(self.outcome)
  }
}

impl From<SettledOutcome> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: SettledOutcome) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for SettledOutcome {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Option<prediction::SettledOutcome>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves the details of a specific spot token (`"tokenDetails"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct TokenDetails {
  token_id: B128,
}

impl TokenDetails {
  /// Creates a new `tokenDetails` operation for `token_id`.
  #[inline(always)]
  pub const fn new(token_id: B128) -> Self {
    Self { token_id }
  }

  /// Returns the target 16-byte token identifier.
  #[inline(always)]
  pub const fn token_id(&self) -> B128 {
    self.token_id
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::TokenDetails(self.token_id)
  }
}

impl From<TokenDetails> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: TokenDetails) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for TokenDetails {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Option<spot::TokenDetails>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Checks whether a user address has VIP status (`"isVip"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct IsVip {
  user: Address,
}

impl IsVip {
  /// Creates a new `isVip` operation for `user`.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self { user }
  }

  /// Returns the target user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::IsVip(self.user)
  }
}

impl From<IsVip> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: IsVip) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for IsVip {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = bool;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

#[cfg(all(test, feature = "serde"))]
mod tests {
  use alloy_primitives::{address, b128};
  use jiff::Timestamp;

  use super::*;
  use crate::{http::EncodedRequest, network::Network};

  #[test]
  fn static_info_ops_use_zero_alloc_static_bodies() {
    let cases: &[(&str, EncodedRequest, u32)] = &[
      (info::META_REQUEST_BODY, Meta.encode_request().unwrap(), 20),
      (
        info::ALL_PERP_METAS_REQUEST_BODY,
        AllPerpMetas.encode_request().unwrap(),
        20,
      ),
      (
        info::META_AND_ASSET_CTXS_REQUEST_BODY,
        MetaAndAssetCtxs.encode_request().unwrap(),
        20,
      ),
      (
        info::PERP_DEXS_REQUEST_BODY,
        PerpDexs.encode_request().unwrap(),
        20,
      ),
      (
        info::PERP_CATEGORIES_REQUEST_BODY,
        PerpCategories.encode_request().unwrap(),
        20,
      ),
      (
        info::PERP_CONCISE_ANNOTATIONS_REQUEST_BODY,
        PerpConciseAnnotations.encode_request().unwrap(),
        20,
      ),
      (
        info::PREDICTED_FUNDINGS_REQUEST_BODY,
        PredictedFundings.encode_request().unwrap(),
        20,
      ),
      (
        info::PERPS_AT_OPEN_INTEREST_CAP_REQUEST_BODY,
        PerpsAtOpenInterestCap.encode_request().unwrap(),
        20,
      ),
      (
        info::SPOT_META_REQUEST_BODY,
        SpotMeta.encode_request().unwrap(),
        20,
      ),
      (
        info::SPOT_META_AND_ASSET_CTXS_REQUEST_BODY,
        SpotMetaAndAssetCtxs.encode_request().unwrap(),
        20,
      ),
      (
        info::SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
        SpotPairDeployAuctionStatus.encode_request().unwrap(),
        20,
      ),
      (
        info::PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
        PerpDeployAuctionStatus.encode_request().unwrap(),
        20,
      ),
      (
        info::OUTCOME_TEMPLATES_REQUEST_BODY,
        OutcomeTemplates.encode_request().unwrap(),
        20,
      ),
      (
        info::OUTCOME_META_REQUEST_BODY,
        OutcomeMeta.encode_request().unwrap(),
        20,
      ),
      (
        info::ALL_MIDS_REQUEST_BODY,
        AllMids.encode_request().unwrap(),
        2,
      ),
    ];

    for (expected_body, req, expected_weight) in cases {
      assert!(req.body().is_static());
      assert_eq!(req.body().as_str().unwrap(), *expected_body);
      assert_eq!(req.endpoint(), EndpointKind::Info);
      assert_eq!(req.weight(), *expected_weight);
      assert_eq!(
        req.url(Network::Mainnet),
        "https://api.hyperliquid.xyz/info"
      );
    }
  }

  #[test]
  fn parameterized_info_ops_encode_expected_json() {
    let user = address!("0x563C175E6f11582f65D6d9E360A618699DEe14a9");
    let start = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
    let end = Timestamp::from_millisecond(1_700_003_600_000).unwrap();
    let range = TimeRange::between(start, end);

    let meta_xyz = MetaWithDex::new("xyz").encode_request().unwrap();
    assert_eq!(
      meta_xyz.body().as_str().unwrap(),
      r#"{"type":"meta","dex":"xyz"}"#
    );

    let funding = FundingHistory::new("BTC", range).encode_request().unwrap();
    assert_eq!(
      funding.body().as_str().unwrap(),
      r#"{"type":"fundingHistory","coin":"BTC","startTime":1700000000000,"endTime":1700003600000}"#
    );

    let clearing = ClearinghouseState::with_dex(user, "xyz")
      .encode_request()
      .unwrap();
    assert_eq!(clearing.weight(), 2);
    let clearing_json: serde_json::Value = serde_json::from_slice(clearing.body_bytes()).unwrap();
    assert_eq!(clearing_json["type"], "clearinghouseState");
    assert_eq!(clearing_json["dex"], "xyz");

    let token = TokenDetails::new(b128!("0x6d1e7cde53ba9467b783cb7c530ce054"))
      .encode_request()
      .unwrap();
    let token_json: serde_json::Value = serde_json::from_slice(token.body_bytes()).unwrap();
    assert_eq!(token_json["type"], "tokenDetails");
    assert_eq!(token_json["tokenId"], "0x6d1e7cde53ba9467b783cb7c530ce054");

    let vip = IsVip::new(user);
    assert!(!vip.decode_response(200, b"false").unwrap());
    assert!(vip.decode_response(200, b"true").unwrap());
  }

  #[test]
  fn meta_and_asset_ctxs_with_dex_handles_500_null_quirk() {
    let op = MetaAndAssetCtxsWithDex::new("nonexistent");
    assert!(op.decode_response(500, b"null").unwrap().is_none());
    assert!(op.decode_response(500, b" null \n").unwrap().is_none());
    assert!(op.decode_response(200, b"null").unwrap().is_none());

    let real_500 = op
      .decode_response(500, b"internal server error")
      .unwrap_err();
    assert_eq!(real_500.status(), Some(500));
    assert_eq!(real_500.body_text(), Some("internal server error"));
  }

  #[test]
  fn perp_dexs_decodes_leading_null_wire_format() {
    let empty = PerpDexs.decode_response(200, b"[null]").unwrap();
    assert!(empty.is_empty());

    let missing_null = PerpDexs.decode_response(200, b"[]").unwrap_err();
    assert!(matches!(missing_null, DecodeError::Json(_)));
  }

  #[test]
  fn all_mids_decodes_default_and_dex_responses() {
    let mids = AllMids
      .decode_response(200, br#"{"BTC":"100000.5"}"#)
      .unwrap();
    assert_eq!(mids.len(), 1);
    assert_eq!(mids[0].name().to_string(), "BTC");
    assert_eq!(mids[0].value().to_string(), "100000.5");

    let unknown = AllMidsWithDex::new("unknown")
      .decode_response(200, b"null")
      .unwrap();
    assert!(unknown.is_none());
  }
}
