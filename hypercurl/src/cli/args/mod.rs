//! Clap command-line argument definitions (`Stage 1C` raw CLI input).

use core::{fmt, str::FromStr};
use std::{fs, path::PathBuf};

use alloy_primitives::{Address, B128, B256};
use clap::{Args, Parser, Subcommand, ValueEnum};
use derive_more::IsVariant;
use smol_str::SmolStr;

use crate::{
  Decimal,
  cli::{
    error::{CliError, truncate_for_diagnostic},
    options::{CliOptions, FriendlyDuration, OutputFormat, SigningOptions, parse_header_pair},
  },
  exchange::{OrderGrouping, SignatureChainId, Tif, Tpsl},
  http::Network,
  info::OrderLookupId,
};

/// Command-line interface for Hyperliquid Core's `/info`, `/exchange`, and `/explorer` APIs.
#[derive(Debug, Clone, Parser)]
#[command(
  name = "hypercurl",
  version,
  about = "CLI for Hyperliquid Core HTTP APIs (/info, /exchange, /explorer)"
)]
pub struct Cli {
  /// Global network, config-file, endpoint, authentication, timeout, and output options.
  #[command(flatten)]
  global: GlobalArgs,

  /// Endpoint group or utility subcommand to execute.
  #[command(subcommand)]
  command: Command,
}

impl Cli {
  /// Returns the parsed global CLI arguments.
  #[inline(always)]
  pub const fn global(&self) -> &GlobalArgs {
    &self.global
  }

  /// Returns the parsed top-level subcommand.
  #[inline(always)]
  pub const fn command_ref(&self) -> &Command {
    &self.command
  }

  /// Converts parsed CLI flags (including `exchange` signing flags when present) into a
  /// [`CliOptions`] overlay preserving explicit presence semantics.
  pub fn to_cli_options(&self) -> Result<CliOptions, CliError> {
    let mut opts = self.global.to_cli_options()?;
    if let Command::Exchange(ex) = &self.command {
      opts = opts.with_signing(ex.signing().to_signing_options());
    }
    Ok(opts)
  }
}

/// Target Hyperliquid network selectable from CLI flags.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, ValueEnum, IsVariant)]
pub enum NetworkArg {
  /// Hyperliquid production mainnet.
  Mainnet,
  /// Hyperliquid public testnet.
  Testnet,
}

impl From<NetworkArg> for Network {
  #[inline(always)]
  fn from(arg: NetworkArg) -> Self {
    match arg {
      NetworkArg::Mainnet => Self::Mainnet,
      NetworkArg::Testnet => Self::Testnet,
    }
  }
}

/// Global CLI flags shared across all `hypercurl` subcommands.
///
/// Environment variables (`HYPERCURL_*`) are loaded via
/// [`CliEnvOptions`](crate::cli::options::CliEnvOptions) so precedence (`CLI > env > file >
/// default`) remains explicit and testable without mutating process-global state.
///
/// Redacts `bearer_token` in [`fmt::Debug`].
#[derive(Clone, Default, Args)]
pub struct GlobalArgs {
  /// Optional JSON configuration file path [env: HYPERCURL_CONFIG].
  #[arg(long, value_name = "PATH", global = true)]
  config: Option<PathBuf>,

  /// Target Hyperliquid network (`mainnet` or `testnet`) [env: HYPERCURL_NETWORK].
  #[arg(long, value_enum, global = true)]
  network: Option<NetworkArg>,

  /// Base URL of a privately deployed HyperCore node or gateway [env: HYPERCURL_BASE_URL].
  #[arg(long, value_name = "URL", global = true)]
  base_url: Option<String>,

  /// Explicit override URL for the `/info` endpoint [env: HYPERCURL_INFO_URL].
  #[arg(long, value_name = "URL", global = true)]
  info_url: Option<String>,

  /// Explicit override URL for the `/exchange` endpoint [env: HYPERCURL_EXCHANGE_URL].
  #[arg(long, value_name = "URL", global = true)]
  exchange_url: Option<String>,

  /// Explicit override URL for the `/explorer` RPC endpoint [env: HYPERCURL_EXPLORER_URL].
  #[arg(long, value_name = "URL", global = true)]
  explorer_url: Option<String>,

