use alloy_primitives::{Address, B128};
use derive_more::{IsVariant, TryUnwrap, Unwrap};

use crate::info::{
  CandleInterval, OrderId, OrderLookupId, TimeRange, prediction::OutcomeId, spot::TokenIndex,
};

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
/// The body of the all borrow/lend reserve states request.
pub const ALL_BORROW_LEND_RESERVE_STATES_REQUEST_BODY: &str =
  r#"{"type":"allBorrowLendReserveStates"}"#;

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

/// Parameters for the `l2Book` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct L2BookRequest<'a> {
  coin: &'a str,
  n_sig_figs: Option<u8>,
  mantissa: Option<u8>,
}

impl<'a> L2BookRequest<'a> {
  /// Creates a new `l2Book` request for `coin` at full precision.
  #[inline(always)]
  pub const fn new(coin: &'a str) -> Self {
    Self {
      coin,
      n_sig_figs: None,
      mantissa: None,
    }
  }

  /// Creates a new `l2Book` request with explicit aggregation parts.
  #[inline(always)]
  pub const fn from_parts(coin: &'a str, n_sig_figs: Option<u8>, mantissa: Option<u8>) -> Self {
    Self {
      coin,
      n_sig_figs,
      mantissa,
    }
  }

  /// Sets the significant-figures aggregation level (`2`, `3`, `4`, or `5`).
  #[inline(always)]
  pub const fn with_n_sig_figs(mut self, n_sig_figs: u8) -> Self {
    self.n_sig_figs = Some(n_sig_figs);
    self
  }

  /// Sets the mantissa aggregation factor (`1`, `2`, or `5`; valid when `n_sig_figs == 5`).
  #[inline(always)]
  pub const fn with_mantissa(mut self, mantissa: u8) -> Self {
    self.mantissa = Some(mantissa);
    self
  }

  /// Returns the requested market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &'a str {
    self.coin
  }

  /// Returns the optional significant-figures aggregation level.
  #[inline(always)]
  pub const fn n_sig_figs(&self) -> Option<u8> {
    self.n_sig_figs
  }

  /// Returns the optional mantissa aggregation factor.
  #[inline(always)]
  pub const fn mantissa(&self) -> Option<u8> {
    self.mantissa
  }
}

/// Parameters for the `candleSnapshot` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct CandleSnapshotRequest<'a> {
  coin: &'a str,
  interval: CandleInterval,
  range: TimeRange,
}

impl<'a> CandleSnapshotRequest<'a> {
  /// Creates a new `candleSnapshot` request for `coin` and `interval` over `range`.
  #[inline(always)]
  pub fn new(coin: &'a str, interval: CandleInterval, range: impl Into<TimeRange>) -> Self {
    Self {
      coin,
      interval,
      range: range.into(),
    }
  }

  /// Creates a new `candleSnapshot` request from a `const`-compatible [`TimeRange`].
  #[inline(always)]
  pub const fn from_range(coin: &'a str, interval: CandleInterval, range: TimeRange) -> Self {
    Self {
      coin,
      interval,
      range,
    }
  }

  /// Returns the requested market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &'a str {
    self.coin
  }

  /// Returns the requested candlestick interval.
  #[inline(always)]
  pub const fn interval(&self) -> CandleInterval {
    self.interval
  }

  /// Returns the requested time window.
  #[inline(always)]
  pub const fn range(&self) -> TimeRange {
    self.range
  }
}

/// Parameters for the `openOrders` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct OpenOrdersRequest<'a> {
  user: Address,
  dex: Option<&'a str>,
}

impl<'a> OpenOrdersRequest<'a> {
  /// Creates a new `openOrders` request for `user` on the default DEX (including spot).
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self { user, dex: None }
  }

  /// Creates a new `openOrders` request for `user` scoped to a HIP-3 DEX name.
  #[inline(always)]
  pub const fn with_dex(user: Address, dex: &'a str) -> Self {
    Self {
      user,
      dex: Some(dex),
    }
  }

  /// Creates a new `openOrders` request with an optional HIP-3 DEX name.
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

/// Parameters for the `frontendOpenOrders` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct FrontendOpenOrdersRequest<'a> {
  user: Address,
  dex: Option<&'a str>,
}

impl<'a> FrontendOpenOrdersRequest<'a> {
  /// Creates a new `frontendOpenOrders` request for `user` on the default DEX (including spot).
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self { user, dex: None }
  }

  /// Creates a new `frontendOpenOrders` request for `user` scoped to a HIP-3 DEX name.
  #[inline(always)]
  pub const fn with_dex(user: Address, dex: &'a str) -> Self {
    Self {
      user,
      dex: Some(dex),
    }
  }

  /// Creates a new `frontendOpenOrders` request with an optional HIP-3 DEX name.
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

