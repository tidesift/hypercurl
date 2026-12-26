#![cfg(all(not(miri), feature = "ureq", feature = "reqwest", feature = "signing"))]

use std::{
  thread,
  time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use alloy_primitives::{Address, B128, address, keccak256};
use hypercurl::{
  Decimal,
  exchange::{
    ApproveBuilderFeeAction, CancelByCloidWire, CancelWire, ExchangeAction, ExchangeResponse,
    ExchangeResponseData, HyperliquidChain, ModifyAction, MultiSigAction, MultiSigPayload,
    NoopAction, OrderAction, OrderStatus, OrderType, OrderWire, Signature, SignatureChainId, Tif,
    UpdateLeverageAction, UsdSendAction,
  },
  http::{AsyncClient, Client, Network},
  info::{FillDirection, OrderSide, OrderStatusKind, TimeRange, UserRole},
  proto::NonceGenerator,
  signing::{LocalSigner, Signer, multi_sig_l1_signing_hash},
};
use jiff::Timestamp;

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

/// Tier 1 (Zero-Secret): Safe on all PRs and forks.
///
/// Generates an ephemeral unfunded secp256k1 key and sends both L1 actions (canonical MsgPack +
/// Phantom-Agent EIP-712) and User-Signed actions (`HyperliquidSignTransaction` EIP-712) to
/// Hyperliquid Testnet via both synchronous [`Client`] and asynchronous [`AsyncClient`].
///
/// Asserts that Hyperliquid's real Testnet node recovers the exact ephemeral address in its
/// rejection message, proving end-to-end wire serialization, hashing, and ECDSA parity with
/// zero secrets and zero balance.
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
    "L1 order rejection did not contain exact recovered address `{expected_addr}`: `{order_err}`"
  );

  // 2. Sync Client: L1 `cancel`.
  let cancel_resp = sync_exchange
    .cancel_orders(
      &signer,
      vec![CancelWire::new(0, 1)],
      nonces.next(now_ms()),
      None,
      None,
    )
    .expect("testnet HTTP request for L1 cancel failed")
    .into_data()
    .into_inner();
  let cancel_err = cancel_resp
    .try_unwrap_err()
    .expect("ephemeral unfunded key must be rejected by testnet");
  assert!(
    cancel_err.to_ascii_lowercase().contains(&expected_addr),
    "L1 cancel rejection did not contain exact recovered address `{expected_addr}`: `{cancel_err}`"
  );

  // 3. Async Client: User-Signed `usdSend` (`HyperliquidSignTransaction` EIP-712).
  let async_exchange = AsyncClient::testnet_exchange();
  let usd_send = UsdSendAction::new(
    HyperliquidChain::Testnet,
    SignatureChainId::ARBITRUM_SEPOLIA,
    address!("0x0000000000000000000000000000000000000001"),
    "1".parse::<Decimal>().unwrap(),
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
    "usdSend rejection did not contain exact recovered address `{expected_addr}`: `{usd_err}`"
  );

  // 4. Async Client: User-Signed `approveBuilderFee`.
  let approve = ApproveBuilderFeeAction::new(
    HyperliquidChain::Testnet,
    SignatureChainId::ARBITRUM_SEPOLIA,
    address!("0x0000000000000000000000000000000000000002"),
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
    "approveBuilderFee rejection did not contain exact recovered address `{expected_addr}`: `{approve_err}`"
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

/// Resolves the principal account address where orders, positions, and fills live.
///
/// If `vault` is set, trades execute inside that vault/sub-account. Otherwise, if the signing key
/// (or configured `HYPERCURL_TESTNET_ACCOUNT`) is an API Wallet (`UserRole::Agent`), automatically
/// resolves its principal user address via `/info` `userRole`.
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
        "note: HYPERCURL_TESTNET_ACCOUNT={configured:#x} differs from signer's principal account \
         {principal:#x} (signer is an API wallet); querying principal account {principal:#x}"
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
  // Round down to 2 significant digits (e.g. 47_532 -> 47_000, 1_450 -> 1_400) for guaranteed tick validity.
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

/// Tier 2 (Dedicated Testnet API Wallet / Agent): Runs on protected `main` / manual workflows.
///
/// Required environment variable:
/// - `HYPERCURL_TESTNET_AGENT_KEY` (or `HYPERCURL_PRIVATE_KEY`): Testnet API Wallet private key
///   (no withdrawal privileges, testnet-only).
///
/// Optional environment variables:
/// - `HYPERCURL_TESTNET_ACCOUNT`: Main account `0x...` address (auto-resolved via `userRole` when
///   omitted or when set to the API wallet address).
/// - `HYPERCURL_TESTNET_VAULT_ADDRESS`: Sub-account address if trading inside a dedicated CI
///   sub-account.
#[tokio::test]
#[ignore = "requires funded Hyperliquid testnet account + API wallet secret in environment"]
async fn tier2_testnet_agent_full_order_lifecycle() {
  let (signer, explicit_account, vault) = load_testnet_credentials();
  let mut nonces = NonceGenerator::new();

  let info = Client::testnet_info();
  let exchange = Client::testnet_exchange();
  let async_exchange = AsyncClient::testnet_exchange();
  let query_addr = resolve_trading_account(&info, &signer, explicit_account, vault);

  // 1. Sync & Async `noop`.
  let noop_resp = exchange
    .noop(&signer, nonces.next(now_ms()), vault, None)
    .expect("sync noop HTTP failed")
    .into_data()
    .into_inner();
  assert_eq!(
    noop_resp.unwrap_ok(),
    ExchangeResponseData::Default,
    "sync noop must succeed"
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

  // 2. Discover BTC (or first active perp) metadata + live mid price to build a safe Post-Only order.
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

  let (asset_idx, coin_name, sz_decimals, mid_px) = meta
    .universe()
    .iter()
    .enumerate()
    .find_map(|(idx, asset)| {
      let name = asset.name_ref();
      let mid = mids
        .iter()
        .find(|entry| entry.name().to_string() == name)
        .map(|entry| *entry.value())?;
      if mid > Decimal::from(20u32) {
        Some((
          idx as u32,
          name.to_owned(),
          u32::from(asset.sz_decimals().value()),
          mid,
        ))
      } else {
        None
      }
    })
    .expect("failed to locate a testnet perp market with mid > 20");

  let (safe_px, min_sz) = safe_unfillable_order_params(mid_px, sz_decimals);

  // 3. `updateLeverage` (cross 5x).
  let lev_resp = exchange
    .update_leverage(
      &signer,
      UpdateLeverageAction::new(asset_idx, true, 5),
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

  // 4. Place far-from-mid Post-Only (`Alo`) order with unique `cloid` and 60s expiration.
  let cloid_hash = keccak256(now_ms().to_be_bytes());
  let cloid = B128::from_slice(&cloid_hash[..16]);
  let order = OrderWire::new(
    asset_idx,
    true,
    safe_px,
    min_sz,
    false,
    OrderType::limit(Tif::Alo),
  )
  .with_cloid(cloid);

  let mut cleanup = OrderCleanupGuard {
    exchange: &exchange,
    signer: &signer,
    asset: asset_idx,
    cloid,
    vault,
    armed: true,
  };

  let expires = now_ms().saturating_add(60_000);
  let place_resp = exchange
    .place_orders(
      &signer,
      OrderAction::new(vec![order]),
      nonces.next(now_ms()),
      vault,
      Some(expires),
    )
    .expect("place_orders HTTP failed")
    .into_data()
    .into_inner();
  let order_data = match place_resp {
    ExchangeResponse::Ok(ExchangeResponseData::Order(data)) => data,
    other => panic!("expected resting order response, got: {other:?}"),
  };
  let resting = match order_data.statuses().first() {
    Some(OrderStatus::Resting(r)) => r,
    other => panic!("expected OrderStatus::Resting on {coin_name} @ {safe_px}, got: {other:?}"),
  };
  let oid = resting.oid().value();
  assert_eq!(resting.cloid(), Some(cloid));

  // 5. Confirm resting order appears in `/info` (`openOrders` and `orderStatus`).
  let found_open = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let open_orders = info
      .open_orders(query_addr)
      .expect("openOrders failed")
      .into_data()
      .into_inner();
    open_orders
      .iter()
      .any(|o| o.oid().value() == oid)
      .then_some(())
  });
  assert!(
    found_open.is_some(),
    "placed order oid={oid} not found in openOrders for {query_addr:#x}"
  );

  let status = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let resp = info
      .order_status(query_addr, cloid)
      .expect("orderStatus by cloid failed")
      .into_data()
      .into_inner();
    resp.is_order().then_some(resp)
  })
  .unwrap_or_else(|| {
    panic!("expected OrderStatusResponse::Order for cloid {cloid:#x} on {query_addr:#x}")
  });
  assert!(status.is_order());

  // 6. Modify order slightly lower (still Post-Only and far below mid).
  let lower_px = safe_px
    .checked_sub(Decimal::ONE)
    .filter(|px| *px >= Decimal::ONE)
    .unwrap_or(Decimal::ONE);
  let modified = OrderWire::new(
    asset_idx,
    true,
    lower_px,
    min_sz,
    false,
    OrderType::limit(Tif::Alo),
  )
  .with_cloid(cloid);
  let modify_resp = exchange
    .modify_order(
      &signer,
      ModifyAction::new(oid, modified),
      nonces.next(now_ms()),
      vault,
      Some(now_ms().saturating_add(60_000)),
    )
    .expect("modify_order HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    modify_resp.is_ok(),
    "modify_order failed on oid={oid}: {modify_resp:?}"
  );

  // 7. Cancel by cloid and disarm cleanup guard.
  let cancel_resp = exchange
    .cancel_by_cloid(
      &signer,
      vec![CancelByCloidWire::new(asset_idx, cloid)],
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("cancel_by_cloid HTTP failed")
    .into_data()
    .into_inner();
  let cancel_data = match cancel_resp {
    ExchangeResponse::Ok(ExchangeResponseData::Cancel(data)) => data,
    other => panic!("expected Cancel response, got: {other:?}"),
  };
  assert!(
    cancel_data
      .statuses()
      .first()
      .is_some_and(|s| s.is_success()),
    "cancel_by_cloid failed: {cancel_data:?}"
  );
  cleanup.armed = false;

  // 8. `scheduleCancel` set then immediately clear (or verify Hyperliquid's $1M volume gate).
  let sched_set = exchange
    .schedule_cancel(
      &signer,
      Some(now_ms().saturating_add(120_000)),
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
        .schedule_cancel(&signer, None, nonces.next(now_ms()), vault, None)
        .expect("scheduleCancel clear failed")
        .into_data()
        .into_inner();
      assert!(
        sched_clear.is_ok(),
        "scheduleCancel(None) failed: {sched_clear:?}"
      );
    }
    ExchangeResponse::Err(msg) if msg.contains("enough volume traded") => {
      eprintln!("note: scheduleCancel wire/signature verified; gated by volume rule: {msg}");
    }
    other => panic!("scheduleCancel(Some) failed unexpectedly: {other:?}"),
  }
}

