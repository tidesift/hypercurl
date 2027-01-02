use alloy_primitives::{Address, Bytes};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, Utf8Bytes};

use super::{HyperliquidChain, Signature, SignatureChainId};

/// User-signed USDC transfer to another Hyperliquid address (`"type": "usdSend"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UsdSendAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The recipient address.
  #[view(get(by = copy))]
  destination: Address,
  /// The USDC transfer amount.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  amount: Decimal,
  /// The millisecond timestamp / nonce.
  time: u64,
}

/// User-signed spot token transfer (`"type": "spotSend"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotSendAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The recipient address.
  #[view(get(by = copy))]
  destination: Address,
  /// The spot token identifier (`"NAME:0x..."`).
  #[view(new(into), get(const = false))]
  token: Utf8Bytes,
  /// The token amount.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  amount: Decimal,
  /// The millisecond timestamp / nonce.
  time: u64,
}

/// User-signed bridge withdrawal (`"type": "withdraw3"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Withdraw3Action {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The destination L1/bridge address.
  #[view(get(by = copy))]
  destination: Address,
  /// The withdrawal USDC amount.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  amount: Decimal,
  /// The millisecond timestamp / nonce.
  time: u64,
}

/// User-signed USDC transfer between spot and perp balances (`"type": "usdClassTransfer"`).
///
/// `amount` is preserved as `Utf8Bytes` because Hyperliquid supports optional subaccount suffixes
/// such as `"1 subaccount:0x..."`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UsdClassTransferAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The amount string (optionally suffixed with `subaccount:0x...`).
  #[view(new(into), get(const = false))]
  amount: Utf8Bytes,
  /// `true` for Spot -> Perp, `false` for Perp -> Spot.
  to_perp: bool,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed generalized asset transfer across spot, perp DEXs, and subaccounts (`"type": "sendAsset"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(attrs(inline, allow(clippy::too_many_arguments))),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SendAssetAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The destination address.
  #[view(get(by = copy))]
  destination: Address,
  /// The source DEX (`""` for default perp, `"spot"`, or HIP-3 DEX name).
  #[view(new(into), get(const = false))]
  source_dex: Utf8Bytes,
  /// The destination DEX.
  #[view(new(into), get(const = false))]
  destination_dex: Utf8Bytes,
  /// The token identifier.
  #[view(new(into), get(const = false))]
  token: Utf8Bytes,
  /// The transfer amount.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  amount: Decimal,
  /// The optional source sub-account address string (`""` if master).
  #[view(new(into), get(const = false))]
  from_sub_account: Utf8Bytes,
  /// The millisecond nonce.
  nonce: u64,
}

/// Destination recipient address encoding for [`SendToEvmWithDataAction`].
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
pub enum AddressEncoding {
  /// EVM hexadecimal address (`"hex"`).
  Hex,
  /// Base58 address (`"base58"`).
  Base58,
}

/// User-signed Core-to-EVM transfer with calldata (`"type": "sendToEvmWithData"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(attrs(inline, allow(clippy::too_many_arguments))),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SendToEvmWithDataAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The token identifier.
  #[view(new(into), get(const = false))]
  token: Utf8Bytes,
  /// The transfer amount.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  amount: Decimal,
  /// The source DEX.
  #[view(new(into), get(const = false))]
  source_dex: Utf8Bytes,
  /// The encoded destination recipient string.
  #[view(new(into), get(const = false))]
  destination_recipient: Utf8Bytes,
  /// The address encoding (`"hex"` or `"base58"`).
  address_encoding: AddressEncoding,
  /// The destination chain ID.
  destination_chain_id: u32,
  /// The destination EVM gas limit.
  gas_limit: u64,
  /// The calldata bytes.
  #[view(get(const = false, type = &[u8], fn = <Bytes as core::convert::AsRef<[u8]>>::as_ref))]
  data: Bytes,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed API wallet approval (`"type": "approveAgent"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApproveAgentAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The API wallet address to authorize.
  #[view(get(by = copy))]
  agent_address: Address,
  /// The optional human-readable agent name.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  agent_name: Option<Utf8Bytes>,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed builder fee approval (`"type": "approveBuilderFee"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ApproveBuilderFeeAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The builder address.
  #[view(get(by = copy))]
  builder: Address,
  /// The maximum approved fee rate string (e.g., `"0.001%"`).
  #[view(new(into), get(const = false))]
  max_fee_rate: Utf8Bytes,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed staking deposit (`"type": "cDeposit"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CDepositAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The deposit amount in native wei units (1e8).
  wei: u64,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed staking withdrawal (`"type": "cWithdraw"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CWithdrawAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The withdrawal amount in native wei units (1e8).
  wei: u64,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed validator delegation/undelegation (`"type": "tokenDelegate"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TokenDelegateAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The validator address.
  #[view(get(by = copy))]
  validator: Address,
  /// The delegation amount in wei units.
  wei: u64,
  /// `true` to undelegate, `false` to delegate.
  is_undelegate: bool,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed conversion to multi-sig account (`"type": "convertToMultiSigUser"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ConvertToMultiSigUserAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The JSON-encoded authorized signers configuration.
  #[view(new(into), get(const = false))]
  signers: Utf8Bytes,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed HIP-3 DEX abstraction toggle (`"type": "userDexAbstraction"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserDexAbstractionAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The target user address.
  #[view(get(by = copy))]
  user: Address,
  /// Whether DEX abstraction is enabled.
  enabled: bool,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed account abstraction mode selection (`"type": "userSetAbstraction"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserSetAbstractionAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The target user address.
  #[view(get(by = copy))]
  user: Address,
  /// The abstraction mode name (e.g., `"disabled"`, `"unifiedAccount"`, `"portfolioMargin"`).
  #[view(new(into), get(const = false))]
  abstraction: Utf8Bytes,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed portfolio margin toggle (`"type": "userPortfolioMargin"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserPortfolioMarginAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The target user address.
  #[view(get(by = copy))]
  user: Address,
  /// Whether portfolio margin is enabled.
  enabled: bool,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed staking/trading account link (`"type": "linkStakingUser"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LinkStakingUserAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The paired user address.
  #[view(get(by = copy))]
  user: Address,
  /// `true` when finalizing the link from the staking account.
  is_finalize: bool,
  /// The millisecond nonce.
  nonce: u64,
}

/// User-signed action disabling a linked trading account (`"type": "stakingLinkDisableTradingUser"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct StakingLinkDisableTradingUserAction {
  /// The target Hyperliquid chain.
  hyperliquid_chain: HyperliquidChain,
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The linked trading user address to disable.
  #[view(get(by = copy))]
  trading_user: Address,
  /// The millisecond nonce.
  nonce: u64,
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AgentSetAbstractionAction {
  /// The short abstraction code (`"u"`, `"i"`, or `"p"`).
  #[view(new(into))]
  abstraction: Utf8Bytes,
}

/// L1 agent-signed asset transfer (`"type": "agentSendAsset"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AgentSendAssetAction {
  /// The destination address.
  #[view(get(by = copy))]
  destination: Address,
  /// The source DEX.
  #[view(new(into), get(const = false))]
  source_dex: Utf8Bytes,
  /// The destination DEX.
  #[view(new(into), get(const = false))]
  destination_dex: Utf8Bytes,
  /// The token identifier.
  #[view(new(into), get(const = false))]
  token: Utf8Bytes,
  /// The transfer amount.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  amount: Decimal,
  /// The source sub-account string.
  #[view(new(into), get(const = false))]
  from_sub_account: Utf8Bytes,
  /// The nonce.
  nonce: u64,
}

/// L1 staking deposit v2 (`"type": "cDeposit2"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CDeposit2Action {
  /// The deposit amount in wei units.
  wei: u64,
}

/// L1 action claiming referral/staking rewards (`"type": "claimRewards"`).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ClaimRewardsAction;

/// L1 action reserving additional exchange action weight (`"type": "reserveRequestWeight"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct ReserveRequestWeightAction {
  /// The weight units to reserve.
  weight: u64,
  /// The optional destination address; omitted in wire encoding and L1 MsgPack hashing when unset.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  destination: Option<Address>,
}

/// L1 action setting a referral code (`"type": "setReferrer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SetReferrerAction {
  /// The referral code.
  #[view(new(into))]
  code: Utf8Bytes,
}

/// L1 action registering a new referral code (`"type": "registerReferrer"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RegisterReferrerAction {
  /// The referral code to register.
  #[view(new(into))]
  code: Utf8Bytes,
}

