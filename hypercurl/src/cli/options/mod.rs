//! Four-stage CLI configuration pipeline (`raw` -> `merged` -> `resolved` -> `consumer`)
//! with explicit `CLI > environment > file > deterministic default` precedence and
//! `jiff::fmt::friendly` duration support.

// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use core::{fmt, str::FromStr, time::Duration};
use std::{collections::BTreeMap, fs, path::Path};

use alloy_primitives::Address;
use clap::ValueEnum;
use jiff::fmt::friendly::{Designator, SpanParser, SpanPrinter};
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Utf8Bytes,
  cli::error::{CliError, InvalidEnvVarError, ParseDurationError},
  http::{Client, ClientOptions, Network, ResolvedClientOptions},
  signing::LocalSigner,
};

/// Environment variable naming an optional JSON configuration file path.
pub const ENV_CONFIG: &str = "HYPERCURL_CONFIG";
/// Environment variable selecting the target Hyperliquid network (`mainnet` or `testnet`).
pub const ENV_NETWORK: &str = "HYPERCURL_NETWORK";
/// Environment variable setting a private HyperCore node base URL.
pub const ENV_BASE_URL: &str = "HYPERCURL_BASE_URL";
/// Environment variable overriding the `/info` endpoint URL.
pub const ENV_INFO_URL: &str = "HYPERCURL_INFO_URL";
/// Environment variable overriding the `/exchange` endpoint URL.
pub const ENV_EXCHANGE_URL: &str = "HYPERCURL_EXCHANGE_URL";
/// Environment variable overriding the `/explorer` RPC endpoint URL.
pub const ENV_EXPLORER_URL: &str = "HYPERCURL_EXPLORER_URL";
/// Environment variable overriding the `/ws` endpoint URL.
pub const ENV_WS_URL: &str = "HYPERCURL_WS_URL";
/// Environment variable setting an `Authorization: Bearer <token>` default header.
pub const ENV_BEARER_TOKEN: &str = "HYPERCURL_BEARER_TOKEN";
/// Environment variable setting the per-request timeout in friendly duration format (e.g. `5s`).
pub const ENV_TIMEOUT: &str = "HYPERCURL_TIMEOUT";
/// Environment variable setting the connect timeout in friendly duration format (e.g. `1500ms`).
pub const ENV_CONNECT_TIMEOUT: &str = "HYPERCURL_CONNECT_TIMEOUT";
/// Environment variable setting a custom `User-Agent` header.
pub const ENV_USER_AGENT: &str = "HYPERCURL_USER_AGENT";
/// Environment variable selecting JSON output formatting (`pretty` or `compact`).
pub const ENV_OUTPUT: &str = "HYPERCURL_OUTPUT";
/// Environment variable providing the secp256k1 private key hex string for `/exchange` signing.
pub const ENV_PRIVATE_KEY: &str = "HYPERCURL_PRIVATE_KEY";
/// Environment variable setting a default vault/sub-account address for L1 `/exchange` actions.
pub const ENV_VAULT_ADDRESS: &str = "HYPERCURL_VAULT_ADDRESS";
/// Environment variable setting a relative expiration duration in friendly format (e.g. `30s`).
pub const ENV_EXPIRES_IN: &str = "HYPERCURL_EXPIRES_IN";

/// All environment variable keys recognized by [`CliEnvOptions`].
pub const ALL_ENV_KEYS: &[&str] = &[
  ENV_CONFIG,
  ENV_NETWORK,
  ENV_BASE_URL,
  ENV_INFO_URL,
  ENV_EXCHANGE_URL,
  ENV_EXPLORER_URL,
  ENV_WS_URL,
  ENV_BEARER_TOKEN,
  ENV_TIMEOUT,
  ENV_CONNECT_TIMEOUT,
  ENV_USER_AGENT,
  ENV_OUTPUT,
  ENV_PRIVATE_KEY,
  ENV_VAULT_ADDRESS,
  ENV_EXPIRES_IN,
];

