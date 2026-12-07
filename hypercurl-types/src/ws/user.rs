use alloy_primitives::Address;
use derive_more::{Display, IsVariant, TryUnwrap, Unwrap};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{
  Decimal, ImmutableSlice,
  info::{
    BasicOpenOrder, FrontendOpenOrder, HistoricalOrder, LedgerUpdate, MarketIdentifier,
    NonFundingLedgerDelta, OrderId, OrderSide, OrderStatusKind, TwapId, TwapSliceFill, UserFill,
    perps::{self, PerpsMarketIdentifier},
    spot,
  },
};

/// User notification delivered on `"channel": "notification"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsNotification {
  notification: SmolStr,
}

impl WsNotification {
  /// Creates a new [`WsNotification`].
  #[inline(always)]
  pub fn new(notification: impl Into<SmolStr>) -> Self {
    Self {
      notification: notification.into(),
    }
  }

  /// Returns the notification text.
  #[inline(always)]
  pub fn notification(&self) -> &str {
    self.notification.as_str()
  }
}

/// User order status update delivered inside `"channel": "orderUpdates"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrder {
  order: BasicOpenOrder,
  status: OrderStatusKind,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  status_timestamp: Timestamp,
}

impl WsOrder {
  /// Returns the underlying order snapshot.
  #[inline(always)]
  pub const fn order(&self) -> &BasicOpenOrder {
    &self.order
  }

  /// Returns the current lifecycle status of the order.
  #[inline(always)]
  pub const fn status(&self) -> &OrderStatusKind {
    &self.status
  }

  /// Returns the UTC timestamp when this status was recorded.
  #[inline(always)]
  pub const fn status_timestamp(&self) -> Timestamp {
    self.status_timestamp
  }
}

/// User fills snapshot or streaming update delivered on `"channel": "userFills"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserFills {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  user: Address,
  fills: ImmutableSlice<UserFill>,
}

impl WsUserFills {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }

  /// Returns the raw optional `isSnapshot` wire flag.
  #[inline(always)]
  pub const fn is_snapshot_flag(&self) -> Option<bool> {
    self.is_snapshot
  }

  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the fills in this message.
  #[inline(always)]
  pub fn fills(&self) -> &[UserFill] {
    self.fills.as_ref()
  }
}

/// Single perpetual funding payment delivered inside `"channel": "userFundings"` and
/// [`WsUserEvent::Funding`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserFunding {
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  coin: PerpsMarketIdentifier,
  usdc: Decimal,
  szi: Decimal,
  funding_rate: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  n_samples: Option<u64>,
}

impl WsUserFunding {
  /// Returns the UTC funding settlement timestamp.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the perpetual market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &PerpsMarketIdentifier {
    &self.coin
  }

  /// Returns the net USDC funding payment (positive for received, negative for paid).
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }

  /// Returns the signed position size at settlement.
  #[inline(always)]
  pub const fn szi(&self) -> &Decimal {
    &self.szi
  }

  /// Returns the applied funding rate.
  #[inline(always)]
  pub const fn funding_rate(&self) -> &Decimal {
    &self.funding_rate
  }

  /// Returns the number of aggregated hourly samples when present.
  #[inline(always)]
  pub const fn n_samples(&self) -> Option<u64> {
    self.n_samples
  }
}

/// User funding snapshot or streaming update delivered on `"channel": "userFundings"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserFundings {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  user: Address,
  fundings: ImmutableSlice<WsUserFunding>,
}

impl WsUserFundings {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }

  /// Returns the raw optional `isSnapshot` wire flag.
  #[inline(always)]
  pub const fn is_snapshot_flag(&self) -> Option<bool> {
    self.is_snapshot
  }

  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the funding records in this message.
  #[inline(always)]
  pub fn fundings(&self) -> &[WsUserFunding] {
    self.fundings.as_ref()
  }
}

