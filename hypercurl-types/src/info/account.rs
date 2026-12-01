use alloy_primitives::Address;
use derive_more::{Display, From, IsVariant, TryUnwrap, Unwrap};
use jiff::{Timestamp, civil::Date};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{
  Decimal, ImmutableSlice,
  info::{perps, spot},
};

numeric_value!(
  BuilderFeeRate,
  u64,
  "Maximum approved builder fee rate in tenths of a basis point (e.g., `10` = 1 bps = `0.01%`)."
);

impl BuilderFeeRate {
  /// Returns the fee rate in tenths of a basis point.
  #[inline(always)]
  pub const fn as_tenths_of_bps(&self) -> u64 {
    self.0
  }
}

/// API rate-limit budget and usage summary returned by the `userRateLimit` info endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserRateLimit {
  cum_vlm: Decimal,
  n_requests_used: u64,
  n_requests_cap: u64,
  n_requests_surplus: u64,
}

impl UserRateLimit {
  /// Returns the cumulative trading volume used to determine the request cap.
  #[inline(always)]
  pub const fn cum_vlm(&self) -> &Decimal {
    &self.cum_vlm
  }

  /// Returns the number of requests used in the current tracking window.
  #[inline(always)]
  pub const fn n_requests_used(&self) -> u64 {
    self.n_requests_used
  }

  /// Returns the maximum number of requests allowed before rate limiting applies.
  #[inline(always)]
  pub const fn n_requests_cap(&self) -> u64 {
    self.n_requests_cap
  }

  /// Returns any surplus request allowance carried over for this user.
  #[inline(always)]
  pub const fn n_requests_surplus(&self) -> u64 {
    self.n_requests_surplus
  }
}

/// Payload for [`UserRole::Agent`] identifying the principal user account.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AgentRole {
  user: Address,
}

impl AgentRole {
  /// Creates a new [`AgentRole`] for the given principal user address.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self { user }
  }

  /// Returns the principal user account address represented by this agent wallet.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }
}

/// Payload for [`UserRole::SubAccount`] identifying the controlling master account.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountRole {
  master: Address,
}

impl SubAccountRole {
  /// Creates a new [`SubAccountRole`] for the given controlling master account address.
  #[inline(always)]
  pub const fn new(master: Address) -> Self {
    Self { master }
  }

  /// Returns the controlling master account address.
  #[inline(always)]
  pub const fn master(&self) -> &Address {
    &self.master
  }
}

/// Account classification returned by the `userRole` info endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum UserRole {
  /// Unrecognized address with no active ledger state (`{"role": "missing"}`).
  Missing,
  /// Standard user trading account (`{"role": "user"}`).
  User,
  /// API agent wallet authorized to sign actions on behalf of a principal user
  /// (`{"role": "agent", "data": {"user": "0x..."}}`).
  Agent(AgentRole),
  /// Protocol or user vault account (`{"role": "vault"}`).
  Vault,
  /// Trading sub-account belonging to a master account
  /// (`{"role": "subAccount", "data": {"master": "0x..."}}`).
  SubAccount(SubAccountRole),
}

impl UserRole {
  /// Returns the wire `"role"` discriminator string.
  #[inline(always)]
  pub const fn role_str(&self) -> &'static str {
    match self {
      Self::Missing => "missing",
      Self::User => "user",
      Self::Agent(_) => "agent",
      Self::Vault => "vault",
      Self::SubAccount(_) => "subAccount",
    }
  }

  /// Returns the principal user address if this role is [`UserRole::Agent`].
  #[inline(always)]
  pub const fn agent_user(&self) -> Option<&Address> {
    match self {
      Self::Agent(agent) => Some(agent.user()),
      _ => None,
    }
  }

  /// Returns the master account address if this role is [`UserRole::SubAccount`].
  #[inline(always)]
  pub const fn sub_account_master(&self) -> Option<&Address> {
    match self {
      Self::SubAccount(sub_account) => Some(sub_account.master()),
      _ => None,
    }
  }
}

/// Account abstraction / margin mode returned by the `userAbstraction` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum UserAbstraction {
  /// Default account mode (`"default"`).
  Default,
  /// Account abstraction disabled / manual mode (`"disabled"`).
  Disabled,
  /// Unified spot + perpetual cross-margin account (`"unifiedAccount"`).
  UnifiedAccount,
  /// Portfolio margin across eligible cross-margined assets (`"portfolioMargin"`).
  PortfolioMargin,
  /// Legacy HIP-3 DEX abstraction mode (`"dexAbstraction"`).
  DexAbstraction,
  /// An abstraction mode not yet explicitly modeled by this crate.
  Other(SmolStr),
}

