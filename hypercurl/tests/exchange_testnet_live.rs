#![cfg(all(not(miri), feature = "ureq", feature = "reqwest", feature = "signing"))]

use std::{
  fs,
  io::Write as _,
  path::PathBuf,
  thread,
  time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use alloy_primitives::{Address, B128, Bytes, address, keccak256};
use hypercurl::{
  Decimal, Utf8Bytes,
  exchange::{
    AddressEncoding, AgentEnableDexAbstractionAction, AgentSendAssetAction,
    AgentSetAbstractionAction, ApproveAgentAction, ApproveBuilderFeeAction,
    AuthorizeAqav2RoleAction, BatchModifyAction, BorrowLendAction, BorrowLendOperation,
    CDeposit2Action, CDepositAction, CSignerAction, CValidatorAction, CWithdrawAction,
    CancelAction, CancelByCloidAction, CancelByCloidWire, CancelWire, ClaimRewardsAction,
    ConvertToMultiSigUserAction, CreateSubAccountAction, CreateVaultAction, EvmUserModifyAction,
    ExchangeAction, ExchangeResponse, ExchangeResponseData, FinalizeEvmContractAction,
    FinalizeEvmContractInput, GossipPriorityBidAction, Hip3LiquidatorTransferAction,
    HyperliquidChain, LinkStakingUserAction, MergeOutcome, ModifyAction, ModifyWire,
    MultiSigAction, MultiSigPayload, NoopAction, NullPayload, OrderAction, OrderStatus, OrderType,
    OrderWire, PerpDeployAction, RegisterReferrerAction, ReserveRequestWeightAction,
    ScheduleCancelAction, SendAssetAction, SendToEvmWithDataAction, SetDisplayNameAction,
    SetReferrerAction, Signature, SignatureChainId, SpotDeployAction, SpotDeployToken,
    SpotSendAction, SpotUserAction, StakingLinkDisableTradingUserAction, SubAccountModifyAction,
    SubAccountSpotTransferAction, SubAccountTransferAction, Tif, TokenDelegateAction,
    TopUpIsolatedOnlyMarginAction, TrailingStopAction, TrailingStopRetracement, TwapCancelAction,
    TwapOrderAction, TwapOrderStatus, TwapWire, UpdateIsolatedMarginAction, UpdateLeverageAction,
    UsdClassTransferAction, UsdSendAction, UserDexAbstractionAction, UserOutcomeAction,
    UserPortfolioMarginAction, UserSetAbstractionAction, ValidatorL1StreamAction,
    VaultDistributeAction, VaultModifyAction, VaultTransferAction, Withdraw3Action,
  },
  http::{
    AsyncClient, Client, ClientError, EncodedBody, ExchangeOp, Network, decode_exchange_response,
  },
  info::{FillDirection, OrderSide, OrderStatusKind, TimeRange, UserRole},
  proto::{NonceGenerator, http::RawExchangeOp},
  signing::{LocalSigner, Signer, multi_sig_l1_signing_hash},
};
use jiff::Timestamp;

const DUMMY_ADDR_A: Address = address!("0x0000000000000000000000000000000000000001");
const DUMMY_ADDR_B: Address = address!("0x0000000000000000000000000000000000000002");
const DUMMY_TOKEN: &str = "USDC:0x00000000000000000000000000000000";

/// Maximum permitted resting order expiry window (10 minutes in ms).
const MAX_RESTING_EXPIRY_MS: u64 = 10 * 60 * 1_000;
/// Maximum permitted balance loss per live test run in USDC.
const MAX_ALLOWED_SPEND_USDC: &str = "1.0";
/// Minimum account balance in USDC required to run pay-a-little actions.
const MIN_PAY_BALANCE_USDC: &str = "100.0";
/// Pacing delay between live `/exchange` refusal probes (120 ms ~= 500 weight/min < 50% of 1,200).
const EXCHANGE_PROBE_PACE_MS: u64 = 120;

fn now_ms() -> u64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .expect("system clock before UNIX_EPOCH")
    .as_millis() as u64
}

fn ephemeral_unfunded_signer() -> LocalSigner {
  let nanos = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .expect("system clock before UNIX_EPOCH")
    .as_nanos();
  let pid = std::process::id();
  let mut seed = Vec::with_capacity(48);
  seed.extend_from_slice(b"hypercurl-testnet-ephemeral-v1");
  seed.extend_from_slice(&nanos.to_be_bytes());
  seed.extend_from_slice(&pid.to_be_bytes());
  let key = keccak256(&seed);
  LocalSigner::from_bytes(key.as_ref()).expect("keccak256 digest is a valid secp256k1 scalar")
}

/// Replaces any `0x`-prefixed 40-hex-character Ethereum address in `msg` with `<addr>` so
/// account, agent, or vault addresses are never echoed into CI logs.
fn redact_addresses(msg: &str) -> String {
  let bytes = msg.as_bytes();
  let mut out = String::with_capacity(msg.len());
  let mut i = 0usize;
  while i < bytes.len() {
    if i + 42 <= bytes.len()
      && bytes[i] == b'0'
      && matches!(bytes[i + 1], b'x' | b'X')
      && bytes[i + 2..i + 42].iter().all(u8::is_ascii_hexdigit)
      && !bytes.get(i + 42).is_some_and(u8::is_ascii_hexdigit)
    {
      out.push_str("<addr>");
      i += 42;
      continue;
    }
    let ch = msg[i..].chars().next().expect("valid utf-8 boundary");
    out.push(ch);
    i += ch.len_utf8();
  }
  out
}

fn format_balance_summary(before: Decimal, after: Decimal) -> String {
  let spent = (before - after).normalize();
  format!(
    "balance_before={} USDC | balance_after={} USDC | spent={} USDC",
    before.normalize(),
    after.normalize(),
    spent
  )
}

/// Validates that a resting order obeys all zero-cost safety invariants:
/// post-only (`Tif::Alo`), far from `mid_px` (`<= 60%` for buy, `>= 140%` for sell),
/// notional `<= $25`, and explicit expiry `<= 10` minutes from `now`.
fn validate_resting_order_safety(
  order: &OrderWire,
  mid_px: Decimal,
  now: u64,
  expires_after: Option<u64>,
) -> Result<(), String> {
  if !matches!(order.order_type(), OrderType::Limit(l) if l.tif().is_alo()) {
    return Err(String::from("resting order must use post-only Tif::Alo"));
  }
  if order.limit_px() <= Decimal::ZERO || order.sz() <= Decimal::ZERO || mid_px <= Decimal::ZERO {
    return Err(String::from(
      "order price, size, and mid price must be positive",
    ));
  }
  let max_buy_px = mid_px
    .checked_mul("0.60".parse::<Decimal>().unwrap())
    .ok_or_else(|| String::from("mid_px overflow"))?;
  let min_sell_px = mid_px
    .checked_mul("1.40".parse::<Decimal>().unwrap())
    .ok_or_else(|| String::from("mid_px overflow"))?;
  if order.is_buy() && order.limit_px() > max_buy_px {
    return Err(format!(
      "buy resting price {} is too close to mid {}",
      order.limit_px(),
      mid_px
    ));
  }
  if !order.is_buy() && order.limit_px() < min_sell_px {
    return Err(format!(
      "sell resting price {} is too close to mid {}",
      order.limit_px(),
      mid_px
    ));
  }
  let notional = order
    .limit_px()
    .checked_mul(order.sz())
    .ok_or_else(|| String::from("notional overflow"))?;
  if notional > Decimal::from(25u32) {
    return Err(format!("resting order notional {notional} exceeds $25 cap"));
  }
  let Some(exp) = expires_after else {
    return Err(String::from(
      "resting order must specify expires_after <= 10 minutes",
    ));
  };
  if exp <= now || exp.saturating_sub(now) > MAX_RESTING_EXPIRY_MS {
    return Err(format!(
      "resting order expiry delta {} ms must be in (0, {MAX_RESTING_EXPIRY_MS}]",
      exp.saturating_sub(now)
    ));
  }
  Ok(())
}

fn should_allow_pay_a_little(balance_usdc: Decimal) -> bool {
  let floor: Decimal = MIN_PAY_BALANCE_USDC.parse().unwrap();
  balance_usdc >= floor
}

