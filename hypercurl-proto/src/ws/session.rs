//! Deterministic, transport-blind Sans-I/O WebSocket session state machine for Hyperliquid Core.

// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use alloy_primitives::Address;
use hypercurl_types::ws::{Subscription, SubscriptionMethod, WsMessage};
use packvec::{Utf8Bytes, format_utf8bytes};
use serde::{Deserialize, Serialize};
use vitrina::View;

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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, get(const, attrs(inline)))]
pub struct WsSessionConfig {
  /// The duration of inbound silence (ms) before scheduling a keepalive ping (`0` disables).
  #[view(with(const, attrs(inline)))]
  ping_interval_ms: u64,
  /// The duration (ms) to wait for a pong before emitting [`WsEvent::HeartbeatTimeout`].
  #[view(with(const, attrs(inline)))]
  pong_timeout_ms: u64,
  /// The duration (ms) before an unanswered `post` fails (`0` disables).
  #[view(with(const, attrs(inline)))]
  post_timeout_ms: u64,
  /// The maximum number of concurrent subscriptions tracked by this session.
  #[view(with(const, attrs(inline)))]
  max_subscriptions: usize,
  /// The maximum number of unique user addresses across user-scoped subscriptions.
  #[view(with(const, attrs(inline)))]
  max_unique_users: usize,
  /// The maximum number of simultaneous inflight `"method": "post"` requests.
  #[view(with(const, attrs(inline)))]
  max_inflight_posts: usize,
  /// The maximum outbound messages permitted per [`outbound_rate_window_ms`](Self::outbound_rate_window_ms)
  /// (`0` disables local outbound pacing).
  max_outbound_messages_per_minute: u32,
  /// The rolling rate-limit window duration in milliseconds for outbound messages.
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, is(attrs(inline)))]
pub enum SubscriptionState {
  /// Subscribe frame queued or transmitted; waiting for server `subscriptionResponse`.
  PendingSubscribe,
  /// Server acknowledged `subscribe`; stream is active.
  Active,
  /// Unsubscribe frame queued or transmitted; waiting for server `subscriptionResponse`.
  PendingUnsubscribe,
}

/// Classification of an outbound WebSocket JSON frame produced by [`WsSession::poll_transmit`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  is(attrs(inline)),
  unwrap(attrs(inline)),
  try_unwrap(attrs(inline))
)]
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct WsOutboundMessage {
  /// The classification of this outbound frame.
  kind: WsOutboundKind,
  /// The UTF-8 JSON text frame payload.
  #[view(
    get(rename = as_str),
    get(name = as_bytes, type = &[u8], fn = String::as_bytes, attrs(inline)),
    into(rename = into_string, attrs(inline))
  )]
  payload: String,
}

impl WsOutboundMessage {
  #[inline(always)]
  const fn new(kind: WsOutboundKind, payload: String) -> Self {
    Self { kind, payload }
  }
}

/// Failure reason reported by [`WsPostFailure`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
pub enum PostFailure {
  /// The request was removed before it was handed to the transport.
  #[view(str = "not sent")]
  NotSent,
  /// The request was handed to the transport but its outcome is not known.
  #[view(str = "unknown")]
  Unknown,
}

/// Local failure details for an inflight `"method": "post"` request carried by
/// [`WsEvent::PostFailed`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("WebSocket post request {id} failed: {reason}")]
pub struct WsPostFailure {
  /// The client correlation ID of the failed `post` request.
  id: u64,
  /// Whether the request was handed to the transport.
  reason: PostFailure,
  /// An undecodable correlated response, if one arrived.
  raw_response: Option<Utf8Bytes>,
}

impl WsPostFailure {
  /// Creates a failure without an exchange response.
  pub const fn new(id: u64, reason: PostFailure) -> Self {
    Self {
      id,
      reason,
      raw_response: None,
    }
  }