/// Parameters for the `orderStatus` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct OrderStatusRequest {
  user: Address,
  oid: OrderLookupId,
}

impl OrderStatusRequest {
  /// Creates a new `orderStatus` request for `user` and an [`OrderLookupId`] (`oid` or `cloid`).
  #[inline(always)]
  pub fn new(user: Address, oid: impl Into<OrderLookupId>) -> Self {
    Self {
      user,
      oid: oid.into(),
    }
  }

  /// Creates a new `orderStatus` request querying by exchange-assigned numeric [`OrderId`].
  #[inline(always)]
  pub const fn by_oid(user: Address, oid: OrderId) -> Self {
    Self {
      user,
      oid: OrderLookupId::Oid(oid),
    }
  }

  /// Creates a new `orderStatus` request querying by 16-byte client order ID (`cloid`).
  #[inline(always)]
  pub const fn by_cloid(user: Address, cloid: B128) -> Self {
    Self {
      user,
      oid: OrderLookupId::Cloid(cloid),
    }
  }

  /// Returns the requested user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the target order identifier (`oid` or `cloid`).
  #[inline(always)]
  pub const fn oid(&self) -> OrderLookupId {
    self.oid
  }
}

/// Parameters for the `userFills` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct UserFillsRequest {
  user: Address,
  aggregate_by_time: Option<bool>,
}

impl UserFillsRequest {
  /// Creates a new `userFills` request for `user` without time aggregation override.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self {
      user,
      aggregate_by_time: None,
    }
  }

  /// Creates a new `userFills` request with explicit parts.
  #[inline(always)]
  pub const fn from_parts(user: Address, aggregate_by_time: Option<bool>) -> Self {
    Self {
      user,
      aggregate_by_time,
    }
  }

  /// Controls whether partial fills occurring at the same timestamp are aggregated.
  #[inline(always)]
  pub const fn with_aggregate_by_time(mut self, aggregate_by_time: bool) -> Self {
    self.aggregate_by_time = Some(aggregate_by_time);
    self
  }

  /// Returns the requested user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the optional `aggregateByTime` flag.
  #[inline(always)]
  pub const fn aggregate_by_time(&self) -> Option<bool> {
    self.aggregate_by_time
  }
}

/// Parameters for the `userFillsByTime` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct UserFillsByTimeRequest {
  user: Address,
  range: TimeRange,
  aggregate_by_time: Option<bool>,
  reversed: Option<bool>,
}

impl UserFillsByTimeRequest {
  /// Creates a new `userFillsByTime` request for `user` over `range`.
  #[inline(always)]
  pub fn new(user: Address, range: impl Into<TimeRange>) -> Self {
    Self {
      user,
      range: range.into(),
      aggregate_by_time: None,
      reversed: None,
    }
  }

  /// Creates a new `userFillsByTime` request from a `const`-compatible [`TimeRange`].
  #[inline(always)]
  pub const fn from_range(user: Address, range: TimeRange) -> Self {
    Self {
      user,
      range,
      aggregate_by_time: None,
      reversed: None,
    }
  }

  /// Controls whether partial fills occurring at the same timestamp are aggregated.
  #[inline(always)]
  pub const fn with_aggregate_by_time(mut self, aggregate_by_time: bool) -> Self {
    self.aggregate_by_time = Some(aggregate_by_time);
    self
  }

  /// Controls whether fills are returned in reverse chronological order.
  #[inline(always)]
  pub const fn with_reversed(mut self, reversed: bool) -> Self {
    self.reversed = Some(reversed);
    self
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

  /// Returns the optional `aggregateByTime` flag.
  #[inline(always)]
  pub const fn aggregate_by_time(&self) -> Option<bool> {
    self.aggregate_by_time
  }

  /// Returns the optional `reversed` flag.
  #[inline(always)]
  pub const fn reversed(&self) -> Option<bool> {
    self.reversed
  }
}

/// Parameters for the `activeAssetData` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct ActiveAssetDataRequest<'a> {
  user: Address,
  coin: &'a str,
}

impl<'a> ActiveAssetDataRequest<'a> {
  /// Creates a new `activeAssetData` request for `user` and perpetual market `coin`.
  #[inline(always)]
  pub const fn new(user: Address, coin: &'a str) -> Self {
    Self { user, coin }
  }

  /// Returns the requested user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the requested perpetual market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &'a str {
    self.coin
  }
}

/// Parameters for the `maxBuilderFee` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct MaxBuilderFeeRequest {
  user: Address,
  builder: Address,
}

