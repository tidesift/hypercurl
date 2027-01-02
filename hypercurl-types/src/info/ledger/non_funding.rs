use alloy_primitives::Address;
use derive_more::{Display, From};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use super::LedgerUpdate;
use crate::{
  Decimal, ImmutableSlice, IntoUtf8Bytes, UnknownMessage, Utf8Bytes,
  info::{
    TokenSymbol,
    perps::{DexName, PerpsMarketIdentifier},
  },
};

/// Type alias for a non-funding ledger update entry returned by `userNonFundingLedgerUpdates`.
pub type UserNonFundingLedgerUpdate = LedgerUpdate<NonFundingLedgerDelta>;

/// Account or DEX endpoint referenced by [`SendDelta`] (`sourceDex` / `destinationDex`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum TransferDex {
  /// The native perpetuals DEX (`""`).
  MainPerp,
  /// The spot clearinghouse (`"spot"`).
  Spot,
  /// A builder-deployed HIP-3 perpetual DEX (e.g., `"xyz"`).
  Hip3(DexName),
}

impl TransferDex {
  /// Returns the wire-format account/DEX string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::MainPerp => "",
      Self::Spot => "spot",
      Self::Hip3(dex) => dex.as_str(),
    }
  }

  /// Returns the HIP-3 DEX name if this endpoint refers to a builder-deployed perpetual DEX.
  #[inline(always)]
  pub const fn hip3(&self) -> Option<&DexName> {
    match self {
      Self::Hip3(dex) => Some(dex),
      Self::MainPerp | Self::Spot => None,
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "" => Self::MainPerp,
      "spot" => Self::Spot,
      _ => Self::Hip3(DexName::new(src.into_utf8_bytes())),
    }
  }
}

impl AsRef<str> for TransferDex {
  #[inline(always)]
  fn as_ref(&self) -> &str {
    self.as_str()
  }
}

impl From<&str> for TransferDex {
  #[inline(always)]
  fn from(s: &str) -> Self {
    Self::from_str_inner(s)
  }
}

impl From<Utf8Bytes> for TransferDex {
  #[inline(always)]
  fn from(s: Utf8Bytes) -> Self {
    Self::from_str_inner(s)
  }
}

impl From<String> for TransferDex {
  #[inline(always)]
  fn from(s: String) -> Self {
    Self::from_str_inner(s)
  }
}

impl From<DexName> for TransferDex {
  #[inline(always)]
  fn from(dex: DexName) -> Self {
    Self::from_str_inner(Utf8Bytes::from(dex))
  }
}

impl core::str::FromStr for TransferDex {
  type Err = core::convert::Infallible;

  #[inline(always)]
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    Ok(Self::from_str_inner(s))
  }
}

impl PartialEq<str> for TransferDex {
  #[inline(always)]
  fn eq(&self, other: &str) -> bool {
    self.as_str() == other
  }
}

impl PartialEq<&str> for TransferDex {
  #[inline(always)]
  fn eq(&self, other: &&str) -> bool {
    self.as_str() == *other
  }
}

impl PartialEq<TransferDex> for str {
  #[inline(always)]
  fn eq(&self, other: &TransferDex) -> bool {
    other.as_str() == self
  }
}

impl PartialEq<TransferDex> for &str {
  #[inline(always)]
  fn eq(&self, other: &TransferDex) -> bool {
    other.as_str() == *self
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, Visitor},
  };

  impl Serialize for TransferDex {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      serializer.serialize_str(self.as_str())
    }
  }

  impl<'de> Deserialize<'de> for TransferDex {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct TransferDexVisitor;

      impl Visitor<'_> for TransferDexVisitor {
        type Value = TransferDex;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a transfer account or DEX name string")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: Error,
        {
          Ok(TransferDex::from_str_inner(value))
        }

        fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
        where
          E: Error,
        {
          Ok(TransferDex::from_str_inner(value))
        }
      }

      deserializer.deserialize_str(TransferDexVisitor)
    }
  }
};

