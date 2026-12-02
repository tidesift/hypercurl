use std::collections::HashMap;

use alloy_primitives::address;

use super::*;

#[test]
fn friendly_duration_parses_formats_and_rejects_invalid_with_bounded_errors() {
  let d1: FriendlyDuration = "5s".parse().unwrap();
  assert_eq!(d1.as_duration(), Duration::from_secs(5));
  assert_eq!(d1.to_string(), "5s");

  let d2: FriendlyDuration = "1500ms".parse().unwrap();
  assert_eq!(d2.as_duration(), Duration::from_millis(1500));

  let d3: FriendlyDuration = "1m 30s".parse().unwrap();
  assert_eq!(d3.as_duration(), Duration::from_secs(90));
  assert_eq!(d3.to_string(), "1m 30s");

  let d4: FriendlyDuration = "250ms".parse().unwrap();
  assert_eq!(d4.as_duration(), Duration::from_millis(250));
  assert_eq!(d4.to_string(), "250ms");

  // Negative durations must be rejected.
  assert!("-5s".parse::<FriendlyDuration>().is_err());
  assert!("".parse::<FriendlyDuration>().is_err());

  // Unbounded garbage input must be truncated cleanly in error diagnostics.
  let long_bad = "x".repeat(256);
  let err = long_bad.parse::<FriendlyDuration>().unwrap_err();
  assert!(err.input().len() <= 67);
  assert!(err.input().ends_with("..."));
}

#[test]
fn file_options_serde_preserves_omission_null_friendly_durations_and_strict_serde() {
  // Empty file preserves all fields as None.
  let empty = CliFileOptions::from_json_str("{}").unwrap();
  assert_eq!(empty, CliFileOptions::new());
  assert_eq!(empty.network(), None);
  assert_eq!(empty.timeout(), None);

  // Explicit nulls behave as omitted optional fields.
  let nulls = CliFileOptions::from_json_str(
    r#"{"network":null,"timeout":null,"connectTimeout":null,"output":null}"#,
  )
  .unwrap();
  assert_eq!(nulls, CliFileOptions::new());

  // Friendly durations and ISO-8601 durations both deserialize cleanly, and serialize compactly.
  let file = CliFileOptions::from_json_str(
    r#"{
      "network": "testnet",
      "baseUrl": "https://node.internal.example:8443",
      "headers": { "x-tenant": "desk-file", "x-region": "ap-east" },
      "timeout": "5s",
      "connectTimeout": "1s 500ms",
      "userAgent": "hypercurl-file/1.0",
      "output": "compact",
      "vaultAddress": "0x1111111111111111111111111111111111111111",
      "expiresIn": "45s"
    }"#,
  )
  .unwrap();
  assert_eq!(file.network(), Some(Network::Testnet));
  assert_eq!(file.base_url(), Some("https://node.internal.example:8443"));
  assert_eq!(file.timeout(), Some(Duration::from_secs(5)));
  assert_eq!(file.connect_timeout(), Some(Duration::from_millis(1500)));
  assert_eq!(file.output(), Some(OutputFormat::Compact));
  assert_eq!(file.expires_in(), Some(Duration::from_secs(45)));

  let round_tripped = serde_json::to_value(&file).unwrap();
  assert_eq!(round_tripped["timeout"], "5s");
  assert_eq!(round_tripped["connectTimeout"], "1s 500ms");
  assert_eq!(round_tripped["expiresIn"], "45s");

  // Unknown field rejected under strict-serde.
  let unknown = CliFileOptions::from_json_str(r#"{"unknownField": true}"#);
  if cfg!(feature = "strict-serde") {
    assert!(unknown.is_err());
  } else {
    assert!(unknown.is_ok());
  }
}

#[test]
fn env_options_parse_from_lookup_redact_secrets_and_never_leak_values_in_errors() {
  let map: HashMap<&str, &str> = HashMap::from([
    (ENV_CONFIG, "/etc/hypercurl.json"),
    (ENV_NETWORK, "testnet"),
    (ENV_BASE_URL, "https://env-node.internal.example"),
    (ENV_BEARER_TOKEN, "env-bearer-secret-999"),
    (ENV_TIMEOUT, "8s"),
    (ENV_CONNECT_TIMEOUT, "750ms"),
    (ENV_OUTPUT, "compact"),
    (
      ENV_PRIVATE_KEY,
      "0x0123456789012345678901234567890123456789012345678901234567890123",
    ),
    (
      ENV_VAULT_ADDRESS,
      "0x2222222222222222222222222222222222222222",
    ),
    (ENV_EXPIRES_IN, "1m"),
  ]);

  let env = CliEnvOptions::from_lookup(|k| map.get(k).map(|s| (*s).to_owned())).unwrap();
  assert_eq!(env.config_path(), Some("/etc/hypercurl.json"));
  let dbg = format!("{env:?}");
  assert!(!dbg.contains("env-bearer-secret-999"));
  assert!(!dbg.contains("0123456789"));
  assert!(dbg.contains("<redacted>"));

  // Invalid env value must report the variable key without echoing raw secret-like input.
  let bad = CliEnvOptions::from_lookup(|k| {
    (k == ENV_TIMEOUT).then(|| "secret-bad-duration-value".to_owned())
  })
  .unwrap_err();
  assert!(bad.is_invalid_env_var());
  let msg = bad.to_string();
  assert!(msg.contains(ENV_TIMEOUT));
  assert!(!msg.contains("secret-bad-duration-value"));
}