  /// Creates an uncertain failure with the original correlated response frame.
  pub fn unknown_with_response(id: u64, raw_response: &str) -> Self {
    Self {
      id,
      reason: PostFailure::Unknown,
      raw_response: Some(Utf8Bytes::copy_from_str(raw_response)),
    }
  }

  /// Returns the post correlation ID.
  pub const fn id(&self) -> u64 {
    self.id
  }

  /// Returns the request's disposition.
  pub const fn reason(&self) -> PostFailure {
    self.reason
  }

  /// Returns the original correlated response frame, when one could not be decoded.
  pub fn raw_response(&self) -> Option<&str> {
    self.raw_response.as_ref().map(Utf8Bytes::as_str)
  }
}

/// A WebSocket text frame that could not be decoded, carried by [`WsEvent::Unreadable`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
pub struct WsUnreadable {
  /// The whole raw UTF-8 text frame as received.
  #[view(new(into), into(attrs(inline)))]
  text: Utf8Bytes,
  /// Description of why decoding the frame failed.
  #[view(new(into), into(attrs(inline)))]
  error: Utf8Bytes,
}

/// Application-level event emitted by [`WsSession::poll_event`].
#[derive(Debug, Clone, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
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
  ServerError(Utf8Bytes),
  /// An outstanding heartbeat ping went unanswered past [`WsSessionConfig::pong_timeout_ms`];
  /// the transport driver should close and reconnect the socket.
  HeartbeatTimeout,
  /// The transport is connected, for the first time or again. Subscriptions are being sent.
  Connected,
  /// The transport is gone, with what is known of the reason. What happens until the next
  /// `Subscribed` of a feed is missing in that feed.
  Disconnected(Option<Utf8Bytes>),
  /// A frame that could not be decoded, as it came. The connection goes on.
  Unreadable(WsUnreadable),
}

/// Error returned by [`WsSession`] control and ingestion methods.
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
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
  inflight_posts: BTreeMap<u64, InflightPost>,
  outbound: VecDeque<WsOutboundMessage>,
  events: VecDeque<(WsEvent, Option<String>)>,
  outbound_budget: Option<RateLimitBudget>,
  outbound_blocked_until_ms: Option<u64>,
  last_inbound_ms: u64,
  ping_queued: bool,
  pending_ping_sent_ms: Option<u64>,
}

#[derive(Debug, Copy, Clone)]
struct InflightPost {
  admitted_at: u64,
  handed_off: bool,
}

