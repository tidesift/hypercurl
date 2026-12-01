use derive_more::{Display, IsVariant};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{Decimal, ImmutableSlice, info::spot::TokenIndex};

/// Principal basis and current accrued value for a borrow or supply leg inside [`BorrowLendTokenState`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendAmount {
  basis: Decimal,
  value: Decimal,
}

impl BorrowLendAmount {
  /// Returns the principal basis amount.
  #[inline(always)]
  pub const fn basis(&self) -> &Decimal {
    &self.basis
  }

  /// Returns the current balance including accrued interest.
  #[inline(always)]
  pub const fn value(&self) -> &Decimal {
    &self.value
  }
}

/// Per-token borrow and supply legs inside [`BorrowLendUserState`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendTokenState {
  borrow: BorrowLendAmount,
  supply: BorrowLendAmount,
}

impl BorrowLendTokenState {
  /// Returns the user's borrowed position for this token.
  #[inline(always)]
  pub const fn borrow(&self) -> &BorrowLendAmount {
    &self.borrow
  }

  /// Returns the user's supplied position for this token.
  #[inline(always)]
  pub const fn supply(&self) -> &BorrowLendAmount {
    &self.supply
  }
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[tokenIndex, state]` entry inside [`BorrowLendUserState::token_to_state`].
    BorrowLendTokenStateEntry {
      @copy token: TokenIndex => "spot token index",
      state: BorrowLendTokenState => "user borrow/lend position for the token",
    }
  ),
);

/// Overall borrow/lend margin health status reported inside [`BorrowLendUserState`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum BorrowLendHealth {
  /// Collateral comfortably covers borrows (`"healthy"`).
  Healthy,
  /// Collateral cushion is approaching liquidation thresholds (`"atRisk"`).
  AtRisk,
  /// Position is unhealthy (`"unhealthy"`).
  Unhealthy,
  /// Position is eligible for market liquidation (`"marketLiquidatable"`).
  MarketLiquidatable,
  /// Position is eligible for backstop liquidation (`"backstopLiquidatable"`).
  BackstopLiquidatable,
  /// Position is eligible for liquidation (`"liquidatable"`).
  Liquidatable,
  /// A health state not yet explicitly modeled by this crate.
  Other(SmolStr),
}

impl BorrowLendHealth {
  /// Returns the wire-format health string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Healthy => "healthy",
      Self::AtRisk => "atRisk",
      Self::Unhealthy => "unhealthy",
      Self::MarketLiquidatable => "marketLiquidatable",
      Self::BackstopLiquidatable => "backstopLiquidatable",
      Self::Liquidatable => "liquidatable",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "healthy" => Self::Healthy,
      "atRisk" => Self::AtRisk,
      "unhealthy" => Self::Unhealthy,
      "marketLiquidatable" => Self::MarketLiquidatable,
      "backstopLiquidatable" => Self::BackstopLiquidatable,
      "liquidatable" => Self::Liquidatable,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(BorrowLendHealth, "a borrow/lend health status string");

/// User borrow/lend positions and margin health returned by `borrowLendUserState`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendUserState {
  token_to_state: ImmutableSlice<BorrowLendTokenStateEntry>,
  health: BorrowLendHealth,
  #[cfg_attr(feature = "serde", serde(default))]
  health_factor: Option<Decimal>,
}

impl BorrowLendUserState {
  /// Returns per-token borrow/lend positions as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn token_to_state(&self) -> &ImmutableSlice<BorrowLendTokenStateEntry> {
    &self.token_to_state
  }

  /// Returns per-token borrow/lend positions as a slice.
  #[inline(always)]
  pub fn token_to_state_ref(&self) -> &[BorrowLendTokenStateEntry] {
    self.token_to_state.as_ref()
  }

  /// Returns the overall borrow/lend margin health status.
  #[inline(always)]
  pub const fn health(&self) -> &BorrowLendHealth {
    &self.health
  }

  /// Returns the numeric health factor, or `None` when no borrows are open.
  #[inline(always)]
  pub const fn health_factor(&self) -> Option<&Decimal> {
    self.health_factor.as_ref()
  }
}

/// Reserve metrics for a single borrow/lend token returned by `borrowLendReserveState`
/// and `allBorrowLendReserveStates`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendReserveState {
  borrow_yearly_rate: Decimal,
  supply_yearly_rate: Decimal,
  balance: Decimal,
  utilization: Decimal,
  oracle_px: Decimal,
  ltv: Decimal,
  total_supplied: Decimal,
  total_borrowed: Decimal,
}

impl BorrowLendReserveState {
  /// Returns the annualized borrow interest rate.
  #[inline(always)]
  pub const fn borrow_yearly_rate(&self) -> &Decimal {
    &self.borrow_yearly_rate
  }

  /// Returns the annualized supply interest rate.
  #[inline(always)]
  pub const fn supply_yearly_rate(&self) -> &Decimal {
    &self.supply_yearly_rate
  }

  /// Returns the available reserve token balance (supplied minus borrowed).
  #[inline(always)]
  pub const fn balance(&self) -> &Decimal {
    &self.balance
  }

  /// Returns the reserve utilization ratio (`total_borrowed / total_supplied`).
  #[inline(always)]
  pub const fn utilization(&self) -> &Decimal {
    &self.utilization
  }

  /// Returns the oracle price of the reserve token in USD.
  #[inline(always)]
  pub const fn oracle_px(&self) -> &Decimal {
    &self.oracle_px
  }

  /// Returns the loan-to-value (LTV) collateral weight for this token.
  #[inline(always)]
  pub const fn ltv(&self) -> &Decimal {
    &self.ltv
  }

  /// Returns total supplied token amount across all lenders.
  #[inline(always)]
  pub const fn total_supplied(&self) -> &Decimal {
    &self.total_supplied
  }

  /// Returns total borrowed token amount across all borrowers.
  #[inline(always)]
  pub const fn total_borrowed(&self) -> &Decimal {
    &self.total_borrowed
  }
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[tokenIndex, reserveState]` entry returned by `allBorrowLendReserveStates`.
    BorrowLendReserveStateEntry {
      @copy token: TokenIndex => "spot token index",
      state: BorrowLendReserveState => "reserve state for the token",
    }
  ),
);
