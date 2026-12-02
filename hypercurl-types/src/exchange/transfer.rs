use alloy_primitives::{Address, Bytes};
use derive_more::{Display, IsVariant};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::Decimal;

use super::{HyperliquidChain, Signature, SignatureChainId};

/// User-signed USDC transfer to another Hyperliquid address (`"type": "usdSend"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UsdSendAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  destination: Address,
  amount: Decimal,
  time: u64,
}

impl UsdSendAction {
  /// Creates a `usdSend` action.
  #[inline]
  pub fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    destination: Address,
    amount: Decimal,
    time: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      destination,
      amount: amount.normalize(),
      time,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the recipient address.
  #[inline(always)]
  pub const fn destination(&self) -> Address {
    self.destination
  }

  /// Returns the USDC transfer amount.
  #[inline(always)]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }

  /// Returns the millisecond timestamp / nonce.
  #[inline(always)]
  pub const fn time(&self) -> u64 {
    self.time
  }
}

/// User-signed spot token transfer (`"type": "spotSend"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotSendAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  destination: Address,
  token: SmolStr,
  amount: Decimal,
  time: u64,
}

impl SpotSendAction {
  /// Creates a `spotSend` action (`token` in `"SYMBOL:0xtoken_id"` format).
  #[inline]
  pub fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    destination: Address,
    token: impl Into<SmolStr>,
    amount: Decimal,
    time: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      destination,
      token: token.into(),
      amount: amount.normalize(),
      time,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the recipient address.
  #[inline(always)]
  pub const fn destination(&self) -> Address {
    self.destination
  }

  /// Returns the spot token identifier (`"NAME:0x..."`).
  #[inline(always)]
  pub fn token(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the token amount.
  #[inline(always)]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }

  /// Returns the millisecond timestamp / nonce.
  #[inline(always)]
  pub const fn time(&self) -> u64 {
    self.time
  }
}

/// User-signed bridge withdrawal (`"type": "withdraw3"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Withdraw3Action {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  destination: Address,
  amount: Decimal,
  time: u64,
}

impl Withdraw3Action {
  /// Creates a `withdraw3` bridge withdrawal action.
  #[inline]
  pub fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    destination: Address,
    amount: Decimal,
    time: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      destination,
      amount: amount.normalize(),
      time,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the destination L1/bridge address.
  #[inline(always)]
  pub const fn destination(&self) -> Address {
    self.destination
  }

  /// Returns the withdrawal USDC amount.
  #[inline(always)]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }

  /// Returns the millisecond timestamp / nonce.
  #[inline(always)]
  pub const fn time(&self) -> u64 {
    self.time
  }
}

/// User-signed USDC transfer between spot and perp balances (`"type": "usdClassTransfer"`).
///
/// `amount` is preserved as `SmolStr` because Hyperliquid supports optional subaccount suffixes
/// such as `"1 subaccount:0x..."`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UsdClassTransferAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  amount: SmolStr,
  to_perp: bool,
  nonce: u64,
}

impl UsdClassTransferAction {
  /// Creates a `usdClassTransfer` action.
  #[inline]
  pub fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    amount: impl Into<SmolStr>,
    to_perp: bool,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      amount: amount.into(),
      to_perp,
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the amount string (optionally suffixed with `subaccount:0x...`).
  #[inline(always)]
  pub fn amount(&self) -> &str {
    self.amount.as_str()
  }

