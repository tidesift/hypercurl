use derive_more::Display;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, ImmutableSlice, IntoUtf8Bytes, Utf8Bytes, info::spot::TokenIndex};

/// Principal basis and current accrued value for a borrow or supply leg inside [`BorrowLendTokenState`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendAmount {
  /// The principal basis amount.
  basis: Decimal,
  /// The current balance including accrued interest.
  value: Decimal,
}

/// Per-token borrow and supply legs inside [`BorrowLendUserState`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendTokenState {
  /// The user's borrowed position for this token.
  borrow: BorrowLendAmount,
  /// The user's supplied position for this token.
  supply: BorrowLendAmount,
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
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
  Other(Utf8Bytes),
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
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "healthy" => Self::Healthy,
      "atRisk" => Self::AtRisk,
      "unhealthy" => Self::Unhealthy,
      "marketLiquidatable" => Self::MarketLiquidatable,
      "backstopLiquidatable" => Self::BackstopLiquidatable,
      "liquidatable" => Self::Liquidatable,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(BorrowLendHealth, "a borrow/lend health status string");

/// User borrow/lend positions and margin health returned by `borrowLendUserState`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendUserState {
  /// The per-token borrow/lend positions.
  #[view(get(by = ref), get(name = token_to_state_ref, attrs(inline)))]
  token_to_state: ImmutableSlice<BorrowLendTokenStateEntry>,
  /// The overall borrow/lend margin health status.
  health: BorrowLendHealth,
  /// The numeric health factor, or `None` when no borrows are open.
  #[cfg_attr(feature = "serde", serde(default))]
  health_factor: Option<Decimal>,
}

/// Reserve metrics for a single borrow/lend token returned by `borrowLendReserveState`
/// and `allBorrowLendReserveStates`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendReserveState {
  /// The annualized borrow interest rate.
  borrow_yearly_rate: Decimal,
  /// The annualized supply interest rate.
  supply_yearly_rate: Decimal,
  /// The available reserve token balance (supplied minus borrowed).
  balance: Decimal,
  /// The reserve utilization ratio (`total_borrowed / total_supplied`).
  utilization: Decimal,
  /// The oracle price of the reserve token in USD.
  oracle_px: Decimal,
  /// The loan-to-value (LTV) collateral weight for this token.
  ltv: Decimal,
  /// The total supplied token amount across all lenders.
  total_supplied: Decimal,
  /// The total borrowed token amount across all borrowers.
  total_borrowed: Decimal,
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
