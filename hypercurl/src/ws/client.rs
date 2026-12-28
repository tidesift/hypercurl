use core::{fmt, time::Duration};
use std::{collections::VecDeque, time::Instant};

#[cfg(feature = "signing")]
use alloy_primitives::Address;
use hypercurl_proto::{
  HttpOperation,
  ws::{
    WsEvent, WsOutboundMessage, WsPostDecodeError, WsPostFailure, WsRawPostResponse, WsSession,
    decode_post_operation,
  },
};
#[cfg(feature = "signing")]
use hypercurl_proto::{
  http::exchange::ExchangeOp,
  signing::{SignableAction, Signer},
};
#[cfg(feature = "signing")]
use hypercurl_types::exchange::ExchangeResponse;
use hypercurl_types::ws::Subscription;

use super::{
  ResolvedWsOptions, SyncWsConnector, SyncWsTransport, WsError, WsFrame, WsOptions,
  WsPostTransportError,
};
#[cfg(feature = "tungstenite")]
use super::{TungsteniteConnector, TungsteniteTransport};

/// Error returned by synchronous [`Client`] operations backed by `tungstenite`.
#[cfg(feature = "tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tungstenite")))]
pub type WsClientError = WsError<<TungsteniteTransport as SyncWsTransport>::Error>;

/// Synchronous WebSocket client driven by [`WsSession`] and a pluggable
/// [`SyncWsConnector`] (defaulting to `TungsteniteConnector` when the `tungstenite` feature is
/// enabled).
pub struct Client<C: SyncWsConnector> {
  options: ResolvedWsOptions,
  connector: C,
  transport: Option<C::Transport>,
  session: WsSession,
  started_at: Instant,
  #[cfg(test)]
  now_ms_override: Option<u64>,
  deferred_events: VecDeque<WsEvent>,
  pending_error: Option<<C::Transport as SyncWsTransport>::Error>,
  closed: bool,
}

impl<C> fmt::Debug for Client<C>
where
  C: SyncWsConnector + fmt::Debug,
  C::Transport: fmt::Debug,
{
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Client")
      .field("options", &self.options)
      .field("connector", &self.connector)
      .field("transport", &self.transport)
      .field("session", &self.session)
      .field("started_at", &self.started_at)
      .field("deferred_events", &self.deferred_events)
      .field("has_pending_error", &self.pending_error.is_some())
      .field("closed", &self.closed)
      .finish()
  }
}

#[cfg(feature = "tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tungstenite")))]
impl Client<TungsteniteConnector> {
  /// Connects synchronously to Hyperliquid's official mainnet WebSocket endpoint.
  pub fn connect_mainnet() -> Result<Self, WsClientError> {
    Self::connect_options(&WsOptions::mainnet())
  }

  /// Connects synchronously to Hyperliquid's official testnet WebSocket endpoint.
  pub fn connect_testnet() -> Result<Self, WsClientError> {
    Self::connect_options(&WsOptions::testnet())
  }

  /// Resolves `options` and connects synchronously using [`TungsteniteConnector`].
  pub fn connect_options(options: &WsOptions) -> Result<Self, WsClientError> {
    Self::connect_with_connector(options, TungsteniteConnector::new())
  }
}

impl<C: SyncWsConnector> Client<C> {
  /// Resolves `options` and connects synchronously using the custom [`SyncWsConnector`] `connector`.
  pub fn connect_with_connector(
    options: &WsOptions,
    connector: C,
  ) -> Result<Self, WsError<<C::Transport as SyncWsTransport>::Error>> {
    let resolved = options.resolve()?;
    Self::connect_resolved(resolved, connector)
  }

  /// Connects synchronously from pre-validated [`ResolvedWsOptions`] and a custom `connector`.
  pub fn connect_resolved(
    options: ResolvedWsOptions,
    connector: C,
  ) -> Result<Self, WsError<<C::Transport as SyncWsTransport>::Error>> {
    let transport = connector
      .connect(options.connect_options())
      .map_err(WsError::Transport)?;
    let started_at = Instant::now();
    let mut session = WsSession::new(options.session_config());
    session.handle_connected(0);
    Ok(Self {
      options,
      connector,
      transport: Some(transport),
      session,
      started_at,
      #[cfg(test)]
      now_ms_override: None,
      deferred_events: VecDeque::new(),
      pending_error: None,
      closed: false,
    })
  }

