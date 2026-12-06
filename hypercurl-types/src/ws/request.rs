use derive_more::IsVariant;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::Subscription;
use crate::{
  exchange::{ExchangeAction, ExchangeRequest},
  info::InfoRequest,
};

/// Static wire JSON payload for a Hyperliquid WebSocket application heartbeat ping.
pub const PING_REQUEST_BODY: &str = r#"{"method":"ping"}"#;

/// Inner `request` object carried inside a WebSocket `"method": "post"` message.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(
  feature = "serde",
  serde(tag = "type", content = "payload", rename_all = "camelCase")
)]
pub enum WsPostRequest<I = InfoRequest<'static>, A = ExchangeRequest<ExchangeAction>> {
  /// An `/info` query executed over the WebSocket (`"type": "info"`).
  Info(I),
  /// A signed `/exchange` action executed over the WebSocket (`"type": "action"`).
  Action(A),
}

/// Outbound client-to-server WebSocket JSON message.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "method", rename_all = "camelCase"))]
pub enum WsRequest<I = InfoRequest<'static>, A = ExchangeRequest<ExchangeAction>> {
  /// Subscribe to a real-time data stream (`"method": "subscribe"`).
  Subscribe {
    /// Subscription descriptor.
    subscription: Subscription,
  },
  /// Unsubscribe from a real-time data stream (`"method": "unsubscribe"`).
  Unsubscribe {
    /// Subscription descriptor matching the active subscription.
    subscription: Subscription,
  },
  /// Application-level heartbeat ping (`{"method":"ping"}`).
  Ping,
  /// Post an `/info` request or signed `/exchange` action over the WebSocket (`"method": "post"`).
  Post {
    /// Client-assigned request correlation ID echoed in the `"channel": "post"` response.
    id: u64,
    /// Wrapped info or signed action request.
    request: WsPostRequest<I, A>,
  },
}

impl WsRequest<(), ()> {
  /// Creates a subscribe request without binding generic `post` payload types.
  #[inline(always)]
  pub const fn subscribe(subscription: Subscription) -> Self {
    Self::Subscribe { subscription }
  }

  /// Creates an unsubscribe request without binding generic `post` payload types.
  #[inline(always)]
  pub const fn unsubscribe(subscription: Subscription) -> Self {
    Self::Unsubscribe { subscription }
  }

  /// Creates a heartbeat ping request.
  #[inline(always)]
  pub const fn ping() -> Self {
    Self::Ping
  }
}

impl<I, A> WsRequest<I, A> {
  /// Creates a `"method": "post"` request carrying an `/info` payload.
  #[inline(always)]
  pub const fn post_info(id: u64, payload: I) -> Self {
    Self::Post {
      id,
      request: WsPostRequest::Info(payload),
    }
  }

  /// Creates a `"method": "post"` request carrying a signed `/exchange` action payload.
  #[inline(always)]
  pub const fn post_action(id: u64, payload: A) -> Self {
    Self::Post {
      id,
      request: WsPostRequest::Action(payload),
    }
  }
}