impl UserAbstraction {
  /// Returns the wire-format abstraction mode string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Default => "default",
      Self::Disabled => "disabled",
      Self::UnifiedAccount => "unifiedAccount",
      Self::PortfolioMargin => "portfolioMargin",
      Self::DexAbstraction => "dexAbstraction",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "default" => Self::Default,
      "disabled" => Self::Disabled,
      "unifiedAccount" => Self::UnifiedAccount,
      "portfolioMargin" => Self::PortfolioMargin,
      "dexAbstraction" => Self::DexAbstraction,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(UserAbstraction, "a user abstraction mode string");

/// Daily trading volume entry inside [`UserFees`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DailyUserVolume {
  date: Date,
  user_cross: Decimal,
  user_add: Decimal,
  exchange: Decimal,
}

impl DailyUserVolume {
  /// Returns the UTC calendar date (`YYYY-MM-DD`).
  #[inline(always)]
  pub const fn date(&self) -> Date {
    self.date
  }

  /// Returns the user's taker (crossing) volume for the day.
  #[inline(always)]
  pub const fn user_cross(&self) -> &Decimal {
    &self.user_cross
  }

  /// Returns the user's maker (adding) volume for the day.
  #[inline(always)]
  pub const fn user_add(&self) -> &Decimal {
    &self.user_add
  }

  /// Returns total exchange-wide volume for the day.
  #[inline(always)]
  pub const fn exchange(&self) -> &Decimal {
    &self.exchange
  }
}

/// VIP volume-based fee tier entry inside [`FeeTiers`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VipFeeTier {
  ntl_cutoff: Decimal,
  cross: Decimal,
  add: Decimal,
  spot_cross: Decimal,
  spot_add: Decimal,
}

impl VipFeeTier {
  /// Returns the 14-day notional volume cutoff required for this tier.
  #[inline(always)]
  pub const fn ntl_cutoff(&self) -> &Decimal {
    &self.ntl_cutoff
  }

  /// Returns the perpetual taker fee rate for this tier.
  #[inline(always)]
  pub const fn cross(&self) -> &Decimal {
    &self.cross
  }

  /// Returns the perpetual maker fee rate for this tier.
  #[inline(always)]
  pub const fn add(&self) -> &Decimal {
    &self.add
  }

  /// Returns the spot taker fee rate for this tier.
  #[inline(always)]
  pub const fn spot_cross(&self) -> &Decimal {
    &self.spot_cross
  }

  /// Returns the spot maker fee rate for this tier.
  #[inline(always)]
  pub const fn spot_add(&self) -> &Decimal {
    &self.spot_add
  }
}

/// Market-maker rebate tier entry inside [`FeeTiers`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MakerFeeTier {
  maker_fraction_cutoff: Decimal,
  add: Decimal,
}

impl MakerFeeTier {
  /// Returns the minimum fraction of exchange maker volume required for this tier.
  #[inline(always)]
  pub const fn maker_fraction_cutoff(&self) -> &Decimal {
    &self.maker_fraction_cutoff
  }

  /// Returns the maker fee rate (negative values denote rebates).
  #[inline(always)]
  pub const fn add(&self) -> &Decimal {
    &self.add
  }
}

/// VIP and market-maker fee tier tables inside [`FeeSchedule`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FeeTiers {
  vip: ImmutableSlice<VipFeeTier>,
  mm: ImmutableSlice<MakerFeeTier>,
}

impl FeeTiers {
  /// Returns the VIP volume tiers as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn vip(&self) -> &ImmutableSlice<VipFeeTier> {
    &self.vip
  }

  /// Returns the VIP volume tiers as a slice.
  #[inline(always)]
  pub fn vip_ref(&self) -> &[VipFeeTier] {
    self.vip.as_ref()
  }

  /// Returns the market-maker tiers as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn mm(&self) -> &ImmutableSlice<MakerFeeTier> {
    &self.mm
  }

  /// Returns the market-maker tiers as a slice.
  #[inline(always)]
  pub fn mm_ref(&self) -> &[MakerFeeTier] {
    self.mm.as_ref()
  }
}

/// HYPE staking fee-discount tier entry.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StakingDiscountTier {
  bps_of_max_supply: Decimal,
  discount: Decimal,
}

impl StakingDiscountTier {
  /// Returns the staked HYPE threshold in basis points of max supply.
  #[inline(always)]
  pub const fn bps_of_max_supply(&self) -> &Decimal {
    &self.bps_of_max_supply
  }

  /// Returns the fractional fee discount granted at this tier (e.g., `0.3` = 30%).
  #[inline(always)]
  pub const fn discount(&self) -> &Decimal {
    &self.discount
  }
}