  /// Returns the validated [`ResolvedWsOptions`] for this client.
  #[inline(always)]
  pub const fn options(&self) -> &ResolvedWsOptions {
    &self.options
  }

  /// Returns a reference to the underlying Sans-I/O [`WsSession`].
  #[inline(always)]
  pub const fn session(&self) -> &WsSession {
    &self.session
  }

  /// Registers and sends a WebSocket subscription.
  ///
  /// Returns `Ok(true)` if newly subscribed, or `Ok(false)` if an equivalent canonical
  /// subscription is already active or pending.
  pub fn subscribe(
    &mut self,
    subscription: Subscription,
  ) -> Result<bool, WsError<<C::Transport as SyncWsTransport>::Error>> {
    let added = self.session.subscribe(subscription)?;
    if added {
      self.flush_outbound_direct()?;
    }
    Ok(added)
  }

  /// Unsubscribes from a tracked subscription.
  pub fn unsubscribe(
    &mut self,
    subscription: &Subscription,
  ) -> Result<bool, WsError<<C::Transport as SyncWsTransport>::Error>> {
    let removed = self.session.unsubscribe(subscription)?;
    if removed {
      self.flush_outbound_direct()?;
    }
    Ok(removed)
  }

  /// Sends a manual application-level heartbeat ping (`{"method":"ping"}`).
  pub fn send_ping(&mut self) -> Result<bool, WsError<<C::Transport as SyncWsTransport>::Error>> {
    let queued = self.session.send_ping()?;
    if queued {
      self.flush_outbound_direct()?;
    }
    Ok(queued)
  }

  /// Sends any `/info` or `/exchange` [`HttpOperation`] over WebSocket `"method": "post"` and
  /// returns its client correlation ID without blocking for the response.
  pub fn post_operation<Op: HttpOperation + ?Sized>(
    &mut self,
    op: &Op,
  ) -> Result<u64, WsError<<C::Transport as SyncWsTransport>::Error>> {
    let now_ms = self.now_ms();
    let id = self.session.post_operation(now_ms, op)?;
    if let Err(err) = self.flush_outbound() {
      return match err {
        WsError::Transport(cause) => {
          self.on_connection_loss(None, None);
          let mut initiating_failure = None;
          while let Some(event) = self.session.poll_event() {
            match event {
              WsEvent::PostFailed(failure) if failure.id() == id => {
                initiating_failure = Some(failure);
              }
              event => self.deferred_events.push_back(event),
            }
          }
          let failure = initiating_failure.expect("admitted post has a disconnect outcome");
          Err(WsError::PostTransport(WsPostTransportError::new(
            failure, cause,
          )))
        }
        other => Err(other),
      };
    }
    Ok(id)
  }

  /// Pops the next already-buffered [`WsEvent`] without blocking on socket I/O.
  #[inline]
  pub fn try_next_event(&mut self) -> Option<WsEvent> {
    if let Some(ev) = self.deferred_events.pop_front() {
      return Some(ev);
    }
    self.session.poll_event()
  }

  /// Cleanly closes the WebSocket connection and disables further reconnection.
  pub fn close(&mut self) -> Result<(), WsError<<C::Transport as SyncWsTransport>::Error>> {
    self.closed = true;
    self.pending_error = None;
    self.session.handle_disconnected();
    if let Some(mut transport) = self.transport.take() {
      transport.close().map_err(WsError::Transport)?;
    }
    Ok(())
  }

  fn flush_outbound(&mut self) -> Result<(), WsError<<C::Transport as SyncWsTransport>::Error>> {
    if self.transport.is_none() {
      return Ok(());
    }
    loop {
      let now_ms = self.now_ms();
      let Some(msg) = self.session.poll_transmit(now_ms) else {
        break;
      };
      let Some(transport) = self.transport.as_mut() else {
        break;
      };
      send_outbound_frame(transport, msg).map_err(WsError::Transport)?;
    }
    Ok(())
  }

  fn flush_outbound_direct(
    &mut self,
  ) -> Result<(), WsError<<C::Transport as SyncWsTransport>::Error>> {
    match self.flush_outbound() {
      Err(WsError::Transport(err)) => {
        self.on_connection_loss(None, None);
        Err(WsError::Transport(err))
      }
      other => other,
    }
  }

