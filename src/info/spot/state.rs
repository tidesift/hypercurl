use super::{
  DeployerTradingFeeShare, PairDeployAuctionStatus, SpotPairIndex, TokenBalance, TokenIndex,
  TokenSpecification, UserBalance,
};
use crate::{
  Decimal,
  info::{TokenSymbol, prediction::OutcomeBalanceIdentifier},
};

#[cfg(feature = "serde")]
use crate::utils::serde::{arc_array, optional_arc_array, str_u128};
use alloy_primitives::Address;
use derive_more::{From, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use smol_str::SmolStr;

use triomphe::Arc;

/// The deployment state for a spot token.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenDeployState {
  token: TokenIndex,
  spec: TokenSpecification,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  full_name: Option<SmolStr>,
  deployer_trading_fee_share: DeployerTradingFeeShare,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  spots: Arc<[SpotPairIndex]>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  max_supply: Option<Decimal>,
  hyperliquidity_genesis_balance: Decimal,
  #[cfg_attr(feature = "serde", serde(with = "str_u128"))]
  total_genesis_balance_wei: u128,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  user_genesis_balances: Arc<[UserBalance]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  existing_token_genesis_balances: Arc<[TokenBalance]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  blacklist_users: Arc<[Address]>,
}

impl TokenDeployState {
  /// Returns the token identifier.
  #[inline(always)]
  pub const fn token(&self) -> TokenIndex {
    self.token
  }

  /// Returns the token metadata specification.
  #[inline(always)]
  pub const fn token_specification(&self) -> &TokenSpecification {
    &self.spec
  }

  /// Returns the full name of the token, if available.
  #[inline(always)]
  pub const fn full_name(&self) -> Option<&SmolStr> {
    self.full_name.as_ref()
  }

  /// Returns the deployer trading fee share.
  #[inline(always)]
  pub const fn deployer_trading_fee_share(&self) -> &DeployerTradingFeeShare {
    &self.deployer_trading_fee_share
  }

  /// Returns the spots associated with the token.
  #[inline(always)]
  pub const fn spots(&self) -> &Arc<[SpotPairIndex]> {
    &self.spots
  }

  /// Returns a reference to the spots as a slice.
  #[inline(always)]
  pub fn spots_ref(&self) -> &[SpotPairIndex] {
    &self.spots
  }

  /// Returns the maximum supply of the token, if available.
  #[inline(always)]
  pub const fn max_supply(&self) -> Option<&Decimal> {
    self.max_supply.as_ref()
  }

  /// Returns the hyperliquidity genesis balance.
  #[inline(always)]
  pub const fn hyperliquidity_genesis_balance(&self) -> &Decimal {
    &self.hyperliquidity_genesis_balance
  }

  /// Returns the total genesis balance in wei.
  #[inline(always)]
  pub const fn total_genesis_balance_wei(&self) -> u128 {
    self.total_genesis_balance_wei
  }

  /// Returns the user genesis balances.
  #[inline(always)]
  pub const fn user_genesis_balances(&self) -> &Arc<[UserBalance]> {
    &self.user_genesis_balances
  }

  /// Returns a reference to the user genesis balances as a slice.
  #[inline(always)]
  pub fn user_genesis_balances_ref(&self) -> &[UserBalance] {
    &self.user_genesis_balances
  }

  /// Returns the existing token genesis balances.
  #[inline(always)]
  pub const fn existing_token_genesis_balances(&self) -> &Arc<[TokenBalance]> {
    &self.existing_token_genesis_balances
  }

  /// Returns a reference to the existing token genesis balances as a slice.
  #[inline(always)]
  pub fn existing_token_genesis_balances_ref(&self) -> &[TokenBalance] {
    &self.existing_token_genesis_balances
  }

  /// Returns the blacklist users.
  #[inline(always)]
  pub const fn blacklist_users(&self) -> &Arc<[Address]> {
    &self.blacklist_users
  }

  /// Returns a reference to the blacklist users as a slice.
  #[inline(always)]
  pub fn blacklist_users_ref(&self) -> &[Address] {
    &self.blacklist_users
  }
}

/// The deployment state for a spot market.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DeployState {
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  states: Arc<[TokenDeployState]>,
  gas_auction: PairDeployAuctionStatus,
}

impl DeployState {
  /// Returns the states associated with the deploy.
  #[inline(always)]
  pub const fn token_states(&self) -> &Arc<[TokenDeployState]> {
    &self.states
  }

  /// Returns a reference to the states as a slice.
  #[inline(always)]
  pub fn token_states_ref(&self) -> &[TokenDeployState] {
    &self.states
  }

