//! Typed Sans-I/O HTTP operations for Hyperliquid Core's `/info` endpoint.

use alloy_primitives::{Address, B128};
use hypercurl_types::info::{
  self, CandleInterval, InfoRequest, OrderId, OrderLookupId, TimeRange, prediction::OutcomeId,
  spot::TokenIndex,
};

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

macro_rules! user_info_op {
  (
    $(#[$meta:meta])*
    pub struct $name:ident {
      variant: $variant:path,
      weight: $weight:expr,
      output: $output:ty,
    }
  ) => {
    $(#[$meta])*
    #[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
    pub struct $name {
      user: Address,
    }

    impl $name {
      /// Creates a new operation targeting `user`.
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
        $variant(self.user)
      }
    }

    impl From<$name> for InfoRequest<'static> {
      #[inline(always)]
      fn from(op: $name) -> Self {
        op.as_request()
      }
    }

    #[cfg(feature = "serde")]
    #[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
    impl HttpOperation for $name {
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

static_info_op! {
  /// Retrieves reserve states for all borrow/lend tokens (`{"type":"allBorrowLendReserveStates"}`).
  pub struct AllBorrowLendReserveStates {
    variant: InfoRequest::AllBorrowLendReserveStates,
    body: info::ALL_BORROW_LEND_RESERVE_STATES_REQUEST_BODY,
    weight: 20,
    output: Vec<info::BorrowLendReserveStateEntry>,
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

/// Retrieves an aggregated L2 order book snapshot (`"l2Book"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct L2Book<'a> {
  inner: info::L2BookRequest<'a>,
}

impl<'a> L2Book<'a> {
  /// Creates a new `l2Book` operation for `coin` at full precision.
  #[inline(always)]
  pub const fn new(coin: &'a str) -> Self {
    Self {
      inner: info::L2BookRequest::new(coin),
    }
  }

  /// Creates a new `l2Book` operation from an [`info::L2BookRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::L2BookRequest<'a>) -> Self {
    Self { inner }
  }

  /// Sets the significant-figures aggregation level (`2`, `3`, `4`, or `5`).
  #[inline(always)]
  pub const fn with_n_sig_figs(mut self, n_sig_figs: u8) -> Self {
    self.inner = self.inner.with_n_sig_figs(n_sig_figs);
    self
  }

  /// Sets the mantissa aggregation factor (`1`, `2`, or `5`; valid when `n_sig_figs == 5`).
  #[inline(always)]
  pub const fn with_mantissa(mut self, mantissa: u8) -> Self {
    self.inner = self.inner.with_mantissa(mantissa);
    self
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::L2BookRequest<'a> {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::L2Book(self.inner)
  }
}

impl<'a> From<info::L2BookRequest<'a>> for L2Book<'a> {
  #[inline(always)]
  fn from(inner: info::L2BookRequest<'a>) -> Self {
    Self { inner }
  }
}

impl<'a> From<L2Book<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: L2Book<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for L2Book<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 2;
  type Output = Option<info::L2Book>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves OHLCV candlestick bars for a coin and interval (`"candleSnapshot"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct CandleSnapshot<'a> {
  inner: info::CandleSnapshotRequest<'a>,
}

impl<'a> CandleSnapshot<'a> {
  /// Creates a new `candleSnapshot` operation for `coin` and `interval` over `range`.
  #[inline(always)]
  pub fn new(coin: &'a str, interval: CandleInterval, range: impl Into<TimeRange>) -> Self {
    Self {
      inner: info::CandleSnapshotRequest::new(coin, interval, range),
    }
  }

  /// Creates a new `candleSnapshot` operation from an [`info::CandleSnapshotRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::CandleSnapshotRequest<'a>) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::CandleSnapshotRequest<'a> {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::CandleSnapshot(self.inner)
  }
}

impl<'a> From<info::CandleSnapshotRequest<'a>> for CandleSnapshot<'a> {
  #[inline(always)]
  fn from(inner: info::CandleSnapshotRequest<'a>) -> Self {
    Self { inner }
  }
}

impl<'a> From<CandleSnapshot<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: CandleSnapshot<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for CandleSnapshot<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<info::Candle>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's resting open orders (`"openOrders"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct OpenOrders<'a> {
  inner: info::OpenOrdersRequest<'a>,
}

impl<'a> OpenOrders<'a> {
  /// Creates an `openOrders` operation for `user` on the default DEX (including spot).
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self {
      inner: info::OpenOrdersRequest::new(user),
    }
  }

  /// Creates an `openOrders` operation for `user` scoped to a HIP-3 DEX name.
  #[inline(always)]
  pub const fn with_dex(user: Address, dex: &'a str) -> Self {
    Self {
      inner: info::OpenOrdersRequest::with_dex(user, dex),
    }
  }

  /// Creates an `openOrders` operation from an [`info::OpenOrdersRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::OpenOrdersRequest<'a>) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::OpenOrdersRequest<'a> {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::OpenOrders(self.inner)
  }
}

impl<'a> From<info::OpenOrdersRequest<'a>> for OpenOrders<'a> {
  #[inline(always)]
  fn from(inner: info::OpenOrdersRequest<'a>) -> Self {
    Self { inner }
  }
}