/// Non-negative [`Duration`] parsed and formatted using [`jiff::fmt::friendly`] (e.g. `5s`,
/// `250ms`, `1m 30s`, `1.5s`), eliminating raw `-ms` flag and config suffixes.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(
  view = copy,
  new(const, attrs(inline)),
  get(const, attrs(inline)),
  into(const, attrs(inline))
)]
#[repr(transparent)]
pub struct FriendlyDuration(
  /// The inner [`Duration`].
  #[view(rename = duration, get(rename = as_duration), into(rename = into_duration))]
  Duration,
);

impl From<Duration> for FriendlyDuration {
  #[inline(always)]
  fn from(duration: Duration) -> Self {
    Self(duration)
  }
}

impl From<FriendlyDuration> for Duration {
  #[inline(always)]
  fn from(duration: FriendlyDuration) -> Self {
    duration.0
  }
}

impl fmt::Display for FriendlyDuration {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    static PRINTER: SpanPrinter = SpanPrinter::new().designator(Designator::Compact);
    f.write_str(&PRINTER.unsigned_duration_to_string(&self.0))
  }
}

impl FromStr for FriendlyDuration {
  type Err = ParseDurationError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    static PARSER: SpanParser = SpanParser::new();
    let trimmed = s.trim();
    if trimmed.is_empty() {
      return Err(ParseDurationError::new(s, "duration must not be empty"));
    }
    PARSER
      .parse_unsigned_duration(trimmed)
      .map(Self)
      .map_err(|err| ParseDurationError::new(s, crate::cli::utf8_from_string(err.to_string())))
  }
}

/// Output JSON formatting mode shared across CLI flags, environment variables, and config files.
#[derive(
  Debug, Copy, Clone, Default, PartialEq, Eq, Hash, ValueEnum, Serialize, Deserialize, View,
)]
#[view(
  view = copy,
  as_str(attrs(inline)),
  display,
  rename_all = "lowercase",
  is(attrs(inline))
)]
#[serde(rename_all = "camelCase")]
pub enum OutputFormat {
  /// Indented human-readable JSON (deterministic default).
  #[default]
  Pretty,
  /// Single-line compact JSON suitable for piping to `jq` or scripts.
  Compact,
}

impl FromStr for OutputFormat {
  type Err = Utf8Bytes;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    match s.trim().to_ascii_lowercase().as_str() {
      "pretty" => Ok(Self::Pretty),
      "compact" => Ok(Self::Compact),
      _ => Err(Utf8Bytes::from_static("expected `pretty` or `compact`")),
    }
  }
}

/// Parses a `Name: Value` CLI header specification without retaining secret values in errors.
pub fn parse_header_pair(raw: &str) -> Result<(&str, &str), CliError> {
  let Some((name, value)) = raw.split_once(':') else {
    return Err(CliError::InvalidHeaderFormat);
  };
  let name = name.trim();
  let value = value.trim();
  if name.is_empty() {
    return Err(CliError::InvalidHeaderFormat);
  }
  Ok((name, value))
}

/// Parses a [`Network`] from a string (`"mainnet"` or `"testnet"`, case-insensitive).
fn parse_network_str(raw: &str) -> Result<Network, &'static str> {
  match raw.trim().to_ascii_lowercase().as_str() {
    "mainnet" => Ok(Network::Mainnet),
    "testnet" => Ok(Network::Testnet),
    _ => Err("expected `mainnet` or `testnet`"),
  }
}

