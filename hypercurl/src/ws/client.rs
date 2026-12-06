use core::time::Duration;
use std::{collections::VecDeque, time::Instant};

#[cfg(feature = "signing")]
use alloy_primitives::Address;
use hypercurl_proto::{
  HttpOperation,
  ws::{WsEvent, WsOutboundMessage, WsRawPostResponse, WsSession, decode_post_operation},
};
#[cfg(feature = "signing")]
use hypercurl_proto::{
  http::exchange::ExchangeOp,
  signing::{SignableAction, Signer},
};
#[cfg(feature = "signing")]
use hypercurl_types::exchange::ExchangeResponse;
use hypercurl_types::ws::Subscription;

use super::{ResolvedWsOptions, SyncWsConnector, SyncWsTransport, WsError, WsFrame, WsOptions};

/// Error returned by synchronous [`Client`] operations backed by `tungstenite`.
#[cfg(feature = "tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tungstenite")))]
pub type WsClientError = WsError<tungstenite::Error>;

/// Synchronous [`SyncWsTransport`] backed by `tungstenite` + `rustls` (`webpki-roots`).
#[cfg(feature = "tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tungstenite")))]
#[derive(Debug)]
pub struct TungsteniteTransport {
  socket: tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>>,
}

#[cfg(feature = "tungstenite")]
impl TungsteniteTransport {
  fn set_read_timeout(&mut self, timeout: Option<Duration>) -> Result<(), tungstenite::Error> {
    let tcp = match self.socket.get_ref() {
      tungstenite::stream::MaybeTlsStream::Plain(tcp) => tcp,
      tungstenite::stream::MaybeTlsStream::Rustls(tls) => tls.get_ref(),
      _ => return Ok(()),
    };
    tcp
      .set_read_timeout(timeout)
      .map_err(tungstenite::Error::Io)
  }
}

#[cfg(feature = "tungstenite")]
impl SyncWsTransport for TungsteniteTransport {
  type Error = tungstenite::Error;

  fn send_frame(&mut self, frame: WsFrame) -> Result<(), Self::Error> {
    self.socket.send(super::tls::frame_to_tungstenite(frame))
  }

  fn read_frame(&mut self, timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
    self.set_read_timeout(timeout)?;
    loop {
      match self.socket.read() {
        Ok(msg) => {
          if let Some(frame) = super::tls::tungstenite_to_frame(msg) {
            return Ok(Some(frame));
          }
        }
        Err(tungstenite::Error::Io(ref err))
          if matches!(
            err.kind(),
            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
          ) =>
        {
          return Ok(None);
        }
        Err(tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed) => {
          return Ok(Some(WsFrame::Close));
        }
        Err(err) => return Err(err),
      }
    }
  }

  fn close(&mut self) -> Result<(), Self::Error> {
    match self.socket.close(None) {
      Ok(()) | Err(tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed) => {
        Ok(())
      }
      Err(err) => Err(err),
    }
  }
}

/// Synchronous [`SyncWsConnector`] establishing `ws://` and `wss://` connections with
/// `tungstenite` and an explicit `rustls` (`aws-lc-rs` + `webpki-roots`) client configuration.
#[cfg(feature = "tungstenite")]
#[cfg_attr(docsrs, doc(cfg(feature = "tungstenite")))]
#[derive(Debug, Copy, Clone, Default)]
pub struct TungsteniteConnector;

#[cfg(feature = "tungstenite")]
impl SyncWsConnector for TungsteniteConnector {
  type Transport = TungsteniteTransport;

  fn connect(
    &self,
    options: &ResolvedWsOptions,
  ) -> Result<Self::Transport, <Self::Transport as SyncWsTransport>::Error> {
    use std::net::{TcpStream, ToSocketAddrs};

    let url = options.ws_url();
    let host = url.host_str().ok_or_else(|| {
      tungstenite::Error::Io(std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "WebSocket URL is missing a host",
      ))
    })?;
    let port = url.port_or_known_default().ok_or_else(|| {
      tungstenite::Error::Io(std::io::Error::new(
        std::io::ErrorKind::InvalidInput,
        "WebSocket URL is missing a port",
      ))
    })?;