impl<'a> From<OpenOrders<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: OpenOrders<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for OpenOrders<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<info::BasicOpenOrder>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's resting open orders with extended frontend metadata (`"frontendOpenOrders"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct FrontendOpenOrders<'a> {
  inner: info::FrontendOpenOrdersRequest<'a>,
}

impl<'a> FrontendOpenOrders<'a> {
  /// Creates a `frontendOpenOrders` operation for `user` on the default DEX (including spot).
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self {
      inner: info::FrontendOpenOrdersRequest::new(user),
    }
  }

  /// Creates a `frontendOpenOrders` operation for `user` scoped to a HIP-3 DEX name.
  #[inline(always)]
  pub const fn with_dex(user: Address, dex: &'a str) -> Self {
    Self {
      inner: info::FrontendOpenOrdersRequest::with_dex(user, dex),
    }
  }

  /// Creates a `frontendOpenOrders` operation from an [`info::FrontendOpenOrdersRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::FrontendOpenOrdersRequest<'a>) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::FrontendOpenOrdersRequest<'a> {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::FrontendOpenOrders(self.inner)
  }
}

impl<'a> From<info::FrontendOpenOrdersRequest<'a>> for FrontendOpenOrders<'a> {
  #[inline(always)]
  fn from(inner: info::FrontendOpenOrdersRequest<'a>) -> Self {
    Self { inner }
  }
}

impl<'a> From<FrontendOpenOrders<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: FrontendOpenOrders<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for FrontendOpenOrders<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<info::FrontendOpenOrder>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's historical orders (`"historicalOrders"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct HistoricalOrders {
  user: Address,
}

impl HistoricalOrders {
  /// Creates a new `historicalOrders` operation for `user`.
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
    InfoRequest::HistoricalOrders(self.user)
  }
}

impl From<HistoricalOrders> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: HistoricalOrders) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for HistoricalOrders {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<info::HistoricalOrder>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Queries the status of an individual order by `oid` or `cloid` (`"orderStatus"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct OrderStatus {
  inner: info::OrderStatusRequest,
}

impl OrderStatus {
  /// Creates a new `orderStatus` operation for `user` and `oid` (either numeric `oid` or `cloid`).
  #[inline(always)]
  pub fn new(user: Address, oid: impl Into<OrderLookupId>) -> Self {
    Self {
      inner: info::OrderStatusRequest::new(user, oid),
    }
  }

  /// Creates a new `orderStatus` operation querying by numeric [`OrderId`].
  #[inline(always)]
  pub const fn by_oid(user: Address, oid: OrderId) -> Self {
    Self {
      inner: info::OrderStatusRequest::by_oid(user, oid),
    }
  }

  /// Creates a new `orderStatus` operation querying by 16-byte client order ID (`cloid`).
  #[inline(always)]
  pub const fn by_cloid(user: Address, cloid: B128) -> Self {
    Self {
      inner: info::OrderStatusRequest::by_cloid(user, cloid),
    }
  }

  /// Creates a new `orderStatus` operation from an [`info::OrderStatusRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::OrderStatusRequest) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::OrderStatusRequest {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::OrderStatus(self.inner)
  }
}

