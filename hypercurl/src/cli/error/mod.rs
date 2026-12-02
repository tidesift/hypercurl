//! Error types produced by the `hypercurl` CLI.

use derive_more::IsVariant;
use smol_str::SmolStr;

use crate::{
  http::{ClientError, ClientOptionsError},
  signing::SigningError,
};

/// Maximum number of characters preserved in user-input parse diagnostics.
pub(crate) const MAX_DIAGNOSTIC_CHARS: usize = 64;

/// Safely truncates untrusted input for bounded parse error diagnostics.
pub(crate) fn truncate_for_diagnostic(input: &str) -> SmolStr {
  let trimmed = input.trim();
  let mut chars = trimmed.chars();
  let prefix: String = chars.by_ref().take(MAX_DIAGNOSTIC_CHARS).collect();
  if chars.next().is_some() {
    SmolStr::new(format!("{prefix}..."))
  } else {
    SmolStr::new(prefix)
  }
}

/// Bounded error returned when parsing a friendly duration (e.g. `"5s"`, `"1500ms"`, `"1m 30s"`).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
  "invalid duration `{input}`: expected a friendly non-negative duration such as `5s`, `250ms`, or `1m 30s` ({reason})"
)]
pub struct ParseDurationError {
  input: SmolStr,
  reason: SmolStr,
}

impl ParseDurationError {
  /// Creates a bounded duration parse error.
  #[inline]
  pub(crate) fn new(raw: &str, reason: impl Into<SmolStr>) -> Self {
    Self {
      input: truncate_for_diagnostic(raw),
      reason: reason.into(),
    }
  }

  /// Returns the safely truncated input that failed to parse.
  #[inline(always)]
  pub fn input(&self) -> &str {
    self.input.as_str()
  }

  /// Returns the parser failure reason.
  #[inline(always)]
  pub fn reason(&self) -> &str {
    self.reason.as_str()
  }
}

/// Structured error returned when an environment variable contains an invalid value.
///
/// Intentionally omits the raw environment value so secrets are never echoed into diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid environment variable `{key}`: {reason}")]
pub struct InvalidEnvVarError {
  key: &'static str,
  reason: SmolStr,
}

impl InvalidEnvVarError {
  /// Creates a new environment variable validation error without retaining the raw value.
  #[inline]
  pub(crate) fn new(key: &'static str, reason: impl Into<SmolStr>) -> Self {
    Self {
      key,
      reason: reason.into(),
    }
  }

  /// Returns the offending environment variable name.
  #[inline(always)]
  pub const fn key(&self) -> &'static str {
    self.key
  }

  /// Returns the non-sensitive validation error description.
  #[inline(always)]
  pub fn reason(&self) -> &str {
    self.reason.as_str()
  }
}

/// Error returned when parsing arguments, loading or merging options, signing actions,
/// or executing Hyperliquid Core API requests via the CLI.
#[derive(Debug, thiserror::Error, IsVariant)]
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
  InvalidArgument(SmolStr),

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