struct LiquidPerpCandidate {
  asset_idx: u32,
  coin: String,
  sz_decimals: u32,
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
      .find(|ap| ap.position().coin_ref() == coin)
      .map(|ap| *ap.position().szi())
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
    let coin = asset.name_ref();
    let sz_decimals = u32::from(asset.sz_decimals().value());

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

/// Tier 2 (Live Real Fill Round-Trip): Exercises real execution and fill-related API responses
/// against Hyperliquid Testnet using a minimum-notional (~$12) IOC round-trip:
///
/// 1. Selects the tightest-spread liquid perp (`SOL` / `ETH` / `BTC`) with sufficient top-of-book
///    depth and a flat starting position.
/// 2. Opens a minimum-size long via sync [`Client`] (`Tif::Ioc`), asserting
///    [`OrderStatus::Filled`] (`total_sz`, `avg_px`, `oid`, `cloid`).
/// 3. Arms [`PositionCleanupGuard`] immediately so panics never leave an open position.
/// 4. Verifies live `/info` `clearinghouseState` (open `AssetPosition`), `orderStatus`
///    (`OrderStatusKind::Filled`), and `userFillsByTime` (`UserFill` with `OrderSide::Bid`,
///    `FillDirection::OpenLong`, `crossed == true`, `fee`, `tid`, `hash`, `cloid`).
/// 5. Immediately closes the exact filled size back to flat via async [`AsyncClient`] with
///    `reduce_only = true` + `Tif::Ioc`, asserting [`OrderStatus::Filled`], closing `UserFill`
///    (`OrderSide::Ask`, `FillDirection::CloseLong`, `closed_pnl`), `userFills`, and flat
///    `clearinghouseState`.
#[tokio::test]
#[ignore = "executes a real ~$12 IOC open+close round-trip on Hyperliquid Testnet"]
async fn tier2_testnet_agent_live_fill_round_trip() {
  let (signer, explicit_account, vault) = load_testnet_credentials();
  let mut nonces = NonceGenerator::new();

  let info = Client::testnet_info();
  let exchange = Client::testnet_exchange();
  let async_exchange = AsyncClient::testnet_exchange();
  let query_addr = resolve_trading_account(&info, &signer, explicit_account, vault);

  let market = select_liquid_testnet_perp(&info, query_addr);
  let was_flat = market.start_szi == Decimal::ZERO;

  // Ensure cross 5x leverage on the selected market.
  let lev_resp = exchange
    .update_leverage(
      &signer,
      UpdateLeverageAction::new(market.asset_idx, true, 5),
      nonces.next(now_ms()),
      vault,
      None,
    )
    .expect("updateLeverage HTTP failed")
    .into_data()
    .into_inner();
  assert!(
    lev_resp.is_ok(),
    "updateLeverage failed on {}: {lev_resp:?}",
    market.coin
  );

  let query_start = Timestamp::from_millisecond(now_ms().saturating_sub(5_000) as i64)
    .expect("valid query_start timestamp");

  // 1. Open minimum-notional long via sync IOC buy (~2% above best ask for immediate fill).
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
    .place_orders(
      &signer,
      OrderAction::new(vec![open_order]),
      nonces.next(now_ms()),
      vault,
      Some(now_ms().saturating_add(60_000)),
    )
    .expect("open IOC place_orders HTTP failed")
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

  // Immediately arm RAII cleanup guard so any subsequent panic closes the open position.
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

  // 2. Verify live `clearinghouseState` reflects the new position.
  let expected_szi_after_open = market.start_szi + filled_sz;
  let open_pos = poll_until(Duration::from_secs(10), Duration::from_millis(300), || {
    let ch = info
      .clearinghouse_state(query_addr)
      .expect("clearinghouseState after open failed")
      .into_data()
      .into_inner();
    ch.asset_positions_ref()
      .iter()
      .find(|ap| ap.position().coin_ref() == market.coin)
      .filter(|ap| *ap.position().szi() == expected_szi_after_open)
      .cloned()
  })
  .unwrap_or_else(|| {
    panic!(
      "expected {} position szi={expected_szi_after_open} in clearinghouseState for {query_addr:#x}",
      market.coin
    )
  });
  assert!(open_pos.position().entry_px().is_some());
  assert!(*open_pos.position().position_value() > Decimal::ZERO);
  assert!(*open_pos.position().margin_used() > Decimal::ZERO);

  // 3. Verify `orderStatus` by `open_cloid` reports `OrderStatusKind::Filled`.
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

  // 4. Verify `userFillsByTime` contains the live opening fill(s).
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
    assert_eq!(fill.side(), OrderSide::Bid);
    assert!(fill.crossed(), "IOC open fill should be crossed (taker)");
    assert_eq!(fill.cloid(), Some(&open_cloid));
    assert!(*fill.px() > Decimal::ZERO);
    assert!(*fill.fee() >= Decimal::ZERO);
    if was_flat {
      assert_eq!(fill.dir(), &FillDirection::OpenLong);
    }
  }

  // 5. Immediately close the exact filled size via async `AsyncClient` (`reduce_only = true`, `Tif::Ioc`).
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

  // 6. Verify `orderStatus` for `close_cloid`, closing `UserFill`, `userFills`, and flat position.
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
    assert_eq!(fill.side(), OrderSide::Ask);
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
      .find(|ap| ap.position().coin_ref() == market.coin)
      .map(|ap| *ap.position().szi())
      .unwrap_or(Decimal::ZERO);
    (szi == market.start_szi).then_some(())
  });
  assert!(
    restored.is_some(),
    "expected {} position to return to start_szi={} after close",
    market.coin,
    market.start_szi
  );

  let total_fee = sum_decimals(
    open_fills
      .iter()
      .chain(close_fills.iter())
      .map(|f| *f.fee()),
  );
  let total_pnl = sum_decimals(close_fills.iter().map(|f| *f.closed_pnl()));
  eprintln!(
    "live testnet fill round-trip OK: coin={} sz={} open(oid={}, avg_px={}) close(oid={}, avg_px={}) fee={} closed_pnl={}",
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