/// Stage 1A: Raw configuration loaded from an optional JSON config file (`--config` /
/// `HYPERCURL_CONFIG`).
///
/// Every field preserves explicit presence via `Option<T>` so omitted keys fall through to lower
/// layers rather than silently overwriting defaults. Durations (`timeout`, `connectTimeout`,
/// `expiresIn`) use `jiff::fmt::friendly` compact formatting (e.g., `"5s"`, `"1500ms"`, `"1m 30s"`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, View)]
#[view(get(const, attrs(inline)))]
#[serde(rename_all = "camelCase")]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CliFileOptions {
  /// The configured network override, if present in the file.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  network: Option<Network>,
  /// The configured shared private-node base URL, if present.
  #[view(get(const = false))]
  #[serde(default, skip_serializing_if = "Option::is_none")]
  base_url: Option<Utf8Bytes>,
  /// The configured `/info` endpoint URL override, if present.
  #[view(get(const = false))]
  #[serde(default, skip_serializing_if = "Option::is_none")]
  info_url: Option<Utf8Bytes>,
  /// The configured `/exchange` endpoint URL override, if present.
  #[view(get(const = false))]
  #[serde(default, skip_serializing_if = "Option::is_none")]
  exchange_url: Option<Utf8Bytes>,
  /// The configured `/explorer` endpoint URL override, if present.
  #[view(get(const = false))]
  #[serde(default, skip_serializing_if = "Option::is_none")]
  explorer_url: Option<Utf8Bytes>,
  /// The configured `/ws` endpoint URL override, if present.
  #[view(get(const = false))]
  #[serde(default, skip_serializing_if = "Option::is_none")]
  ws_url: Option<Utf8Bytes>,
  /// The configured custom headers map.
  #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
  headers: BTreeMap<Utf8Bytes, Utf8Bytes>,
  /// The configured per-request timeout, if present.
  #[serde(
    default,
    with = "jiff::fmt::serde::unsigned_duration::friendly::compact::optional",
    skip_serializing_if = "Option::is_none"
  )]
  timeout: Option<Duration>,
  /// The configured connection timeout, if present.
  #[serde(
    default,
    with = "jiff::fmt::serde::unsigned_duration::friendly::compact::optional",
    skip_serializing_if = "Option::is_none"
  )]
  connect_timeout: Option<Duration>,
  /// The configured `User-Agent`, if present.
  #[view(get(const = false))]
  #[serde(default, skip_serializing_if = "Option::is_none")]
  user_agent: Option<Utf8Bytes>,
  /// The configured output format, if present.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  output: Option<OutputFormat>,
  /// The configured default vault address, if present.
  #[view(get(by = copy))]
  #[serde(default, skip_serializing_if = "Option::is_none")]
  vault_address: Option<Address>,
  /// The configured relative expiration duration, if present.
  #[serde(
    default,
    with = "jiff::fmt::serde::unsigned_duration::friendly::compact::optional",
    skip_serializing_if = "Option::is_none"
  )]
  expires_in: Option<Duration>,
}

impl CliFileOptions {
  /// Creates empty config-file options (every field omitted).
  #[inline]
  pub fn new() -> Self {
    Self::default()
  }

  /// Loads and parses a JSON config file from `path`.
  pub fn from_json_file(path: impl AsRef<Path>) -> Result<Self, CliError> {
    let text = fs::read_to_string(path)?;
    Self::from_json_str(&text)
  }

  /// Parses [`CliFileOptions`] from a JSON string.
  pub fn from_json_str(json: &str) -> Result<Self, CliError> {
    Ok(serde_json::from_str(json)?)
  }

  /// Converts this raw config-file layer into a [`CliOptions`] overlay.
  pub fn into_options(self) -> CliOptions {
    CliOptions {
      network: self.network,
      base_url: self.base_url,
      info_url: self.info_url,
      exchange_url: self.exchange_url,
      explorer_url: self.explorer_url,
      ws_url: self.ws_url,
      headers: self.headers,
      bearer_token: None,
      timeout: self.timeout,
      connect_timeout: self.connect_timeout,
      user_agent: self.user_agent,
      output: self.output,
      signing: SigningOptions {
        private_key: None,
        nonce: None,
        vault_address: self.vault_address,
        expires_after: None,
        expires_in: self.expires_in,
        dry_run: None,
      },
    }
  }
}

