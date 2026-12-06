use core::time::Duration;
use std::{collections::HashMap, sync::Arc};

#[cfg(feature = "signing")]
use alloy_primitives::Address;
use futures_util::{SinkExt, StreamExt};
use hypercurl_proto::{
  EncodeError, EncodedBody, EndpointKind, HttpOperation,
  http::{RawExchangeOp, RawInfoOp},
  ws::{
    WsEvent, WsOutboundMessage, WsRawPostResponse, WsSession, WsSessionError, decode_post_operation,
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
use tokio::{
  sync::{mpsc, oneshot},
  time::Instant,
};
use tokio_tungstenite::tungstenite;

use super::{
  AsyncWsConnector, AsyncWsTransport, BoxWsFuture, ResolvedWsOptions, WsError, WsFrame, WsOptions,
};

/// Error returned by asynchronous [`AsyncClient`] operations backed by `tokio-tungstenite`.
pub type WsAsyncClientError = WsError<tungstenite::Error>;

/// Asynchronous [`AsyncWsTransport`] backed by `tokio-tungstenite` + `rustls` (`webpki-roots`).
#[derive(Debug)]
pub struct TokioTungsteniteTransport {
  stream:
    tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
}

impl AsyncWsTransport for TokioTungsteniteTransport {
  type Error = tungstenite::Error;

  fn send_frame(&mut self, frame: WsFrame) -> BoxWsFuture<'_, Result<(), Self::Error>> {
    Box::pin(async move {
      self
        .stream
        .send(super::tls::frame_to_tungstenite(frame))
        .await
    })
  }

  fn read_frame(&mut self) -> BoxWsFuture<'_, Result<Option<WsFrame>, Self::Error>> {
    Box::pin(async move {
      loop {
        match self.stream.next().await {
          Some(Ok(msg)) => {
            if let Some(frame) = super::tls::tungstenite_to_frame(msg) {
              return Ok(Some(frame));
            }
          }
          Some(Err(tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed))
          | None => return Ok(Some(WsFrame::Close)),
          Some(Err(err)) => return Err(err),
        }
      }
    })
  }

  fn close(&mut self) -> BoxWsFuture<'_, Result<(), Self::Error>> {
    Box::pin(async move {
      match self.stream.close(None).await {
        Ok(()) | Err(tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed) => {
          Ok(())
        }
        Err(err) => Err(err),
      }
    })
  }
}

/// Asynchronous [`AsyncWsConnector`] establishing `ws://` and `wss://` connections with
/// `tokio-tungstenite` and an explicit `rustls` (`aws-lc-rs` + `webpki-roots`) client configuration.
#[derive(Debug, Copy, Clone, Default)]
pub struct TokioTungsteniteConnector;

impl AsyncWsConnector for TokioTungsteniteConnector {
  type Transport = TokioTungsteniteTransport;

  fn connect<'a>(
    &'a self,
    options: &'a ResolvedWsOptions,
  ) -> BoxWsFuture<'a, Result<Self::Transport, <Self::Transport as AsyncWsTransport>::Error>> {
    Box::pin(async move {
      let req = super::tls::build_handshake_request(options)?;
      let connector = if options.ws_url().scheme() == "wss" {
        tokio_tungstenite::Connector::Rustls(super::tls::shared_rustls_config())
      } else {
        tokio_tungstenite::Connector::Plain
      };

      let connect_fut =
        tokio_tungstenite::connect_async_tls_with_config(req, None, true, Some(connector));
      let (stream, _response) = match options.connect_timeout() {
        Some(timeout) => tokio::time::timeout(timeout, connect_fut)
          .await
          .map_err(|_| {
            tungstenite::Error::Io(std::io::Error::new(
              std::io::ErrorKind::TimedOut,
              "WebSocket connection timed out",
            ))
          })??,
        None => connect_fut.await?,
      };

      Ok(TokioTungsteniteTransport { stream })
    })
  }
}

enum RawPostKind {
  Info(EncodedBody),
  Exchange(EncodedBody),
}