  /// Explicit override URL for the `/ws` endpoint [env: HYPERCURL_WS_URL].
  #[arg(long, value_name = "URL", global = true)]
  ws_url: Option<String>,

  /// Additional default HTTP header in `Name: Value` form (repeatable).
  #[arg(short = 'H', long = "header", value_name = "NAME:VALUE", global = true)]
  headers: Vec<String>,

  /// Bearer token attached as `Authorization: Bearer <token>` [env: HYPERCURL_BEARER_TOKEN].
  #[arg(long, value_name = "TOKEN", global = true)]
  bearer_token: Option<String>,

  /// End-to-end request timeout in friendly duration format (e.g. `5s`, `1500ms`, `1m 30s`) [env: HYPERCURL_TIMEOUT].
  #[arg(long, value_name = "DURATION", global = true)]
  timeout: Option<FriendlyDuration>,

  /// TCP/TLS connection timeout in friendly duration format (e.g. `2s`, `500ms`) [env: HYPERCURL_CONNECT_TIMEOUT].
  #[arg(long, value_name = "DURATION", global = true)]
  connect_timeout: Option<FriendlyDuration>,

  /// Custom `User-Agent` header value [env: HYPERCURL_USER_AGENT].
  #[arg(long, value_name = "VALUE", global = true)]
  user_agent: Option<String>,

  /// JSON output formatting (`pretty` or `compact`) [env: HYPERCURL_OUTPUT].
  #[arg(long, value_enum, conflicts_with = "compact", global = true)]
  output: Option<OutputFormat>,

  /// Shorthand for `--output compact`.
  #[arg(long, conflicts_with = "output", global = true)]
  compact: bool,
}

impl fmt::Debug for GlobalArgs {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("GlobalArgs")
      .field("config", &self.config)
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
      .field("compact", &self.compact)
      .finish()
  }
}

impl GlobalArgs {
  /// Returns the explicit `--config` path, if provided on the command line.
  #[inline(always)]
  pub fn config_path(&self) -> Option<&std::path::Path> {
    self.config.as_deref()
  }

  /// Returns the explicit `--network` argument, if provided on the command line.
  #[inline(always)]
  pub const fn network(&self) -> Option<NetworkArg> {
    self.network
  }

  /// Returns the explicit `--timeout` duration, if provided on the command line.
  #[inline(always)]
  pub const fn timeout(&self) -> Option<FriendlyDuration> {
    self.timeout
  }

  /// Returns the explicit `--connect-timeout` duration, if provided on the command line.
  #[inline(always)]
  pub const fn connect_timeout(&self) -> Option<FriendlyDuration> {
    self.connect_timeout
  }

  /// Returns the explicit output format override, if `--output` or `--compact` was set.
  #[inline(always)]
  pub const fn output_override(&self) -> Option<OutputFormat> {
    if self.compact {
      Some(OutputFormat::Compact)
    } else {
      self.output
    }
  }

  /// Converts global CLI flags into a [`CliOptions`] overlay preserving explicit presence.
  pub fn to_cli_options(&self) -> Result<CliOptions, CliError> {
    let mut opts = CliOptions::new();
    if let Some(network) = self.network {
      opts = opts.with_network(Network::from(network));
    }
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
      opts = opts.with_bearer_token(token.as_str());
    }
    for raw in &self.headers {
      let (name, value) = parse_header_pair(raw)?;
      opts = opts.with_header(name, value);
    }
    if let Some(timeout) = self.timeout {
      opts = opts.with_timeout(timeout.into_duration());
    }
    if let Some(connect_timeout) = self.connect_timeout {
      opts = opts.with_connect_timeout(connect_timeout.into_duration());
    }
    if let Some(ua) = &self.user_agent {
      opts = opts.with_user_agent(ua.as_str());
    }
    if let Some(output) = self.output_override() {
      opts = opts.with_output(output);
    }
    Ok(opts)
  }
}

/// Top-level `hypercurl` subcommands.
#[derive(Debug, Clone, Subcommand, IsVariant)]
pub enum Command {
  /// Inspect resolved `/info`, `/exchange`, `/explorer`, and `/ws` URLs without network I/O.
  Endpoints,