/// Margin leverage mode reported on a [`LiquidationDelta`] (`"Cross"` or `"Isolated"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum LiquidationLeverageType {
  /// Cross-margin liquidation (`"Cross"`).
  Cross,
  /// Isolated-margin liquidation (`"Isolated"`).
  Isolated,
  /// A liquidation leverage type not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl LiquidationLeverageType {
  /// Returns the wire-format liquidation leverage type string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Cross => "Cross",
      Self::Isolated => "Isolated",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "Cross" => Self::Cross,
      "Isolated" => Self::Isolated,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

crate::info::open_str_enum_impls!(
  LiquidationLeverageType,
  "a liquidation leverage type string"
);

/// Operation kind reported on a [`BorrowLendDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum BorrowLendOperation {
  /// Supply collateral (`"supply"`).
  Supply,
  /// Withdraw supplied collateral (`"withdraw"`).
  Withdraw,
  /// Borrow an asset (`"borrow"`).
  Borrow,
  /// Repay a borrowed asset (`"repay"`).
  Repay,
  /// A borrow/lend operation not recognized by this version of the crate.
  Other(Utf8Bytes),
}

impl BorrowLendOperation {
  /// Returns the wire-format operation name.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Supply => "supply",
      Self::Withdraw => "withdraw",
      Self::Borrow => "borrow",
      Self::Repay => "repay",
      Self::Other(other) => other.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "supply" => Self::Supply,
      "withdraw" => Self::Withdraw,
      "borrow" => Self::Borrow,
      "repay" => Self::Repay,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(BorrowLendOperation, "a borrow/lend operation name string");

/// A single forcibly liquidated perpetual position within [`LiquidationDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidatedPosition {
  /// The liquidated perpetual market identifier.
  #[view(get(name = coin_ref, type = &str, fn = PerpsMarketIdentifier::as_str, attrs(inline)))]
  coin: PerpsMarketIdentifier,
  /// The signed size of the liquidated position.
  szi: Decimal,
}

/// Bridge deposit delta (`"deposit"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DepositDelta {
  /// The deposited USDC amount.
  usdc: Decimal,
}

/// Bridge withdrawal delta (`"withdraw"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WithdrawDelta {
  /// The withdrawn USDC amount.
  usdc: Decimal,
  /// The withdrawal nonce.
  nonce: u64,
  /// The withdrawal fee in USDC.
  fee: Decimal,
}

/// User-to-user USDC transfer delta (`"internalTransfer"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct InternalTransferDelta {
  /// The transferred USDC amount.
  usdc: Decimal,
  /// The sender address.
  #[view(get(by = ref))]
  user: Address,
  /// The recipient address.
  #[view(get(by = ref))]
  destination: Address,
  /// The transfer fee in USDC.
  fee: Decimal,
}

/// Master/sub-account USDC transfer delta (`"subAccountTransfer"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountTransferDelta {
  /// The transferred USDC amount.
  usdc: Decimal,
  /// The source account address.
  #[view(get(by = ref))]
  user: Address,
  /// The destination account address.
  #[view(get(by = ref))]
  destination: Address,
}

/// Spot-to-perp or perp-to-spot USDC transfer delta (`"accountClassTransfer"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountClassTransferDelta {
  /// The transferred USDC amount.
  usdc: Decimal,
  /// `true` when transferring from spot to perp, or `false` from perp to spot.
  to_perp: bool,
}

/// Spot token transfer delta (`"spotTransfer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotTransferDelta {
  /// The transferred spot token symbol.
  #[view(get(name = token_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  token: TokenSymbol,
  /// The token amount transferred.
  amount: Decimal,
  /// The USDC valuation of the transfer.
  usdc_value: Decimal,
  /// The sender address.
  #[view(get(by = ref))]
  user: Address,
  /// The recipient address.
  #[view(get(by = ref))]
  destination: Address,
  /// The transfer fee.
  fee: Decimal,
  /// The native token fee component.
  native_token_fee: Decimal,
  /// The transfer nonce, if present.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  nonce: Option<u64>,
  /// The fee token symbol (empty string when no fee token applies).
  #[view(get(by = ref), get(name = fee_token_ref, attrs(inline)))]
  fee_token: Utf8Bytes,
}

