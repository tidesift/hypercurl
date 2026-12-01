use alloy_primitives::Address;
use derive_more::{Display, From, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use super::LedgerUpdate;
use crate::{
  Decimal, ImmutableSlice,
  error::ParseLiquidationLeverageTypeError,
  info::{
    TokenSymbol,
    perps::{DexName, PerpsMarketIdentifier},
  },
};

/// Type alias for a non-funding ledger update entry returned by `userNonFundingLedgerUpdates`.
pub type UserNonFundingLedgerUpdate = LedgerUpdate<NonFundingLedgerDelta>;

/// Account or DEX endpoint referenced by [`SendDelta`] (`sourceDex` / `destinationDex`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap, Display)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "" => Self::MainPerp,
      "spot" => Self::Spot,
      _ => Self::Hip3(DexName::new(src.into())),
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

impl From<SmolStr> for TransferDex {
  #[inline(always)]
  fn from(s: SmolStr) -> Self {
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
    Self::from_str_inner(SmolStr::from(dex))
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "PascalCase"))]
pub enum LiquidationLeverageType {
  /// Cross-margin liquidation (`"Cross"`).
  Cross,
  /// Isolated-margin liquidation (`"Isolated"`).
  Isolated,
}

impl LiquidationLeverageType {
  /// Returns the wire-format leverage type string.
  #[inline(always)]
  pub const fn as_str(&self) -> &'static str {
    match self {
      Self::Cross => "Cross",
      Self::Isolated => "Isolated",
    }
  }

  fn from_str_inner<S>(src: S) -> Result<Self, ParseLiquidationLeverageTypeError>
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "Cross" => Ok(Self::Cross),
      "Isolated" => Ok(Self::Isolated),
      _ => Err(ParseLiquidationLeverageTypeError(src.into())),
    }
  }
}

closed_str_enum_impls!(LiquidationLeverageType, ParseLiquidationLeverageTypeError);

/// Operation kind reported on a [`BorrowLendDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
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
  Other(SmolStr),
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
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "supply" => Self::Supply,
      "withdraw" => Self::Withdraw,
      "borrow" => Self::Borrow,
      "repay" => Self::Repay,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(BorrowLendOperation, "a borrow/lend operation name string");

/// A single forcibly liquidated perpetual position within [`LiquidationDelta`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidatedPosition {
  coin: PerpsMarketIdentifier,
  szi: Decimal,
}

impl LiquidatedPosition {
  /// Returns the liquidated perpetual market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &PerpsMarketIdentifier {
    &self.coin
  }

  /// Returns the liquidated perpetual market identifier as a string slice.
  #[inline(always)]
  pub fn coin_ref(&self) -> &str {
    self.coin.as_str()
  }

  /// Returns the signed size of the liquidated position.
  #[inline(always)]
  pub const fn szi(&self) -> &Decimal {
    &self.szi
  }
}

/// Bridge deposit delta (`"deposit"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DepositDelta {
  usdc: Decimal,
}

impl DepositDelta {
  /// Returns the deposited USDC amount.
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }
}

/// Bridge withdrawal delta (`"withdraw"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WithdrawDelta {
  usdc: Decimal,
  nonce: u64,
  fee: Decimal,
}

impl WithdrawDelta {
  /// Returns the withdrawn USDC amount.
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }

  /// Returns the withdrawal nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }

  /// Returns the withdrawal fee in USDC.
  #[inline(always)]
  pub const fn fee(&self) -> &Decimal {
    &self.fee
  }
}

/// User-to-user USDC transfer delta (`"internalTransfer"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct InternalTransferDelta {
  usdc: Decimal,
  user: Address,
  destination: Address,
  fee: Decimal,
}

impl InternalTransferDelta {
  /// Returns the transferred USDC amount.
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }

  /// Returns the sender address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the recipient address.
  #[inline(always)]
  pub const fn destination(&self) -> &Address {
    &self.destination
  }

  /// Returns the transfer fee in USDC.
  #[inline(always)]
  pub const fn fee(&self) -> &Decimal {
    &self.fee
  }
}

