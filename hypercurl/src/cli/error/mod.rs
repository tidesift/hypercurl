//! Error types produced by the `hypercurl` CLI.

use vitrina::View;

use crate::{
  Utf8Bytes,
  http::{ClientError, ClientOptionsError},
  signing::SigningError,
};

/// Maximum number of characters preserved in user-input parse diagnostics.
pub(crate) const MAX_DIAGNOSTIC_CHARS: usize = 64;

/// Safely truncates untrusted input for bounded parse error diagnostics.
pub(crate) fn truncate_for_diagnostic(input: &str) -> Utf8Bytes {
  let trimmed = input.trim();
  let mut chars = trimmed.chars();
  let prefix: String = chars.by_ref().take(MAX_DIAGNOSTIC_CHARS).collect();
  if chars.next().is_some() {
    packvec::format_utf8bytes!("{prefix}...")
  } else {
    crate::cli::utf8_from_string(prefix)
  }
}

/// Bounded error returned when parsing a friendly duration (e.g. `"5s"`, `"1500ms"`, `"1m 30s"`).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, View)]
#[view(get(attrs(inline)))]
#[error(
  "invalid duration `{input}`: expected a friendly non-negative duration such as `5s`, `250ms`, or `1m 30s` ({reason})"
)]
pub struct ParseDurationError {
  /// The safely truncated input that failed to parse.
  input: Utf8Bytes,
  /// The parser failure reason.
  reason: Utf8Bytes,
}

impl ParseDurationError {
  /// Creates a bounded duration parse error.
  #[inline]
  pub(crate) fn new(raw: &str, reason: impl Into<Utf8Bytes>) -> Self {
    Self {
      input: truncate_for_diagnostic(raw),
      reason: reason.into(),
    }
  }
}

/// Structured error returned when an environment variable contains an invalid value.
///
/// Intentionally omits the raw environment value so secrets are never echoed into diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, View)]
#[view(get(const, attrs(inline)))]
#[error("invalid environment variable `{key}`: {reason}")]
pub struct InvalidEnvVarError {
  /// The offending environment variable name.
  key: &'static str,
  /// The non-sensitive validation error description.
  #[view(get(const = false))]
  reason: Utf8Bytes,
}

impl InvalidEnvVarError {
  /// Creates a new environment variable validation error without retaining the raw value.
  #[inline]
  pub(crate) fn new(key: &'static str, reason: impl Into<Utf8Bytes>) -> Self {
    Self {
      key,
      reason: reason.into(),
    }
  }
}

/// Error returned when parsing arguments, loading or merging options, signing actions,
/// or executing Hyperliquid Core API requests via the CLI.
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)))]
#[non_exhaustive]
pub enum CliError {
  /// Resolving client or endpoint options failed.
  #[error(transparent)]
  Options(#[from] ClientOptionsError),

  /// Executing an HTTP operation against Hyperliquid failed.
  #[error(transparent)]
  Client(#[from] Box<ClientError>),

  /// Signing an `/exchange` action failed.
  #[error(transparent)]
  Signing(#[from] SigningError),

  /// An invalid `-H/--header` specification was provided (raw value omitted to avoid leaking secrets).
  #[error("invalid header specification: expected `Name: Value` with a non-empty header name")]
  InvalidHeaderFormat,

  /// An environment variable held an invalid value.
  #[error(transparent)]
  InvalidEnvVar(#[from] InvalidEnvVarError),

  /// A friendly duration flag or environment variable failed to parse.
  #[error(transparent)]
  InvalidDuration(#[from] ParseDurationError),

  /// A relative expiration duration (`--expires-in` / `expiresIn`) was zero.
  #[error("`expiresIn` must be greater than zero")]
  ZeroExpiresIn,

  /// Both absolute `--expires-after` and relative `--expires-in` were set on the same request.
  #[error("cannot specify both `--expires-after` and `--expires-in`")]
  ConflictingExpiration,

  /// A required `--private-key` / `HYPERCURL_PRIVATE_KEY` credential was omitted.
  #[error("missing private key: pass --private-key or set HYPERCURL_PRIVATE_KEY")]
  MissingPrivateKey,

  /// A CLI flag combination was invalid or incomplete.
  #[error("{0}")]
  InvalidArgument(Utf8Bytes),

  /// The exchange rejected the action or at least one item in a batch.
  #[error("exchange rejected the action or part of the batch; inspect the complete response")]
  ExchangeRejected,

  /// Reading a config/payload file or writing CLI output failed.
  #[error(transparent)]
  Io(#[from] std::io::Error),

  /// Parsing or formatting JSON input/output failed.
  #[error(transparent)]
  Json(#[from] serde_json::Error),
}

impl From<ClientError> for CliError {
  #[inline]
  fn from(err: ClientError) -> Self {
    Self::Client(Box::new(err))
  }
}