impl InflightPost {
  const fn failure(self) -> PostFailure {
    if self.handed_off {
      PostFailure::Unknown
    } else {
      PostFailure::NotSent
    }
  }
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
  /// Queues [`WsEvent::Connected`], clears stale transmit buffers, resets heartbeat state, drops
  /// any unsubscriptions that were pending prior to disconnect, and automatically re-queues
  /// `"method": "subscribe"` frames for every desired subscription in FIFO order.
  pub fn handle_connected(&mut self, now_ms: u64) {
    if self.connected || !self.inflight_posts.is_empty() {
      self.disconnect(None);
    }
    self.connected = true;
    self.last_inbound_ms = now_ms;
    self.ping_queued = false;
    self.pending_ping_sent_ms = None;
    self.outbound.clear();
    self.outbound_blocked_until_ms = None;
    self.push_event(WsEvent::Connected);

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
  /// When the session was connected, queues [`WsEvent::Disconnected`] with `None` before failing
  /// every inflight `"method": "post"` according to its handoff state. Drops queued
  /// outbound frames and pending unsubscriptions, and marks remaining desired subscriptions as
  /// [`SubscriptionState::PendingSubscribe`] so they will replay on the next
  /// [`handle_connected`](Self::handle_connected).
  pub fn handle_disconnected(&mut self) {
    self.disconnect(None);
  }

  /// As [`handle_disconnected`](Self::handle_disconnected), with a reason for the event.
  pub fn handle_disconnected_because(&mut self, reason: &str) {
    self.disconnect(Some(Utf8Bytes::copy_from_str(reason)));
  }

  fn disconnect(&mut self, reason: Option<Utf8Bytes>) {
    let was_connected = self.connected;
    self.connected = false;
    self.ping_queued = false;
    self.pending_ping_sent_ms = None;
    self.outbound.clear();
    self.outbound_blocked_until_ms = None;

    if was_connected {
      self.push_event(WsEvent::Disconnected(reason));
    }

    let inflight = core::mem::take(&mut self.inflight_posts);
    for (id, post) in inflight {
      self.push_event(WsEvent::PostFailed(WsPostFailure::new(id, post.failure())));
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

  /// Cancels a queued post before handoff and emits its [`PostFailure::NotSent`] outcome.
  ///
  /// Returns `false` if the ID is not pending or the transport has already received the frame.
  pub fn cancel_queued_post(&mut self, id: u64) -> bool {
    if !self
      .inflight_posts
      .get(&id)
      .is_some_and(|post| !post.handed_off)
    {
      return false;
    }
    self.inflight_posts.remove(&id);
    self
      .outbound
      .retain(|message| message.kind() != WsOutboundKind::Post(id));
    if self.outbound.is_empty() {
      self.outbound_blocked_until_ms = None;
    }
    self.push_event(WsEvent::PostFailed(WsPostFailure::new(
      id,
      PostFailure::NotSent,
    )));
    true
  }

  /// Ingests an inbound WebSocket UTF-8 JSON text frame received at `now_ms`.
  #[inline]
  pub fn handle_text(&mut self, now_ms: u64, text: &str) -> Result<(), WsSessionError> {
    self.handle_bytes(now_ms, text.as_bytes())
  }

  /// As [`handle_text`](Self::handle_text); what cannot be decoded becomes [`WsEvent::Unreadable`]
  /// and no error.
  pub fn handle_text_or_keep(&mut self, now_ms: u64, text: &str) -> Result<(), WsSessionError> {
    match self.handle_text(now_ms, text) {
      Ok(()) => Ok(()),
      Err(WsSessionError::Decode(err)) => {
        self.push_event(WsEvent::Unreadable(WsUnreadable::new(
          Utf8Bytes::copy_from_str(text),
          format_utf8bytes!("{err}"),
        )));
        Ok(())
      }
      Err(err) => Err(err),
    }
  }

  /// Ingests an inbound WebSocket UTF-8 JSON payload received as raw bytes at `now_ms`.
  pub fn handle_bytes(&mut self, now_ms: u64, bytes: &[u8]) -> Result<(), WsSessionError> {
    self.last_inbound_ms = now_ms;
    let msg = match decode_raw_ws_message_bytes(bytes) {
      Ok(msg) => msg,
      Err(err) => {
        if let Some(id) = correlated_post_id(bytes)
          && self
            .inflight_posts
            .get(&id)
            .is_some_and(|post| post.handed_off)
          && let Ok(text) = core::str::from_utf8(bytes)
        {
          self.inflight_posts.remove(&id);
          self.push_event(WsEvent::PostFailed(WsPostFailure::unknown_with_response(
            id, text,
          )));
          return Ok(());
        }
        return Err(err.into());
      }
    };

    match msg {
      WsMessage::Pong => {
        let rtt_ms = self
          .pending_ping_sent_ms
          .take()
          .map(|sent| now_ms.saturating_sub(sent));
        self.ping_queued = false;
        self.push_event(WsEvent::Pong(rtt_ms));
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
            self.push_event(WsEvent::Subscribed(canon));
          }
          SubscriptionMethod::Unsubscribe => {
            if self.subscriptions.get(&canon).copied()
              == Some(SubscriptionState::PendingUnsubscribe)
            {
              self.remove_subscription(&canon);
            }
            self.push_event(WsEvent::Unsubscribed(canon));
          }
        }
      }
      WsMessage::Post(post) => {
        let matched = self
          .inflight_posts
          .get(&post.id())
          .is_some_and(|pending| pending.handed_off);
        if matched {
          self.inflight_posts.remove(&post.id());
        }
        let raw = matched.then(|| String::from_utf8_lossy(bytes).into_owned());
        self.events.push_back((WsEvent::PostResponse(post), raw));
      }
      WsMessage::Error(err) => {
        self.push_event(WsEvent::ServerError(err));
      }
      other => {
        self.push_event(WsEvent::Message(other));
      }
    }

    Ok(())
  }

  /// Polls the next outbound UTF-8 JSON text frame ready for transmission at `now_ms`.
  ///
  /// Respects [`WsSessionConfig::max_outbound_messages_per_minute`] when configured; if rate-limited,
  /// returns `None` and arms [`poll_timeout`](Self::poll_timeout) for the exact unblock instant.
  pub fn poll_transmit(&mut self, now_ms: u64) -> Option<WsOutboundMessage> {
    if !self.connected {
      return None;
    }

    self.expire_posts(now_ms);
    if self.outbound.is_empty() {
      self.outbound_blocked_until_ms = None;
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
    match msg.kind() {
      WsOutboundKind::Ping => {
        self.ping_queued = false;
        self.pending_ping_sent_ms = Some(now_ms);
      }
      WsOutboundKind::Post(id) => {
        if let Some(post) = self.inflight_posts.get_mut(&id) {
          post.handed_off = true;
        }
      }
      _ => {}
    }
    Some(msg)
  }

  /// Pops the next application event from the FIFO event queue.
  #[inline]
  pub fn poll_event(&mut self) -> Option<WsEvent> {
    self.poll_event_with_raw().map(|(event, _)| event)
  }

  /// Pops an event and the original frame for a response correlated to a handed-off post.
  ///
  /// Unmatched and late responses have no correlated frame in this return value and remain
  /// observable as [`WsEvent::PostResponse`].
  pub fn poll_event_with_raw(&mut self) -> Option<(WsEvent, Option<String>)> {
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
      for post in self.inflight_posts.values() {
        consider(post.admitted_at.saturating_add(self.config.post_timeout_ms));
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

    self.expire_posts(now_ms);

    if let Some(sent_at) = self.pending_ping_sent_ms {
      if sent_at.saturating_add(self.config.pong_timeout_ms) <= now_ms {
        self.pending_ping_sent_ms = None;
        self.last_inbound_ms = now_ms;
        self.push_event(WsEvent::HeartbeatTimeout);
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

  fn expire_posts(&mut self, now_ms: u64) {
    let timeout = self.config.post_timeout_ms;
    if timeout == 0 || self.inflight_posts.is_empty() {
      return;
    }

    let mut expired = Vec::new();
    self.inflight_posts.retain(|&id, post| {
      if post.admitted_at.saturating_add(timeout) <= now_ms {
        expired.push((id, post.failure()));
        false
      } else {
        true
      }
    });
    if expired.is_empty() {
      return;
    }

    self.outbound.retain(|message| match message.kind() {
      WsOutboundKind::Post(id) => !expired.iter().any(|(expired_id, _)| *expired_id == id),
      _ => true,
    });
    for (id, reason) in expired {
      self.push_event(WsEvent::PostFailed(WsPostFailure::new(id, reason)));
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
    self.inflight_posts.insert(
      id,
      InflightPost {
        admitted_at: now_ms,
        handed_off: false,
      },
    );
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

  fn push_event(&mut self, event: WsEvent) {
    self.events.push_back((event, None));
  }
}

fn correlated_post_id(bytes: &[u8]) -> Option<u64> {
  #[derive(Deserialize)]
  struct Envelope<'a> {
    channel: &'a str,
    data: Correlation,
  }

  #[derive(Deserialize)]
  struct Correlation {
    id: u64,
  }

  let envelope: Envelope<'_> = serde_json::from_slice(bytes).ok()?;
  (envelope.channel == "post").then_some(envelope.data.id)
}