    let addrs: Vec<_> = (host, port)
      .to_socket_addrs()
      .map_err(tungstenite::Error::Io)?
      .collect();
    if addrs.is_empty() {
      return Err(tungstenite::Error::Io(std::io::Error::new(
        std::io::ErrorKind::AddrNotAvailable,
        "DNS resolution returned no socket addresses",
      )));
    }

    let mut last_err = None;
    let mut stream = None;
    for addr in addrs {
      let res = match options.connect_timeout() {
        Some(timeout) => TcpStream::connect_timeout(&addr, timeout),
        None => TcpStream::connect(addr),
      };
      match res {
        Ok(tcp) => {
          stream = Some(tcp);
          break;
        }
        Err(err) => last_err = Some(err),
      }
    }
    let tcp = match stream {
      Some(tcp) => tcp,
      None => {
        return Err(tungstenite::Error::Io(last_err.unwrap_or_else(|| {
          std::io::Error::new(
            std::io::ErrorKind::NotConnected,
            "failed to connect TCP stream",
          )
        })));
      }
    };

    let _ = tcp.set_nodelay(true);
    if let Some(timeout) = options.connect_timeout() {
      let _ = tcp.set_read_timeout(Some(timeout));
      let _ = tcp.set_write_timeout(Some(timeout));
    }

    let req = super::tls::build_handshake_request(options)?;
    let connector = if url.scheme() == "wss" {
      tungstenite::Connector::Rustls(super::tls::shared_rustls_config())
    } else {
      tungstenite::Connector::Plain
    };

    let (socket, _response) = tungstenite::client_tls_with_config(req, tcp, None, Some(connector))
      .map_err(|err| match err {
        tungstenite::HandshakeError::Failure(inner) => inner,
        tungstenite::HandshakeError::Interrupted(_) => tungstenite::Error::Io(std::io::Error::new(
          std::io::ErrorKind::WouldBlock,
          "WebSocket handshake interrupted",
        )),
      })?;

    // Clear write timeout after handshake so large writes don't fail unexpectedly.
    match socket.get_ref() {
      tungstenite::stream::MaybeTlsStream::Plain(tcp) => {
        let _ = tcp.set_write_timeout(None);
      }
      tungstenite::stream::MaybeTlsStream::Rustls(tls) => {
        let _ = tls.get_ref().set_write_timeout(None);
      }
      _ => {}
    }

    Ok(TungsteniteTransport { socket })
  }
}

/// Synchronous Layer 2 WebSocket client driven by [`WsSession`] and a pluggable
/// [`SyncWsConnector`] (defaulting to [`TungsteniteConnector`] when the `tungstenite` feature is
/// enabled).
#[derive(Debug)]
pub struct Client<C: SyncWsConnector> {
  options: ResolvedWsOptions,
  connector: C,
  transport: Option<C::Transport>,
  session: WsSession,
  started_at: Instant,
  deferred_events: VecDeque<WsEvent>,
  closed: bool,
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
    Self::connect_with_connector(options, TungsteniteConnector)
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
    let transport = connector.connect(&options).map_err(WsError::Transport)?;
    let started_at = Instant::now();
    let mut session = WsSession::new(options.session_config());
    session.handle_connected(0);
    Ok(Self {
      options,
      connector,
      transport: Some(transport),
      session,
      started_at,
      deferred_events: VecDeque::new(),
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
      self.flush_outbound()?;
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
      self.flush_outbound()?;
    }
    Ok(removed)
  }

