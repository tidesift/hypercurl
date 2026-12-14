use alloy_primitives::Address;
use jiff::Timestamp;
use vitrina::View;

use super::{TokenBalance, UserBalance, WeiDecimals};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::{
  Decimal, ImmutableSlice,
  info::{SizeDecimals, TokenSymbol},
};

/// The genesis details for a spot token in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenGenesis {
  /// The user balances.
  #[view(get(by = ref), get(name = user_balances_ref, attrs(inline)))]
  user_balances: ImmutableSlice<UserBalance>,
  /// The existing token balances.
  #[view(get(by = ref), get(name = existing_token_balances_ref, attrs(inline)))]
  existing_token_balances: ImmutableSlice<TokenBalance>,
  /// The blacklist users.
  #[view(get(by = ref), get(name = blacklist_users_ref, attrs(inline)))]
  blacklist_users: ImmutableSlice<Address>,
}

/// The details for a spot token in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenDetails {
  /// The symbol of the token.
  #[view(get(name = name_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  name: TokenSymbol,
  /// The max supply of the token.
  max_supply: Decimal,
  /// The total supply of the token.
  total_supply: Decimal,
  /// The circulating supply of the token.
  circulating_supply: Decimal,
  /// The size decimals of the token.
  #[view(get(rename = size_decimals))]
  sz_decimals: SizeDecimals,
  /// The wei decimals of the token.
  wei_decimals: WeiDecimals,
  /// The mid price of the token, if available.
  #[view(get(rename = mid_price))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mid_px: Option<Decimal>,
  /// The mark price of the token.
  #[view(get(rename = mark_price))]
  mark_px: Decimal,
  /// The prev day price of the token.
  #[view(get(rename = prev_day_price))]
  prev_day_px: Decimal,
  /// The genesis information of the token.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  genesis: Option<TokenGenesis>,
  /// The deployed address of the token.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  deployer: Option<Address>,
  /// The deployment gas cost, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  deploy_gas: Option<Decimal>,
  /// The UTC deployment timestamp of the token.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_utc_timestamp"
    )
  )]
  deploy_time: Option<Timestamp>,
  /// The seeded USDC.
  seeded_usdc: Decimal,
  /// The non-circulating user balances.
  #[view(get(by = ref), get(name = non_circulating_user_balances_ref, attrs(inline)))]
  non_circulating_user_balances: ImmutableSlice<UserBalance>,
  /// The future emissions.
  future_emissions: Decimal,
}