impl From<info::OrderStatusRequest> for OrderStatus {
  #[inline(always)]
  fn from(inner: info::OrderStatusRequest) -> Self {
    Self { inner }
  }
}

impl From<OrderStatus> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: OrderStatus) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for OrderStatus {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 2;
  type Output = info::OrderStatusResponse;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's recent trade fills (`"userFills"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct UserFills {
  inner: info::UserFillsRequest,
}

impl UserFills {
  /// Creates a new `userFills` operation for `user`.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self {
      inner: info::UserFillsRequest::new(user),
    }
  }

  /// Creates a new `userFills` operation from an [`info::UserFillsRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::UserFillsRequest) -> Self {
    Self { inner }
  }

  /// Controls whether partial fills occurring at the same timestamp are aggregated.
  #[inline(always)]
  pub const fn with_aggregate_by_time(mut self, aggregate_by_time: bool) -> Self {
    self.inner = self.inner.with_aggregate_by_time(aggregate_by_time);
    self
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::UserFillsRequest {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::UserFills(self.inner)
  }
}

impl From<info::UserFillsRequest> for UserFills {
  #[inline(always)]
  fn from(inner: info::UserFillsRequest) -> Self {
    Self { inner }
  }
}

impl From<UserFills> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: UserFills) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for UserFills {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<info::UserFill>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's trade fills within a time window (`"userFillsByTime"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct UserFillsByTime {
  inner: info::UserFillsByTimeRequest,
}

impl UserFillsByTime {
  /// Creates a new `userFillsByTime` operation for `user` over `range`.
  #[inline(always)]
  pub fn new(user: Address, range: impl Into<TimeRange>) -> Self {
    Self {
      inner: info::UserFillsByTimeRequest::new(user, range),
    }
  }

  /// Creates a new `userFillsByTime` operation from an [`info::UserFillsByTimeRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::UserFillsByTimeRequest) -> Self {
    Self { inner }
  }

  /// Controls whether partial fills occurring at the same timestamp are aggregated.
  #[inline(always)]
  pub const fn with_aggregate_by_time(mut self, aggregate_by_time: bool) -> Self {
    self.inner = self.inner.with_aggregate_by_time(aggregate_by_time);
    self
  }

  /// Controls whether fills are returned in reverse chronological order.
  #[inline(always)]
  pub const fn with_reversed(mut self, reversed: bool) -> Self {
    self.inner = self.inner.with_reversed(reversed);
    self
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::UserFillsByTimeRequest {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::UserFillsByTime(self.inner)
  }
}

impl From<info::UserFillsByTimeRequest> for UserFillsByTime {
  #[inline(always)]
  fn from(inner: info::UserFillsByTimeRequest) -> Self {
    Self { inner }
  }
}

impl From<UserFillsByTime> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: UserFillsByTime) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for UserFillsByTime {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<info::UserFill>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's individual TWAP slice fills (`"userTwapSliceFills"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct UserTwapSliceFills {
  user: Address,
}

impl UserTwapSliceFills {
  /// Creates a new `userTwapSliceFills` operation for `user`.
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
    InfoRequest::UserTwapSliceFills(self.user)
  }
}

impl From<UserTwapSliceFills> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: UserTwapSliceFills) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for UserTwapSliceFills {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Vec<info::TwapSliceFill>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

/// Retrieves a user's active trading parameters for a perpetual market (`"activeAssetData"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct ActiveAssetData<'a> {
  inner: info::ActiveAssetDataRequest<'a>,
}

impl<'a> ActiveAssetData<'a> {
  /// Creates a new `activeAssetData` operation for `user` and perpetual market `coin`.
  #[inline(always)]
  pub const fn new(user: Address, coin: &'a str) -> Self {
    Self {
      inner: info::ActiveAssetDataRequest::new(user, coin),
    }
  }

  /// Creates a new `activeAssetData` operation from an [`info::ActiveAssetDataRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::ActiveAssetDataRequest<'a>) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::ActiveAssetDataRequest<'a> {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'a> {
    InfoRequest::ActiveAssetData(self.inner)
  }
}