  fn on_connection_loss(
    &mut self,
    reason: Option<&str>,
    cause: Option<<C::Transport as SyncWsTransport>::Error>,
  ) {
    if let Some(mut transport) = self.transport.take() {
      let _ = transport.close();
    }
    match reason {
      Some(reason) => self.session.handle_disconnected_because(reason),
      None => self.session.handle_disconnected(),
    }
    self.pending_error = cause;
    if !self.options.reconnect_policy().is_enabled() {
      self.closed = true;
    }
  }

  fn reconnect_or_fail(
    &mut self,
    mut last_err: Option<<C::Transport as SyncWsTransport>::Error>,
  ) -> Result<(), WsError<<C::Transport as SyncWsTransport>::Error>> {
    if self.closed {
      return Err(WsError::Closed);
    }
    let policy = self.options.reconnect_policy();
    let mut attempt = 0u32;
    while let Some(delay) = policy.delay_for_attempt(attempt) {
      std::thread::sleep(delay);
      match self.connector.connect(self.options.connect_options()) {
        Ok(transport) => {
          self.transport = Some(transport);
          let now_ms = self.now_ms();
          self.session.handle_connected(now_ms);
          return Ok(());
        }
        Err(err) => {
          last_err = Some(err);
          attempt = attempt.saturating_add(1);
        }
      }
    }

    self.closed = true;
    match last_err {
      Some(err) => Err(WsError::Transport(err)),
      None => Err(WsError::Closed),
    }
  }

  fn compute_read_timeout(&self, now_ms: u64) -> Option<Duration> {
    let session_wait = self.session.poll_timeout().map(|deadline| {
      let remaining = deadline.saturating_sub(now_ms).max(1);
      Duration::from_millis(remaining)
    });
    match (session_wait, self.options.read_timeout()) {
      (Some(a), Some(b)) => Some(a.min(b)),
      (Some(a), None) => Some(a),
      (None, Some(b)) => Some(b),
      (None, None) => None,
    }
  }