/// Non-funding ledger updates delivered on `"channel": "userNonFundingLedgerUpdates"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserNonFundingLedgerUpdates {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  user: Address,
  non_funding_ledger_updates: ImmutableSlice<LedgerUpdate<NonFundingLedgerDelta>>,
}

impl WsUserNonFundingLedgerUpdates {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }

  /// Returns the raw optional `isSnapshot` wire flag.
  #[inline(always)]
  pub const fn is_snapshot_flag(&self) -> Option<bool> {
    self.is_snapshot
  }

  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the non-funding ledger update entries in this message.
  #[inline(always)]
  pub fn updates(&self) -> &[LedgerUpdate<NonFundingLedgerDelta>] {
    self.non_funding_ledger_updates.as_ref()
  }
}

/// Liquidation summary delivered inside [`WsUserEvent::Liquidation`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsLiquidation {
  lid: u64,
  liquidator: Address,
  liquidated_user: Address,
  liquidated_ntl_pos: Decimal,
  liquidated_account_value: Decimal,
}

impl WsLiquidation {
  /// Returns the liquidation ID (`lid`).
  #[inline(always)]
  pub const fn lid(&self) -> u64 {
    self.lid
  }

  /// Returns the liquidator address.
  #[inline(always)]
  pub const fn liquidator(&self) -> Address {
    self.liquidator
  }

  /// Returns the liquidated user address.
  #[inline(always)]
  pub const fn liquidated_user(&self) -> Address {
    self.liquidated_user
  }

  /// Returns the liquidated notional position value.
  #[inline(always)]
  pub const fn liquidated_ntl_pos(&self) -> &Decimal {
    &self.liquidated_ntl_pos
  }

  /// Returns the liquidated account value.
  #[inline(always)]
  pub const fn liquidated_account_value(&self) -> &Decimal {
    &self.liquidated_account_value
  }
}

/// Exchange-initiated order cancellation delivered inside [`WsUserEvent::NonUserCancel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsNonUserCancel {
  coin: MarketIdentifier,
  oid: OrderId,
}

impl WsNonUserCancel {
  /// Returns the market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the canceled order ID.
  #[inline(always)]
  pub const fn oid(&self) -> OrderId {
    self.oid
  }
}

/// Non-order user event delivered on `"channel": "user"` (from `userEvents` subscription).
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum WsUserEvent {
  /// One or more executed fills (`"fills"`).
  Fills(ImmutableSlice<UserFill>),
  /// A funding payment (`"funding"`).
  Funding(WsUserFunding),
  /// A liquidation event (`"liquidation"`).
  Liquidation(WsLiquidation),
  /// Exchange-initiated cancellations (`"nonUserCancel"`).
  NonUserCancel(ImmutableSlice<WsNonUserCancel>),
}

/// Single-DEX perpetual clearinghouse state delivered on `"channel": "clearinghouseState"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsClearinghouseState {
  dex: SmolStr,
  user: Address,
  clearinghouse_state: perps::ClearinghouseState,
}

impl WsClearinghouseState {
  /// Returns the perpetual DEX name (empty string for the native DEX).
  #[inline(always)]
  pub fn dex(&self) -> &str {
    self.dex.as_str()
  }

  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the perpetual clearinghouse state.
  #[inline(always)]
  pub const fn clearinghouse_state(&self) -> &perps::ClearinghouseState {
    &self.clearinghouse_state
  }
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[dex, clearinghouseState]` tuple entry inside [`WsAllDexsClearinghouseState`].
    DexClearinghouseState {
      dex: SmolStr => "perpetual DEX name (empty string for the native DEX)",
      state: perps::ClearinghouseState => "perpetual clearinghouse state for this DEX",
    }
  ),
);

/// Multi-DEX perpetual clearinghouse state delivered on `"channel": "allDexsClearinghouseState"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAllDexsClearinghouseState {
  user: Address,
  clearinghouse_states: ImmutableSlice<DexClearinghouseState>,
}

impl WsAllDexsClearinghouseState {
  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the `[dex, state]` entries across all perpetual DEXs.
  #[inline(always)]
  pub fn clearinghouse_states(&self) -> &[DexClearinghouseState] {
    self.clearinghouse_states.as_ref()
  }
}

/// Open orders stream delivered on `"channel": "openOrders"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOpenOrders {
  dex: SmolStr,
  user: Address,
  orders: ImmutableSlice<FrontendOpenOrder>,
}

