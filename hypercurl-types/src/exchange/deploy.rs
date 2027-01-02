use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{Decimal, Utf8Bytes};

use super::normalize_opt_decimal;

#[cfg(feature = "serde")]
#[inline]
fn is_false(value: &bool) -> bool {
  !*value
}

/// Unit-like marker that serializes as JSON `null` (used by Hyperliquid's `jailSelf`/`unregister` payloads).
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct NullPayload;

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use serde::{Deserializer, Serializer, de};

  impl Serialize for NullPayload {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      serializer.serialize_unit()
    }
  }

  impl<'de> Deserialize<'de> for NullPayload {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct NullVisitor;
      impl de::Visitor<'_> for NullVisitor {
        type Value = NullPayload;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
          f.write_str("null")
        }

        fn visit_unit<E>(self) -> Result<Self::Value, E> {
          Ok(NullPayload)
        }

        fn visit_none<E>(self) -> Result<Self::Value, E> {
          Ok(NullPayload)
        }
      }
      deserializer.deserialize_unit(NullVisitor)
    }
  }
};

// ── CSignerAction & CValidatorAction ──────────────────────────────────────────────────────────

/// L1 consensus signer action (`"type": "CSignerAction"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum CSignerAction {
  /// Self-jail the validator signer (`{"jailSelf": null}`).
  JailSelf(NullPayload),
  /// Unjail the validator signer (`{"unjailSelf": null}`).
  UnjailSelf(NullPayload),
}

impl CSignerAction {
  /// Creates a `jailSelf` signer action.
  #[inline(always)]
  pub const fn jail_self() -> Self {
    Self::JailSelf(NullPayload)
  }

  /// Creates an `unjailSelf` signer action.
  #[inline(always)]
  pub const fn unjail_self() -> Self {
    Self::UnjailSelf(NullPayload)
  }
}

/// Validator node IP wrapper (`{"Ip": "192.0.2.1"}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ValidatorNodeIp {
  /// Plain IP address string.
  Ip(Utf8Bytes),
}

/// Profile payload for [`CValidatorAction::ChangeProfile`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ChangeValidatorProfile {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  node_ip: Option<ValidatorNodeIp>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  name: Option<Utf8Bytes>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  description: Option<Utf8Bytes>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  commission_bps: Option<u32>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  signer: Option<Address>,
  unjailed: bool,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  disable_delegations: Option<bool>,
}

/// Registration profile nested inside [`RegisterValidator`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ValidatorProfile {
  node_ip: ValidatorNodeIp,
  name: Utf8Bytes,
  description: Utf8Bytes,
  delegations_disabled: bool,
  commission_bps: u32,
  signer: Address,
}

/// Payload for [`CValidatorAction::Register`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RegisterValidator {
  profile: ValidatorProfile,
  unjailed: bool,
  initial_wei: u64,
}

/// L1 consensus validator action (`"type": "CValidatorAction"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum CValidatorAction {
  /// Updates validator profile fields.
  ChangeProfile(ChangeValidatorProfile),
  /// Registers a new validator.
  Register(RegisterValidator),
  /// Unregisters the validator (`{"unregister": null}`).
  Unregister(NullPayload),
}

// ── UserOutcome & FinalizeEvmContract ─────────────────────────────────────────────────────────

/// Payload for [`UserOutcomeAction::MergeOutcome`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MergeOutcome {
  /// The outcome ID.
  outcome: u64,
  /// The optional merge amount (`None` = full balance).
  #[view(new(fn = normalize_opt_decimal), get(by = copy))]
  amount: Option<Decimal>,
}

/// Payload for [`UserOutcomeAction::MergeQuestion`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MergeQuestion {
  /// The question ID.
  question: u64,
  /// The optional merge amount (`None` = full balance).
  #[view(new(fn = normalize_opt_decimal), get(by = copy))]
  amount: Option<Decimal>,
}