  /// Query Hyperliquid Core's read-only `POST /info` endpoint.
  Info(InfoCommand),

  /// Query Hyperliquid Core's read-only `POST /explorer` RPC endpoint.
  Explorer(ExplorerCommand),

  /// Sign and submit (or `--dry-run` inspect) `POST /exchange` actions.
  Exchange(ExchangeCommand),
}

// ── `/info` Subcommands ────────────────────────────────────────────────────────────────────────

/// Wrapper for `hypercurl info <SUBCOMMAND>`.
#[derive(Debug, Clone, Args)]
pub struct InfoCommand {
  /// Read-only `/info` operation to execute.
  #[command(subcommand)]
  pub action: InfoSubcommand,
}

/// Supported `POST /info` CLI subcommands.
#[derive(Debug, Clone, Subcommand, IsVariant)]
pub enum InfoSubcommand {
  /// Perpetuals metadata (`meta`).
  Meta(DexArg),
  /// Perpetuals metadata across native and all HIP-3 DEXs (`allPerpMetas`).
  AllPerpMetas,
  /// Mid prices for all coins (`allMids`).
  AllMids(DexArg),
  /// Spot universe and token metadata (`spotMeta`).
  SpotMeta,
  /// List builder-deployed perpetual DEXs (`perpDexs`).
  PerpDexs,
  /// Aggregated L2 order book snapshot (`l2Book`).
  L2Book(L2BookArgs),
  /// Resting open orders for a user (`openOrders`).
  OpenOrders(UserDexArgs),
  /// Resting open orders with extended frontend fields (`frontendOpenOrders`).
  FrontendOpenOrders(UserDexArgs),
  /// Query status of a single order by numeric OID or `0x` CLOID (`orderStatus`).
  OrderStatus(OrderStatusArgs),
  /// Perpetual clearinghouse state for a user (`clearinghouseState`).
  ClearinghouseState(UserDexArgs),
  /// Spot token balances for a user (`spotClearinghouseState`).
  SpotClearinghouseState(UserArg),
  /// Recent trade fills for a user (`userFills`).
  UserFills(UserFillsArgs),
  /// Account role classification (`userRole`).
  UserRole(UserArg),
  /// User fee rates and schedule (`userFees`).
  UserFees(UserArg),
  /// User API rate-limit budget (`userRateLimit`).
  UserRateLimit(UserArg),
  /// User sub-accounts (`subAccounts`).
  SubAccounts(UserArg),
  /// User portfolio PnL and account value history (`portfolio`).
  Portfolio(UserArg),
  /// Send an arbitrary JSON body (inline string or `@path`) directly to `/info`.
  Raw(RawJsonArgs),
}

/// Optional HIP-3 DEX selector.
#[derive(Debug, Clone, Default, Args)]
pub struct DexArg {
  /// Optional HIP-3 DEX identifier (omit for the native Hyperliquid DEX).
  #[arg(long)]
  pub dex: Option<String>,
}

/// Single required EVM user address argument.
#[derive(Debug, Copy, Clone, Args)]
pub struct UserArg {
  /// EVM user address (`0x...`).
  pub user: Address,
}

/// Required EVM user address with optional HIP-3 DEX selector.
#[derive(Debug, Clone, Args)]
pub struct UserDexArgs {
  /// EVM user address (`0x...`).
  pub user: Address,
  /// Optional HIP-3 DEX identifier.
  #[arg(long)]
  pub dex: Option<String>,
}

/// Arguments for `info l2-book`.
#[derive(Debug, Clone, Args)]
pub struct L2BookArgs {
  /// Market coin symbol (e.g., `BTC`, `ETH`, `@107`).
  pub coin: String,
  /// Optional significant figures aggregation (`2..=5`).
  #[arg(long)]
  pub n_sig_figs: Option<u8>,
  /// Optional mantissa bucket (`2` or `5`, only valid when `--n-sig-figs 5`).
  #[arg(long)]
  pub mantissa: Option<u8>,
}

/// Bounded error returned when parsing an [`OrderLookupArg`] from a CLI string.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid order ID `{input}`: expected numeric `u64` OID or `0x`-prefixed 16-byte CLOID")]
pub struct ParseOrderLookupError {
  input: SmolStr,
}