/// Cross-account / cross-DEX asset send delta (`"send"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SendDelta {
  /// The sender address.
  #[view(get(by = ref))]
  user: Address,
  /// The recipient address.
  #[view(get(by = ref))]
  destination: Address,
  /// The source account/DEX endpoint.
  source_dex: TransferDex,
  /// The destination account/DEX endpoint.
  destination_dex: TransferDex,
  /// The transferred token symbol.
  #[view(get(name = token_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  token: TokenSymbol,
  /// The token amount sent.
  amount: Decimal,
  /// The USDC valuation of the transfer.
  usdc_value: Decimal,
  /// The transfer fee.
  fee: Decimal,
  /// The native token fee component.
  native_token_fee: Decimal,
  /// The transfer nonce, if present.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  nonce: Option<u64>,
  /// The fee token symbol (empty string when no fee token applies).
  #[view(get(by = ref), get(name = fee_token_ref, attrs(inline)))]
  fee_token: Utf8Bytes,
}

/// Spot token genesis allocation delta (`"spotGenesis"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotGenesisDelta {
  /// The allocated spot token symbol.
  #[view(get(name = token_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  token: TokenSymbol,
  /// The genesis token amount received.
  amount: Decimal,
}

/// Consensus staking transfer delta (`"cStakingTransfer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CStakingTransferDelta {
  /// The staking token symbol.
  #[view(get(name = token_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  token: TokenSymbol,
  /// The transferred token amount.
  amount: Decimal,
  /// `true` for a deposit into staking, or `false` for a withdrawal.
  is_deposit: bool,
}

/// Deploy gas auction payment delta (`"deployGasAuction"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DeployGasAuctionDelta {
  /// The token symbol spent on the deploy gas auction.
  #[view(get(name = token_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  token: TokenSymbol,
  /// The gas auction amount spent.
  amount: Decimal,
}

/// Referral or builder rewards claim delta (`"rewardsClaim"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RewardsClaimDelta {
  /// The claimed reward amount.
  amount: Decimal,
  /// The reward token symbol (empty string denotes the default USDC settlement asset).
  #[view(get(name = token_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  token: TokenSymbol,
}

/// Forced liquidation ledger delta (`"liquidation"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidationDelta {
  /// The total liquidated notional position value.
  liquidated_ntl_pos: Decimal,
  /// The account equity value at liquidation.
  account_value: Decimal,
  /// The margin leverage type (`Cross` or `Isolated`).
  leverage_type: LiquidationLeverageType,
  /// The liquidated positions.
  #[view(get(by = ref), get(name = liquidated_positions_ref, attrs(inline)))]
  liquidated_positions: ImmutableSlice<LiquidatedPosition>,
}

/// Vault creation delta (`"vaultCreate"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultCreateDelta {
  /// The created vault address.
  #[view(get(by = ref))]
  vault: Address,
  /// The initial USDC deposit into the vault.
  usdc: Decimal,
  /// The vault creation fee in USDC.
  fee: Decimal,
}

/// Vault deposit delta (`"vaultDeposit"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultDepositDelta {
  /// The target vault address.
  #[view(get(by = ref))]
  vault: Address,
  /// The deposited USDC amount.
  usdc: Decimal,
}

/// Vault distribution delta (`"vaultDistribution"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultDistributionDelta {
  /// The distributing vault address.
  #[view(get(by = ref))]
  vault: Address,
  /// The distributed USDC amount.
  usdc: Decimal,
}

