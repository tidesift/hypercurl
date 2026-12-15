use std::io::{self, Write};

use clap::Parser;

/// Clap command-line argument definitions (`Stage 1C` raw CLI input).
pub mod args;
/// Error types produced by the `hypercurl` CLI.
pub mod error;
/// Command execution engine for the `hypercurl` CLI.
pub mod exec;
/// Four-stage CLI configuration pipeline (`raw` -> `merged` -> `resolved` -> `consumer`).
pub mod options;

pub use args::{
  Cli, Command, ExchangeCommand, ExchangeSubcommand, ExplorerCommand, ExplorerSubcommand,
  GlobalArgs, InfoCommand, InfoSubcommand, NetworkArg, ParseOrderLookupError, SigningArgs,
};
pub use error::{CliError, InvalidEnvVarError, ParseDurationError};
pub use exec::{execute, execute_with_layers};
pub use options::{
  ALL_ENV_KEYS, CliEnvOptions, CliFileOptions, CliOptions, ENV_BASE_URL, ENV_BEARER_TOKEN,
  ENV_CONFIG, ENV_CONNECT_TIMEOUT, ENV_EXCHANGE_URL, ENV_EXPIRES_IN, ENV_EXPLORER_URL,
  ENV_INFO_URL, ENV_NETWORK, ENV_OUTPUT, ENV_PRIVATE_KEY, ENV_TIMEOUT, ENV_USER_AGENT,
  ENV_VAULT_ADDRESS, ENV_WS_URL, FriendlyDuration, OutputFormat, ResolvedCliOptions,
  ResolvedSigningContext, SigningOptions,
};

/// Parses process arguments from `std::env::args_os()` and executes the CLI writing to stdout.
pub fn run() -> Result<(), CliError> {
  let cli = Cli::parse();
  let stdout = io::stdout();
  let mut handle = stdout.lock();
  execute(&cli, &mut handle)
}

#[inline]
pub(crate) fn utf8_from_string(s: String) -> crate::Utf8Bytes {
  #[cfg(target_has_atomic = "ptr")]
  {
    crate::Utf8Bytes::from(s)
  }
  #[cfg(not(target_has_atomic = "ptr"))]
  {
    crate::Utf8Bytes::copy_from_str(&s)
  }
}

/// Parses an explicit argument iterator and executes the CLI writing to `out`.
pub fn run_from<I, T, W>(itr: I, out: &mut W) -> Result<(), CliError>
where
  I: IntoIterator<Item = T>,
  T: Into<std::ffi::OsString> + Clone,
  W: Write,
{
  let cli = Cli::try_parse_from(itr)
    .map_err(|err| CliError::InvalidArgument(utf8_from_string(err.to_string())))?;
  execute(&cli, out)
}
