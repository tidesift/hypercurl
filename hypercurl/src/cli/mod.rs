use std::io::{self, Write};

use clap::Parser;

/// Clap command-line argument definitions and options resolution.
pub mod args;
/// Error types produced by the `hypercurl` CLI.
pub mod error;
/// Command execution engine for the `hypercurl` CLI.
pub mod exec;

pub use args::{
  Cli, Command, ExchangeCommand, ExchangeSubcommand, ExplorerCommand, ExplorerSubcommand,
  GlobalArgs, InfoCommand, InfoSubcommand, NetworkArg, OutputFormat, SigningArgs,
};
pub use error::CliError;
pub use exec::execute;

/// Parses process arguments from `std::env::args_os()` and executes the CLI writing to stdout.
pub fn run() -> Result<(), CliError> {
  let cli = Cli::parse();
  let stdout = io::stdout();
  let mut handle = stdout.lock();
  execute(&cli, &mut handle)
}

/// Parses an explicit argument iterator and executes the CLI writing to `out`.
pub fn run_from<I, T, W>(itr: I, out: &mut W) -> Result<(), CliError>
where
  I: IntoIterator<Item = T>,
  T: Into<std::ffi::OsString> + Clone,
  W: Write,
{
  let cli = Cli::try_parse_from(itr)
    .map_err(|err| CliError::InvalidArgument(smol_str::SmolStr::new(err.to_string())))?;
  execute(&cli, out)
}