impl ParseOrderLookupError {
  #[inline]
  fn new(raw: &str) -> Self {
    Self {
      input: truncate_for_diagnostic(raw),
    }
  }

  /// Returns the safely truncated input that failed to parse.
  #[inline(always)]
  pub fn input(&self) -> &str {
    self.input.as_str()
  }
}

/// CLI wrapper parsing either a numeric `u64` OID or a `0x`-prefixed 16-byte `B128` CLOID.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct OrderLookupArg(OrderLookupId);

impl OrderLookupArg {
  /// Returns the parsed [`OrderLookupId`].
  #[inline(always)]
  pub const fn into_inner(self) -> OrderLookupId {
    self.0
  }
}

impl FromStr for OrderLookupArg {
  type Err = ParseOrderLookupError;

  fn from_str(s: &str) -> Result<Self, Self::Err> {
    let trimmed = s.trim();
    if trimmed.starts_with("0x") || trimmed.starts_with("0X") {
      let cloid: B128 = trimmed.parse().map_err(|_| ParseOrderLookupError::new(s))?;
      Ok(Self(OrderLookupId::from(cloid)))
    } else {
      let oid: u64 = trimmed.parse().map_err(|_| ParseOrderLookupError::new(s))?;
      Ok(Self(OrderLookupId::from(oid)))
    }
  }
}

/// Arguments for `info order-status`.
#[derive(Debug, Copy, Clone, Args)]
pub struct OrderStatusArgs {
  /// EVM user address (`0x...`).
  pub user: Address,
  /// Numeric order ID (`u64`) or `0x`-prefixed 128-bit client order ID.
  pub oid: OrderLookupArg,
}

/// Arguments for `info user-fills`.
#[derive(Debug, Copy, Clone, Args)]
pub struct UserFillsArgs {
  /// EVM user address (`0x...`).
  pub user: Address,
  /// Aggregate partial fills that occurred at the same timestamp.
  #[arg(long)]
  pub aggregate_by_time: bool,
}

/// Inline JSON string or `@file` reference.
#[derive(Debug, Clone, Args)]
pub struct RawJsonArgs {
  /// Inline JSON payload, or `@path/to/payload.json` to load from disk.
  pub payload: String,
}

impl RawJsonArgs {
  /// Loads the raw JSON text either inline or from disk when prefixed with `@`.
  pub fn load_text(&self) -> Result<String, CliError> {
    if let Some(path) = self.payload.strip_prefix('@') {
      let path = PathBuf::from(path);
      Ok(fs::read_to_string(path)?)
    } else {
      Ok(self.payload.clone())
    }
  }
}

// ── `/explorer` Subcommands ────────────────────────────────────────────────────────────────────

/// Wrapper for `hypercurl explorer <SUBCOMMAND>`.
#[derive(Debug, Clone, Args)]
pub struct ExplorerCommand {
  /// Explorer RPC query to execute.
  #[command(subcommand)]
  pub action: ExplorerSubcommand,
}

/// Supported `POST /explorer` CLI subcommands.
#[derive(Debug, Copy, Clone, Subcommand, IsVariant)]
pub enum ExplorerSubcommand {
  /// Query block metadata and transactions by block height (`blockDetails`).
  Block(BlockArgs),
  /// Query a single L1 transaction by 32-byte hash (`txDetails`).
  Tx(TxArgs),
  /// Query recent L1 transactions for a user address (`userDetails`).
  User(ExplorerUserArgs),
}

/// Arguments for `explorer block`.
#[derive(Debug, Copy, Clone, Args)]
pub struct BlockArgs {
  /// L1 block height.
  pub height: u64,
  /// Decode transaction actions as lightweight `{ "type": "..." }` tags instead of full JSON.
  #[arg(long)]
  pub action_tag: bool,
}

/// Arguments for `explorer tx`.
#[derive(Debug, Copy, Clone, Args)]
pub struct TxArgs {
  /// 32-byte L1 transaction hash (`0x...`).
  pub hash: B256,
  /// Decode the transaction action as a lightweight `{ "type": "..." }` tag.
  #[arg(long)]
  pub action_tag: bool,
}