enum DriverCmd<E> {
  Subscribe {
    subscription: Subscription,
    reply: oneshot::Sender<Result<bool, WsError<E>>>,
  },
  Unsubscribe {
    subscription: Subscription,
    reply: oneshot::Sender<Result<bool, WsError<E>>>,
  },
  SendPing {
    reply: oneshot::Sender<Result<bool, WsError<E>>>,
  },
  Post {
    payload: RawPostKind,
    reply: oneshot::Sender<Result<u64, WsError<E>>>,
  },
  ExecutePost {
    payload: RawPostKind,
    reply: oneshot::Sender<Result<WsRawPostResponse, WsError<E>>>,
  },
  Close {
    reply: oneshot::Sender<()>,
  },
}

/// Bounded asynchronous stream of [`WsEvent`]s emitted by [`AsyncClient`].
#[derive(Debug)]
pub struct WsEventStream {
  rx: mpsc::Receiver<WsEvent>,
}

impl WsEventStream {
  /// Awaits the next [`WsEvent`], returning `None` once the background WebSocket driver stops.
  #[inline]
  pub async fn recv(&mut self) -> Option<WsEvent> {
    self.rx.recv().await
  }

  /// Attempts to pop a buffered [`WsEvent`] without awaiting.
  #[inline]
  pub fn try_recv(&mut self) -> Option<WsEvent> {
    self.rx.try_recv().ok()
  }
}

/// Cloneable asynchronous control handle for an active [`AsyncClient`] background driver.
#[derive(Debug)]
pub struct AsyncClientHandle<E = tungstenite::Error> {
  options: Arc<ResolvedWsOptions>,
  cmd_tx: mpsc::UnboundedSender<DriverCmd<E>>,
}

impl<E> Clone for AsyncClientHandle<E> {
  #[inline]
  fn clone(&self) -> Self {
    Self {
      options: Arc::clone(&self.options),
      cmd_tx: self.cmd_tx.clone(),
    }
  }
}

impl<E: Send + 'static> AsyncClientHandle<E> {
  /// Returns the validated [`ResolvedWsOptions`] for this client.
  #[inline(always)]
  pub fn options(&self) -> &ResolvedWsOptions {
    &self.options
  }

  /// Registers and sends a WebSocket subscription.
  ///
  /// Returns `Ok(true)` if newly subscribed, or `Ok(false)` if already active or pending.
  pub async fn subscribe(&self, subscription: Subscription) -> Result<bool, WsError<E>> {
    let (tx, rx) = oneshot::channel();
    self
      .cmd_tx
      .send(DriverCmd::Subscribe {
        subscription,
        reply: tx,
      })
      .map_err(|_| WsError::Closed)?;
    rx.await.map_err(|_| WsError::Closed)?
  }

  /// Unsubscribes from a tracked subscription.
  pub async fn unsubscribe(&self, subscription: &Subscription) -> Result<bool, WsError<E>> {
    let (tx, rx) = oneshot::channel();
    self
      .cmd_tx
      .send(DriverCmd::Unsubscribe {
        subscription: subscription.clone(),
        reply: tx,
      })
      .map_err(|_| WsError::Closed)?;
    rx.await.map_err(|_| WsError::Closed)?
  }

  /// Queues a manual application-level heartbeat ping (`{"method":"ping"}`).
  pub async fn send_ping(&self) -> Result<bool, WsError<E>> {
    let (tx, rx) = oneshot::channel();
    self
      .cmd_tx
      .send(DriverCmd::SendPing { reply: tx })
      .map_err(|_| WsError::Closed)?;
    rx.await.map_err(|_| WsError::Closed)?
  }

  /// Sends any `/info` or `/exchange` [`HttpOperation`] over WebSocket `"method": "post"` and
  /// returns its assigned correlation ID without awaiting the response.
  pub async fn post_operation<Op: HttpOperation + ?Sized>(
    &self,
    op: &Op,
  ) -> Result<u64, WsError<E>> {
    let payload = encode_raw_post_kind(op)?;
    let (tx, rx) = oneshot::channel();
    self
      .cmd_tx
      .send(DriverCmd::Post { payload, reply: tx })
      .map_err(|_| WsError::Closed)?;
    rx.await.map_err(|_| WsError::Closed)?
  }

  /// Executes any `/info` or `/exchange` [`HttpOperation`] over WebSocket `post` and awaits its
  /// correlated decoded response without interfering with [`WsEventStream`].
  pub async fn execute_op<Op: HttpOperation + ?Sized>(
    &self,
    op: &Op,
  ) -> Result<Op::Output, WsError<E>> {
    let payload = encode_raw_post_kind(op)?;
    let (tx, rx) = oneshot::channel();
    self
      .cmd_tx
      .send(DriverCmd::ExecutePost { payload, reply: tx })
      .map_err(|_| WsError::Closed)?;
    let response = rx.await.map_err(|_| WsError::Closed)??;
    decode_post_operation(op, &response).map_err(WsError::PostDecode)
  }

  /// Signs a Hyperliquid `/exchange` action and executes it over WebSocket `post`.
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn execute_signed_action<A, S>(
    &self,
    signer: &S,
    action: A,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<ExchangeResponse, WsError<E>>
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
    self.execute_op(&op).await
  }

  /// Cleanly shuts down the background WebSocket driver and closes the active socket.
  pub async fn close(&self) {
    let (tx, rx) = oneshot::channel();
    if self.cmd_tx.send(DriverCmd::Close { reply: tx }).is_ok() {
      let _ = rx.await;
    }
  }
}