#[test]
fn precedence_is_cli_over_env_over_file_over_deterministic_default() {
  // Layer 1: File
  let file = CliFileOptions::from_json_str(
    r#"{
      "network": "testnet",
      "baseUrl": "https://file-node.example",
      "infoUrl": "https://file-info.example/info",
      "headers": { "x-tenant": "from-file", "x-region": "from-file" },
      "timeout": "10s",
      "connectTimeout": "2s",
      "userAgent": "ua-file/1.0",
      "output": "compact",
      "expiresIn": "2m"
    }"#,
  )
  .unwrap();

  // Layer 2: Environment overrides network, base_url, timeout, bearer_token, private_key
  let env_map: HashMap<&str, &str> = HashMap::from([
    (ENV_NETWORK, "mainnet"),
    (ENV_BASE_URL, "https://env-node.example"),
    (ENV_TIMEOUT, "6s"),
    (ENV_BEARER_TOKEN, "env-token"),
    (
      ENV_PRIVATE_KEY,
      "0x0123456789012345678901234567890123456789012345678901234567890123",
    ),
  ]);
  let env = CliEnvOptions::from_lookup(|k| env_map.get(k).map(|s| (*s).to_owned())).unwrap();

  // Layer 3: CLI overrides exchange_url, x-tenant header (different casing), connect_timeout, output, expires_after
  let cli = CliOptions::new()
    .with_exchange_url("https://cli-exec.example/exchange")
    .with_header("X-Tenant", "from-cli")
    .with_connect_timeout(Duration::from_millis(900))
    .with_output(OutputFormat::Pretty)
    .with_signing(
      SigningOptions::new()
        .with_vault_address(address!("0x3333333333333333333333333333333333333333"))
        .with_expires_after(1_700_000_099_000),
    );

  let merged = CliOptions::from_layers(Some(file), Some(env), cli);
  let resolved = merged.resolve().unwrap();

  // Network: env ("mainnet") > file ("testnet")
  assert_eq!(resolved.client().network(), Network::Mainnet);
  // Info URL: file explicit info_url kept (env/cli didn't set info_url)
  assert_eq!(
    resolved.client().endpoints().info_url().as_str(),
    "https://file-info.example/info"
  );
  // Exchange URL: CLI override wins
  assert_eq!(
    resolved.client().endpoints().exchange_url().as_str(),
    "https://cli-exec.example/exchange"
  );
  // Explorer URL: derived from env base_url (> file base_url)
  assert_eq!(
    resolved.client().endpoints().explorer_url().as_str(),
    "https://env-node.example/explorer"
  );
  // Headers: CLI `X-Tenant` overrides file `x-tenant` case-insensitively; file `x-region` preserved!
  assert_eq!(
    resolved.client().default_headers().get("x-tenant").unwrap(),
    "from-cli"
  );
  assert_eq!(
    resolved.client().default_headers().get("x-region").unwrap(),
    "from-file"
  );
  assert_eq!(
    resolved
      .client()
      .default_headers()
      .get("authorization")
      .unwrap(),
    "Bearer env-token"
  );
  // Durations: timeout from env (6s), connect_timeout from CLI (900ms)
  assert_eq!(resolved.client().timeout(), Some(Duration::from_secs(6)));
  assert_eq!(
    resolved.client().connect_timeout(),
    Some(Duration::from_millis(900))
  );
  // User-Agent from file preserved
  assert_eq!(resolved.client().user_agent(), Some("ua-file/1.0"));
  // Output: CLI Pretty > file Compact
  assert_eq!(resolved.output(), OutputFormat::Pretty);

  // Signing: CLI `expires_after` cleanly supersedes file `expires_in`!
  let signing = resolved.resolve_signing(1_700_000_000_000).unwrap();
  assert_eq!(signing.nonce(), 1_700_000_000_000);
  assert_eq!(
    signing.vault_address(),
    Some(address!("0x3333333333333333333333333333333333333333"))
  );
  assert_eq!(signing.expires_after(), Some(1_700_000_099_000));
  assert!(!signing.is_dry_run());
}

#[test]
fn deterministic_defaults_and_relative_expires_in_resolution() {
  let resolved = CliOptions::new().resolve().unwrap();
  assert_eq!(resolved.client().network(), Network::Mainnet);
  assert_eq!(resolved.output(), OutputFormat::Pretty);
  assert_eq!(resolved.client().timeout(), None);

  let with_ttl = CliOptions::new()
    .with_signing(
      SigningOptions::new()
        .with_private_key("0x0123456789012345678901234567890123456789012345678901234567890123")
        .with_expires_in(Duration::from_secs(30)),
    )
    .resolve()
    .unwrap();
  let ctx = with_ttl.resolve_signing(1_700_000_000_000).unwrap();
  assert_eq!(ctx.expires_after(), Some(1_700_000_030_000));

  // Zero expires_in rejected at resolve time
  let zero_ttl = CliOptions::new()
    .with_signing(SigningOptions::new().with_expires_in(Duration::ZERO))
    .resolve()
    .unwrap_err();
  assert!(zero_ttl.is_zero_expires_in());

  // Simultaneous expires_after + expires_in rejected at resolve time
  let conflict = CliOptions::new()
    .with_signing(
      SigningOptions::new()
        .with_expires_after(1_700_000_030_000)
        .with_expires_in(Duration::from_secs(30)),
    )
    .resolve()
    .unwrap_err();
  assert!(conflict.is_conflicting_expiration());
}
