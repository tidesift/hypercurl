use alloy_primitives::Address;
use derive_more::{Display, From};
use jiff::{Timestamp, civil::Date};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, ImmutableSlice, IntoUtf8Bytes, Utf8Bytes,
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserRateLimit {
  /// The cumulative trading volume used to determine the request cap.
  cum_vlm: Decimal,
  /// The number of requests used in the current tracking window.
  n_requests_used: u64,
  /// The maximum number of requests allowed before rate limiting applies.
  n_requests_cap: u64,
  /// Any surplus request allowance carried over for this user.
  n_requests_surplus: u64,
}

/// Payload for [`UserRole::Agent`] identifying the principal user account.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AgentRole {
  /// The principal user account address represented by this agent wallet.
  #[view(get(by = ref))]
  user: Address,
}

/// Payload for [`UserRole::SubAccount`] identifying the controlling master account.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountRole {
  /// The controlling master account address.
  #[view(get(by = ref))]
  master: Address,
}

/// Account classification returned by the `userRole` info endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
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
  Other(Utf8Bytes),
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
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "default" => Self::Default,
      "disabled" => Self::Disabled,
      "unifiedAccount" => Self::UnifiedAccount,
      "portfolioMargin" => Self::PortfolioMargin,
      "dexAbstraction" => Self::DexAbstraction,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(UserAbstraction, "a user abstraction mode string");

/// Daily trading volume entry inside [`UserFees`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DailyUserVolume {
  /// The UTC calendar date (`YYYY-MM-DD`).
  #[view(get(by = copy))]
  date: Date,
  /// The user's taker (crossing) volume for the day.
  user_cross: Decimal,
  /// The user's maker (adding) volume for the day.
  user_add: Decimal,
  /// The total exchange-wide volume for the day.
  exchange: Decimal,
}

/// VIP volume-based fee tier entry inside [`FeeTiers`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VipFeeTier {
  /// The 14-day notional volume cutoff required for this tier.
  ntl_cutoff: Decimal,
  /// The perpetual taker fee rate for this tier.
  cross: Decimal,
  /// The perpetual maker fee rate for this tier.
  add: Decimal,
  /// The spot taker fee rate for this tier.
  spot_cross: Decimal,
  /// The spot maker fee rate for this tier.
  spot_add: Decimal,
  /// The minimum account value required to qualify for a fee trial at this tier, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trial_min_account_value: Option<Decimal>,
}

/// Market-maker rebate tier entry inside [`FeeTiers`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MakerFeeTier {
  /// The minimum fraction of exchange maker volume required for this tier.
  maker_fraction_cutoff: Decimal,
  /// The maker fee rate (negative values denote rebates).
  add: Decimal,
  /// The minimum account value required to qualify for a fee trial at this tier, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  trial_min_account_value: Option<Decimal>,
}

/// VIP and market-maker fee tier tables inside [`FeeSchedule`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FeeTiers {
  /// The VIP volume tiers.
  #[view(get(by = ref), get(name = vip_ref, attrs(inline)))]
  vip: ImmutableSlice<VipFeeTier>,
  /// The market-maker tiers.
  #[view(get(by = ref), get(name = mm_ref, attrs(inline)))]
  mm: ImmutableSlice<MakerFeeTier>,
}

/// HYPE staking fee-discount tier entry.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StakingDiscountTier {
  /// The staked HYPE threshold in basis points of max supply.
  bps_of_max_supply: Decimal,
  /// The fractional fee discount granted at this tier (e.g., `0.3` = 30%).
  discount: Decimal,
}

/// Protocol-wide base fee schedule and tier tables inside [`UserFees`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FeeSchedule {
  /// The base perpetual taker fee rate.
  cross: Decimal,
  /// The base perpetual maker fee rate.
  add: Decimal,
  /// The base spot taker fee rate.
  spot_cross: Decimal,
  /// The base spot maker fee rate.
  spot_add: Decimal,
  /// The VIP and market-maker tier tables.
  tiers: FeeTiers,
  /// The standard referral fee discount rate.
  referral_discount: Decimal,
  /// The staking discount tiers.
  #[view(get(by = ref), get(name = staking_discount_tiers_ref, attrs(inline)))]
  staking_discount_tiers: ImmutableSlice<StakingDiscountTier>,
}

/// Payload for [`StakingLink::Requested`] identifying the requested staking account.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RequestedStakingLink {
  /// The requested staking account address awaiting confirmation.
  #[view(get(by = ref))]
  staking_user: Address,
}

/// Payload for [`StakingLink::TradingUser`] identifying the linked staking account.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TradingUserLink {
  /// The linked staking account address.
  #[view(get(by = ref))]
  staking_user: Address,
}

/// Payload for [`StakingLink::StakingUser`] identifying the linked trading account.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StakingUserLink {
  /// The linked trading account address.
  #[view(get(by = ref))]
  trading_user: Address,
}