/// Protocol-wide base fee schedule and tier tables inside [`UserFees`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FeeSchedule {
  cross: Decimal,
  add: Decimal,
  spot_cross: Decimal,
  spot_add: Decimal,
  tiers: FeeTiers,
  referral_discount: Decimal,
  staking_discount_tiers: ImmutableSlice<StakingDiscountTier>,
}

impl FeeSchedule {
  /// Returns the base perpetual taker fee rate.
  #[inline(always)]
  pub const fn cross(&self) -> &Decimal {
    &self.cross
  }

  /// Returns the base perpetual maker fee rate.
  #[inline(always)]
  pub const fn add(&self) -> &Decimal {
    &self.add
  }

  /// Returns the base spot taker fee rate.
  #[inline(always)]
  pub const fn spot_cross(&self) -> &Decimal {
    &self.spot_cross
  }

  /// Returns the base spot maker fee rate.
  #[inline(always)]
  pub const fn spot_add(&self) -> &Decimal {
    &self.spot_add
  }

  /// Returns the VIP and market-maker tier tables.
  #[inline(always)]
  pub const fn tiers(&self) -> &FeeTiers {
    &self.tiers
  }

  /// Returns the standard referral fee discount rate.
  #[inline(always)]
  pub const fn referral_discount(&self) -> &Decimal {
    &self.referral_discount
  }

  /// Returns the staking discount tiers as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn staking_discount_tiers(&self) -> &ImmutableSlice<StakingDiscountTier> {
    &self.staking_discount_tiers
  }

  /// Returns the staking discount tiers as a slice.
  #[inline(always)]
  pub fn staking_discount_tiers_ref(&self) -> &[StakingDiscountTier] {
    self.staking_discount_tiers.as_ref()
  }
}

/// Payload for [`StakingLink::TradingUser`] identifying the linked staking account.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradingUserLink {
  staking_user: Address,
}

impl TradingUserLink {
  /// Creates a new [`TradingUserLink`] referencing the linked staking account.
  #[inline(always)]
  pub const fn new(staking_user: Address) -> Self {
    Self { staking_user }
  }

  /// Returns the linked staking account address.
  #[inline(always)]
  pub const fn staking_user(&self) -> &Address {
    &self.staking_user
  }
}

/// Payload for [`StakingLink::StakingUser`] listing the linked trading accounts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StakingUserLink {
  trading_users: ImmutableSlice<Address>,
}

impl StakingUserLink {
  /// Creates a new [`StakingUserLink`] referencing the linked trading accounts.
  #[inline(always)]
  pub const fn new(trading_users: ImmutableSlice<Address>) -> Self {
    Self { trading_users }
  }

  /// Returns the linked trading account addresses as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn trading_users(&self) -> &ImmutableSlice<Address> {
    &self.trading_users
  }

  /// Returns the linked trading account addresses as a slice.
  #[inline(always)]
  pub fn trading_users_ref(&self) -> &[Address] {
    self.trading_users.as_ref()
  }
}

/// Staking-to-trading account link reported inside [`UserFees`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum StakingLink {
  /// This address is a trading account linked to a staking account
  /// (`{"type": "tradingUser", "stakingUser": "0x..."}`).
  TradingUser(TradingUserLink),
  /// This address is a staking account linked to one or more trading accounts
  /// (`{"type": "stakingUser", "tradingUsers": ["0x..."]}`).
  StakingUser(StakingUserLink),
}

/// Complete user fee rates, volume history, schedule, and discounts returned by `userFees`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserFees {
  daily_user_vlm: ImmutableSlice<DailyUserVolume>,
  fee_schedule: FeeSchedule,
  user_cross_rate: Decimal,
  user_add_rate: Decimal,
  user_spot_cross_rate: Decimal,
  user_spot_add_rate: Decimal,
  active_referral_discount: Decimal,
  #[cfg_attr(feature = "serde", serde(default))]
  trial: Option<SmolStr>,
  fee_trial_escrow: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde::optional_timestamp_millis")
  )]
  next_trial_available_timestamp: Option<Timestamp>,
  #[cfg_attr(feature = "serde", serde(default))]
  staking_link: Option<StakingLink>,
  active_staking_discount: StakingDiscountTier,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fee_trial_reward: Option<Decimal>,
}