  /// Sends a manual application-level heartbeat ping (`{"method":"ping"}`).
  pub fn send_ping(&mut self) -> Result<bool, WsError<<C::Transport as SyncWsTransport>::Error>> {
    let queued = self.session.send_ping()?;
    if queued {
      self.flush_outbound()?;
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
    self.flush_outbound()?;
    Ok(id)
  }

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
    let response = self.wait_for_post_response(id)?;
    decode_post_operation(op, &response).map_err(WsError::PostDecode)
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

  /// Pops the next already-buffered [`WsEvent`] without blocking on socket I/O.
  #[inline]
  pub fn try_next_event(&mut self) -> Option<WsEvent> {
    if let Some(ev) = self.deferred_events.pop_front() {
      return Some(ev);
    }
    self.session.poll_event()
  }

  /// Pumps the connection until the next [`WsEvent`] is available.
  ///
  /// Automatically drives outbound pacing, keepalive `ping` / `pong` heartbeats, RFC 6455 control
  /// frames, `post` timeouts, and (when configured via [`ReconnectPolicy`](super::ReconnectPolicy))
  /// exponential-backoff reconnection with automatic subscription replay.
  pub fn next_event(
    &mut self,
  ) -> Result<WsEvent, WsError<<C::Transport as SyncWsTransport>::Error>> {
    if let Some(ev) = self.deferred_events.pop_front() {
      return Ok(ev);
    }
    self.pump_next_session_event()
  }

  /// Cleanly closes the WebSocket connection and disables further reconnection.
  pub fn close(&mut self) -> Result<(), WsError<<C::Transport as SyncWsTransport>::Error>> {
    self.closed = true;
    self.session.handle_disconnected();
    if let Some(mut transport) = self.transport.take() {
      transport.close().map_err(WsError::Transport)?;
    }
    Ok(())
  }

  fn wait_for_post_response(
    &mut self,
    target_id: u64,
  ) -> Result<WsRawPostResponse, WsError<<C::Transport as SyncWsTransport>::Error>> {
    loop {
      let ev = self.pump_next_session_event()?;
      match ev {
        WsEvent::PostResponse(resp) if resp.id() == target_id => return Ok(resp),
        WsEvent::PostFailed { id, reason } if id == target_id => {
          return Err(WsError::PostFailed { id, reason });
        }
        other => self.deferred_events.push_back(other),
      }
    }
  }

  fn pump_next_session_event(
    &mut self,
  ) -> Result<WsEvent, WsError<<C::Transport as SyncWsTransport>::Error>> {
    loop {
      if let Some(ev) = self.session.poll_event() {
        if matches!(ev, WsEvent::HeartbeatTimeout) {
          self.handle_connection_loss(None)?;
          return Ok(ev);
        }
        return Ok(ev);
      }

      if self.closed {
        return Err(WsError::Closed);
      }

      if self.transport.is_none() {
        self.reconnect_or_fail(None)?;
      }

      if let Err(err) = self.flush_outbound() {
        match err {
          WsError::Transport(t_err) => {
            self.handle_connection_loss(Some(t_err))?;
            continue;
          }
          other => return Err(other),
        }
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
          self.session.handle_text(now_ms, &text)?;
        }
        Ok(Some(WsFrame::Ping(payload))) => {
          if let Some(transport) = self.transport.as_mut()
            && let Err(err) = transport.send_frame(WsFrame::Pong(payload))
          {
            self.handle_connection_loss(Some(err))?;
          }
        }
        Ok(Some(WsFrame::Pong(_) | WsFrame::Binary(_))) => {}
        Ok(Some(WsFrame::Close)) => {
          self.handle_connection_loss(None)?;
        }
        Ok(None) => {
          let now_ms = self.now_ms();
          self.session.handle_timeout(now_ms);
        }
        Err(err) => {
          self.handle_connection_loss(Some(err))?;
        }
      }
    }
  }

  fn flush_outbound(&mut self) -> Result<(), WsError<<C::Transport as SyncWsTransport>::Error>> {
    let Some(transport) = self.transport.as_mut() else {
      return Ok(());
    };
    let started_at = self.started_at;
    while let Some(msg) = self
      .session
      .poll_transmit(u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX))
    {
      send_outbound_frame(transport, msg).map_err(WsError::Transport)?;
    }
    Ok(())
  }

  fn handle_connection_loss(
    &mut self,
    cause: Option<<C::Transport as SyncWsTransport>::Error>,
  ) -> Result<(), WsError<<C::Transport as SyncWsTransport>::Error>> {
    self.transport = None;
    let had_inflight = self.session.inflight_post_count() > 0;
    self.session.handle_disconnected();

    if !self.options.reconnect_policy().is_enabled() {
      self.closed = true;
      if had_inflight {
        return Ok(());
      }
      return match cause {
        Some(err) => Err(WsError::Transport(err)),
        None => Err(WsError::Closed),
      };
    }

    self.reconnect_or_fail(cause)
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
      match self.connector.connect(&self.options) {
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
    u64::try_from(self.started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
  }
}

fn send_outbound_frame<T: SyncWsTransport>(
  transport: &mut T,
  msg: WsOutboundMessage,
) -> Result<(), T::Error> {
  transport.send_frame(WsFrame::Text(msg.into_string()))
}