/// Stage 1B: Raw configuration parsed from `HYPERCURL_*` environment variables.
///
/// Built through [`from_lookup`](Self::from_lookup) so parallel unit tests can exercise every
/// environment override without mutating process-global state. Redacts sensitive tokens and
/// private keys in [`fmt::Debug`].
#[derive(Clone, Default, PartialEq, Eq, View)]
#[view(skip(get))]
pub struct CliEnvOptions {
  /// The config file path specified via `HYPERCURL_CONFIG`, if present.
  #[view(get(attrs(inline)))]
  config_path: Option<Utf8Bytes>,
  network: Option<Network>,
  base_url: Option<Utf8Bytes>,
  info_url: Option<Utf8Bytes>,
  exchange_url: Option<Utf8Bytes>,
  explorer_url: Option<Utf8Bytes>,
  ws_url: Option<Utf8Bytes>,
  bearer_token: Option<Utf8Bytes>,
  timeout: Option<Duration>,
  connect_timeout: Option<Duration>,
  user_agent: Option<Utf8Bytes>,
  output: Option<OutputFormat>,
  private_key: Option<Utf8Bytes>,
  vault_address: Option<Address>,
  expires_in: Option<Duration>,
}

impl fmt::Debug for CliEnvOptions {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("CliEnvOptions")
      .field("config_path", &self.config_path)
      .field("network", &self.network)
      .field("base_url", &self.base_url)
      .field("info_url", &self.info_url)
      .field("exchange_url", &self.exchange_url)
      .field("explorer_url", &self.explorer_url)
      .field("ws_url", &self.ws_url)
      .field(
        "bearer_token",
        &self.bearer_token.as_ref().map(|_| "<redacted>"),
      )
      .field("timeout", &self.timeout)
      .field("connect_timeout", &self.connect_timeout)
      .field("user_agent", &self.user_agent)
      .field("output", &self.output)
      .field(
        "private_key",
        &self.private_key.as_ref().map(|_| "<redacted>"),
      )
      .field("vault_address", &self.vault_address)
      .field("expires_in", &self.expires_in)
      .finish()
  }
}

impl CliEnvOptions {
  /// Creates empty environment options (all fields unset).
  #[inline]
  pub fn new() -> Self {
    Self::default()
  }

  /// Reads all `HYPERCURL_*` variables from the current process environment.
  pub fn from_process_env() -> Result<Self, CliError> {
    Self::from_lookup(|key| std::env::var(key).ok())
  }

  /// Parses all `HYPERCURL_*` variables using an injected lookup closure (pure & test-safe).
  pub fn from_lookup<F>(lookup: F) -> Result<Self, CliError>
  where
    F: Fn(&str) -> Option<String>,
  {
    let non_empty = |key: &'static str| -> Option<String> {
      lookup(key).and_then(|v| {
        let trimmed = v.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
      })
    };

    let network = match non_empty(ENV_NETWORK) {
      Some(v) => {
        Some(parse_network_str(&v).map_err(|reason| InvalidEnvVarError::new(ENV_NETWORK, reason))?)
      }
      None => None,
    };

    let timeout = match non_empty(ENV_TIMEOUT) {
      Some(v) => Some(
        v.parse::<FriendlyDuration>()
          .map_err(|err| {
            InvalidEnvVarError::new(ENV_TIMEOUT, Utf8Bytes::copy_from_str(err.reason()))
          })?
          .into_duration(),
      ),
      None => None,
    };

    let connect_timeout = match non_empty(ENV_CONNECT_TIMEOUT) {
      Some(v) => Some(
        v.parse::<FriendlyDuration>()
          .map_err(|err| {
            InvalidEnvVarError::new(ENV_CONNECT_TIMEOUT, Utf8Bytes::copy_from_str(err.reason()))
          })?
          .into_duration(),
      ),
      None => None,
    };