/// Vault withdrawal delta (`"vaultWithdraw"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultWithdrawDelta {
  /// The vault address.
  #[view(get(by = ref))]
  vault: Address,
  /// The withdrawing user address.
  #[view(get(by = ref))]
  user: Address,
  /// The requested withdrawal amount in USD.
  requested_usd: Decimal,
  /// The vault leader commission charged on the withdrawal.
  commission: Decimal,
  /// The closing cost component applied to the withdrawal.
  closing_cost: Decimal,
  /// The cost basis of the withdrawn vault share.
  basis: Decimal,
  /// The net USD withdrawn after commission and closing costs.
  net_withdrawn_usd: Decimal,
}

/// Vault leader commission payout delta (`"vaultLeaderCommission"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultLeaderCommissionDelta {
  /// The user address associated with the commission payout.
  #[view(get(by = ref))]
  user: Address,
  /// The commission amount in USDC.
  usdc: Decimal,
}

/// DEX abstraction activation delta (`"activateDexAbstraction"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ActivateDexAbstractionDelta {
  /// The target DEX name.
  #[view(get(name = dex_ref, type = &str, fn = DexName::as_str, attrs(inline)))]
  dex: DexName,
  /// The collateral token symbol.
  #[view(get(name = token_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  token: TokenSymbol,
  /// The collateral amount allocated.
  amount: Decimal,
}

/// Native borrow/lend protocol operation delta (`"borrowLend"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendDelta {
  /// The token symbol supplied, withdrawn, borrowed, or repaid.
  #[view(get(name = token_ref, type = &str, fn = TokenSymbol::as_str, attrs(inline)))]
  token: TokenSymbol,
  /// The borrow/lend operation kind.
  operation: BorrowLendOperation,
  /// The principal amount for this operation.
  amount: Decimal,
  /// The accrued interest amount applied during this operation.
  interest_amount: Decimal,
}

/// Non-funding ledger delta payload returned inside `userNonFundingLedgerUpdates`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum NonFundingLedgerDelta {
  /// Bridge deposit (`"deposit"`).
  Deposit(DepositDelta),
  /// Bridge withdrawal (`"withdraw"`).
  Withdraw(WithdrawDelta),
  /// User-to-user USDC transfer (`"internalTransfer"`).
  InternalTransfer(InternalTransferDelta),
  /// Master/sub-account USDC transfer (`"subAccountTransfer"`).
  SubAccountTransfer(SubAccountTransferDelta),
  /// Spot-to-perp or perp-to-spot USDC transfer (`"accountClassTransfer"`).
  AccountClassTransfer(AccountClassTransferDelta),
  /// Spot token transfer (`"spotTransfer"`).
  SpotTransfer(SpotTransferDelta),
  /// Cross-account / cross-DEX asset send (`"send"`).
  Send(SendDelta),
  /// Spot token genesis allocation (`"spotGenesis"`).
  SpotGenesis(SpotGenesisDelta),
  /// Consensus staking transfer (`"cStakingTransfer"`).
  CStakingTransfer(CStakingTransferDelta),
  /// Deploy gas auction payment (`"deployGasAuction"`).
  DeployGasAuction(DeployGasAuctionDelta),
  /// Referral or builder rewards claim (`"rewardsClaim"`).
  RewardsClaim(RewardsClaimDelta),
  /// Forced liquidation (`"liquidation"`).
  Liquidation(LiquidationDelta),
  /// Vault creation (`"vaultCreate"`).
  VaultCreate(VaultCreateDelta),
  /// Vault deposit (`"vaultDeposit"`).
  VaultDeposit(VaultDepositDelta),
  /// Vault distribution (`"vaultDistribution"`).
  VaultDistribution(VaultDistributionDelta),
  /// Vault withdrawal (`"vaultWithdraw"`).
  VaultWithdraw(VaultWithdrawDelta),
  /// Vault leader commission payout (`"vaultLeaderCommission"`).
  VaultLeaderCommission(VaultLeaderCommissionDelta),
  /// DEX abstraction activation (`"activateDexAbstraction"`).
  ActivateDexAbstraction(ActivateDexAbstractionDelta),
  /// Native borrow/lend operation (`"borrowLend"`).
  BorrowLend(BorrowLendDelta),
  /// A ledger delta `"type"` not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// delta object written anew as JSON.
  Other(UnknownMessage),
}

