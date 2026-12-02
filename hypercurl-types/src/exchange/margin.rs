use alloy_primitives::Address;
use derive_more::{Display, IsVariant};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::Decimal;

/// L1 action updating cross or isolated leverage (`"type": "updateLeverage"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UpdateLeverageAction {
  asset: u32,
  is_cross: bool,
  leverage: u32,
}

impl UpdateLeverageAction {
  /// Creates an `updateLeverage` action.
  #[inline(always)]
  pub const fn new(asset: u32, is_cross: bool, leverage: u32) -> Self {
    Self {
      asset,
      is_cross,
      leverage,
    }
  }

  /// Returns the asset index.
  #[inline(always)]
  pub const fn asset(&self) -> u32 {
    self.asset
  }

  /// Returns `true` for cross margin, `false` for isolated margin.
  #[inline(always)]
  pub const fn is_cross(&self) -> bool {
    self.is_cross
  }

  /// Returns the target leverage multiplier.
  #[inline(always)]
  pub const fn leverage(&self) -> u32 {
    self.leverage
  }
}

/// L1 action adjusting isolated position margin (`"type": "updateIsolatedMargin"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UpdateIsolatedMarginAction {
  asset: u32,
  is_buy: bool,
  ntli: i64,
}

impl UpdateIsolatedMarginAction {
  /// Creates an `updateIsolatedMargin` action (`ntli` is signed micro-USD, 1e6 = $1).
  #[inline(always)]
  pub const fn new(asset: u32, is_buy: bool, ntli: i64) -> Self {
    Self {
      asset,
      is_buy,
      ntli,
    }
  }

  /// Returns the asset index.
  #[inline(always)]
  pub const fn asset(&self) -> u32 {
    self.asset
  }

  /// Returns `true` for a long position, `false` for a short position.
  #[inline(always)]
  pub const fn is_buy(&self) -> bool {
    self.is_buy
  }

  /// Returns the signed margin delta in micro-USD (1e6 = $1).
  #[inline(always)]
  pub const fn ntli(&self) -> i64 {
    self.ntli
  }
}

/// L1 action topping up isolated-only margin (`"type": "topUpIsolatedOnlyMargin"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TopUpIsolatedOnlyMarginAction {
  asset: u32,
  leverage: Decimal,
}

impl TopUpIsolatedOnlyMarginAction {
  /// Creates a `topUpIsolatedOnlyMargin` action.
  #[inline]
  pub fn new(asset: u32, leverage: Decimal) -> Self {
    Self {
      asset,
      leverage: leverage.normalize(),
    }
  }

  /// Returns the asset index.
  #[inline(always)]
  pub const fn asset(&self) -> u32 {
    self.asset
  }

  /// Returns the target leverage decimal.
  #[inline(always)]
  pub const fn leverage(&self) -> Decimal {
    self.leverage
  }
}

/// Operation kind for [`BorrowLendAction`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[display("{}", self.as_str())]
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

impl BorrowLendOperation {
  /// Returns the canonical wire string.
  #[inline(always)]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Supply => "supply",
      Self::Withdraw => "withdraw",
      Self::Borrow => "borrow",
      Self::Repay => "repay",
    }
  }
}

/// L1 borrow/lend action (`"type": "borrowLend"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendAction {
  operation: BorrowLendOperation,
  token: u64,
  amount: Option<Decimal>,
}

impl BorrowLendAction {
  /// Creates a `borrowLend` action with an explicit amount.
  #[inline]
  pub fn new(operation: BorrowLendOperation, token: u64, amount: Option<Decimal>) -> Self {
    Self {
      operation,
      token,
      amount: amount.map(Decimal::normalize),
    }
  }

  /// Returns the borrow/lend operation kind.
  #[inline(always)]
  pub const fn operation(&self) -> BorrowLendOperation {
    self.operation
  }

  /// Returns the token index.
  #[inline(always)]
  pub const fn token(&self) -> u64 {
    self.token
  }

  /// Returns the optional amount (`None` means max/full balance where supported).
  #[inline(always)]
  pub const fn amount(&self) -> Option<Decimal> {
    self.amount
  }
}

