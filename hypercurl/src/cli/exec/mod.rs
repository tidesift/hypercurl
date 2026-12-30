//! Command execution engine for the `hypercurl` CLI.

use std::{
  io::Write,
  time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::{
  Utf8Bytes,
  cli::{
    args::{
      Cli, Command, ExchangeCommand, ExchangeSubcommand, ExplorerCommand, ExplorerSubcommand,
      InfoCommand, InfoSubcommand, OrderArgs,
    },
    error::CliError,
    options::{CliEnvOptions, CliFileOptions, CliOptions, OutputFormat, ResolvedCliOptions},
  },
  exchange::{
    ApproveAgentAction, ApproveBuilderFeeAction, BuilderFee, CancelAction, CancelByCloidAction,
    CancelByCloidWire, CancelWire, ExchangeAction, NoopAction, OrderAction, OrderGrouping,
    OrderType, OrderWire, ScheduleCancelAction, SetReferrerAction, SpotSendAction, Tif,
    UpdateIsolatedMarginAction, UpdateLeverageAction, UsdClassTransferAction, UsdSendAction,
    VaultTransferAction, Withdraw3Action,
  },
  explorer::ActionTag,
  info::{L2BookRequest, UserFillsRequest},
  proto::http::RawInfoOp,
  signing::{SignableAction, Signer},
};

/// Executes a parsed [`Cli`] command using the process environment, optional `--config` /
/// `HYPERCURL_CONFIG` file, and current wall-clock timestamp.
pub fn execute<W: Write>(cli: &Cli, out: &mut W) -> Result<(), CliError> {
  let env = CliEnvOptions::from_process_env()?;
  let file = match cli
    .global()
    .config_path()
    .map(|p| p.to_path_buf())
    .or_else(|| env.config_path().map(std::path::PathBuf::from))
  {
    Some(path) => Some(CliFileOptions::from_json_file(path)?),
    None => None,
  };
  execute_with_layers(cli, file, Some(env), current_timestamp_ms(), out)
}

/// Executes a parsed [`Cli`] command with explicitly injected configuration layers and runtime
/// timestamp (`CLI > environment > config file > deterministic default`).
///
/// Performs no process-environment reads or wall-clock calls, making full command execution
/// deterministic and safe for parallel unit tests.
pub fn execute_with_layers<W: Write>(
  cli: &Cli,
  file: Option<CliFileOptions>,
  env: Option<CliEnvOptions>,
  now_ms: u64,
  out: &mut W,
) -> Result<(), CliError> {
  let merged = CliOptions::from_layers(file, env, cli.to_cli_options()?);
  let resolved = merged.resolve()?;

  match cli.command_ref() {
    Command::Endpoints => execute_endpoints(&resolved, out),
    Command::Info(cmd) => execute_info(&resolved, cmd, out),
    Command::Explorer(cmd) => execute_explorer(&resolved, cmd, out),
    Command::Exchange(cmd) => execute_exchange(&resolved, cmd, now_ms, out),
  }
}

fn write_json<T: Serialize, W: Write>(
  value: &T,
  format: OutputFormat,
  out: &mut W,
) -> Result<(), CliError> {
  match format {
    OutputFormat::Pretty => serde_json::to_writer_pretty(&mut *out, value)?,
    OutputFormat::Compact => serde_json::to_writer(&mut *out, value)?,
  }
  out.write_all(b"\n")?;
  Ok(())
}

fn current_timestamp_ms() -> u64 {
  SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .map_or(0, |d| d.as_millis() as u64)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EndpointsOutput<'a> {
  network: &'a str,
  info_url: &'a str,
  exchange_url: &'a str,
  explorer_url: &'a str,
  ws_url: &'a str,
}

fn execute_endpoints<W: Write>(resolved: &ResolvedCliOptions, out: &mut W) -> Result<(), CliError> {
  let endpoints = resolved.client().endpoints();
  let summary = EndpointsOutput {
    network: endpoints.network().as_str(),
    info_url: endpoints.info_url().as_str(),
    exchange_url: endpoints.exchange_url().as_str(),
    explorer_url: endpoints.explorer_url().as_str(),
    ws_url: endpoints.ws_url().as_str(),
  };
  write_json(&summary, resolved.output(), out)
}

fn execute_info<W: Write>(
  resolved: &ResolvedCliOptions,
  cmd: &InfoCommand,
  out: &mut W,
) -> Result<(), CliError> {
  let format = resolved.output();
  let client = resolved.build_client().info();
  match &cmd.action {
    InfoSubcommand::Meta(args) => match &args.dex {
      Some(dex) => write_json(
        &client.meta_with_dex(dex)?.into_data().into_inner(),
        format,
        out,
      ),
      None => write_json(&client.meta()?.into_data().into_inner(), format, out),
    },
    InfoSubcommand::AllPerpMetas => write_json(
      &client.all_perp_metas()?.into_data().into_inner(),
      format,
      out,
    ),
    InfoSubcommand::AllMids(args) => match &args.dex {
      Some(dex) => write_json(&client.all_mids(dex)?.into_data().into_inner(), format, out),
      None => write_json(
        &client.all_mids_default()?.into_data().into_inner(),
        format,
        out,
      ),
    },
    InfoSubcommand::SpotMeta => {
      write_json(&client.spot_meta()?.into_data().into_inner(), format, out)
    }
    InfoSubcommand::PerpDexs => {
      write_json(&client.perp_dexs()?.into_data().into_inner(), format, out)
    }
    InfoSubcommand::L2Book(args) => {
      let mut req = L2BookRequest::new(&args.coin);
      if let Some(sig) = args.n_sig_figs {
        req = req.with_n_sig_figs(sig);
      }
      if let Some(m) = args.mantissa {
        req = req.with_mantissa(m);
      }
      write_json(
        &client.l2_book_with_options(req)?.into_data().into_inner(),
        format,
        out,
      )
    }
    InfoSubcommand::OpenOrders(args) => match &args.dex {
      Some(dex) => write_json(
        &client
          .open_orders_with_dex(args.user, dex)?
          .into_data()
          .into_inner(),
        format,
        out,
      ),
      None => write_json(
        &client.open_orders(args.user)?.into_data().into_inner(),
        format,
        out,
      ),
    },
    InfoSubcommand::FrontendOpenOrders(args) => match &args.dex {
      Some(dex) => write_json(
        &client
          .frontend_open_orders_with_dex(args.user, dex)?
          .into_data()
          .into_inner(),
        format,
        out,
      ),
      None => write_json(
        &client
          .frontend_open_orders(args.user)?
          .into_data()
          .into_inner(),
        format,
        out,
      ),
    },
    InfoSubcommand::OrderStatus(args) => write_json(
      &client
        .order_status(args.user, args.oid.into_inner())?
        .into_data()
        .into_inner(),
      format,
      out,
    ),
    InfoSubcommand::ClearinghouseState(args) => match &args.dex {
      Some(dex) => write_json(
        &client
          .clearinghouse_state_with_dex(args.user, dex)?
          .into_data()
          .into_inner(),
        format,
        out,
      ),
      None => write_json(
        &client
          .clearinghouse_state(args.user)?
          .into_data()
          .into_inner(),
        format,
        out,
      ),
    },
    InfoSubcommand::SpotClearinghouseState(args) => write_json(
      &client
        .spot_clearinghouse_state(args.user)?
        .into_data()
        .into_inner(),
      format,
      out,
    ),
    InfoSubcommand::UserFills(args) => {
      let mut req = UserFillsRequest::new(args.user);
      if args.aggregate_by_time {
        req = req.with_aggregate_by_time(true);
      }
      write_json(
        &client
          .user_fills_with_options(req)?
          .into_data()
          .into_inner(),
        format,
        out,
      )
    }
    InfoSubcommand::UserRole(args) => write_json(
      &client.user_role(args.user)?.into_data().into_inner(),
      format,
      out,
    ),
    InfoSubcommand::UserFees(args) => write_json(
      &client.user_fees(args.user)?.into_data().into_inner(),
      format,
      out,
    ),
    InfoSubcommand::UserRateLimit(args) => write_json(
      &client.user_rate_limit(args.user)?.into_data().into_inner(),
      format,
      out,
    ),
    InfoSubcommand::SubAccounts(args) => write_json(
      &client.sub_accounts(args.user)?.into_data().into_inner(),
      format,
      out,
    ),
    InfoSubcommand::Portfolio(args) => write_json(
      &client.portfolio(args.user)?.into_data().into_inner(),
      format,
      out,
    ),
    InfoSubcommand::Raw(raw) => {
      let payload = raw.load_text()?;
      let bytes = client
        .execute_op(RawInfoOp::new(payload))?
        .into_data()
        .into_inner();
      match serde_json::from_slice::<serde_json::Value>(&bytes) {
        Ok(val) => write_json(&val, format, out),
        Err(_) => {
          out.write_all(&bytes)?;
          if !bytes.ends_with(b"\n") {
            out.write_all(b"\n")?;
          }
          Ok(())
        }
      }
    }
  }
}

fn execute_explorer<W: Write>(
  resolved: &ResolvedCliOptions,
  cmd: &ExplorerCommand,
  out: &mut W,
) -> Result<(), CliError> {
  let format = resolved.output();
  let client = resolved.build_client().explorer();
  match &cmd.action {
    ExplorerSubcommand::Block(args) => {
      if args.action_tag {
        write_json(
          &client
            .block_details_as::<ActionTag>(args.height)?
            .into_data()
            .into_inner(),
          format,
          out,
        )
      } else {
        write_json(
          &client.block_details(args.height)?.into_data().into_inner(),
          format,
          out,
        )
      }
    }
    ExplorerSubcommand::Tx(args) => {
      if args.action_tag {
        write_json(
          &client
            .tx_details_as::<ActionTag>(args.hash)?
            .into_data()
            .into_inner(),
          format,
          out,
        )
      } else {
        write_json(
          &client.tx_details(args.hash)?.into_data().into_inner(),
          format,
          out,
        )
      }
    }
    ExplorerSubcommand::User(args) => {
      if args.action_tag {
        write_json(
          &client
            .user_details_as::<ActionTag>(args.user)?
            .into_data()
            .into_inner(),
          format,
          out,
        )
      } else {
        write_json(
          &client.user_details(args.user)?.into_data().into_inner(),
          format,
          out,
        )
      }
    }
  }
}

fn build_order_action(args: &OrderArgs) -> Result<OrderAction, CliError> {
  if args.tif.is_some() && args.trigger_px.is_some() {
    return Err(CliError::InvalidArgument(Utf8Bytes::from_static(
      "--tif cannot be combined with --trigger-px",
    )));
  }
  if args.is_market && args.trigger_px.is_none() {
    return Err(CliError::InvalidArgument(Utf8Bytes::from_static(
      "--is-market requires --trigger-px",
    )));
  }

  let order_type = match (args.trigger_px, args.tpsl) {
    (Some(trigger_px), Some(tpsl)) => OrderType::trigger(args.is_market, trigger_px, tpsl.into()),
    (Some(_), None) => {
      return Err(CliError::InvalidArgument(Utf8Bytes::from_static(
        "--tpsl (`tp` or `sl`) is required when --trigger-px is set",
      )));
    }
    (None, Some(_)) => {
      return Err(CliError::InvalidArgument(Utf8Bytes::from_static(
        "--trigger-px is required when --tpsl is set",
      )));
    }
    (None, None) => OrderType::limit(args.tif.map_or(Tif::Gtc, Tif::from)),
  };

  let mut wire = OrderWire::new(
    args.asset,
    args.side.is_buy_bool(),
    args.price,
    args.size,
    args.reduce_only,
    order_type,
  );
  if let Some(cloid) = args.cloid {
    wire = wire.with_cloid(cloid);
  }

  let mut action = OrderAction::new(vec![wire]);
  if let Some(grouping) = args.grouping {
    action = action.with_grouping(OrderGrouping::from(grouping));
  }
  match (args.builder, args.builder_fee) {
    (Some(builder), Some(fee)) => {
      action = action.with_builder(BuilderFee::new(builder, fee));
    }
    (Some(_), None) => {
      return Err(CliError::InvalidArgument(Utf8Bytes::from_static(
        "--builder-fee is required when --builder is set",
      )));
    }
    (None, Some(_)) => {
      return Err(CliError::InvalidArgument(Utf8Bytes::from_static(
        "--builder is required when --builder-fee is set",
      )));
    }
    (None, None) => {}
  }

  Ok(action)
}

#[derive(Serialize)]
struct AddressOutput {
  address: alloy_primitives::Address,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DryRunOutput<'a> {
  signer: alloy_primitives::Address,
  network: &'a str,
  endpoint: &'a str,
  digest: alloy_primitives::B256,
  request: crate::exchange::ExchangeRequest<ExchangeAction>,
}

fn format_json_path_key(parent: &str, key: &str) -> String {
  let is_ident = !key.is_empty()
    && key
      .bytes()
      .enumerate()
      .all(|(i, b)| b.is_ascii_alphabetic() || b == b'_' || (i > 0 && b.is_ascii_digit()));
  if is_ident {
    format!("{parent}.{key}")
  } else {
    format!("{parent}[{key:?}]")
  }
}

fn is_hex_case_equivalent(input: &str, output: &str) -> bool {
  input.len() == output.len()
    && output.len() > 2
    && output.starts_with("0x")
    && input.starts_with("0x")
    && output.as_bytes()[2..]
      .iter()
      .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    && input.eq_ignore_ascii_case(output)
}

fn validate_roundtrip_value(
  input: &serde_json::Value,
  output: &serde_json::Value,
  path: &str,
) -> Result<(), CliError> {
  match (input, output) {
    (serde_json::Value::Object(in_map), serde_json::Value::Object(out_map)) => {
      for (key, in_val) in in_map {
        let child_path = format_json_path_key(path, key);
        let Some(out_val) = out_map.get(key) else {
          return Err(CliError::InvalidArgument(crate::cli::utf8_from_string(
            format!("raw exchange action contains unsupported or dropped field `{child_path}`"),
          )));
        };
        validate_roundtrip_value(in_val, out_val, &child_path)?;
      }
      Ok(())
    }
    (serde_json::Value::Array(in_arr), serde_json::Value::Array(out_arr)) => {
      if in_arr.len() != out_arr.len() {
        return Err(CliError::InvalidArgument(crate::cli::utf8_from_string(
          format!(
            "raw exchange action array length changed at `{path}`: input has {} item(s), serialized has {}",
            in_arr.len(),
            out_arr.len()
          ),
        )));
      }
      for (idx, (in_item, out_item)) in in_arr.iter().zip(out_arr.iter()).enumerate() {
        let child_path = format!("{path}[{idx}]");
        validate_roundtrip_value(in_item, out_item, &child_path)?;
      }
      Ok(())
    }
    (serde_json::Value::String(in_s), serde_json::Value::String(out_s))
      if in_s == out_s || is_hex_case_equivalent(in_s, out_s) =>
    {
      Ok(())
    }
    (in_val, out_val) if in_val == out_val => Ok(()),
    _ => Err(CliError::InvalidArgument(crate::cli::utf8_from_string(
      format!("raw exchange action value changed at `{path}` during serialization"),
    ))),
  }
}

fn parse_serde_unknown_field(msg: &str) -> Option<&str> {
  let rest = msg.strip_prefix("unknown field `")?;
  if let Some(field) = rest.strip_suffix("`, there are no fields") {
    return Some(field);
  }
  let (field, _) = rest.split_once("`, expected ")?;
  Some(field)
}

#[derive(Clone)]
enum PathStep {
  Key(String),
  Index(usize),
}

fn collect_key_paths(
  value: &serde_json::Value,
  target_key: &str,
  current: &mut Vec<PathStep>,
  out: &mut Vec<Vec<PathStep>>,
) {
  match value {
    serde_json::Value::Object(map) => {
      if map.contains_key(target_key) {
        out.push(current.clone());
      }
      for (k, v) in map {
        current.push(PathStep::Key(k.clone()));
        collect_key_paths(v, target_key, current, out);
        current.pop();
      }
    }
    serde_json::Value::Array(items) => {
      for (idx, item) in items.iter().enumerate() {
        current.push(PathStep::Index(idx));
        collect_key_paths(item, target_key, current, out);
        current.pop();
      }
    }
    _ => {}
  }
}

fn format_json_path(steps: &[PathStep], leaf_key: &str) -> String {
  use core::fmt::Write as _;

  let mut path = String::from("$");
  for step in steps {
    match step {
      PathStep::Key(k) => path = format_json_path_key(&path, k),
      PathStep::Index(i) => {
        let _ = write!(path, "[{i}]");
      }
    }
  }
  format_json_path_key(&path, leaf_key)
}

fn map_at_path_mut<'a>(
  root: &'a mut serde_json::Value,
  steps: &[PathStep],
) -> Option<&'a mut serde_json::Map<String, serde_json::Value>> {
  let mut cursor = root;
  for step in steps {
    cursor = match (cursor, step) {
      (serde_json::Value::Object(map), PathStep::Key(k)) => map.get_mut(k)?,
      (serde_json::Value::Array(arr), PathStep::Index(i)) => arr.get_mut(*i)?,
      _ => return None,
    };
  }
  cursor.as_object_mut()
}