impl<'a> From<info::ActiveAssetDataRequest<'a>> for ActiveAssetData<'a> {
  #[inline(always)]
  fn from(inner: info::ActiveAssetDataRequest<'a>) -> Self {
    Self { inner }
  }
}

impl<'a> From<ActiveAssetData<'a>> for InfoRequest<'a> {
  #[inline(always)]
  fn from(op: ActiveAssetData<'a>) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for ActiveAssetData<'_> {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = perps::ActiveAssetData;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

// ── Account, fees, permissions, sub-accounts, and referrals ──────────────────

user_info_op! {
  /// Queries a user's API rate-limit budget and usage (`"userRateLimit"`).
  pub struct UserRateLimit {
    variant: InfoRequest::UserRateLimit,
    weight: 20,
    output: info::UserRateLimit,
  }
}

user_info_op! {
  /// Queries the account role classification for an address (`"userRole"`).
  pub struct UserRole {
    variant: InfoRequest::UserRole,
    weight: 60,
    output: info::UserRole,
  }
}

user_info_op! {
  /// Queries a user's fee rates, volume history, schedule, and discounts (`"userFees"`).
  pub struct UserFees {
    variant: InfoRequest::UserFees,
    weight: 20,
    output: info::UserFees,
  }
}

user_info_op! {
  /// Queries a user's account abstraction mode (`"userAbstraction"`).
  pub struct UserAbstraction {
    variant: InfoRequest::UserAbstraction,
    weight: 20,
    output: info::UserAbstraction,
  }
}

user_info_op! {
  /// Queries a user's legacy HIP-3 DEX abstraction state (`"userDexAbstraction"`).
  pub struct UserDexAbstraction {
    variant: InfoRequest::UserDexAbstraction,
    weight: 20,
    output: Option<bool>,
  }
}

user_info_op! {
  /// Queries a user's approval states across HIP-3* venues (`"userStarState"`).
  pub struct UserStarState {
    variant: InfoRequest::UserStarState,
    weight: 20,
    output: info::UserStarState,
  }
}

/// Queries the maximum builder fee approved by a user for a builder (`"maxBuilderFee"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct MaxBuilderFee {
  inner: info::MaxBuilderFeeRequest,
}

impl MaxBuilderFee {
  /// Creates a new `maxBuilderFee` operation for `user` and `builder`.
  #[inline(always)]
  pub const fn new(user: Address, builder: Address) -> Self {
    Self {
      inner: info::MaxBuilderFeeRequest::new(user, builder),
    }
  }

  /// Creates a new `maxBuilderFee` operation from an [`info::MaxBuilderFeeRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::MaxBuilderFeeRequest) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::MaxBuilderFeeRequest {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::MaxBuilderFee(self.inner)
  }
}

impl From<info::MaxBuilderFeeRequest> for MaxBuilderFee {
  #[inline(always)]
  fn from(inner: info::MaxBuilderFeeRequest) -> Self {
    Self { inner }
  }
}

impl From<MaxBuilderFee> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: MaxBuilderFee) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for MaxBuilderFee {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = info::BuilderFeeRate;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

user_info_op! {
  /// Queries the list of builder addresses approved by a user (`"approvedBuilders"`).
  pub struct ApprovedBuilders {
    variant: InfoRequest::ApprovedBuilders,
    weight: 20,
    output: Vec<Address>,
  }
}

user_info_op! {
  /// Retrieves a user's trading sub-accounts (`"subAccounts"`).
  pub struct SubAccounts {
    variant: InfoRequest::SubAccounts,
    weight: 20,
    output: Option<Vec<info::SubAccount>>,
  }
}

user_info_op! {
  /// Queries a user's referral information and builder rewards (`"referral"`).
  pub struct Referral {
    variant: InfoRequest::Referral,
    weight: 20,
    output: info::ReferralInfo,
  }
}

// ── Portfolio and vaults ─────────────────────────────────────────────────────

user_info_op! {
  /// Queries a user's historical portfolio account values, PnL, and volume (`"portfolio"`).
  pub struct Portfolio {
    variant: InfoRequest::Portfolio,
    weight: 20,
    output: Vec<info::PortfolioPeriodEntry>,
  }
}

user_info_op! {
  /// Retrieves a user's active equity deposits across vaults (`"userVaultEquities"`).
  pub struct UserVaultEquities {
    variant: InfoRequest::UserVaultEquities,
    weight: 20,
    output: Vec<info::VaultEquity>,
  }
}

/// Retrieves detailed metadata, performance history, and followers for a vault (`"vaultDetails"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct VaultDetails {
  inner: info::VaultDetailsRequest,
}