/// L1 action creating a sub-account (`"type": "createSubAccount"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CreateSubAccountAction {
  name: SmolStr,
}

impl CreateSubAccountAction {
  /// Creates a `createSubAccount` action.
  #[inline]
  pub fn new(name: impl Into<SmolStr>) -> Self {
    Self { name: name.into() }
  }

  /// Returns the sub-account display name.
  #[inline(always)]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }
}

/// L1 action renaming a sub-account (`"type": "subAccountModify"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountModifyAction {
  sub_account_user: Address,
  name: SmolStr,
}

impl SubAccountModifyAction {
  /// Creates a `subAccountModify` action.
  #[inline]
  pub fn new(sub_account_user: Address, name: impl Into<SmolStr>) -> Self {
    Self {
      sub_account_user,
      name: name.into(),
    }
  }

  /// Returns the sub-account address.
  #[inline(always)]
  pub const fn sub_account_user(&self) -> Address {
    self.sub_account_user
  }

  /// Returns the new sub-account name.
  #[inline(always)]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }
}

/// L1 action transferring USDC between master and sub-account (`"type": "subAccountTransfer"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountTransferAction {
  sub_account_user: Address,
  is_deposit: bool,
  usd: u64,
}

impl SubAccountTransferAction {
  /// Creates a `subAccountTransfer` action (`usd` is in micro-USD, 1e6 = $1).
  #[inline(always)]
  pub const fn new(sub_account_user: Address, is_deposit: bool, usd: u64) -> Self {
    Self {
      sub_account_user,
      is_deposit,
      usd,
    }
  }

  /// Returns the sub-account address.
  #[inline(always)]
  pub const fn sub_account_user(&self) -> Address {
    self.sub_account_user
  }

  /// Returns `true` for deposit into sub-account, `false` for withdrawal.
  #[inline(always)]
  pub const fn is_deposit(&self) -> bool {
    self.is_deposit
  }

  /// Returns the transfer amount in micro-USD (1e6 = $1).
  #[inline(always)]
  pub const fn usd(&self) -> u64 {
    self.usd
  }
}

/// L1 action transferring a spot token between master and sub-account (`"type": "subAccountSpotTransfer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountSpotTransferAction {
  sub_account_user: Address,
  is_deposit: bool,
  token: SmolStr,
  amount: Decimal,
}

impl SubAccountSpotTransferAction {
  /// Creates a `subAccountSpotTransfer` action.
  #[inline]
  pub fn new(
    sub_account_user: Address,
    is_deposit: bool,
    token: impl Into<SmolStr>,
    amount: Decimal,
  ) -> Self {
    Self {
      sub_account_user,
      is_deposit,
      token: token.into(),
      amount: amount.normalize(),
    }
  }

  /// Returns the sub-account address.
  #[inline(always)]
  pub const fn sub_account_user(&self) -> Address {
    self.sub_account_user
  }

  /// Returns `true` for deposit into sub-account, `false` for withdrawal.
  #[inline(always)]
  pub const fn is_deposit(&self) -> bool {
    self.is_deposit
  }

  /// Returns the spot token identifier (`"NAME:0x..."`).
  #[inline(always)]
  pub fn token(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the token transfer amount.
  #[inline(always)]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }
}

/// L1 action creating a vault (`"type": "createVault"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CreateVaultAction {
  name: SmolStr,
  description: SmolStr,
  initial_usd: u64,
  nonce: u64,
}

impl CreateVaultAction {
  /// Creates a `createVault` action (`initial_usd` in micro-USD).
  #[inline]
  pub fn new(
    name: impl Into<SmolStr>,
    description: impl Into<SmolStr>,
    initial_usd: u64,
    nonce: u64,
  ) -> Self {
    Self {
      name: name.into(),
      description: description.into(),
      initial_usd,
      nonce,
    }
  }