/// Master/sub-account USDC transfer delta (`"subAccountTransfer"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubAccountTransferDelta {
  usdc: Decimal,
  user: Address,
  destination: Address,
}

impl SubAccountTransferDelta {
  /// Returns the transferred USDC amount.
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }

  /// Returns the source account address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the destination account address.
  #[inline(always)]
  pub const fn destination(&self) -> &Address {
    &self.destination
  }
}

/// Spot-to-perp or perp-to-spot USDC transfer delta (`"accountClassTransfer"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountClassTransferDelta {
  usdc: Decimal,
  to_perp: bool,
}

impl AccountClassTransferDelta {
  /// Returns the transferred USDC amount.
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }

  /// Returns `true` when transferring from spot to perp, or `false` from perp to spot.
  #[inline(always)]
  pub const fn to_perp(&self) -> bool {
    self.to_perp
  }
}

/// Spot token transfer delta (`"spotTransfer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotTransferDelta {
  token: TokenSymbol,
  amount: Decimal,
  usdc_value: Decimal,
  user: Address,
  destination: Address,
  fee: Decimal,
  native_token_fee: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  nonce: Option<u64>,
  fee_token: SmolStr,
}

impl SpotTransferDelta {
  /// Returns the transferred spot token symbol.
  #[inline(always)]
  pub const fn token(&self) -> &TokenSymbol {
    &self.token
  }

  /// Returns the transferred spot token symbol as a string slice.
  #[inline(always)]
  pub fn token_ref(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the token amount transferred.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }

  /// Returns the USDC valuation of the transfer.
  #[inline(always)]
  pub const fn usdc_value(&self) -> &Decimal {
    &self.usdc_value
  }

  /// Returns the sender address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the recipient address.
  #[inline(always)]
  pub const fn destination(&self) -> &Address {
    &self.destination
  }

  /// Returns the transfer fee.
  #[inline(always)]
  pub const fn fee(&self) -> &Decimal {
    &self.fee
  }

  /// Returns the native token fee component.
  #[inline(always)]
  pub const fn native_token_fee(&self) -> &Decimal {
    &self.native_token_fee
  }

  /// Returns the transfer nonce, if present.
  #[inline(always)]
  pub const fn nonce(&self) -> Option<u64> {
    self.nonce
  }

  /// Returns the fee token symbol (empty string when no fee token applies).
  #[inline(always)]
  pub const fn fee_token(&self) -> &SmolStr {
    &self.fee_token
  }

  /// Returns the fee token symbol as a string slice.
  #[inline(always)]
  pub fn fee_token_ref(&self) -> &str {
    self.fee_token.as_str()
  }
}

/// Cross-account / cross-DEX asset send delta (`"send"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SendDelta {
  user: Address,
  destination: Address,
  source_dex: TransferDex,
  destination_dex: TransferDex,
  token: TokenSymbol,
  amount: Decimal,
  usdc_value: Decimal,
  fee: Decimal,
  native_token_fee: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  nonce: Option<u64>,
  fee_token: SmolStr,
}

impl SendDelta {
  /// Returns the sender address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the recipient address.
  #[inline(always)]
  pub const fn destination(&self) -> &Address {
    &self.destination
  }

  /// Returns the source account/DEX endpoint.
  #[inline(always)]
  pub const fn source_dex(&self) -> &TransferDex {
    &self.source_dex
  }

  /// Returns the destination account/DEX endpoint.
  #[inline(always)]
  pub const fn destination_dex(&self) -> &TransferDex {
    &self.destination_dex
  }

  /// Returns the transferred token symbol.
  #[inline(always)]
  pub const fn token(&self) -> &TokenSymbol {
    &self.token
  }

  /// Returns the transferred token symbol as a string slice.
  #[inline(always)]
  pub fn token_ref(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the token amount sent.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }

  /// Returns the USDC valuation of the transfer.
  #[inline(always)]
  pub const fn usdc_value(&self) -> &Decimal {
    &self.usdc_value
  }