    let output = match non_empty(ENV_OUTPUT) {
      Some(v) => Some(
        v.parse::<OutputFormat>()
          .map_err(|reason| InvalidEnvVarError::new(ENV_OUTPUT, reason))?,
      ),
      None => None,
    };

    let vault_address = match non_empty(ENV_VAULT_ADDRESS) {
      Some(v) => Some(
        v.parse::<Address>()
          .map_err(|_| InvalidEnvVarError::new(ENV_VAULT_ADDRESS, "expected 0x EVM address"))?,
      ),
      None => None,
    };

    let expires_in = match non_empty(ENV_EXPIRES_IN) {
      Some(v) => Some(
        v.parse::<FriendlyDuration>()
          .map_err(|err| {
            InvalidEnvVarError::new(ENV_EXPIRES_IN, Utf8Bytes::copy_from_str(err.reason()))
          })?
          .into_duration(),
      ),
      None => None,
    };

    Ok(Self {
      config_path: non_empty(ENV_CONFIG).map(crate::cli::utf8_from_string),
      network,
      base_url: non_empty(ENV_BASE_URL).map(crate::cli::utf8_from_string),
      info_url: non_empty(ENV_INFO_URL).map(crate::cli::utf8_from_string),
      exchange_url: non_empty(ENV_EXCHANGE_URL).map(crate::cli::utf8_from_string),
      explorer_url: non_empty(ENV_EXPLORER_URL).map(crate::cli::utf8_from_string),
      ws_url: non_empty(ENV_WS_URL).map(crate::cli::utf8_from_string),
      bearer_token: non_empty(ENV_BEARER_TOKEN).map(crate::cli::utf8_from_string),
      timeout,
      connect_timeout,
      user_agent: non_empty(ENV_USER_AGENT).map(crate::cli::utf8_from_string),
      output,
      private_key: non_empty(ENV_PRIVATE_KEY).map(crate::cli::utf8_from_string),
      vault_address,
      expires_in,
    })
  }

  /// Converts this raw environment layer into a [`CliOptions`] overlay.
  pub fn into_options(self) -> CliOptions {
    CliOptions {
      network: self.network,
      base_url: self.base_url,
      info_url: self.info_url,
      exchange_url: self.exchange_url,
      explorer_url: self.explorer_url,
      ws_url: self.ws_url,
      headers: BTreeMap::new(),
      bearer_token: self.bearer_token,
      timeout: self.timeout,
      connect_timeout: self.connect_timeout,
      user_agent: self.user_agent,
      output: self.output,
      signing: SigningOptions {
        private_key: self.private_key,
        nonce: None,
        vault_address: self.vault_address,
        expires_after: None,
        expires_in: self.expires_in,
        dry_run: None,
      },
    }
  }
}

/// Composable signing options (merged across file, environment, and CLI layers).
///
/// Redacts `private_key` in [`fmt::Debug`].
#[derive(Clone, Default, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
pub struct SigningOptions {
  /// The hex-encoded secp256k1 private key.
  #[view(skip(get), option, skip(ref, ref_mut), with(into, attrs(inline)))]
  private_key: Option<Utf8Bytes>,
  /// The explicit millisecond nonce, if set.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  nonce: Option<u64>,
  /// The configured vault address, if set.
  #[view(get(by = copy), option, skip(ref, ref_mut), with(const, attrs(inline)))]
  vault_address: Option<Address>,
  /// The explicit expiration timestamp, if set.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  expires_after: Option<u64>,
  /// The relative expiration duration, if set.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  expires_in: Option<Duration>,
  /// Whether dry-run mode was explicitly set.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  dry_run: Option<bool>,
}

