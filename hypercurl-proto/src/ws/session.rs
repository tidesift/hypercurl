//! Deterministic, transport-blind Sans-I/O WebSocket session state machine for Hyperliquid Core.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use alloy_primitives::Address;
use derive_more::{Display, IsVariant, TryUnwrap, Unwrap};
use hypercurl_types::ws::{Subscription, SubscriptionMethod, WsMessage};
use serde::Serialize;
use smol_str::SmolStr;

use super::{
  codec::{
    WsRawMessage, WsRawPostResponse, decode_raw_ws_message_bytes, encode_ping, encode_post_action,
    encode_post_info, encode_post_operation, encode_subscribe, encode_unsubscribe,
  },
  limits::{
    DEFAULT_PING_INTERVAL_MS, DEFAULT_PONG_TIMEOUT_MS, DEFAULT_POST_TIMEOUT_MS,
    MAX_INFLIGHT_POSTS_PER_IP, MAX_OUTBOUND_MESSAGES_PER_MINUTE, MAX_SUBSCRIPTIONS_PER_IP,
    MAX_UNIQUE_USERS_PER_IP, OUTBOUND_RATE_WINDOW_MS,
  },
};
use crate::{
  error::{DecodeError, EncodeError},
  http::HttpOperation,
  rate_limit::{RateLimitBudget, RateLimitConfig},
};

/// Configuration for [`WsSession`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct WsSessionConfig {
  ping_interval_ms: u64,
  pong_timeout_ms: u64,
  post_timeout_ms: u64,
  max_subscriptions: usize,
  max_unique_users: usize,
  max_inflight_posts: usize,
  max_outbound_messages_per_minute: u32,
  outbound_rate_window_ms: u64,
}

impl WsSessionConfig {
  /// Creates a configuration matching Hyperliquid Core's documented WebSocket defaults and IP limits.
  #[inline(always)]
  pub const fn public_default() -> Self {
    Self {
      ping_interval_ms: DEFAULT_PING_INTERVAL_MS,
      pong_timeout_ms: DEFAULT_PONG_TIMEOUT_MS,
      post_timeout_ms: DEFAULT_POST_TIMEOUT_MS,
      max_subscriptions: MAX_SUBSCRIPTIONS_PER_IP,
      max_unique_users: MAX_UNIQUE_USERS_PER_IP,
      max_inflight_posts: MAX_INFLIGHT_POSTS_PER_IP,
      max_outbound_messages_per_minute: MAX_OUTBOUND_MESSAGES_PER_MINUTE,
      outbound_rate_window_ms: OUTBOUND_RATE_WINDOW_MS,
    }
  }

  /// Returns the duration of inbound silence (ms) before scheduling a keepalive ping (`0` disables).
  #[inline(always)]
  pub const fn ping_interval_ms(&self) -> u64 {
    self.ping_interval_ms
  }

  /// Returns the duration (ms) to wait for a pong before emitting [`WsEvent::HeartbeatTimeout`].
  #[inline(always)]
  pub const fn pong_timeout_ms(&self) -> u64 {
    self.pong_timeout_ms
  }

  /// Returns the duration (ms) before an unanswered `post` fails with [`PostFailure::TimedOut`] (`0` disables).
  #[inline(always)]
  pub const fn post_timeout_ms(&self) -> u64 {
    self.post_timeout_ms
  }

  /// Returns the maximum number of concurrent subscriptions tracked by this session.
  #[inline(always)]
  pub const fn max_subscriptions(&self) -> usize {
    self.max_subscriptions
  }

  /// Returns the maximum number of unique user addresses across user-scoped subscriptions.
  #[inline(always)]
  pub const fn max_unique_users(&self) -> usize {
    self.max_unique_users
  }

  /// Returns the maximum number of simultaneous inflight `"method": "post"` requests.
  #[inline(always)]
  pub const fn max_inflight_posts(&self) -> usize {
    self.max_inflight_posts
  }

