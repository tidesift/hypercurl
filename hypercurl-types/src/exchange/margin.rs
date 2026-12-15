use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, Utf8Bytes};

use super::normalize_opt_decimal;

/// L1 action updating cross or isolated leverage (`"type": "updateLeverage"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UpdateLeverageAction {
  /// The asset index.
  asset: u32,
  /// `true` for cross margin, `false` for isolated margin.
  is_cross: bool,
  /// The target leverage multiplier.
  leverage: u32,
}

/// L1 action adjusting isolated position margin (`"type": "updateIsolatedMargin"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UpdateIsolatedMarginAction {
  /// The asset index.
  asset: u32,
  /// `true` for a long position, `false` for a short position.
  is_buy: bool,
  /// The signed margin delta in micro-USD (1e6 = $1).
  ntli: i64,
}

/// L1 action topping up isolated-only margin (`"type": "topUpIsolatedOnlyMargin"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TopUpIsolatedOnlyMarginAction {
  /// The asset index.
  asset: u32,
  /// The target leverage decimal.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  leverage: Decimal,
}

/// Operation kind for [`BorrowLendAction`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "camelCase",
  is(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum BorrowLendOperation {
  /// Supply liquidity (`"supply"`).
  Supply,
  /// Withdraw supplied liquidity (`"withdraw"`).
  Withdraw,
  /// Borrow liquidity (`"borrow"`).
  Borrow,
  /// Repay borrowed liquidity (`"repay"`).
  Repay,
}

/// L1 borrow/lend action (`"type": "borrowLend"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendAction {
  /// The borrow/lend operation kind.
  operation: BorrowLendOperation,
  /// The token index.
  token: u64,
  /// The optional amount (`None` means max/full balance where supported).
  #[view(new(fn = normalize_opt_decimal), get(by = copy))]
  amount: Option<Decimal>,
}

/// L1 action creating a sub-account (`"type": "createSubAccount"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CreateSubAccountAction {
  /// The sub-account display name.
  #[view(new(into))]
  name: Utf8Bytes,
}

/// L1 action renaming a sub-account (`"type": "subAccountModify"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountModifyAction {
  /// The sub-account address.
  #[view(get(by = copy))]
  sub_account_user: Address,
  /// The new sub-account name.
  #[view(new(into), get(const = false))]
  name: Utf8Bytes,
}

/// L1 action transferring USDC between master and sub-account (`"type": "subAccountTransfer"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountTransferAction {
  /// The sub-account address.
  #[view(get(by = copy))]
  sub_account_user: Address,
  /// `true` for deposit into sub-account, `false` for withdrawal.
  is_deposit: bool,
  /// The transfer amount in micro-USD (1e6 = $1).
  usd: u64,
}

/// L1 action transferring a spot token between master and sub-account (`"type": "subAccountSpotTransfer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountSpotTransferAction {
  /// The sub-account address.
  #[view(get(by = copy))]
  sub_account_user: Address,
  /// `true` for deposit into sub-account, `false` for withdrawal.
  is_deposit: bool,
  /// The spot token identifier (`"NAME:0x..."`).
  #[view(new(into), get(const = false))]
  token: Utf8Bytes,
  /// The token transfer amount.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  amount: Decimal,
}

/// L1 action creating a vault (`"type": "createVault"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CreateVaultAction {
  /// The vault name.
  #[view(new(into), get(const = false))]
  name: Utf8Bytes,
  /// The vault description.
  #[view(new(into), get(const = false))]
  description: Utf8Bytes,
  /// The initial deposit in micro-USD.
  initial_usd: u64,
  /// The vault creation nonce.
  nonce: u64,
}

/// L1 action depositing to or withdrawing from a vault (`"type": "vaultTransfer"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultTransferAction {
  /// The vault address.
  #[view(get(by = copy))]
  vault_address: Address,
  /// `true` for deposit, `false` for withdrawal.
  is_deposit: bool,
  /// The transfer amount in micro-USD.
  usd: u64,
}

/// L1 action distributing vault profits (`"type": "vaultDistribute"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultDistributeAction {
  /// The vault address.
  #[view(get(by = copy))]
  vault_address: Address,
  /// The distribution amount in micro-USD.
  usd: u64,
}

/// L1 action modifying vault settings (`"type": "vaultModify"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultModifyAction {
  /// The vault address.
  #[view(get(by = copy))]
  vault_address: Address,
  /// The `allowDeposits` setting, if updated.
  allow_deposits: Option<bool>,
  /// The `alwaysCloseOnWithdraw` setting, if updated.
  always_close_on_withdraw: Option<bool>,
}

/// L1 action transferring HIP-3 liquidator funds (`"type": "hip3LiquidatorTransfer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Hip3LiquidatorTransferAction {
  /// The target HIP-3 DEX name.
  #[view(new(into), get(const = false))]
  dex: Utf8Bytes,
  /// The notional transfer amount.
  ntl: u64,
  /// `true` for deposit, `false` for withdrawal.
  is_deposit: bool,
}
