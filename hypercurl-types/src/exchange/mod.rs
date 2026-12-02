//! Request, action, signature, and response data models for Hyperliquid Core's
//! `POST /exchange` endpoint.

mod deploy;
mod margin;
mod order;
mod response;
mod transfer;

use core::{fmt, str::FromStr};

use alloy_primitives::{Address, B256};
use derive_more::{Display, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

pub use deploy::*;
pub use margin::*;
pub use order::*;
pub use response::*;
pub use transfer::*;

/// Target Hyperliquid chain string embedded in EIP-712 user-signed actions (`"Mainnet"` or `"Testnet"`).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[display("{}", self.as_str())]
pub enum HyperliquidChain {
  /// Hyperliquid production mainnet (`"Mainnet"`).
  #[default]
  Mainnet,
  /// Hyperliquid public testnet (`"Testnet"`).
  Testnet,
}

impl HyperliquidChain {
  /// Returns the canonical Hyperliquid chain string (`"Mainnet"` or `"Testnet"`).
  #[inline(always)]
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Mainnet => "Mainnet",
      Self::Testnet => "Testnet",
    }
  }
}

/// Error returned when parsing a [`SignatureChainId`] from a hexadecimal string.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid signature chain ID hex string: {0}")]
pub struct ParseSignatureChainIdError(SmolStr);

/// EVM chain ID encoded as a `0x`-prefixed lowercase hexadecimal string on the wire
/// (e.g., `"0xa4b1"` for Arbitrum One or `"0x66eee"` for Arbitrum Sepolia).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct SignatureChainId(u64);

impl SignatureChainId {
  /// Arbitrum One chain ID (`0xa4b1` = `42161`).
  pub const ARBITRUM_MAINNET: Self = Self(0xa4b1);

  /// Arbitrum Sepolia chain ID (`0x66eee` = `421614`, default used by Hyperliquid's official SDK).
  pub const ARBITRUM_SEPOLIA: Self = Self(0x66eee);

  /// Creates a [`SignatureChainId`] from a raw `u64` chain ID.
  #[inline(always)]
  pub const fn new(chain_id: u64) -> Self {
    Self(chain_id)
  }

  /// Returns the numeric EVM chain ID.
  #[inline(always)]
  pub const fn get(self) -> u64 {
    self.0
  }
}

impl Default for SignatureChainId {
  #[inline(always)]
  fn default() -> Self {
    Self::ARBITRUM_SEPOLIA
  }
}

impl From<u64> for SignatureChainId {
  #[inline(always)]
  fn from(chain_id: u64) -> Self {
    Self(chain_id)
  }
}

impl From<SignatureChainId> for u64 {
  #[inline(always)]
  fn from(chain_id: SignatureChainId) -> Self {
    chain_id.0
  }
}

impl fmt::Display for SignatureChainId {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(f, "0x{:x}", self.0)
  }
}

impl FromStr for SignatureChainId {
  type Err = ParseSignatureChainIdError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let hex = s
      .strip_prefix("0x")
      .or_else(|| s.strip_prefix("0X"))
      .ok_or_else(|| ParseSignatureChainIdError(SmolStr::new(s)))?;
    u64::from_str_radix(hex, 16)
      .map(Self)
      .map_err(|_| ParseSignatureChainIdError(SmolStr::new(s)))
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer, de};

  impl Serialize for SignatureChainId {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let hex = smol_str::format_smolstr!("0x{:x}", self.0);
      serializer.serialize_str(hex.as_str())
    }
  }

  impl<'de> Deserialize<'de> for SignatureChainId {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct ChainIdVisitor;

      impl de::Visitor<'_> for ChainIdVisitor {
        type Value = SignatureChainId;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
          f.write_str("a 0x-prefixed hexadecimal chain ID string")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: de::Error,
        {
          value.parse().map_err(E::custom)
        }
      }

      deserializer.deserialize_str(ChainIdVisitor)
    }
  }
};

/// Secp256k1 ECDSA signature in Hyperliquid's wire `(r, s, v)` format.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Signature {
  r: B256,
  s: B256,
  v: u8,
}

impl Signature {
  /// Creates a signature from raw `(r, s, v)` components (`v` is `27` or `28`).
  #[inline(always)]
  pub const fn new(r: B256, s: B256, v: u8) -> Self {
    Self { r, s, v }
  }

