//! Error types produced by the `hypercurl` CLI.

use crate::{
  http::{ClientError, ClientOptionsError},
  signing::SigningError,
};
use derive_more::IsVariant;
use smol_str::SmolStr;

/// Error returned when parsing arguments, resolving client options, signing actions,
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

  /// An invalid `-H/--header` value was provided (expected `Name: Value`).
  #[error("invalid header `{0}`: expected `Name: Value`")]
  InvalidHeaderFormat(SmolStr),

  /// A required `--private-key` / `HYPERCURL_PRIVATE_KEY` credential was omitted.
  #[error("missing private key: pass --private-key or set HYPERCURL_PRIVATE_KEY")]
  MissingPrivateKey,

  /// A CLI flag combination was invalid or incomplete.
  #[error("{0}")]
  InvalidArgument(SmolStr),

  /// Reading a `@file` JSON input or writing CLI output failed.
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