impl NonFundingLedgerDelta {
  /// Returns the wire `"type"` discriminator for this ledger delta.
  #[inline(always)]
  pub fn kind(&self) -> &str {
    match self {
      Self::Deposit(_) => "deposit",
      Self::Withdraw(_) => "withdraw",
      Self::InternalTransfer(_) => "internalTransfer",
      Self::SubAccountTransfer(_) => "subAccountTransfer",
      Self::AccountClassTransfer(_) => "accountClassTransfer",
      Self::SpotTransfer(_) => "spotTransfer",
      Self::Send(_) => "send",
      Self::SpotGenesis(_) => "spotGenesis",
      Self::CStakingTransfer(_) => "cStakingTransfer",
      Self::DeployGasAuction(_) => "deployGasAuction",
      Self::RewardsClaim(_) => "rewardsClaim",
      Self::Liquidation(_) => "liquidation",
      Self::VaultCreate(_) => "vaultCreate",
      Self::VaultDeposit(_) => "vaultDeposit",
      Self::VaultDistribution(_) => "vaultDistribution",
      Self::VaultWithdraw(_) => "vaultWithdraw",
      Self::VaultLeaderCommission(_) => "vaultLeaderCommission",
      Self::ActivateDexAbstraction(_) => "activateDexAbstraction",
      Self::BorrowLend(_) => "borrowLend",
      Self::Other(unknown) => unknown.name(),
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  #[cfg(not(feature = "strict-serde"))]
  use crate::utils::serde::unknown_json::unknown_from_map_entries;
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{
      Error, MapAccess, Visitor,
      value::{MapAccessDeserializer, MapDeserializer},
    },
    ser::SerializeStruct,
  };
  use tidecurl_utils::serde_ext::BufferedValue;

  macro_rules! known_deltas {
    ($(($variant:ident, $ty:ty, $wire:literal)),+ $(,)?) => {
      #[derive(Serialize)]
      #[serde(tag = "type")]
      enum KnownDeltaRef<'a> {
        $(
          #[serde(rename = $wire)]
          $variant(&'a $ty),
        )+
      }

      impl Serialize for NonFundingLedgerDelta {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
          S: Serializer,
        {
          match self {
            $(Self::$variant(v) => KnownDeltaRef::$variant(v).serialize(serializer),)+
            Self::Other(unknown) => {
              let mut state = serializer.serialize_struct("NonFundingLedgerDelta", 1)?;
              state.serialize_field("type", unknown.name())?;
              state.end()
            }
          }
        }
      }

      #[cfg(feature = "strict-serde")]
      const KNOWN_DELTA_TYPES: &[&str] = &[$($wire),+];

      fn deserialize_after_type<'de, A>(
        kind: Utf8Bytes,
        #[allow(unused_mut)] mut map: A,
      ) -> Result<NonFundingLedgerDelta, A::Error>
      where
        A: MapAccess<'de>,
      {
        match kind.as_str() {
          $(
            $wire => <$ty>::deserialize(MapAccessDeserializer::new(map))
              .map(NonFundingLedgerDelta::$variant),
          )+
          _ => {
            #[cfg(feature = "strict-serde")]
            return Err(Error::unknown_variant(kind.as_str(), KNOWN_DELTA_TYPES));
            #[cfg(not(feature = "strict-serde"))]
            {
              let mut entries = vec![(
                BufferedValue::Str(String::from("type")),
                BufferedValue::Str(kind.as_str().to_owned()),
              )];
              while let Some((k, v)) = map.next_entry::<Utf8Bytes, BufferedValue>()? {
                entries.push((BufferedValue::Str(k.as_str().to_owned()), v));
              }
              Ok(NonFundingLedgerDelta::Other(unknown_from_map_entries(
                kind, entries,
              )))
            }
          }
        }
      }

      fn deserialize_from_entries<E>(
        kind: Utf8Bytes,
        entries: Vec<(BufferedValue, BufferedValue)>,
      ) -> Result<NonFundingLedgerDelta, E>
      where
        E: Error,
      {
        match kind.as_str() {
          $(
            $wire => {
              let rest = entries
                .into_iter()
                .filter(|(k, _)| !matches!(k, BufferedValue::Str(s) if s == "type"));
              <$ty>::deserialize(MapAccessDeserializer::new(MapDeserializer::new(rest)))
                .map(NonFundingLedgerDelta::$variant)
            }
          )+
          _ => {
            #[cfg(feature = "strict-serde")]
            {
              let _ = entries;
              Err(Error::unknown_variant(kind.as_str(), KNOWN_DELTA_TYPES))
            }
            #[cfg(not(feature = "strict-serde"))]
            Ok(NonFundingLedgerDelta::Other(unknown_from_map_entries(
              kind, entries,
            )))
          }
        }
      }
    };
  }