  /// Builds a signature from a 65-byte `[r (32) || s (32) || v (1)]` array, normalizing
  /// recovery IDs `0`/`1` into Ethereum `27`/`28`.
  #[inline]
  pub fn from_bytes(bytes: &[u8; 65]) -> Self {
    let r = B256::from_slice(&bytes[..32]);
    let s = B256::from_slice(&bytes[32..64]);
    let v = match bytes[64] {
      0 | 1 => bytes[64] + 27,
      other => other,
    };
    Self { r, s, v }
  }

  /// Encodes this signature as 65 bytes `[r (32) || s (32) || v (1)]`.
  #[inline]
  pub fn to_bytes(&self) -> [u8; 65] {
    let mut out = [0u8; 65];
    out[..32].copy_from_slice(self.r.as_slice());
    out[32..64].copy_from_slice(self.s.as_slice());
    out[64] = self.v;
    out
  }

  /// Returns the 32-byte `r` scalar.
  #[inline(always)]
  pub const fn r(&self) -> B256 {
    self.r
  }

  /// Returns the 32-byte `s` scalar.
  #[inline(always)]
  pub const fn s(&self) -> B256 {
    self.s
  }

  /// Returns the Ethereum recovery ID (`27` or `28`).
  #[inline(always)]
  pub const fn v(&self) -> u8 {
    self.v
  }
}

/// Complete signed `POST /exchange` request envelope.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExchangeRequest<A> {
  action: A,
  nonce: u64,
  signature: Signature,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  vault_address: Option<Address>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  expires_after: Option<u64>,
}

impl<A> ExchangeRequest<A> {
  /// Creates a signed `POST /exchange` request envelope.
  #[inline(always)]
  pub const fn new(
    action: A,
    nonce: u64,
    signature: Signature,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Self {
    Self {
      action,
      nonce,
      signature,
      vault_address,
      expires_after,
    }
  }

  /// Returns a reference to the action payload.
  #[inline(always)]
  pub const fn action(&self) -> &A {
    &self.action
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }

  /// Returns the cryptographic signature.
  #[inline(always)]
  pub const fn signature(&self) -> Signature {
    self.signature
  }

  /// Returns the optional vault or sub-account address.
  #[inline(always)]
  pub const fn vault_address(&self) -> Option<Address> {
    self.vault_address
  }

  /// Returns the optional expiration timestamp in milliseconds.
  #[inline(always)]
  pub const fn expires_after(&self) -> Option<u64> {
    self.expires_after
  }

  /// Consumes the envelope and returns its action payload.
  #[inline(always)]
  pub fn into_action(self) -> A {
    self.action
  }
}

/// Unsigned `POST /exchange` request template (useful for offline inspection, dry-run CLI,
/// external KMS/HSM signing flows, and unsigned request fixtures).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UnsignedExchangeRequest<A> {
  action: A,
  nonce: u64,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  vault_address: Option<Address>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  expires_after: Option<u64>,
}

impl<A> UnsignedExchangeRequest<A> {
  /// Creates an unsigned `/exchange` request template.
  #[inline(always)]
  pub const fn new(
    action: A,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Self {
    Self {
      action,
      nonce,
      vault_address,
      expires_after,
    }
  }

  /// Returns a reference to the action payload.
  #[inline(always)]
  pub const fn action(&self) -> &A {
    &self.action
  }

  /// Returns the millisecond nonce.
  #[inline(always)]
  pub const fn nonce(&self) -> u64 {
    self.nonce
  }

  /// Returns the optional vault or sub-account address.
  #[inline(always)]
  pub const fn vault_address(&self) -> Option<Address> {
    self.vault_address
  }

  /// Returns the optional expiration timestamp in milliseconds.
  #[inline(always)]
  pub const fn expires_after(&self) -> Option<u64> {
    self.expires_after
  }

  /// Attaches `signature` to produce a wire-ready [`ExchangeRequest`].
  #[inline(always)]
  pub fn into_signed(self, signature: Signature) -> ExchangeRequest<A> {
    ExchangeRequest {
      action: self.action,
      nonce: self.nonce,
      signature,
      vault_address: self.vault_address,
      expires_after: self.expires_after,
    }
  }
}

/// Complete tagged union of all Hyperliquid Core `POST /exchange` actions.
///
/// Serializes with `"type": "<actionName>"` as the first map key, matching both Hyperliquid's
/// JSON wire format and canonical MsgPack L1 action hashing.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "type", rename_all = "camelCase"))]
#[non_exhaustive]
pub enum ExchangeAction {
  // ── Trading & Orders ──
  /// Place one or more limit/trigger orders.
  Order(OrderAction),
  /// Cancel orders by numeric exchange order ID.
  Cancel(CancelAction),
  /// Cancel orders by 128-bit client order ID.
  CancelByCloid(CancelByCloidAction),
  /// Schedule automatic cancellation of all open orders.
  ScheduleCancel(ScheduleCancelAction),
  /// Modify a single order.
  Modify(ModifyAction),
  /// Modify multiple orders atomically.
  BatchModify(BatchModifyAction),
  /// Submit a TWAP order.
  TwapOrder(TwapOrderAction),
  /// Cancel an active TWAP order.
  TwapCancel(TwapCancelAction),
  /// Submit a trailing stop order.
  TrailingStop(TrailingStopAction),