/// Asynchronous Layer 2 WebSocket client backed by a `tokio` actor driving [`WsSession`] and a
/// pluggable [`AsyncWsConnector`] (defaulting to [`TokioTungsteniteConnector`]).
#[derive(Debug)]
pub struct AsyncClient<E = tungstenite::Error> {
  handle: AsyncClientHandle<E>,
  events: WsEventStream,
}

impl AsyncClient<tungstenite::Error> {
  /// Connects asynchronously to Hyperliquid's official mainnet WebSocket endpoint.
  pub async fn connect_mainnet() -> Result<Self, WsAsyncClientError> {
    Self::connect_options(&WsOptions::mainnet()).await
  }

  /// Connects asynchronously to Hyperliquid's official testnet WebSocket endpoint.
  pub async fn connect_testnet() -> Result<Self, WsAsyncClientError> {
    Self::connect_options(&WsOptions::testnet()).await
  }

  /// Resolves `options` and connects asynchronously using [`TokioTungsteniteConnector`].
  pub async fn connect_options(options: &WsOptions) -> Result<Self, WsAsyncClientError> {
    Self::connect_with_connector(options, TokioTungsteniteConnector).await
  }
}

impl<E: Send + 'static> AsyncClient<E> {
  /// Resolves `options` and connects asynchronously using a custom [`AsyncWsConnector`].
  pub async fn connect_with_connector<C>(
    options: &WsOptions,
    connector: C,
  ) -> Result<Self, WsError<E>>
  where
    C: AsyncWsConnector,
    C::Transport: AsyncWsTransport<Error = E>,
  {
    let resolved = options.resolve()?;
    Self::connect_resolved(resolved, connector).await
  }

  /// Connects asynchronously from pre-validated [`ResolvedWsOptions`] and a custom `connector`.
  pub async fn connect_resolved<C>(
    options: ResolvedWsOptions,
    connector: C,
  ) -> Result<Self, WsError<E>>
  where
    C: AsyncWsConnector,
    C::Transport: AsyncWsTransport<Error = E>,
  {
    let initial_transport = connector
      .connect(&options)
      .await
      .map_err(WsError::Transport)?;
    let options = Arc::new(options);
    let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
    let (event_tx, event_rx) = mpsc::channel(options.event_buffer());

    let driver_options = Arc::clone(&options);
    tokio::spawn(async move {
      run_driver(
        driver_options,
        connector,
        initial_transport,
        cmd_rx,
        event_tx,
      )
      .await;
    });

    Ok(Self {
      handle: AsyncClientHandle { options, cmd_tx },
      events: WsEventStream { rx: event_rx },
    })
  }

  /// Returns the validated [`ResolvedWsOptions`] for this client.
  #[inline(always)]
  pub fn options(&self) -> &ResolvedWsOptions {
    self.handle.options()
  }

  /// Returns a cloned [`AsyncClientHandle`] for concurrent control across tasks.
  #[inline]
  pub fn handle(&self) -> AsyncClientHandle<E> {
    self.handle.clone()
  }

  /// Splits this client into a cloneable [`AsyncClientHandle`] and its [`WsEventStream`].
  #[inline]
  pub fn split(self) -> (AsyncClientHandle<E>, WsEventStream) {
    (self.handle, self.events)
  }

  /// Registers and sends a WebSocket subscription.
  #[inline]
  pub async fn subscribe(&self, subscription: Subscription) -> Result<bool, WsError<E>> {
    self.handle.subscribe(subscription).await
  }

  /// Unsubscribes from a tracked subscription.
  #[inline]
  pub async fn unsubscribe(&self, subscription: &Subscription) -> Result<bool, WsError<E>> {
    self.handle.unsubscribe(subscription).await
  }

  /// Queues a manual application-level heartbeat ping (`{"method":"ping"}`).
  #[inline]
  pub async fn send_ping(&self) -> Result<bool, WsError<E>> {
    self.handle.send_ping().await
  }

  /// Sends any `/info` or `/exchange` [`HttpOperation`] over WebSocket `"method": "post"`.
  #[inline]
  pub async fn post_operation<Op: HttpOperation + ?Sized>(
    &self,
    op: &Op,
  ) -> Result<u64, WsError<E>> {
    self.handle.post_operation(op).await
  }

  /// Executes any `/info` or `/exchange` [`HttpOperation`] over WebSocket `post` and awaits its
  /// decoded response.
  #[inline]
  pub async fn execute_op<Op: HttpOperation + ?Sized>(
    &self,
    op: &Op,
  ) -> Result<Op::Output, WsError<E>> {
    self.handle.execute_op(op).await
  }

  /// Signs a Hyperliquid `/exchange` action and executes it over WebSocket `post`.
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  #[inline]
  pub async fn execute_signed_action<A, S>(
    &self,
    signer: &S,
    action: A,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<ExchangeResponse, WsError<E>>
  where
    A: SignableAction,
    S: Signer,
  {
    self
      .handle
      .execute_signed_action(signer, action, nonce, vault_address, expires_after)
      .await
  }

  /// Awaits the next [`WsEvent`], returning `None` once the driver shuts down.
  #[inline]
  pub async fn next_event(&mut self) -> Option<WsEvent> {
    self.events.recv().await
  }

  /// Attempts to pop a buffered [`WsEvent`] without awaiting.
  #[inline]
  pub fn try_next_event(&mut self) -> Option<WsEvent> {
    self.events.try_recv()
  }

  /// Cleanly closes the WebSocket connection and stops the background driver.
  #[inline]
  pub async fn close(&self) {
    self.handle.close().await;
  }
}