  #[inline]
  fn now_ms(&self) -> u64 {
    #[cfg(test)]
    if let Some(now_ms) = self.now_ms_override {
      return now_ms;
    }
    u64::try_from(self.started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
  }

  fn take_session_event(&mut self) -> Option<(WsEvent, Option<String>)> {
    let (event, raw) = self.session.poll_event_with_raw()?;
    if matches!(event, WsEvent::HeartbeatTimeout) {
      let reason = format!("no pong for {} ms", self.session.config().pong_timeout_ms());
      self.on_connection_loss(Some(&reason), None);
    }
    Some((event, raw))
  }
}

impl<C> Client<C>
where
  C: SyncWsConnector,
  <C::Transport as SyncWsTransport>::Error: fmt::Display,
{
  /// Executes any `/info` or `/exchange` [`HttpOperation`] synchronously over WebSocket `post`.
  ///
  /// Interleaved streaming events arriving while waiting for the correlated response are buffered
  /// in FIFO order and returned by subsequent [`next_event`](Self::next_event) /
  /// [`try_next_event`](Self::try_next_event) calls so no streaming frames are dropped.
  pub fn execute_op<Op: HttpOperation + ?Sized>(
    &mut self,
    op: &Op,
  ) -> Result<Op::Output, WsError<<C::Transport as SyncWsTransport>::Error>> {
    let id = self.post_operation(op)?;
    let (response, raw) = self.wait_for_post_response(id)?;
    match decode_post_operation(op, &response) {
      Ok(output) => Ok(output),
      Err(err @ WsPostDecodeError::ServerError(_)) => Err(WsError::PostDecode(err)),
      Err(_) => Err(WsError::PostFailed(WsPostFailure::unknown_with_response(
        id, &raw,
      ))),
    }
  }

  /// Signs a Hyperliquid `/exchange` action and executes it synchronously over WebSocket `post`.
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn execute_signed_action<A, S>(
    &mut self,
    signer: &S,
    action: A,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<ExchangeResponse, WsError<<C::Transport as SyncWsTransport>::Error>>
  where
    A: SignableAction,
    S: Signer,
  {
    let signed = signer.sign_action(
      action,
      self.options.network(),
      nonce,
      vault_address,
      expires_after,
    )?;
    let op = ExchangeOp::new(signed);
    self.execute_op(&op)
  }

  /// Pumps the connection until the next [`WsEvent`] is available.
  ///
  /// Automatically drives outbound pacing, keepalive `ping` / `pong` heartbeats, RFC 6455 control
  /// frames, `post` timeouts, and (when configured via [`ReconnectPolicy`](super::ReconnectPolicy))
  /// exponential-backoff reconnection with automatic subscription replay. Inbound text frames that
  /// cannot be decoded are returned as [`WsEvent::Unreadable`].
  pub fn next_event(
    &mut self,
  ) -> Result<WsEvent, WsError<<C::Transport as SyncWsTransport>::Error>> {
    if let Some(ev) = self.deferred_events.pop_front() {
      return Ok(ev);
    }
    self.pump_next_session_event().map(|(event, _)| event)
  }

  fn wait_for_post_response(
    &mut self,
    target_id: u64,
  ) -> Result<(WsRawPostResponse, String), WsError<<C::Transport as SyncWsTransport>::Error>> {
    loop {
      let (event, raw) = self.pump_next_session_event()?;
      match (event, raw) {
        (WsEvent::PostResponse(resp), Some(raw)) if resp.id() == target_id => {
          return Ok((resp, raw));
        }
        (WsEvent::PostFailed(failure), _) if failure.id() == target_id => {
          return Err(WsError::PostFailed(failure));
        }
        (other, _) => self.deferred_events.push_back(other),
      }
    }
  }

  fn pump_next_session_event(
    &mut self,
  ) -> Result<(WsEvent, Option<String>), WsError<<C::Transport as SyncWsTransport>::Error>> {
    loop {
      if let Some(ev) = self.take_session_event() {
        return Ok(ev);
      }

      if self.closed {
        return match self.pending_error.take() {
          Some(err) => Err(WsError::Transport(err)),
          None => Err(WsError::Closed),
        };
      }

      if self.transport.is_none() {
        let cause = self.pending_error.take();
        self.reconnect_or_fail(cause)?;
        if let Err(err) = self.flush_outbound() {
          match err {
            WsError::Transport(t_err) => {
              let reason = t_err.to_string();
              self.on_connection_loss(Some(&reason), Some(t_err));
            }
            other => return Err(other),
          }
        }
        continue;
      }

      let now_ms = self.now_ms();
      if self
        .session
        .poll_timeout()
        .is_some_and(|deadline| deadline <= now_ms)
      {
        self.session.handle_timeout(now_ms);
        continue;
      }

      if let Err(err) = self.flush_outbound() {
        match err {
          WsError::Transport(t_err) => {
            let reason = t_err.to_string();
            self.on_connection_loss(Some(&reason), Some(t_err));
            continue;
          }
          other => return Err(other),
        }
      }

      if let Some(ev) = self.take_session_event() {
        return Ok(ev);
      }

      let now_ms = self.now_ms();
      let timeout = self.compute_read_timeout(now_ms);
      let read_res = match self.transport.as_mut() {
        Some(transport) => transport.read_frame(timeout),
        None => continue,
      };

      match read_res {
        Ok(Some(WsFrame::Text(text))) => {
          let now_ms = self.now_ms();
          self.session.handle_text_or_keep(now_ms, &text)?;
        }
        Ok(Some(WsFrame::Ping(payload))) => {
          if let Some(transport) = self.transport.as_mut()
            && let Err(err) = transport.send_frame(WsFrame::Pong(payload))
          {
            let reason = err.to_string();
            self.on_connection_loss(Some(&reason), Some(err));
          }
        }
        Ok(Some(WsFrame::Pong(_) | WsFrame::Binary(_))) => {}
        Ok(Some(WsFrame::Close)) => {
          self.on_connection_loss(Some("closed by the server"), None);
        }
        Ok(None) => {
          let now_ms = self.now_ms();
          self.session.handle_timeout(now_ms);
        }
        Err(err) => {
          let reason = err.to_string();
          self.on_connection_loss(Some(&reason), Some(err));
        }
      }
    }
  }
}

fn send_outbound_frame<T: SyncWsTransport>(
  transport: &mut T,
  msg: WsOutboundMessage,
) -> Result<(), T::Error> {
  transport.send_frame(WsFrame::Text(msg.into_string()))
}

#[cfg(test)]
mod tests;