  /// Returns the maximum outbound messages permitted per [`outbound_rate_window_ms`](Self::outbound_rate_window_ms)
  /// (`0` disables local outbound pacing).
  #[inline(always)]
  pub const fn max_outbound_messages_per_minute(&self) -> u32 {
    self.max_outbound_messages_per_minute
  }

  /// Returns the rolling rate-limit window duration in milliseconds for outbound messages.
  #[inline(always)]
  pub const fn outbound_rate_window_ms(&self) -> u64 {
    self.outbound_rate_window_ms
  }

  /// Overrides [`ping_interval_ms`](Self::ping_interval_ms).
  #[must_use]
  #[inline(always)]
  pub const fn with_ping_interval_ms(mut self, ping_interval_ms: u64) -> Self {
    self.ping_interval_ms = ping_interval_ms;
    self
  }

  /// Overrides [`pong_timeout_ms`](Self::pong_timeout_ms).
  #[must_use]
  #[inline(always)]
  pub const fn with_pong_timeout_ms(mut self, pong_timeout_ms: u64) -> Self {
    self.pong_timeout_ms = pong_timeout_ms;
    self
  }

  /// Overrides [`post_timeout_ms`](Self::post_timeout_ms).
  #[must_use]
  #[inline(always)]
  pub const fn with_post_timeout_ms(mut self, post_timeout_ms: u64) -> Self {
    self.post_timeout_ms = post_timeout_ms;
    self
  }

  /// Overrides [`max_subscriptions`](Self::max_subscriptions).
  #[must_use]
  #[inline(always)]
  pub const fn with_max_subscriptions(mut self, max_subscriptions: usize) -> Self {
    self.max_subscriptions = max_subscriptions;
    self
  }

  /// Overrides [`max_unique_users`](Self::max_unique_users).
  #[must_use]
  #[inline(always)]
  pub const fn with_max_unique_users(mut self, max_unique_users: usize) -> Self {
    self.max_unique_users = max_unique_users;
    self
  }

  /// Overrides [`max_inflight_posts`](Self::max_inflight_posts).
  #[must_use]
  #[inline(always)]
  pub const fn with_max_inflight_posts(mut self, max_inflight_posts: usize) -> Self {
    self.max_inflight_posts = max_inflight_posts;
    self
  }

  /// Overrides outbound message pacing (`max_messages == 0` disables pacing).
  #[must_use]
  #[inline(always)]
  pub const fn with_outbound_rate_limit(mut self, max_messages: u32, window_ms: u64) -> Self {
    self.max_outbound_messages_per_minute = max_messages;
    self.outbound_rate_window_ms = window_ms;
    self
  }
}

impl Default for WsSessionConfig {
  #[inline(always)]
  fn default() -> Self {
    Self::public_default()
  }
}

/// Lifecycle state of a tracked subscription inside [`WsSession`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant)]
pub enum SubscriptionState {
  /// Subscribe frame queued or transmitted; waiting for server `subscriptionResponse`.
  PendingSubscribe,
  /// Server acknowledged `subscribe`; stream is active.
  Active,
  /// Unsubscribe frame queued or transmitted; waiting for server `subscriptionResponse`.
  PendingUnsubscribe,
}

/// Classification of an outbound WebSocket JSON frame produced by [`WsSession::poll_transmit`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
pub enum WsOutboundKind {
  /// `"method": "subscribe"` request.
  Subscribe,
  /// `"method": "unsubscribe"` request.
  Unsubscribe,
  /// Application-level `"method": "ping"` heartbeat.
  Ping,
  /// `"method": "post"` request carrying its assigned correlation ID.
  Post(u64),
}

/// Outbound UTF-8 JSON text frame ready to be written to the WebSocket transport.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WsOutboundMessage {
  kind: WsOutboundKind,
  payload: String,
}

impl WsOutboundMessage {
  #[inline(always)]
  const fn new(kind: WsOutboundKind, payload: String) -> Self {
    Self { kind, payload }
  }

  /// Returns the classification of this outbound frame.
  #[inline(always)]
  pub const fn kind(&self) -> WsOutboundKind {
    self.kind
  }

