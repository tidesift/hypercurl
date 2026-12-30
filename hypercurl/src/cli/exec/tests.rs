use std::collections::HashMap;

use alloy_primitives::{Address, B256};
use clap::Parser;
use serde_json::Value;

use crate::{
  cli::{
    args::{Cli, Command, ExchangeSubcommand},
    exec::{build_exchange_action, build_order_action, execute_with_layers},
    options::{
      CliEnvOptions, CliFileOptions, ENV_BASE_URL, ENV_EXPIRES_IN, ENV_NETWORK, ENV_PRIVATE_KEY,
    },
  },
  exchange::{ExchangeAction, ExchangeRequest, OrderAction},
  http::Network,
  signing::{LocalSigner, SignableAction, recover_address},
};

const TEST_KEY: &str = "0x0123456789012345678901234567890123456789012345678901234567890123";
const FIXED_NOW_MS: u64 = 1_700_000_000_000;

fn run_args(args: &[&str]) -> Value {
  run_with_layers(args, None, None)
}

fn run_with_layers(
  args: &[&str],
  file: Option<CliFileOptions>,
  env: Option<CliEnvOptions>,
) -> Value {
  let cli = Cli::try_parse_from(args).expect("CLI parse failed");
  let mut buf = Vec::new();
  execute_with_layers(&cli, file, env, FIXED_NOW_MS, &mut buf).expect("CLI execution failed");
  serde_json::from_slice(&buf).expect("CLI output must be valid JSON")
}

#[test]
fn endpoints_subcommand_honors_cli_over_env_over_file_precedence() {
  let file = CliFileOptions::from_json_str(
    r#"{
      "network": "mainnet",
      "baseUrl": "https://file-node.internal.example:8443",
      "explorerUrl": "https://file-explorer.internal.example/explorer"
    }"#,
  )
  .unwrap();
  let env_map: HashMap<&str, &str> = HashMap::from([
    (ENV_NETWORK, "testnet"),
    (ENV_BASE_URL, "https://env-node.internal.example:8443"),
  ]);
  let env = CliEnvOptions::from_lookup(|k| env_map.get(k).map(|s| (*s).to_owned())).unwrap();

  let out = run_with_layers(
    &[
      "hypercurl",
      "--exchange-url",
      "https://cli-exec.internal.example/exchange",
      "--compact",
      "endpoints",
    ],
    Some(file),
    Some(env),
  );
  assert_eq!(out["network"], "testnet");
  assert_eq!(
    out["infoUrl"],
    "https://env-node.internal.example:8443/info"
  );
  assert_eq!(
    out["exchangeUrl"],
    "https://cli-exec.internal.example/exchange"
  );
  assert_eq!(
    out["explorerUrl"],
    "https://file-explorer.internal.example/explorer"
  );
  assert_eq!(out["wsUrl"], "wss://env-node.internal.example:8443/ws");
}

#[test]
fn exchange_address_derives_expected_signer_address_offline() {
  let expected = LocalSigner::from_hex_str(TEST_KEY).unwrap().address();
  let out = run_args(&[
    "hypercurl",
    "exchange",
    "--private-key",
    TEST_KEY,
    "address",
  ]);
  let parsed: Address = serde_json::from_value(out["address"].clone()).unwrap();
  assert_eq!(parsed, expected);
}

#[test]
fn exchange_order_dry_run_resolves_friendly_expires_in_and_env_key_deterministically() {
  let expected_signer = LocalSigner::from_hex_str(TEST_KEY).unwrap().address();
  let env_map: HashMap<&str, &str> =
    HashMap::from([(ENV_PRIVATE_KEY, TEST_KEY), (ENV_EXPIRES_IN, "2m")]);
  let env = CliEnvOptions::from_lookup(|k| env_map.get(k).map(|s| (*s).to_owned())).unwrap();

  let out = run_with_layers(
    &[
      "hypercurl",
      "--network",
      "testnet",
      "--base-url",
      "https://testnet-node.internal.example",
      "--timeout",
      "5s",
      "exchange",
      "order",
      "--vault-address",
      "0x1111111111111111111111111111111111111111",
      "--expires-in",
      "45s",
      "--dry-run",
      "--asset",
      "0",
      "--side",
      "buy",
      "--price",
      "95000.50",
      "--size",
      "0.010",
      "--tif",
      "gtc",
      "--builder",
      "0x2222222222222222222222222222222222222222",
      "--builder-fee",
      "10",
    ],
    None,
    Some(env),
  );

  assert_eq!(out["network"], "testnet");
  assert_eq!(
    out["endpoint"],
    "https://testnet-node.internal.example/exchange"
  );
  let digest: B256 = serde_json::from_value(out["digest"].clone()).unwrap();
  let req: ExchangeRequest<ExchangeAction> =
    serde_json::from_value(out["request"].clone()).unwrap();

  // Nonce defaults deterministically to FIXED_NOW_MS; CLI --expires-in 45s beats env 2m.
  assert_eq!(req.nonce(), FIXED_NOW_MS);
  assert_eq!(req.expires_after(), Some(FIXED_NOW_MS + 45_000));

  let recomputed = req
    .action()
    .signing_hash(
      Network::Testnet,
      req.nonce(),
      req.vault_address(),
      req.expires_after(),
    )
    .unwrap();
  assert_eq!(digest, recomputed);
  assert_eq!(
    recover_address(digest, req.signature()).unwrap(),
    expected_signer
  );
  // Trailing zeros must be stripped on wire!
  assert_eq!(out["request"]["action"]["orders"][0]["p"], "95000.5");
  assert_eq!(out["request"]["action"]["orders"][0]["s"], "0.01");
}