  /// Returns the gas auction status.
  #[inline(always)]
  pub const fn gas_auction(&self) -> &PairDeployAuctionStatus {
    &self.gas_auction
  }
}

/// The balance information for a specific token in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AssetBalance {
  coin: TokenSymbol,
  token: TokenIndex,
  total: Decimal,
  hold: Decimal,
  entry_ntl: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  spot_hold: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  ltv: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  borrowed: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  supplied: Option<Decimal>,
}

impl AssetBalance {
  /// Returns the token symbol associated with the balance.
  #[inline(always)]
  pub const fn coin(&self) -> &TokenSymbol {
    &self.coin
  }

  /// Returns the token index associated with the token balance.
  #[inline(always)]
  pub const fn token(&self) -> TokenIndex {
    self.token
  }

  /// Returns the total balance for the token.
  #[inline(always)]
  pub const fn total(&self) -> &Decimal {
    &self.total
  }

  /// Returns the hold balance for the token.
  #[inline(always)]
  pub const fn hold(&self) -> &Decimal {
    &self.hold
  }

  /// Returns the entry NTL for the token.
  #[inline(always)]
  pub const fn entry_ntl(&self) -> &Decimal {
    &self.entry_ntl
  }

  /// Returns the spot hold for the token, if available.
  #[inline(always)]
  pub const fn spot_hold(&self) -> Option<&Decimal> {
    self.spot_hold.as_ref()
  }

  /// Returns the LTV for the token, if available.
  #[inline(always)]
  pub const fn ltv(&self) -> Option<&Decimal> {
    self.ltv.as_ref()
  }

  /// Returns the borrowed amount for the token, if available.
  #[inline(always)]
  pub const fn borrowed(&self) -> Option<&Decimal> {
    self.borrowed.as_ref()
  }

  /// Returns the supplied amount for the token, if available.
  #[inline(always)]
  pub const fn supplied(&self) -> Option<&Decimal> {
    self.supplied.as_ref()
  }
}

/// The balance information for an outcome market position in `spotClearinghouseState`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketBalance {
  coin: OutcomeBalanceIdentifier,
  total: Decimal,
  hold: Decimal,
  entry_ntl: Decimal,
}

impl MarketBalance {
  /// Returns the outcome market balance identifier (`+<encoding>` for an active
  /// outcome side position, or `o<id>` for a settled outcome).
  #[inline(always)]
  pub const fn coin(&self) -> &OutcomeBalanceIdentifier {
    &self.coin
  }

  /// Returns the total balance for the market token.
  #[inline(always)]
  pub const fn total(&self) -> &Decimal {
    &self.total
  }

  /// Returns the hold balance for the market token.
  #[inline(always)]
  pub const fn hold(&self) -> &Decimal {
    &self.hold
  }

  /// Returns the entry NTL for the market token.
  #[inline(always)]
  pub const fn entry_ntl(&self) -> &Decimal {
    &self.entry_ntl
  }
}

/// The balance information for a specific token, which can be either a spot token or a market token.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, Unwrap, TryUnwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum AssetOrMarketBalance {
  /// Asset token balance.
  Asset(AssetBalance),
  /// Market token balance.
  Market(MarketBalance),
}

/// Escrowed balance
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EvmEscrow {
  coin: TokenSymbol,
  token: TokenIndex,
  total: Decimal,
}

impl EvmEscrow {
  /// Returns the token symbol for the escrowed balance.
  #[inline(always)]
  pub const fn coin(&self) -> &TokenSymbol {
    &self.coin
  }

  /// Returns the token identifier for the escrowed balance.
  #[inline(always)]
  pub const fn token(&self) -> TokenIndex {
    self.token
  }

  /// Returns the total balance for the escrowed token.
  #[inline(always)]
  pub const fn total(&self) -> &Decimal {
    &self.total
  }
}

/// Token ratio information
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct TokenRatio {
  token: TokenIndex,
  ratio: Decimal,
}

impl TokenRatio {
  /// Returns the token identifier for the ratio.
  #[inline(always)]
  pub const fn token(&self) -> TokenIndex {
    self.token
  }

  /// Returns the ratio for the token.
  #[inline(always)]
  pub const fn ratio(&self) -> &Decimal {
    &self.ratio
  }
}

/// Token availability information after maintenance.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct TokenToAvailableAfterMaintenance {
  token: TokenIndex,
  amount: Decimal,
}