/// Staking-to-trading account link reported inside [`UserFees`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum StakingLink {
  /// Pending link initiated by a trading account, awaiting confirmation from the staking account
  /// (`{"type": "requested", "stakingUser": "0x..."}`).
  Requested(RequestedStakingLink),
  /// This address is a trading account linked to a staking account
  /// (`{"type": "tradingUser", "stakingUser": "0x..."}`).
  TradingUser(TradingUserLink),
  /// This address is a staking account linked to a trading account
  /// (`{"type": "stakingUser", "tradingUser": "0x..."}`).
  StakingUser(StakingUserLink),
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[tokenIndex, amount]` entry inside [`UserFees::token_to_fee_trial_escrow`].
    TokenFeeTrialEscrowEntry {
      @copy token: spot::TokenIndex => "spot token index",
      amount: Decimal => "escrowed fee trial amount",
    }
  ),
);

/// Complete user fee rates, volume history, schedule, and discounts returned by `userFees`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserFees {
  /// The daily trading volume entries.
  #[view(get(by = ref), get(name = daily_user_vlm_ref, attrs(inline)))]
  daily_user_vlm: ImmutableSlice<DailyUserVolume>,
  /// The protocol fee schedule and tier tables.
  fee_schedule: FeeSchedule,
  /// The user's effective perpetual taker fee rate.
  user_cross_rate: Decimal,
  /// The user's effective perpetual maker fee rate.
  user_add_rate: Decimal,
  /// The user's effective spot taker fee rate.
  user_spot_cross_rate: Decimal,
  /// The user's effective spot maker fee rate.
  user_spot_add_rate: Decimal,
  /// The user's currently active referral discount fraction.
  active_referral_discount: Decimal,
  /// The active fee trial identifier, if any.
  #[view(get(by = as_ref))]
  #[cfg_attr(feature = "serde", serde(default))]
  trial: Option<Utf8Bytes>,
  /// The legacy single-currency escrowed fee trial credit balance, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fee_trial_escrow: Option<Decimal>,
  /// The per-token escrowed fee trial balances (`[tokenIndex, amount]`), if reported.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  token_to_fee_trial_escrow: Option<ImmutableSlice<TokenFeeTrialEscrowEntry>>,
  /// The next UTC timestamp when a fee trial becomes available, if reported.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde::optional_timestamp_millis")
  )]
  next_trial_available_timestamp: Option<Timestamp>,
  /// The most recently finished fee trial identifier, if any.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  last_finished_trial: Option<Utf8Bytes>,
  /// The linked staking/trading account relationship, if any.
  #[cfg_attr(feature = "serde", serde(default))]
  staking_link: Option<StakingLink>,
  /// The user's currently active staking discount tier.
  active_staking_discount: StakingDiscountTier,
  /// The accrued fee trial rewards, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fee_trial_reward: Option<Decimal>,
}

impl UserFees {
  /// Returns the per-token escrowed fee trial balances as a slice, or an empty slice when omitted.
  #[inline(always)]
  pub fn token_to_fee_trial_escrow_ref(&self) -> &[TokenFeeTrialEscrowEntry] {
    self
      .token_to_fee_trial_escrow
      .as_deref()
      .unwrap_or_default()
  }
}

/// Per-venue approval flags inside [`UserStarState`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DexStarPermissions {
  /// `true` if the user is restricted to reduce-only trading on this HIP-3* venue.
  is_reduce_only: bool,
  /// `true` if the user is allowed to deposit/withdraw with the venue's backstop liquidator.
  is_backstop_liquidator_deposit_allowed: bool,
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserStarState {
  /// The per-DEX approval states.
  #[view(get(by = ref), get(name = dex_to_state_ref, attrs(inline)))]
  dex_to_state: ImmutableSlice<DexStarStateEntry>,
}

/// Sub-account summary and clearinghouse states returned by `subAccounts`.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccount {
  /// The sub-account display name.
  #[view(get(by = ref), get(name = name_ref, attrs(inline)))]
  name: Utf8Bytes,
  /// The sub-account's L1 address.
  #[view(get(by = ref))]
  sub_account_user: Address,
  /// The controlling master account address.
  #[view(get(by = ref))]
  master: Address,
  /// The sub-account's perpetual clearinghouse state.
  clearinghouse_state: perps::ClearinghouseState,
  /// The sub-account's spot clearinghouse state.
  spot_state: spot::ClearinghouseState,
}

/// Referrer attribution details inside [`ReferralInfo::referred_by`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferredBy {
  /// The referrer's wallet address.
  #[view(get(by = ref))]
  referrer: Address,
  /// The referral code used.
  #[view(get(by = ref), get(name = code_ref, attrs(inline)))]
  code: Utf8Bytes,
}

/// Per-referee performance summary inside [`ReferrerState::Ready`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferredUserState {
  /// The referred user's cumulative volume.
  cum_vlm: Decimal,
  /// The cumulative fees generated by the referred user eligible for rewards.
  cum_rewarded_fees_since_referred: Decimal,
  /// The cumulative fees rewarded to the referrer from this user.
  cum_fees_rewarded_to_referrer: Decimal,
  /// The UTC timestamp when the user joined via the referral code.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time_joined: Timestamp,
  /// The referred user's address.
  #[view(get(by = ref))]
  user: Address,
}

/// Payload for [`ReferrerState::Ready`] carrying the user's referral code and referee states.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReadyReferrerState {
  /// The user's referral code.
  #[view(get(by = ref), get(name = code_ref, attrs(inline)))]
  code: Utf8Bytes,
  /// The per-referee statistics.
  #[view(get(by = ref), get(name = referral_states_ref, attrs(inline)))]
  referral_states: ImmutableSlice<ReferredUserState>,
}

/// Payload for [`ReferrerState::NeedToTrade`] carrying the remaining volume requirement.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct NeedToTradeReferrerState {
  /// The required cumulative trading volume remaining.
  required: Decimal,
}

/// Referrer eligibility and code state inside [`ReferralInfo`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralRewardHistoryEntry {
  /// The reward amount earned.
  earned: Decimal,
  /// The user's trading volume for the period.
  vlm: Decimal,
  /// The referral trading volume for the period.
  referral_vlm: Decimal,
  /// The UTC timestamp of the reward entry.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
}

/// Per-token referral and builder reward state inside [`ReferralInfo::token_to_state`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralTokenState {
  /// The cumulative trading volume denominated in this token.
  cum_vlm: Decimal,
  /// The unclaimed referral/builder rewards for this token.
  unclaimed_rewards: Decimal,
  /// The previously claimed rewards for this token.
  claimed_rewards: Decimal,
  /// The builder rewards accrued for this token.
  builder_rewards: Decimal,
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReferralInfo {
  /// The referrer attribution if the user was referred.
  #[cfg_attr(feature = "serde", serde(default))]
  referred_by: Option<ReferredBy>,
  /// The user's cumulative trading volume.
  cum_vlm: Decimal,
  /// The unclaimed referral/builder rewards.
  unclaimed_rewards: Decimal,
  /// The previously claimed referral/builder rewards.
  claimed_rewards: Decimal,
  /// The accrued builder rewards.
  builder_rewards: Decimal,
  /// The user's referrer eligibility and code state.
  referrer_state: ReferrerState,
  /// The historical referral reward entries.
  #[view(get(by = ref), get(name = reward_history_ref, attrs(inline)))]
  reward_history: ImmutableSlice<ReferralRewardHistoryEntry>,
  /// The per-token referral/builder reward states.
  #[view(get(by = ref), get(name = token_to_state_ref, attrs(inline)))]
  #[cfg_attr(feature = "serde", serde(default))]
  token_to_state: ImmutableSlice<ReferralTokenStateEntry>,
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
          let mut role: Option<Utf8Bytes> = None;
          let mut data: Option<AnyRoleData> = None;

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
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
        Self::Requested(link) => {
          let mut state = serializer.serialize_struct("StakingLink", 2)?;
          state.serialize_field("type", "requested")?;
          state.serialize_field("stakingUser", link.staking_user())?;
          state.end()
        }
        Self::TradingUser(link) => {
          let mut state = serializer.serialize_struct("StakingLink", 2)?;
          state.serialize_field("type", "tradingUser")?;
          state.serialize_field("stakingUser", link.staking_user())?;
          state.end()
        }
        Self::StakingUser(link) => {
          let mut state = serializer.serialize_struct("StakingLink", 2)?;
          state.serialize_field("type", "stakingUser")?;
          state.serialize_field("tradingUser", link.trading_user())?;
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
          let mut kind: Option<Utf8Bytes> = None;
          let mut staking_user: Option<Address> = None;
          let mut trading_user: Option<Address> = None;

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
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
              "tradingUser" => {
                if trading_user.is_some() {
                  return Err(Error::duplicate_field("tradingUser"));
                }
                trading_user = Some(map.next_value()?);
              }
              #[cfg(feature = "strict-serde")]
              unknown => {
                return Err(Error::unknown_field(
                  unknown,
                  &["type", "stakingUser", "tradingUser"],
                ));
              }
              #[cfg(not(feature = "strict-serde"))]
              _ => {
                let _ = map.next_value::<IgnoredAny>()?;
              }
            }
          }

          match kind.as_deref() {
            Some("requested") => {
              if trading_user.is_some() {
                return Err(Error::custom(
                  "unexpected `tradingUser` field for `requested` stakingLink",
                ));
              }
              let staking_user = staking_user.ok_or_else(|| Error::missing_field("stakingUser"))?;
              Ok(StakingLink::Requested(RequestedStakingLink {
                staking_user,
              }))
            }
            Some("tradingUser") => {
              if trading_user.is_some() {
                return Err(Error::custom(
                  "unexpected `tradingUser` field for `tradingUser` stakingLink",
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
              let trading_user = trading_user.ok_or_else(|| Error::missing_field("tradingUser"))?;
              Ok(StakingLink::StakingUser(StakingUserLink { trading_user }))
            }
            Some(other) => Err(Error::unknown_variant(
              other,
              &["requested", "tradingUser", "stakingUser"],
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
    code: Option<Utf8Bytes>,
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
          let mut stage: Option<Utf8Bytes> = None;
          let mut data: Option<AnyReferrerData> = None;

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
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