  /// Returns the transfer fee.
  #[inline(always)]
  pub const fn fee(&self) -> &Decimal {
    &self.fee
  }

  /// Returns the native token fee component.
  #[inline(always)]
  pub const fn native_token_fee(&self) -> &Decimal {
    &self.native_token_fee
  }

  /// Returns the transfer nonce, if present.
  #[inline(always)]
  pub const fn nonce(&self) -> Option<u64> {
    self.nonce
  }

  /// Returns the fee token symbol (empty string when no fee token applies).
  #[inline(always)]
  pub const fn fee_token(&self) -> &SmolStr {
    &self.fee_token
  }

  /// Returns the fee token symbol as a string slice.
  #[inline(always)]
  pub fn fee_token_ref(&self) -> &str {
    self.fee_token.as_str()
  }
}

/// Spot token genesis allocation delta (`"spotGenesis"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotGenesisDelta {
  token: TokenSymbol,
  amount: Decimal,
}

impl SpotGenesisDelta {
  /// Returns the allocated spot token symbol.
  #[inline(always)]
  pub const fn token(&self) -> &TokenSymbol {
    &self.token
  }

  /// Returns the allocated spot token symbol as a string slice.
  #[inline(always)]
  pub fn token_ref(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the genesis token amount received.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }
}

/// Consensus staking transfer delta (`"cStakingTransfer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CStakingTransferDelta {
  token: TokenSymbol,
  amount: Decimal,
  is_deposit: bool,
}

impl CStakingTransferDelta {
  /// Returns the staking token symbol.
  #[inline(always)]
  pub const fn token(&self) -> &TokenSymbol {
    &self.token
  }

  /// Returns the staking token symbol as a string slice.
  #[inline(always)]
  pub fn token_ref(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the transferred token amount.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }

  /// Returns `true` for a deposit into staking, or `false` for a withdrawal.
  #[inline(always)]
  pub const fn is_deposit(&self) -> bool {
    self.is_deposit
  }
}

/// Deploy gas auction payment delta (`"deployGasAuction"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct DeployGasAuctionDelta {
  token: TokenSymbol,
  amount: Decimal,
}

impl DeployGasAuctionDelta {
  /// Returns the token symbol spent on the deploy gas auction.
  #[inline(always)]
  pub const fn token(&self) -> &TokenSymbol {
    &self.token
  }

  /// Returns the token symbol as a string slice.
  #[inline(always)]
  pub fn token_ref(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the gas auction amount spent.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }
}

/// Referral or builder rewards claim delta (`"rewardsClaim"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RewardsClaimDelta {
  amount: Decimal,
  token: TokenSymbol,
}

impl RewardsClaimDelta {
  /// Returns the claimed reward amount.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }

  /// Returns the reward token symbol (empty string denotes the default USDC settlement asset).
  #[inline(always)]
  pub const fn token(&self) -> &TokenSymbol {
    &self.token
  }

  /// Returns the reward token symbol as a string slice.
  #[inline(always)]
  pub fn token_ref(&self) -> &str {
    self.token.as_str()
  }
}

/// Forced liquidation ledger delta (`"liquidation"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LiquidationDelta {
  liquidated_ntl_pos: Decimal,
  account_value: Decimal,
  leverage_type: LiquidationLeverageType,
  liquidated_positions: ImmutableSlice<LiquidatedPosition>,
}

impl LiquidationDelta {
  /// Returns the total liquidated notional position value.
  #[inline(always)]
  pub const fn liquidated_ntl_pos(&self) -> &Decimal {
    &self.liquidated_ntl_pos
  }

  /// Returns the account equity value at liquidation.
  #[inline(always)]
  pub const fn account_value(&self) -> &Decimal {
    &self.account_value
  }

  /// Returns the margin leverage type (`Cross` or `Isolated`).
  #[inline(always)]
  pub const fn leverage_type(&self) -> LiquidationLeverageType {
    self.leverage_type
  }

