use alloy_primitives::Address;
use jiff::Timestamp;
use smol_str::SmolStr;

use super::{TokenBalance, UserBalance, WeiDecimals};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use triomphe::Arc;

use crate::info::{SizeDecimals, TokenSymbol};

#[cfg(feature = "serde")]
use crate::utils::serde::arc_array;

/// The genesis details for a spot token in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenGenesis {
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  user_balances: Arc<[UserBalance]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  existing_token_balances: Arc<[TokenBalance]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  blacklist_users: Arc<[Address]>,
}

impl TokenGenesis {
  /// Returns the user balances.
  #[inline(always)]
  pub const fn user_balances(&self) -> &Arc<[UserBalance]> {
    &self.user_balances
  }

  /// Returns a reference to the user balances as a slice.
  #[inline(always)]
  pub fn user_balances_ref(&self) -> &[UserBalance] {
    &self.user_balances
  }

  /// Returns the existing token balances.
  #[inline(always)]
  pub const fn existing_token_balances(&self) -> &Arc<[TokenBalance]> {
    &self.existing_token_balances
  }

  /// Returns a reference to the existing token balances as a slice.
  #[inline(always)]
  pub fn existing_token_balances_ref(&self) -> &[TokenBalance] {
    &self.existing_token_balances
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

/// The details for a spot token in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenDetails {
  name: TokenSymbol,
  max_supply: SmolStr,
  total_supply: SmolStr,
  circulating_supply: SmolStr,
  sz_decimals: SizeDecimals,
  wei_decimals: WeiDecimals,
  mid_px: SmolStr,
  mark_px: SmolStr,
  prev_day_px: SmolStr,
  #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
  genesis: Option<TokenGenesis>,
  #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
  deployer: Option<Address>,
  #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
  deploy_gas: Option<SmolStr>,
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_utc_timestamp"
    )
  )]
  deploy_time: Option<Timestamp>,
  seeded_usdc: SmolStr,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  non_circulating_user_balances: Arc<[UserBalance]>,
  future_emissions: SmolStr,
}

impl TokenDetails {
  /// Returns the symbol of the token.
  #[inline(always)]
  pub const fn name(&self) -> &TokenSymbol {
    &self.name
  }

  /// Returns a reference to the symbol of the token as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the max supply of the token.
  #[inline(always)]
  pub const fn max_supply(&self) -> &SmolStr {
    &self.max_supply
  }

  /// Returns a reference to the max supply of the token as a string slice.
  #[inline(always)]
  pub fn max_supply_ref(&self) -> &str {
    &self.max_supply
  }

  /// Returns the total supply of the token.
  #[inline(always)]
  pub const fn total_supply(&self) -> &SmolStr {
    &self.total_supply
  }

  /// Returns a reference to the total supply of the token as a string slice.
  #[inline(always)]
  pub fn total_supply_ref(&self) -> &str {
    &self.total_supply
  }

  /// Returns the circulating supply of the token.
  #[inline(always)]
  pub const fn circulating_supply(&self) -> &SmolStr {
    &self.circulating_supply
  }

  /// Returns a reference to the circulating supply of the token as a string slice.
  #[inline(always)]
  pub fn circulating_supply_ref(&self) -> &str {
    &self.circulating_supply
  }

  /// Returns the size decimals of the token.
  #[inline(always)]
  pub const fn size_decimals(&self) -> SizeDecimals {
    self.sz_decimals
  }

  /// Returns the wei decimals of the token.
  #[inline(always)]
  pub const fn wei_decimals(&self) -> WeiDecimals {
    self.wei_decimals
  }

  /// Returns the mid price of the token.
  #[inline(always)]
  pub const fn mid_price(&self) -> &SmolStr {
    &self.mid_px
  }

  /// Returns a reference to the mid price of the token as a string slice.
  #[inline(always)]
  pub fn mid_price_ref(&self) -> &str {
    &self.mid_px
  }

  /// Returns the mark price of the token.
  #[inline(always)]
  pub const fn mark_price(&self) -> &SmolStr {
    &self.mark_px
  }

  /// Returns a reference to the mark price of the token as a string slice.
  #[inline(always)]
  pub fn mark_price_ref(&self) -> &str {
    &self.mark_px
  }

  /// Returns the prev day price of the token.
  #[inline(always)]
  pub const fn prev_day_price(&self) -> &SmolStr {
    &self.prev_day_px
  }

  /// Returns a reference to the prev day price of the token as a string slice.
  #[inline(always)]
  pub fn prev_day_price_ref(&self) -> &str {
    &self.prev_day_px
  }

  /// Returns the genesis information of the token.
  #[inline(always)]
  pub const fn genesis(&self) -> Option<&TokenGenesis> {
    self.genesis.as_ref()
  }

  /// Returns the deployed address of the token.
  #[inline(always)]
  pub const fn deployer(&self) -> Option<&Address> {
    self.deployer.as_ref()
  }

  /// Returns the deployment gas cost, if available.
  #[inline(always)]
  pub const fn deploy_gas(&self) -> Option<&SmolStr> {
    self.deploy_gas.as_ref()
  }

  /// Returns a reference to the deployment gas cost as a string slice.
  #[inline(always)]
  pub fn deploy_gas_ref(&self) -> Option<&str> {
    self.deploy_gas.as_deref()
  }

  /// Returns the UTC deployment timestamp of the token.
  #[inline(always)]
  pub const fn deploy_time(&self) -> Option<Timestamp> {
    self.deploy_time
  }

  /// Returns the seeded USDC
  #[inline(always)]
  pub const fn seeded_usdc(&self) -> &SmolStr {
    &self.seeded_usdc
  }

  /// Returns a reference to the seeded USDC as a string slice.
  #[inline(always)]
  pub fn seeded_usdc_ref(&self) -> &str {
    &self.seeded_usdc
  }

  /// Returns the non-circulating user balances.
  #[inline(always)]
  pub const fn non_circulating_user_balances(&self) -> &Arc<[UserBalance]> {
    &self.non_circulating_user_balances
  }

  /// Returns a reference to the non-circulating user balances as a slice.
  #[inline(always)]
  pub fn non_circulating_user_balances_ref(&self) -> &[UserBalance] {
    &self.non_circulating_user_balances
  }

  /// Returns the future emissions.
  #[inline(always)]
  pub const fn future_emissions(&self) -> &SmolStr {
    &self.future_emissions
  }

  /// Returns a reference to the future emissions as a string slice.
  #[inline(always)]
  pub fn future_emissions_ref(&self) -> &str {
    &self.future_emissions
  }
}