impl WsOpenOrders {
  /// Returns the perpetual DEX name (empty string for the native DEX).
  #[inline(always)]
  pub fn dex(&self) -> &str {
    self.dex.as_str()
  }

  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the currently open orders.
  #[inline(always)]
  pub fn orders(&self) -> &[FrontendOpenOrder] {
    self.orders.as_ref()
  }
}

/// Spot clearinghouse state delivered on `"channel": "spotState"`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSpotState {
  user: Address,
  spot_state: spot::ClearinghouseState,
}

impl WsSpotState {
  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the user's spot clearinghouse state.
  #[inline(always)]
  pub const fn spot_state(&self) -> &spot::ClearinghouseState {
    &self.spot_state
  }
}

/// Historical order stream delivered on `"channel": "userHistoricalOrders"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserHistoricalOrders {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  user: Address,
  order_history: ImmutableSlice<HistoricalOrder>,
}

impl WsUserHistoricalOrders {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }

  /// Returns the raw optional `isSnapshot` wire flag.
  #[inline(always)]
  pub const fn is_snapshot_flag(&self) -> Option<bool> {
    self.is_snapshot
  }

  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the historical order records.
  #[inline(always)]
  pub fn order_history(&self) -> &[HistoricalOrder] {
    self.order_history.as_ref()
  }
}

/// Active or historical TWAP order state delivered inside `twapStates` and `userTwapHistory`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapState {
  coin: MarketIdentifier,
  user: Address,
  side: OrderSide,
  sz: Decimal,
  executed_sz: Decimal,
  executed_ntl: Decimal,
  minutes: u64,
  reduce_only: bool,
  randomize: bool,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  timestamp: Timestamp,
}

impl TwapState {
  /// Returns the market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the owning user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the TWAP order side (`"B"` or `"A"`).
  #[inline(always)]
  pub const fn side(&self) -> OrderSide {
    self.side
  }

  /// Returns the total target TWAP size.
  #[inline(always)]
  pub const fn sz(&self) -> &Decimal {
    &self.sz
  }

  /// Returns the cumulative executed size.
  #[inline(always)]
  pub const fn executed_sz(&self) -> &Decimal {
    &self.executed_sz
  }

  /// Returns the cumulative executed notional value.
  #[inline(always)]
  pub const fn executed_ntl(&self) -> &Decimal {
    &self.executed_ntl
  }

  /// Returns the configured TWAP duration in minutes.
  #[inline(always)]
  pub const fn minutes(&self) -> u64 {
    self.minutes
  }

  /// Returns `true` if the TWAP is reduce-only.
  #[inline(always)]
  pub const fn reduce_only(&self) -> bool {
    self.reduce_only
  }

  /// Returns `true` if slice timing/sizing is randomized.
  #[inline(always)]
  pub const fn randomize(&self) -> bool {
    self.randomize
  }