fn rename_map_key(
  map: &mut serde_json::Map<String, serde_json::Value>,
  from_key: &str,
  to_key: &str,
) {
  let replaced = core::mem::take(map)
    .into_iter()
    .map(|(k, v)| {
      if k == from_key {
        (to_key.to_owned(), v)
      } else {
        (k, v)
      }
    })
    .collect();
  *map = replaced;
}

fn locate_unknown_field_path(input: &serde_json::Value) -> Option<String> {
  let baseline_msg = ExchangeAction::deserialize(input).err()?.to_string();
  let field = parse_serde_unknown_field(&baseline_msg)?;
  let old_prefix = format!("unknown field `{field}`");

  let mut candidates = Vec::new();
  let mut current = Vec::new();
  collect_key_paths(input, field, &mut current, &mut candidates);

  let mut patched = input.clone();
  for steps in candidates {
    let probe = {
      let Some(map) = map_at_path_mut(&mut patched, &steps) else {
        continue;
      };
      // Immediate lexicographical successor of `field`, preserving map iteration order.
      let mut candidate = format!("{field}\0");
      while map.contains_key(&candidate) {
        candidate.push('\0');
      }
      rename_map_key(map, field, &candidate);
      candidate
    };

    let expected_msg = baseline_msg.replacen(&old_prefix, &format!("unknown field `{probe}`"), 1);
    let matched = match ExchangeAction::deserialize(&patched) {
      Err(err) => err.to_string() == expected_msg,
      Ok(_) => false,
    };

    if let Some(map) = map_at_path_mut(&mut patched, &steps) {
      rename_map_key(map, &probe, field);
    }

    if matched {
      return Some(format_json_path(&steps, field));
    }
  }
  None
}