  /// Returns the liquidated positions as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn liquidated_positions(&self) -> &ImmutableSlice<LiquidatedPosition> {
    &self.liquidated_positions
  }

  /// Returns the liquidated positions as a slice.
  #[inline(always)]
  pub fn liquidated_positions_ref(&self) -> &[LiquidatedPosition] {
    self.liquidated_positions.as_ref()
  }
}

/// Vault creation delta (`"vaultCreate"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultCreateDelta {
  vault: Address,
  usdc: Decimal,
  fee: Decimal,
}

impl VaultCreateDelta {
  /// Returns the created vault address.
  #[inline(always)]
  pub const fn vault(&self) -> &Address {
    &self.vault
  }

  /// Returns the initial USDC deposit into the vault.
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }

  /// Returns the vault creation fee in USDC.
  #[inline(always)]
  pub const fn fee(&self) -> &Decimal {
    &self.fee
  }
}

/// Vault deposit delta (`"vaultDeposit"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultDepositDelta {
  vault: Address,
  usdc: Decimal,
}

impl VaultDepositDelta {
  /// Returns the target vault address.
  #[inline(always)]
  pub const fn vault(&self) -> &Address {
    &self.vault
  }

  /// Returns the deposited USDC amount.
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }
}

/// Vault distribution delta (`"vaultDistribution"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultDistributionDelta {
  vault: Address,
  usdc: Decimal,
}

impl VaultDistributionDelta {
  /// Returns the distributing vault address.
  #[inline(always)]
  pub const fn vault(&self) -> &Address {
    &self.vault
  }

  /// Returns the distributed USDC amount.
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }
}

/// Vault withdrawal delta (`"vaultWithdraw"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultWithdrawDelta {
  vault: Address,
  user: Address,
  requested_usd: Decimal,
  commission: Decimal,
  closing_cost: Decimal,
  basis: Decimal,
  net_withdrawn_usd: Decimal,
}

impl VaultWithdrawDelta {
  /// Returns the vault address.
  #[inline(always)]
  pub const fn vault(&self) -> &Address {
    &self.vault
  }

  /// Returns the withdrawing user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the requested withdrawal amount in USD.
  #[inline(always)]
  pub const fn requested_usd(&self) -> &Decimal {
    &self.requested_usd
  }

  /// Returns the vault leader commission charged on the withdrawal.
  #[inline(always)]
  pub const fn commission(&self) -> &Decimal {
    &self.commission
  }

  /// Returns the closing cost component applied to the withdrawal.
  #[inline(always)]
  pub const fn closing_cost(&self) -> &Decimal {
    &self.closing_cost
  }

  /// Returns the cost basis of the withdrawn vault share.
  #[inline(always)]
  pub const fn basis(&self) -> &Decimal {
    &self.basis
  }

  /// Returns the net USD withdrawn after commission and closing costs.
  #[inline(always)]
  pub const fn net_withdrawn_usd(&self) -> &Decimal {
    &self.net_withdrawn_usd
  }
}

/// Vault leader commission payout delta (`"vaultLeaderCommission"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultLeaderCommissionDelta {
  user: Address,
  usdc: Decimal,
}

impl VaultLeaderCommissionDelta {
  /// Returns the user address associated with the commission payout.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the commission amount in USDC.
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }
}

/// DEX abstraction activation delta (`"activateDexAbstraction"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ActivateDexAbstractionDelta {
  dex: DexName,
  token: TokenSymbol,
  amount: Decimal,
}

impl ActivateDexAbstractionDelta {
  /// Returns the target DEX name.
  #[inline(always)]
  pub const fn dex(&self) -> &DexName {
    &self.dex
  }

  /// Returns the target DEX name as a string slice.
  #[inline(always)]
  pub fn dex_ref(&self) -> &str {
    self.dex.as_str()
  }

  /// Returns the collateral token symbol.
  #[inline(always)]
  pub const fn token(&self) -> &TokenSymbol {
    &self.token
  }

  /// Returns the collateral token symbol as a string slice.
  #[inline(always)]
  pub fn token_ref(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the collateral amount allocated.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }
}

/// Native borrow/lend protocol operation delta (`"borrowLend"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BorrowLendDelta {
  token: TokenSymbol,
  operation: BorrowLendOperation,
  amount: Decimal,
  interest_amount: Decimal,
}