  /// Returns the UTC creation timestamp of the TWAP order.
  #[inline(always)]
  pub const fn timestamp(&self) -> Timestamp {
    self.timestamp
  }
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[twapId, TwapState]` tuple entry inside [`WsTwapStates`].
    TwapStateEntry {
      @copy twap_id: TwapId => "TWAP order identifier",
      state: TwapState => "active TWAP order state",
    }
  ),
);

/// Active TWAP states delivered on `"channel": "twapStates"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTwapStates {
  dex: SmolStr,
  user: Address,
  states: ImmutableSlice<TwapStateEntry>,
}

impl WsTwapStates {
  /// Returns the perpetual DEX name (empty string for the native DEX).
  #[inline(always)]
  pub fn dex(&self) -> &str {
    self.dex.as_str()
  }

  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the active `[twap_id, state]` entries.
  #[inline(always)]
  pub fn states(&self) -> &[TwapStateEntry] {
    self.states.as_ref()
  }
}

/// Lifecycle status tag inside [`TwapStatus`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap, Display)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum TwapStatusKind {
  /// TWAP is waiting for its trigger price before activating (`"waitingForTrigger"`).
  WaitingForTrigger,
  /// TWAP activated (`"activated"`).
  Activated,
  /// TWAP canceled/terminated (`"terminated"`).
  Terminated,
  /// TWAP stopped (`"stopped"`).
  Stopped,
  /// TWAP completed (`"finished"`).
  Finished,
  /// TWAP failed with an error (`"error"`).
  Error,
  /// A TWAP status string not yet explicitly modeled by this crate.
  Other(SmolStr),
}

impl TwapStatusKind {
  /// Returns the wire-format TWAP status string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::WaitingForTrigger => "waitingForTrigger",
      Self::Activated => "activated",
      Self::Terminated => "terminated",
      Self::Stopped => "stopped",
      Self::Finished => "finished",
      Self::Error => "error",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "waitingForTrigger" => Self::WaitingForTrigger,
      "activated" => Self::Activated,
      "terminated" => Self::Terminated,
      "stopped" => Self::Stopped,
      "finished" => Self::Finished,
      "error" => Self::Error,
      _ => Self::Other(src.into()),
    }
  }
}

crate::info::open_str_enum_impls!(TwapStatusKind, "a TWAP status string");

/// Status detail attached to a [`WsTwapHistory`] record.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapStatus {
  status: TwapStatusKind,
  description: SmolStr,
}

impl TwapStatus {
  /// Returns the TWAP status kind.
  #[inline(always)]
  pub const fn status(&self) -> &TwapStatusKind {
    &self.status
  }

  /// Returns the status description string.
  #[inline(always)]
  pub fn description(&self) -> &str {
    self.description.as_str()
  }
}

/// Single TWAP history transition delivered inside [`WsUserTwapHistory`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTwapHistory {
  state: TwapState,
  status: TwapStatus,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_seconds")
  )]
  time: Timestamp,
}

impl WsTwapHistory {
  /// Returns the TWAP order state snapshot.
  #[inline(always)]
  pub const fn state(&self) -> &TwapState {
    &self.state
  }

  /// Returns the TWAP status transition.
  #[inline(always)]
  pub const fn status(&self) -> &TwapStatus {
    &self.status
  }

  /// Returns the UTC timestamp of the history transition (encoded as Unix seconds on the wire,
  /// unlike [`TwapState::timestamp`] which uses Unix milliseconds).
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }
}

/// User TWAP history stream delivered on `"channel": "userTwapHistory"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserTwapHistory {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  user: Address,
  history: ImmutableSlice<WsTwapHistory>,
}

impl WsUserTwapHistory {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }

  /// Returns the raw optional `isSnapshot` wire flag.
  #[inline(always)]
  pub const fn is_snapshot_flag(&self) -> Option<bool> {
    self.is_snapshot
  }

  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the TWAP history entries.
  #[inline(always)]
  pub fn history(&self) -> &[WsTwapHistory] {
    self.history.as_ref()
  }
}

/// User TWAP slice fills delivered on `"channel": "userTwapSliceFills"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserTwapSliceFills {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  user: Address,
  twap_slice_fills: ImmutableSlice<TwapSliceFill>,
}

impl WsUserTwapSliceFills {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }

  /// Returns the raw optional `isSnapshot` wire flag.
  #[inline(always)]
  pub const fn is_snapshot_flag(&self) -> Option<bool> {
    self.is_snapshot
  }

  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the TWAP slice fill records.
  #[inline(always)]
  pub fn twap_slice_fills(&self) -> &[TwapSliceFill] {
    self.twap_slice_fills.as_ref()
  }
}