/// Payload for [`UserOutcomeAction::NegateOutcome`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct NegateOutcome {
  /// The question ID.
  question: u64,
  /// The outcome ID.
  outcome: u64,
  /// The negate amount.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  amount: Decimal,
}

/// Payload for [`UserOutcomeAction::SplitOutcome`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SplitOutcome {
  /// The outcome ID.
  outcome: u64,
  /// The split amount.
  #[view(new(fn = Decimal::normalize), get(by = copy))]
  amount: Decimal,
}

/// L1 prediction/outcome user action (`"type": "userOutcome"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum UserOutcomeAction {
  /// Merges complementary outcome tokens back into collateral.
  MergeOutcome(MergeOutcome),
  /// Merges all outcomes of a question back into collateral.
  MergeQuestion(MergeQuestion),
  /// Negates a single outcome within a multi-outcome question.
  NegateOutcome(NegateOutcome),
  /// Splits collateral into complementary outcome tokens.
  SplitOutcome(SplitOutcome),
}

/// Nonce payload for [`FinalizeEvmContractInput::Create`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CreateEvmContractNonce {
  /// The deployer EVM nonce.
  nonce: u64,
}

/// Input mode for [`FinalizeEvmContractAction`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline)),
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum FinalizeEvmContractInput {
  /// Finalize by EVM `CREATE` deployment nonce (`{"create":{"nonce":0}}`).
  Create(CreateEvmContractNonce),
  /// Finalize using custom storage slot (`"customStorageSlot"`).
  CustomStorageSlot,
  /// Finalize using first storage slot (`"firstStorageSlot"`).
  FirstStorageSlot,
}

/// L1 action finalizing a HyperCore <-> HyperEVM token link (`"type": "finalizeEvmContract"`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FinalizeEvmContractAction {
  /// The spot token index.
  token: u64,
  /// The finalization input strategy.
  input: FinalizeEvmContractInput,
}

// ── SpotDeployAction (HIP-1 / HIP-2) ──────────────────────────────────────────────────────────

/// Token-only payload shared by several [`SpotDeployAction`] variants.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotDeployToken {
  /// The spot token index.
  token: u64,
}

/// Payload for [`SpotDeployAction::FreezeUser`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotDeployFreezeUser {
  token: u64,
  user: Address,
  freeze: bool,
}

/// Payload for [`SpotDeployAction::Genesis`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SpotDeployGenesis {
  token: u64,
  max_supply: Decimal,
  #[cfg_attr(feature = "serde", serde(default, skip_serializing_if = "is_false"))]
  no_hyperliquidity: bool,
}

/// Payload for [`SpotDeployAction::RegisterHyperliquidity`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotDeployRegisterHyperliquidity {
  spot: u64,
  start_px: Decimal,
  order_sz: Decimal,
  n_orders: u64,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  n_seeded_levels: Option<u64>,
}

/// Payload for [`SpotDeployAction::RegisterSpot`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotDeployRegisterSpot {
  tokens: [u64; 2],
}

/// Token specification nested inside [`SpotDeployRegisterToken2`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotTokenSpec {
  name: Utf8Bytes,
  sz_decimals: u8,
  wei_decimals: u8,
}

/// Payload for [`SpotDeployAction::RegisterToken2`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotDeployRegisterToken2 {
  spec: SpotTokenSpec,
  max_gas: u64,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  full_name: Option<Utf8Bytes>,
}

/// Payload for [`SpotDeployAction::SetDeployerLabel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotDeploySetLabel {
  label: Utf8Bytes,
}

/// Payload for [`SpotDeployAction::SetDeployerTradingFeeShare`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotDeployFeeShare {
  token: u64,
  share: Utf8Bytes,
}

/// Token annotation metadata nested inside [`SpotDeploySetTokenAnnotation`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotTokenAnnotation {
  category: Utf8Bytes,
  description: Utf8Bytes,
  display_name: Option<Utf8Bytes>,
  keywords: Vec<Utf8Bytes>,
}