/// L1 action updating leaderboard display name (`"type": "setDisplayName"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SetDisplayNameAction {
  /// The display name.
  #[view(new(into))]
  display_name: Utf8Bytes,
}

/// L1 action toggling HyperEVM big blocks (`"type": "evmUserModify"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct EvmUserModifyAction {
  /// Whether big blocks are enabled.
  using_big_blocks: bool,
}

/// Inner toggle payload for [`SpotUserAction`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ToggleSpotDusting {
  /// `true` to opt out of spot dusting.
  opt_out: bool,
}

/// L1 spot user preferences action (`"type": "spotUser"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotUserAction {
  /// The spot dusting toggle payload.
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
}

/// L1 AQAv2 role authorization action (`"type": "authorizeAqav2Role"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AuthorizeAqav2RoleAction {
  /// The token index.
  token: u64,
  /// The role name (e.g., `"technical"`, `"treasury"`).
  #[view(new(into), get(const = false))]
  role: Utf8Bytes,
}

/// L1 validator stream parameter update (`"type": "validatorL1Stream"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ValidatorL1StreamAction {
  /// The risk-free rate decimal.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  risk_free_rate: Decimal,
}

/// L1 gossip priority slot bid (`"type": "gossipPriorityBid"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct GossipPriorityBidAction {
  /// The gossip slot ID.
  slot_id: u64,
  /// The node IP string.
  #[view(new(into), get(const = false))]
  ip: Utf8Bytes,
  /// The max gas bid.
  max_gas: u64,
}

/// Inner payload carried inside [`MultiSigAction`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MultiSigPayload<A> {
  /// The multi-sig account address.
  #[view(get(by = copy))]
  multi_sig_user: Address,
  /// The outer envelope signer address.
  #[view(get(by = copy))]
  outer_signer: Address,
  /// The wrapped action.
  #[view(get(by = ref))]
  action: A,
}

/// Multi-sig envelope action (`"type": "multiSig"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MultiSigAction<A> {
  /// The EIP-712 signing chain ID.
  signature_chain_id: SignatureChainId,
  /// The collected co-signer signatures.
  signatures: Vec<Signature>,
  /// The multi-sig payload.
  #[view(get(by = ref))]
  payload: MultiSigPayload<A>,
}