fn parse_raw_exchange_action(text: &str) -> Result<ExchangeAction, CliError> {
  let input: serde_json::Value = serde_json::from_str(text)?;
  let action: ExchangeAction = match serde_json::from_str(text) {
    Ok(action) => action,
    Err(err) => {
      if err.to_string().starts_with("unknown field `")
        && let Some(path) = locate_unknown_field_path(&input)
      {
        return Err(CliError::InvalidArgument(crate::cli::utf8_from_string(
          format!("raw exchange action contains unsupported or dropped field `{path}`"),
        )));
      }
      return Err(CliError::Json(err));
    }
  };
  let output = serde_json::to_value(&action)?;
  validate_roundtrip_value(&input, &output, "$")?;
  Ok(action)
}

fn build_exchange_action(
  cmd: &ExchangeCommand,
  network: crate::http::Network,
  nonce: u64,
  vault_address: Option<alloy_primitives::Address>,
  expires_after: Option<u64>,
) -> Result<
  (
    ExchangeAction,
    u64,
    Option<alloy_primitives::Address>,
    Option<u64>,
  ),
  CliError,
> {
  let chain = network.chain();
  Ok(match cmd.action() {
    ExchangeSubcommand::Address => unreachable!("handled above"),
    ExchangeSubcommand::Order(args) => (
      ExchangeAction::Order(build_order_action(args)?),
      nonce,
      vault_address,
      expires_after,
    ),
    ExchangeSubcommand::Cancel(args) => (
      ExchangeAction::Cancel(CancelAction::new(vec![CancelWire::new(
        args.asset, args.oid,
      )])),
      nonce,
      vault_address,
      expires_after,
    ),
    ExchangeSubcommand::CancelByCloid(args) => (
      ExchangeAction::CancelByCloid(CancelByCloidAction::new(vec![CancelByCloidWire::new(
        args.asset, args.cloid,
      )])),
      nonce,
      vault_address,
      expires_after,
    ),
    ExchangeSubcommand::ScheduleCancel(args) => {
      let action = match args.time {
        Some(ts) => ScheduleCancelAction::at(ts),
        None => ScheduleCancelAction::clear(),
      };
      (
        ExchangeAction::ScheduleCancel(action),
        nonce,
        vault_address,
        expires_after,
      )
    }
    ExchangeSubcommand::UpdateLeverage(args) => (
      ExchangeAction::UpdateLeverage(UpdateLeverageAction::new(
        args.asset,
        !args.isolated,
        args.leverage,
      )),
      nonce,
      vault_address,
      expires_after,
    ),
    ExchangeSubcommand::UpdateIsolatedMargin(args) => (
      ExchangeAction::UpdateIsolatedMargin(UpdateIsolatedMarginAction::new(
        args.asset,
        args.side.is_buy_bool(),
        args.ntli,
      )),
      nonce,
      vault_address,
      expires_after,
    ),
    ExchangeSubcommand::Noop => (
      ExchangeAction::Noop(NoopAction),
      nonce,
      vault_address,
      expires_after,
    ),
    ExchangeSubcommand::UsdSend(args) => (
      ExchangeAction::UsdSend(UsdSendAction::new(
        chain,
        args.signature_chain_id.unwrap_or_default(),
        args.destination,
        args.amount,
        nonce,
      )),
      nonce,
      None,
      None,
    ),
    ExchangeSubcommand::SpotSend(args) => (
      ExchangeAction::SpotSend(SpotSendAction::new(
        chain,
        args.signature_chain_id.unwrap_or_default(),
        args.destination,
        Utf8Bytes::copy_from_str(args.token.as_str()),
        args.amount,
        nonce,
      )),
      nonce,
      None,
      None,
    ),
    ExchangeSubcommand::Withdraw(args) => (
      ExchangeAction::Withdraw3(Withdraw3Action::new(
        chain,
        args.signature_chain_id.unwrap_or_default(),
        args.destination,
        args.amount,
        nonce,
      )),
      nonce,
      None,
      None,
    ),
    ExchangeSubcommand::UsdClassTransfer(args) => (
      ExchangeAction::UsdClassTransfer(UsdClassTransferAction::new(
        chain,
        args.signature_chain_id.unwrap_or_default(),
        Utf8Bytes::copy_from_str(args.amount.as_str()),
        args.to_perp,
        nonce,
      )),
      nonce,
      None,
      None,
    ),
    ExchangeSubcommand::ApproveAgent(args) => (
      ExchangeAction::ApproveAgent(ApproveAgentAction::new(
        chain,
        args.signature_chain_id.unwrap_or_default(),
        args.agent_address,
        args.agent_name.as_deref().map(Utf8Bytes::copy_from_str),
        nonce,
      )),
      nonce,
      None,
      None,
    ),
    ExchangeSubcommand::ApproveBuilderFee(args) => (
      ExchangeAction::ApproveBuilderFee(ApproveBuilderFeeAction::new(
        chain,
        args.signature_chain_id.unwrap_or_default(),
        args.builder,
        Utf8Bytes::copy_from_str(args.max_fee_rate.as_str()),
        nonce,
      )),
      nonce,
      None,
      None,
    ),
    ExchangeSubcommand::VaultTransfer(args) => (
      ExchangeAction::VaultTransfer(VaultTransferAction::new(
        args.vault,
        !args.withdraw,
        args.usd,
      )),
      nonce,
      None,
      expires_after,
    ),
    ExchangeSubcommand::SetReferrer(args) => (
      ExchangeAction::SetReferrer(SetReferrerAction::new(Utf8Bytes::copy_from_str(
        args.code.as_str(),
      ))),
      nonce,
      None,
      expires_after,
    ),
    ExchangeSubcommand::Raw(raw) => {
      let text = raw.load_text()?;
      let action = parse_raw_exchange_action(&text)?;
      (action, nonce, vault_address, expires_after)
    }
  })
}