/// Payload for [`SpotDeployAction::SetTokenAnnotation`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotDeploySetTokenAnnotation {
  token: u64,
  annotation: SpotTokenAnnotation,
}

/// Payload for [`SpotDeployAction::UserGenesis`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotDeployUserGenesis {
  token: u64,
  user_and_wei: Vec<(Address, Decimal)>,
  existing_token_and_wei: Vec<(u64, Decimal)>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  blacklist_users: Option<Vec<(Address, bool)>>,
}

/// Payload for [`SpotDeployAction::RequestEvmContract`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotDeployRequestEvmContract {
  token: u64,
  address: Address,
  evm_extra_wei_decimals: i8,
}

/// L1 spot deployer action (`"type": "spotDeploy"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub enum SpotDeployAction {
  /// Disables aligned quote token status.
  DisableAlignedQuoteToken(SpotDeployToken),
  /// Disables quote token status.
  DisableQuoteToken(SpotDeployToken),
  /// Enables aligned quote token status.
  EnableAlignedQuoteToken(SpotDeployToken),
  /// Enables freeze privilege on a token.
  EnableFreezePrivilege(SpotDeployToken),
  /// Enables quote token status.
  EnableQuoteToken(SpotDeployToken),
  /// Freezes or unfreezes a user's token balance.
  FreezeUser(SpotDeployFreezeUser),
  /// Triggers genesis distribution.
  Genesis(SpotDeployGenesis),
  /// Registers HIP-2 hyperliquidity parameters.
  RegisterHyperliquidity(SpotDeployRegisterHyperliquidity),
  /// Registers a spot pair from two token indices.
  RegisterSpot(SpotDeployRegisterSpot),
  /// Registers a new HIP-1 token specification.
  RegisterToken2(SpotDeployRegisterToken2),
  /// Requests a HyperCore <-> HyperEVM contract link.
  RequestEvmContract(SpotDeployRequestEvmContract),
  /// Permanently revokes freeze privilege on a token.
  RevokeFreezePrivilege(SpotDeployToken),
  /// Sets the deployer label.
  SetDeployerLabel(SpotDeploySetLabel),
  /// Sets the deployer trading fee share.
  SetDeployerTradingFeeShare(SpotDeployFeeShare),
  /// Updates token annotation metadata.
  SetTokenAnnotation(SpotDeploySetTokenAnnotation),
  /// Sets user genesis balances.
  UserGenesis(SpotDeployUserGenesis),
}

// ── PerpDeployAction (HIP-3) ──────────────────────────────────────────────────────────────────

/// Payload for [`PerpDeployAction::HaltTrading`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeployHaltTrading {
  coin: Utf8Bytes,
  is_halted: bool,
}

/// Margin tier entry inside [`PerpDeployMarginTableSpec`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeployMarginTier {
  lower_bound: u64,
  max_leverage: u32,
}

/// Margin table specification nested inside [`PerpDeployInsertMarginTable`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeployMarginTableSpec {
  description: Utf8Bytes,
  margin_tiers: Vec<PerpDeployMarginTier>,
}

/// Payload for [`PerpDeployAction::InsertMarginTable`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeployInsertMarginTable {
  dex: Utf8Bytes,
  margin_table: PerpDeployMarginTableSpec,
}

/// Asset specification inside [`PerpDeployRegisterAsset`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeployAssetRequest {
  coin: Utf8Bytes,
  sz_decimals: u8,
  oracle_px: Decimal,
  margin_table_id: u32,
  only_isolated: bool,
}

/// Payload for [`PerpDeployAction::RegisterAsset`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeployRegisterAsset {
  dex: Utf8Bytes,
  asset_request: PerpDeployAssetRequest,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  max_gas: Option<u64>,
}