  known_deltas!(
    (Deposit, DepositDelta, "deposit"),
    (Withdraw, WithdrawDelta, "withdraw"),
    (InternalTransfer, InternalTransferDelta, "internalTransfer"),
    (
      SubAccountTransfer,
      SubAccountTransferDelta,
      "subAccountTransfer"
    ),
    (
      AccountClassTransfer,
      AccountClassTransferDelta,
      "accountClassTransfer"
    ),
    (SpotTransfer, SpotTransferDelta, "spotTransfer"),
    (Send, SendDelta, "send"),
    (SpotGenesis, SpotGenesisDelta, "spotGenesis"),
    (CStakingTransfer, CStakingTransferDelta, "cStakingTransfer"),
    (DeployGasAuction, DeployGasAuctionDelta, "deployGasAuction"),
    (RewardsClaim, RewardsClaimDelta, "rewardsClaim"),
    (Liquidation, LiquidationDelta, "liquidation"),
    (VaultCreate, VaultCreateDelta, "vaultCreate"),
    (VaultDeposit, VaultDepositDelta, "vaultDeposit"),
    (
      VaultDistribution,
      VaultDistributionDelta,
      "vaultDistribution"
    ),
    (VaultWithdraw, VaultWithdrawDelta, "vaultWithdraw"),
    (
      VaultLeaderCommission,
      VaultLeaderCommissionDelta,
      "vaultLeaderCommission"
    ),
    (
      ActivateDexAbstraction,
      ActivateDexAbstractionDelta,
      "activateDexAbstraction"
    ),
    (BorrowLend, BorrowLendDelta, "borrowLend"),
  );

  impl<'de> Deserialize<'de> for NonFundingLedgerDelta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct DeltaVisitor;

      impl<'de> Visitor<'de> for DeltaVisitor {
        type Value = NonFundingLedgerDelta;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a non-funding ledger delta object with a `type` discriminator")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let Some(first_key) = map.next_key::<Utf8Bytes>()? else {
            return Err(Error::missing_field("type"));
          };

          if first_key.as_str() == "type" {
            let kind: Utf8Bytes = map.next_value()?;
            return deserialize_after_type(kind, map);
          }

          let first_val: BufferedValue = map.next_value()?;
          let mut entries = vec![(BufferedValue::Str(first_key.as_str().to_owned()), first_val)];
          let mut kind: Option<Utf8Bytes> = None;

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            if key.as_str() == "type" {
              if kind.is_some() {
                return Err(Error::duplicate_field("type"));
              }
              let k: Utf8Bytes = map.next_value()?;
              entries.push((
                BufferedValue::Str(String::from("type")),
                BufferedValue::Str(k.as_str().to_owned()),
              ));
              kind = Some(k);
            } else {
              let v: BufferedValue = map.next_value()?;
              entries.push((BufferedValue::Str(key.as_str().to_owned()), v));
            }
          }

          let Some(kind) = kind else {
            return Err(Error::missing_field("type"));
          };
          deserialize_from_entries(kind, entries)
        }
      }

      deserializer.deserialize_map(DeltaVisitor)
    }
  }
};