  /// Returns `true` for Spot -> Perp, `false` for Perp -> Spot.
  #[inline(always)]
  pub const fn to_perp(&self) -> bool {
    self.to_perp
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed generalized asset transfer across spot, perp DEXs, and subaccounts (`"type": "sendAsset"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SendAssetAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  destination: Address,
  source_dex: SmolStr,
  destination_dex: SmolStr,
  token: SmolStr,
  amount: Decimal,
  from_sub_account: SmolStr,
  nonce: u64,
}

impl SendAssetAction {
  /// Creates a `sendAsset` action.
  #[allow(clippy::too_many_arguments)]
  #[inline]
  pub fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    destination: Address,
    source_dex: impl Into<SmolStr>,
    destination_dex: impl Into<SmolStr>,
    token: impl Into<SmolStr>,
    amount: Decimal,
    from_sub_account: impl Into<SmolStr>,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      destination,
      source_dex: source_dex.into(),
      destination_dex: destination_dex.into(),
      token: token.into(),
      amount: amount.normalize(),
      from_sub_account: from_sub_account.into(),
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the destination address.
  #[inline(always)]
  pub const fn destination(&self) -> Address {
    self.destination
  }

  /// Returns the source DEX (`""` for default perp, `"spot"`, or HIP-3 DEX name).
  #[inline(always)]
  pub fn source_dex(&self) -> &str {
    self.source_dex.as_str()
  }

  /// Returns the destination DEX.
  #[inline(always)]
  pub fn destination_dex(&self) -> &str {
    self.destination_dex.as_str()
  }

  /// Returns the token identifier.
  #[inline(always)]
  pub fn token(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the transfer amount.
  #[inline(always)]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }

  /// Returns the optional source sub-account address string (`""` if master).
  #[inline(always)]
  pub fn from_sub_account(&self) -> &str {
    self.from_sub_account.as_str()
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// Destination recipient address encoding for [`SendToEvmWithDataAction`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[display("{}", self.as_str())]
pub enum AddressEncoding {
  /// EVM hexadecimal address (`"hex"`).
  Hex,
  /// Base58 address (`"base58"`).
  Base58,
}

impl AddressEncoding {
  /// Returns the canonical wire string.
  #[inline(always)]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Hex => "hex",
      Self::Base58 => "base58",
    }
  }
}

/// User-signed Core-to-EVM transfer with calldata (`"type": "sendToEvmWithData"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SendToEvmWithDataAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  token: SmolStr,
  amount: Decimal,
  source_dex: SmolStr,
  destination_recipient: SmolStr,
  address_encoding: AddressEncoding,
  destination_chain_id: u32,
  gas_limit: u64,
  data: Bytes,
  nonce: u64,
}

impl SendToEvmWithDataAction {
  /// Creates a `sendToEvmWithData` action.
  #[allow(clippy::too_many_arguments)]
  #[inline]
  pub fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    token: impl Into<SmolStr>,
    amount: Decimal,
    source_dex: impl Into<SmolStr>,
    destination_recipient: impl Into<SmolStr>,
    address_encoding: AddressEncoding,
    destination_chain_id: u32,
    gas_limit: u64,
    data: Bytes,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      token: token.into(),
      amount: amount.normalize(),
      source_dex: source_dex.into(),
      destination_recipient: destination_recipient.into(),
      address_encoding,
      destination_chain_id,
      gas_limit,
      data,
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the token identifier.
  #[inline(always)]
  pub fn token(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the transfer amount.
  #[inline(always)]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }

  /// Returns the source DEX.
  #[inline(always)]
  pub fn source_dex(&self) -> &str {
    self.source_dex.as_str()
  }

  /// Returns the encoded destination recipient string.
  #[inline(always)]
  pub fn destination_recipient(&self) -> &str {
    self.destination_recipient.as_str()
  }

  /// Returns the address encoding (`"hex"` or `"base58"`).
  #[inline(always)]
  pub const fn address_encoding(&self) -> AddressEncoding {
    self.address_encoding
  }

  /// Returns the destination chain ID.
  #[inline(always)]
  pub const fn destination_chain_id(&self) -> u32 {
    self.destination_chain_id
  }

  /// Returns the destination EVM gas limit.
  #[inline(always)]
  pub const fn gas_limit(&self) -> u64 {
    self.gas_limit
  }

  /// Returns the calldata bytes.
  #[inline(always)]
  pub fn data(&self) -> &[u8] {
    self.data.as_ref()
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed API wallet approval (`"type": "approveAgent"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApproveAgentAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  agent_address: Address,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  agent_name: Option<SmolStr>,
  nonce: u64,
}

impl ApproveAgentAction {
  /// Creates an `approveAgent` action.
  #[inline]
  pub fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    agent_address: Address,
    agent_name: Option<SmolStr>,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      agent_address,
      agent_name,
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the API wallet address to authorize.
  #[inline(always)]
  pub const fn agent_address(&self) -> Address {
    self.agent_address
  }

  /// Returns the optional human-readable agent name.
  #[inline(always)]
  pub fn agent_name(&self) -> Option<&str> {
    self.agent_name.as_deref()
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed builder fee approval (`"type": "approveBuilderFee"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApproveBuilderFeeAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  builder: Address,
  max_fee_rate: SmolStr,
  nonce: u64,
}

impl ApproveBuilderFeeAction {
  /// Creates an `approveBuilderFee` action (`max_fee_rate` e.g. `"0.001%"`).
  #[inline]
  pub fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    builder: Address,
    max_fee_rate: impl Into<SmolStr>,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      builder,
      max_fee_rate: max_fee_rate.into(),
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the builder address.
  #[inline(always)]
  pub const fn builder(&self) -> Address {
    self.builder
  }

  /// Returns the maximum approved fee rate string.
  #[inline(always)]
  pub fn max_fee_rate(&self) -> &str {
    self.max_fee_rate.as_str()
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed staking deposit (`"type": "cDeposit"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CDepositAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  wei: u64,
  nonce: u64,
}

impl CDepositAction {
  /// Creates a `cDeposit` action.
  #[inline(always)]
  pub const fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    wei: u64,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      wei,
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the deposit amount in native wei units (1e8).
  #[inline(always)]
  pub const fn wei(&self) -> u64 {
    self.wei
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed staking withdrawal (`"type": "cWithdraw"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CWithdrawAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  wei: u64,
  nonce: u64,
}

impl CWithdrawAction {
  /// Creates a `cWithdraw` action.
  #[inline(always)]
  pub const fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    wei: u64,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      wei,
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the withdrawal amount in native wei units (1e8).
  #[inline(always)]
  pub const fn wei(&self) -> u64 {
    self.wei
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed validator delegation/undelegation (`"type": "tokenDelegate"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenDelegateAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  validator: Address,
  wei: u64,
  is_undelegate: bool,
  nonce: u64,
}

impl TokenDelegateAction {
  /// Creates a `tokenDelegate` action.
  #[inline(always)]
  pub const fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    validator: Address,
    wei: u64,
    is_undelegate: bool,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      validator,
      wei,
      is_undelegate,
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the validator address.
  #[inline(always)]
  pub const fn validator(&self) -> Address {
    self.validator
  }

  /// Returns the delegation amount in wei units.
  #[inline(always)]
  pub const fn wei(&self) -> u64 {
    self.wei
  }

  /// Returns `true` to undelegate, `false` to delegate.
  #[inline(always)]
  pub const fn is_undelegate(&self) -> bool {
    self.is_undelegate
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed conversion to multi-sig account (`"type": "convertToMultiSigUser"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ConvertToMultiSigUserAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  signers: SmolStr,
  nonce: u64,
}

impl ConvertToMultiSigUserAction {
  /// Creates a `convertToMultiSigUser` action (`signers` is JSON string `{"authorizedUsers":[...],"threshold":k}`).
  #[inline]
  pub fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    signers: impl Into<SmolStr>,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      signers: signers.into(),
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the JSON-encoded authorized signers configuration.
  #[inline(always)]
  pub fn signers(&self) -> &str {
    self.signers.as_str()
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed HIP-3 DEX abstraction toggle (`"type": "userDexAbstraction"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserDexAbstractionAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  user: Address,
  enabled: bool,
  nonce: u64,
}

impl UserDexAbstractionAction {
  /// Creates a `userDexAbstraction` action.
  #[inline(always)]
  pub const fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    user: Address,
    enabled: bool,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      user,
      enabled,
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the target user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns whether DEX abstraction is enabled.
  #[inline(always)]
  pub const fn enabled(&self) -> bool {
    self.enabled
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed account abstraction mode selection (`"type": "userSetAbstraction"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserSetAbstractionAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  user: Address,
  abstraction: SmolStr,
  nonce: u64,
}

impl UserSetAbstractionAction {
  /// Creates a `userSetAbstraction` action (`abstraction` e.g. `"disabled"`, `"unifiedAccount"`, `"portfolioMargin"`).
  #[inline]
  pub fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    user: Address,
    abstraction: impl Into<SmolStr>,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      user,
      abstraction: abstraction.into(),
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the target user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns the abstraction mode name.
  #[inline(always)]
  pub fn abstraction(&self) -> &str {
    self.abstraction.as_str()
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed portfolio margin toggle (`"type": "userPortfolioMargin"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserPortfolioMarginAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  user: Address,
  enabled: bool,
  nonce: u64,
}

impl UserPortfolioMarginAction {
  /// Creates a `userPortfolioMargin` action.
  #[inline(always)]
  pub const fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    user: Address,
    enabled: bool,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      user,
      enabled,
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the target user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns whether portfolio margin is enabled.
  #[inline(always)]
  pub const fn enabled(&self) -> bool {
    self.enabled
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed staking/trading account link (`"type": "linkStakingUser"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LinkStakingUserAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  user: Address,
  is_finalize: bool,
  nonce: u64,
}

impl LinkStakingUserAction {
  /// Creates a `linkStakingUser` action.
  #[inline(always)]
  pub const fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    user: Address,
    is_finalize: bool,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      user,
      is_finalize,
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the paired user address.
  #[inline(always)]
  pub const fn user(&self) -> Address {
    self.user
  }

  /// Returns `true` when finalizing the link from the staking account.
  #[inline(always)]
  pub const fn is_finalize(&self) -> bool {
    self.is_finalize
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// User-signed action disabling a linked trading account (`"type": "stakingLinkDisableTradingUser"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StakingLinkDisableTradingUserAction {
  hyperliquid_chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  trading_user: Address,
  nonce: u64,
}

impl StakingLinkDisableTradingUserAction {
  /// Creates a `stakingLinkDisableTradingUser` action.
  #[inline(always)]
  pub const fn new(
    hyperliquid_chain: HyperliquidChain,
    signature_chain_id: SignatureChainId,
    trading_user: Address,
    nonce: u64,
  ) -> Self {
    Self {
      hyperliquid_chain,
      signature_chain_id,
      trading_user,
      nonce,
    }
  }

  /// Returns the target Hyperliquid chain.
  #[inline(always)]
  pub const fn hyperliquid_chain(&self) -> HyperliquidChain {
    self.hyperliquid_chain
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the linked trading user address to disable.
  #[inline(always)]
  pub const fn trading_user(&self) -> Address {
    self.trading_user
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

// ── L1 Account, Agent, Staking, and Multi-Sig Actions ─────────────────────────────────────────

/// L1 no-op action used to invalidate a pending nonce (`"type": "noop"`).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct NoopAction;

/// L1 action enabling DEX abstraction from an authorized agent (`"type": "agentEnableDexAbstraction"`).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AgentEnableDexAbstractionAction;

/// L1 action setting account abstraction from an authorized agent (`"type": "agentSetAbstraction"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AgentSetAbstractionAction {
  abstraction: SmolStr,
}

impl AgentSetAbstractionAction {
  /// Creates an `agentSetAbstraction` action (`"u"`, `"i"`, `"p"`).
  #[inline]
  pub fn new(abstraction: impl Into<SmolStr>) -> Self {
    Self {
      abstraction: abstraction.into(),
    }
  }

  /// Returns the short abstraction code (`"u"`, `"i"`, or `"p"`).
  #[inline(always)]
  pub fn abstraction(&self) -> &str {
    self.abstraction.as_str()
  }
}

/// L1 agent-signed asset transfer (`"type": "agentSendAsset"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AgentSendAssetAction {
  destination: Address,
  source_dex: SmolStr,
  destination_dex: SmolStr,
  token: SmolStr,
  amount: Decimal,
  from_sub_account: SmolStr,
  nonce: u64,
}

impl AgentSendAssetAction {
  /// Creates an `agentSendAsset` action.
  #[inline]
  pub fn new(
    destination: Address,
    source_dex: impl Into<SmolStr>,
    destination_dex: impl Into<SmolStr>,
    token: impl Into<SmolStr>,
    amount: Decimal,
    from_sub_account: impl Into<SmolStr>,
    nonce: u64,
  ) -> Self {
    Self {
      destination,
      source_dex: source_dex.into(),
      destination_dex: destination_dex.into(),
      token: token.into(),
      amount: amount.normalize(),
      from_sub_account: from_sub_account.into(),
      nonce,
    }
  }

  /// Returns the destination address.
  #[inline(always)]
  pub const fn destination(&self) -> Address {
    self.destination
  }

  /// Returns the source DEX.
  #[inline(always)]
  pub fn source_dex(&self) -> &str {
    self.source_dex.as_str()
  }

  /// Returns the destination DEX.
  #[inline(always)]
  pub fn destination_dex(&self) -> &str {
    self.destination_dex.as_str()
  }

  /// Returns the token identifier.
  #[inline(always)]
  pub fn token(&self) -> &str {
    self.token.as_str()
  }

  /// Returns the transfer amount.
  #[inline(always)]
  pub const fn amount(&self) -> Decimal {
    self.amount
  }

  /// Returns the source sub-account string.
  #[inline(always)]
  pub fn from_sub_account(&self) -> &str {
    self.from_sub_account.as_str()
  }

  /// Returns the nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }
}

/// L1 staking deposit v2 (`"type": "cDeposit2"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CDeposit2Action {
  wei: u64,
}

impl CDeposit2Action {
  /// Creates a `cDeposit2` action.
  #[inline(always)]
  pub const fn new(wei: u64) -> Self {
    Self { wei }
  }

  /// Returns the deposit amount in wei units.
  #[inline(always)]
  pub const fn wei(&self) -> u64 {
    self.wei
  }
}

/// L1 action claiming referral/staking rewards (`"type": "claimRewards"`).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ClaimRewardsAction;

/// L1 action reserving additional exchange action weight (`"type": "reserveRequestWeight"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ReserveRequestWeightAction {
  weight: u64,
  destination: Option<Address>,
}

impl ReserveRequestWeightAction {
  /// Creates a `reserveRequestWeight` action.
  #[inline(always)]
  pub const fn new(weight: u64, destination: Option<Address>) -> Self {
    Self {
      weight,
      destination,
    }
  }

  /// Returns the weight units to reserve.
  #[inline(always)]
  pub const fn weight(&self) -> u64 {
    self.weight
  }

  /// Returns the optional destination address.
  #[inline(always)]
  pub const fn destination(&self) -> Option<Address> {
    self.destination
  }
}

/// L1 action setting a referral code (`"type": "setReferrer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SetReferrerAction {
  code: SmolStr,
}

impl SetReferrerAction {
  /// Creates a `setReferrer` action.
  #[inline]
  pub fn new(code: impl Into<SmolStr>) -> Self {
    Self { code: code.into() }
  }

  /// Returns the referral code.
  #[inline(always)]
  pub fn code(&self) -> &str {
    self.code.as_str()
  }
}

/// L1 action registering a new referral code (`"type": "registerReferrer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RegisterReferrerAction {
  code: SmolStr,
}

impl RegisterReferrerAction {
  /// Creates a `registerReferrer` action.
  #[inline]
  pub fn new(code: impl Into<SmolStr>) -> Self {
    Self { code: code.into() }
  }

  /// Returns the referral code to register.
  #[inline(always)]
  pub fn code(&self) -> &str {
    self.code.as_str()
  }
}

/// L1 action updating leaderboard display name (`"type": "setDisplayName"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SetDisplayNameAction {
  display_name: SmolStr,
}

impl SetDisplayNameAction {
  /// Creates a `setDisplayName` action.
  #[inline]
  pub fn new(display_name: impl Into<SmolStr>) -> Self {
    Self {
      display_name: display_name.into(),
    }
  }

  /// Returns the display name.
  #[inline(always)]
  pub fn display_name(&self) -> &str {
    self.display_name.as_str()
  }
}

/// L1 action toggling HyperEVM big blocks (`"type": "evmUserModify"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EvmUserModifyAction {
  using_big_blocks: bool,
}

impl EvmUserModifyAction {
  /// Creates an `evmUserModify` action.
  #[inline(always)]
  pub const fn new(using_big_blocks: bool) -> Self {
    Self { using_big_blocks }
  }

  /// Returns whether big blocks are enabled.
  #[inline(always)]
  pub const fn using_big_blocks(&self) -> bool {
    self.using_big_blocks
  }
}

/// Inner toggle payload for [`SpotUserAction`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ToggleSpotDusting {
  opt_out: bool,
}

impl ToggleSpotDusting {
  /// Creates a `toggleSpotDusting` payload.
  #[inline(always)]
  pub const fn new(opt_out: bool) -> Self {
    Self { opt_out }
  }

  /// Returns `true` to opt out of spot dusting.
  #[inline(always)]
  pub const fn opt_out(&self) -> bool {
    self.opt_out
  }
}

/// L1 spot user preferences action (`"type": "spotUser"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotUserAction {
  toggle_spot_dusting: ToggleSpotDusting,
}

impl SpotUserAction {
  /// Creates a `spotUser` action.
  #[inline(always)]
  pub const fn new(opt_out: bool) -> Self {
    Self {
      toggle_spot_dusting: ToggleSpotDusting::new(opt_out),
    }
  }

  /// Returns the spot dusting toggle payload.
  #[inline(always)]
  pub const fn toggle_spot_dusting(&self) -> ToggleSpotDusting {
    self.toggle_spot_dusting
  }
}

/// L1 AQAv2 role authorization action (`"type": "authorizeAqav2Role"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AuthorizeAqav2RoleAction {
  token: u64,
  role: SmolStr,
}

impl AuthorizeAqav2RoleAction {
  /// Creates an `authorizeAqav2Role` action.
  #[inline]
  pub fn new(token: u64, role: impl Into<SmolStr>) -> Self {
    Self {
      token,
      role: role.into(),
    }
  }

  /// Returns the token index.
  #[inline(always)]
  pub const fn token(&self) -> u64 {
    self.token
  }

  /// Returns the role name (e.g. `"technical"`, `"treasury"`).
  #[inline(always)]
  pub fn role(&self) -> &str {
    self.role.as_str()
  }
}

/// L1 validator stream parameter update (`"type": "validatorL1Stream"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ValidatorL1StreamAction {
  risk_free_rate: Decimal,
}

impl ValidatorL1StreamAction {
  /// Creates a `validatorL1Stream` action.
  #[inline]
  pub fn new(risk_free_rate: Decimal) -> Self {
    Self {
      risk_free_rate: risk_free_rate.normalize(),
    }
  }

  /// Returns the risk-free rate decimal.
  #[inline(always)]
  pub const fn risk_free_rate(&self) -> Decimal {
    self.risk_free_rate
  }
}

/// L1 gossip priority slot bid (`"type": "gossipPriorityBid"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GossipPriorityBidAction {
  slot_id: u64,
  ip: SmolStr,
  max_gas: u64,
}

impl GossipPriorityBidAction {
  /// Creates a `gossipPriorityBid` action.
  #[inline]
  pub fn new(slot_id: u64, ip: impl Into<SmolStr>, max_gas: u64) -> Self {
    Self {
      slot_id,
      ip: ip.into(),
      max_gas,
    }
  }

  /// Returns the gossip slot ID.
  #[inline(always)]
  pub const fn slot_id(&self) -> u64 {
    self.slot_id
  }

  /// Returns the node IP string.
  #[inline(always)]
  pub fn ip(&self) -> &str {
    self.ip.as_str()
  }

  /// Returns the max gas bid.
  #[inline(always)]
  pub const fn max_gas(&self) -> u64 {
    self.max_gas
  }
}

/// Inner payload carried inside [`MultiSigAction`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MultiSigPayload<A> {
  multi_sig_user: Address,
  outer_signer: Address,
  action: A,
}

impl<A> MultiSigPayload<A> {
  /// Creates a multi-sig inner payload.
  #[inline(always)]
  pub const fn new(multi_sig_user: Address, outer_signer: Address, action: A) -> Self {
    Self {
      multi_sig_user,
      outer_signer,
      action,
    }
  }

  /// Returns the multi-sig account address.
  #[inline(always)]
  pub const fn multi_sig_user(&self) -> Address {
    self.multi_sig_user
  }

  /// Returns the outer envelope signer address.
  #[inline(always)]
  pub const fn outer_signer(&self) -> Address {
    self.outer_signer
  }

  /// Returns a reference to the wrapped action.
  #[inline(always)]
  pub const fn action(&self) -> &A {
    &self.action
  }
}

/// Multi-sig envelope action (`"type": "multiSig"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MultiSigAction<A> {
  signature_chain_id: SignatureChainId,
  signatures: Vec<Signature>,
  payload: MultiSigPayload<A>,
}

impl<A> MultiSigAction<A> {
  /// Creates a `multiSig` envelope action.
  #[inline(always)]
  pub const fn new(
    signature_chain_id: SignatureChainId,
    signatures: Vec<Signature>,
    payload: MultiSigPayload<A>,
  ) -> Self {
    Self {
      signature_chain_id,
      signatures,
      payload,
    }
  }

  /// Returns the EIP-712 signing chain ID.
  #[inline(always)]
  pub const fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id
  }

  /// Returns the collected co-signer signatures.
  #[inline(always)]
  pub fn signatures(&self) -> &[Signature] {
    self.signatures.as_slice()
  }

  /// Returns the multi-sig payload.
  #[inline(always)]
  pub const fn payload(&self) -> &MultiSigPayload<A> {
    &self.payload
  }
}