impl UserFees {
  /// Returns daily trading volume entries as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn daily_user_vlm(&self) -> &ImmutableSlice<DailyUserVolume> {
    &self.daily_user_vlm
  }

  /// Returns daily trading volume entries as a slice.
  #[inline(always)]
  pub fn daily_user_vlm_ref(&self) -> &[DailyUserVolume] {
    self.daily_user_vlm.as_ref()
  }

  /// Returns the protocol fee schedule and tier tables.
  #[inline(always)]
  pub const fn fee_schedule(&self) -> &FeeSchedule {
    &self.fee_schedule
  }

  /// Returns the user's effective perpetual taker fee rate.
  #[inline(always)]
  pub const fn user_cross_rate(&self) -> &Decimal {
    &self.user_cross_rate
  }

  /// Returns the user's effective perpetual maker fee rate.
  #[inline(always)]
  pub const fn user_add_rate(&self) -> &Decimal {
    &self.user_add_rate
  }

  /// Returns the user's effective spot taker fee rate.
  #[inline(always)]
  pub const fn user_spot_cross_rate(&self) -> &Decimal {
    &self.user_spot_cross_rate
  }

  /// Returns the user's effective spot maker fee rate.
  #[inline(always)]
  pub const fn user_spot_add_rate(&self) -> &Decimal {
    &self.user_spot_add_rate
  }

  /// Returns the user's currently active referral discount fraction.
  #[inline(always)]
  pub const fn active_referral_discount(&self) -> &Decimal {
    &self.active_referral_discount
  }

  /// Returns the active fee trial identifier, if any.
  #[inline(always)]
  pub const fn trial(&self) -> Option<&SmolStr> {
    self.trial.as_ref()
  }

  /// Returns the escrowed fee trial credit balance.
  #[inline(always)]
  pub const fn fee_trial_escrow(&self) -> &Decimal {
    &self.fee_trial_escrow
  }

  /// Returns the next UTC timestamp when a fee trial becomes available, if any.
  #[inline(always)]
  pub const fn next_trial_available_timestamp(&self) -> Option<Timestamp> {
    self.next_trial_available_timestamp
  }

  /// Returns the linked staking/trading account relationship, if any.
  #[inline(always)]
  pub const fn staking_link(&self) -> Option<&StakingLink> {
    self.staking_link.as_ref()
  }

  /// Returns the user's currently active staking discount tier.
  #[inline(always)]
  pub const fn active_staking_discount(&self) -> &StakingDiscountTier {
    &self.active_staking_discount
  }

  /// Returns accrued fee trial rewards, if reported.
  #[inline(always)]
  pub const fn fee_trial_reward(&self) -> Option<&Decimal> {
    self.fee_trial_reward.as_ref()
  }
}

/// Per-venue approval flags inside [`UserStarState`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DexStarPermissions {
  is_reduce_only: bool,
  is_backstop_liquidator_deposit_allowed: bool,
}

impl DexStarPermissions {
  /// Returns `true` if the user is restricted to reduce-only trading on this HIP-3* venue.
  #[inline(always)]
  pub const fn is_reduce_only(&self) -> bool {
    self.is_reduce_only
  }

