//! Deterministic, transport-blind MsgPack + EIP-712 signing engine for Hyperliquid Core's
//! `POST /exchange` endpoint.
//!
//! Supports both:
//! - **Two-phase external signing** (Browser MetaMask / WalletConnect, AWS KMS, HSM, hardware
//!   wallets): compute the exact 32-byte EIP-712 digest with
//!   [`crate::signing::l1_signing_hash`], [`crate::signing::user_signed_signing_hash`], or
//!   [`SignableAction::signing_hash`], sign externally, and attach the resulting
//!   [`hypercurl_types::exchange::Signature`] via
//!   [`hypercurl_types::exchange::UnsignedExchangeRequest::into_signed`].
//! - **Inline local signing** via [`Signer`] / [`LocalSigner`] (pure Rust `k256` RFC 6979
//!   deterministic secp256k1 ECDSA, `wasm32`-compatible, zero hidden randomness).

use core::fmt;

use alloy_primitives::{Address, B256, keccak256};
use hypercurl_types::exchange::{
  ApproveAgentAction, ApproveBuilderFeeAction, CDepositAction, CWithdrawAction,
  ConvertToMultiSigUserAction, ExchangeAction, ExchangeRequest, HyperliquidChain,
  LinkStakingUserAction, SendAssetAction, SendToEvmWithDataAction, Signature, SignatureChainId,
  SpotSendAction, StakingLinkDisableTradingUserAction, TokenDelegateAction, UsdClassTransferAction,
  UsdSendAction, UserDexAbstractionAction, UserPortfolioMarginAction, UserSetAbstractionAction,
  Withdraw3Action,
};
use k256::ecdsa::{RecoveryId, Signature as K256Signature, SigningKey, VerifyingKey};
use packvec::format_utf8bytes;
use serde::Serialize;
use vitrina::View;

use crate::network::Network;

