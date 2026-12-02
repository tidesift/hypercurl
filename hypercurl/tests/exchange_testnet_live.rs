#![cfg(all(not(miri), feature = "ureq", feature = "reqwest", feature = "signing"))]

use std::time::{SystemTime, UNIX_EPOCH};

use alloy_primitives::{Address, B128, address, keccak256};
use hypercurl::{
  Decimal,
  exchange::{
    ApproveBuilderFeeAction, CancelByCloidWire, CancelWire, ExchangeResponse, ExchangeResponseData,
    HyperliquidChain, ModifyAction, OrderAction, OrderStatus, OrderType, OrderWire,
    SignatureChainId, Tif, UpdateLeverageAction, UsdSendAction,
  },
  http::{AsyncClient, Client},
  proto::NonceGenerator,
  signing::LocalSigner,
};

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

  let factor = 10u64.pow(sz_decimals.min(6));
  let min_notional = 12u64;
  let steps = (min_notional * factor).div_ceil(safe_px_u64).max(1);
  let sz = Decimal::from(steps)
    .checked_div(Decimal::from(factor))
    .expect("non-zero factor")
    .normalize();
  (Decimal::from(safe_px_u64), sz)
}

/// Tier 2 (Dedicated Testnet API Wallet / Agent): Runs on protected `main` / manual workflows.
///
/// Required environment variables:
/// - `HYPERCURL_TESTNET_AGENT_KEY` (or `HYPERCURL_PRIVATE_KEY`): Testnet API Wallet private key
///   (no withdrawal privileges, testnet-only).
/// - `HYPERCURL_TESTNET_ACCOUNT`: Main account or sub-account `0x...` address that authorized the
///   API wallet (used for read-only `/info` verification).
///
/// Optional environment variable:
/// - `HYPERCURL_TESTNET_VAULT_ADDRESS`: Sub-account address if trading inside a dedicated CI
///   sub-account.
#[tokio::test]
#[ignore = "requires funded Hyperliquid testnet account + API wallet secret in environment"]
async fn tier2_testnet_agent_full_order_lifecycle() {
  let key = std::env::var("HYPERCURL_TESTNET_AGENT_KEY")
    .or_else(|_| std::env::var("HYPERCURL_PRIVATE_KEY"))
    .expect("set HYPERCURL_TESTNET_AGENT_KEY (testnet API wallet private key)");
  let account: Address = std::env::var("HYPERCURL_TESTNET_ACCOUNT")
    .expect("set HYPERCURL_TESTNET_ACCOUNT (0x account address owning the API wallet)")
    .trim()
    .parse()
    .expect("invalid HYPERCURL_TESTNET_ACCOUNT address");
  let vault: Option<Address> = std::env::var("HYPERCURL_TESTNET_VAULT_ADDRESS")
    .ok()
    .filter(|s| !s.trim().is_empty())
    .map(|s| {
      s.trim()
        .parse()
        .expect("invalid HYPERCURL_TESTNET_VAULT_ADDRESS")
    });

  let signer = LocalSigner::from_hex_str(&key).expect("invalid testnet agent private key");
  let mut nonces = NonceGenerator::new();

  let info = Client::testnet_info();
  let exchange = Client::testnet_exchange();
  let async_exchange = AsyncClient::testnet_exchange();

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
  let query_addr = vault.unwrap_or(account);
  let open_orders = info
    .open_orders(query_addr)
    .expect("openOrders failed")
    .into_data()
    .into_inner();
  assert!(
    open_orders.iter().any(|o| o.oid().value() == oid),
    "placed order oid={oid} not found in openOrders"
  );

  let status = info
    .order_status(query_addr, cloid)
    .expect("orderStatus by cloid failed")
    .into_data()
    .into_inner();
  assert!(
    status.is_order(),
    "expected OrderStatusResponse::Order for cloid {cloid:#x}, got: {status:?}"
  );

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

  // 8. `scheduleCancel` set then immediately clear.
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
  assert!(
    sched_set.is_ok(),
    "scheduleCancel(Some) failed: {sched_set:?}"
  );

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