impl VaultDetails {
  /// Creates a new `vaultDetails` operation for `vault_address`.
  #[inline(always)]
  pub const fn new(vault_address: Address) -> Self {
    Self {
      inner: info::VaultDetailsRequest::new(vault_address),
    }
  }

  /// Creates a new `vaultDetails` operation for `vault_address` including `user`'s follower state.
  #[inline(always)]
  pub const fn with_user(vault_address: Address, user: Address) -> Self {
    Self {
      inner: info::VaultDetailsRequest::with_user(vault_address, user),
    }
  }

  /// Creates a new `vaultDetails` operation from an [`info::VaultDetailsRequest`].
  #[inline(always)]
  pub const fn from_request(inner: info::VaultDetailsRequest) -> Self {
    Self { inner }
  }

  /// Returns the underlying request parameters.
  #[inline(always)]
  pub const fn params(&self) -> &info::VaultDetailsRequest {
    &self.inner
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::VaultDetails(self.inner)
  }
}

impl From<info::VaultDetailsRequest> for VaultDetails {
  #[inline(always)]
  fn from(inner: info::VaultDetailsRequest) -> Self {
    Self { inner }
  }
}

impl From<VaultDetails> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: VaultDetails) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for VaultDetails {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = Option<info::VaultDetails>;

  #[inline]
  fn encode_body(&self) -> Result<EncodedBody, EncodeError> {
    encode_info_request(&self.as_request())
  }

  #[inline]
  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    decode_response_data::<Self::Output>(status, body)
  }
}

// ── Staking and delegations ──────────────────────────────────────────────────

user_info_op! {
  /// Queries a user's active staking delegations (`"delegations"`).
  pub struct Delegations {
    variant: InfoRequest::Delegations,
    weight: 20,
    output: Vec<info::Delegation>,
  }
}

user_info_op! {
  /// Queries a user's staking balance summary (`"delegatorSummary"`).
  pub struct DelegatorSummary {
    variant: InfoRequest::DelegatorSummary,
    weight: 20,
    output: info::DelegatorSummary,
  }
}

user_info_op! {
  /// Queries a user's staking delegation, deposit, and withdrawal history (`"delegatorHistory"`).
  pub struct DelegatorHistory {
    variant: InfoRequest::DelegatorHistory,
    weight: 20,
    output: Vec<info::DelegatorHistoryUpdate>,
  }
}

user_info_op! {
  /// Queries a user's historical staking rewards (`"delegatorRewards"`).
  pub struct DelegatorRewards {
    variant: InfoRequest::DelegatorRewards,
    weight: 20,
    output: Vec<info::DelegatorReward>,
  }
}

// ── Borrow / lend ────────────────────────────────────────────────────────────

user_info_op! {
  /// Queries a user's borrow/lend positions and margin health (`"borrowLendUserState"`).
  pub struct BorrowLendUserState {
    variant: InfoRequest::BorrowLendUserState,
    weight: 20,
    output: info::BorrowLendUserState,
  }
}

/// Queries the reserve state for a specific borrow/lend token (`"borrowLendReserveState"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct BorrowLendReserveState {
  token: TokenIndex,
}

impl BorrowLendReserveState {
  /// Creates a new `borrowLendReserveState` operation for `token`.
  #[inline(always)]
  pub const fn new(token: TokenIndex) -> Self {
    Self { token }
  }

  /// Returns the target spot token index.
  #[inline(always)]
  pub const fn token(&self) -> TokenIndex {
    self.token
  }

  /// Returns the corresponding [`InfoRequest`] enum value.
  #[inline(always)]
  pub const fn as_request(&self) -> InfoRequest<'static> {
    InfoRequest::BorrowLendReserveState(self.token)
  }
}

