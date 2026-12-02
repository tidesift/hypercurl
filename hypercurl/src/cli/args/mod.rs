//! Clap command-line argument definitions and options resolution.

use core::{fmt, str::FromStr, time::Duration};
use std::{fs, path::PathBuf};

use crate::{
  Decimal,
  exchange::{OrderGrouping, SignatureChainId, Tif, Tpsl},
  http::{ClientOptions, Network},
  info::OrderLookupId,
};
use alloy_primitives::{Address, B128, B256};
use clap::{Args, Parser, Subcommand, ValueEnum};
use derive_more::IsVariant;
use smol_str::SmolStr;

use crate::cli::error::CliError;

/// Command-line interface for Hyperliquid Core's `/info`, `/exchange`, and `/explorer` APIs.
#[derive(Debug, Clone, Parser)]
#[command(
  name = "hypercurl",
  version,
  about = "CLI for Hyperliquid Core HTTP APIs (/info, /exchange, /explorer)"
)]
pub struct Cli {
  /// Global network, endpoint, authentication, timeout, and output options.
  #[command(flatten)]
  pub global: GlobalArgs,

  /// Endpoint group or utility subcommand to execute.
  #[command(subcommand)]
  pub command: Command,
}

/// Target Hyperliquid network selectable from CLI flags or environment variables.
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

/// Output JSON formatting mode.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, IsVariant)]
pub enum OutputFormat {
  /// Indented human-readable JSON (default).
  #[default]
  Pretty,
  /// Single-line compact JSON suitable for piping to `jq` or scripts.
  Compact,
}

/// Global options shared across all `hypercurl` subcommands.
///
/// Redacts `bearer_token` in [`fmt::Debug`].
#[derive(Clone, Default, Args)]
pub struct GlobalArgs {
  /// Target Hyperliquid network (`mainnet` or `testnet`).
  #[arg(long, value_enum, env = "HYPERCURL_NETWORK", global = true)]
  pub network: Option<NetworkArg>,

  /// Base URL of a privately deployed HyperCore node or gateway (e.g. `https://node.internal:8443`).
  #[arg(long, env = "HYPERCURL_BASE_URL", global = true)]
  pub base_url: Option<String>,

  /// Explicit override URL for the `/info` endpoint.
  #[arg(long, env = "HYPERCURL_INFO_URL", global = true)]
  pub info_url: Option<String>,

  /// Explicit override URL for the `/exchange` endpoint.
  #[arg(long, env = "HYPERCURL_EXCHANGE_URL", global = true)]
  pub exchange_url: Option<String>,

  /// Explicit override URL for the `/explorer` RPC endpoint.
  #[arg(long, env = "HYPERCURL_EXPLORER_URL", global = true)]
  pub explorer_url: Option<String>,

  /// Additional default HTTP header in `Name: Value` form (repeatable).
  #[arg(short = 'H', long = "header", value_name = "NAME:VALUE", global = true)]
  pub headers: Vec<String>,

  /// Bearer token attached as `Authorization: Bearer <token>` on every request.
  #[arg(
    long,
    env = "HYPERCURL_BEARER_TOKEN",
    hide_env_values = true,
    global = true
  )]
  pub bearer_token: Option<String>,

  /// End-to-end request timeout in milliseconds.
  #[arg(long, env = "HYPERCURL_TIMEOUT_MS", global = true)]
  pub timeout_ms: Option<u64>,

  /// TCP/TLS connection timeout in milliseconds.
  #[arg(long, env = "HYPERCURL_CONNECT_TIMEOUT_MS", global = true)]
  pub connect_timeout_ms: Option<u64>,

  /// Custom `User-Agent` header value.
  #[arg(long, env = "HYPERCURL_USER_AGENT", global = true)]
  pub user_agent: Option<String>,

  /// Emit compact single-line JSON instead of pretty-printed JSON.
  #[arg(long, global = true)]
  pub compact: bool,
}

impl fmt::Debug for GlobalArgs {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("GlobalArgs")
      .field("network", &self.network)
      .field("base_url", &self.base_url)
      .field("info_url", &self.info_url)
      .field("exchange_url", &self.exchange_url)
      .field("explorer_url", &self.explorer_url)
      .field("headers_count", &self.headers.len())
      .field(
        "bearer_token",
        &self.bearer_token.as_ref().map(|_| "<redacted>"),
      )
      .field("timeout_ms", &self.timeout_ms)
      .field("connect_timeout_ms", &self.connect_timeout_ms)
      .field("user_agent", &self.user_agent)
      .field("compact", &self.compact)
      .finish()
  }
}