fn can_run_twap_safely(
  balance_usdc: Decimal,
  max_leverage: u8,
  twap_notional_usdc: Decimal,
) -> bool {
  if !should_allow_pay_a_little(balance_usdc) {
    return false;
  }
  if twap_notional_usdc <= Decimal::ZERO || twap_notional_usdc > Decimal::from(125u32) {
    return false;
  }
  let Some(buying_power) = balance_usdc.checked_mul(Decimal::from(u32::from(max_leverage))) else {
    return false;
  };
  let Some(required) = twap_notional_usdc.checked_mul(Decimal::from(2u32)) else {
    return false;
  };
  buying_power >= required
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct TrackedMarketState {
  asset_idx: u32,
  coin: String,
  is_cross: bool,
  leverage: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct ActiveTwapState {
  asset_idx: u32,
  twap_id: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct LiveRunState {
  balance_before_usdc: Option<String>,
  tracked_market: Option<TrackedMarketState>,
  active_twap: Option<ActiveTwapState>,
}

#[derive(Debug, Clone, Copy)]
struct PostRunSnapshot {
  balance_before: Decimal,
  balance_after: Decimal,
  open_positions: usize,
  open_orders: usize,
  active_twap_remaining: bool,
  expected_leverage: Option<(bool, u32)>,
  actual_leverage: Option<(bool, u32)>,
}

fn evaluate_post_run_invariants(snap: &PostRunSnapshot) -> Result<(), Vec<String>> {
  let mut errors = Vec::new();
  let spent = snap.balance_before - snap.balance_after;
  let max_spend: Decimal = MAX_ALLOWED_SPEND_USDC.parse().unwrap();
  if spent > max_spend {
    errors.push(format!(
      "account lost {} USDC (exceeds {MAX_ALLOWED_SPEND_USDC} USDC limit)",
      spent.normalize()
    ));
  }
  if snap.open_positions > 0 {
    errors.push(format!(
      "{} open perpetual position(s) remain after cleanup",
      snap.open_positions
    ));
  }
  if snap.open_orders > 0 {
    errors.push(format!(
      "{} open order(s) remain after cleanup",
      snap.open_orders
    ));
  }
  if snap.active_twap_remaining {
    errors.push(String::from("active TWAP was not cancelled during cleanup"));
  }
  if let (Some(expected), Some(actual)) = (snap.expected_leverage, snap.actual_leverage)
    && expected != actual
  {
    errors.push(format!(
      "tracked market leverage drifted: expected (is_cross={}, lev={}), got (is_cross={}, lev={})",
      expected.0, expected.1, actual.0, actual.1
    ));
  }
  if errors.is_empty() {
    Ok(())
  } else {
    Err(errors)
  }
}

fn state_file_path() -> PathBuf {
  std::env::var_os("HYPERCURL_STATE_FILE")
    .map(PathBuf::from)
    .unwrap_or_else(|| std::env::temp_dir().join("hypercurl-live-state.json"))
}

fn load_run_state() -> LiveRunState {
  let path = state_file_path();
  match fs::read_to_string(&path) {
    Ok(contents) => serde_json::from_str(&contents).unwrap_or_default(),
    Err(_) => LiveRunState::default(),
  }
}

fn save_run_state(state: &LiveRunState) {
  let path = state_file_path();
  if let Some(parent) = path.parent() {
    let _ = fs::create_dir_all(parent);
  }
  let encoded = serde_json::to_string_pretty(state).expect("serialize LiveRunState");
  fs::write(&path, encoded).expect("write LiveRunState");
}

fn append_github_output(key: &str, value: &str) {
  let Some(path) = std::env::var_os("GITHUB_OUTPUT") else {
    return;
  };
  let mut file = fs::OpenOptions::new()
    .create(true)
    .append(true)
    .open(path)
    .expect("open GITHUB_OUTPUT");
  writeln!(file, "{key}={value}").expect("write GITHUB_OUTPUT");
}

/// Builds all 28 ephemeral-only refused `ExchangeAction` probes (18 user-signed EIP-712 master-only
/// actions + 10 irreversible / high-cost / one-way L1 actions).
///
/// MUST ONLY ever be called with an ephemeral unfunded `LocalSigner` in Tier 1 — never with the
/// CI testnet API wallet (enforced offline by `tests/live_coverage_guard.rs`).
fn build_ephemeral_only_refused_actions(
  signer: &LocalSigner,
  nonces: &mut NonceGenerator,
) -> Vec<(ExchangeAction, u64)> {
  let mut actions: Vec<(ExchangeAction, u64)> = Vec::with_capacity(28);
  let mut next_nonce = || nonces.next(now_ms());

  // ── 18 User-Signed EIP-712 master-only actions ──
  let n = next_nonce();
  actions.push((
    ExchangeAction::UsdSend(UsdSendAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      DUMMY_ADDR_A,
      Decimal::ONE,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::SpotSend(SpotSendAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      DUMMY_ADDR_A,
      DUMMY_TOKEN,
      Decimal::ONE,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::Withdraw3(Withdraw3Action::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      DUMMY_ADDR_A,
      Decimal::from(2u32),
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::UsdClassTransfer(UsdClassTransferAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      "1",
      true,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::SendAsset(SendAssetAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      DUMMY_ADDR_A,
      "",
      "spot",
      DUMMY_TOKEN,
      Decimal::ONE,
      "",
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::SendToEvmWithData(SendToEvmWithDataAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      DUMMY_TOKEN,
      Decimal::ONE,
      "spot",
      "0x0000000000000000000000000000000000000001",
      AddressEncoding::Hex,
      998,
      21_000,
      Bytes::new(),
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::ApproveAgent(ApproveAgentAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      DUMMY_ADDR_A,
      None,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::ApproveBuilderFee(ApproveBuilderFeeAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      DUMMY_ADDR_B,
      "0.01%",
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::CDeposit(CDepositAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      1,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::CWithdraw(CWithdrawAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      1,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::TokenDelegate(TokenDelegateAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      DUMMY_ADDR_A,
      1,
      false,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::ConvertToMultiSigUser(ConvertToMultiSigUserAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      r#"{"authorizedUsers":["0x0000000000000000000000000000000000000001"],"threshold":1}"#,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::UserDexAbstraction(UserDexAbstractionAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      signer.address(),
      false,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::UserSetAbstraction(UserSetAbstractionAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      signer.address(),
      "disabled",
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::UserPortfolioMargin(UserPortfolioMarginAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      signer.address(),
      false,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::LinkStakingUser(LinkStakingUserAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      DUMMY_ADDR_A,
      false,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::StakingLinkDisableTradingUser(StakingLinkDisableTradingUserAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      DUMMY_ADDR_A,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  let inner_action = ExchangeAction::Noop(NoopAction);
  let inner_digest = multi_sig_l1_signing_hash(
    DUMMY_ADDR_A,
    signer.address(),
    &inner_action,
    Network::Testnet,
    n,
    None,
    None,
  )
  .expect("multi_sig_l1_signing_hash");
  let inner_sig = signer
    .sign_digest(inner_digest)
    .expect("sign_digest for multiSig inner");
  actions.push((
    ExchangeAction::MultiSig(Box::new(MultiSigAction::new(
      SignatureChainId::ARBITRUM_SEPOLIA,
      vec![inner_sig],
      MultiSigPayload::new(DUMMY_ADDR_A, signer.address(), inner_action),
    ))),
    n,
  ));

  // ── 10 Irreversible / >1 USDC / one-way / gas-bidding L1 actions ──
  let n = next_nonce();
  actions.push((
    ExchangeAction::AgentEnableDexAbstraction(AgentEnableDexAbstractionAction),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::AgentSetAbstraction(AgentSetAbstractionAction::new("u")),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::AgentSendAsset(AgentSendAssetAction::new(
      DUMMY_ADDR_A,
      "",
      "spot",
      DUMMY_TOKEN,
      Decimal::ONE,
      "",
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((ExchangeAction::CDeposit2(CDeposit2Action::new(1)), n));

  let n = next_nonce();
  actions.push((ExchangeAction::ClaimRewards(ClaimRewardsAction), n));

  let n = next_nonce();
  actions.push((
    ExchangeAction::CreateSubAccount(CreateSubAccountAction::new("ci-refuse-ephemeral")),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::CreateVault(CreateVaultAction::new(
      "ci-refuse-vault",
      "ephemeral refusal probe",
      100_000_000,
      n,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::GossipPriorityBid(GossipPriorityBidAction::new(999_999, "192.0.2.1", 1)),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::RegisterReferrer(RegisterReferrerAction::new("CIREFUSE9999")),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::SetReferrer(SetReferrerAction::new("NONEXISTENT_CI_REF_9999")),
    n,
  ));

  actions
}

/// Builds all 18 benign nonexistent-target / non-validator / non-deployer / flat-market L1
/// `ExchangeAction` probes. Every target is nonexistent, withdraw-only (`is_deposit = false`),
/// or `reduce_only = true` so the exchange always refuses without altering state.
fn build_benign_l1_refused_actions(nonces: &mut NonceGenerator) -> Vec<(ExchangeAction, u64)> {
  let mut actions: Vec<(ExchangeAction, u64)> = Vec::with_capacity(18);
  let mut next_nonce = || nonces.next(now_ms());

  let n = next_nonce();
  actions.push((
    ExchangeAction::AuthorizeAqav2Role(AuthorizeAqav2RoleAction::new(999_999, "technical")),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::BorrowLend(BorrowLendAction::new(
      BorrowLendOperation::Withdraw,
      999_999,
      Some(Decimal::ONE),
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::CSignerAction(CSignerAction::unjail_self()),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::CValidatorAction(CValidatorAction::Unregister(NullPayload)),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::FinalizeEvmContract(FinalizeEvmContractAction::new(
      999_999,
      FinalizeEvmContractInput::FirstStorageSlot,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::Hip3LiquidatorTransfer(Hip3LiquidatorTransferAction::new(
      "nonexistent_ci_dex",
      1,
      false,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::PerpDeploy(PerpDeployAction::DisableDex(Utf8Bytes::copy_from_str(
      "nonexistent_ci_dex",
    ))),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::SpotDeploy(SpotDeployAction::DisableQuoteToken(SpotDeployToken::new(
      999_999,
    ))),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::SubAccountModify(SubAccountModifyAction::new(DUMMY_ADDR_A, "ci-refuse")),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::SubAccountSpotTransfer(SubAccountSpotTransferAction::new(
      DUMMY_ADDR_A,
      false,
      DUMMY_TOKEN,
      Decimal::ONE,
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::SubAccountTransfer(SubAccountTransferAction::new(DUMMY_ADDR_A, false, 1)),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::TopUpIsolatedOnlyMargin(TopUpIsolatedOnlyMarginAction::new(
      999_999,
      Decimal::from(5u32),
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::TrailingStop(TrailingStopAction::new(
      999_999,
      true,
      Decimal::ONE,
      true,
      TrailingStopRetracement::Pct(Utf8Bytes::copy_from_str("1%")),
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::UserOutcome(UserOutcomeAction::MergeOutcome(MergeOutcome::new(
      999_999_999,
      None,
    ))),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::ValidatorL1Stream(ValidatorL1StreamAction::new(
      "0.01".parse::<Decimal>().unwrap(),
    )),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::VaultDistribute(VaultDistributeAction::new(DUMMY_ADDR_A, 1)),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::VaultModify(VaultModifyAction::new(DUMMY_ADDR_A, Some(false), None)),
    n,
  ));

  let n = next_nonce();
  actions.push((
    ExchangeAction::VaultTransfer(VaultTransferAction::new(DUMMY_ADDR_A, false, 1)),
    n,
  ));

  actions
}

/// Tier 1 (Zero-Secret): Safe on all PRs and forks.
///
/// Generates an ephemeral unfunded secp256k1 key and verifies exact server-side address recovery
/// for both L1 actions (`Order`, `Cancel`, `ExchangeOp`, `RawExchangeOp`) and User-Signed actions
/// (`UsdSend`, `ApproveBuilderFee`) across both sync [`Client`] and async [`AsyncClient`].
#[tokio::test]
#[ignore = "requires live Hyperliquid testnet network access"]
async fn tier1_zero_secret_l1_and_user_signed_server_recovery() {
  let signer = ephemeral_unfunded_signer();
  let expected_addr = format!("{:#x}", signer.address());
  let mut nonces = NonceGenerator::new();

  // 1. Sync Client: L1 `order` (canonical MsgPack + Phantom-Agent EIP-712).
  let sync_exchange = Client::testnet_exchange();
  let order = OrderWire::new(
    0,
    true,
    "10000".parse::<Decimal>().unwrap(),
    "0.001".parse::<Decimal>().unwrap(),
    false,
    OrderType::limit(Tif::Gtc),
  );
  let order_resp = sync_exchange
    .place_orders(
      &signer,
      OrderAction::new(vec![order]),
      nonces.next(now_ms()),
      None,
      None,
    )
    .expect("testnet HTTP request for L1 order failed")
    .into_data()
    .into_inner();
  let order_err = order_resp
    .try_unwrap_err()
    .expect("ephemeral unfunded key must be rejected by testnet");
  assert!(
    order_err.to_ascii_lowercase().contains(&expected_addr),
    "L1 order rejection did not recover expected ephemeral address: `{}`",
    redact_addresses(&order_err)
  );

  // 2. Sync Client: explicit `ExchangeOp::for_action` on L1 `cancel`.
  let cancel_signed = signer
    .sign_action(
      ExchangeAction::Cancel(CancelAction::new(vec![CancelWire::new(0, 1)])),
      Network::Testnet,
      nonces.next(now_ms()),
      None,
      None,
    )
    .expect("sign L1 cancel");
  let cancel_resp: ExchangeResponse = sync_exchange
    .execute_op(ExchangeOp::for_action(cancel_signed))
    .expect("testnet HTTP request for ExchangeOp(cancel) failed")
    .into_data()
    .into_inner();
  let cancel_err = cancel_resp
    .try_unwrap_err()
    .expect("ephemeral unfunded key must be rejected by testnet");
  assert!(
    cancel_err.to_ascii_lowercase().contains(&expected_addr),
    "ExchangeOp(cancel) rejection did not recover expected ephemeral address: `{}`",
    redact_addresses(&cancel_err)
  );

  // 3. Sync Client: explicit `RawExchangeOp` on pre-encoded signed L1 `cancel`.
  let raw_signed = signer
    .sign_action(
      ExchangeAction::Cancel(CancelAction::new(vec![CancelWire::new(0, 2)])),
      Network::Testnet,
      nonces.next(now_ms()),
      None,
      None,
    )
    .expect("sign raw L1 cancel");
  let raw_body = serde_json::to_vec(&raw_signed).expect("serialize raw signed cancel");
  let raw_bytes = sync_exchange
    .execute_op(RawExchangeOp::new(EncodedBody::from_vec(raw_body)))
    .expect("testnet HTTP request for RawExchangeOp(cancel) failed")
    .into_data()
    .into_inner();
  let raw_resp: ExchangeResponse =
    decode_exchange_response(200, &raw_bytes).expect("decode RawExchangeOp response");
  let raw_err = raw_resp
    .try_unwrap_err()
    .expect("ephemeral unfunded key must be rejected via RawExchangeOp");
  assert!(
    raw_err.to_ascii_lowercase().contains(&expected_addr),
    "RawExchangeOp(cancel) rejection did not recover expected ephemeral address: `{}`",
    redact_addresses(&raw_err)
  );

  // 4. Async Client: User-Signed `usdSend` (`HyperliquidSignTransaction` EIP-712).
  let async_exchange = AsyncClient::testnet_exchange();
  let usd_send = UsdSendAction::new(
    HyperliquidChain::Testnet,
    SignatureChainId::ARBITRUM_SEPOLIA,
    DUMMY_ADDR_A,
    Decimal::ONE,
    nonces.next(now_ms()),
  );
  let usd_resp = async_exchange
    .usd_send(&signer, usd_send)
    .await
    .expect("testnet HTTP request for usdSend failed")
    .into_data()
    .into_inner();
  let usd_err = usd_resp
    .try_unwrap_err()
    .expect("ephemeral unfunded key must be rejected for usdSend");
  assert!(
    usd_err.to_ascii_lowercase().contains(&expected_addr),
    "usdSend rejection did not recover expected ephemeral address: `{}`",
    redact_addresses(&usd_err)
  );

  // 5. Async Client: User-Signed `approveBuilderFee`.
  let approve = ApproveBuilderFeeAction::new(
    HyperliquidChain::Testnet,
    SignatureChainId::ARBITRUM_SEPOLIA,
    DUMMY_ADDR_B,
    "0.01%",
    nonces.next(now_ms()),
  );
  let approve_resp = async_exchange
    .approve_builder_fee(&signer, approve)
    .await
    .expect("testnet HTTP request for approveBuilderFee failed")
    .into_data()
    .into_inner();
  let approve_err = approve_resp
    .try_unwrap_err()
    .expect("ephemeral unfunded key must be rejected for approveBuilderFee");
  assert!(
    approve_err.to_ascii_lowercase().contains(&expected_addr),
    "approveBuilderFee rejection did not recover expected ephemeral address: `{}`",
    redact_addresses(&approve_err)
  );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExpectedTier1Refusal {
  /// Exact `ExchangeResponse::Err("Must deposit before performing actions. User: 0x<ephemeral>")`.
  MustDepositWithRecoveredAddr,
  /// Exact `ExchangeResponse::Err("User or API Wallet 0x<ephemeral> does not exist.")`.
  MissingWalletWithRecoveredAddr,
  /// Exact `ExchangeResponse::Err("Invalid multi-sig user")`.
  InvalidMultiSigUser,
  /// Retired legacy HIP-3 DEX abstraction action (`HTTP 422`: `Failed to deserialize the JSON body into the target type`).
  RetiredActionHttp422,
}

fn expected_tier1_refusal(action_type: &str) -> ExpectedTier1Refusal {
  match action_type {
    "usdSend"
    | "spotSend"
    | "withdraw3"
    | "usdClassTransfer"
    | "sendAsset"
    | "sendToEvmWithData"
    | "approveAgent"
    | "approveBuilderFee"
    | "cDeposit"
    | "cWithdraw"
    | "tokenDelegate"
    | "convertToMultiSigUser"
    | "userSetAbstraction"
    | "userPortfolioMargin"
    | "linkStakingUser"
    | "stakingLinkDisableTradingUser"
    | "authorizeAqav2Role"
    | "CSignerAction"
    | "CValidatorAction"
    | "finalizeEvmContract"
    | "hip3LiquidatorTransfer" => ExpectedTier1Refusal::MustDepositWithRecoveredAddr,
    "agentSetAbstraction"
    | "agentSendAsset"
    | "cDeposit2"
    | "claimRewards"
    | "createSubAccount"
    | "createVault"
    | "gossipPriorityBid"
    | "registerReferrer"
    | "setReferrer"
    | "borrowLend"
    | "perpDeploy"
    | "spotDeploy"
    | "subAccountModify"
    | "subAccountSpotTransfer"
    | "subAccountTransfer"
    | "topUpIsolatedOnlyMargin"
    | "trailingStop"
    | "userOutcome"
    | "validatorL1Stream"
    | "vaultDistribute"
    | "vaultModify"
    | "vaultTransfer" => ExpectedTier1Refusal::MissingWalletWithRecoveredAddr,
    "multiSig" => ExpectedTier1Refusal::InvalidMultiSigUser,
    "userDexAbstraction" | "agentEnableDexAbstraction" => {
      ExpectedTier1Refusal::RetiredActionHttp422
    }
    other => panic!("missing pinned Tier 1 refusal expectation for `{other}`"),
  }
}

fn is_removed_exchange_action_422(err: &ClientError) -> bool {
  let Some(failed) = err.as_decode() else {
    return false;
  };
  if failed.response().status_code() != 422 {
    return false;
  }
  matches!(
    failed.error().body_text().map(str::trim),
    Some("Failed to deserialize the JSON body into the target type")
  )
}

/// Tier 1 (Zero-Secret): Live Testnet refusal sweep across ALL 46 refused `ExchangeAction`
/// variants (28 ephemeral-only + 18 benign L1 actions) using an ephemeral unfunded key.
///
/// Pins every exact observed Hyperliquid Testnet refusal response:
/// - 21 actions: `Must deposit before performing actions. User: 0x<ephemeral>` (address recovered)
/// - 22 actions: `User or API Wallet 0x<ephemeral> does not exist.` (address recovered)
/// - 1 action (`multiSig`): `Invalid multi-sig user`
/// - 2 retired legacy DEX abstraction actions (`userDexAbstraction`, `agentEnableDexAbstraction`):
///   `HTTP 422` `Failed to deserialize the JSON body into the target type`
#[test]
#[ignore = "requires live Hyperliquid testnet network access"]
fn tier1_zero_secret_all_refused_actions() {
  let signer = ephemeral_unfunded_signer();
  let expected_addr = format!("{:#x}", signer.address());
  let expected_must_deposit =
    format!("must deposit before performing actions. user: {expected_addr}");
  let expected_missing_wallet = format!("user or api wallet {expected_addr} does not exist.");
  let mut nonces = NonceGenerator::new();
  let exchange = Client::testnet_exchange();

  let mut probes = build_ephemeral_only_refused_actions(&signer, &mut nonces);
  probes.extend(build_benign_l1_refused_actions(&mut nonces));
  assert_eq!(probes.len(), 46, "expected exactly 46 refused actions");

  let mut failures: Vec<String> = Vec::new();
  for (action, nonce) in probes {
    let tag = action.action_type();
    let expected = expected_tier1_refusal(tag);
    match exchange.execute_action(&signer, action, nonce, None, None) {
      Ok(resp) => match resp.into_data().into_inner() {
        ExchangeResponse::Err(err_msg) => {
          let redacted = redact_addresses(&err_msg);
          let lowered = err_msg.to_ascii_lowercase();
          match expected {
            ExpectedTier1Refusal::MustDepositWithRecoveredAddr => {
              if lowered == expected_must_deposit {
                eprintln!("tier1 refused [{tag}] pinned=must_deposit: {redacted}");
              } else {
                failures.push(format!(
                  "{tag}: expected must-deposit with recovered address, got `{redacted}`"
                ));
              }
            }
            ExpectedTier1Refusal::MissingWalletWithRecoveredAddr => {
              if lowered == expected_missing_wallet {
                eprintln!("tier1 refused [{tag}] pinned=missing_wallet: {redacted}");
              } else {
                failures.push(format!(
                  "{tag}: expected missing-wallet with recovered address, got `{redacted}`"
                ));
              }
            }
            ExpectedTier1Refusal::InvalidMultiSigUser => {
              if err_msg.as_str() == "Invalid multi-sig user" {
                eprintln!("tier1 refused [{tag}] pinned=invalid_multisig: {redacted}");
              } else {
                failures.push(format!(
                  "{tag}: expected `Invalid multi-sig user`, got `{redacted}`"
                ));
              }
            }
            ExpectedTier1Refusal::RetiredActionHttp422 => {
              failures.push(format!(
                "{tag}: expected retired HTTP 422, got ExchangeResponse::Err(`{redacted}`)"
              ));
            }
          }
        }
        ExchangeResponse::Ok(unexpected) => {
          failures.push(format!(
            "{tag}: UNEXPECTED Ok from ephemeral unfunded key: {unexpected:?}"
          ));
        }
      },
      Err(err) => {
        if expected == ExpectedTier1Refusal::RetiredActionHttp422
          && is_removed_exchange_action_422(&err)
        {
          eprintln!(
            "tier1 refused [{tag}] pinned=retired_422: HTTP 422 Failed to deserialize the JSON body into the target type"
          );
        } else {
          failures.push(format!(
            "{tag}: unexpected HTTP/decode error: {}",
            redact_addresses(&err.to_string())
          ));
        }
      }
    }
    thread::sleep(Duration::from_millis(EXCHANGE_PROBE_PACE_MS));
  }

  assert!(
    failures.is_empty(),
    "Tier 1 refusal probe failures ({}):\n  - {}",
    failures.len(),
    failures.join("\n  - ")
  );
}

fn find_multi_sig_inner_sig(
  signer: &LocalSigner,
  multi_sig_user: Address,
  start_nonce: u64,
  want_leading_zero_r: bool,
) -> (u64, Signature) {
  let inner_action = ExchangeAction::Noop(NoopAction);
  for offset in 0..1024u64 {
    let nonce = start_nonce.saturating_add(offset);
    let inner_digest = multi_sig_l1_signing_hash(
      multi_sig_user,
      signer.address(),
      &inner_action,
      Network::Testnet,
      nonce,
      None,
      None,
    )
    .expect("multi_sig_l1_signing_hash");
    let sig = signer
      .sign_digest(inner_digest)
      .expect("sign_digest for multiSig inner");
    let r_leading_zero = sig.r()[0] < 0x10;
    if r_leading_zero == want_leading_zero_r {
      return (nonce, sig);
    }
  }
  panic!(
    "failed to find multiSig inner signature with leading_zero_r={want_leading_zero_r} within 1024 nonces"
  );
}

/// Tier 1 (Zero-Secret): Verifies that Hyperliquid Testnet accepts the outer `multiSig` signature
/// hash identically whether the inner signature's `r` begins with a leading zero hex digit or not,
/// returning the exact refusal `Invalid multi-sig user` across ten consecutive rounds.
#[test]
#[ignore = "requires live Hyperliquid testnet network access"]
fn tier1_zero_secret_multi_sig_leading_zero_inner_signature() {
  let key = keccak256(b"hypercurl-testnet-multisig-leading-zero-v1");
  let signer =
    LocalSigner::from_bytes(key.as_ref()).expect("keccak256 digest is a valid secp256k1 scalar");
  let dummy_multi_sig_user = address!("0x0000000000000000000000000000000000000001");
  let exchange = Client::testnet_exchange();
  let mut cursor = now_ms();

  for round in 1..=10u32 {
    for want_leading_zero_r in [true, false] {
      let (nonce, inner_sig) =
        find_multi_sig_inner_sig(&signer, dummy_multi_sig_user, cursor, want_leading_zero_r);
      cursor = nonce.saturating_add(1);
      assert_eq!(inner_sig.r()[0] < 0x10, want_leading_zero_r);

      let action = ExchangeAction::MultiSig(Box::new(MultiSigAction::new(
        SignatureChainId::ARBITRUM_SEPOLIA,
        vec![inner_sig],
        MultiSigPayload::new(
          dummy_multi_sig_user,
          signer.address(),
          ExchangeAction::Noop(NoopAction),
        ),
      )));
      let resp = exchange
        .execute_action(&signer, action, nonce, None, None)
        .expect("testnet HTTP request for multiSig failed")
        .into_data()
        .into_inner();
      let err_msg = resp
        .try_unwrap_err()
        .expect("dummy multiSig user must be rejected by testnet");
      assert_eq!(
        err_msg.as_str(),
        "Invalid multi-sig user",
        "round {round}/10 (leading_zero_r={want_leading_zero_r}): expected `Invalid multi-sig user`, got `{err_msg}`"
      );
      eprintln!("multiSig round {round}/10 leading_zero_r={want_leading_zero_r}: `{err_msg}`");
      thread::sleep(Duration::from_millis(200));
    }
  }
}

struct OrderCleanupGuard<'a> {
  exchange: &'a Client<hypercurl::http::Exchange, &'static str>,
  signer: &'a LocalSigner,
  asset: u32,
  cloid: B128,
  vault: Option<Address>,
  armed: bool,
}

impl Drop for OrderCleanupGuard<'_> {
  fn drop(&mut self) {
    if !self.armed {
      return;
    }
    let _ = self.exchange.cancel_by_cloid(
      self.signer,
      vec![CancelByCloidWire::new(self.asset, self.cloid)],
      now_ms(),
      self.vault,
      None,
    );
  }
}

struct PositionCleanupGuard<'a> {
  info: &'a Client<hypercurl::http::Info, &'static str>,
  exchange: &'a Client<hypercurl::http::Exchange, &'static str>,
  signer: &'a LocalSigner,
  asset: u32,
  coin: String,
  sz_decimals: u32,
  filled_sz: Decimal,
  fallback_bid: Decimal,
  vault: Option<Address>,
  armed: bool,
}

impl Drop for PositionCleanupGuard<'_> {
  fn drop(&mut self) {
    if !self.armed || self.filled_sz <= Decimal::ZERO {
      return;
    }
    let bid = self
      .info
      .l2_book(&self.coin)
      .ok()
      .and_then(|resp| resp.into_data().into_inner())
      .and_then(|book| book.best_bid().map(|lvl| *lvl.px()))
      .unwrap_or(self.fallback_bid);
    let close_px = hyperliquid_perp_price(
      bid
        .checked_mul("0.95".parse().unwrap())
        .expect("close_px overflow"),
      self.sz_decimals,
      false,
    );
    let close_order = OrderWire::new(
      self.asset,
      false,
      close_px,
      self.filled_sz,
      true,
      OrderType::limit(Tif::Ioc),
    );
    let _ = self.exchange.place_orders(
      self.signer,
      OrderAction::new(vec![close_order]),
      now_ms().saturating_add(1_000),
      self.vault,
      None,
    );
  }
}

fn load_testnet_credentials() -> (LocalSigner, Option<Address>, Option<Address>) {
  let key = std::env::var("HYPERCURL_TESTNET_AGENT_KEY")
    .or_else(|_| std::env::var("HYPERCURL_PRIVATE_KEY"))
    .expect("set HYPERCURL_TESTNET_AGENT_KEY (testnet API wallet private key)");
  let explicit_account: Option<Address> = std::env::var("HYPERCURL_TESTNET_ACCOUNT")
    .ok()
    .filter(|s| !s.trim().is_empty())
    .map(|s| {
      s.trim()
        .parse()
        .expect("invalid HYPERCURL_TESTNET_ACCOUNT address")
    });
  let vault: Option<Address> = std::env::var("HYPERCURL_TESTNET_VAULT_ADDRESS")
    .ok()
    .filter(|s| !s.trim().is_empty())
    .map(|s| {
      s.trim()
        .parse()
        .expect("invalid HYPERCURL_TESTNET_VAULT_ADDRESS")
    });
  let signer = LocalSigner::from_hex_str(&key).expect("invalid testnet agent private key");
  (signer, explicit_account, vault)
}

/// Resolves the principal account address where orders, positions, and fills live without ever
/// printing any address into logs.
fn resolve_trading_account(
  info: &Client<hypercurl::http::Info, &'static str>,
  signer: &LocalSigner,
  explicit_account: Option<Address>,
  vault: Option<Address>,
) -> Address {
  if let Some(vault_addr) = vault {
    return vault_addr;
  }

  let signer_role = info
    .user_role(signer.address())
    .expect("userRole lookup for signer failed")
    .into_data()
    .into_inner();
  if let UserRole::Agent(agent) = signer_role {
    let principal = *agent.user();
    if let Some(configured) = explicit_account
      && configured != principal
    {
      eprintln!(
        "note: HYPERCURL_TESTNET_ACCOUNT differs from signer's principal account \
         (signer is an API wallet); querying principal account"
      );
    }
    return principal;
  }

  if let Some(configured) = explicit_account {
    let configured_role = info
      .user_role(configured)
      .expect("userRole lookup for configured account failed")
      .into_data()
      .into_inner();
    if let UserRole::Agent(agent) = configured_role {
      return *agent.user();
    }
    return configured;
  }

  signer.address()
}

fn poll_until<T>(
  timeout: Duration,
  interval: Duration,
  mut f: impl FnMut() -> Option<T>,
) -> Option<T> {
  let deadline = Instant::now() + timeout;
  loop {
    if let Some(val) = f() {
      return Some(val);
    }
    if Instant::now() >= deadline {
      return None;
    }
    thread::sleep(interval);
  }
}

fn decimal_round_u64(d: Decimal, round_up: bool) -> u64 {
  let s = d.normalize().to_string();
  let mut parts = s.split('.');
  let int_v: u64 = parts
    .next()
    .and_then(|p| p.parse().ok())
    .unwrap_or_else(|| panic!("expected non-negative decimal, got {s}"));
  let has_frac = parts
    .next()
    .is_some_and(|frac| frac.bytes().any(|b| b != b'0'));
  if round_up && has_frac {
    int_v.saturating_add(1)
  } else {
    int_v
  }
}

fn sum_decimals(iter: impl IntoIterator<Item = Decimal>) -> Decimal {
  iter.into_iter().fold(Decimal::ZERO, |acc, v| acc + v)
}

/// Rounds `raw` to a tick-valid Hyperliquid perp price: at most 4 significant figures (strictly
/// within Hyperliquid's 5-sig-fig limit) and at most `6 - sz_decimals` decimal places.
fn hyperliquid_perp_price(raw: Decimal, sz_decimals: u32, round_up: bool) -> Decimal {
  assert!(raw > Decimal::ZERO, "price must be positive: {raw}");
  let max_dp = 6u32.saturating_sub(sz_decimals);

  if raw >= Decimal::ONE {
    let int_u64 = decimal_round_u64(raw, false);
    let int_digits = int_u64.ilog10() + 1;
    if int_digits > 4 {
      let step = Decimal::from(10u64.pow(int_digits - 4));
      let scaled = raw.checked_div(step).expect("non-zero step");
      let rounded = Decimal::from(decimal_round_u64(scaled, round_up).max(1));
      return rounded
        .checked_mul(step)
        .expect("price overflow")
        .normalize();
    }
    let dp = (4 - int_digits).min(max_dp);
    let scale = Decimal::from(10u64.pow(dp));
    let scaled = raw.checked_mul(scale).expect("scale overflow");
    let rounded = Decimal::from(decimal_round_u64(scaled, round_up));
    return rounded
      .checked_div(scale)
      .expect("non-zero scale")
      .normalize();
  }

  let mut probe = raw;
  let mut shift = 0u32;
  while probe < Decimal::ONE && shift < 6 {
    probe = probe.checked_mul(Decimal::TEN).expect("probe overflow");
    shift += 1;
  }
  let sig_dp = shift.saturating_sub(1) + 4;
  let dp = sig_dp.min(max_dp);
  let scale = Decimal::from(10u64.pow(dp));
  let scaled = raw.checked_mul(scale).expect("scale overflow");
  let rounded = Decimal::from(decimal_round_u64(scaled, round_up).max(1));
  rounded
    .checked_div(scale)
    .expect("non-zero scale")
    .normalize()
}

/// Computes the smallest lot-aligned order size whose notional at `px` is at least `min_notional`.
fn min_notional_size(px: Decimal, sz_decimals: u32, min_notional: u64) -> Decimal {
  assert!(px > Decimal::ZERO, "price must be positive: {px}");
  let factor = Decimal::from(10u64.pow(sz_decimals.min(6)));
  let scaled = Decimal::from(min_notional)
    .checked_mul(factor)
    .expect("notional overflow")
    .checked_div(px)
    .expect("non-zero price");
  let steps = Decimal::from(decimal_round_u64(scaled, true).max(1));
  steps
    .checked_div(factor)
    .expect("non-zero factor")
    .normalize()
}

/// Computes a non-marketable integer buy price ~50% below `mid` (rounded to at most 2
/// significant digits so it always satisfies Hyperliquid's 5-sig-fig tick rule) and the smallest
/// size step whose notional is at least `$12` USDC (above Hyperliquid's $10 minimum order value).
fn safe_unfillable_order_params(mid: Decimal, sz_decimals: u32) -> (Decimal, Decimal) {
  let mid_str = mid.to_string();
  let int_part: u64 = mid_str
    .split('.')
    .next()
    .and_then(|s| s.parse().ok())
    .unwrap_or(20);
  let half = (int_part / 2).max(10);
  let safe_px_u64 = if half >= 1_000 {
    let digits = half.ilog10();
    let step = 10u64.pow(digits - 1);
    (half / step) * step
  } else {
    half
  };

  let safe_px = Decimal::from(safe_px_u64);
  let sz = min_notional_size(safe_px, sz_decimals, 12);
  (safe_px, sz)
}

fn select_preferred_perp(
  info: &Client<hypercurl::http::Info, &'static str>,
) -> (u32, String, u32, u8, Decimal) {
  let meta = info
    .meta()
    .expect("testnet meta failed")
    .into_data()
    .into_inner();
  let mids = info
    .all_mids_default()
    .expect("testnet allMids failed")
    .into_data()
    .into_inner();

  let preferred = ["SOL", "ETH", "BTC"];
  let mut ordered_indices: Vec<usize> = Vec::new();
  for sym in preferred {
    if let Some(idx) = meta.universe().iter().position(|a| a.name_ref() == sym) {
      ordered_indices.push(idx);
    }
  }
  for idx in 0..meta.universe().len() {
    if !ordered_indices.contains(&idx) {
      ordered_indices.push(idx);
    }
  }

  for idx in ordered_indices {
    let asset = &meta.universe()[idx];
    if asset.is_delisted() == Some(true) {
      continue;
    }
    let name = asset.name_ref();
    let Some(mid) = mids
      .iter()
      .find(|entry| entry.name().to_string() == name)
      .map(|entry| *entry.value())
    else {
      continue;
    };
    if mid > Decimal::from(20u32) {
      return (
        idx as u32,
        name.to_owned(),
        u32::from(asset.sz_decimals().value()),
        asset.max_leverage().value(),
        mid,
      );
    }
  }
  panic!("failed to locate an active testnet perp market with mid > 20");
}

struct PositionTarget<'a> {
  asset_idx: u32,
  coin: &'a str,
  sz_decimals: u32,
  szi: Decimal,
}

fn close_position_to_flat(
  info: &Client<hypercurl::http::Info, &'static str>,
  exchange: &Client<hypercurl::http::Exchange, &'static str>,
  signer: &LocalSigner,
  nonces: &mut NonceGenerator,
  vault: Option<Address>,
  target: PositionTarget<'_>,
) {
  if target.szi == Decimal::ZERO {
    return;
  }
  let is_long = target.szi > Decimal::ZERO;
  let close_is_buy = !is_long;
  let abs_sz = target.szi.abs();
  let ref_px = info
    .l2_book(target.coin)
    .ok()
    .and_then(|resp| resp.into_data().into_inner())
    .and_then(|book| {
      if close_is_buy {
        book.best_ask().map(|lvl| *lvl.px())
      } else {
        book.best_bid().map(|lvl| *lvl.px())
      }
    })
    .or_else(|| {
      info.all_mids_default().ok().and_then(|resp| {
        resp
          .into_data()
          .into_inner()
          .into_iter()
          .find(|e| e.name().to_string() == target.coin)
          .map(|e| *e.value())
      })
    })
    .unwrap_or_else(|| {
      panic!(
        "unable to determine reference price to close {}",
        target.coin
      )
    });
  let factor: Decimal = if close_is_buy {
    "1.05".parse().unwrap()
  } else {
    "0.95".parse().unwrap()
  };
  let close_px = hyperliquid_perp_price(
    ref_px.checked_mul(factor).expect("close_px overflow"),
    target.sz_decimals,
    close_is_buy,
  );
  let close_order = OrderWire::new(
    target.asset_idx,
    close_is_buy,
    close_px,
    abs_sz,
    true,
    OrderType::limit(Tif::Ioc),
  );
  let _ = exchange.execute_action(
    signer,
    ExchangeAction::Order(OrderAction::new(vec![close_order])),
    nonces.next(now_ms()),
    vault,
    Some(now_ms().saturating_add(60_000)),
  );
}

/// Pre-run and post-run (`if: always()`) cleanup for the dedicated Hyperliquid Testnet account.
///
/// Cancels every open order, cancels any active TWAP recorded in `HYPERCURL_STATE_FILE`, clears
/// `scheduleCancel`, closes every non-zero perpetual position via reduce-only IOC, and restores
/// tracked leverage and account preferences (`SetDisplayName("")`, `EvmUserModify(false)`,
/// `SpotUser(false)`).
#[test]
#[ignore = "requires funded Hyperliquid testnet account + API wallet secret in environment"]
fn tier2_testnet_cleanup() {
  let (signer, explicit_account, vault) = load_testnet_credentials();
  let mut nonces = NonceGenerator::new();
  let info = Client::testnet_info();
  let exchange = Client::testnet_exchange();
  let query_addr = resolve_trading_account(&info, &signer, explicit_account, vault);

  let mut state = load_run_state();

  // 1. Cancel any active TWAP recorded during the run.
  if let Some(twap) = state.active_twap.take() {
    let _ = exchange.execute_action(
      &signer,
      ExchangeAction::TwapCancel(TwapCancelAction::new(twap.asset_idx, twap.twap_id)),
      nonces.next(now_ms()),
      vault,
      None,
    );
    save_run_state(&state);
  }

  // 2. Clear any scheduled cancel dead-man's switch.
  let _ = exchange.execute_action(
    &signer,
    ExchangeAction::ScheduleCancel(ScheduleCancelAction::clear()),
    nonces.next(now_ms()),
    vault,
    None,
  );

  let meta = info
    .meta()
    .expect("cleanup meta failed")
    .into_data()
    .into_inner();

  // 3. Cancel all open orders (perp + spot).
  let open_orders = info
    .open_orders(query_addr)
    .expect("cleanup openOrders failed")
    .into_data()
    .into_inner();
  if !open_orders.is_empty() {
    let mut cancels = Vec::new();
    for ord in &open_orders {
      let coin_str = ord.coin().to_string();
      let asset_id = if let Some(idx) = meta
        .universe()
        .iter()
        .position(|a| a.name_ref() == coin_str)
      {
        Some(idx as u32)
      } else {
        coin_str
          .strip_prefix('@')
          .and_then(|s| s.parse::<u32>().ok())
          .map(|spot_idx| 10_000 + spot_idx)
      };
      if let Some(a) = asset_id {
        cancels.push(CancelWire::new(a, ord.oid().value()));
      }
    }
    if !cancels.is_empty() {
      let _ = exchange.execute_action(
        &signer,
        ExchangeAction::Cancel(CancelAction::new(cancels)),
        nonces.next(now_ms()),
        vault,
        None,
      );
    }
  }

  // 4. Close any open perpetual positions back to flat.
  let ch = info
    .clearinghouse_state(query_addr)
    .expect("cleanup clearinghouseState failed")
    .into_data()
    .into_inner();
  for ap in ch.asset_positions_ref() {
    let Some(pos) = ap.position() else {
      continue;
    };
    let szi = *pos.szi();
    if szi == Decimal::ZERO {
      continue;
    }
    if let Some((idx, asset)) = meta
      .universe()
      .iter()
      .enumerate()
      .find(|(_, a)| a.name_ref() == pos.coin_ref())
    {
      close_position_to_flat(
        &info,
        &exchange,
        &signer,
        &mut nonces,
        vault,
        PositionTarget {
          asset_idx: idx as u32,
          coin: pos.coin_ref(),
          sz_decimals: u32::from(asset.sz_decimals().value()),
          szi,
        },
      );
    }
  }

  // 5. Restore tracked market leverage and default reversible flags.
  if let Some(tracked) = &state.tracked_market {
    let _ = exchange.execute_action(
      &signer,
      ExchangeAction::UpdateLeverage(UpdateLeverageAction::new(
        tracked.asset_idx,
        tracked.is_cross,
        tracked.leverage,
      )),
      nonces.next(now_ms()),
      vault,
      None,
    );
  }
  let _ = exchange.execute_action(
    &signer,
    ExchangeAction::SetDisplayName(SetDisplayNameAction::new("")),
    nonces.next(now_ms()),
    vault,
    None,
  );
  let _ = exchange.execute_action(
    &signer,
    ExchangeAction::EvmUserModify(EvmUserModifyAction::new(false)),
    nonces.next(now_ms()),
    vault,
    None,
  );
  let _ = exchange.execute_action(
    &signer,
    ExchangeAction::SpotUser(SpotUserAction::new(false)),
    nonces.next(now_ms()),
    vault,
    None,
  );

  eprintln!("cleanup complete (cancelled open orders, cleared positions, restored defaults)");
}

/// Snapshots the pre-run USDC balance and tracked market leverage before Tier 2 tests run.
///
/// Prints only the redacted balance (`balance_before=<X> USDC`). Emits a GitHub Actions warning
/// and writes `allow_pay=false` to `GITHUB_OUTPUT` when balance is below `100.0 USDC`.
#[test]
#[ignore = "requires funded Hyperliquid testnet account + API wallet secret in environment"]
fn tier2_testnet_snapshot_before() {
  let (signer, explicit_account, vault) = load_testnet_credentials();
  let info = Client::testnet_info();
  let query_addr = resolve_trading_account(&info, &signer, explicit_account, vault);

  let ch = info
    .clearinghouse_state(query_addr)
    .expect("snapshot clearinghouseState failed")
    .into_data()
    .into_inner();
  let balance_before = *ch.margin_summary().account_value();

  let (asset_idx, coin, _sz_decimals, _max_lev, _mid) = select_preferred_perp(&info);
  let active = info
    .active_asset_data(query_addr, &coin)
    .expect("snapshot activeAssetData failed")
    .into_data()
    .into_inner();
  let orig_is_cross = active.leverage().is_cross();
  let orig_lev = active.leverage().value().unwrap().value();

  let state = LiveRunState {
    balance_before_usdc: Some(balance_before.normalize().to_string()),
    tracked_market: Some(TrackedMarketState {
      asset_idx,
      coin: coin.clone(),
      is_cross: orig_is_cross,
      leverage: orig_lev,
    }),
    active_twap: None,
  };
  save_run_state(&state);

  let allow_pay = should_allow_pay_a_little(balance_before);
  append_github_output("allow_pay", if allow_pay { "true" } else { "false" });
  eprintln!(
    "balance_before={} USDC | tracked_market={} (is_cross={}, leverage={}) | allow_pay={allow_pay}",
    balance_before.normalize(),
    coin,
    orig_is_cross,
    orig_lev
  );
  if !allow_pay {
    eprintln!(
      "::warning::Testnet account balance ({} USDC) is below {MIN_PAY_BALANCE_USDC} USDC; \
       skipping pay-a-little tests until topped up.",
      balance_before.normalize()
    );
  }
}

/// Post-run verification (`if: always()`): verifies balance loss <= 1.0 USDC, zero open positions,
/// zero open orders, no active TWAP, and tracked market leverage restored.
#[test]
#[ignore = "requires funded Hyperliquid testnet account + API wallet secret in environment"]
fn tier2_testnet_verify_after() {
  let (signer, explicit_account, vault) = load_testnet_credentials();
  let info = Client::testnet_info();
  let query_addr = resolve_trading_account(&info, &signer, explicit_account, vault);

  let state = load_run_state();
  let balance_before: Decimal = state
    .balance_before_usdc
    .as_deref()
    .expect("missing pre-run balance snapshot in HYPERCURL_STATE_FILE")
    .parse()
    .expect("invalid pre-run balance decimal");

  // Brief settle poll so just-cancelled orders / just-closed positions reflect in /info.
  let _ = poll_until(Duration::from_secs(5), Duration::from_millis(300), || {
    let ch = info
      .clearinghouse_state(query_addr)
      .ok()?
      .into_data()
      .into_inner();
    let orders = info.open_orders(query_addr).ok()?.into_data().into_inner();
    let pos_count = ch
      .asset_positions_ref()
      .iter()
      .filter_map(|ap| ap.position())
      .filter(|pos| *pos.szi() != Decimal::ZERO)
      .count();
    (pos_count == 0 && orders.is_empty()).then_some(())
  });

  let ch = info
    .clearinghouse_state(query_addr)
    .expect("verify clearinghouseState failed")
    .into_data()
    .into_inner();
  let balance_after = *ch.margin_summary().account_value();
  let open_positions = ch
    .asset_positions_ref()
    .iter()
    .filter_map(|ap| ap.position())
    .filter(|pos| *pos.szi() != Decimal::ZERO)
    .count();
  let open_orders = info
    .open_orders(query_addr)
    .expect("verify openOrders failed")
    .into_data()
    .into_inner()
    .len();

  let (expected_leverage, actual_leverage) = if let Some(tracked) = &state.tracked_market {
    let active = info
      .active_asset_data(query_addr, &tracked.coin)
      .expect("verify activeAssetData failed")
      .into_data()
      .into_inner();
    (
      Some((tracked.is_cross, tracked.leverage)),
      Some((
        active.leverage().is_cross(),
        active.leverage().value().unwrap().value(),
      )),
    )
  } else {
    (None, None)
  };

  eprintln!("{}", format_balance_summary(balance_before, balance_after));
  eprintln!(
    "post-run check: open_positions={open_positions} open_orders={open_orders} \
     active_twap_remaining={}",
    state.active_twap.is_some()
  );

  let snap = PostRunSnapshot {
    balance_before,
    balance_after,
    open_positions,
    open_orders,
    active_twap_remaining: state.active_twap.is_some(),
    expected_leverage,
    actual_leverage,
  };
  if let Err(violations) = evaluate_post_run_invariants(&snap) {
    panic!(
      "post-run safety invariants failed:\n  - {}",
      violations.join("\n  - ")
    );
  }
}

/// Tier 2 (Do-and-Undo + 18 Benign L1 Refusals): Runs inside the protected `testnet-exchange`
/// environment with the dedicated Testnet API wallet.
///
/// Exercises:
/// - `ExchangeOp` + `RawExchangeOp` + sync & async `Noop`
/// - `UpdateLeverage` (snapshot -> toggle -> verify -> restore)
/// - Post-only far-from-mid `Alo` order (`expires_after <= 60s`) -> `Modify` -> `BatchModify`
///   -> `Cancel` (by numeric `oid`), plus resting #2 -> `CancelByCloid`
/// - `ScheduleCancel` (set + clear, or documented $1M volume gate)
/// - `SetDisplayName` (`"ci-live-check"` -> `""`), `EvmUserModify` (`true` -> `false`),
///   `SpotUser` (`true` -> `false`)
/// - All 18 benign nonexistent-target L1 refusals (`build_benign_l1_refused_actions`), asserting
///   every one is refused and re-querying `openOrders` + `clearinghouseState` to prove zero side
///   effects.
#[tokio::test]
#[ignore = "requires funded Hyperliquid testnet account + API wallet secret in environment"]
async fn tier2_testnet_agent_do_and_undo_and_refused() {
  let (signer, explicit_account, vault) = load_testnet_credentials();
  let mut nonces = NonceGenerator::new();

  let info = Client::testnet_info();
  let exchange = Client::testnet_exchange();
  let async_exchange = AsyncClient::testnet_exchange();
  let query_addr = resolve_trading_account(&info, &signer, explicit_account, vault);

  // 1. Sync `ExchangeOp::for_action(Noop)`, `RawExchangeOp(Noop)`, and async `Noop`.
  let noop_signed = signer
    .sign_action(
      ExchangeAction::Noop(NoopAction),
      Network::Testnet,
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("sign ExchangeOp(noop)");
  let noop_resp: ExchangeResponse = exchange
    .execute_op(ExchangeOp::for_action(noop_signed))
    .expect("ExchangeOp(noop) HTTP failed")
    .into_data()
    .into_inner();
  assert_eq!(
    noop_resp.unwrap_ok(),
    ExchangeResponseData::Default,
    "ExchangeOp(noop) must succeed"
  );

  let raw_noop_signed = signer
    .sign_action(
      ExchangeAction::Noop(NoopAction),
      Network::Testnet,
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("sign RawExchangeOp(noop)");
  let raw_noop_bytes = exchange
    .execute_op(RawExchangeOp::new(EncodedBody::from_vec(
      serde_json::to_vec(&raw_noop_signed).expect("serialize raw noop"),
    )))
    .expect("RawExchangeOp(noop) HTTP failed")
    .into_data()
    .into_inner();
  let raw_noop_decoded: ExchangeResponse =
    decode_exchange_response(200, &raw_noop_bytes).expect("decode RawExchangeOp(noop)");
  assert_eq!(
    raw_noop_decoded.unwrap_ok(),
    ExchangeResponseData::Default,
    "RawExchangeOp(noop) must succeed"
  );

  let async_noop = async_exchange
    .noop(&signer, nonces.next(now_ms()), vault, None)
    .await
    .expect("async noop HTTP failed")
    .into_data()
    .into_inner();
  assert_eq!(
    async_noop.unwrap_ok(),
    ExchangeResponseData::Default,
    "async noop must succeed"
  );

  // 2. Discover tracked perp market & snapshot original leverage.
  let (asset_idx, coin_name, sz_decimals, max_lev, mid_px) = select_preferred_perp(&info);
  let orig_active = info
    .active_asset_data(query_addr, &coin_name)
    .expect("activeAssetData failed")
    .into_data()
    .into_inner();
  let orig_is_cross = orig_active.leverage().is_cross();
  let orig_lev = orig_active.leverage().value().unwrap().value();

  // 3. `UpdateLeverage`: toggle to safe alternate cross leverage, verify, then restore.
  let max_lev_u32 = u32::from(max_lev).max(1);
  let target_lev = if orig_is_cross && orig_lev == 5 {
    3u32.min(max_lev_u32)
  } else {
    5u32.min(max_lev_u32)
  };
  let lev_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::UpdateLeverage(UpdateLeverageAction::new(asset_idx, true, target_lev)),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("updateLeverage HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    lev_resp.is_ok(),
    "updateLeverage failed on {coin_name}: {lev_resp:?}"
  );

  let restored_lev = exchange
    .execute_action(
      &signer,
      ExchangeAction::UpdateLeverage(UpdateLeverageAction::new(
        asset_idx,
        orig_is_cross,
        orig_lev,
      )),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("restore updateLeverage HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    restored_lev.is_ok(),
    "restore updateLeverage failed on {coin_name}: {restored_lev:?}"
  );

  // 4. Resting far-from-mid Post-Only (`Alo`) order #1 -> `Modify` -> `BatchModify` -> `Cancel` (by oid).
  let (safe_px, min_sz) = safe_unfillable_order_params(mid_px, sz_decimals);
  let cloid1_hash = keccak256([b"alo1".as_slice(), &now_ms().to_be_bytes()].concat());
  let cloid1 = B128::from_slice(&cloid1_hash[..16]);
  let order1 = OrderWire::new(
    asset_idx,
    true,
    safe_px,
    min_sz,
    false,
    OrderType::limit(Tif::Alo),
  )
  .with_cloid(cloid1);

  let now = now_ms();
  let expires1 = Some(now.saturating_add(60_000));
  validate_resting_order_safety(&order1, mid_px, now, expires1)
    .expect("resting order #1 violated safety guard");

  let mut cleanup1 = OrderCleanupGuard {
    exchange: &exchange,
    signer: &signer,
    asset: asset_idx,
    cloid: cloid1,
    vault,
    armed: true,
  };

  let place1_resp = exchange
    .place_orders(
      &signer,
      OrderAction::new(vec![order1]),
      nonces.next(now_ms()),
      vault,
      expires1,
    )
    .expect("place_orders #1 HTTP failed")
    .into_data()
    .into_inner();
  let order1_data = match place1_resp {
    ExchangeResponse::Ok(ExchangeResponseData::Order(data)) => data,
    other => panic!("expected resting order #1 response, got: {other:?}"),
  };
  let resting1 = match order1_data.statuses().first() {
    Some(OrderStatus::Resting(r)) => r,
    other => panic!("expected OrderStatus::Resting on {coin_name} @ {safe_px}, got: {other:?}"),
  };
  let oid1 = resting1.oid().value();
  assert_eq!(resting1.cloid(), Some(cloid1));

  // Confirm resting order appears in `/info` (`openOrders` and `orderStatus`).
  let found_open = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let open_orders = info
      .open_orders(query_addr)
      .expect("openOrders failed")
      .into_data()
      .into_inner();
    open_orders
      .iter()
      .any(|o| o.oid().value() == oid1)
      .then_some(())
  });
  assert!(
    found_open.is_some(),
    "placed order oid={oid1} not found in openOrders for trading account"
  );

  let status = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let resp = info
      .order_status(query_addr, cloid1)
      .expect("orderStatus by cloid failed")
      .into_data()
      .into_inner();
    resp.is_order().then_some(resp)
  })
  .unwrap_or_else(|| {
    panic!("expected OrderStatusResponse::Order for cloid {cloid1:#x} on trading account")
  });
  assert!(status.is_order());

  // 5. `Modify`: nudge resting order #1 lower (still Post-Only and far below mid).
  let lower_px1 = safe_px
    .checked_sub(Decimal::ONE)
    .filter(|px| *px >= Decimal::ONE)
    .unwrap_or(Decimal::ONE);
  let modified1 = OrderWire::new(
    asset_idx,
    true,
    lower_px1,
    min_sz,
    false,
    OrderType::limit(Tif::Alo),
  )
  .with_cloid(cloid1);
  let mod_now = now_ms();
  let mod_exp = Some(mod_now.saturating_add(60_000));
  validate_resting_order_safety(&modified1, mid_px, mod_now, mod_exp)
    .expect("modified order #1 violated safety guard");
  let modify_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::Modify(ModifyAction::new(oid1, modified1)),
      nonces.next(now_ms()),
      vault,
      mod_exp,
    )
    .expect("modify_order HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    modify_resp.is_ok(),
    "modify_order failed on oid={oid1}: {modify_resp:?}"
  );

  // Locate current live `oid` after single modify (Hyperliquid replaces the oid on modify).
  let oid_after_modify = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let open_orders = info
      .open_orders(query_addr)
      .expect("openOrders after modify failed")
      .into_data()
      .into_inner();
    open_orders
      .iter()
      .find(|o| o.cloid().copied() == Some(cloid1))
      .map(|o| o.oid().value())
  })
  .unwrap_or(oid1);

  // 6. `BatchModify`: nudge resting order #1 one more tick lower.
  let lower_px2 = lower_px1
    .checked_sub(Decimal::ONE)
    .filter(|px| *px >= Decimal::ONE)
    .unwrap_or(Decimal::ONE);
  let modified2 = OrderWire::new(
    asset_idx,
    true,
    lower_px2,
    min_sz,
    false,
    OrderType::limit(Tif::Alo),
  )
  .with_cloid(cloid1);
  let bmod_now = now_ms();
  let bmod_exp = Some(bmod_now.saturating_add(60_000));
  validate_resting_order_safety(&modified2, mid_px, bmod_now, bmod_exp)
    .expect("batchModified order #1 violated safety guard");
  let batch_mod_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::BatchModify(BatchModifyAction::new(vec![ModifyWire::new(
        oid_after_modify,
        modified2,
      )])),
      nonces.next(now_ms()),
      vault,
      bmod_exp,
    )
    .expect("batchModify HTTP failed")
    .into_data()
    .into_inner();
  let live_oid_for_cancel = match batch_mod_resp {
    ExchangeResponse::Ok(ExchangeResponseData::Order(data)) => match data.statuses().first() {
      Some(OrderStatus::Resting(r)) => r.oid().value(),
      other => panic!("expected OrderStatus::Resting from batchModify, got: {other:?}"),
    },
    ExchangeResponse::Ok(ExchangeResponseData::Default) => {
      poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
        let open_orders = info
          .open_orders(query_addr)
          .expect("openOrders after batchModify failed")
          .into_data()
          .into_inner();
        open_orders
          .iter()
          .find(|o| o.cloid().copied() == Some(cloid1))
          .map(|o| o.oid().value())
      })
      .unwrap_or(oid_after_modify)
    }
    other => panic!("batchModify failed: {other:?}"),
  };

  // 7. `Cancel` order #1 by numeric `oid` and disarm guard #1.
  let cancel_oid_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::Cancel(CancelAction::new(vec![CancelWire::new(
        asset_idx,
        live_oid_for_cancel,
      )])),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("cancel by oid HTTP failed")
    .into_data()
    .into_inner();
  let cancel_oid_data = match cancel_oid_resp {
    ExchangeResponse::Ok(ExchangeResponseData::Cancel(data)) => data,
    other => panic!("expected Cancel response for oid={live_oid_for_cancel}, got: {other:?}"),
  };
  assert!(
    cancel_oid_data
      .statuses()
      .first()
      .is_some_and(|s| s.is_success()),
    "cancel by oid failed: {cancel_oid_data:?}"
  );
  cleanup1.armed = false;

  // 8. Resting far-from-mid Post-Only (`Alo`) order #2 -> `CancelByCloid`.
  let cloid2_hash = keccak256([b"alo2".as_slice(), &now_ms().to_be_bytes()].concat());
  let cloid2 = B128::from_slice(&cloid2_hash[..16]);
  let order2 = OrderWire::new(
    asset_idx,
    true,
    safe_px,
    min_sz,
    false,
    OrderType::limit(Tif::Alo),
  )
  .with_cloid(cloid2);
  let now2 = now_ms();
  let exp2 = Some(now2.saturating_add(60_000));
  validate_resting_order_safety(&order2, mid_px, now2, exp2)
    .expect("resting order #2 violated safety guard");
  let mut cleanup2 = OrderCleanupGuard {
    exchange: &exchange,
    signer: &signer,
    asset: asset_idx,
    cloid: cloid2,
    vault,
    armed: true,
  };
  let place2_resp = exchange
    .place_orders(
      &signer,
      OrderAction::new(vec![order2]),
      nonces.next(now_ms()),
      vault,
      exp2,
    )
    .expect("place_orders #2 HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    matches!(
      place2_resp,
      ExchangeResponse::Ok(ExchangeResponseData::Order(ref d))
        if matches!(d.statuses().first(), Some(OrderStatus::Resting(_)))
    ),
    "expected resting order #2, got: {place2_resp:?}"
  );

  let cancel_cloid_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::CancelByCloid(CancelByCloidAction::new(vec![CancelByCloidWire::new(
        asset_idx, cloid2,
      )])),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("cancelByCloid HTTP failed")
    .into_data()
    .into_inner();
  let cancel_cloid_data = match cancel_cloid_resp {
    ExchangeResponse::Ok(ExchangeResponseData::Cancel(data)) => data,
    other => panic!("expected CancelByCloid response, got: {other:?}"),
  };
  assert!(
    cancel_cloid_data
      .statuses()
      .first()
      .is_some_and(|s| s.is_success()),
    "cancelByCloid failed: {cancel_cloid_data:?}"
  );
  cleanup2.armed = false;

  // 9. `ScheduleCancel`: set then immediately clear (or verify documented $1M volume gate).
  let sched_set = exchange
    .execute_action(
      &signer,
      ExchangeAction::ScheduleCancel(ScheduleCancelAction::at(now_ms().saturating_add(120_000))),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("scheduleCancel set failed")
    .into_data()
    .into_inner();
  match &sched_set {
    ExchangeResponse::Ok(_) => {
      let sched_clear = exchange
        .execute_action(
          &signer,
          ExchangeAction::ScheduleCancel(ScheduleCancelAction::clear()),
          nonces.next(now_ms()),
          vault,
          None,
        )
        .expect("scheduleCancel clear failed")
        .into_data()
        .into_inner();
      assert!(
        sched_clear.is_ok(),
        "scheduleCancel(None) failed: {sched_clear:?}"
      );
    }
    ExchangeResponse::Err(msg) if msg.contains("enough volume traded") => {
      eprintln!(
        "note: scheduleCancel wire/signature verified; gated by volume rule: {}",
        redact_addresses(msg)
      );
    }
    other => panic!("scheduleCancel(Some) failed unexpectedly: {other:?}"),
  }

  // 10. Reversible account preference toggles (`SetDisplayName`, `EvmUserModify`, `SpotUser`).
  //     When accepted, immediately undo back to default; if Hyperliquid restricts a toggle to
  //     master wallets (API wallet refusal), record the redacted server message.
  let set_name_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::SetDisplayName(SetDisplayNameAction::new("ci-live-check")),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("setDisplayName HTTP failed")
    .into_data()
    .into_inner();
  match set_name_resp {
    ExchangeResponse::Ok(_) => {
      let undo = exchange
        .execute_action(
          &signer,
          ExchangeAction::SetDisplayName(SetDisplayNameAction::new("")),
          nonces.next(now_ms()),
          vault,
          None,
        )
        .expect("undo setDisplayName HTTP failed")
        .into_data()
        .into_inner();
      assert!(undo.is_ok(), "undo setDisplayName failed: {undo:?}");
    }
    ExchangeResponse::Err(msg) => {
      eprintln!(
        "note: setDisplayName refused for API wallet: {}",
        redact_addresses(&msg)
      );
    }
  }

  let evm_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::EvmUserModify(EvmUserModifyAction::new(true)),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("evmUserModify HTTP failed")
    .into_data()
    .into_inner();
  match evm_resp {
    ExchangeResponse::Ok(_) => {
      let undo = exchange
        .execute_action(
          &signer,
          ExchangeAction::EvmUserModify(EvmUserModifyAction::new(false)),
          nonces.next(now_ms()),
          vault,
          None,
        )
        .expect("undo evmUserModify HTTP failed")
        .into_data()
        .into_inner();
      assert!(undo.is_ok(), "undo evmUserModify failed: {undo:?}");
    }
    ExchangeResponse::Err(msg) => {
      eprintln!(
        "note: evmUserModify refused for API wallet: {}",
        redact_addresses(&msg)
      );
    }
  }

  let spot_user_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::SpotUser(SpotUserAction::new(true)),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("spotUser HTTP failed")
    .into_data()
    .into_inner();
  match spot_user_resp {
    ExchangeResponse::Ok(_) => {
      let undo = exchange
        .execute_action(
          &signer,
          ExchangeAction::SpotUser(SpotUserAction::new(false)),
          nonces.next(now_ms()),
          vault,
          None,
        )
        .expect("undo spotUser HTTP failed")
        .into_data()
        .into_inner();
      assert!(undo.is_ok(), "undo spotUser failed: {undo:?}");
    }
    ExchangeResponse::Err(msg) => {
      eprintln!(
        "note: spotUser refused for API wallet: {}",
        redact_addresses(&msg)
      );
    }
  }

  // 11. All 18 benign nonexistent-target L1 refusals signed by the CI agent key.
  let benign_probes = build_benign_l1_refused_actions(&mut nonces);
  assert_eq!(benign_probes.len(), 18);
  let mut refusal_failures: Vec<String> = Vec::new();
  for (action, nonce) in benign_probes {
    let tag = action.action_type();
    match exchange.execute_action(&signer, action, nonce, vault, None) {
      Ok(resp) => match resp.into_data().into_inner() {
        ExchangeResponse::Err(msg) => {
          eprintln!("tier2 refused [{tag}]: {}", redact_addresses(&msg));
        }
        ExchangeResponse::Ok(ExchangeResponseData::Order(data))
          if matches!(data.statuses().first(), Some(OrderStatus::Error(_))) =>
        {
          if let Some(OrderStatus::Error(msg)) = data.statuses().first() {
            eprintln!("tier2 order-refused [{tag}]: {}", redact_addresses(msg));
          }
        }
        ExchangeResponse::Ok(unexpected) => {
          refusal_failures.push(format!(
            "{tag}: UNEXPECTED Ok from agent key: {unexpected:?}"
          ));
        }
      },
      Err(err) => {
        refusal_failures.push(format!(
          "{tag}: HTTP/decode error: {}",
          redact_addresses(&err.to_string())
        ));
      }
    }
    thread::sleep(Duration::from_millis(EXCHANGE_PROBE_PACE_MS));
  }
  assert!(
    refusal_failures.is_empty(),
    "Tier 2 benign refusal probe failures ({}):\n  - {}",
    refusal_failures.len(),
    refusal_failures.join("\n  - ")
  );

  // Confirm zero side effects on server state after all 18 refusals.
  let open_after_refusals = info
    .open_orders(query_addr)
    .expect("openOrders after refusals failed")
    .into_data()
    .into_inner();
  assert!(
    open_after_refusals.is_empty(),
    "expected zero open orders after do-and-undo + benign refusals, found {}",
    open_after_refusals.len()
  );
  let ch_after_refusals = info
    .clearinghouse_state(query_addr)
    .expect("clearinghouseState after refusals failed")
    .into_data()
    .into_inner();
  let open_pos_after = ch_after_refusals
    .asset_positions_ref()
    .iter()
    .filter_map(|ap| ap.position())
    .filter(|pos| *pos.szi() != Decimal::ZERO)
    .count();
  assert_eq!(
    open_pos_after, 0,
    "expected zero open positions after do-and-undo + benign refusals"
  );
}

struct LiquidPerpCandidate {
  asset_idx: u32,
  coin: String,
  sz_decimals: u32,
  max_leverage: u8,
  best_bid: Decimal,
  best_ask: Decimal,
  order_sz: Decimal,
  start_szi: Decimal,
}

fn select_liquid_testnet_perp(
  info: &Client<hypercurl::http::Info, &'static str>,
  query_addr: Address,
) -> LiquidPerpCandidate {
  let meta = info
    .meta()
    .expect("testnet meta failed")
    .into_data()
    .into_inner();
  let state = info
    .clearinghouse_state(query_addr)
    .expect("initial clearinghouseState failed")
    .into_data()
    .into_inner();

  let current_szi = |coin: &str| -> Decimal {
    state
      .asset_positions_ref()
      .iter()
      .filter_map(|ap| ap.position())
      .find(|pos| pos.coin_ref() == coin)
      .map(|pos| *pos.szi())
      .unwrap_or(Decimal::ZERO)
  };

  let preferred = ["SOL", "ETH", "BTC"];
  let mut ordered_indices: Vec<usize> = Vec::new();
  for sym in preferred {
    if let Some(idx) = meta.universe().iter().position(|a| a.name_ref() == sym) {
      ordered_indices.push(idx);
    }
  }
  for idx in 0..meta.universe().len() {
    if !ordered_indices.contains(&idx) {
      ordered_indices.push(idx);
    }
  }

  let max_spread_ratio: Decimal = "0.02".parse().unwrap(); // 2%
  let mut fallback: Option<LiquidPerpCandidate> = None;

  for idx in ordered_indices {
    let asset = &meta.universe()[idx];
    if asset.is_delisted() == Some(true) {
      continue;
    }
    let coin = asset.name_ref();
    let sz_decimals = u32::from(asset.sz_decimals().value());
    let max_leverage = asset.max_leverage().value();

    let Some(book) = info
      .l2_book(coin)
      .ok()
      .and_then(|resp| resp.into_data().into_inner())
    else {
      continue;
    };
    let (Some(best_bid_lvl), Some(best_ask_lvl)) = (book.best_bid(), book.best_ask()) else {
      continue;
    };
    let best_bid = *best_bid_lvl.px();
    let best_ask = *best_ask_lvl.px();
    if best_bid <= Decimal::ZERO || best_ask <= best_bid {
      continue;
    }
    let spread_ratio = (best_ask - best_bid)
      .checked_div(best_bid)
      .expect("non-zero best_bid");
    if spread_ratio > max_spread_ratio {
      continue;
    }

    let order_sz = min_notional_size(best_ask, sz_decimals, 12);
    let required_depth = order_sz
      .checked_mul(Decimal::from(2u32))
      .expect("depth overflow");
    let bid_depth = sum_decimals(book.bids().iter().take(5).map(|lvl| *lvl.sz()));
    let ask_depth = sum_decimals(book.asks().iter().take(5).map(|lvl| *lvl.sz()));
    if bid_depth < required_depth || ask_depth < required_depth {
      continue;
    }

    let start_szi = current_szi(coin);
    let candidate = LiquidPerpCandidate {
      asset_idx: idx as u32,
      coin: coin.to_owned(),
      sz_decimals,
      max_leverage,
      best_bid,
      best_ask,
      order_sz,
      start_szi,
    };
    if start_szi == Decimal::ZERO {
      return candidate;
    }
    if fallback.is_none() {
      fallback = Some(candidate);
    }
  }

  fallback.expect("failed to locate a liquid testnet perp with spread <= 2% and depth >= 2x size")
}

/// Tier 2 (Pay-a-Little): Exercises all 4 low-cost live actions on Hyperliquid Testnet when
/// account balance >= 100 USDC (total expected spend < $0.05 USDC, hard-capped at <= 1.0 USDC by
/// `tier2_testnet_verify_after`):
///
/// 1. `ReserveRequestWeight` (`weight = 1`, cost ~$0.0005).
/// 2. `Order` (`~$12` IOC open in isolated margin) -> `UpdateIsolatedMargin` (`+$0.10` / `-$0.10`)
///    -> immediate reduce-only IOC close flat + fill/orderStatus verification -> restore leverage.
/// 3. `TwapOrder` (`~$105` 5-minute TWAP) -> immediately persist `twap_id` to state file ->
///    immediately call `TwapCancel` -> close any executed first slice back to flat.
#[tokio::test]
#[ignore = "executes small bounded pay-a-little actions (~$0.05 total) on Hyperliquid Testnet"]
async fn tier2_testnet_agent_pay_a_little() {
  let (signer, explicit_account, vault) = load_testnet_credentials();
  let mut nonces = NonceGenerator::new();

  let info = Client::testnet_info();
  let exchange = Client::testnet_exchange();
  let async_exchange = AsyncClient::testnet_exchange();
  let query_addr = resolve_trading_account(&info, &signer, explicit_account, vault);

  let ch_start = info
    .clearinghouse_state(query_addr)
    .expect("clearinghouseState before pay-a-little failed")
    .into_data()
    .into_inner();
  let start_balance = *ch_start.margin_summary().account_value();
  assert!(
    should_allow_pay_a_little(start_balance),
    "pay-a-little requires >= {MIN_PAY_BALANCE_USDC} USDC, got {}",
    start_balance.normalize()
  );

  // 1. `ReserveRequestWeight` (weight = 1, costs $0.0005 USDC).
  let reserve_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::ReserveRequestWeight(ReserveRequestWeightAction::new(1, None)),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("reserveRequestWeight HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    reserve_resp.is_ok(),
    "reserveRequestWeight(1) failed: {reserve_resp:?}"
  );

  let market = select_liquid_testnet_perp(&info, query_addr);
  let was_flat = market.start_szi == Decimal::ZERO;

  // Snapshot original leverage on the chosen liquid market so we always restore it.
  let orig_active = info
    .active_asset_data(query_addr, &market.coin)
    .expect("activeAssetData failed")
    .into_data()
    .into_inner();
  let orig_is_cross = orig_active.leverage().is_cross();
  let orig_lev = orig_active.leverage().value().unwrap().value();

  // Switch to isolated 5x so `UpdateIsolatedMargin` can be exercised on the live position.
  let iso_lev = 5u32.min(u32::from(market.max_leverage).max(1));
  let lev_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::UpdateLeverage(UpdateLeverageAction::new(market.asset_idx, false, iso_lev)),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("updateLeverage(isolated) HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    lev_resp.is_ok(),
    "updateLeverage(isolated) failed on {}: {lev_resp:?}",
    market.coin
  );

  let query_start = Timestamp::from_millisecond(now_ms().saturating_sub(5_000) as i64)
    .expect("valid query_start timestamp");

  // 2. `Order`: Open minimum-notional (~$12) long via sync IOC buy.
  let open_px = hyperliquid_perp_price(
    market
      .best_ask
      .checked_mul("1.02".parse().unwrap())
      .expect("open_px overflow"),
    market.sz_decimals,
    true,
  );
  let open_cloid_hash = keccak256([b"open".as_slice(), &now_ms().to_be_bytes()].concat());
  let open_cloid = B128::from_slice(&open_cloid_hash[..16]);
  let open_order = OrderWire::new(
    market.asset_idx,
    true,
    open_px,
    market.order_sz,
    false,
    OrderType::limit(Tif::Ioc),
  )
  .with_cloid(open_cloid);

  let open_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::Order(OrderAction::new(vec![open_order])),
      nonces.next(now_ms()),
      vault,
      Some(now_ms().saturating_add(60_000)),
    )
    .expect("open IOC Order HTTP failed")
    .into_data()
    .into_inner();
  let open_statuses = match open_resp {
    ExchangeResponse::Ok(ExchangeResponseData::Order(data)) => data,
    other => panic!(
      "expected ExchangeResponseData::Order for IOC open on {} @ {open_px} (sz={}), got: {other:?}",
      market.coin, market.order_sz
    ),
  };
  let open_filled = match open_statuses.statuses().first() {
    Some(OrderStatus::Filled(filled)) => *filled,
    other => panic!(
      "expected OrderStatus::Filled for IOC open on {} @ {open_px} (sz={}), got: {other:?}",
      market.coin, market.order_sz
    ),
  };
  let filled_sz = open_filled.total_sz();
  assert!(
    filled_sz > Decimal::ZERO && filled_sz <= market.order_sz,
    "unexpected filled size {filled_sz} (requested {})",
    market.order_sz
  );
  assert!(
    open_filled.avg_px() > Decimal::ZERO,
    "expected positive avg_px, got {}",
    open_filled.avg_px()
  );
  assert_eq!(open_filled.cloid(), Some(open_cloid));

  let mut cleanup = PositionCleanupGuard {
    info: &info,
    exchange: &exchange,
    signer: &signer,
    asset: market.asset_idx,
    coin: market.coin.clone(),
    sz_decimals: market.sz_decimals,
    filled_sz,
    fallback_bid: market.best_bid,
    vault,
    armed: true,
  };

  // Verify live `clearinghouseState` reflects the new isolated position.
  let expected_szi_after_open = market.start_szi + filled_sz;
  let open_pos = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let ch = info
      .clearinghouse_state(query_addr)
      .expect("clearinghouseState after open failed")
      .into_data()
      .into_inner();
    ch.asset_positions_ref()
      .iter()
      .filter_map(|ap| ap.position())
      .find(|pos| pos.coin_ref() == market.coin)
      .filter(|pos| *pos.szi() == expected_szi_after_open)
      .cloned()
  })
  .unwrap_or_else(|| {
    panic!(
      "expected {} position szi={expected_szi_after_open} in clearinghouseState for trading account",
      market.coin
    )
  });
  assert!(open_pos.entry_px().is_some());
  assert!(*open_pos.position_value() > Decimal::ZERO);
  assert!(*open_pos.margin_used() > Decimal::ZERO);

  // 3. `UpdateIsolatedMargin`: add +$0.10 (100_000 micro-USD) then remove -$0.10.
  let add_margin_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::UpdateIsolatedMargin(UpdateIsolatedMarginAction::new(
        market.asset_idx,
        true,
        100_000,
      )),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("updateIsolatedMargin(+100_000) HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    add_margin_resp.is_ok(),
    "updateIsolatedMargin(+100_000) failed: {add_margin_resp:?}"
  );

  let sub_margin_resp = exchange
    .execute_action(
      &signer,
      ExchangeAction::UpdateIsolatedMargin(UpdateIsolatedMarginAction::new(
        market.asset_idx,
        true,
        -100_000,
      )),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("updateIsolatedMargin(-100_000) HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    sub_margin_resp.is_ok(),
    "updateIsolatedMargin(-100_000) failed: {sub_margin_resp:?}"
  );

  // Verify `orderStatus` and `userFillsByTime` for opening fill.
  let open_hist = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let resp = info
      .order_status(query_addr, open_cloid)
      .expect("orderStatus for open_cloid failed")
      .into_data()
      .into_inner();
    resp
      .into_order()
      .filter(|h| h.status() == &OrderStatusKind::Filled)
  })
  .unwrap_or_else(|| {
    panic!(
      "expected OrderStatusKind::Filled for open_cloid {open_cloid:#x} (oid={})",
      open_filled.oid()
    )
  });
  assert_eq!(open_hist.order().oid(), open_filled.oid());

  let open_fills = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let fills = info
      .user_fills_by_time(query_addr, TimeRange::since(query_start))
      .expect("userFillsByTime after open failed")
      .into_data()
      .into_inner();
    let matched: Vec<_> = fills
      .into_iter()
      .filter(|f| f.oid() == open_filled.oid())
      .collect();
    let total = sum_decimals(matched.iter().map(|f| *f.sz()));
    (total == filled_sz).then_some(matched)
  })
  .unwrap_or_else(|| {
    panic!(
      "open fill(s) summing to {filled_sz} for oid={} not found in userFillsByTime",
      open_filled.oid()
    )
  });
  for fill in &open_fills {
    assert_eq!(fill.coin().to_string(), market.coin);
    assert_eq!(fill.side(), &OrderSide::Bid);
    assert!(fill.crossed(), "IOC open fill should be crossed (taker)");
    assert_eq!(fill.cloid(), Some(&open_cloid));
    assert!(*fill.px() > Decimal::ZERO);
    assert!(*fill.fee() >= Decimal::ZERO);
    if was_flat {
      assert_eq!(fill.dir(), &FillDirection::OpenLong);
    }
  }

  // Immediately close the exact filled size via async `AsyncClient` (`reduce_only = true`, `Tif::Ioc`).
  let fresh_bid = info
    .l2_book(&market.coin)
    .ok()
    .and_then(|resp| resp.into_data().into_inner())
    .and_then(|book| book.best_bid().map(|lvl| *lvl.px()))
    .unwrap_or(market.best_bid);
  let close_px = hyperliquid_perp_price(
    fresh_bid
      .checked_mul("0.98".parse().unwrap())
      .expect("close_px overflow"),
    market.sz_decimals,
    false,
  );
  let close_cloid_hash = keccak256([b"close".as_slice(), &now_ms().to_be_bytes()].concat());
  let close_cloid = B128::from_slice(&close_cloid_hash[..16]);
  let close_order = OrderWire::new(
    market.asset_idx,
    false,
    close_px,
    filled_sz,
    true,
    OrderType::limit(Tif::Ioc),
  )
  .with_cloid(close_cloid);

  let close_resp = async_exchange
    .place_orders(
      &signer,
      OrderAction::new(vec![close_order]),
      nonces.next(now_ms()),
      vault,
      Some(now_ms().saturating_add(60_000)),
    )
    .await
    .expect("close IOC place_orders HTTP failed")
    .into_data()
    .into_inner();
  let close_statuses = match close_resp {
    ExchangeResponse::Ok(ExchangeResponseData::Order(data)) => data,
    other => panic!(
      "expected ExchangeResponseData::Order for IOC close on {} @ {close_px} (sz={filled_sz}), got: {other:?}",
      market.coin
    ),
  };
  let close_filled = match close_statuses.statuses().first() {
    Some(OrderStatus::Filled(filled)) => *filled,
    other => panic!(
      "expected OrderStatus::Filled for IOC close on {} @ {close_px} (sz={filled_sz}), got: {other:?}",
      market.coin
    ),
  };
  assert_eq!(close_filled.total_sz(), filled_sz);
  assert!(close_filled.avg_px() > Decimal::ZERO);
  assert_eq!(close_filled.cloid(), Some(close_cloid));
  cleanup.armed = false;

  let close_hist = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let resp = info
      .order_status(query_addr, close_cloid)
      .expect("orderStatus for close_cloid failed")
      .into_data()
      .into_inner();
    resp
      .into_order()
      .filter(|h| h.status() == &OrderStatusKind::Filled)
  })
  .unwrap_or_else(|| {
    panic!(
      "expected OrderStatusKind::Filled for close_cloid {close_cloid:#x} (oid={})",
      close_filled.oid()
    )
  });
  assert_eq!(close_hist.order().oid(), close_filled.oid());

  let close_fills = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let fills = info
      .user_fills_by_time(query_addr, TimeRange::since(query_start))
      .expect("userFillsByTime after close failed")
      .into_data()
      .into_inner();
    let matched: Vec<_> = fills
      .into_iter()
      .filter(|f| f.oid() == close_filled.oid())
      .collect();
    let total = sum_decimals(matched.iter().map(|f| *f.sz()));
    (total == filled_sz).then_some(matched)
  })
  .unwrap_or_else(|| {
    panic!(
      "close fill(s) summing to {filled_sz} for oid={} not found in userFillsByTime",
      close_filled.oid()
    )
  });
  for fill in &close_fills {
    assert_eq!(fill.coin().to_string(), market.coin);
    assert_eq!(fill.side(), &OrderSide::Ask);
    assert!(fill.crossed(), "IOC close fill should be crossed (taker)");
    assert_eq!(fill.cloid(), Some(&close_cloid));
    assert!(*fill.px() > Decimal::ZERO);
    assert!(*fill.fee() >= Decimal::ZERO);
    if was_flat {
      assert_eq!(fill.dir(), &FillDirection::CloseLong);
    }
  }

  let all_recent_fills = info
    .user_fills(query_addr)
    .expect("userFills failed")
    .into_data()
    .into_inner();
  assert!(
    all_recent_fills
      .iter()
      .any(|f| f.oid() == open_filled.oid()),
    "open oid={} missing from userFills",
    open_filled.oid()
  );
  assert!(
    all_recent_fills
      .iter()
      .any(|f| f.oid() == close_filled.oid()),
    "close oid={} missing from userFills",
    close_filled.oid()
  );

  let restored = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let ch = info
      .clearinghouse_state(query_addr)
      .expect("clearinghouseState after close failed")
      .into_data()
      .into_inner();
    let szi = ch
      .asset_positions_ref()
      .iter()
      .filter_map(|ap| ap.position())
      .find(|pos| pos.coin_ref() == market.coin)
      .map(|pos| *pos.szi())
      .unwrap_or(Decimal::ZERO);
    (szi == market.start_szi).then_some(())
  });
  assert!(
    restored.is_some(),
    "expected {} position to return to start_szi={} after close",
    market.coin,
    market.start_szi
  );

  // Restore original leverage before TWAP probe.
  let restore_lev = exchange
    .execute_action(
      &signer,
      ExchangeAction::UpdateLeverage(UpdateLeverageAction::new(
        market.asset_idx,
        orig_is_cross,
        orig_lev,
      )),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("restore updateLeverage HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    restore_lev.is_ok(),
    "restore updateLeverage failed on {}: {restore_lev:?}",
    market.coin
  );

  // 4. `TwapOrder` + immediate `TwapCancel` + flatten first slice (only when balance & leverage fit).
  let twap_sz = min_notional_size(market.best_ask, market.sz_decimals, 105);
  let twap_notional = twap_sz
    .checked_mul(market.best_ask)
    .expect("twap notional overflow");
  if can_run_twap_safely(start_balance, market.max_leverage, twap_notional) {
    let twap_resp = exchange
      .execute_action(
        &signer,
        ExchangeAction::TwapOrder(TwapOrderAction::new(TwapWire::new(
          market.asset_idx,
          true,
          twap_sz,
          false,
          5,
          false,
        ))),
        nonces.next(now_ms()),
        vault,
        None,
      )
      .expect("twapOrder HTTP failed")
      .into_data()
      .into_inner();
    let twap_id = match twap_resp {
      ExchangeResponse::Ok(ExchangeResponseData::TwapOrder(data)) => match data.status() {
        TwapOrderStatus::Running(r) => r.twap_id(),
        TwapOrderStatus::Error(err) => {
          panic!("twapOrder rejected: {}", redact_addresses(err))
        }
        other => panic!("unexpected twapOrder status: {other:?}"),
      },
      other => panic!("unexpected twapOrder response: {other:?}"),
    };

    // Persist active TWAP immediately so post-run cleanup cancels it even on panic.
    let mut state = load_run_state();
    state.active_twap = Some(ActiveTwapState {
      asset_idx: market.asset_idx,
      twap_id,
    });
    save_run_state(&state);

    let cancel_twap_resp = exchange
      .execute_action(
        &signer,
        ExchangeAction::TwapCancel(TwapCancelAction::new(market.asset_idx, twap_id)),
        nonces.next(now_ms()),
        vault,
        None,
      )
      .expect("twapCancel HTTP failed")
      .into_data()
      .into_inner();
    let cancel_twap_data = match cancel_twap_resp {
      ExchangeResponse::Ok(ExchangeResponseData::TwapCancel(data)) => data,
      other => panic!("expected TwapCancel response for twap_id={twap_id}, got: {other:?}"),
    };
    assert!(
      cancel_twap_data.status().is_success(),
      "twapCancel failed for twap_id={twap_id}: {cancel_twap_data:?}"
    );
    state.active_twap = None;
    save_run_state(&state);

    // Wait briefly for the first TWAP slice (if any) to settle, then close back to flat.
    thread::sleep(Duration::from_secs(2));
    let ch_after_twap = info
      .clearinghouse_state(query_addr)
      .expect("clearinghouseState after twapCancel failed")
      .into_data()
      .into_inner();
    let twap_szi = ch_after_twap
      .asset_positions_ref()
      .iter()
      .filter_map(|ap| ap.position())
      .find(|pos| pos.coin_ref() == market.coin)
      .map(|pos| *pos.szi())
      .unwrap_or(Decimal::ZERO);
    if twap_szi != Decimal::ZERO {
      close_position_to_flat(
        &info,
        &exchange,
        &signer,
        &mut nonces,
        vault,
        PositionTarget {
          asset_idx: market.asset_idx,
          coin: &market.coin,
          sz_decimals: market.sz_decimals,
          szi: twap_szi,
        },
      );
      let flat = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
        let ch = info
          .clearinghouse_state(query_addr)
          .expect("clearinghouseState after twap close failed")
          .into_data()
          .into_inner();
        let szi = ch
          .asset_positions_ref()
          .iter()
          .find(|ap| ap.position().is_some_and(|p| p.coin_ref() == market.coin))
          .and_then(|ap| ap.position().map(|p| *p.szi()))
          .unwrap_or(Decimal::ZERO);
        (szi == Decimal::ZERO).then_some(())
      });
      assert!(
        flat.is_some(),
        "failed to flatten TWAP slice on {}",
        market.coin
      );
    }
    eprintln!(
      "live testnet TWAP probe OK: coin={} twap_id={twap_id} flattened_szi={twap_szi}",
      market.coin
    );
  } else {
    eprintln!(
      "::warning::Skipping TWAP probe on {} (notional={} exceeds safe balance/leverage envelope)",
      market.coin,
      twap_notional.normalize()
    );
  }

  let total_fee = sum_decimals(
    open_fills
      .iter()
      .chain(close_fills.iter())
      .map(|f| *f.fee()),
  );
  let total_pnl = sum_decimals(close_fills.iter().map(|f| *f.closed_pnl()));
  eprintln!(
    "live testnet pay-a-little OK: coin={} sz={} open(oid={}, avg_px={}) close(oid={}, avg_px={}) fee={} closed_pnl={}",
    market.coin,
    filled_sz,
    open_filled.oid(),
    open_filled.avg_px(),
    close_filled.oid(),
    close_filled.avg_px(),
    total_fee,
    total_pnl,
  );
}

// ── Offline Unit & Safety-Guard Self-Tests (always run without network or secrets) ────────────

#[test]
fn perp_price_and_min_notional_helpers_satisfy_hyperliquid_tick_rules() {
  // SOL: sz_decimals=2 (max_dp=4)
  assert_eq!(
    hyperliquid_perp_price("68.95169".parse().unwrap(), 2, true),
    "68.96".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    hyperliquid_perp_price("67.54176".parse().unwrap(), 2, false),
    "67.54".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    min_notional_size("68.269".parse().unwrap(), 2, 12),
    "0.18".parse::<Decimal>().unwrap()
  );

  // ETH: sz_decimals=4 (max_dp=2)
  assert_eq!(
    hyperliquid_perp_price("1677.408".parse().unwrap(), 4, true),
    "1678".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    hyperliquid_perp_price("1643.4".parse().unwrap(), 4, false),
    "1643".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    min_notional_size("1660.8".parse().unwrap(), 4, 12),
    "0.0073".parse::<Decimal>().unwrap()
  );

  // BTC: sz_decimals=5 (max_dp=1)
  assert_eq!(
    hyperliquid_perp_price("60743.42".parse().unwrap(), 5, true),
    "60750".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    hyperliquid_perp_price("59531.67".parse().unwrap(), 5, false),
    "59530".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    min_notional_size("60142".parse().unwrap(), 5, 12),
    "0.0002".parse::<Decimal>().unwrap()
  );

  // Sub-dollar perp: sz_decimals=0 (max_dp=6)
  assert_eq!(
    hyperliquid_perp_price("0.517423".parse().unwrap(), 0, true),
    "0.5175".parse::<Decimal>().unwrap()
  );
}

#[test]
fn resting_order_safety_guard_enforces_post_only_far_from_mid_min_notional_and_expiry() {
  let mid: Decimal = "100".parse().unwrap();
  let now = 1_700_000_000_000_u64;
  let valid_order = OrderWire::new(
    0,
    true,
    "50".parse().unwrap(),
    "0.25".parse().unwrap(),
    false,
    OrderType::limit(Tif::Alo),
  );
  assert!(validate_resting_order_safety(&valid_order, mid, now, Some(now + 60_000)).is_ok());
  assert!(
    validate_resting_order_safety(&valid_order, mid, now, Some(now + MAX_RESTING_EXPIRY_MS))
      .is_ok()
  );

  // Non-post-only rejected
  let gtc_order = OrderWire::new(
    0,
    true,
    "50".parse().unwrap(),
    "0.25".parse().unwrap(),
    false,
    OrderType::limit(Tif::Gtc),
  );
  assert!(validate_resting_order_safety(&gtc_order, mid, now, Some(now + 60_000)).is_err());

  // Too close to mid rejected
  let near_mid = OrderWire::new(
    0,
    true,
    "95".parse().unwrap(),
    "0.15".parse().unwrap(),
    false,
    OrderType::limit(Tif::Alo),
  );
  assert!(validate_resting_order_safety(&near_mid, mid, now, Some(now + 60_000)).is_err());

  // Oversized notional (> $25) rejected
  let oversized = OrderWire::new(
    0,
    true,
    "50".parse().unwrap(),
    "1.0".parse().unwrap(),
    false,
    OrderType::limit(Tif::Alo),
  );
  assert!(validate_resting_order_safety(&oversized, mid, now, Some(now + 60_000)).is_err());

  // Missing or > 10m expiry rejected
  assert!(validate_resting_order_safety(&valid_order, mid, now, None).is_err());
  assert!(
    validate_resting_order_safety(
      &valid_order,
      mid,
      now,
      Some(now + MAX_RESTING_EXPIRY_MS + 1)
    )
    .is_err()
  );
}

#[test]
fn post_run_invariants_reject_loss_over_1_usdc_open_positions_open_orders_twap_and_drift() {
  let clean = PostRunSnapshot {
    balance_before: "500.0".parse().unwrap(),
    balance_after: "499.96".parse().unwrap(),
    open_positions: 0,
    open_orders: 0,
    active_twap_remaining: false,
    expected_leverage: Some((true, 5)),
    actual_leverage: Some((true, 5)),
  };
  assert!(evaluate_post_run_invariants(&clean).is_ok());

  let exact_limit = PostRunSnapshot {
    balance_after: "499.0".parse().unwrap(),
    ..clean
  };
  assert!(evaluate_post_run_invariants(&exact_limit).is_ok());

  let over_limit = PostRunSnapshot {
    balance_after: "498.999999".parse().unwrap(),
    ..exact_limit
  };
  assert!(evaluate_post_run_invariants(&over_limit).is_err());

  let dirty = PostRunSnapshot {
    balance_before: "500.0".parse().unwrap(),
    balance_after: "498.5".parse().unwrap(),
    open_positions: 1,
    open_orders: 2,
    active_twap_remaining: true,
    expected_leverage: Some((true, 5)),
    actual_leverage: Some((false, 3)),
  };
  let errs = evaluate_post_run_invariants(&dirty).unwrap_err();
  assert_eq!(errs.len(), 5);
}

#[test]
fn low_balance_gate_twap_fit_and_address_redaction_hold() {
  assert!(should_allow_pay_a_little("100.0".parse().unwrap()));
  assert!(!should_allow_pay_a_little("99.99".parse().unwrap()));

  assert!(can_run_twap_safely(
    "150.0".parse().unwrap(),
    10,
    "105.0".parse().unwrap()
  ));
  assert!(!can_run_twap_safely(
    "99.0".parse().unwrap(),
    10,
    "105.0".parse().unwrap()
  ));
  assert!(!can_run_twap_safely(
    "100.0".parse().unwrap(),
    2,
    "105.0".parse().unwrap()
  ));

  let raw = "User or API Wallet 0x1234567890abcdef1234567890abcdef12345678 does not exist.";
  let redacted = redact_addresses(raw);
  assert_eq!(redacted, "User or API Wallet <addr> does not exist.");
  assert!(!redacted.contains("0x"));

  let summary = format_balance_summary("500.00".parse().unwrap(), "499.96".parse().unwrap());
  assert_eq!(
    summary,
    "balance_before=500 USDC | balance_after=499.96 USDC | spent=0.04 USDC"
  );
  assert!(!summary.contains("0x"));
}

#[test]
fn refusal_builders_cover_all_28_ephemeral_and_18_benign_actions_offline() {
  let signer = ephemeral_unfunded_signer();
  let mut nonces = NonceGenerator::new();
  let ephemeral = build_ephemeral_only_refused_actions(&signer, &mut nonces);
  let benign = build_benign_l1_refused_actions(&mut nonces);
  assert_eq!(ephemeral.len(), 28);
  assert_eq!(benign.len(), 18);

  // Verify every single built refusal action has a pinned Tier 1 expectation and signs cleanly offline.
  for (action, nonce) in ephemeral.into_iter().chain(benign) {
    let _ = expected_tier1_refusal(action.action_type());
    let signed = signer
      .sign_action(action, Network::Testnet, nonce, None, None)
      .expect("offline signing of refused action must succeed");
    let json = serde_json::to_vec(&signed).expect("offline JSON encode must succeed");
    assert!(!json.is_empty());
  }
}
