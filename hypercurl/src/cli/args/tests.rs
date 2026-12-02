use core::time::Duration;
use std::collections::HashSet;

use alloy_primitives::address;
use clap::{CommandFactory, Parser};

use super::*;
use crate::cli::options::ALL_ENV_KEYS;

#[test]
fn clap_command_tree_has_no_colliding_ids_or_flags() {
  // Clap's built-in invariant checker catches duplicate IDs, short/long flags,
  // broken conflict references, and flattened group collisions across all subcommands.
  Cli::command().debug_assert();

  // Verify every registered environment variable key is unique.
  let unique_env: HashSet<&str> = ALL_ENV_KEYS.iter().copied().collect();
  assert_eq!(unique_env.len(), ALL_ENV_KEYS.len());

  // Verify no `-ms` timeout flags remain on the CLI surface.
  let cmd = Cli::command();
  let longs: Vec<&str> = cmd
    .get_arguments()
    .filter_map(|arg| arg.get_long())
    .collect();
  assert!(longs.contains(&"timeout"));
  assert!(longs.contains(&"connect-timeout"));
  assert!(longs.contains(&"config"));
  assert!(longs.contains(&"output"));
  assert!(!longs.contains(&"timeout-ms"));
  assert!(!longs.contains(&"connect-timeout-ms"));
}

#[test]
fn global_args_parse_friendly_durations_and_redact_secrets() {
  let cli = Cli::try_parse_from([
    "hypercurl",
    "--network",
    "testnet",
    "--base-url",
    "https://node.internal.example:8443/v1",
    "--exchange-url",
    "https://exec.internal.example/exchange",
    "-H",
    "x-tenant: desk-alpha",
    "--bearer-token",
    "super-secret-token-123",
    "--timeout",
    "5s",
    "--connect-timeout",
    "1s 500ms",
    "--user-agent",
    "hypercurl-cli-test/1.0",
    "--compact",
    "endpoints",
  ])
  .unwrap();

  assert_eq!(cli.global().output_override(), Some(OutputFormat::Compact));
  assert_eq!(cli.global().network(), Some(NetworkArg::Testnet));
  assert_eq!(
    cli.global().timeout().map(FriendlyDuration::into_duration),
    Some(Duration::from_secs(5))
  );
  assert_eq!(
    cli
      .global()
      .connect_timeout()
      .map(FriendlyDuration::into_duration),
    Some(Duration::from_millis(1500))
  );

  let debug_text = format!("{:?}", cli.global());
  assert!(
    !debug_text.contains("super-secret-token-123"),
    "bearer token leaked in Debug: {debug_text}"
  );
  assert!(debug_text.contains("<redacted>"));

  let resolved = cli.to_cli_options().unwrap().resolve().unwrap();
  assert_eq!(resolved.client().endpoints().network(), Network::Testnet);
  assert_eq!(
    resolved.client().endpoints().info_url().as_str(),
    "https://node.internal.example:8443/v1/info"
  );
  assert_eq!(
    resolved.client().endpoints().exchange_url().as_str(),
    "https://exec.internal.example/exchange"
  );
  assert_eq!(
    resolved.client().endpoints().explorer_url().as_str(),
    "https://node.internal.example:8443/v1/explorer"
  );
  assert_eq!(
    resolved.client().default_headers().get("x-tenant").unwrap(),
    "desk-alpha"
  );
  assert_eq!(
    resolved
      .client()
      .default_headers()
      .get("authorization")
      .unwrap(),
    "Bearer super-secret-token-123"
  );
  assert_eq!(resolved.client().timeout(), Some(Duration::from_secs(5)));
  assert_eq!(
    resolved.client().connect_timeout(),
    Some(Duration::from_millis(1500))
  );
  assert_eq!(
    resolved.client().user_agent(),
    Some("hypercurl-cli-test/1.0")
  );
  assert_eq!(resolved.output(), OutputFormat::Compact);
}

#[test]
fn signing_args_redact_private_key_and_support_expires_in_conflict_check() {
  let cli = Cli::try_parse_from([
    "hypercurl",
    "exchange",
    "--private-key",
    "0x0123456789012345678901234567890123456789012345678901234567890123",
    "--nonce",
    "1700000000000",
    "--vault-address",
    "0x1111111111111111111111111111111111111111",
    "--expires-in",
    "45s",
    "--dry-run",
    "order",
    "--asset",
    "0",
    "--side",
    "buy",
    "--price",
    "95000.50",
    "--size",
    "0.01",
    "--tif",
    "alo",
    "--reduce-only",
  ])
  .unwrap();

  let Command::Exchange(ex) = cli.command_ref() else {
    panic!("expected exchange command");
  };
  let debug_text = format!("{:?}", ex.signing());
  assert!(
    !debug_text.contains("0123456789"),
    "private key leaked in Debug: {debug_text}"
  );
  assert!(debug_text.contains("<redacted>"));
  assert_eq!(ex.signing().nonce(), Some(1_700_000_000_000));
  assert_eq!(
    ex.signing().vault_address(),
    Some(address!("0x1111111111111111111111111111111111111111"))
  );
  assert_eq!(
    ex.signing()
      .expires_in()
      .map(FriendlyDuration::into_duration),
    Some(Duration::from_secs(45))
  );
  assert!(ex.signing().is_dry_run());
  assert!(ex.action().is_order());

  // Passing both `--expires-after` and `--expires-in` must fail at CLI parse time.
  let conflict = Cli::try_parse_from([
    "hypercurl",
    "exchange",
    "--expires-after",
    "1700000060000",
    "--expires-in",
    "30s",
    "noop",
  ]);
  assert!(conflict.is_err());
}

#[test]
fn parse_header_pair_omits_secrets_and_order_lookup_truncates_errors() {
  assert_eq!(
    parse_header_pair("x-api-key: abc:123").unwrap(),
    ("x-api-key", "abc:123")
  );
  let bad_hdr = parse_header_pair("super-secret-value-without-colon").unwrap_err();
  assert!(bad_hdr.is_invalid_header_format());
  assert!(
    !bad_hdr
      .to_string()
      .contains("super-secret-value-without-colon")
  );
  assert!(
    parse_header_pair(":secret-val")
      .unwrap_err()
      .is_invalid_header_format()
  );

  let oid: OrderLookupArg = "123456".parse().unwrap();
  assert!(oid.into_inner().is_oid());
  let cloid: OrderLookupArg = "0x00000000000000000000000000000001".parse().unwrap();
  assert!(cloid.into_inner().is_cloid());

  let long_bad = "z".repeat(200);
  let err = long_bad.parse::<OrderLookupArg>().unwrap_err();
  assert!(err.input().len() <= 67);
  assert!(err.input().ends_with("..."));
}