  /// Returns the vault name.
  #[inline(always)]
  pub fn name(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the vault description.
  #[inline(always)]
  pub fn description(&self) -> &str {
    self.description.as_str()
  }

  /// Returns the initial deposit in micro-USD.
  #[inline(always)]
  pub const fn initial_usd(&self) -> u64 {
    self.initial_usd
  }

  /// Returns the vault creation nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// L1 action depositing to or withdrawing from a vault (`"type": "vaultTransfer"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultTransferAction {
  vault_address: Address,
  is_deposit: bool,
  usd: u64,
}

impl VaultTransferAction {
  /// Creates a `vaultTransfer` action (`usd` in micro-USD, 1e6 = $1).
  #[inline(always)]
  pub const fn new(vault_address: Address, is_deposit: bool, usd: u64) -> Self {
    Self {
      vault_address,
      is_deposit,
      usd,
    }
  }

  /// Returns the vault address.
  #[inline(always)]
  pub const fn vault_address(&self) -> Address {
    self.vault_address
  }

  /// Returns `true` for deposit, `false` for withdrawal.
  #[inline(always)]
  pub const fn is_deposit(&self) -> bool {
    self.is_deposit
  }

  /// Returns the transfer amount in micro-USD.
  #[inline(always)]
  pub const fn usd(&self) -> u64 {
    self.usd
  }
}

/// L1 action distributing vault profits (`"type": "vaultDistribute"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultDistributeAction {
  vault_address: Address,
  usd: u64,
}

impl VaultDistributeAction {
  /// Creates a `vaultDistribute` action (`usd` in micro-USD).
  #[inline(always)]
  pub const fn new(vault_address: Address, usd: u64) -> Self {
    Self { vault_address, usd }
  }

  /// Returns the vault address.
  #[inline(always)]
  pub const fn vault_address(&self) -> Address {
    self.vault_address
  }

  /// Returns the distribution amount in micro-USD.
  #[inline(always)]
  pub const fn usd(&self) -> u64 {
    self.usd
  }
}

/// L1 action modifying vault settings (`"type": "vaultModify"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultModifyAction {
  vault_address: Address,
  allow_deposits: Option<bool>,
  always_close_on_withdraw: Option<bool>,
}

impl VaultModifyAction {
  /// Creates a `vaultModify` action.
  #[inline(always)]
  pub const fn new(
    vault_address: Address,
    allow_deposits: Option<bool>,
    always_close_on_withdraw: Option<bool>,
  ) -> Self {
    Self {
      vault_address,
      allow_deposits,
      always_close_on_withdraw,
    }
  }

  /// Returns the vault address.
  #[inline(always)]
  pub const fn vault_address(&self) -> Address {
    self.vault_address
  }

  /// Returns the `allowDeposits` setting, if updated.
  #[inline(always)]
  pub const fn allow_deposits(&self) -> Option<bool> {
    self.allow_deposits
  }

  /// Returns the `alwaysCloseOnWithdraw` setting, if updated.
  #[inline(always)]
  pub const fn always_close_on_withdraw(&self) -> Option<bool> {
    self.always_close_on_withdraw
  }
}

/// L1 action transferring HIP-3 liquidator funds (`"type": "hip3LiquidatorTransfer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Hip3LiquidatorTransferAction {
  dex: SmolStr,
  ntl: u64,
  is_deposit: bool,
}

impl Hip3LiquidatorTransferAction {
  /// Creates a `hip3LiquidatorTransfer` action.
  #[inline]
  pub fn new(dex: impl Into<SmolStr>, ntl: u64, is_deposit: bool) -> Self {
    Self {
      dex: dex.into(),
      ntl,
      is_deposit,
    }
  }

  /// Returns the target HIP-3 DEX name.
  #[inline(always)]
  pub fn dex(&self) -> &str {
    self.dex.as_str()
  }

  /// Returns the notional transfer amount.
  #[inline(always)]
  pub const fn ntl(&self) -> u64 {
    self.ntl
  }

  /// Returns `true` for deposit, `false` for withdrawal.
  #[inline(always)]
  pub const fn is_deposit(&self) -> bool {
    self.is_deposit
  }
}