/// Arguments for `explorer user`.
#[derive(Debug, Copy, Clone, Args)]
pub struct ExplorerUserArgs {
  /// EVM user address (`0x...`).
  pub user: Address,
  /// Decode transaction actions as lightweight `{ "type": "..." }` tags.
  #[arg(long)]
  pub action_tag: bool,
}

// ── `/exchange` Subcommands ────────────────────────────────────────────────────────────────────

/// Signing credentials and execution envelope CLI flags for `POST /exchange`.
///
/// Redacts `private_key` in [`fmt::Debug`].
#[derive(Clone, Default, Args)]
pub struct SigningArgs {
  /// Hex-encoded 32-byte secp256k1 private key (with or without `0x`) [env: HYPERCURL_PRIVATE_KEY].
  #[arg(long, value_name = "HEX", global = true)]
  private_key: Option<String>,

  /// Explicit millisecond nonce (defaults to runtime Unix epoch milliseconds when omitted).
  #[arg(long, value_name = "NONCE", global = true)]
  nonce: Option<u64>,

  /// Optional vault or sub-account address (`vaultAddress` on L1 actions) [env: HYPERCURL_VAULT_ADDRESS].
  #[arg(long, value_name = "ADDRESS", global = true)]
  vault_address: Option<Address>,

  /// Explicit Unix millisecond expiration timestamp (`expiresAfter` on L1 actions).
  #[arg(
    long,
    value_name = "TIMESTAMP_MS",
    conflicts_with = "expires_in",
    global = true
  )]
  expires_after: Option<u64>,

  /// Relative expiration duration in friendly format (e.g. `30s`, `2m`) [env: HYPERCURL_EXPIRES_IN].
  #[arg(
    long,
    value_name = "DURATION",
    conflicts_with = "expires_after",
    global = true
  )]
  expires_in: Option<FriendlyDuration>,

  /// Sign locally and print the signed request envelope + EIP-712 digest without sending HTTP.
  #[arg(long, global = true)]
  dry_run: bool,
}

impl fmt::Debug for SigningArgs {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("SigningArgs")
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

impl SigningArgs {
  /// Returns the explicit `--nonce` argument, if provided.
  #[inline(always)]
  pub const fn nonce(&self) -> Option<u64> {
    self.nonce
  }

  /// Returns the explicit `--vault-address` argument, if provided.
  #[inline(always)]
  pub const fn vault_address(&self) -> Option<Address> {
    self.vault_address
  }

  /// Returns the explicit `--expires-after` timestamp, if provided.
  #[inline(always)]
  pub const fn expires_after(&self) -> Option<u64> {
    self.expires_after
  }

  /// Returns the explicit `--expires-in` duration, if provided.
  #[inline(always)]
  pub const fn expires_in(&self) -> Option<FriendlyDuration> {
    self.expires_in
  }

  /// Returns `true` if `--dry-run` was passed on the command line.
  #[inline(always)]
  pub const fn is_dry_run(&self) -> bool {
    self.dry_run
  }

  /// Converts parsed CLI signing flags into a [`SigningOptions`] overlay preserving presence.
  pub fn to_signing_options(&self) -> SigningOptions {
    let mut opts = SigningOptions::new();
    if let Some(key) = &self.private_key {
      opts = opts.with_private_key(key.as_str());
    }
    if let Some(nonce) = self.nonce {
      opts = opts.with_nonce(nonce);
    }
    if let Some(vault) = self.vault_address {
      opts = opts.with_vault_address(vault);
    }
    if let Some(expires_after) = self.expires_after {
      opts = opts.with_expires_after(expires_after);
    }
    if let Some(expires_in) = self.expires_in {
      opts = opts.with_expires_in(expires_in.into_duration());
    }
    if self.dry_run {
      opts = opts.with_dry_run(true);
    }
    opts
  }
}

/// Wrapper for `hypercurl exchange [SIGNING_OPTIONS] <SUBCOMMAND>`.
#[derive(Debug, Clone, Args)]
pub struct ExchangeCommand {
  /// Private key, nonce, vault, expiration, and dry-run controls.
  #[command(flatten)]
  signing: SigningArgs,