fn execute_exchange<W: Write>(
  resolved: &ResolvedCliOptions,
  cmd: &ExchangeCommand,
  now_ms: u64,
  out: &mut W,
) -> Result<(), CliError> {
  let format = resolved.output();

  if cmd.action().is_address() {
    let signer = resolved.resolve_signer()?;
    return write_json(
      &AddressOutput {
        address: signer.address(),
      },
      format,
      out,
    );
  }

  let signing = resolved.resolve_signing(now_ms)?;
  let network = resolved.client().network();
  let (action, effective_nonce, vault, expires) = build_exchange_action(
    cmd,
    network,
    signing.nonce(),
    signing.vault_address(),
    signing.expires_after(),
  )?;

  let digest = action.signing_hash(network, effective_nonce, vault, expires)?;
  let signed = signing
    .signer()
    .sign_action(action, network, effective_nonce, vault, expires)?;

  if signing.is_dry_run() {
    let preview = DryRunOutput {
      signer: signing.signer().address(),
      network: network.as_str(),
      endpoint: resolved.client().endpoints().exchange_url().as_str(),
      digest,
      request: signed,
    };
    return write_json(&preview, format, out);
  }

  let client = resolved.build_client().exchange();
  let response = client.send_signed_action(signed)?.into_data().into_inner();
  write_json(&response, format, out)
}

#[cfg(test)]
mod tests;