impl MaxBuilderFeeRequest {
  /// Creates a new `maxBuilderFee` request for `user` and `builder`.
  #[inline(always)]
  pub const fn new(user: Address, builder: Address) -> Self {
    Self { user, builder }
  }

  /// Returns the queried user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the queried builder address.
  #[inline(always)]
  pub const fn builder(&self) -> &Address {
    &self.builder
  }
}

/// Parameters for the `vaultDetails` info request.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct VaultDetailsRequest {
  vault_address: Address,
  user: Option<Address>,
}

impl VaultDetailsRequest {
  /// Creates a new `vaultDetails` request for `vault_address` without a user filter.
  #[inline(always)]
  pub const fn new(vault_address: Address) -> Self {
    Self {
      vault_address,
      user: None,
    }
  }

  /// Creates a new `vaultDetails` request for `vault_address` including `user`'s follower state.
  #[inline(always)]
  pub const fn with_user(vault_address: Address, user: Address) -> Self {
    Self {
      vault_address,
      user: Some(user),
    }
  }

  /// Creates a new `vaultDetails` request with explicit parts.
  #[inline(always)]
  pub const fn from_parts(vault_address: Address, user: Option<Address>) -> Self {
    Self {
      vault_address,
      user,
    }
  }

  /// Returns the queried vault address.
  #[inline(always)]
  pub const fn vault_address(&self) -> &Address {
    &self.vault_address
  }