impl BorrowLendDelta {
  /// Returns the token symbol supplied, withdrawn, borrowed, or repaid.
  #[inline(always)]
  pub const fn token(&self) -> &TokenSymbol {
    &self.token
  }

  /// Returns the token symbol as a string slice.
  #[inline(always)]
  pub fn token_ref(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the borrow/lend operation kind.
  #[inline(always)]
  pub const fn operation(&self) -> &BorrowLendOperation {
    &self.operation
  }

  /// Returns the principal amount for this operation.
  #[inline(always)]
  pub const fn amount(&self) -> &Decimal {
    &self.amount
  }

  /// Returns the accrued interest amount applied during this operation.
  #[inline(always)]
  pub const fn interest_amount(&self) -> &Decimal {
    &self.interest_amount
  }
}

/// Non-funding ledger delta payload returned inside `userNonFundingLedgerUpdates`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
  Other(SmolStr),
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
      Self::Other(other) => other.as_str(),
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserialize, Deserializer, Serialize, Serializer, ser::SerializeStruct};

  macro_rules! known_deltas {
    ($(($variant:ident, $ty:ty, $wire:literal)),+ $(,)?) => {
      #[derive(Deserialize)]
      #[serde(tag = "type")]
      enum KnownDelta {
        $(
          #[serde(rename = $wire)]
          $variant($ty),
        )+
      }

      impl From<KnownDelta> for NonFundingLedgerDelta {
        fn from(delta: KnownDelta) -> Self {
          match delta {
            $(KnownDelta::$variant(v) => Self::$variant(v),)+
          }
        }
      }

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
            Self::Other(kind) => {
              let mut state = serializer.serialize_struct("NonFundingLedgerDelta", 1)?;
              state.serialize_field("type", kind)?;
              state.end()
            }
          }
        }
      }

      #[cfg(not(feature = "strict-serde"))]
      const KNOWN_DELTA_TYPES: &[&str] = &[$($wire),+];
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

  #[cfg(not(feature = "strict-serde"))]
  struct UnknownKind(SmolStr);

  #[cfg(not(feature = "strict-serde"))]
  impl<'de> Deserialize<'de> for UnknownKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      use serde::de::{Error, Visitor};

      struct UnknownKindVisitor;

      impl Visitor<'_> for UnknownKindVisitor {
        type Value = UnknownKind;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("an unrecognized non-funding ledger delta type")
        }

        fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
          if KNOWN_DELTA_TYPES.contains(&value) {
            Err(Error::custom("known ledger delta type failed to parse"))
          } else {
            Ok(UnknownKind(SmolStr::new(value)))
          }
        }

        fn visit_string<E: Error>(self, value: String) -> Result<Self::Value, E> {
          if KNOWN_DELTA_TYPES.contains(&value.as_str()) {
            Err(Error::custom("known ledger delta type failed to parse"))
          } else {
            Ok(UnknownKind(SmolStr::from(value)))
          }
        }
      }

      deserializer.deserialize_str(UnknownKindVisitor)
    }
  }

  #[cfg(not(feature = "strict-serde"))]
  #[derive(Deserialize)]
  struct UnknownDelta {
    #[serde(rename = "type")]
    kind: UnknownKind,
  }

  #[cfg(not(feature = "strict-serde"))]
  #[derive(Deserialize)]
  #[serde(untagged)]
  enum WireDelta {
    Known(KnownDelta),
    Unknown(UnknownDelta),
  }

  impl<'de> Deserialize<'de> for NonFundingLedgerDelta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      #[cfg(feature = "strict-serde")]
      {
        KnownDelta::deserialize(deserializer).map(Self::from)
      }
      #[cfg(not(feature = "strict-serde"))]
      {
        match WireDelta::deserialize(deserializer)? {
          WireDelta::Known(known) => Ok(Self::from(known)),
          WireDelta::Unknown(unknown) => Ok(Self::Other(unknown.kind.0)),
        }
      }
    }
  }
};