  /// Returns `true` if the user is allowed to deposit/withdraw with the venue's backstop liquidator.
  #[inline(always)]
  pub const fn is_backstop_liquidator_deposit_allowed(&self) -> bool {
    self.is_backstop_liquidator_deposit_allowed
  }
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[dex, state]` entry inside [`UserStarState::dex_to_state`].
    DexStarStateEntry {
      dex: perps::DexName => "HIP-3* DEX name",
      @option state: DexStarPermissions => "user approval permissions on the DEX",
    }
  ),
);

/// User approval state across HIP-3* venues returned by `userStarState`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserStarState {
  dex_to_state: ImmutableSlice<DexStarStateEntry>,
}

impl UserStarState {
  /// Returns the per-DEX approval states as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn dex_to_state(&self) -> &ImmutableSlice<DexStarStateEntry> {
    &self.dex_to_state
  }

  /// Returns the per-DEX approval states as a slice.
  #[inline(always)]
  pub fn dex_to_state_ref(&self) -> &[DexStarStateEntry] {
    self.dex_to_state.as_ref()
  }
}

/// Sub-account summary and clearinghouse states returned by `subAccounts`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccount {
  name: SmolStr,
  sub_account_user: Address,
  master: Address,
  clearinghouse_state: perps::ClearinghouseState,
  spot_state: spot::ClearinghouseState,
}

impl SubAccount {
  /// Returns the sub-account display name.
  #[inline(always)]
  pub const fn name(&self) -> &SmolStr {
    &self.name
  }

  /// Returns the sub-account display name as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the sub-account's L1 address.
  #[inline(always)]
  pub const fn sub_account_user(&self) -> &Address {
    &self.sub_account_user
  }

  /// Returns the controlling master account address.
  #[inline(always)]
  pub const fn master(&self) -> &Address {
    &self.master
  }

  /// Returns the sub-account's perpetual clearinghouse state.
  #[inline(always)]
  pub const fn clearinghouse_state(&self) -> &perps::ClearinghouseState {
    &self.clearinghouse_state
  }

  /// Returns the sub-account's spot clearinghouse state.
  #[inline(always)]
  pub const fn spot_state(&self) -> &spot::ClearinghouseState {
    &self.spot_state
  }
}

/// Referrer attribution details inside [`ReferralInfo::referred_by`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferredBy {
  referrer: Address,
  code: SmolStr,
}

impl ReferredBy {
  /// Returns the referrer's wallet address.
  #[inline(always)]
  pub const fn referrer(&self) -> &Address {
    &self.referrer
  }

  /// Returns the referral code used.
  #[inline(always)]
  pub const fn code(&self) -> &SmolStr {
    &self.code
  }

  /// Returns the referral code as a string slice.
  #[inline(always)]
  pub fn code_ref(&self) -> &str {
    self.code.as_str()
  }
}

/// Per-referee performance summary inside [`ReferrerState::Ready`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferredUserState {
  cum_vlm: Decimal,
  cum_rewarded_fees_since_referred: Decimal,
  cum_fees_rewarded_to_referrer: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time_joined: Timestamp,
  user: Address,
}

impl ReferredUserState {
  /// Returns the referred user's cumulative volume.
  #[inline(always)]
  pub const fn cum_vlm(&self) -> &Decimal {
    &self.cum_vlm
  }

  /// Returns cumulative fees generated by the referred user eligible for rewards.
  #[inline(always)]
  pub const fn cum_rewarded_fees_since_referred(&self) -> &Decimal {
    &self.cum_rewarded_fees_since_referred
  }

  /// Returns cumulative fees rewarded to the referrer from this user.
  #[inline(always)]
  pub const fn cum_fees_rewarded_to_referrer(&self) -> &Decimal {
    &self.cum_fees_rewarded_to_referrer
  }

  /// Returns the UTC timestamp when the user joined via the referral code.
  #[inline(always)]
  pub const fn time_joined(&self) -> Timestamp {
    self.time_joined
  }

  /// Returns the referred user's address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }
}

/// Payload for [`ReferrerState::Ready`] carrying the user's referral code and referee states.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReadyReferrerState {
  code: SmolStr,
  referral_states: ImmutableSlice<ReferredUserState>,
}

impl ReadyReferrerState {
  /// Returns the user's referral code.
  #[inline(always)]
  pub const fn code(&self) -> &SmolStr {
    &self.code
  }

  /// Returns the user's referral code as a string slice.
  #[inline(always)]
  pub fn code_ref(&self) -> &str {
    self.code.as_str()
  }

  /// Returns per-referee statistics as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn referral_states(&self) -> &ImmutableSlice<ReferredUserState> {
    &self.referral_states
  }

  /// Returns per-referee statistics as a slice.
  #[inline(always)]
  pub fn referral_states_ref(&self) -> &[ReferredUserState] {
    self.referral_states.as_ref()
  }
}

/// Payload for [`ReferrerState::NeedToTrade`] carrying the remaining volume requirement.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct NeedToTradeReferrerState {
  required: Decimal,
}

impl NeedToTradeReferrerState {
  /// Creates a new [`NeedToTradeReferrerState`] with the required remaining volume.
  #[inline(always)]
  pub const fn new(required: Decimal) -> Self {
    Self { required }
  }

  /// Returns the required cumulative trading volume remaining.
  #[inline(always)]
  pub const fn required(&self) -> &Decimal {
    &self.required
  }
}

/// Referrer eligibility and code state inside [`ReferralInfo`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum ReferrerState {
  /// The user has an active referral code (`{"stage": "ready", "data": {...}}`).
  Ready(ReadyReferrerState),
  /// The user meets volume requirements and can create a referral code (`{"stage": "needToCreateCode"}`).
  NeedToCreateCode,
  /// The user needs additional trading volume before creating a referral code
  /// (`{"stage": "needToTrade", "data": {"required": "..."}}`).
  NeedToTrade(NeedToTradeReferrerState),
  /// Referral code creation/program is disabled for this user (`{"stage": "disabled"}`).
  Disabled,
}

/// Historical referral reward entry inside [`ReferralInfo::reward_history`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralRewardHistoryEntry {
  earned: Decimal,
  vlm: Decimal,
  referral_vlm: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
}

impl ReferralRewardHistoryEntry {
  /// Returns the reward amount earned.
  #[inline(always)]
  pub const fn earned(&self) -> &Decimal {
    &self.earned
  }

  /// Returns the user's trading volume for the period.
  #[inline(always)]
  pub const fn vlm(&self) -> &Decimal {
    &self.vlm
  }

  /// Returns the referral trading volume for the period.
  #[inline(always)]
  pub const fn referral_vlm(&self) -> &Decimal {
    &self.referral_vlm
  }

  /// Returns the UTC timestamp of the reward entry.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }
}

/// Per-token referral and builder reward state inside [`ReferralInfo::token_to_state`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralTokenState {
  cum_vlm: Decimal,
  unclaimed_rewards: Decimal,
  claimed_rewards: Decimal,
  builder_rewards: Decimal,
}

impl ReferralTokenState {
  /// Returns cumulative trading volume denominated in this token.
  #[inline(always)]
  pub const fn cum_vlm(&self) -> &Decimal {
    &self.cum_vlm
  }

  /// Returns unclaimed referral/builder rewards for this token.
  #[inline(always)]
  pub const fn unclaimed_rewards(&self) -> &Decimal {
    &self.unclaimed_rewards
  }

  /// Returns previously claimed rewards for this token.
  #[inline(always)]
  pub const fn claimed_rewards(&self) -> &Decimal {
    &self.claimed_rewards
  }

  /// Returns builder rewards accrued for this token.
  #[inline(always)]
  pub const fn builder_rewards(&self) -> &Decimal {
    &self.builder_rewards
  }
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[tokenIndex, state]` entry inside [`ReferralInfo::token_to_state`].
    ReferralTokenStateEntry {
      @copy token: spot::TokenIndex => "spot token index",
      state: ReferralTokenState => "referral and builder reward state for the token",
    }
  ),
);

