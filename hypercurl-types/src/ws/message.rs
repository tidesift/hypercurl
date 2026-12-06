use derive_more::{IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use super::{
  SubscriptionResponse, WsActiveAssetCtx, WsActiveSpotAssetCtx, WsAllDexsAssetCtxs,
  WsAllDexsClearinghouseState, WsAllMids, WsBbo, WsClearinghouseState, WsL2, WsNotification,
  WsOpenOrders, WsOrder, WsOutcomeMetaUpdate, WsSpotState, WsTrade, WsTwapStates, WsUserEvent,
  WsUserFills, WsUserFundings, WsUserHistoricalOrders, WsUserNonFundingLedgerUpdates,
  WsUserTwapHistory, WsUserTwapSliceFills, WsWebData3,
};
use crate::{
  ImmutableSlice,
  info::{Candle, L2Book, perps::ActiveAssetData},
};

/// Payload of a successful `"type": "info"` WebSocket `post` response (`{"type": "...", "data": ...}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsPostInfoPayload<I> {
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  kind: SmolStr,
  data: I,
}

impl<I> WsPostInfoPayload<I> {
  /// Creates a new [`WsPostInfoPayload`].
  #[inline(always)]
  pub fn new(kind: impl Into<SmolStr>, data: I) -> Self {
    Self {
      kind: kind.into(),
      data,
    }
  }

  /// Returns the echoed info response type tag (e.g. `"allMids"`, `"l2Book"`).
  #[inline(always)]
  pub fn kind(&self) -> &str {
    self.kind.as_str()
  }

  /// Returns a reference to the inner info data payload.
  #[inline(always)]
  pub const fn data(&self) -> &I {
    &self.data
  }

  /// Consumes this wrapper and returns the inner info data payload.
  #[inline(always)]
  pub fn into_data(self) -> I {
    self.data
  }
}

/// Discriminated `response` object inside [`WsPostResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(
  feature = "serde",
  serde(tag = "type", content = "payload", rename_all = "camelCase")
)]
pub enum WsPostResponseBody<I, A> {
  /// Successful `/info` post response (`"type": "info"`).
  Info(WsPostInfoPayload<I>),
  /// Signed `/exchange` action post response (`"type": "action"`).
  Action(A),
  /// Server-side HTTP-equivalent error string (`"type": "error"`).
  Error(SmolStr),
}

/// Response envelope delivered on `"channel": "post"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsPostResponse<I, A> {
  id: u64,
  response: WsPostResponseBody<I, A>,
}

impl<I, A> WsPostResponse<I, A> {
  /// Creates a new [`WsPostResponse`].
  #[inline(always)]
  pub const fn new(id: u64, response: WsPostResponseBody<I, A>) -> Self {
    Self { id, response }
  }

  /// Returns the correlated client request ID.
  #[inline(always)]
  pub const fn id(&self) -> u64 {
    self.id
  }

  /// Returns the response body (`info`, `action`, or `error`).
  #[inline(always)]
  pub const fn response(&self) -> &WsPostResponseBody<I, A> {
    &self.response
  }

  /// Consumes the envelope and returns `(id, response)`.
  #[inline(always)]
  pub fn into_parts(self) -> (u64, WsPostResponseBody<I, A>) {
    (self.id, self.response)
  }
}