/// Asset specification inside [`PerpDeployRegisterAsset2`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeployAssetRequest2 {
  coin: Utf8Bytes,
  sz_decimals: u8,
  oracle_px: Decimal,
  margin_table_id: u32,
  margin_mode: Utf8Bytes,
}

/// Payload for [`PerpDeployAction::RegisterAsset2`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeployRegisterAsset2 {
  dex: Utf8Bytes,
  asset_request: PerpDeployAssetRequest2,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  max_gas: Option<u64>,
}

/// Fee scale & growth mode spec inside [`PerpDeployAction::SetDeployerFees`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeployFeeSpec {
  scale: Decimal,
  growth_mode: bool,
}

/// Payload for [`PerpDeployAction::SetFeeRecipient`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeploySetFeeRecipient {
  dex: Utf8Bytes,
  fee_recipient: Address,
}

/// Payload for [`PerpDeployAction::SetOracle`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeploySetOracle {
  dex: Utf8Bytes,
  oracle_pxs: Vec<(Utf8Bytes, Decimal)>,
  mark_pxs: Vec<Vec<(Utf8Bytes, Decimal)>>,
  external_perp_pxs: Vec<(Utf8Bytes, Decimal)>,
}

/// Payload for [`PerpDeployAction::SetPerpAnnotation`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeploySetAnnotation {
  coin: Utf8Bytes,
  category: Utf8Bytes,
  description: Utf8Bytes,
  display_name: Option<Utf8Bytes>,
  keywords: Vec<Utf8Bytes>,
}

/// Sub-deployer permission grant entry inside [`PerpDeploySetSubDeployers`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpSubDeployerUpdate {
  variant: Utf8Bytes,
  user: Address,
  allowed: bool,
}

/// Payload for [`PerpDeployAction::SetSubDeployers`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpDeploySetSubDeployers {
  dex: Utf8Bytes,
  sub_deployers: Vec<PerpSubDeployerUpdate>,
}

/// L1 HIP-3 perpetual DEX deployer action (`"type": "perpDeploy"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[non_exhaustive]
pub enum PerpDeployAction {
  /// Disables a builder-deployed perpetual DEX.
  DisableDex(Utf8Bytes),
  /// Halts or resumes trading for a market.
  HaltTrading(PerpDeployHaltTrading),
  /// Inserts a new margin table into a DEX.
  InsertMarginTable(PerpDeployInsertMarginTable),
  /// Registers a perpetual asset (v1).
  RegisterAsset(PerpDeployRegisterAsset),
  /// Registers a perpetual asset with explicit margin mode (v2).
  RegisterAsset2(PerpDeployRegisterAsset2),
  /// Sets deployer fee scale and growth mode per coin.
  SetDeployerFees(Vec<(Utf8Bytes, PerpDeployFeeSpec)>),
  /// Sets the fee recipient address for a DEX.
  SetFeeRecipient(PerpDeploySetFeeRecipient),
  /// Sets funding rate clamps per coin.
  SetFundingClamps(Vec<(Utf8Bytes, Decimal)>),
  /// Sets funding interest rates per coin.
  SetFundingInterestRates(Vec<(Utf8Bytes, Decimal)>),
  /// Sets funding rate multipliers per coin.
  SetFundingMultipliers(Vec<(Utf8Bytes, Decimal)>),
  /// Sets margin modes per coin.
  SetMarginModes(Vec<(Utf8Bytes, Utf8Bytes)>),
  /// Sets margin table IDs per coin.
  SetMarginTableIds(Vec<(Utf8Bytes, u32)>),
  /// Sets open interest caps per coin.
  SetOpenInterestCaps(Vec<(Utf8Bytes, u64)>),
  /// Updates oracle, mark, and external perp prices for a DEX.
  SetOracle(PerpDeploySetOracle),
  /// Updates coin annotation metadata.
  SetPerpAnnotation(PerpDeploySetAnnotation),
  /// Updates sub-deployer permissions for a DEX.
  SetSubDeployers(PerpDeploySetSubDeployers),
}