impl TokenToAvailableAfterMaintenance {
  /// Returns the token identifier for the availability information.
  #[inline(always)]
  pub const fn token(&self) -> TokenIndex {
    self.token
  }

  /// Returns the amount available after maintenance for the token.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }
}

/// Account summary for spot trading
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ClearinghouseState {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  portfolio_margin_enabled: Option<bool>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  balances: Arc<[AssetOrMarketBalance]>,
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "optional_arc_array"
    )
  )]
  evm_escrows: Option<Arc<[EvmEscrow]>>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  portfolio_margin_ratio: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "optional_arc_array"
    )
  )]
  token_to_portfolio_borrow_ratio: Option<Arc<[TokenRatio]>>,
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "optional_arc_array"
    )
  )]
  token_to_portfolio_supply_ratio: Option<Arc<[TokenRatio]>>,
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "optional_arc_array"
    )
  )]
  token_to_available_after_maintenance: Option<Arc<[TokenToAvailableAfterMaintenance]>>,
}

impl ClearinghouseState {
  /// Returns whether portfolio margin is enabled.
  #[inline(always)]
  pub const fn portfolio_margin_enabled(&self) -> Option<bool> {
    self.portfolio_margin_enabled
  }

  /// Returns the balances for the clearing house state.
  #[inline(always)]
  pub const fn balances(&self) -> &Arc<[AssetOrMarketBalance]> {
    &self.balances
  }

  /// Returns a reference to the balances for the clearing house state.
  #[inline(always)]
  pub fn balances_ref(&self) -> &[AssetOrMarketBalance] {
    &self.balances
  }

  /// Returns the EVM escrows for the clearing house state.
  #[inline(always)]
  pub const fn evm_escrows(&self) -> Option<&Arc<[EvmEscrow]>> {
    self.evm_escrows.as_ref()
  }

  /// Returns a reference to the EVM escrows for the clearing house state.
  #[inline(always)]
  pub fn evm_escrows_ref(&self) -> &[EvmEscrow] {
    self.evm_escrows.as_deref().unwrap_or_default()
  }

  /// Returns the portfolio margin ratio.
  #[inline(always)]
  pub const fn portfolio_margin_ratio(&self) -> Option<&Decimal> {
    self.portfolio_margin_ratio.as_ref()
  }

  /// Returns the token to portfolio borrow ratio.
  #[inline(always)]
  pub const fn token_to_portfolio_borrow_ratio(&self) -> Option<&Arc<[TokenRatio]>> {
    self.token_to_portfolio_borrow_ratio.as_ref()
  }

  /// Returns a reference to the token to portfolio borrow ratio.
  #[inline(always)]
  pub fn token_to_portfolio_borrow_ratio_ref(&self) -> &[TokenRatio] {
    self
      .token_to_portfolio_borrow_ratio
      .as_deref()
      .unwrap_or_default()
  }

  /// Returns the token to portfolio supply ratio.
  #[inline(always)]
  pub const fn token_to_portfolio_supply_ratio(&self) -> Option<&Arc<[TokenRatio]>> {
    self.token_to_portfolio_supply_ratio.as_ref()
  }

  /// Returns a reference to the token to portfolio supply ratio.
  #[inline(always)]
  pub fn token_to_portfolio_supply_ratio_ref(&self) -> &[TokenRatio] {
    self
      .token_to_portfolio_supply_ratio
      .as_deref()
      .unwrap_or_default()
  }

  /// Returns the token to available after maintenance.
  #[inline(always)]
  pub const fn token_to_available_after_maintenance(
    &self,
  ) -> Option<&Arc<[TokenToAvailableAfterMaintenance]>> {
    self.token_to_available_after_maintenance.as_ref()
  }

  /// Returns a reference to the token to available after maintenance.
  #[inline(always)]
  pub fn token_to_available_after_maintenance_ref(&self) -> &[TokenToAvailableAfterMaintenance] {
    self
      .token_to_available_after_maintenance
      .as_deref()
      .unwrap_or_default()
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer};

  impl Serialize for TokenRatio {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      (&self.token, self.ratio()).serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for TokenRatio {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let (token, ratio) = <(TokenIndex, Decimal)>::deserialize(deserializer)?;
      Ok(TokenRatio { token, ratio })
    }
  }

  impl Serialize for TokenToAvailableAfterMaintenance {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      (&self.token, self.amount()).serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for TokenToAvailableAfterMaintenance {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let (token, amount) = <(TokenIndex, Decimal)>::deserialize(deserializer)?;
      Ok(TokenToAvailableAfterMaintenance { token, amount })
    }
  }
};
