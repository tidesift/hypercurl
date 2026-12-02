use std::collections::HashMap;

use alloy_primitives::{Address, B256};
use clap::Parser;
use serde_json::Value;

use crate::{
  cli::{
    args::Cli,
    exec::execute_with_layers,
    options::{
      CliEnvOptions, CliFileOptions, ENV_BASE_URL, ENV_EXPIRES_IN, ENV_NETWORK, ENV_PRIVATE_KEY,
    },
  },
  exchange::{ExchangeAction, ExchangeRequest},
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