  // ── Margin, Leverage, Borrow/Lend, Subaccounts & Vaults ──
  /// Update cross or isolated leverage for an asset.
  UpdateLeverage(UpdateLeverageAction),
  /// Add or remove isolated position margin.
  UpdateIsolatedMargin(UpdateIsolatedMarginAction),
  /// Top up isolated-only margin.
  TopUpIsolatedOnlyMargin(TopUpIsolatedOnlyMarginAction),
  /// Supply, withdraw, borrow, or repay on borrow/lend markets.
  BorrowLend(BorrowLendAction),
  /// Create a new sub-account.
  CreateSubAccount(CreateSubAccountAction),
  /// Rename a sub-account.
  SubAccountModify(SubAccountModifyAction),
  /// Transfer USDC between master and sub-account.
  SubAccountTransfer(SubAccountTransferAction),
  /// Transfer a spot token between master and sub-account.
  SubAccountSpotTransfer(SubAccountSpotTransferAction),
  /// Create a new vault.
  CreateVault(CreateVaultAction),
  /// Deposit into or withdraw from a vault.
  VaultTransfer(VaultTransferAction),
  /// Distribute vault profits.
  VaultDistribute(VaultDistributeAction),
  /// Modify vault settings.
  VaultModify(VaultModifyAction),
  /// Transfer HIP-3 liquidator collateral.
  Hip3LiquidatorTransfer(Hip3LiquidatorTransferAction),

  // ── User-Signed Transfers, Staking & Account Approvals ──
  /// Send USDC to another Hyperliquid address (user-signed).
  UsdSend(UsdSendAction),
  /// Send a spot token to another Hyperliquid address (user-signed).
  SpotSend(SpotSendAction),
  /// Withdraw USDC via the bridge (user-signed).
  Withdraw3(Withdraw3Action),
  /// Transfer USDC between spot and perp balances (user-signed).
  UsdClassTransfer(UsdClassTransferAction),
  /// Transfer assets across spot/perp DEXs and subaccounts (user-signed).
  SendAsset(SendAssetAction),
  /// Transfer assets from HyperCore to HyperEVM with calldata (user-signed).
  SendToEvmWithData(SendToEvmWithDataAction),
  /// Approve an API agent wallet (user-signed).
  ApproveAgent(ApproveAgentAction),
  /// Approve a builder fee cap (user-signed).
  ApproveBuilderFee(ApproveBuilderFeeAction),
  /// Deposit HYPE into staking balance (user-signed).
  CDeposit(CDepositAction),
  /// Withdraw HYPE from staking balance (user-signed).
  CWithdraw(CWithdrawAction),
  /// Delegate or undelegate staked tokens to a validator (user-signed).
  TokenDelegate(TokenDelegateAction),
  /// Convert account into a multi-sig user (user-signed).
  ConvertToMultiSigUser(ConvertToMultiSigUserAction),
  /// Toggle HIP-3 DEX abstraction (user-signed).
  UserDexAbstraction(UserDexAbstractionAction),
  /// Set account abstraction mode (user-signed).
  UserSetAbstraction(UserSetAbstractionAction),
  /// Toggle portfolio margin (user-signed).
  UserPortfolioMargin(UserPortfolioMarginAction),
  /// Link a staking account and trading account (user-signed).
  LinkStakingUser(LinkStakingUserAction),
  /// Disable a linked trading user from its staking account (user-signed).
  StakingLinkDisableTradingUser(StakingLinkDisableTradingUserAction),