impl From<TokenIndex> for BorrowLendReserveState {
  #[inline(always)]
  fn from(token: TokenIndex) -> Self {
    Self { token }
  }
}

impl From<BorrowLendReserveState> for InfoRequest<'static> {
  #[inline(always)]
  fn from(op: BorrowLendReserveState) -> Self {
    op.as_request()
  }
}

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
impl HttpOperation for BorrowLendReserveState {
  const ENDPOINT: EndpointKind = EndpointKind::Info;
  const WEIGHT: u32 = 20;
  type Output = info::BorrowLendReserveState;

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
      (
        info::ALL_BORROW_LEND_RESERVE_STATES_REQUEST_BODY,
        AllBorrowLendReserveStates.encode_request().unwrap(),
        20,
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

  #[test]
  fn market_orders_fills_and_active_asset_data_ops_encode_and_weight() {
    let user = address!("0x563C175E6f11582f65D6d9E360A618699DEe14a9");
    let cloid = b128!("0x021300280100000000000000000000c7");
    let start = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
    let end = Timestamp::from_millisecond(1_700_003_600_000).unwrap();
    let range = TimeRange::between(start, end);

    let l2 = L2Book::new("BTC")
      .with_n_sig_figs(5)
      .with_mantissa(2)
      .encode_request()
      .unwrap();
    assert_eq!(l2.weight(), 2);
    assert_eq!(
      l2.body().as_str().unwrap(),
      r#"{"type":"l2Book","coin":"BTC","nSigFigs":5,"mantissa":2}"#
    );
    assert!(
      L2Book::new("UNKNOWN")
        .decode_response(200, b"null")
        .unwrap()
        .is_none()
    );

    let candles = CandleSnapshot::new("BTC", CandleInterval::OneMinute, range)
      .encode_request()
      .unwrap();
    assert_eq!(candles.weight(), 20);
    assert_eq!(
      candles.body().as_str().unwrap(),
      r#"{"type":"candleSnapshot","req":{"coin":"BTC","interval":"1m","startTime":1700000000000,"endTime":1700003600000}}"#
    );

    let open = OpenOrders::with_dex(user, "xyz").encode_request().unwrap();
    assert_eq!(open.weight(), 20);
    let open_json: serde_json::Value = serde_json::from_slice(open.body_bytes()).unwrap();
    assert_eq!(open_json["type"], "openOrders");
    assert_eq!(open_json["dex"], "xyz");

    let frontend_open = FrontendOpenOrders::new(user).encode_request().unwrap();
    assert_eq!(frontend_open.weight(), 20);
    let frontend_json: serde_json::Value =
      serde_json::from_slice(frontend_open.body_bytes()).unwrap();
    assert_eq!(frontend_json["type"], "frontendOpenOrders");
    assert!(frontend_json.get("dex").is_none());

    let hist = HistoricalOrders::new(user).encode_request().unwrap();
    assert_eq!(hist.weight(), 20);
    let hist_json: serde_json::Value = serde_json::from_slice(hist.body_bytes()).unwrap();
    assert_eq!(hist_json["type"], "historicalOrders");

    let by_oid = OrderStatus::by_oid(user, OrderId::new(123456))
      .encode_request()
      .unwrap();
    assert_eq!(by_oid.weight(), 2);
    let by_oid_json: serde_json::Value = serde_json::from_slice(by_oid.body_bytes()).unwrap();
    assert_eq!(by_oid_json["type"], "orderStatus");
    assert_eq!(by_oid_json["oid"], 123456);

    let by_cloid = OrderStatus::by_cloid(user, cloid).encode_request().unwrap();
    assert_eq!(by_cloid.weight(), 2);
    let by_cloid_json: serde_json::Value = serde_json::from_slice(by_cloid.body_bytes()).unwrap();
    assert_eq!(by_cloid_json["oid"], "0x021300280100000000000000000000c7");

    let unknown_status = OrderStatus::new(user, 1u64)
      .decode_response(200, br#"{"status":"unknownOid"}"#)
      .unwrap();
    assert!(unknown_status.is_unknown_oid());
    assert!(unknown_status.order().is_none());

    let fills = UserFills::new(user)
      .with_aggregate_by_time(true)
      .encode_request()
      .unwrap();
    assert_eq!(fills.weight(), 20);
    let fills_json: serde_json::Value = serde_json::from_slice(fills.body_bytes()).unwrap();
    assert_eq!(fills_json["type"], "userFills");
    assert_eq!(fills_json["aggregateByTime"], true);

    let fills_time = UserFillsByTime::new(user, range)
      .with_aggregate_by_time(false)
      .with_reversed(true)
      .encode_request()
      .unwrap();
    assert_eq!(fills_time.weight(), 20);
    let fills_time_json: serde_json::Value =
      serde_json::from_slice(fills_time.body_bytes()).unwrap();
    assert_eq!(fills_time_json["type"], "userFillsByTime");
    assert_eq!(fills_time_json["startTime"], 1_700_000_000_000_i64);
    assert_eq!(fills_time_json["endTime"], 1_700_003_600_000_i64);
    assert_eq!(fills_time_json["aggregateByTime"], false);
    assert_eq!(fills_time_json["reversed"], true);

    let twap = UserTwapSliceFills::new(user).encode_request().unwrap();
    assert_eq!(twap.weight(), 20);
    let twap_json: serde_json::Value = serde_json::from_slice(twap.body_bytes()).unwrap();
    assert_eq!(twap_json["type"], "userTwapSliceFills");

    let active = ActiveAssetData::new(user, "BTC").encode_request().unwrap();
    assert_eq!(active.weight(), 20);
    let active_json: serde_json::Value = serde_json::from_slice(active.body_bytes()).unwrap();
    assert_eq!(active_json["type"], "activeAssetData");
    assert_eq!(active_json["coin"], "BTC");
  }

  #[test]
  fn account_portfolio_vault_staking_and_borrow_lend_ops_encode_and_weight() {
    let user = address!("0x563C175E6f11582f65D6d9E360A618699DEe14a9");
    let builder = address!("0x476fa87b4d3818f437f38f1263bee508d7672d82");
    let vault = address!("0xdfc24b077bc1425ad1dea75bcb6f8158e10df303");

    // userRole has weight 60 per Hyperliquid rate limits.
    let role_req = UserRole::new(user).encode_request().unwrap();
    assert_eq!(role_req.weight(), 60);
    let role_json: serde_json::Value = serde_json::from_slice(role_req.body_bytes()).unwrap();
    assert_eq!(role_json["type"], "userRole");
    assert_eq!(
      UserRole::new(user)
        .decode_response(200, br#"{"role":"user"}"#)
        .unwrap(),
      info::UserRole::User
    );

    let rate_limit = UserRateLimit::new(user).encode_request().unwrap();
    assert_eq!(rate_limit.weight(), 20);
    assert_eq!(
      serde_json::from_slice::<serde_json::Value>(rate_limit.body_bytes()).unwrap()["type"],
      "userRateLimit"
    );

    let fees = UserFees::new(user).encode_request().unwrap();
    assert_eq!(fees.weight(), 20);
    assert_eq!(
      serde_json::from_slice::<serde_json::Value>(fees.body_bytes()).unwrap()["type"],
      "userFees"
    );

    let abstraction = UserAbstraction::new(user).encode_request().unwrap();
    assert_eq!(abstraction.weight(), 20);
    assert_eq!(
      UserAbstraction::new(user)
        .decode_response(200, br#""unifiedAccount""#)
        .unwrap(),
      info::UserAbstraction::UnifiedAccount
    );

    let dex_abs = UserDexAbstraction::new(user).encode_request().unwrap();
    assert_eq!(dex_abs.weight(), 20);
    assert_eq!(
      UserDexAbstraction::new(user)
        .decode_response(200, b"true")
        .unwrap(),
      Some(true)
    );
    assert_eq!(
      UserDexAbstraction::new(user)
        .decode_response(200, b"null")
        .unwrap(),
      None
    );

    let star = UserStarState::new(user).encode_request().unwrap();
    assert_eq!(star.weight(), 20);
    assert!(
      UserStarState::new(user)
        .decode_response(200, br#"{"dexToState":[]}"#)
        .unwrap()
        .dex_to_state_ref()
        .is_empty()
    );

    let max_fee = MaxBuilderFee::new(user, builder).encode_request().unwrap();
    assert_eq!(max_fee.weight(), 20);
    let max_fee_json: serde_json::Value = serde_json::from_slice(max_fee.body_bytes()).unwrap();
    assert_eq!(max_fee_json["type"], "maxBuilderFee");
    assert_eq!(
      max_fee_json["builder"],
      "0x476fa87b4d3818f437f38f1263bee508d7672d82"
    );
    assert_eq!(
      MaxBuilderFee::new(user, builder)
        .decode_response(200, b"10")
        .unwrap(),
      info::BuilderFeeRate::new(10)
    );

    let approved = ApprovedBuilders::new(user).encode_request().unwrap();
    assert_eq!(approved.weight(), 20);
    assert_eq!(
      ApprovedBuilders::new(user)
        .decode_response(200, br#"["0x476fa87b4d3818f437f38f1263bee508d7672d82"]"#)
        .unwrap(),
      vec![builder]
    );

    let subs = SubAccounts::new(user).encode_request().unwrap();
    assert_eq!(subs.weight(), 20);
    assert!(
      SubAccounts::new(user)
        .decode_response(200, b"null")
        .unwrap()
        .is_none()
    );

    let referral = Referral::new(user).encode_request().unwrap();
    assert_eq!(referral.weight(), 20);
    assert_eq!(
      serde_json::from_slice::<serde_json::Value>(referral.body_bytes()).unwrap()["type"],
      "referral"
    );

    let portfolio = Portfolio::new(user).encode_request().unwrap();
    assert_eq!(portfolio.weight(), 20);
    assert!(
      Portfolio::new(user)
        .decode_response(200, b"[]")
        .unwrap()
        .is_empty()
    );

    let equities = UserVaultEquities::new(user).encode_request().unwrap();
    assert_eq!(equities.weight(), 20);
    assert!(
      UserVaultEquities::new(user)
        .decode_response(200, b"[]")
        .unwrap()
        .is_empty()
    );

    let vd_no_user = VaultDetails::new(vault).encode_request().unwrap();
    assert_eq!(vd_no_user.weight(), 20);
    let vd_no_user_json: serde_json::Value =
      serde_json::from_slice(vd_no_user.body_bytes()).unwrap();
    assert_eq!(vd_no_user_json["type"], "vaultDetails");
    assert!(vd_no_user_json.get("user").is_none());

    let vd_with_user = VaultDetails::with_user(vault, user)
      .encode_request()
      .unwrap();
    let vd_with_user_json: serde_json::Value =
      serde_json::from_slice(vd_with_user.body_bytes()).unwrap();
    assert_eq!(vd_with_user_json["type"], "vaultDetails");
    assert!(vd_with_user_json.get("user").is_some());
    assert!(
      VaultDetails::new(vault)
        .decode_response(200, b"null")
        .unwrap()
        .is_none()
    );

    for (req, expected_type) in [
      (
        Delegations::new(user).encode_request().unwrap(),
        "delegations",
      ),
      (
        DelegatorSummary::new(user).encode_request().unwrap(),
        "delegatorSummary",
      ),
      (
        DelegatorHistory::new(user).encode_request().unwrap(),
        "delegatorHistory",
      ),
      (
        DelegatorRewards::new(user).encode_request().unwrap(),
        "delegatorRewards",
      ),
      (
        BorrowLendUserState::new(user).encode_request().unwrap(),
        "borrowLendUserState",
      ),
    ] {
      assert_eq!(req.weight(), 20);
      assert_eq!(
        serde_json::from_slice::<serde_json::Value>(req.body_bytes()).unwrap()["type"],
        expected_type
      );
    }

    let reserve = BorrowLendReserveState::new(TokenIndex::new(0))
      .encode_request()
      .unwrap();
    assert_eq!(reserve.weight(), 20);
    assert_eq!(
      reserve.body().as_str().unwrap(),
      r#"{"type":"borrowLendReserveState","token":0}"#
    );
  }
}