#[test]
fn exchange_usd_send_and_raw_dry_run_sign_and_recover() {
  let expected_signer = LocalSigner::from_hex_str(TEST_KEY).unwrap().address();

  let out = run_args(&[
    "hypercurl",
    "--network",
    "mainnet",
    "exchange",
    "--private-key",
    TEST_KEY,
    "--nonce",
    "1700000000123",
    "--dry-run",
    "usd-send",
    "--destination",
    "0x2222222222222222222222222222222222222222",
    "--amount",
    "12.50",
    "--signature-chain-id",
    "0xa4b1",
  ]);
  let digest: B256 = serde_json::from_value(out["digest"].clone()).unwrap();
  let req: ExchangeRequest<ExchangeAction> =
    serde_json::from_value(out["request"].clone()).unwrap();
  assert_eq!(
    recover_address(digest, req.signature()).unwrap(),
    expected_signer
  );
  assert_eq!(out["request"]["action"]["type"], "usdSend");
  assert_eq!(out["request"]["action"]["hyperliquidChain"], "Mainnet");
  assert_eq!(out["request"]["action"]["signatureChainId"], "0xa4b1");
  assert_eq!(out["request"]["action"]["amount"], "12.5");

  // Raw ExchangeAction signing works for any of the 61 action variants.
  let raw_out = run_args(&[
    "hypercurl",
    "exchange",
    "--private-key",
    TEST_KEY,
    "--nonce",
    "1700000000999",
    "--dry-run",
    "raw",
    r#"{"type":"updateLeverage","asset":3,"isCross":false,"leverage":5}"#,
  ]);
  let raw_digest: B256 = serde_json::from_value(raw_out["digest"].clone()).unwrap();
  let raw_req: ExchangeRequest<ExchangeAction> =
    serde_json::from_value(raw_out["request"].clone()).unwrap();
  assert_eq!(
    recover_address(raw_digest, raw_req.signature()).unwrap(),
    expected_signer
  );
  assert_eq!(raw_out["request"]["action"]["type"], "updateLeverage");
}

#[test]
fn exchange_rejects_missing_private_key_and_incomplete_trigger_flags() {
  let cli = Cli::try_parse_from(["hypercurl", "exchange", "--dry-run", "noop"]).unwrap();
  let mut buf = Vec::new();
  let err = execute_with_layers(&cli, None, None, FIXED_NOW_MS, &mut buf).unwrap_err();
  assert!(err.is_missing_private_key());

  let bad_trigger = Cli::try_parse_from([
    "hypercurl",
    "exchange",
    "--private-key",
    TEST_KEY,
    "--dry-run",
    "order",
    "--asset",
    "0",
    "--side",
    "sell",
    "--price",
    "90000",
    "--size",
    "0.1",
    "--trigger-px",
    "91000",
  ])
  .unwrap();
  let err = execute_with_layers(&bad_trigger, None, None, FIXED_NOW_MS, &mut buf).unwrap_err();
  assert!(err.is_invalid_argument());
}

fn order_from_args(args: &[&str]) -> Result<OrderAction, crate::cli::error::CliError> {
  let cli = Cli::try_parse_from(args).unwrap();
  let Command::Exchange(command) = cli.command_ref() else {
    panic!("expected exchange command");
  };
  let ExchangeSubcommand::Order(order) = command.action() else {
    panic!("expected order command");
  };
  build_order_action(order)
}

