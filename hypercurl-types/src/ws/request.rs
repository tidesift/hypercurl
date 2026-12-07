use derive_more::{IsVariant, TryUnwrap, Unwrap};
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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

/// Correlated payload carried inside [`WsRequest::Post`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct WsPostPayload<I = InfoRequest<'static>, A = ExchangeRequest<ExchangeAction>> {
  id: u64,
  request: WsPostRequest<I, A>,
}

impl<I, A> WsPostPayload<I, A> {
  /// Creates a new [`WsPostPayload`] with client correlation `id` and inner `request`.
  #[inline(always)]
  pub const fn new(id: u64, request: WsPostRequest<I, A>) -> Self {
    Self { id, request }
  }

  /// Returns the client-assigned correlation ID echoed in `"channel": "post"`.
  #[inline(always)]
  pub const fn id(&self) -> u64 {
    self.id
  }

  /// Returns a reference to the wrapped info or signed action request.
  #[inline(always)]
  pub const fn request(&self) -> &WsPostRequest<I, A> {
    &self.request
  }

  /// Consumes this payload and returns `(id, request)`.
  #[inline(always)]
  pub fn into_parts(self) -> (u64, WsPostRequest<I, A>) {
    (self.id, self.request)
  }
}

/// Outbound client-to-server WebSocket JSON message.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
pub enum WsRequest<I = InfoRequest<'static>, A = ExchangeRequest<ExchangeAction>> {
  /// Subscribe to a real-time data stream (`"method": "subscribe"`).
  Subscribe(Subscription),
  /// Unsubscribe from a real-time data stream (`"method": "unsubscribe"`).
  Unsubscribe(Subscription),
  /// Application-level heartbeat ping (`{"method":"ping"}`).
  Ping,
  /// Post an `/info` request or signed `/exchange` action over the WebSocket (`"method": "post"`).
  Post(WsPostPayload<I, A>),
}

impl WsRequest<(), ()> {
  /// Creates a subscribe request without binding generic `post` payload types.
  #[inline(always)]
  pub const fn subscribe(subscription: Subscription) -> Self {
    Self::Subscribe(subscription)
  }

  /// Creates an unsubscribe request without binding generic `post` payload types.
  #[inline(always)]
  pub const fn unsubscribe(subscription: Subscription) -> Self {
    Self::Unsubscribe(subscription)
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
    Self::Post(WsPostPayload::new(id, WsPostRequest::Info(payload)))
  }

  /// Creates a `"method": "post"` request carrying a signed `/exchange` action payload.
  #[inline(always)]
  pub const fn post_action(id: u64, payload: A) -> Self {
    Self::Post(WsPostPayload::new(id, WsPostRequest::Action(payload)))
  }
}

#[cfg(feature = "serde")]
mod serde_impls {
  use serde::{Deserialize, Deserializer, Serialize, Serializer};

  use super::*;

  #[derive(Serialize)]
  #[serde(tag = "method", rename_all = "camelCase")]
  enum WsRequestWireRef<'a, I, A> {
    Subscribe {
      subscription: &'a Subscription,
    },
    Unsubscribe {
      subscription: &'a Subscription,
    },
    Ping,
    Post {
      id: u64,
      request: &'a WsPostRequest<I, A>,
    },
  }

  #[derive(Deserialize)]
  #[serde(tag = "method", rename_all = "camelCase")]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  enum WsRequestWire<I, A> {
    Subscribe {
      subscription: Subscription,
    },
    Unsubscribe {
      subscription: Subscription,
    },
    Ping,
    Post {
      id: u64,
      request: WsPostRequest<I, A>,
    },
  }

  impl<I: Serialize, A: Serialize> Serialize for WsRequest<I, A> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let wire = match self {
        Self::Subscribe(subscription) => WsRequestWireRef::Subscribe { subscription },
        Self::Unsubscribe(subscription) => WsRequestWireRef::Unsubscribe { subscription },
        Self::Ping => WsRequestWireRef::Ping,
        Self::Post(payload) => WsRequestWireRef::Post {
          id: payload.id,
          request: &payload.request,
        },
      };
      wire.serialize(serializer)
    }
  }

  impl<'de, I: Deserialize<'de>, A: Deserialize<'de>> Deserialize<'de> for WsRequest<I, A> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let wire = WsRequestWire::<I, A>::deserialize(deserializer)?;
      Ok(match wire {
        WsRequestWire::Subscribe { subscription } => Self::Subscribe(subscription),
        WsRequestWire::Unsubscribe { subscription } => Self::Unsubscribe(subscription),
        WsRequestWire::Ping => Self::Ping,
        WsRequestWire::Post { id, request } => Self::Post(WsPostPayload { id, request }),
      })
    }
  }
}