impl GlobalArgs {
  /// Returns the selected [`OutputFormat`].
  #[inline(always)]
  pub const fn output_format(&self) -> OutputFormat {
    if self.compact {
      OutputFormat::Compact
    } else {
      OutputFormat::Pretty
    }
  }

  /// Resolves the target [`Network`] (defaults to [`Network::Mainnet`] when omitted).
  #[inline(always)]
  pub fn resolved_network(&self) -> Network {
    self.network.map_or(Network::Mainnet, Network::from)
  }

  /// Converts CLI global flags into unvalidated [`ClientOptions`] while preserving
  /// explicit field presence and precedence.
  pub fn to_client_options(&self) -> Result<ClientOptions, CliError> {
    let mut opts = ClientOptions::new().with_network(self.resolved_network());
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
    if let Some(token) = &self.bearer_token {
      opts = opts.try_with_bearer_token(token)?;
    }
    for raw in &self.headers {
      let (name, value) = parse_header_pair(raw)?;
      opts = opts.try_with_header(name, value)?;
    }
    if let Some(ms) = self.timeout_ms {
      opts = opts.with_timeout(Duration::from_millis(ms));
    }
    if let Some(ms) = self.connect_timeout_ms {
      opts = opts.with_connect_timeout(Duration::from_millis(ms));
    }
    if let Some(ua) = &self.user_agent {
      opts = opts.with_user_agent(ua.as_str());
    }
    Ok(opts)
  }
}

/// Parses a `Name: Value` CLI header specification without logging secret values.
pub fn parse_header_pair(raw: &str) -> Result<(&str, &str), CliError> {
  let Some((name, value)) = raw.split_once(':') else {
    return Err(CliError::InvalidHeaderFormat(SmolStr::new(raw)));
  };
  let name = name.trim();
  let value = value.trim();
  if name.is_empty() {
    return Err(CliError::InvalidHeaderFormat(SmolStr::new(raw)));
  }
  Ok((name, value))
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

/// Error returned when parsing an [`OrderLookupArg`] from a CLI string.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ParseOrderLookupError(SmolStr);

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
      let cloid: B128 = trimmed.parse().map_err(|_| {
        ParseOrderLookupError(SmolStr::new(format!(
          "invalid 16-byte hex cloid: `{trimmed}`"
        )))
      })?;
      Ok(Self(OrderLookupId::from(cloid)))
    } else {
      let oid: u64 = trimmed.parse().map_err(|_| {
        ParseOrderLookupError(SmolStr::new(format!(
          "invalid numeric order ID or 0x cloid: `{trimmed}`"
        )))
      })?;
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

/// Signing credentials and execution envelope options for `POST /exchange`.
///
/// Redacts `private_key` in [`fmt::Debug`].
#[derive(Clone, Default, Args)]
pub struct SigningArgs {
  /// Hex-encoded 32-byte secp256k1 private key (with or without `0x`).
  #[arg(
    long,
    env = "HYPERCURL_PRIVATE_KEY",
    hide_env_values = true,
    global = true
  )]
  pub private_key: Option<String>,

  /// Explicit millisecond nonce (defaults to current Unix epoch milliseconds).
  #[arg(long, global = true)]
  pub nonce: Option<u64>,

  /// Optional vault or sub-account address (`vaultAddress` on L1 actions).
  #[arg(long, global = true)]
  pub vault_address: Option<Address>,

  /// Optional expiration timestamp in Unix milliseconds (`expiresAfter` on L1 actions).
  #[arg(long, global = true)]
  pub expires_after: Option<u64>,

  /// Sign locally and print the signed request envelope + EIP-712 digest without sending HTTP.
  #[arg(long, global = true)]
  pub dry_run: bool,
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
      .field("dry_run", &self.dry_run)
      .finish()
  }
}

/// Wrapper for `hypercurl exchange [SIGNING_OPTIONS] <SUBCOMMAND>`.
#[derive(Debug, Clone, Args)]
pub struct ExchangeCommand {
  /// Private key, nonce, vault, expiration, and dry-run controls.
  #[command(flatten)]
  pub signing: SigningArgs,

  /// Exchange action to sign and execute.
  #[command(subcommand)]
  pub action: ExchangeSubcommand,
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