  // ── L1 Account, Agent, Staking & Multi-Sig ──
  /// Invalidate a pending nonce without state changes.
  Noop(NoopAction),
  /// Enable DEX abstraction via authorized agent.
  AgentEnableDexAbstraction(AgentEnableDexAbstractionAction),
  /// Set account abstraction mode via authorized agent.
  AgentSetAbstraction(AgentSetAbstractionAction),
  /// Send assets via authorized agent.
  AgentSendAsset(AgentSendAssetAction),
  /// Staking deposit v2 (L1-signed).
  CDeposit2(CDeposit2Action),
  /// Claim referral/staking rewards.
  ClaimRewards(ClaimRewardsAction),
  /// Reserve additional exchange rate-limit weight.
  ReserveRequestWeight(ReserveRequestWeightAction),
  /// Apply a referral code.
  SetReferrer(SetReferrerAction),
  /// Register a new referral code.
  RegisterReferrer(RegisterReferrerAction),
  /// Update leaderboard display name.
  SetDisplayName(SetDisplayNameAction),
  /// Toggle HyperEVM big blocks.
  EvmUserModify(EvmUserModifyAction),
  /// Configure spot user dusting preferences.
  SpotUser(SpotUserAction),
  /// Authorize an AQAv2 role on a token.
  AuthorizeAqav2Role(AuthorizeAqav2RoleAction),
  /// Update validator L1 stream risk-free rate.
  ValidatorL1Stream(ValidatorL1StreamAction),
  /// Submit a gossip priority slot bid.
  GossipPriorityBid(GossipPriorityBidAction),
  /// Execute a multi-sig action envelope.
  MultiSig(Box<MultiSigAction<ExchangeAction>>),