/// Error returned while hashing, signing, or recovering Hyperliquid `/exchange` signatures.
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum SigningError {
  /// Canonical MessagePack encoding of an L1 action failed.
  #[error("failed to encode L1 action as canonical MsgPack: {0}")]
  MsgPack(#[from] rmp_serde::encode::Error),

  /// The request envelope is incompatible with its user-signed action.
  #[view(skip)]
  #[error("invalid user-signed action envelope: {0}")]
  InvalidUserEnvelope(&'static str),

  /// The provided private key bytes or hex string were invalid.
  #[error("invalid secp256k1 private key")]
  InvalidPrivateKey,

  /// Secp256k1 ECDSA signature generation failed.
  #[error("secp256k1 ECDSA signing failed")]
  SigningFailed,

  /// The signature `v` or `(r, s)` scalars were malformed.
  #[error("invalid secp256k1 signature")]
  InvalidSignature,

  /// Recovering the signer public key from `(digest, signature)` failed.
  #[error("failed to recover signer address from signature")]
  RecoveryFailed,
}

/// Abstracts any secp256k1 ECDSA digest signer (local key, agent wallet, KMS, or test double).
pub trait Signer {
  /// Returns the Ethereum address corresponding to this signer's public key.
  fn address(&self) -> Address;

  /// Signs a 32-byte EIP-712 digest and returns Hyperliquid's wire `(r, s, v)` [`Signature`].
  fn sign_digest(&self, digest: B256) -> Result<Signature, SigningError>;

  /// Signs any [`SignableAction`] into a wire-ready [`ExchangeRequest`].
  #[inline]
  fn sign_action<A: SignableAction>(
    &self,
    action: A,
    network: Network,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<ExchangeRequest<A>, SigningError> {
    let digest = action.signing_hash(network, nonce, vault_address, expires_after)?;
    let signature = self.sign_digest(digest)?;
    Ok(ExchangeRequest::new(
      action,
      nonce,
      signature,
      vault_address,
      expires_after,
    ))
  }
}

/// Pure-Rust local secp256k1 ECDSA signer backed by `k256` (RFC 6979 deterministic signatures).
///
/// Redacts private key material in [`fmt::Debug`].
#[derive(Clone, View)]
#[view(get(const, attrs(inline)))]
pub struct LocalSigner {
  #[view(skip)]
  key: SigningKey,
  /// The Ethereum address derived from this signer's public key.
  #[view(get(by = copy))]
  address: Address,
}

impl fmt::Debug for LocalSigner {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("LocalSigner")
      .field("address", &self.address)
      .field("key", &"<redacted>")
      .finish()
  }
}

impl LocalSigner {
  /// Constructs a [`LocalSigner`] from 32 raw big-endian secp256k1 private key bytes.
  pub fn from_bytes(secret_key: &[u8; 32]) -> Result<Self, SigningError> {
    let key = SigningKey::from_slice(secret_key).map_err(|_| SigningError::InvalidPrivateKey)?;
    let address = verifying_key_to_address(key.verifying_key());
    Ok(Self { key, address })
  }

  /// Constructs a [`LocalSigner`] from a 64-character hexadecimal string (with or without `0x`).
  pub fn from_hex_str(hex: &str) -> Result<Self, SigningError> {
    let trimmed = hex.trim();
    let raw_hex = trimmed
      .strip_prefix("0x")
      .or_else(|| trimmed.strip_prefix("0X"))
      .unwrap_or(trimmed);
    let bytes: B256 = raw_hex
      .parse()
      .map_err(|_| SigningError::InvalidPrivateKey)?;
    Self::from_bytes(bytes.as_ref())
  }
}

impl Signer for LocalSigner {
  #[inline(always)]
  fn address(&self) -> Address {
    self.address
  }

  fn sign_digest(&self, digest: B256) -> Result<Signature, SigningError> {
    let (sig, rec_id) = self.key.sign_prehash_recoverable(digest.as_slice());
    let bytes = sig.to_bytes();
    let r = B256::from_slice(&bytes[..32]);
    let s = B256::from_slice(&bytes[32..64]);
    let v = 27u8 + rec_id.to_byte();
    Ok(Signature::new(r, s, v))
  }
}

/// Recovers the Ethereum signer [`Address`] from a 32-byte EIP-712 `digest` and [`Signature`].
pub fn recover_address(digest: B256, signature: Signature) -> Result<Address, SigningError> {
  let rec_byte = match signature.v() {
    27 | 28 => signature.v() - 27,
    0 | 1 => signature.v(),
    _ => return Err(SigningError::InvalidSignature),
  };
  let rec_id = RecoveryId::from_byte(rec_byte).ok_or(SigningError::InvalidSignature)?;
  let mut rs = [0u8; 64];
  rs[..32].copy_from_slice(signature.r().as_slice());
  rs[32..64].copy_from_slice(signature.s().as_slice());
  let k256_sig = K256Signature::from_slice(&rs).map_err(|_| SigningError::InvalidSignature)?;
  let vk = VerifyingKey::recover_from_prehash(digest.as_slice(), &k256_sig, rec_id)
    .map_err(|_| SigningError::RecoveryFailed)?;
  Ok(verifying_key_to_address(&vk))
}

#[inline]
fn verifying_key_to_address(vk: &VerifyingKey) -> Address {
  let encoded = vk.to_sec1_point(false);
  let hash = keccak256(&encoded.as_bytes()[1..]);
  Address::from_slice(&hash[12..])
}

// ── Canonical MsgPack + L1 Phantom-Agent EIP-712 Hashing ──────────────────────────────────────

/// Encodes any L1 action payload into Hyperliquid's canonical human-readable named MessagePack
/// bytes (exact field declaration order, `0x`-prefixed lowercase hex strings for addresses/cloids).
pub fn encode_action_msgpack<A: Serialize + ?Sized>(action: &A) -> Result<Vec<u8>, SigningError> {
  let mut buf = Vec::with_capacity(128);
  let mut serializer = rmp_serde::Serializer::new(&mut buf)
    .with_struct_map()
    .with_human_readable();
  action.serialize(&mut serializer)?;
  Ok(buf)
}

/// Computes Hyperliquid's L1 `action_hash` (`connectionId`) over `action`, `nonce`, optional
/// `vault_address`, and optional `expires_after`.
///
/// Exact byte layout (matching `hyperliquid-python-sdk`'s `action_hash`):
/// `msgpack(action) || nonce_be8 || (0x00 | 0x01 || vault_addr_20) || (optional: 0x00 || expires_be8)`.
pub fn l1_action_hash<A: Serialize + ?Sized>(
  action: &A,
  nonce: u64,
  vault_address: Option<Address>,
  expires_after: Option<u64>,
) -> Result<B256, SigningError> {
  let mut data = encode_action_msgpack(action)?;
  data.extend_from_slice(&nonce.to_be_bytes());
  match vault_address {
    None => data.push(0x00),
    Some(addr) => {
      data.push(0x01);
      data.extend_from_slice(addr.as_slice());
    }
  }
  if let Some(exp) = expires_after {
    data.push(0x00);
    data.extend_from_slice(&exp.to_be_bytes());
  }
  Ok(keccak256(&data))
}

/// Computes the EIP-712 domain separator for Hyperliquid L1 phantom-agent actions:
/// `{ name: "Exchange", version: "1", chainId: 1337, verifyingContract: 0x0 }`.
#[inline]
pub fn l1_domain_separator() -> B256 {
  eip712_domain_separator("Exchange", "1", 1337, Address::ZERO)
}

/// Computes the EIP-712 signing digest for an L1 phantom-agent `action_hash` on `network`.
pub fn l1_signing_hash(action_hash: B256, network: Network) -> B256 {
  let type_hash = keccak256(b"Agent(string source,bytes32 connectionId)");
  let source = if network.is_mainnet() { "a" } else { "b" };
  let mut encoded = [0u8; 96];
  encoded[0..32].copy_from_slice(type_hash.as_slice());
  encoded[32..64].copy_from_slice(keccak256(source.as_bytes()).as_slice());
  encoded[64..96].copy_from_slice(action_hash.as_slice());
  let struct_hash = keccak256(encoded);
  eip712_digest(l1_domain_separator(), struct_hash)
}

/// Computes the full EIP-712 signing digest for an L1 action (`action_hash` + `Agent` struct).
pub fn l1_action_signing_hash<A: Serialize + ?Sized>(
  action: &A,
  network: Network,
  nonce: u64,
  vault_address: Option<Address>,
  expires_after: Option<u64>,
) -> Result<B256, SigningError> {
  let hash = l1_action_hash(action, nonce, vault_address, expires_after)?;
  Ok(l1_signing_hash(hash, network))
}

// ── User-Signed EIP-712 Hashing (`HyperliquidSignTransaction`) ────────────────────────────────

/// Computes the EIP-712 domain separator for Hyperliquid user-signed actions:
/// `{ name: "HyperliquidSignTransaction", version: "1", chainId, verifyingContract: 0x0 }`.
#[inline]
pub fn user_signed_domain_separator(chain_id: SignatureChainId) -> B256 {
  eip712_domain_separator(
    "HyperliquidSignTransaction",
    "1",
    chain_id.get(),
    Address::ZERO,
  )
}

/// Computes the EIP-712 signing digest for a `HyperliquidTransaction:SendMultiSig` envelope.
pub fn multi_sig_envelope_signing_hash(
  chain: HyperliquidChain,
  signature_chain_id: SignatureChainId,
  multi_sig_action_hash: B256,
  nonce: u64,
) -> B256 {
  let type_hash = keccak256(
    b"HyperliquidTransaction:SendMultiSig(string hyperliquidChain,bytes32 multiSigActionHash,uint64 nonce)",
  );
  let struct_hash = hash_eip712_words(&[
    type_hash,
    encode_str(chain.as_str()),
    multi_sig_action_hash,
    encode_u64(nonce),
  ]);
  eip712_digest(
    user_signed_domain_separator(signature_chain_id),
    struct_hash,
  )
}

/// Computes the EIP-712 signing digest for a multi-sig L1 inner payload
/// (`[multi_sig_user_lowercase, outer_signer_lowercase, action]`).
pub fn multi_sig_l1_signing_hash<A: Serialize>(
  multi_sig_user: Address,
  outer_signer: Address,
  action: &A,
  network: Network,
  nonce: u64,
  vault_address: Option<Address>,
  expires_after: Option<u64>,
) -> Result<B256, SigningError> {
  let user_str = format_utf8bytes!("{multi_sig_user:#x}");
  let outer_str = format_utf8bytes!("{outer_signer:#x}");
  let envelope = (user_str.as_str(), outer_str.as_str(), action);
  l1_action_signing_hash(&envelope, network, nonce, vault_address, expires_after)
}

/// Computes the EIP-712 signing digest for any supported Hyperliquid user-signed action.
pub trait UserSignedAction {
  /// Returns the EIP-712 signing chain ID (`signatureChainId`).
  fn signature_chain_id(&self) -> SignatureChainId;

  /// Computes the EIP-712 `structHash` for this action.
  fn eip712_struct_hash(&self) -> B256;

  /// Computes the final 32-byte EIP-712 signing digest.
  #[inline]
  fn user_signed_digest(&self) -> B256 {
    eip712_digest(
      user_signed_domain_separator(self.signature_chain_id()),
      self.eip712_struct_hash(),
    )
  }
}

/// Computes the EIP-712 signing digest for a [`UserSignedAction`].
#[inline]
pub fn user_signed_signing_hash<A: UserSignedAction>(action: &A) -> B256 {
  action.user_signed_digest()
}

impl UserSignedAction for UsdSendAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:UsdSend(string hyperliquidChain,string destination,string amount,uint64 time)",
    );
    let dest = format_utf8bytes!("{:#x}", self.destination());
    let amt = format_utf8bytes!("{}", self.amount());
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_str(dest.as_str()),
      encode_str(amt.as_str()),
      encode_u64(self.time()),
    ])
  }
}