/// User referral and builder reward summary returned by the `referral` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralInfo {
  #[cfg_attr(feature = "serde", serde(default))]
  referred_by: Option<ReferredBy>,
  cum_vlm: Decimal,
  unclaimed_rewards: Decimal,
  claimed_rewards: Decimal,
  builder_rewards: Decimal,
  referrer_state: ReferrerState,
  reward_history: ImmutableSlice<ReferralRewardHistoryEntry>,
  #[cfg_attr(feature = "serde", serde(default))]
  token_to_state: ImmutableSlice<ReferralTokenStateEntry>,
}

impl ReferralInfo {
  /// Returns the referrer attribution if the user was referred.
  #[inline(always)]
  pub const fn referred_by(&self) -> Option<&ReferredBy> {
    self.referred_by.as_ref()
  }

  /// Returns the user's cumulative trading volume.
  #[inline(always)]
  pub const fn cum_vlm(&self) -> &Decimal {
    &self.cum_vlm
  }

  /// Returns unclaimed referral/builder rewards.
  #[inline(always)]
  pub const fn unclaimed_rewards(&self) -> &Decimal {
    &self.unclaimed_rewards
  }

  /// Returns previously claimed referral/builder rewards.
  #[inline(always)]
  pub const fn claimed_rewards(&self) -> &Decimal {
    &self.claimed_rewards
  }

  /// Returns accrued builder rewards.
  #[inline(always)]
  pub const fn builder_rewards(&self) -> &Decimal {
    &self.builder_rewards
  }

  /// Returns the user's referrer eligibility and code state.
  #[inline(always)]
  pub const fn referrer_state(&self) -> &ReferrerState {
    &self.referrer_state
  }

  /// Returns historical referral reward entries as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn reward_history(&self) -> &ImmutableSlice<ReferralRewardHistoryEntry> {
    &self.reward_history
  }

  /// Returns historical referral reward entries as a slice.
  #[inline(always)]
  pub fn reward_history_ref(&self) -> &[ReferralRewardHistoryEntry] {
    self.reward_history.as_ref()
  }

  /// Returns per-token referral/builder reward states as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn token_to_state(&self) -> &ImmutableSlice<ReferralTokenStateEntry> {
    &self.token_to_state
  }

  /// Returns per-token referral/builder reward states as a slice.
  #[inline(always)]
  pub fn token_to_state_ref(&self) -> &[ReferralTokenStateEntry] {
    self.token_to_state.as_ref()
  }
}

