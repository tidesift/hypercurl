//! Command execution engine for the `hypercurl` CLI.

use std::{
  io::Write,
  time::{SystemTime, UNIX_EPOCH},
};

use serde::Serialize;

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
    CancelByCloidWire, CancelStatus, CancelWire, ExchangeAction, ExchangeResponse,
    ExchangeResponseData, NoopAction, OrderAction, OrderGrouping, OrderStatus, OrderType,
    OrderWire, ScheduleCancelAction, SetReferrerAction, SpotSendAction, Tif, TwapCancelStatus,
    TwapOrderStatus, UpdateIsolatedMarginAction, UpdateLeverageAction, UsdClassTransferAction,
    UsdSendAction, VaultTransferAction, Withdraw3Action,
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

fn write_exchange_response<W: Write>(
  response: &ExchangeResponse,
  format: OutputFormat,
  out: &mut W,
) -> Result<(), CliError> {
  write_json(response, format, out)?;
  let rejected = match response {
    ExchangeResponse::Err(_) => true,
    ExchangeResponse::Ok(ExchangeResponseData::Order(data)) => data
      .statuses()
      .iter()
      .any(|status| matches!(status, OrderStatus::Error(_))),
    ExchangeResponse::Ok(ExchangeResponseData::Cancel(data)) => data
      .statuses()
      .iter()
      .any(|status| matches!(status, CancelStatus::Error(_))),
    ExchangeResponse::Ok(ExchangeResponseData::TwapOrder(data)) => {
      matches!(data.status(), TwapOrderStatus::Error(_))
    }
    ExchangeResponse::Ok(ExchangeResponseData::TwapCancel(data)) => {
      matches!(data.status(), TwapCancelStatus::Error(_))
    }
    ExchangeResponse::Ok(_) => false,
  };
  if rejected {
    Err(CliError::ExchangeRejected)
  } else {
    Ok(())
  }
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
  let (action, nonce, vault_address, mut expires_after) = match cmd.action() {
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
      let action: ExchangeAction = serde_json::from_str(&text)?;
      (action, nonce, vault_address, expires_after)
    }
  };

  if action.is_user_signed() && !matches!(&action, ExchangeAction::MultiSig(_)) {
    if cmd.signing().expires_after().is_some() || cmd.signing().expires_in().is_some() {
      return Err(CliError::InvalidArgument(Utf8Bytes::from_static(
        "--expires-in and --expires-after are not supported for user-signed actions",
      )));
    }
    expires_after = None;
  }

  Ok((action, nonce, vault_address, expires_after))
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
  write_exchange_response(&response, format, out)
}

#[cfg(test)]
mod tests;