fn encode_raw_post_kind<Op: HttpOperation + ?Sized, E>(op: &Op) -> Result<RawPostKind, WsError<E>> {
  let body = op.encode_body().map_err(WsSessionError::Encode)?;
  match Op::ENDPOINT {
    EndpointKind::Info => Ok(RawPostKind::Info(body)),
    EndpointKind::Exchange => Ok(RawPostKind::Exchange(body)),
    EndpointKind::Explorer => Err(WsError::Session(WsSessionError::Encode(
      EncodeError::InvalidInput("explorer operations are not supported over WebSocket post"),
    ))),
  }
}

fn submit_raw_post(
  session: &mut WsSession,
  now_ms: u64,
  payload: RawPostKind,
) -> Result<u64, WsSessionError> {
  match payload {
    RawPostKind::Info(body) => session.post_operation(now_ms, &RawInfoOp::new(body)),
    RawPostKind::Exchange(body) => session.post_operation(now_ms, &RawExchangeOp::new(body)),
  }
}

async fn run_driver<C, E>(
  options: Arc<ResolvedWsOptions>,
  connector: C,
  initial_transport: C::Transport,
  mut cmd_rx: mpsc::UnboundedReceiver<DriverCmd<E>>,
  event_tx: mpsc::Sender<WsEvent>,
) where
  C: AsyncWsConnector,
  C::Transport: AsyncWsTransport<Error = E>,
  E: Send + 'static,
{
  let started_at = Instant::now();
  let mut session = WsSession::new(options.session_config());
  session.handle_connected(0);
  let mut transport = initial_transport;
  let mut pending_posts: HashMap<u64, oneshot::Sender<Result<WsRawPostResponse, WsError<E>>>> =
    HashMap::new();

  loop {
    let mut disconnected = false;

    if flush_async_outbound(&mut session, &mut transport, started_at)
      .await
      .is_err()
    {
      disconnected = true;
    }

    if !disconnected && drain_driver_events(&mut session, &mut pending_posts, &event_tx).await {
      disconnected = true;
    }

    if disconnected {
      let _ = transport.close().await;
      session.handle_disconnected();
      let _ = drain_driver_events(&mut session, &mut pending_posts, &event_tx).await;

      if let Some(new_transport) =
        reconnect_async(&options, &connector, &mut session, &mut cmd_rx).await
      {
        transport = new_transport;
        session.handle_connected(elapsed_ms(started_at));
        continue;
      }
      break;
    }

    let sleep_deadline = session
      .poll_timeout()
      .map(|deadline_ms| started_at + Duration::from_millis(deadline_ms));

    tokio::select! {
      cmd = cmd_rx.recv() => {
        match cmd {
          Some(DriverCmd::Subscribe { subscription, reply }) => {
            let res = session.subscribe(subscription).map_err(WsError::Session);
            let _ = reply.send(res);
          }
          Some(DriverCmd::Unsubscribe { subscription, reply }) => {
            let res = session.unsubscribe(&subscription).map_err(WsError::Session);
            let _ = reply.send(res);
          }
          Some(DriverCmd::SendPing { reply }) => {
            let res = session.send_ping().map_err(WsError::Session);
            let _ = reply.send(res);
          }
          Some(DriverCmd::Post { payload, reply }) => {
            let res = submit_raw_post(&mut session, elapsed_ms(started_at), payload)
              .map_err(WsError::Session);
            let _ = reply.send(res);
          }
          Some(DriverCmd::ExecutePost { payload, reply }) => {
            match submit_raw_post(&mut session, elapsed_ms(started_at), payload) {
              Ok(id) => {
                pending_posts.insert(id, reply);
              }
              Err(err) => {
                let _ = reply.send(Err(WsError::Session(err)));
              }
            }
          }
          Some(DriverCmd::Close { reply }) => {
            let _ = transport.close().await;
            session.handle_disconnected();
            let _ = drain_driver_events(&mut session, &mut pending_posts, &event_tx).await;
            let _ = reply.send(());
            break;
          }
          None => {
            let _ = transport.close().await;
            session.handle_disconnected();
            let _ = drain_driver_events(&mut session, &mut pending_posts, &event_tx).await;
            break;
          }
        }
      }
      frame_res = transport.read_frame() => {
        match frame_res {
          Ok(Some(WsFrame::Text(text))) => {
            let _ = session.handle_text(elapsed_ms(started_at), &text);
          }
          Ok(Some(WsFrame::Ping(data))) => {
            if transport.send_frame(WsFrame::Pong(data)).await.is_err() {
              let _ = transport.close().await;
              session.handle_disconnected();
              let _ = drain_driver_events(&mut session, &mut pending_posts, &event_tx).await;
              if let Some(new_transport) =
                reconnect_async(&options, &connector, &mut session, &mut cmd_rx).await
              {
                transport = new_transport;
                session.handle_connected(elapsed_ms(started_at));
              } else {
                break;
              }
            }
          }
          Ok(Some(WsFrame::Pong(_) | WsFrame::Binary(_))) => {}
          Ok(Some(WsFrame::Close) | None) | Err(_) => {
            let _ = transport.close().await;
            session.handle_disconnected();
            let _ = drain_driver_events(&mut session, &mut pending_posts, &event_tx).await;
            if let Some(new_transport) =
              reconnect_async(&options, &connector, &mut session, &mut cmd_rx).await
            {
              transport = new_transport;
              session.handle_connected(elapsed_ms(started_at));
            } else {
              break;
            }
          }
        }
      }
      _ = async {
        match sleep_deadline {
          Some(deadline) => tokio::time::sleep_until(deadline).await,
          None => core::future::pending::<()>().await,
        }
      } => {
        session.handle_timeout(elapsed_ms(started_at));
      }
    }
  }
}