  /// Exchange action to sign and execute.
  #[command(subcommand)]
  action: ExchangeSubcommand,
}

impl ExchangeCommand {
  /// Returns the parsed signing flags.
  #[inline(always)]
  pub const fn signing(&self) -> &SigningArgs {
    &self.signing
  }

  /// Returns the parsed exchange subcommand.
  #[inline(always)]
  pub const fn action(&self) -> &ExchangeSubcommand {
    &self.action
  }
}

/// Supported `POST /exchange` CLI subcommands.
#[derive(Debug, Clone, Subcommand, IsVariant)]
pub enum ExchangeSubcommand {
  /// Derive and print the Ethereum address for `--private-key` offline.
  Address,
  /// Place a single limit or trigger order (`order`).
  Order(OrderArgs),
  /// Cancel an order by numeric OID (`cancel`).
  Cancel(CancelArgs),
  /// Cancel an order by 128-bit client order ID (`cancelByCloid`).
  CancelByCloid(CancelByCloidArgs),
  /// Schedule or clear a dead-man's-switch cancel-all timestamp (`scheduleCancel`).
  ScheduleCancel(ScheduleCancelArgs),
  /// Update cross or isolated leverage for an asset (`updateLeverage`).
  UpdateLeverage(UpdateLeverageArgs),
  /// Adjust isolated margin for a position (`updateIsolatedMargin`).
  UpdateIsolatedMargin(UpdateIsolatedMarginArgs),
  /// Submit an L1 no-op action to burn a nonce (`noop`).
  Noop,
  /// Send USDC to another Hyperliquid address (`usdSend`).
  UsdSend(UsdSendArgs),
  /// Send a spot token to another Hyperliquid address (`spotSend`).
  SpotSend(SpotSendArgs),
  /// Withdraw USDC over the Arbitrum bridge (`withdraw3`).
  Withdraw(WithdrawArgs),
  /// Transfer USDC between spot and perp accounts (`usdClassTransfer`).
  UsdClassTransfer(UsdClassTransferArgs),
  /// Approve an API agent wallet (`approveAgent`).
  ApproveAgent(ApproveAgentArgs),
  /// Approve a builder fee cap (`approveBuilderFee`).
  ApproveBuilderFee(ApproveBuilderFeeArgs),
  /// Deposit to or withdraw from a Hyperliquid vault (`vaultTransfer`).
  VaultTransfer(VaultTransferArgs),
  /// Bind a referral code (`setReferrer`).
  SetReferrer(SetReferrerArgs),
  /// Sign and submit (or `--dry-run`) an arbitrary `ExchangeAction` JSON string or `@file`.
  Raw(RawJsonArgs),
}

/// Order side (`buy` or `sell`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, ValueEnum, IsVariant)]
pub enum SideArg {
  /// Buy / long side.
  Buy,
  /// Sell / short side.
  Sell,
}

impl SideArg {
  /// Returns `true` for [`SideArg::Buy`].
  #[inline(always)]
  pub const fn is_buy_bool(self) -> bool {
    matches!(self, Self::Buy)
  }
}

/// Time-in-force flag for limit orders.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, ValueEnum, IsVariant)]
pub enum TifArg {
  /// Good-til-canceled (`Gtc`).
  Gtc,
  /// Immediate-or-cancel (`Ioc`).
  Ioc,
  /// Add-liquidity-only / post-only (`Alo`).
  Alo,
  /// Frontend market (`FrontendMarket`).
  FrontendMarket,
}

impl From<TifArg> for Tif {
  #[inline(always)]
  fn from(arg: TifArg) -> Self {
    match arg {
      TifArg::Gtc => Self::Gtc,
      TifArg::Ioc => Self::Ioc,
      TifArg::Alo => Self::Alo,
      TifArg::FrontendMarket => Self::FrontendMarket,
    }
  }
}

/// Trigger TP/SL classification for trigger orders.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, ValueEnum, IsVariant)]
pub enum TpslArg {
  /// Take-profit (`tp`).
  Tp,
  /// Stop-loss (`sl`).
  Sl,
}

impl From<TpslArg> for Tpsl {
  #[inline(always)]
  fn from(arg: TpslArg) -> Self {
    match arg {
      TpslArg::Tp => Self::Tp,
      TpslArg::Sl => Self::Sl,
    }
  }
}

/// Batch order grouping mode.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, ValueEnum, IsVariant)]
pub enum GroupingArg {
  /// Independent order (`na`).
  Na,
  /// Entry + TP/SL bracket (`normalTpsl`).
  NormalTpsl,
  /// Position-level TP/SL (`positionTpsl`).
  PositionTpsl,
}

impl From<GroupingArg> for OrderGrouping {
  #[inline(always)]
  fn from(arg: GroupingArg) -> Self {
    match arg {
      GroupingArg::Na => Self::Na,
      GroupingArg::NormalTpsl => Self::NormalTpsl,
      GroupingArg::PositionTpsl => Self::PositionTpsl,
    }
  }
}

/// Arguments for `exchange order`.
#[derive(Debug, Copy, Clone, Args)]
pub struct OrderArgs {
  /// Numeric Hyperliquid asset index (e.g., `0` for BTC perp, `10000 + spot_idx` for spot).
  #[arg(long)]
  pub asset: u32,
  /// Order side (`buy` or `sell`).
  #[arg(long, value_enum)]
  pub side: SideArg,
  /// Limit price (trailing zeros are automatically normalized).
  #[arg(long)]
  pub price: Decimal,
  /// Order size (trailing zeros are automatically normalized).
  #[arg(long)]
  pub size: Decimal,
  /// Mark the order reduce-only.
  #[arg(long)]
  pub reduce_only: bool,
  /// Time-in-force for limit orders (defaults to `gtc` when `--trigger-px` is not set).
  #[arg(long, value_enum)]
  pub tif: Option<TifArg>,
  /// Trigger price (converts the order into a trigger order; requires `--tpsl`).
  #[arg(long)]
  pub trigger_px: Option<Decimal>,
  /// Trigger TP/SL classification (`tp` or `sl`, required with `--trigger-px`).
  #[arg(long, value_enum)]
  pub tpsl: Option<TpslArg>,
  /// Execute trigger order as market when triggered (defaults to limit when omitted).
  #[arg(long)]
  pub is_market: bool,
  /// Optional 128-bit client order ID (`0x...`).
  #[arg(long)]
  pub cloid: Option<B128>,
  /// Order grouping (`na`, `normal-tpsl`, `position-tpsl`).
  #[arg(long, value_enum)]
  pub grouping: Option<GroupingArg>,
  /// Optional builder address to credit a builder fee.
  #[arg(long)]
  pub builder: Option<Address>,
  /// Builder fee in tenths of a basis point (required when `--builder` is set).
  #[arg(long)]
  pub builder_fee: Option<u32>,
}

/// Arguments for `exchange cancel`.
#[derive(Debug, Copy, Clone, Args)]
pub struct CancelArgs {
  /// Numeric asset index.
  #[arg(long)]
  pub asset: u32,
  /// Numeric exchange order ID.
  #[arg(long)]
  pub oid: u64,
}

/// Arguments for `exchange cancel-by-cloid`.
#[derive(Debug, Copy, Clone, Args)]
pub struct CancelByCloidArgs {
  /// Numeric asset index.
  #[arg(long)]
  pub asset: u32,
  /// 128-bit hex client order ID (`0x...`).
  #[arg(long)]
  pub cloid: B128,
}

/// Arguments for `exchange schedule-cancel`.
#[derive(Debug, Copy, Clone, Args)]
pub struct ScheduleCancelArgs {
  /// Unix timestamp in milliseconds to cancel all orders (omit to clear scheduled cancel).
  #[arg(long)]
  pub time: Option<u64>,
}

/// Arguments for `exchange update-leverage`.
#[derive(Debug, Copy, Clone, Args)]
pub struct UpdateLeverageArgs {
  /// Numeric asset index.
  #[arg(long)]
  pub asset: u32,
  /// Target leverage multiplier (e.g., `10` for 10x).
  #[arg(long)]
  pub leverage: u32,
  /// Use isolated margin mode instead of cross margin.
  #[arg(long)]
  pub isolated: bool,
}

/// Arguments for `exchange update-isolated-margin`.
#[derive(Debug, Copy, Clone, Args)]
pub struct UpdateIsolatedMarginArgs {
  /// Numeric asset index.
  #[arg(long)]
  pub asset: u32,
  /// Position direction (`buy` for long, `sell` for short).
  #[arg(long, value_enum)]
  pub side: SideArg,
  /// Signed micro-USD delta (`1_000_000` = `+$1.00`, negative removes margin).
  #[arg(long, allow_hyphen_values = true)]
  pub ntli: i64,
}

/// Arguments for `exchange usd-send`.
#[derive(Debug, Copy, Clone, Args)]
pub struct UsdSendArgs {
  /// Recipient EVM address (`0x...`).
  #[arg(long)]
  pub destination: Address,
  /// USDC amount (e.g., `10.5`).
  #[arg(long)]
  pub amount: Decimal,
  /// Optional EIP-712 signature chain ID hex string (e.g., `0xa4b1`, defaults to `0x66eee`).
  #[arg(long)]
  pub signature_chain_id: Option<SignatureChainId>,
}

/// Arguments for `exchange spot-send`.
#[derive(Debug, Clone, Args)]
pub struct SpotSendArgs {
  /// Recipient EVM address (`0x...`).
  #[arg(long)]
  pub destination: Address,
  /// Spot token identifier (`SYMBOL:0xtoken_id`).
  #[arg(long)]
  pub token: String,
  /// Token amount.
  #[arg(long)]
  pub amount: Decimal,
  /// Optional EIP-712 signature chain ID hex string.
  #[arg(long)]
  pub signature_chain_id: Option<SignatureChainId>,
}

/// Arguments for `exchange withdraw`.
#[derive(Debug, Copy, Clone, Args)]
pub struct WithdrawArgs {
  /// Bridge destination EVM address (`0x...`).
  #[arg(long)]
  pub destination: Address,
  /// USDC amount to withdraw.
  #[arg(long)]
  pub amount: Decimal,
  /// Optional EIP-712 signature chain ID hex string.
  #[arg(long)]
  pub signature_chain_id: Option<SignatureChainId>,
}

/// Arguments for `exchange usd-class-transfer`.
#[derive(Debug, Clone, Args)]
pub struct UsdClassTransferArgs {
  /// USDC amount string (optionally suffixed with ` subaccount:0x...`).
  #[arg(long)]
  pub amount: String,
  /// Transfer from spot to perp (default transfers from perp to spot when omitted).
  #[arg(long)]
  pub to_perp: bool,
  /// Optional EIP-712 signature chain ID hex string.
  #[arg(long)]
  pub signature_chain_id: Option<SignatureChainId>,
}

/// Arguments for `exchange approve-agent`.
#[derive(Debug, Clone, Args)]
pub struct ApproveAgentArgs {
  /// Agent wallet EVM address (`0x...`).
  #[arg(long)]
  pub agent_address: Address,
  /// Optional human-readable agent label.
  #[arg(long)]
  pub agent_name: Option<String>,
  /// Optional EIP-712 signature chain ID hex string.
  #[arg(long)]
  pub signature_chain_id: Option<SignatureChainId>,
}

/// Arguments for `exchange approve-builder-fee`.
#[derive(Debug, Clone, Args)]
pub struct ApproveBuilderFeeArgs {
  /// Builder EVM address (`0x...`).
  #[arg(long)]
  pub builder: Address,
  /// Maximum builder fee rate percentage string (e.g., `0.01%`).
  #[arg(long)]
  pub max_fee_rate: String,
  /// Optional EIP-712 signature chain ID hex string.
  #[arg(long)]
  pub signature_chain_id: Option<SignatureChainId>,
}

/// Arguments for `exchange vault-transfer`.
#[derive(Debug, Copy, Clone, Args)]
pub struct VaultTransferArgs {
  /// Vault EVM address (`0x...`).
  #[arg(long)]
  pub vault: Address,
  /// Withdraw from the vault instead of depositing.
  #[arg(long)]
  pub withdraw: bool,
  /// Transfer amount in micro-USD (`1_000_000` = `$1.00`).
  #[arg(long)]
  pub usd: u64,
}

/// Arguments for `exchange set-referrer`.
#[derive(Debug, Clone, Args)]
pub struct SetReferrerArgs {
  /// Referral code string.
  #[arg(long)]
  pub code: String,
}

#[cfg(test)]
mod tests;