impl fmt::Debug for SigningOptions {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("SigningOptions")
      .field(
        "private_key",
        &self.private_key.as_ref().map(|_| "<redacted>"),
      )
      .field("nonce", &self.nonce)
      .field("vault_address", &self.vault_address)
      .field("expires_after", &self.expires_after)
      .field("expires_in", &self.expires_in)
      .field("dry_run", &self.dry_run)
      .finish()
  }
}

impl SigningOptions {
  /// Creates empty signing options.
  #[inline]
  pub fn new() -> Self {
    Self::default()
  }

  /// Returns `true` if a private key is configured (without exposing the key itself).
  #[inline(always)]
  pub const fn has_private_key(&self) -> bool {
    self.private_key.is_some()
  }

  /// Merges `overlay` onto `self`, letting explicitly present fields in `overlay` win.
  ///
  /// When `overlay` sets `expires_after`, any lower-layer `expires_in` is cleared (and vice
  /// versa) so a CLI override cleanly supersedes a config-file/env expiration mode.
  #[must_use]
  pub fn merge(self, overlay: Self) -> Self {
    let (expires_after, expires_in) = match (overlay.expires_after, overlay.expires_in) {
      (Some(after), Some(in_dur)) => (Some(after), Some(in_dur)),
      (Some(after), None) => (Some(after), None),
      (None, Some(in_dur)) => (None, Some(in_dur)),
      (None, None) => (self.expires_after, self.expires_in),
    };
    Self {
      private_key: overlay.private_key.or(self.private_key),
      nonce: overlay.nonce.or(self.nonce),
      vault_address: overlay.vault_address.or(self.vault_address),
      expires_after,
      expires_in,
      dry_run: overlay.dry_run.or(self.dry_run),
    }
  }
}

/// Stage 2: Merged CLI options before runtime validation and resolution.
///
/// Precedence in [`from_layers`](Self::from_layers) (highest to lowest):
/// `CLI > environment > config file > deterministic default`.
///
/// Redacts `bearer_token` and nested signing `private_key` in [`fmt::Debug`].
#[derive(Clone, Default, PartialEq, Eq, View)]
#[view(skip(get))]
pub struct CliOptions {
  /// The target [`Network`].
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  network: Option<Network>,
  /// The shared private-node base URL.
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  base_url: Option<Utf8Bytes>,
  /// The explicit `/info` URL override.
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  info_url: Option<Utf8Bytes>,
  /// The explicit `/exchange` URL override.
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  exchange_url: Option<Utf8Bytes>,
  /// The explicit `/explorer` URL override.
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  explorer_url: Option<Utf8Bytes>,
  /// The explicit `/ws` URL override.
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  ws_url: Option<Utf8Bytes>,
  headers: BTreeMap<Utf8Bytes, Utf8Bytes>,
  /// The `Authorization: Bearer <token>` credential.
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  bearer_token: Option<Utf8Bytes>,
  /// The per-request timeout.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  timeout: Option<Duration>,
  /// The connection timeout.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  connect_timeout: Option<Duration>,
  /// The custom `User-Agent` header value.
  #[view(option, skip(ref, ref_mut), with(into, attrs(inline)))]
  user_agent: Option<Utf8Bytes>,
  /// The output JSON formatting mode.
  #[view(option, skip(ref, ref_mut), with(const, attrs(inline)))]
  output: Option<OutputFormat>,
  /// The merged [`SigningOptions`].
  #[view(get(const, attrs(inline)), with(attrs(inline)))]
  signing: SigningOptions,
}

impl fmt::Debug for CliOptions {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("CliOptions")
      .field("network", &self.network)
      .field("base_url", &self.base_url)
      .field("info_url", &self.info_url)
      .field("exchange_url", &self.exchange_url)
      .field("explorer_url", &self.explorer_url)
      .field("ws_url", &self.ws_url)
      .field("headers_count", &self.headers.len())
      .field(
        "bearer_token",
        &self.bearer_token.as_ref().map(|_| "<redacted>"),
      )
      .field("timeout", &self.timeout)
      .field("connect_timeout", &self.connect_timeout)
      .field("user_agent", &self.user_agent)
      .field("output", &self.output)
      .field("signing", &self.signing)
      .finish()
  }
}