  /// Returns the UTF-8 JSON text frame payload.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    self.payload.as_str()
  }

  /// Returns the UTF-8 JSON text frame bytes.
  #[inline(always)]
  pub fn as_bytes(&self) -> &[u8] {
    self.payload.as_bytes()
  }

  /// Consumes this message and returns the owned UTF-8 JSON string.
  #[inline(always)]
  pub fn into_string(self) -> String {
    self.payload
  }
}

/// Failure reason reported by [`WsPostFailure`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
pub enum PostFailure {
  /// The WebSocket transport disconnected before a response arrived.
  #[display("disconnected")]
  Disconnected,
  /// The request exceeded [`WsSessionConfig::post_timeout_ms`] without a response.
  #[display("timed out")]
  TimedOut,
}

/// Local failure details for an inflight `"method": "post"` request carried by
/// [`WsEvent::PostFailed`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("WebSocket post request {id} failed: {reason}")]
pub struct WsPostFailure {
  id: u64,
  reason: PostFailure,
}

impl WsPostFailure {
  /// Creates a new [`WsPostFailure`].
  #[inline(always)]
  pub const fn new(id: u64, reason: PostFailure) -> Self {
    Self { id, reason }
  }

  /// Returns the client correlation ID of the failed `post` request.
  #[inline(always)]
  pub const fn id(&self) -> u64 {
    self.id
  }

  /// Returns the local failure reason (`Disconnected` or `TimedOut`).
  #[inline(always)]
  pub const fn reason(&self) -> PostFailure {
    self.reason
  }
}

/// Application-level event emitted by [`WsSession::poll_event`].
#[derive(Debug, Clone, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum WsEvent {
  /// Server acknowledged a subscription (`"method": "subscribe"`).
  Subscribed(Subscription),
  /// Server acknowledged an unsubscription (`"method": "unsubscribe"`).
  Unsubscribed(Subscription),
  /// Server responded to a heartbeat ping (`{"channel":"pong"}`), carrying measured RTT in
  /// milliseconds if correlated with an outstanding ping.
  Pong(Option<u64>),
  /// Server returned a response on `"channel": "post"`.
  PostResponse(WsRawPostResponse),
  /// An inflight `"method": "post"` request failed locally without a server response.
  PostFailed(WsPostFailure),
  /// Decoded streaming data-channel message (`allMids`, `bbo`, `l2`, `trades`, `userFills`, etc.).
  Message(WsRawMessage),
  /// Server returned an application error frame (`{"channel":"error","data":"..."}`).
  ServerError(SmolStr),
  /// An outstanding heartbeat ping went unanswered past [`WsSessionConfig::pong_timeout_ms`];
  /// the transport driver should close and reconnect the socket.
  HeartbeatTimeout,
}