#[test]
fn order_flags_reject_incompatible_instructions() {
  let base = [
    "hypercurl",
    "exchange",
    "order",
    "--asset",
    "0",
    "--side",
    "sell",
    "--price",
    "60000",
    "--size",
    "0.01",
  ];
  let mut trigger_with_tif = base.to_vec();
  trigger_with_tif.extend(["--trigger-px", "59000", "--tpsl", "sl", "--tif", "alo"]);
  assert!(
    order_from_args(&trigger_with_tif)
      .unwrap_err()
      .is_invalid_argument()
  );

  let mut market_without_trigger = base.to_vec();
  market_without_trigger.push("--is-market");
  assert!(
    order_from_args(&market_without_trigger)
      .unwrap_err()
      .is_invalid_argument()
  );

  let mut alo = base.to_vec();
  alo.extend(["--tif", "alo"]);
  let alo = serde_json::to_value(order_from_args(&alo).unwrap()).unwrap();
  assert_eq!(alo["orders"][0]["t"]["limit"]["tif"], "Alo");

  let mut market_stop = base.to_vec();
  market_stop.extend(["--trigger-px", "59000", "--tpsl", "sl", "--is-market"]);
  let market_stop = serde_json::to_value(order_from_args(&market_stop).unwrap()).unwrap();
  assert_eq!(market_stop["orders"][0]["t"]["trigger"]["isMarket"], true);
  assert_eq!(
    market_stop["orders"][0]["t"]["trigger"]["triggerPx"],
    "59000"
  );
  assert_eq!(market_stop["orders"][0]["t"]["trigger"]["tpsl"], "sl");
}

fn check_l1_expiry_forwarding(action_args: &[&str], action_type: &str) {
  let outer = "0x1111111111111111111111111111111111111111";
  let cases: [(&[&str], Option<u64>); 3] = [
    (&["--expires-in", "30s"], Some(1_700_000_030_000)),
    (
      &["--expires-after", "1700000060000"],
      Some(1_700_000_060_000),
    ),
    (&[], None),
  ];
  for (expiration_flags, resolved_expiry) in cases {
    let mut args = vec!["hypercurl", "exchange", "--vault-address", outer];
    args.extend_from_slice(expiration_flags);
    args.extend_from_slice(action_args);
    let cli = Cli::try_parse_from(args).unwrap();
    let resolved = cli.to_cli_options().unwrap().resolve().unwrap();
    let Command::Exchange(command) = cli.command_ref() else {
      panic!("expected exchange command");
    };
    let outer_address = resolved.signing().vault_address();
    assert_eq!(outer_address, Some(outer.parse().unwrap()));
    let (action, nonce, vault, expiry) = build_exchange_action(
      command,
      Network::Mainnet,
      FIXED_NOW_MS,
      outer_address,
      resolved_expiry,
    )
    .unwrap();
    assert_eq!(nonce, FIXED_NOW_MS);
    assert_eq!(vault, None);
    assert_eq!(expiry, resolved_expiry);

    let action = serde_json::to_value(action).unwrap();
    assert_eq!(action["type"], action_type);
    if action_type == "vaultTransfer" {
      assert_eq!(
        action["vaultAddress"],
        "0x2222222222222222222222222222222222222222"
      );
      assert_eq!(action["usd"], 1_000_000);
      assert_eq!(action["isDeposit"], true);
    } else {
      assert_eq!(action["code"], "CODE42");
    }
  }
}

#[test]
fn vault_transfer_forwards_resolved_expiry() {
  check_l1_expiry_forwarding(
    &[
      "vault-transfer",
      "--vault",
      "0x2222222222222222222222222222222222222222",
      "--usd",
      "1000000",
    ],
    "vaultTransfer",
  );
}

#[test]
fn set_referrer_forwards_resolved_expiry() {
  check_l1_expiry_forwarding(&["set-referrer", "--code", "CODE42"], "setReferrer");
}