impl CliOptions {
  /// Creates deterministic empty CLI options (same as [`Default::default`]).
  #[inline]
  pub fn new() -> Self {
    Self::default()
  }

  /// Composes raw layers in deterministic precedence order:
  /// `CLI > environment > config file > deterministic default`.
  pub fn from_layers(file: Option<CliFileOptions>, env: Option<CliEnvOptions>, cli: Self) -> Self {
    let mut merged = Self::new();
    if let Some(file) = file {
      merged = merged.merge(file.into_options());
    }
    if let Some(env) = env {
      merged = merged.merge(env.into_options());
    }
    merged.merge(cli)
  }

  /// Merges `overlay` on top of `self`, letting present fields in `overlay` take precedence.
  ///
  /// HTTP headers are merged case-insensitively by header name so higher-precedence layers
  /// override matching headers without discarding unrelated lower-layer headers.
  #[must_use]
  pub fn merge(self, overlay: Self) -> Self {
    let mut headers = self.headers;
    for (name, value) in overlay.headers {
      let existing_key = headers
        .keys()
        .find(|k| k.eq_ignore_ascii_case(name.as_str()))
        .cloned();
      if let Some(prev) = existing_key {
        headers.remove(&prev);
      }
      headers.insert(name, value);
    }

    Self {
      network: overlay.network.or(self.network),
      base_url: overlay.base_url.or(self.base_url),
      info_url: overlay.info_url.or(self.info_url),
      exchange_url: overlay.exchange_url.or(self.exchange_url),
      explorer_url: overlay.explorer_url.or(self.explorer_url),
      ws_url: overlay.ws_url.or(self.ws_url),
      headers,
      bearer_token: overlay.bearer_token.or(self.bearer_token),
      timeout: overlay.timeout.or(self.timeout),
      connect_timeout: overlay.connect_timeout.or(self.connect_timeout),
      user_agent: overlay.user_agent.or(self.user_agent),
      output: overlay.output.or(self.output),
      signing: self.signing.merge(overlay.signing),
    }
  }

  /// Inserts a default HTTP header entry.
  #[must_use]
  #[inline]
  pub fn with_header(mut self, name: impl Into<Utf8Bytes>, value: impl Into<Utf8Bytes>) -> Self {
    let name = name.into();
    let existing = self
      .headers
      .keys()
      .find(|k| k.eq_ignore_ascii_case(name.as_str()))
      .cloned();
    if let Some(prev) = existing {
      self.headers.remove(&prev);
    }
    self.headers.insert(name, value.into());
    self
  }

  /// Converts merged options into raw [`ClientOptions`].
  pub fn to_client_options(&self) -> Result<ClientOptions, CliError> {
    let mut opts = ClientOptions::new().with_network(self.network.unwrap_or_default());
    if let Some(base) = &self.base_url {
      opts = opts.with_base_url(base.as_str());
    }
    if let Some(info_url) = &self.info_url {
      opts = opts.with_info_url(info_url.as_str());
    }
    if let Some(exchange_url) = &self.exchange_url {
      opts = opts.with_exchange_url(exchange_url.as_str());
    }
    if let Some(explorer_url) = &self.explorer_url {
      opts = opts.with_explorer_url(explorer_url.as_str());
    }
    if let Some(ws_url) = &self.ws_url {
      opts = opts.with_ws_url(ws_url.as_str());
    }
    if let Some(token) = &self.bearer_token {
      opts = opts.try_with_bearer_token(token.as_str())?;
    }
    for (name, value) in &self.headers {
      opts = opts.try_with_header(name.as_str(), value.as_str())?;
    }
    if let Some(timeout) = self.timeout {
      opts = opts.with_timeout(timeout);
    }
    if let Some(connect_timeout) = self.connect_timeout {
      opts = opts.with_connect_timeout(connect_timeout);
    }
    if let Some(ua) = &self.user_agent {
      opts = opts.with_user_agent(ua.clone());
    }
    Ok(opts)
  }