/// Server-to-client WebSocket JSON envelope (`{"channel": "...", "data": ...}`).
///
/// Generic over the `post` RPC payload types `(I, A)` so `hypercurl-types` stays free of
/// `serde_json` while `hypercurl-proto` can instantiate `WsMessage<Box<RawValue>, Box<RawValue>>`
/// for zero-reparse `HttpOperation` / `ExchangeResponse` decoding.
#[derive(Debug, Clone, PartialEq, Eq, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum WsMessage<I, A> {
  /// Acknowledgment of a `subscribe` or `unsubscribe` request (`"subscriptionResponse"`).
  SubscriptionResponse(SubscriptionResponse),
  /// Application-level heartbeat response (`{"channel":"pong"}`).
  Pong,
  /// Correlated response to a `"method": "post"` request (`"post"`).
  Post(WsPostResponse<I, A>),
  /// Server-reported WebSocket error string (`"error"`).
  Error(SmolStr),
  /// All mid prices on a DEX (`"allMids"`).
  AllMids(WsAllMids),
  /// Top-of-book update (`"bbo"`).
  Bbo(WsBbo),
  /// L2 order book snapshot (`"l2Book"`).
  L2Book(L2Book),
  /// Incremental L2 order book snapshot or diff (`"l2"`).
  L2(WsL2),
  /// Public trade batch (`"trades"`).
  Trades(ImmutableSlice<WsTrade>),
  /// Single real-time candle update (`"candle"`).
  Candle(Candle),
  /// Real-time perpetual asset context (`"activeAssetCtx"`).
  ActiveAssetCtx(WsActiveAssetCtx),
  /// Real-time spot asset context (`"activeSpotAssetCtx"`).
  ActiveSpotAssetCtx(WsActiveSpotAssetCtx),
  /// Asset contexts across all perpetual DEXs (`"allDexsAssetCtxs"`).
  AllDexsAssetCtxs(WsAllDexsAssetCtxs),
  /// Base64 + raw DEFLATE compressed `WsFastAssetCtxs` payload (`"fastAssetCtxs"`).
  FastAssetCtxs(String),
  /// Base64 + raw DEFLATE compressed `WsPac` payload (`"pac"`).
  Pac(String),
  /// Base64 + raw DEFLATE compressed `WsSac` payload (`"sac"`).
  Sac(String),
  /// HIP-4 prediction outcome & question metadata updates (`"outcomeMetaUpdates"`).
  OutcomeMetaUpdates(ImmutableSlice<WsOutcomeMetaUpdate>),
  /// User notification (`"notification"`).
  Notification(WsNotification),
  /// Aggregate frontend user state (`"webData3"`).
  WebData3(WsWebData3),
  /// Single-DEX perpetual clearinghouse state (`"clearinghouseState"`).
  ClearinghouseState(WsClearinghouseState),
  /// Multi-DEX perpetual clearinghouse states (`"allDexsClearinghouseState"`).
  AllDexsClearinghouseState(WsAllDexsClearinghouseState),
  /// User open orders (`"openOrders"`).
  OpenOrders(WsOpenOrders),
  /// User spot clearinghouse state (`"spotState"`).
  SpotState(WsSpotState),
  /// User order lifecycle updates (`"orderUpdates"`).
  OrderUpdates(ImmutableSlice<WsOrder>),
  /// Non-order user events (`"user"`, from `userEvents` subscription).
  User(WsUserEvent),
  /// User fills snapshot or streaming fills (`"userFills"`).
  UserFills(WsUserFills),
  /// User funding snapshot or streaming updates (`"userFundings"`).
  UserFundings(WsUserFundings),
  /// User non-funding ledger updates (`"userNonFundingLedgerUpdates"`).
  UserNonFundingLedgerUpdates(WsUserNonFundingLedgerUpdates),
  /// User active perpetual asset parameters (`"activeAssetData"`).
  ActiveAssetData(ActiveAssetData),
  /// User active TWAP states (`"twapStates"`).
  TwapStates(WsTwapStates),
  /// User TWAP slice fills (`"userTwapSliceFills"`).
  UserTwapSliceFills(WsUserTwapSliceFills),
  /// User TWAP history (`"userTwapHistory"`).
  UserTwapHistory(WsUserTwapHistory),
  /// User historical orders (`"userHistoricalOrders"`).
  UserHistoricalOrders(WsUserHistoricalOrders),
}

