use super::{
  DeployerTradingFeeShare, PairDeployAuctionStatus, SpotPairIndex, TokenBalance, TokenIndex,
  TokenSpecification, UserBalance,
};
use crate::{
  Decimal, ImmutableSlice,
  info::{TokenSymbol, prediction::OutcomeBalanceIdentifier},
};

#[cfg(feature = "serde")]
use crate::utils::serde::str_u128;
use alloy_primitives::Address;
use derive_more::From;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use vitrina::View;

/// The deployment state for a spot token.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenDeployState {
  /// The token identifier.
  token: TokenIndex,
  /// The token metadata specification.
  #[view(get(rename = token_specification))]
  spec: TokenSpecification,
  /// The full name of the token, if available.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  full_name: Option<SmolStr>,
  /// The deployer trading fee share.
  deployer_trading_fee_share: DeployerTradingFeeShare,
  /// The spots associated with the token.
  #[view(get(by = ref), get(name = spots_ref, attrs(inline)))]
  spots: ImmutableSlice<SpotPairIndex>,
  /// The maximum supply of the token, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  max_supply: Option<Decimal>,
  /// The hyperliquidity genesis balance.
  hyperliquidity_genesis_balance: Decimal,
  /// The total genesis balance in wei.
  #[cfg_attr(feature = "serde", serde(with = "str_u128"))]
  total_genesis_balance_wei: u128,
  /// The user genesis balances.
  #[view(get(by = ref), get(name = user_genesis_balances_ref, attrs(inline)))]
  user_genesis_balances: ImmutableSlice<UserBalance>,
  /// The existing token genesis balances.
  #[view(get(by = ref), get(name = existing_token_genesis_balances_ref, attrs(inline)))]
  existing_token_genesis_balances: ImmutableSlice<TokenBalance>,
  /// The blacklist users.
  #[view(get(by = ref), get(name = blacklist_users_ref, attrs(inline)))]
  blacklist_users: ImmutableSlice<Address>,
}

/// The deployment state for a spot market.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DeployState {
  /// The states associated with the deploy.
  #[view(
    rename = token_states,
    get(by = ref),
    get(name = token_states_ref, attrs(inline))
  )]
  states: ImmutableSlice<TokenDeployState>,
  /// The gas auction status.
  gas_auction: PairDeployAuctionStatus,
}

/// The balance information for a specific token in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AssetBalance {
  /// The token symbol associated with the balance.
  coin: TokenSymbol,
  /// The token index associated with the token balance.
  token: TokenIndex,
  /// The total balance for the token.
  total: Decimal,
  /// The hold balance for the token.
  hold: Decimal,
  /// The entry NTL for the token.
  entry_ntl: Decimal,
  /// The spot hold for the token, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  spot_hold: Option<Decimal>,
  /// The LTV for the token, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  ltv: Option<Decimal>,
  /// The borrowed amount for the token, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  borrowed: Option<Decimal>,
  /// The supplied amount for the token, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  supplied: Option<Decimal>,
}

/// The balance information for an outcome market position in `spotClearinghouseState`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarketBalance {
  /// The outcome market balance identifier (`+<encoding>` for an active
  /// outcome side position, or `o<id>` for a settled outcome).
  coin: OutcomeBalanceIdentifier,
  /// The total balance for the market token.
  total: Decimal,
  /// The hold balance for the market token.
  hold: Decimal,
  /// The entry NTL for the market token.
  entry_ntl: Decimal,
}

/// The balance information for a specific token, which can be either a spot token or a market token.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(untagged))]
pub enum AssetOrMarketBalance {
  /// Asset token balance.
  Asset(AssetBalance),
  /// Market token balance.
  Market(MarketBalance),
}

/// Escrowed balance
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EvmEscrow {
  /// The token symbol for the escrowed balance.
  coin: TokenSymbol,
  /// The token identifier for the escrowed balance.
  token: TokenIndex,
  /// The total balance for the escrowed token.
  total: Decimal,
}

/// Token ratio information
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct TokenRatio {
  /// The token identifier for the ratio.
  token: TokenIndex,
  /// The ratio for the token.
  ratio: Decimal,
}

/// Token availability information after maintenance.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct TokenToAvailableAfterMaintenance {
  /// The token identifier for the availability information.
  token: TokenIndex,
  /// The amount available after maintenance for the token.
  amount: Decimal,
}

/// Account summary for spot trading
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ClearinghouseState {
  /// Whether portfolio margin is enabled.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  portfolio_margin_enabled: Option<bool>,
  /// The balances for the clearing house state.
  #[view(get(by = ref), get(name = balances_ref, attrs(inline)))]
  balances: ImmutableSlice<AssetOrMarketBalance>,
  /// The EVM escrows for the clearing house state.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  evm_escrows: Option<ImmutableSlice<EvmEscrow>>,
  /// The portfolio margin ratio.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  portfolio_margin_ratio: Option<Decimal>,
  /// The token to portfolio borrow ratio.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  token_to_portfolio_borrow_ratio: Option<ImmutableSlice<TokenRatio>>,
  /// The token to portfolio supply ratio.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  token_to_portfolio_supply_ratio: Option<ImmutableSlice<TokenRatio>>,
  /// The token to available after maintenance.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  token_to_available_after_maintenance: Option<ImmutableSlice<TokenToAvailableAfterMaintenance>>,
}

impl ClearinghouseState {
  /// Returns a reference to the EVM escrows for the clearing house state.
  #[inline(always)]
  pub fn evm_escrows_ref(&self) -> &[EvmEscrow] {
    self.evm_escrows.as_deref().unwrap_or_default()
  }

  /// Returns a reference to the token to portfolio borrow ratio.
  #[inline(always)]
  pub fn token_to_portfolio_borrow_ratio_ref(&self) -> &[TokenRatio] {
    self
      .token_to_portfolio_borrow_ratio
      .as_deref()
      .unwrap_or_default()
  }

  /// Returns a reference to the token to portfolio supply ratio.
  #[inline(always)]
  pub fn token_to_portfolio_supply_ratio_ref(&self) -> &[TokenRatio] {
    self
      .token_to_portfolio_supply_ratio
      .as_deref()
      .unwrap_or_default()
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