async fn flush_async_outbound<T: AsyncWsTransport>(
  session: &mut WsSession,
  transport: &mut T,
  started_at: Instant,
) -> Result<(), T::Error> {
  while let Some(msg) = session.poll_transmit(elapsed_ms(started_at)) {
    send_async_outbound(transport, msg).await?;
  }
  Ok(())
}

async fn send_async_outbound<T: AsyncWsTransport>(
  transport: &mut T,
  msg: WsOutboundMessage,
) -> Result<(), T::Error> {
  transport.send_frame(WsFrame::Text(msg.into_string())).await
}

/// Drains `session.poll_event()`, routing correlated `PostResponse` / `PostFailed` to waiting
/// `oneshot` callers and forwarding streaming events to `event_tx`. Returns `true` if a
/// [`WsEvent::HeartbeatTimeout`] requires reconnecting the transport.
async fn drain_driver_events<E>(
  session: &mut WsSession,
  pending_posts: &mut HashMap<u64, oneshot::Sender<Result<WsRawPostResponse, WsError<E>>>>,
  event_tx: &mpsc::Sender<WsEvent>,
) -> bool {
  let mut heartbeat_timed_out = false;
  while let Some(ev) = session.poll_event() {
    match ev {
      WsEvent::PostResponse(resp) => {
        if let Some(waiter) = pending_posts.remove(&resp.id()) {
          let _ = waiter.send(Ok(resp));
        } else {
          let _ = event_tx.send(WsEvent::PostResponse(resp)).await;
        }
      }
      WsEvent::PostFailed { id, reason } => {
        if let Some(waiter) = pending_posts.remove(&id) {
          let _ = waiter.send(Err(WsError::PostFailed { id, reason }));
        } else {
          let _ = event_tx.send(WsEvent::PostFailed { id, reason }).await;
        }
      }
      WsEvent::HeartbeatTimeout => {
        heartbeat_timed_out = true;
        let _ = event_tx.send(WsEvent::HeartbeatTimeout).await;
      }
      other => {
        let _ = event_tx.send(other).await;
      }
    }
  }
  heartbeat_timed_out
}