/// Error returned by [`WsSession`] control and ingestion methods.
#[derive(Debug, thiserror::Error, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum WsSessionError {
  /// Adding this subscription would exceed [`WsSessionConfig::max_subscriptions`].
  #[error("WebSocket subscription limit exceeded (max {0})")]
  SubscriptionLimitExceeded(usize),

  /// Adding this subscription would exceed [`WsSessionConfig::max_unique_users`].
  #[error("WebSocket unique user subscription limit exceeded (max {0})")]
  UniqueUserLimitExceeded(usize),

  /// Submitting this `post` request would exceed [`WsSessionConfig::max_inflight_posts`].
  #[error("WebSocket inflight post request limit exceeded (max {0})")]
  InflightPostLimitExceeded(usize),

  /// Attempted to submit a `post` or manual `ping` while the session is disconnected.
  #[error("WebSocket session is not connected")]
  NotConnected,

  /// Failed to encode an outbound JSON frame.
  #[error(transparent)]
  Encode(#[from] EncodeError),

  /// Failed to decode an inbound JSON frame.
  #[error(transparent)]
  Decode(#[from] DecodeError),
}

/// Transport-blind, Sans-I/O Hyperliquid WebSocket application session state machine.
///
/// Drives:
/// - subscription deduplication, canonicalized ACK matching, per-IP subscription and unique-user
///   limit enforcement, and automatic subscription replay across reconnects;
/// - application-level `{"method":"ping"}` / `{"channel":"pong"}` heartbeat scheduling and
///   liveness timeout detection (matching Hyperliquid's 60-second idle disconnect rule);
/// - `"method": "post"` request ID allocation, inflight limit enforcement, response correlation,
///   timeout expiry, and disconnect failure reporting; and
/// - rolling outbound message pacing (`2,000` messages/min default) via [`RateLimitBudget`].
///
/// Callers supply monotonic millisecond timestamps (`now_ms: u64`) and bridge any WebSocket
/// transport (`fulmar-ws`, `tokio-tungstenite`, browser `WebSocket`, etc.) using the standard
/// Sans-I/O poll loop:
/// [`handle_connected`](Self::handle_connected), [`handle_text`](Self::handle_text),
/// [`handle_timeout`](Self::handle_timeout), [`poll_transmit`](Self::poll_transmit),
/// [`poll_event`](Self::poll_event), and [`poll_timeout`](Self::poll_timeout).
#[derive(Debug)]
pub struct WsSession {
  config: WsSessionConfig,
  connected: bool,
  subscriptions: HashMap<Subscription, SubscriptionState>,
  subscription_order: Vec<Subscription>,
  next_post_id: u64,
  inflight_posts: BTreeMap<u64, u64>,
  outbound: VecDeque<WsOutboundMessage>,
  events: VecDeque<WsEvent>,
  outbound_budget: Option<RateLimitBudget>,
  outbound_blocked_until_ms: Option<u64>,
  last_inbound_ms: u64,
  ping_queued: bool,
  pending_ping_sent_ms: Option<u64>,
}

impl WsSession {
  /// Creates a new disconnected [`WsSession`] with the given [`WsSessionConfig`].
  #[must_use]
  pub fn new(config: WsSessionConfig) -> Self {
    Self {
      config,
      connected: false,
      subscriptions: HashMap::new(),
      subscription_order: Vec::new(),
      next_post_id: 1,
      inflight_posts: BTreeMap::new(),
      outbound: VecDeque::new(),
      events: VecDeque::new(),
      outbound_budget: None,
      outbound_blocked_until_ms: None,
      last_inbound_ms: 0,
      ping_queued: false,
      pending_ping_sent_ms: None,
    }
  }

  /// Creates a new disconnected [`WsSession`] with Hyperliquid's documented default configuration.
  #[must_use]
  pub fn with_defaults() -> Self {
    Self::new(WsSessionConfig::public_default())
  }

  /// Returns the session configuration.
  #[inline(always)]
  pub const fn config(&self) -> WsSessionConfig {
    self.config
  }

  /// Returns `true` when the underlying transport is currently marked connected.
  #[inline(always)]
  pub const fn is_connected(&self) -> bool {
    self.connected
  }

  /// Returns the tracked state for `subscription` (canonicalized before lookup).
  #[inline]
  pub fn subscription_state(&self, subscription: &Subscription) -> Option<SubscriptionState> {
    self
      .subscriptions
      .get(&subscription.canonicalize())
      .copied()
  }

  /// Returns an iterator over all tracked canonicalized subscriptions and their states in
  /// deterministic registration order.
  pub fn subscriptions(&self) -> impl Iterator<Item = (&Subscription, SubscriptionState)> {
    self
      .subscription_order
      .iter()
      .filter_map(|sub| self.subscriptions.get(sub).map(|&state| (sub, state)))
  }

  /// Returns the number of subscriptions currently in [`SubscriptionState::Active`].
  pub fn active_subscription_count(&self) -> usize {
    self
      .subscriptions
      .values()
      .filter(|&&s| s == SubscriptionState::Active)
      .count()
  }

  /// Returns the total number of tracked subscriptions (including pending subscribe/unsubscribe).
  #[inline(always)]
  pub fn tracked_subscription_count(&self) -> usize {
    self.subscriptions.len()
  }

  /// Returns the number of unique user addresses across all tracked user-scoped subscriptions.
  pub fn unique_user_count(&self) -> usize {
    self
      .subscriptions
      .keys()
      .filter_map(Subscription::user)
      .copied()
      .collect::<HashSet<Address>>()
      .len()
  }

  /// Returns the number of currently inflight `"method": "post"` requests.
  #[inline(always)]
  pub fn inflight_post_count(&self) -> usize {
    self.inflight_posts.len()
  }

  /// Returns the number of encoded outbound frames waiting in the transmit queue.
  #[inline(always)]
  pub fn queued_outbound_count(&self) -> usize {
    self.outbound.len()
  }

  /// Notifies the session that the WebSocket transport has connected (or reconnected) at `now_ms`.
  ///
  /// Clears stale transmit buffers, resets heartbeat state, drops any unsubscriptions that were
  /// pending prior to disconnect, and automatically re-queues `"method": "subscribe"` frames for
  /// every desired subscription in FIFO order.
  pub fn handle_connected(&mut self, now_ms: u64) {
    self.connected = true;
    self.last_inbound_ms = now_ms;
    self.ping_queued = false;
    self.pending_ping_sent_ms = None;
    self.outbound.clear();
    self.outbound_blocked_until_ms = None;

    if self.config.max_outbound_messages_per_minute > 0 && self.outbound_budget.is_none() {
      self.outbound_budget = Some(RateLimitBudget::new(
        RateLimitConfig::new(
          self.config.max_outbound_messages_per_minute,
          self.config.outbound_rate_window_ms,
        ),
        now_ms,
      ));
    }

    self
      .subscriptions
      .retain(|_, state| *state != SubscriptionState::PendingUnsubscribe);
    self
      .subscription_order
      .retain(|sub| self.subscriptions.contains_key(sub));

    for sub in &self.subscription_order {
      if let Some(state) = self.subscriptions.get_mut(sub) {
        *state = SubscriptionState::PendingSubscribe;
        if let Ok(payload) = encode_subscribe(sub) {
          self
            .outbound
            .push_back(WsOutboundMessage::new(WsOutboundKind::Subscribe, payload));
        }
      }
    }
  }

  /// Notifies the session that the WebSocket transport has disconnected.
  ///
  /// Fails every inflight `"method": "post"` request with [`PostFailure::Disconnected`], drops
  /// queued outbound frames and pending unsubscriptions, and marks remaining desired subscriptions
  /// as [`SubscriptionState::PendingSubscribe`] so they will replay on the next
  /// [`handle_connected`](Self::handle_connected).
  pub fn handle_disconnected(&mut self) {
    self.connected = false;
    self.ping_queued = false;
    self.pending_ping_sent_ms = None;
    self.outbound.clear();
    self.outbound_blocked_until_ms = None;

    let inflight = core::mem::take(&mut self.inflight_posts);
    for (id, _) in inflight {
      self
        .events
        .push_back(WsEvent::PostFailed(WsPostFailure::new(
          id,
          PostFailure::Disconnected,
        )));
    }

    self
      .subscriptions
      .retain(|_, state| *state != SubscriptionState::PendingUnsubscribe);
    self
      .subscription_order
      .retain(|sub| self.subscriptions.contains_key(sub));
    for state in self.subscriptions.values_mut() {
      *state = SubscriptionState::PendingSubscribe;
    }
  }

  /// Registers a desired subscription and queues a `"method": "subscribe"` frame if connected.
  ///
  /// Returns `Ok(true)` if the subscription was newly added (or transitioned out of
  /// `PendingUnsubscribe`), or `Ok(false)` if an equivalent canonical subscription is already
  /// pending or active.
  ///
  /// May be called before [`handle_connected`](Self::handle_connected) to pre-populate initial
  /// subscriptions that will be sent automatically upon connect.
  pub fn subscribe(&mut self, subscription: Subscription) -> Result<bool, WsSessionError> {
    let canon = subscription.canonicalize();

    match self.subscriptions.get(&canon).copied() {
      Some(SubscriptionState::PendingSubscribe | SubscriptionState::Active) => return Ok(false),
      Some(SubscriptionState::PendingUnsubscribe) => {
        if self.connected {
          let payload = encode_subscribe(&canon)?;
          self
            .outbound
            .push_back(WsOutboundMessage::new(WsOutboundKind::Subscribe, payload));
        }
        self
          .subscriptions
          .insert(canon, SubscriptionState::PendingSubscribe);
        return Ok(true);
      }
      None => {}
    }

    if self.subscriptions.len() >= self.config.max_subscriptions {
      return Err(WsSessionError::SubscriptionLimitExceeded(
        self.config.max_subscriptions,
      ));
    }

    if let Some(user) = canon.user() {
      let already_tracked = self
        .subscriptions
        .keys()
        .any(|existing| existing.user() == Some(user));
      if !already_tracked && self.unique_user_count() >= self.config.max_unique_users {
        return Err(WsSessionError::UniqueUserLimitExceeded(
          self.config.max_unique_users,
        ));
      }
    }

    if self.connected {
      let payload = encode_subscribe(&canon)?;
      self
        .outbound
        .push_back(WsOutboundMessage::new(WsOutboundKind::Subscribe, payload));
    }
    self.subscription_order.push(canon.clone());
    self
      .subscriptions
      .insert(canon, SubscriptionState::PendingSubscribe);
    Ok(true)
  }

  /// Unsubscribes from a tracked subscription and queues `"method": "unsubscribe"` if connected.
  ///
  /// Returns `Ok(true)` if the subscription was removed or transitioned to
  /// [`SubscriptionState::PendingUnsubscribe`], or `Ok(false)` if it was not subscribed.
  pub fn unsubscribe(&mut self, subscription: &Subscription) -> Result<bool, WsSessionError> {
    let canon = subscription.canonicalize();
    match self.subscriptions.get(&canon).copied() {
      None | Some(SubscriptionState::PendingUnsubscribe) => Ok(false),
      Some(SubscriptionState::PendingSubscribe | SubscriptionState::Active) => {
        if self.connected {
          let payload = encode_unsubscribe(&canon)?;
          self
            .outbound
            .push_back(WsOutboundMessage::new(WsOutboundKind::Unsubscribe, payload));
          self
            .subscriptions
            .insert(canon, SubscriptionState::PendingUnsubscribe);
        } else {
          self.remove_subscription(&canon);
        }
        Ok(true)
      }
    }
  }

  /// Queues a manual application-level heartbeat ping (`{"method":"ping"}`) at the front of the
  /// transmit queue if connected and no ping is already queued or awaiting pong.
  ///
  /// Returns `Ok(true)` if a ping was queued, or `Ok(false)` if one is already in progress.
  pub fn send_ping(&mut self) -> Result<bool, WsSessionError> {
    if !self.connected {
      return Err(WsSessionError::NotConnected);
    }
    if self.ping_queued || self.pending_ping_sent_ms.is_some() {
      return Ok(false);
    }
    self.queue_ping();
    Ok(true)
  }

  /// Queues a `"method": "post"` request carrying a typed `/info` payload and returns its
  /// assigned request correlation ID.
  pub fn post_info<I: Serialize>(
    &mut self,
    now_ms: u64,
    payload: &I,
  ) -> Result<u64, WsSessionError> {
    self.ensure_post_allowed()?;
    let id = self.next_post_id;
    let frame = encode_post_info(id, payload)?;
    Ok(self.commit_post(id, now_ms, frame))
  }

  /// Queues a `"method": "post"` request carrying a signed `/exchange` action payload and returns
  /// its assigned request correlation ID.
  pub fn post_action<A: Serialize>(
    &mut self,
    now_ms: u64,
    payload: &A,
  ) -> Result<u64, WsSessionError> {
    self.ensure_post_allowed()?;
    let id = self.next_post_id;
    let frame = encode_post_action(id, payload)?;
    Ok(self.commit_post(id, now_ms, frame))
  }

  /// Queues any `/info` or `/exchange` [`HttpOperation`] as a WebSocket `"method": "post"`
  /// request and returns its assigned request correlation ID.
  pub fn post_operation<Op: HttpOperation + ?Sized>(
    &mut self,
    now_ms: u64,
    op: &Op,
  ) -> Result<u64, WsSessionError> {
    self.ensure_post_allowed()?;
    let id = self.next_post_id;
    let frame = encode_post_operation(id, op)?;
    Ok(self.commit_post(id, now_ms, frame))
  }

  /// Ingests an inbound WebSocket UTF-8 JSON text frame received at `now_ms`.
  #[inline]
  pub fn handle_text(&mut self, now_ms: u64, text: &str) -> Result<(), WsSessionError> {
    self.handle_bytes(now_ms, text.as_bytes())
  }

  /// Ingests an inbound WebSocket UTF-8 JSON payload received as raw bytes at `now_ms`.
  pub fn handle_bytes(&mut self, now_ms: u64, bytes: &[u8]) -> Result<(), WsSessionError> {
    let msg = decode_raw_ws_message_bytes(bytes)?;
    self.last_inbound_ms = now_ms;

    match msg {
      WsMessage::Pong => {
        let rtt_ms = self
          .pending_ping_sent_ms
          .take()
          .map(|sent| now_ms.saturating_sub(sent));
        self.ping_queued = false;
        self.events.push_back(WsEvent::Pong(rtt_ms));
      }
      WsMessage::SubscriptionResponse(resp) => {
        let (method, sub) = resp.into_parts();
        let canon = sub.canonicalize();
        match method {
          SubscriptionMethod::Subscribe => {
            if let Some(state) = self.subscriptions.get_mut(&canon)
              && *state == SubscriptionState::PendingSubscribe
            {
              *state = SubscriptionState::Active;
            }
            self.events.push_back(WsEvent::Subscribed(canon));
          }
          SubscriptionMethod::Unsubscribe => {
            if self.subscriptions.get(&canon).copied()
              == Some(SubscriptionState::PendingUnsubscribe)
            {
              self.remove_subscription(&canon);
            }
            self.events.push_back(WsEvent::Unsubscribed(canon));
          }
        }
      }
      WsMessage::Post(post) => {
        self.inflight_posts.remove(&post.id());
        self.events.push_back(WsEvent::PostResponse(post));
      }
      WsMessage::Error(err) => {
        self.events.push_back(WsEvent::ServerError(err));
      }
      other => {
        self.events.push_back(WsEvent::Message(other));
      }
    }

    Ok(())
  }

  /// Polls the next outbound UTF-8 JSON text frame ready for transmission at `now_ms`.
  ///
  /// Respects [`WsSessionConfig::max_outbound_messages_per_minute`] when configured; if rate-limited,
  /// returns `None` and arms [`poll_timeout`](Self::poll_timeout) for the exact unblock instant.
  pub fn poll_transmit(&mut self, now_ms: u64) -> Option<WsOutboundMessage> {
    if !self.connected || self.outbound.is_empty() {
      return None;
    }

    if self.config.max_outbound_messages_per_minute > 0 {
      let budget = self.outbound_budget.get_or_insert_with(|| {
        RateLimitBudget::new(
          RateLimitConfig::new(
            self.config.max_outbound_messages_per_minute,
            self.config.outbound_rate_window_ms,
          ),
          now_ms,
        )
      });
      if let Err(wait_ms) = budget.try_consume(now_ms, 1) {
        self.outbound_blocked_until_ms = Some(now_ms.saturating_add(wait_ms));
        return None;
      }
      self.outbound_blocked_until_ms = None;
    }

    let msg = self.outbound.pop_front()?;
    if msg.kind() == WsOutboundKind::Ping {
      self.ping_queued = false;
      self.pending_ping_sent_ms = Some(now_ms);
    }
    Some(msg)
  }

  /// Pops the next application event from the FIFO event queue.
  #[inline]
  pub fn poll_event(&mut self) -> Option<WsEvent> {
    self.events.pop_front()
  }

  /// Returns the earliest absolute monotonic timestamp (in milliseconds) at which the driver
  /// should call [`handle_timeout`](Self::handle_timeout) (or [`poll_transmit`](Self::poll_transmit)
  /// when outbound rate-limited).
  pub fn poll_timeout(&self) -> Option<u64> {
    if !self.connected {
      return None;
    }

    let mut earliest: Option<u64> = None;
    let mut consider = |deadline: u64| {
      earliest = Some(match earliest {
        Some(cur) => cur.min(deadline),
        None => deadline,
      });
    };

    if !self.outbound.is_empty()
      && let Some(unblock_at) = self.outbound_blocked_until_ms
    {
      consider(unblock_at);
    }

    if let Some(sent_at) = self.pending_ping_sent_ms {
      consider(sent_at.saturating_add(self.config.pong_timeout_ms));
    } else if !self.ping_queued && self.config.ping_interval_ms > 0 {
      consider(
        self
          .last_inbound_ms
          .saturating_add(self.config.ping_interval_ms),
      );
    }

    if self.config.post_timeout_ms > 0 {
      for &sent_at in self.inflight_posts.values() {
        consider(sent_at.saturating_add(self.config.post_timeout_ms));
      }
    }

    earliest
  }

  /// Advances session timers to `now_ms`, expiring timed-out `post` requests, detecting missed
  /// heartbeat pongs, and queuing keepalive pings when the connection has been quiet.
  pub fn handle_timeout(&mut self, now_ms: u64) {
    if !self.connected {
      return;
    }

    if let Some(unblock_at) = self.outbound_blocked_until_ms
      && now_ms >= unblock_at
    {
      self.outbound_blocked_until_ms = None;
    }

    if self.config.post_timeout_ms > 0 && !self.inflight_posts.is_empty() {
      let timeout = self.config.post_timeout_ms;
      let mut expired = Vec::new();
      self.inflight_posts.retain(|&id, &mut sent_at| {
        if sent_at.saturating_add(timeout) <= now_ms {
          expired.push(id);
          false
        } else {
          true
        }
      });
      for id in expired {
        self
          .events
          .push_back(WsEvent::PostFailed(WsPostFailure::new(
            id,
            PostFailure::TimedOut,
          )));
      }
    }

    if let Some(sent_at) = self.pending_ping_sent_ms {
      if sent_at.saturating_add(self.config.pong_timeout_ms) <= now_ms {
        self.pending_ping_sent_ms = None;
        self.last_inbound_ms = now_ms;
        self.events.push_back(WsEvent::HeartbeatTimeout);
      }
    } else if !self.ping_queued
      && self.config.ping_interval_ms > 0
      && self
        .last_inbound_ms
        .saturating_add(self.config.ping_interval_ms)
        <= now_ms
    {
      self.queue_ping();
    }
  }

  fn ensure_post_allowed(&self) -> Result<(), WsSessionError> {
    if !self.connected {
      return Err(WsSessionError::NotConnected);
    }
    if self.inflight_posts.len() >= self.config.max_inflight_posts {
      return Err(WsSessionError::InflightPostLimitExceeded(
        self.config.max_inflight_posts,
      ));
    }
    Ok(())
  }

  fn commit_post(&mut self, id: u64, now_ms: u64, payload: String) -> u64 {
    self.next_post_id = self.next_post_id.wrapping_add(1).max(1);
    self.inflight_posts.insert(id, now_ms);
    self
      .outbound
      .push_back(WsOutboundMessage::new(WsOutboundKind::Post(id), payload));
    id
  }

  fn queue_ping(&mut self) {
    self.ping_queued = true;
    self.outbound.push_front(WsOutboundMessage::new(
      WsOutboundKind::Ping,
      encode_ping().to_owned(),
    ));
  }

  fn remove_subscription(&mut self, canon: &Subscription) {
    self.subscriptions.remove(canon);
    self.subscription_order.retain(|s| s != canon);
  }
}