  /// Validates and resolves merged options into [`ResolvedCliOptions`] without reading the
  /// wall-clock or process environment.
  pub fn resolve(&self) -> Result<ResolvedCliOptions, CliError> {
    if self.signing.expires_after.is_some() && self.signing.expires_in.is_some() {
      return Err(CliError::ConflictingExpiration);
    }
    if matches!(self.signing.expires_in, Some(d) if d.is_zero()) {
      return Err(CliError::ZeroExpiresIn);
    }

    let client = self.to_client_options()?.resolve()?;
    Ok(ResolvedCliOptions {
      client,
      output: self.output.unwrap_or_default(),
      signing: self.signing.clone(),
    })
  }
}

/// Stage 3: Validated CLI configuration produced by [`CliOptions::resolve`].
#[derive(Debug, Clone, View)]
#[view(get(const, attrs(inline)))]
pub struct ResolvedCliOptions {
  /// The validated [`ResolvedClientOptions`].
  client: ResolvedClientOptions,
  /// The resolved JSON [`OutputFormat`].
  output: OutputFormat,
  /// The validated [`SigningOptions`].
  signing: SigningOptions,
}

impl ResolvedCliOptions {
  /// Stage 4: Builds a synchronous HTTP [`Client`] from this resolved configuration.
  #[inline]
  pub fn build_client(&self) -> Client<(), crate::http::Url> {
    Client::from_resolved_options(self.client.clone())
  }

  /// Resolves the [`LocalSigner`] without requiring a timestamp (for `exchange address`).
  pub fn resolve_signer(&self) -> Result<LocalSigner, CliError> {
    let key = self
      .signing
      .private_key
      .as_deref()
      .ok_or(CliError::MissingPrivateKey)?;
    Ok(LocalSigner::from_hex_str(key)?)
  }

  /// Resolves signing credentials, nonce, and expiration deterministically against `now_ms`.
  pub fn resolve_signing(&self, now_ms: u64) -> Result<ResolvedSigningContext, CliError> {
    let signer = self.resolve_signer()?;
    let nonce = self.signing.nonce.unwrap_or(now_ms);
    let expires_after = match (self.signing.expires_after, self.signing.expires_in) {
      (Some(_), Some(_)) => return Err(CliError::ConflictingExpiration),
      (Some(ts), None) => Some(ts),
      (None, Some(dur)) => {
        if dur.is_zero() {
          return Err(CliError::ZeroExpiresIn);
        }
        let delta_ms = u64::try_from(dur.as_millis()).unwrap_or(u64::MAX);
        Some(now_ms.saturating_add(delta_ms))
      }
      (None, None) => None,
    };

    Ok(ResolvedSigningContext {
      signer,
      nonce,
      vault_address: self.signing.vault_address,
      expires_after,
      dry_run: self.signing.dry_run.unwrap_or(false),
    })
  }
}

/// Stage 3B / 4: Runtime-resolved signing context ready to sign `/exchange` actions.
#[derive(Debug, Clone, View)]
#[view(get(const, attrs(inline)))]
pub struct ResolvedSigningContext {
  /// The resolved [`LocalSigner`].
  signer: LocalSigner,
  /// The resolved millisecond nonce.
  nonce: u64,
  /// The optional vault/sub-account address.
  #[view(get(by = copy))]
  vault_address: Option<Address>,
  /// The resolved expiration timestamp in Unix milliseconds, if configured.
  expires_after: Option<u64>,
  /// Whether `--dry-run` is active.
  #[view(get(rename = is_dry_run))]
  dry_run: bool,
}

#[cfg(test)]
mod tests;