#[test]
fn raw_exchange_rejects_unknown_dropped_or_altered_fields_before_signing() {
  let cases: [(&str, &str, &str); 11] = [
    (
      "fast cancel action flag",
      r#"{"type":"cancel","cancels":[{"a":0,"o":42}],"f":true}"#,
      "$.f",
    ),
    (
      "fast cancel wire flag",
      r#"{"type":"cancel","cancels":[{"a":0,"o":42,"f":true}]}"#,
      "$.cancels[0].f",
    ),
    (
      "fast cancel wire flag on second item",
      r#"{"type":"cancel","cancels":[{"a":0,"o":41},{"a":0,"o":42,"f":true}]}"#,
      "$.cancels[1].f",
    ),
    (
      "fast cancel wire flag on multiple items",
      r#"{"type":"cancel","cancels":[{"a":0,"o":41,"f":true},{"a":0,"o":42,"f":true}]}"#,
      "$.cancels[0].f",
    ),
    (
      "fast cancelByCloid action flag",
      r#"{"type":"cancelByCloid","cancels":[{"asset":0,"cloid":"0x11111111111111111111111111111111"}],"f":true}"#,
      "$.f",
    ),
    (
      "fast cancelByCloid wire flag",
      r#"{"type":"cancelByCloid","cancels":[{"asset":0,"cloid":"0x11111111111111111111111111111111","f":true}]}"#,
      "$.cancels[0].f",
    ),
    (
      "sub-builder share",
      r#"{"type":"order","orders":[{"a":0,"b":true,"p":"100","s":"1","r":false,"t":{"limit":{"tif":"Gtc"}}}],"grouping":"na","builder":{"b":"0x1111111111111111111111111111111111111111","f":10,"s":50000}}"#,
      "$.builder.s",
    ),
    (
      "misspelled reduceOnly on order",
      r#"{"type":"order","orders":[{"a":0,"b":true,"p":"100","s":"1","r":false,"reduceOnly":true,"t":{"limit":{"tif":"Gtc"}}}],"grouping":"na"}"#,
      "$.orders[0].reduceOnly",
    ),
    (
      "nested unknown limit field",
      r#"{"type":"order","orders":[{"a":0,"b":true,"p":"100","s":"1","r":false,"t":{"limit":{"tif":"Gtc","postOnly":true}}}],"grouping":"na"}"#,
      "$.orders[0].t.limit.postOnly",
    ),
    (
      "dropped explicit null optional field",
      r#"{"type":"order","orders":[{"a":0,"b":true,"p":"100","s":"1","r":false,"t":{"limit":{"tif":"Gtc"}}}],"grouping":"na","builder":null}"#,
      "$.builder",
    ),
    (
      "altered decimal string value",
      r#"{"type":"order","orders":[{"a":0,"b":true,"p":"00100","s":"1","r":false,"t":{"limit":{"tif":"Gtc"}}}],"grouping":"na"}"#,
      "$.orders[0].p",
    ),
  ];

  for (label, payload, expected_path) in cases {
    let cli = Cli::try_parse_from([
      "hypercurl",
      "exchange",
      "--private-key",
      TEST_KEY,
      "--nonce",
      "1700000000999",
      "--dry-run",
      "raw",
      payload,
    ])
    .unwrap();
    let mut buf = Vec::new();
    let err = match execute_with_layers(&cli, None, None, FIXED_NOW_MS, &mut buf) {
      Err(err) => err,
      Ok(()) => panic!("{label} must be rejected"),
    };
    assert!(
      buf.is_empty(),
      "{label}: rejected raw action must not emit signed output"
    );
    assert!(
      err.is_invalid_argument(),
      "{label}: expected InvalidArgument, got {err:?}"
    );
    let msg = err.to_string();
    assert!(
      msg.contains(expected_path),
      "{label}: error `{msg}` must name path `{expected_path}`"
    );
  }
}

#[test]
fn raw_exchange_accepts_valid_order_cancel_and_plain_builder() {
  let expected_signer = LocalSigner::from_hex_str(TEST_KEY).unwrap().address();
  let cases = [
    r#"{"type":"order","orders":[{"a":0,"b":true,"p":"95000.5","s":"0.01","r":false,"t":{"limit":{"tif":"Gtc"}}}],"grouping":"na"}"#,
    r#"{"type":"order","orders":[{"a":0,"b":true,"p":"95000.5","s":"0.01","r":true,"t":{"limit":{"tif":"Alo"}}}],"grouping":"na","builder":{"b":"0xAb5801a7D398351b8bE11C439e05C5B3259aeC9B","f":10}}"#,
    r#"{"type":"cancel","cancels":[{"a":0,"o":42}]}"#,
    r#"{"type":"cancelByCloid","cancels":[{"asset":0,"cloid":"0x11111111111111111111111111111111"}]}"#,
    r#"{"type":"reserveRequestWeight","weight":1,"destination":null}"#,
  ];

  for payload in cases {
    let out = run_args(&[
      "hypercurl",
      "exchange",
      "--private-key",
      TEST_KEY,
      "--nonce",
      "1700000000999",
      "--dry-run",
      "raw",
      payload,
    ]);
    let digest: B256 = serde_json::from_value(out["digest"].clone()).unwrap();
    let req: ExchangeRequest<ExchangeAction> =
      serde_json::from_value(out["request"].clone()).unwrap();
    assert_eq!(
      recover_address(digest, req.signature()).unwrap(),
      expected_signer
    );
  }
}