/// Leading vault entry inside [`WsPerpDexState`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsLeadingVault {
  address: Address,
  name: SmolStr,
}

impl WsLeadingVault {
  /// Returns the vault address.
  #[inline(always)]
  pub const fn address(&self) -> Address {
    self.address
  }

  /// Returns the vault display name.
  #[inline(always)]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }
}

/// Per-DEX summary inside [`WsWebData3`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsPerpDexState {
  total_vault_equity: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  perps_at_open_interest_cap: Option<ImmutableSlice<PerpsMarketIdentifier>>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  leading_vaults: Option<ImmutableSlice<WsLeadingVault>>,
}

impl WsPerpDexState {
  /// Returns total vault equity in USD for this DEX.
  #[inline(always)]
  pub const fn total_vault_equity(&self) -> &Decimal {
    &self.total_vault_equity
  }

  /// Returns perpetual markets currently at their open interest cap, if present.
  #[inline(always)]
  pub fn perps_at_open_interest_cap(&self) -> Option<&[PerpsMarketIdentifier]> {
    self.perps_at_open_interest_cap.as_deref()
  }

  /// Returns vaults led by this user on this DEX, if present.
  #[inline(always)]
  pub fn leading_vaults(&self) -> Option<&[WsLeadingVault]> {
    self.leading_vaults.as_deref()
  }
}

/// User account summary inside [`WsWebData3`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsWebData3UserState {
  agent_address: Option<Address>,
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde::optional_timestamp_millis")
  )]
  agent_valid_until: Option<Timestamp>,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  server_time: Timestamp,
  cum_ledger: Decimal,
  is_vault: bool,
  user: Address,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  opt_out_of_spot_dusting: Option<bool>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  dex_abstraction_enabled: Option<bool>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  abstraction: Option<crate::info::UserAbstraction>,
}

impl WsWebData3UserState {
  /// Returns the authorized API agent wallet address, if any.
  #[inline(always)]
  pub const fn agent_address(&self) -> Option<Address> {
    self.agent_address
  }

  /// Returns the UTC expiry timestamp of the agent authorization, if any.
  #[inline(always)]
  pub const fn agent_valid_until(&self) -> Option<Timestamp> {
    self.agent_valid_until
  }

  /// Returns the server UTC timestamp.
  #[inline(always)]
  pub const fn server_time(&self) -> Timestamp {
    self.server_time
  }

  /// Returns the cumulative ledger net deposits/withdrawals in USD.
  #[inline(always)]
  pub const fn cum_ledger(&self) -> &Decimal {
    &self.cum_ledger
  }

  /// Returns `true` if `user` is a vault address.
  #[inline(always)]
  pub const fn is_vault(&self) -> bool {
    self.is_vault
  }

  /// Returns the user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns whether spot dusting opt-out is set, if reported.
  #[inline(always)]
  pub const fn opt_out_of_spot_dusting(&self) -> Option<bool> {
    self.opt_out_of_spot_dusting
  }

  /// Returns whether DEX abstraction is enabled, if reported.
  #[inline(always)]
  pub const fn dex_abstraction_enabled(&self) -> Option<bool> {
    self.dex_abstraction_enabled
  }

  /// Returns the user abstraction mode, if reported.
  #[inline(always)]
  pub const fn abstraction(&self) -> Option<&crate::info::UserAbstraction> {
    self.abstraction.as_ref()
  }
}

/// Aggregate frontend user state delivered on `"channel": "webData3"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsWebData3 {
  user_state: WsWebData3UserState,
  perp_dex_states: ImmutableSlice<WsPerpDexState>,
}

impl WsWebData3 {
  /// Returns the user account summary.
  #[inline(always)]
  pub const fn user_state(&self) -> &WsWebData3UserState {
    &self.user_state
  }

  /// Returns per-DEX vault and OI-cap states.
  #[inline(always)]
  pub fn perp_dex_states(&self) -> &[WsPerpDexState] {
    self.perp_dex_states.as_ref()
  }
}