async fn reconnect_async<C, E>(
  options: &ResolvedWsOptions,
  connector: &C,
  session: &mut WsSession,
  cmd_rx: &mut mpsc::UnboundedReceiver<DriverCmd<E>>,
) -> Option<C::Transport>
where
  C: AsyncWsConnector,
  C::Transport: AsyncWsTransport<Error = E>,
{
  let policy = options.reconnect_policy();
  let mut attempt = 0u32;
  while let Some(delay) = policy.delay_for_attempt(attempt) {
    let sleep = tokio::time::sleep(delay);
    tokio::pin!(sleep);
    loop {
      tokio::select! {
        () = &mut sleep => break,
        cmd = cmd_rx.recv() => {
          match cmd {
            Some(DriverCmd::Close { reply }) => {
              let _ = reply.send(());
              return None;
            }
            None => return None,
            Some(DriverCmd::Subscribe { subscription, reply }) => {
              let res = session.subscribe(subscription).map_err(WsError::Session);
              let _ = reply.send(res);
            }
            Some(DriverCmd::Unsubscribe { subscription, reply }) => {
              let res = session.unsubscribe(&subscription).map_err(WsError::Session);
              let _ = reply.send(res);
            }
            Some(DriverCmd::SendPing { reply }) => {
              let _ = reply.send(Err(WsError::Session(WsSessionError::NotConnected)));
            }
            Some(DriverCmd::Post { reply, .. }) => {
              let _ = reply.send(Err(WsError::Session(WsSessionError::NotConnected)));
            }
            Some(DriverCmd::ExecutePost { reply, .. }) => {
              let _ = reply.send(Err(WsError::Session(WsSessionError::NotConnected)));
            }
          }
        }
      }
    }
    match connector.connect(options).await {
      Ok(transport) => return Some(transport),
      Err(_) => attempt = attempt.saturating_add(1),
    }
  }
  None
}

#[inline]
fn elapsed_ms(started_at: Instant) -> u64 {
  u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
}
