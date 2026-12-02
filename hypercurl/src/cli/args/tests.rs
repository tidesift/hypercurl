use crate::http::Network;
use alloy_primitives::address;
use clap::Parser;

use super::*;

#[test]
fn global_args_resolve_private_node_precedence_and_redact_secrets() {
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
    "--timeout-ms",
    "5000",
    "--connect-timeout-ms",
    "1500",
    "--user-agent",
    "hypercurl-cli-test/1.0",
    "--compact",
    "endpoints",
  ])
  .unwrap();

  assert_eq!(cli.global.output_format(), OutputFormat::Compact);
  assert_eq!(cli.global.resolved_network(), Network::Testnet);

  let debug_text = format!("{:?}", cli.global);
  assert!(
    !debug_text.contains("super-secret-token-123"),
    "bearer token leaked in Debug: {debug_text}"
  );
  assert!(debug_text.contains("<redacted>"));

  let resolved = cli.global.to_client_options().unwrap().resolve().unwrap();
  assert_eq!(resolved.endpoints().network(), Network::Testnet);
  assert_eq!(
    resolved.endpoints().info_url().as_str(),
    "https://node.internal.example:8443/v1/info"
  );
  assert_eq!(
    resolved.endpoints().exchange_url().as_str(),
    "https://exec.internal.example/exchange"
  );
  assert_eq!(
    resolved.endpoints().explorer_url().as_str(),
    "https://node.internal.example:8443/v1/explorer"
  );
  assert_eq!(
    resolved.default_headers().get("x-tenant").unwrap(),
    "desk-alpha"
  );
  assert_eq!(
    resolved.default_headers().get("authorization").unwrap(),
    "Bearer super-secret-token-123"
  );
  assert_eq!(resolved.timeout(), Some(Duration::from_millis(5000)));
  assert_eq!(
    resolved.connect_timeout(),
    Some(Duration::from_millis(1500))
  );
  assert_eq!(resolved.user_agent(), Some("hypercurl-cli-test/1.0"));
}

#[test]
fn signing_args_redact_private_key_and_parse_order_flags() {
  let cli = Cli::try_parse_from([
    "hypercurl",
    "exchange",
    "--private-key",
    "0x0123456789012345678901234567890123456789012345678901234567890123",
    "--nonce",
    "1700000000000",
    "--vault-address",
    "0x1111111111111111111111111111111111111111",
    "--expires-after",
    "1700000060000",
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

  let Command::Exchange(ex) = cli.command else {
    panic!("expected exchange command");
  };
  let debug_text = format!("{:?}", ex.signing);
  assert!(
    !debug_text.contains("0123456789"),
    "private key leaked in Debug: {debug_text}"
  );
  assert!(debug_text.contains("<redacted>"));
  assert_eq!(ex.signing.nonce, Some(1_700_000_000_000));
  assert_eq!(
    ex.signing.vault_address,
    Some(address!("0x1111111111111111111111111111111111111111"))
  );
  assert!(ex.signing.dry_run);
  assert!(ex.action.is_order());
}

#[test]
fn parse_header_pair_and_order_lookup_arg_validate_inputs() {
  assert_eq!(
    parse_header_pair("x-api-key: abc:123").unwrap(),
    ("x-api-key", "abc:123")
  );
  assert!(
    parse_header_pair("missing-colon")
      .unwrap_err()
      .is_invalid_header_format()
  );
  assert!(
    parse_header_pair(":value")
      .unwrap_err()
      .is_invalid_header_format()
  );

  let oid: OrderLookupArg = "123456".parse().unwrap();
  assert!(oid.into_inner().is_oid());
  let cloid: OrderLookupArg = "0x00000000000000000000000000000001".parse().unwrap();
  assert!(cloid.into_inner().is_cloid());
  assert!("not-a-valid-id".parse::<OrderLookupArg>().is_err());
}