  /// Returns the optional user address whose follower state should be included.
  #[inline(always)]
  pub const fn user(&self) -> Option<&Address> {
    self.user.as_ref()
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
  /// Retrieves a user's active trading parameters for a perpetual market (`"activeAssetData"`).
  ActiveAssetData(ActiveAssetDataRequest<'a>),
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
  /// Retrieves an aggregated L2 order book snapshot for a coin (`"l2Book"`).
  L2Book(L2BookRequest<'a>),
  /// Retrieves OHLCV candlestick bars for a coin and interval (`"candleSnapshot"`).
  CandleSnapshot(CandleSnapshotRequest<'a>),
  /// Retrieves a user's open orders (`"openOrders"`).
  OpenOrders(OpenOrdersRequest<'a>),
  /// Retrieves a user's open orders with frontend metadata (`"frontendOpenOrders"`).
  FrontendOpenOrders(FrontendOpenOrdersRequest<'a>),
  /// Retrieves a user's historical orders (`"historicalOrders"`).
  HistoricalOrders(Address),
  /// Queries the status of an individual order by `oid` or `cloid` (`"orderStatus"`).
  OrderStatus(OrderStatusRequest),
  /// Retrieves a user's recent trade fills (`"userFills"`).
  UserFills(UserFillsRequest),
  /// Retrieves a user's trade fills within a time range (`"userFillsByTime"`).
  UserFillsByTime(UserFillsByTimeRequest),
  /// Retrieves a user's individual TWAP slice fills (`"userTwapSliceFills"`).
  UserTwapSliceFills(Address),
  /// Queries a user's API rate-limit budget and usage (`"userRateLimit"`).
  UserRateLimit(Address),
  /// Queries the account role classification for an address (`"userRole"`).
  UserRole(Address),
  /// Queries a user's fee rates, volume history, schedule, and discounts (`"userFees"`).
  UserFees(Address),
  /// Queries a user's account abstraction mode (`"userAbstraction"`).
  UserAbstraction(Address),
  /// Queries a user's legacy HIP-3 DEX abstraction state (`"userDexAbstraction"`).
  UserDexAbstraction(Address),
  /// Queries a user's approval states across HIP-3* venues (`"userStarState"`).
  UserStarState(Address),
  /// Queries the maximum builder fee approved by a user for a builder (`"maxBuilderFee"`).
  MaxBuilderFee(MaxBuilderFeeRequest),
  /// Queries the list of builder addresses approved by a user (`"approvedBuilders"`).
  ApprovedBuilders(Address),
  /// Retrieves a user's trading sub-accounts (`"subAccounts"`).
  SubAccounts(Address),
  /// Queries a user's referral information and builder rewards (`"referral"`).
  Referral(Address),
  /// Queries a user's historical portfolio account values, PnL, and volume (`"portfolio"`).
  Portfolio(Address),
  /// Retrieves a user's active equity deposits across vaults (`"userVaultEquities"`).
  UserVaultEquities(Address),
  /// Retrieves detailed metadata, performance history, and followers for a vault (`"vaultDetails"`).
  VaultDetails(VaultDetailsRequest),
  /// Queries a user's active staking delegations (`"delegations"`).
  Delegations(Address),
  /// Queries a user's staking balance summary (`"delegatorSummary"`).
  DelegatorSummary(Address),
  /// Queries a user's staking delegation/deposit/withdrawal history (`"delegatorHistory"`).
  DelegatorHistory(Address),
  /// Queries a user's historical staking rewards (`"delegatorRewards"`).
  DelegatorRewards(Address),
  /// Queries a user's borrow/lend positions and margin health (`"borrowLendUserState"`).
  BorrowLendUserState(Address),
  /// Queries the reserve state for a specific borrow/lend token (`"borrowLendReserveState"`).
  BorrowLendReserveState(TokenIndex),
  /// Queries reserve states for all borrow/lend tokens (`"allBorrowLendReserveStates"`).
  AllBorrowLendReserveStates,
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
      Self::ActiveAssetData(_) => "activeAssetData",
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
      Self::L2Book(_) => "l2Book",
      Self::CandleSnapshot(_) => "candleSnapshot",
      Self::OpenOrders(_) => "openOrders",
      Self::FrontendOpenOrders(_) => "frontendOpenOrders",
      Self::HistoricalOrders(_) => "historicalOrders",
      Self::OrderStatus(_) => "orderStatus",
      Self::UserFills(_) => "userFills",
      Self::UserFillsByTime(_) => "userFillsByTime",
      Self::UserTwapSliceFills(_) => "userTwapSliceFills",
      Self::UserRateLimit(_) => "userRateLimit",
      Self::UserRole(_) => "userRole",
      Self::UserFees(_) => "userFees",
      Self::UserAbstraction(_) => "userAbstraction",
      Self::UserDexAbstraction(_) => "userDexAbstraction",
      Self::UserStarState(_) => "userStarState",
      Self::MaxBuilderFee(_) => "maxBuilderFee",
      Self::ApprovedBuilders(_) => "approvedBuilders",
      Self::SubAccounts(_) => "subAccounts",
      Self::Referral(_) => "referral",
      Self::Portfolio(_) => "portfolio",
      Self::UserVaultEquities(_) => "userVaultEquities",
      Self::VaultDetails(_) => "vaultDetails",
      Self::Delegations(_) => "delegations",
      Self::DelegatorSummary(_) => "delegatorSummary",
      Self::DelegatorHistory(_) => "delegatorHistory",
      Self::DelegatorRewards(_) => "delegatorRewards",
      Self::BorrowLendUserState(_) => "borrowLendUserState",
      Self::BorrowLendReserveState(_) => "borrowLendReserveState",
      Self::AllBorrowLendReserveStates => "allBorrowLendReserveStates",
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
      Self::AllBorrowLendReserveStates => Some(ALL_BORROW_LEND_RESERVE_STATES_REQUEST_BODY),
      _ => None,
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Serialize, Serializer, ser::SerializeStruct};

  use super::{CandleSnapshotRequest, InfoRequest};

  struct CandleSnapshotPayload<'a> {
    req: CandleSnapshotRequest<'a>,
  }

  impl Serialize for CandleSnapshotPayload<'_> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let field_count = 3 + usize::from(self.req.range().end_time().is_some());
      let mut state = serializer.serialize_struct("CandleSnapshotReq", field_count)?;
      state.serialize_field("coin", self.req.coin())?;
      state.serialize_field("interval", &self.req.interval())?;
      state.serialize_field("startTime", &self.req.range().start_time().as_millisecond())?;
      if let Some(end_time) = self.req.range().end_time() {
        state.serialize_field("endTime", &end_time.as_millisecond())?;
      }
      state.end()
    }
  }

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
        Self::ActiveAssetData(req) => {
          let mut state = serializer.serialize_struct("InfoRequest", 3)?;
          state.serialize_field("type", "activeAssetData")?;
          state.serialize_field("user", req.user())?;
          state.serialize_field("coin", req.coin())?;
          state.end()
        }
        Self::L2Book(req) => {
          let field_count =
            2 + usize::from(req.n_sig_figs().is_some()) + usize::from(req.mantissa().is_some());
          let mut state = serializer.serialize_struct("InfoRequest", field_count)?;
          state.serialize_field("type", "l2Book")?;
          state.serialize_field("coin", req.coin())?;
          if let Some(n_sig_figs) = req.n_sig_figs() {
            state.serialize_field("nSigFigs", &n_sig_figs)?;
          }
          if let Some(mantissa) = req.mantissa() {
            state.serialize_field("mantissa", &mantissa)?;
          }
          state.end()
        }
        Self::CandleSnapshot(req) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "candleSnapshot")?;
          state.serialize_field("req", &CandleSnapshotPayload { req: *req })?;
          state.end()
        }
        Self::OpenOrders(req) => {
          let field_count = 2 + usize::from(req.dex().is_some());
          let mut state = serializer.serialize_struct("InfoRequest", field_count)?;
          state.serialize_field("type", "openOrders")?;
          state.serialize_field("user", req.user())?;
          if let Some(dex) = req.dex() {
            state.serialize_field("dex", dex)?;
          }
          state.end()
        }
        Self::FrontendOpenOrders(req) => {
          let field_count = 2 + usize::from(req.dex().is_some());
          let mut state = serializer.serialize_struct("InfoRequest", field_count)?;
          state.serialize_field("type", "frontendOpenOrders")?;
          state.serialize_field("user", req.user())?;
          if let Some(dex) = req.dex() {
            state.serialize_field("dex", dex)?;
          }
          state.end()
        }
        Self::HistoricalOrders(user) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "historicalOrders")?;
          state.serialize_field("user", user)?;
          state.end()
        }
        Self::OrderStatus(req) => {
          let mut state = serializer.serialize_struct("InfoRequest", 3)?;
          state.serialize_field("type", "orderStatus")?;
          state.serialize_field("user", req.user())?;
          state.serialize_field("oid", &req.oid())?;
          state.end()
        }
        Self::UserFills(req) => {
          let field_count = 2 + usize::from(req.aggregate_by_time().is_some());
          let mut state = serializer.serialize_struct("InfoRequest", field_count)?;
          state.serialize_field("type", "userFills")?;
          state.serialize_field("user", req.user())?;
          if let Some(aggregate_by_time) = req.aggregate_by_time() {
            state.serialize_field("aggregateByTime", &aggregate_by_time)?;
          }
          state.end()
        }
        Self::UserFillsByTime(req) => {
          let field_count = 3
            + usize::from(req.range().end_time().is_some())
            + usize::from(req.aggregate_by_time().is_some())
            + usize::from(req.reversed().is_some());
          let mut state = serializer.serialize_struct("InfoRequest", field_count)?;
          state.serialize_field("type", "userFillsByTime")?;
          state.serialize_field("user", req.user())?;
          state.serialize_field("startTime", &req.range().start_time().as_millisecond())?;
          if let Some(end_time) = req.range().end_time() {
            state.serialize_field("endTime", &end_time.as_millisecond())?;
          }
          if let Some(aggregate_by_time) = req.aggregate_by_time() {
            state.serialize_field("aggregateByTime", &aggregate_by_time)?;
          }
          if let Some(reversed) = req.reversed() {
            state.serialize_field("reversed", &reversed)?;
          }
          state.end()
        }
        Self::UserTwapSliceFills(user)
        | Self::UserRateLimit(user)
        | Self::UserRole(user)
        | Self::UserFees(user)
        | Self::UserAbstraction(user)
        | Self::UserDexAbstraction(user)
        | Self::UserStarState(user)
        | Self::ApprovedBuilders(user)
        | Self::SubAccounts(user)
        | Self::Referral(user)
        | Self::Portfolio(user)
        | Self::UserVaultEquities(user)
        | Self::Delegations(user)
        | Self::DelegatorSummary(user)
        | Self::DelegatorHistory(user)
        | Self::DelegatorRewards(user)
        | Self::BorrowLendUserState(user) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", self.request_type())?;
          state.serialize_field("user", user)?;
          state.end()
        }
        Self::MaxBuilderFee(req) => {
          let mut state = serializer.serialize_struct("InfoRequest", 3)?;
          state.serialize_field("type", "maxBuilderFee")?;
          state.serialize_field("user", req.user())?;
          state.serialize_field("builder", req.builder())?;
          state.end()
        }
        Self::VaultDetails(req) => {
          let field_count = 2 + usize::from(req.user().is_some());
          let mut state = serializer.serialize_struct("InfoRequest", field_count)?;
          state.serialize_field("type", "vaultDetails")?;
          state.serialize_field("vaultAddress", req.vault_address())?;
          if let Some(user) = req.user() {
            state.serialize_field("user", user)?;
          }
          state.end()
        }
        Self::BorrowLendReserveState(token) => {
          let mut state = serializer.serialize_struct("InfoRequest", 2)?;
          state.serialize_field("type", "borrowLendReserveState")?;
          state.serialize_field("token", token)?;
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
        | Self::AllMids(None)
        | Self::AllBorrowLendReserveStates => {
          let mut state = serializer.serialize_struct("InfoRequest", 1)?;
          state.serialize_field("type", self.request_type())?;
          state.end()
        }
      }
    }
  }
};