impl<I, A> WsMessage<I, A> {
  /// Returns the wire `"channel"` name for this message.
  #[inline(always)]
  pub const fn channel(&self) -> &'static str {
    match self {
      Self::SubscriptionResponse(_) => "subscriptionResponse",
      Self::Pong => "pong",
      Self::Post(_) => "post",
      Self::Error(_) => "error",
      Self::AllMids(_) => "allMids",
      Self::Bbo(_) => "bbo",
      Self::L2Book(_) => "l2Book",
      Self::L2(_) => "l2",
      Self::Trades(_) => "trades",
      Self::Candle(_) => "candle",
      Self::ActiveAssetCtx(_) => "activeAssetCtx",
      Self::ActiveSpotAssetCtx(_) => "activeSpotAssetCtx",
      Self::AllDexsAssetCtxs(_) => "allDexsAssetCtxs",
      Self::FastAssetCtxs(_) => "fastAssetCtxs",
      Self::Pac(_) => "pac",
      Self::Sac(_) => "sac",
      Self::OutcomeMetaUpdates(_) => "outcomeMetaUpdates",
      Self::Notification(_) => "notification",
      Self::WebData3(_) => "webData3",
      Self::ClearinghouseState(_) => "clearinghouseState",
      Self::AllDexsClearinghouseState(_) => "allDexsClearinghouseState",
      Self::OpenOrders(_) => "openOrders",
      Self::SpotState(_) => "spotState",
      Self::OrderUpdates(_) => "orderUpdates",
      Self::User(_) => "user",
      Self::UserFills(_) => "userFills",
      Self::UserFundings(_) => "userFundings",
      Self::UserNonFundingLedgerUpdates(_) => "userNonFundingLedgerUpdates",
      Self::ActiveAssetData(_) => "activeAssetData",
      Self::TwapStates(_) => "twapStates",
      Self::UserTwapSliceFills(_) => "userTwapSliceFills",
      Self::UserTwapHistory(_) => "userTwapHistory",
      Self::UserHistoricalOrders(_) => "userHistoricalOrders",
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use core::{fmt, marker::PhantomData};
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, IgnoredAny, MapAccess, Visitor},
    ser::SerializeStruct,
  };

  impl<I: Serialize, A: Serialize> Serialize for WsMessage<I, A> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      if matches!(self, Self::Pong) {
        let mut s = serializer.serialize_struct("WsMessage", 1)?;
        s.serialize_field("channel", "pong")?;
        return s.end();
      }
      let mut s = serializer.serialize_struct("WsMessage", 2)?;
      s.serialize_field("channel", self.channel())?;
      match self {
        Self::SubscriptionResponse(v) => s.serialize_field("data", v)?,
        Self::Pong => unreachable!(),
        Self::Post(v) => s.serialize_field("data", v)?,
        Self::Error(v) => s.serialize_field("data", v)?,
        Self::AllMids(v) => s.serialize_field("data", v)?,
        Self::Bbo(v) => s.serialize_field("data", v)?,
        Self::L2Book(v) => s.serialize_field("data", v)?,
        Self::L2(v) => s.serialize_field("data", v)?,
        Self::Trades(v) => s.serialize_field("data", v)?,
        Self::Candle(v) => s.serialize_field("data", v)?,
        Self::ActiveAssetCtx(v) => s.serialize_field("data", v)?,
        Self::ActiveSpotAssetCtx(v) => s.serialize_field("data", v)?,
        Self::AllDexsAssetCtxs(v) => s.serialize_field("data", v)?,
        Self::FastAssetCtxs(v) => s.serialize_field("data", v)?,
        Self::Pac(v) => s.serialize_field("data", v)?,
        Self::Sac(v) => s.serialize_field("data", v)?,
        Self::OutcomeMetaUpdates(v) => s.serialize_field("data", v)?,
        Self::Notification(v) => s.serialize_field("data", v)?,
        Self::WebData3(v) => s.serialize_field("data", v)?,
        Self::ClearinghouseState(v) => s.serialize_field("data", v)?,
        Self::AllDexsClearinghouseState(v) => s.serialize_field("data", v)?,
        Self::OpenOrders(v) => s.serialize_field("data", v)?,
        Self::SpotState(v) => s.serialize_field("data", v)?,
        Self::OrderUpdates(v) => s.serialize_field("data", v)?,
        Self::User(v) => s.serialize_field("data", v)?,
        Self::UserFills(v) => s.serialize_field("data", v)?,
        Self::UserFundings(v) => s.serialize_field("data", v)?,
        Self::UserNonFundingLedgerUpdates(v) => s.serialize_field("data", v)?,
        Self::ActiveAssetData(v) => s.serialize_field("data", v)?,
        Self::TwapStates(v) => s.serialize_field("data", v)?,
        Self::UserTwapSliceFills(v) => s.serialize_field("data", v)?,
        Self::UserTwapHistory(v) => s.serialize_field("data", v)?,
        Self::UserHistoricalOrders(v) => s.serialize_field("data", v)?,
      }
      s.end()
    }
  }

  impl<'de, I, A> Deserialize<'de> for WsMessage<I, A>
  where
    I: Deserialize<'de>,
    A: Deserialize<'de>,
  {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct WsMessageVisitor<I, A>(PhantomData<fn() -> (I, A)>);

      impl<'de, I, A> Visitor<'de> for WsMessageVisitor<I, A>
      where
        I: Deserialize<'de>,
        A: Deserialize<'de>,
      {
        type Value = WsMessage<I, A>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a Hyperliquid WebSocket message object with `channel` and `data`")
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
          M: MapAccess<'de>,
        {
          let mut channel: Option<SmolStr> = None;
          let mut message: Option<WsMessage<I, A>> = None;

          while let Some(key) = map.next_key::<SmolStr>()? {
            match key.as_str() {
              "channel" => {
                if channel.is_some() {
                  return Err(M::Error::duplicate_field("channel"));
                }
                let ch: SmolStr = map.next_value()?;
                if ch.as_str() == "pong" {
                  message = Some(WsMessage::Pong);
                }
                channel = Some(ch);
              }
              "data" => {
                let Some(ref ch) = channel else {
                  return Err(M::Error::custom(
                    "expected `channel` field before `data` in WebSocket message",
                  ));
                };
                if ch.as_str() == "pong" {
                  let _: Option<IgnoredAny> = map.next_value()?;
                  continue;
                }
                if message.is_some() {
                  return Err(M::Error::duplicate_field("data"));
                }
                let parsed = match ch.as_str() {
                  "subscriptionResponse" => WsMessage::SubscriptionResponse(map.next_value()?),
                  "post" => WsMessage::Post(map.next_value()?),
                  "error" => WsMessage::Error(map.next_value()?),
                  "allMids" => WsMessage::AllMids(map.next_value()?),
                  "bbo" => WsMessage::Bbo(map.next_value()?),
                  "l2Book" => WsMessage::L2Book(map.next_value()?),
                  "l2" => WsMessage::L2(map.next_value()?),
                  "trades" => WsMessage::Trades(map.next_value()?),
                  "candle" => WsMessage::Candle(map.next_value()?),
                  "activeAssetCtx" => WsMessage::ActiveAssetCtx(map.next_value()?),
                  "activeSpotAssetCtx" => WsMessage::ActiveSpotAssetCtx(map.next_value()?),
                  "allDexsAssetCtxs" => WsMessage::AllDexsAssetCtxs(map.next_value()?),
                  "fastAssetCtxs" => WsMessage::FastAssetCtxs(map.next_value()?),
                  "pac" => WsMessage::Pac(map.next_value()?),
                  "sac" => WsMessage::Sac(map.next_value()?),
                  "outcomeMetaUpdates" => WsMessage::OutcomeMetaUpdates(map.next_value()?),
                  "notification" => WsMessage::Notification(map.next_value()?),
                  "webData3" => WsMessage::WebData3(map.next_value()?),
                  "clearinghouseState" => WsMessage::ClearinghouseState(map.next_value()?),
                  "allDexsClearinghouseState" => {
                    WsMessage::AllDexsClearinghouseState(map.next_value()?)
                  }
                  "openOrders" => WsMessage::OpenOrders(map.next_value()?),
                  "spotState" => WsMessage::SpotState(map.next_value()?),
                  "orderUpdates" => WsMessage::OrderUpdates(map.next_value()?),
                  "user" => WsMessage::User(map.next_value()?),
                  "userFills" => WsMessage::UserFills(map.next_value()?),
                  "userFundings" => WsMessage::UserFundings(map.next_value()?),
                  "userNonFundingLedgerUpdates" => {
                    WsMessage::UserNonFundingLedgerUpdates(map.next_value()?)
                  }
                  "activeAssetData" => WsMessage::ActiveAssetData(map.next_value()?),
                  "twapStates" => WsMessage::TwapStates(map.next_value()?),
                  "userTwapSliceFills" => WsMessage::UserTwapSliceFills(map.next_value()?),
                  "userTwapHistory" => WsMessage::UserTwapHistory(map.next_value()?),
                  "userHistoricalOrders" => WsMessage::UserHistoricalOrders(map.next_value()?),
                  unknown => {
                    return Err(M::Error::custom(format_args!(
                      "unknown Hyperliquid WebSocket channel `{unknown}`"
                    )));
                  }
                };
                message = Some(parsed);
              }
              unknown => {
                #[cfg(feature = "strict-serde")]
                return Err(M::Error::unknown_field(unknown, &["channel", "data"]));
                #[cfg(not(feature = "strict-serde"))]
                {
                  let _ = unknown;
                  let _: IgnoredAny = map.next_value()?;
                }
              }
            }
          }

          match (channel, message) {
            (None, _) => Err(M::Error::missing_field("channel")),
            (Some(_), Some(msg)) => Ok(msg),
            (Some(_), None) => Err(M::Error::missing_field("data")),
          }
        }
      }

      deserializer.deserialize_map(WsMessageVisitor(PhantomData))
    }
  }
};