  // ── Outcomes, EVM Linking, Deployers & Consensus ──
  /// Merge, split, or negate prediction outcome tokens.
  UserOutcome(UserOutcomeAction),
  /// Finalize a HyperCore <-> HyperEVM contract link.
  FinalizeEvmContract(FinalizeEvmContractAction),
  /// HIP-1/HIP-2 spot deployer action.
  SpotDeploy(SpotDeployAction),
  /// HIP-3 perpetual DEX deployer action.
  PerpDeploy(PerpDeployAction),
  /// Consensus signer action (`"type": "CSignerAction"`).
  #[cfg_attr(feature = "serde", serde(rename = "CSignerAction"))]
  CSignerAction(CSignerAction),
  /// Consensus validator action (`"type": "CValidatorAction"`).
  #[cfg_attr(feature = "serde", serde(rename = "CValidatorAction"))]
  CValidatorAction(CValidatorAction),
}

impl ExchangeAction {
  /// Returns the canonical wire `"type"` tag string for this action.
  #[inline]
  pub const fn action_type(&self) -> &'static str {
    match self {
      Self::Order(_) => "order",
      Self::Cancel(_) => "cancel",
      Self::CancelByCloid(_) => "cancelByCloid",
      Self::ScheduleCancel(_) => "scheduleCancel",
      Self::Modify(_) => "modify",
      Self::BatchModify(_) => "batchModify",
      Self::TwapOrder(_) => "twapOrder",
      Self::TwapCancel(_) => "twapCancel",
      Self::TrailingStop(_) => "trailingStop",
      Self::UpdateLeverage(_) => "updateLeverage",
      Self::UpdateIsolatedMargin(_) => "updateIsolatedMargin",
      Self::TopUpIsolatedOnlyMargin(_) => "topUpIsolatedOnlyMargin",
      Self::BorrowLend(_) => "borrowLend",
      Self::CreateSubAccount(_) => "createSubAccount",
      Self::SubAccountModify(_) => "subAccountModify",
      Self::SubAccountTransfer(_) => "subAccountTransfer",
      Self::SubAccountSpotTransfer(_) => "subAccountSpotTransfer",
      Self::CreateVault(_) => "createVault",
      Self::VaultTransfer(_) => "vaultTransfer",
      Self::VaultDistribute(_) => "vaultDistribute",
      Self::VaultModify(_) => "vaultModify",
      Self::Hip3LiquidatorTransfer(_) => "hip3LiquidatorTransfer",
      Self::UsdSend(_) => "usdSend",
      Self::SpotSend(_) => "spotSend",
      Self::Withdraw3(_) => "withdraw3",
      Self::UsdClassTransfer(_) => "usdClassTransfer",
      Self::SendAsset(_) => "sendAsset",
      Self::SendToEvmWithData(_) => "sendToEvmWithData",
      Self::ApproveAgent(_) => "approveAgent",
      Self::ApproveBuilderFee(_) => "approveBuilderFee",
      Self::CDeposit(_) => "cDeposit",
      Self::CWithdraw(_) => "cWithdraw",
      Self::TokenDelegate(_) => "tokenDelegate",
      Self::ConvertToMultiSigUser(_) => "convertToMultiSigUser",
      Self::UserDexAbstraction(_) => "userDexAbstraction",
      Self::UserSetAbstraction(_) => "userSetAbstraction",
      Self::UserPortfolioMargin(_) => "userPortfolioMargin",
      Self::LinkStakingUser(_) => "linkStakingUser",
      Self::StakingLinkDisableTradingUser(_) => "stakingLinkDisableTradingUser",
      Self::Noop(_) => "noop",
      Self::AgentEnableDexAbstraction(_) => "agentEnableDexAbstraction",
      Self::AgentSetAbstraction(_) => "agentSetAbstraction",
      Self::AgentSendAsset(_) => "agentSendAsset",
      Self::CDeposit2(_) => "cDeposit2",
      Self::ClaimRewards(_) => "claimRewards",
      Self::ReserveRequestWeight(_) => "reserveRequestWeight",
      Self::SetReferrer(_) => "setReferrer",
      Self::RegisterReferrer(_) => "registerReferrer",
      Self::SetDisplayName(_) => "setDisplayName",
      Self::EvmUserModify(_) => "evmUserModify",
      Self::SpotUser(_) => "spotUser",
      Self::AuthorizeAqav2Role(_) => "authorizeAqav2Role",
      Self::ValidatorL1Stream(_) => "validatorL1Stream",
      Self::GossipPriorityBid(_) => "gossipPriorityBid",
      Self::MultiSig(_) => "multiSig",
      Self::UserOutcome(_) => "userOutcome",
      Self::FinalizeEvmContract(_) => "finalizeEvmContract",
      Self::SpotDeploy(_) => "spotDeploy",
      Self::PerpDeploy(_) => "perpDeploy",
      Self::CSignerAction(_) => "CSignerAction",
      Self::CValidatorAction(_) => "CValidatorAction",
    }
  }

  /// Returns `true` if this action uses Hyperliquid's `HyperliquidSignTransaction` user-signed
  /// EIP-712 flow rather than the L1 phantom-agent MsgPack flow.
  #[inline]
  pub const fn is_user_signed(&self) -> bool {
    matches!(
      self,
      Self::UsdSend(_)
        | Self::SpotSend(_)
        | Self::Withdraw3(_)
        | Self::UsdClassTransfer(_)
        | Self::SendAsset(_)
        | Self::SendToEvmWithData(_)
        | Self::ApproveAgent(_)
        | Self::ApproveBuilderFee(_)
        | Self::CDeposit(_)
        | Self::CWithdraw(_)
        | Self::TokenDelegate(_)
        | Self::ConvertToMultiSigUser(_)
        | Self::UserDexAbstraction(_)
        | Self::UserSetAbstraction(_)
        | Self::UserPortfolioMargin(_)
        | Self::LinkStakingUser(_)
        | Self::StakingLinkDisableTradingUser(_)
        | Self::MultiSig(_)
    )
  }

  /// Returns the batch size used for Hyperliquid `/exchange` rate-limit weight calculation
  /// (`1 + batch_len / 40`).
  #[inline]
  pub fn batch_len(&self) -> usize {
    match self {
      Self::Order(action) => action.orders().len(),
      Self::Cancel(action) => action.cancels().len(),
      Self::CancelByCloid(action) => action.cancels().len(),
      Self::BatchModify(action) => action.modifies().len(),
      _ => 0,
    }
  }
}

#[cfg(test)]
mod tests;