impl UserSignedAction for SpotSendAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:SpotSend(string hyperliquidChain,string destination,string token,string amount,uint64 time)",
    );
    let dest = format_utf8bytes!("{:#x}", self.destination());
    let amt = format_utf8bytes!("{}", self.amount());
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_str(dest.as_str()),
      encode_str(self.token()),
      encode_str(amt.as_str()),
      encode_u64(self.time()),
    ])
  }
}

impl UserSignedAction for Withdraw3Action {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:Withdraw(string hyperliquidChain,string destination,string amount,uint64 time)",
    );
    let dest = format_utf8bytes!("{:#x}", self.destination());
    let amt = format_utf8bytes!("{}", self.amount());
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_str(dest.as_str()),
      encode_str(amt.as_str()),
      encode_u64(self.time()),
    ])
  }
}

impl UserSignedAction for UsdClassTransferAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:UsdClassTransfer(string hyperliquidChain,string amount,bool toPerp,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_str(self.amount()),
      encode_bool(self.to_perp()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for SendAssetAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:SendAsset(string hyperliquidChain,string destination,string sourceDex,string destinationDex,string token,string amount,string fromSubAccount,uint64 nonce)",
    );
    let dest = format_utf8bytes!("{:#x}", self.destination());
    let amt = format_utf8bytes!("{}", self.amount());
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_str(dest.as_str()),
      encode_str(self.source_dex()),
      encode_str(self.destination_dex()),
      encode_str(self.token()),
      encode_str(amt.as_str()),
      encode_str(self.from_sub_account()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for SendToEvmWithDataAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:SendToEvmWithData(string hyperliquidChain,string token,string amount,string sourceDex,string destinationRecipient,string addressEncoding,uint32 destinationChainId,uint64 gasLimit,bytes data,uint64 nonce)",
    );
    let amt = format_utf8bytes!("{}", self.amount());
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_str(self.token()),
      encode_str(amt.as_str()),
      encode_str(self.source_dex()),
      encode_str(self.destination_recipient()),
      encode_str(self.address_encoding().as_str()),
      encode_u64(u64::from(self.destination_chain_id())),
      encode_u64(self.gas_limit()),
      keccak256(self.data()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for ApproveAgentAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:ApproveAgent(string hyperliquidChain,address agentAddress,string agentName,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_address(self.agent_address()),
      encode_str(self.agent_name().unwrap_or("")),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for ApproveBuilderFeeAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    // Note: Hyperliquid's official EIP-712 schema places `maxFeeRate` BEFORE `builder`.
    let type_hash = keccak256(
      b"HyperliquidTransaction:ApproveBuilderFee(string hyperliquidChain,string maxFeeRate,address builder,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_str(self.max_fee_rate()),
      encode_address(self.builder()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for CDepositAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:CDeposit(string hyperliquidChain,uint64 wei,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_u64(self.wei()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for CWithdrawAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:CWithdraw(string hyperliquidChain,uint64 wei,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_u64(self.wei()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for TokenDelegateAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:TokenDelegate(string hyperliquidChain,address validator,uint64 wei,bool isUndelegate,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_address(self.validator()),
      encode_u64(self.wei()),
      encode_bool(self.is_undelegate()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for ConvertToMultiSigUserAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:ConvertToMultiSigUser(string hyperliquidChain,string signers,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_str(self.signers()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for UserDexAbstractionAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:UserDexAbstraction(string hyperliquidChain,address user,bool enabled,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_address(self.user()),
      encode_bool(self.enabled()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for UserSetAbstractionAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:UserSetAbstraction(string hyperliquidChain,address user,string abstraction,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_address(self.user()),
      encode_str(self.abstraction()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for UserPortfolioMarginAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:UserPortfolioMargin(string hyperliquidChain,address user,bool enabled,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_address(self.user()),
      encode_bool(self.enabled()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for LinkStakingUserAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:LinkStakingUser(string hyperliquidChain,address user,bool isFinalize,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_address(self.user()),
      encode_bool(self.is_finalize()),
      encode_u64(self.nonce()),
    ])
  }
}

impl UserSignedAction for StakingLinkDisableTradingUserAction {
  #[inline(always)]
  fn signature_chain_id(&self) -> SignatureChainId {
    self.signature_chain_id()
  }

  fn eip712_struct_hash(&self) -> B256 {
    let type_hash = keccak256(
      b"HyperliquidTransaction:StakingLinkDisableTradingUser(string hyperliquidChain,address tradingUser,uint64 nonce)",
    );
    hash_eip712_words(&[
      type_hash,
      encode_str(self.hyperliquid_chain().as_str()),
      encode_address(self.trading_user()),
      encode_u64(self.nonce()),
    ])
  }
}

// ── Uniform `SignableAction` Trait ────────────────────────────────────────────────────────────

/// Uniform signing contract implemented by [`ExchangeAction`].
///
/// Automatically dispatches L1 actions to the canonical MsgPack + phantom-agent EIP-712 flow
/// and user-signed actions to the `HyperliquidSignTransaction` EIP-712 flow.
pub trait SignableAction: Serialize + Sized {
  /// Computes the 32-byte EIP-712 signing digest for this action.
  fn signing_hash(
    &self,
    network: Network,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<B256, SigningError>;

  /// Returns the Hyperliquid `/exchange` rate-limit batch length (`1 + batch_len / 40`).
  #[inline]
  fn exchange_batch_len(&self) -> usize {
    0
  }
}

impl SignableAction for ExchangeAction {
  fn signing_hash(
    &self,
    network: Network,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<B256, SigningError> {
    // User actions carry their own Hyperliquid network and timestamp. The wallet's
    // signatureChainId is independent of the selected Hyperliquid network.
    let user_digest =
      |action: &dyn UserSignedAction, chain: HyperliquidChain, embedded_nonce: u64| {
        if chain != network.chain() {
          return Err(SigningError::InvalidUserEnvelope(
            "hyperliquidChain does not match the selected network",
          ));
        }
        if embedded_nonce != nonce {
          return Err(SigningError::InvalidUserEnvelope(
            "action time or nonce does not match the request nonce",
          ));
        }
        if expires_after.is_some() {
          return Err(SigningError::InvalidUserEnvelope(
            "expiresAfter is unsupported",
          ));
        }
        Ok(action.user_signed_digest())
      };

    match self {
      Self::UsdSend(a) => user_digest(a, a.hyperliquid_chain(), a.time()),
      Self::SpotSend(a) => user_digest(a, a.hyperliquid_chain(), a.time()),
      Self::Withdraw3(a) => user_digest(a, a.hyperliquid_chain(), a.time()),
      Self::UsdClassTransfer(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::SendAsset(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::SendToEvmWithData(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::ApproveAgent(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::ApproveBuilderFee(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::CDeposit(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::CWithdraw(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::TokenDelegate(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::ConvertToMultiSigUser(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::UserDexAbstraction(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::UserSetAbstraction(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::UserPortfolioMargin(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::LinkStakingUser(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::StakingLinkDisableTradingUser(a) => user_digest(a, a.hyperliquid_chain(), a.nonce()),
      Self::MultiSig(a) => {
        let multi_sig_action_hash =
          l1_action_hash(a.as_ref(), nonce, vault_address, expires_after)?;
        let chain = if network.is_mainnet() {
          HyperliquidChain::Mainnet
        } else {
          HyperliquidChain::Testnet
        };
        Ok(multi_sig_envelope_signing_hash(
          chain,
          a.signature_chain_id(),
          multi_sig_action_hash,
          nonce,
        ))
      }
      _ => l1_action_signing_hash(self, network, nonce, vault_address, expires_after),
    }
  }

  #[inline]
  fn exchange_batch_len(&self) -> usize {
    self.batch_len()
  }
}

// ── Low-level EIP-712 primitives ──────────────────────────────────────────────────────────────

fn eip712_domain_separator(
  name: &str,
  version: &str,
  chain_id: u64,
  verifying_contract: Address,
) -> B256 {
  let type_hash = keccak256(
    b"EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)",
  );
  hash_eip712_words(&[
    type_hash,
    encode_str(name),
    encode_str(version),
    encode_u64(chain_id),
    encode_address(verifying_contract),
  ])
}

#[inline]
fn eip712_digest(domain_separator: B256, struct_hash: B256) -> B256 {
  let mut buf = [0u8; 66];
  buf[0] = 0x19;
  buf[1] = 0x01;
  buf[2..34].copy_from_slice(domain_separator.as_slice());
  buf[34..66].copy_from_slice(struct_hash.as_slice());
  keccak256(buf)
}

#[inline]
fn hash_eip712_words(words: &[B256]) -> B256 {
  let mut buf = Vec::with_capacity(words.len() * 32);
  for word in words {
    buf.extend_from_slice(word.as_slice());
  }
  keccak256(&buf)
}

#[inline]
fn encode_str(s: &str) -> B256 {
  keccak256(s.as_bytes())
}

#[inline]
fn encode_u64(value: u64) -> B256 {
  let mut word = [0u8; 32];
  word[24..32].copy_from_slice(&value.to_be_bytes());
  B256::from(word)
}

#[inline]
fn encode_bool(value: bool) -> B256 {
  let mut word = [0u8; 32];
  word[31] = u8::from(value);
  B256::from(word)
}

#[inline]
fn encode_address(addr: Address) -> B256 {
  let mut word = [0u8; 32];
  word[12..32].copy_from_slice(addr.as_slice());
  B256::from(word)
}

#[cfg(test)]
mod tests;