#[cfg(feature = "serde")]
const _: () = {
  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, MapAccess, Visitor},
    ser::SerializeStruct,
  };

  #[derive(Deserialize)]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  struct AnyRoleData {
    #[serde(default)]
    user: Option<Address>,
    #[serde(default)]
    master: Option<Address>,
  }

  impl Serialize for UserRole {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Missing | Self::User | Self::Vault => {
          let mut state = serializer.serialize_struct("UserRole", 1)?;
          state.serialize_field("role", self.role_str())?;
          state.end()
        }
        Self::Agent(agent) => {
          let mut state = serializer.serialize_struct("UserRole", 2)?;
          state.serialize_field("role", "agent")?;
          state.serialize_field("data", agent)?;
          state.end()
        }
        Self::SubAccount(sub_account) => {
          let mut state = serializer.serialize_struct("UserRole", 2)?;
          state.serialize_field("role", "subAccount")?;
          state.serialize_field("data", sub_account)?;
          state.end()
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for UserRole {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct UserRoleVisitor;

      impl<'de> Visitor<'de> for UserRoleVisitor {
        type Value = UserRole;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a userRole response object")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let mut role: Option<SmolStr> = None;
          let mut data: Option<AnyRoleData> = None;

          while let Some(key) = map.next_key::<SmolStr>()? {
            match key.as_str() {
              "role" => {
                if role.is_some() {
                  return Err(Error::duplicate_field("role"));
                }
                role = Some(map.next_value()?);
              }
              "data" => {
                if data.is_some() {
                  return Err(Error::duplicate_field("data"));
                }
                data = Some(map.next_value()?);
              }
              #[cfg(feature = "strict-serde")]
              unknown => return Err(Error::unknown_field(unknown, &["role", "data"])),
              #[cfg(not(feature = "strict-serde"))]
              _ => {
                let _ = map.next_value::<IgnoredAny>()?;
              }
            }
          }

          match role.as_deref() {
            Some("missing") => {
              if data.is_some() {
                return Err(Error::custom("unexpected `data` field for role `missing`"));
              }
              Ok(UserRole::Missing)
            }
            Some("user") => {
              if data.is_some() {
                return Err(Error::custom("unexpected `data` field for role `user`"));
              }
              Ok(UserRole::User)
            }
            Some("vault") => {
              if data.is_some() {
                return Err(Error::custom("unexpected `data` field for role `vault`"));
              }
              Ok(UserRole::Vault)
            }
            Some("agent") => {
              let data = data.ok_or_else(|| Error::missing_field("data"))?;
              if data.master.is_some() {
                return Err(Error::custom("unexpected `master` field for role `agent`"));
              }
              let user = data.user.ok_or_else(|| Error::missing_field("user"))?;
              Ok(UserRole::Agent(AgentRole { user }))
            }
            Some("subAccount") => {
              let data = data.ok_or_else(|| Error::missing_field("data"))?;
              if data.user.is_some() {
                return Err(Error::custom(
                  "unexpected `user` field for role `subAccount`",
                ));
              }
              let master = data.master.ok_or_else(|| Error::missing_field("master"))?;
              Ok(UserRole::SubAccount(SubAccountRole { master }))
            }
            Some(other) => Err(Error::unknown_variant(
              other,
              &["missing", "user", "agent", "vault", "subAccount"],
            )),
            None => Err(Error::missing_field("role")),
          }
        }
      }

      deserializer.deserialize_map(UserRoleVisitor)
    }
  }

  impl Serialize for StakingLink {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::TradingUser(link) => {
          let mut state = serializer.serialize_struct("StakingLink", 2)?;
          state.serialize_field("type", "tradingUser")?;
          state.serialize_field("stakingUser", link.staking_user())?;
          state.end()
        }
        Self::StakingUser(link) => {
          let mut state = serializer.serialize_struct("StakingLink", 2)?;
          state.serialize_field("type", "stakingUser")?;
          state.serialize_field("tradingUsers", link.trading_users())?;
          state.end()
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for StakingLink {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct StakingLinkVisitor;

      impl<'de> Visitor<'de> for StakingLinkVisitor {
        type Value = StakingLink;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a stakingLink object")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let mut kind: Option<SmolStr> = None;
          let mut staking_user: Option<Address> = None;
          let mut trading_users: Option<ImmutableSlice<Address>> = None;

          while let Some(key) = map.next_key::<SmolStr>()? {
            match key.as_str() {
              "type" => {
                if kind.is_some() {
                  return Err(Error::duplicate_field("type"));
                }
                kind = Some(map.next_value()?);
              }
              "stakingUser" => {
                if staking_user.is_some() {
                  return Err(Error::duplicate_field("stakingUser"));
                }
                staking_user = Some(map.next_value()?);
              }
              "tradingUsers" => {
                if trading_users.is_some() {
                  return Err(Error::duplicate_field("tradingUsers"));
                }
                trading_users = Some(map.next_value()?);
              }
              #[cfg(feature = "strict-serde")]
              unknown => {
                return Err(Error::unknown_field(
                  unknown,
                  &["type", "stakingUser", "tradingUsers"],
                ));
              }
              #[cfg(not(feature = "strict-serde"))]
              _ => {
                let _ = map.next_value::<IgnoredAny>()?;
              }
            }
          }

          match kind.as_deref() {
            Some("tradingUser") => {
              if trading_users.is_some() {
                return Err(Error::custom(
                  "unexpected `tradingUsers` field for `tradingUser` stakingLink",
                ));
              }
              let staking_user = staking_user.ok_or_else(|| Error::missing_field("stakingUser"))?;
              Ok(StakingLink::TradingUser(TradingUserLink { staking_user }))
            }
            Some("stakingUser") => {
              if staking_user.is_some() {
                return Err(Error::custom(
                  "unexpected `stakingUser` field for `stakingUser` stakingLink",
                ));
              }
              let trading_users =
                trading_users.ok_or_else(|| Error::missing_field("tradingUsers"))?;
              Ok(StakingLink::StakingUser(StakingUserLink { trading_users }))
            }
            Some(other) => Err(Error::unknown_variant(
              other,
              &["tradingUser", "stakingUser"],
            )),
            None => Err(Error::missing_field("type")),
          }
        }
      }

      deserializer.deserialize_map(StakingLinkVisitor)
    }
  }

  #[derive(Deserialize)]
  #[serde(rename_all = "camelCase")]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  struct AnyReferrerData {
    #[serde(default)]
    code: Option<SmolStr>,
    #[serde(default)]
    referral_states: Option<ImmutableSlice<ReferredUserState>>,
    #[serde(default)]
    required: Option<Decimal>,
  }

  impl Serialize for ReferrerState {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Ready(ready) => {
          let mut state = serializer.serialize_struct("ReferrerState", 2)?;
          state.serialize_field("stage", "ready")?;
          state.serialize_field("data", ready)?;
          state.end()
        }
        Self::NeedToCreateCode => {
          let mut state = serializer.serialize_struct("ReferrerState", 1)?;
          state.serialize_field("stage", "needToCreateCode")?;
          state.end()
        }
        Self::NeedToTrade(need_to_trade) => {
          let mut state = serializer.serialize_struct("ReferrerState", 2)?;
          state.serialize_field("stage", "needToTrade")?;
          state.serialize_field("data", need_to_trade)?;
          state.end()
        }
        Self::Disabled => {
          let mut state = serializer.serialize_struct("ReferrerState", 1)?;
          state.serialize_field("stage", "disabled")?;
          state.end()
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for ReferrerState {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct ReferrerStateVisitor;

      impl<'de> Visitor<'de> for ReferrerStateVisitor {
        type Value = ReferrerState;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a referrerState object")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let mut stage: Option<SmolStr> = None;
          let mut data: Option<AnyReferrerData> = None;

          while let Some(key) = map.next_key::<SmolStr>()? {
            match key.as_str() {
              "stage" => {
                if stage.is_some() {
                  return Err(Error::duplicate_field("stage"));
                }
                stage = Some(map.next_value()?);
              }
              "data" => {
                if data.is_some() {
                  return Err(Error::duplicate_field("data"));
                }
                data = Some(map.next_value()?);
              }
              #[cfg(feature = "strict-serde")]
              unknown => return Err(Error::unknown_field(unknown, &["stage", "data"])),
              #[cfg(not(feature = "strict-serde"))]
              _ => {
                let _ = map.next_value::<IgnoredAny>()?;
              }
            }
          }

          match stage.as_deref() {
            Some("ready") => {
              let data = data.ok_or_else(|| Error::missing_field("data"))?;
              if data.required.is_some() {
                return Err(Error::custom(
                  "unexpected `required` field for stage `ready`",
                ));
              }
              let code = data.code.ok_or_else(|| Error::missing_field("code"))?;
              let referral_states = data
                .referral_states
                .ok_or_else(|| Error::missing_field("referralStates"))?;
              Ok(ReferrerState::Ready(ReadyReferrerState {
                code,
                referral_states,
              }))
            }
            Some("needToCreateCode") => {
              if data.is_some() {
                return Err(Error::custom(
                  "unexpected `data` field for stage `needToCreateCode`",
                ));
              }
              Ok(ReferrerState::NeedToCreateCode)
            }
            Some("needToTrade") => {
              let data = data.ok_or_else(|| Error::missing_field("data"))?;
              if data.code.is_some() || data.referral_states.is_some() {
                return Err(Error::custom(
                  "unexpected `code`/`referralStates` field for stage `needToTrade`",
                ));
              }
              let required = data
                .required
                .ok_or_else(|| Error::missing_field("required"))?;
              Ok(ReferrerState::NeedToTrade(NeedToTradeReferrerState {
                required,
              }))
            }
            Some("disabled") => {
              if data.is_some() {
                return Err(Error::custom(
                  "unexpected `data` field for stage `disabled`",
                ));
              }
              Ok(ReferrerState::Disabled)
            }
            Some(other) => Err(Error::unknown_variant(
              other,
              &["ready", "needToCreateCode", "needToTrade", "disabled"],
            )),
            None => Err(Error::missing_field("stage")),
          }
        }
      }

      deserializer.deserialize_map(ReferrerStateVisitor)
    }
  }
};
