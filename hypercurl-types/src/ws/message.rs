#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use super::{
  SubscriptionResponse, WsActiveAssetCtx, WsActiveSpotAssetCtx, WsAllDexsAssetCtxs,
  WsAllDexsClearinghouseState, WsAllMids, WsBbo, WsClearinghouseState, WsL2, WsNotification,
  WsOpenOrders, WsOrder, WsOutcomeMetaUpdate, WsSpotState, WsTrade, WsTwapStates, WsUserEvent,
  WsUserFills, WsUserFundings, WsUserHistoricalOrders, WsUserNonFundingLedgerUpdates,
  WsUserTwapHistory, WsUserTwapSliceFills, WsWebData3,
};
use crate::{
  ImmutableSlice, UnknownMessage, Utf8Bytes,
  info::{Candle, L2Book, perps::ActiveAssetData},
};

/// Payload of a successful `"type": "info"` WebSocket `post` response (`{"type": "...", "data": ...}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsPostInfoPayload<I> {
  /// The echoed info response type tag (e.g. `"allMids"`, `"l2Book"`).
  #[view(new(into), get(const = false))]
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  kind: Utf8Bytes,
  /// The inner info data payload.
  #[view(get(by = ref), into(attrs(inline)))]
  data: I,
}

/// Discriminated `response` object inside [`WsPostResponse`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsPostResponseBody<I, A> {
  /// Successful `/info` post response (`"type": "info"`).
  Info(WsPostInfoPayload<I>),
  /// Signed `/exchange` action post response (`"type": "action"`).
  Action(A),
  /// Server-side HTTP-equivalent error string (`"type": "error"`).
  Error(Utf8Bytes),
  /// A WebSocket `post` response `"type"` not recognized by this version of the crate.
  ///
  /// When decoded by `hypercurl_proto::ws::decode_raw_ws_message_bytes_with`,
  /// [`UnknownMessage::raw`] holds the exact wire octets of the `response` object; when
  /// deserialized standalone via `serde::Deserialize`, it holds the response object written anew
  /// as JSON.
  Other(UnknownMessage),
}

/// Response envelope delivered on `"channel": "post"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsPostResponse<I, A> {
  /// The correlated client request ID.
  id: u64,
  /// The response body (`info`, `action`, or `error`).
  response: WsPostResponseBody<I, A>,
}

impl<I, A> WsPostResponse<I, A> {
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
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsMessage<I, A> {
  /// Acknowledgment of a `subscribe` or `unsubscribe` request (`"subscriptionResponse"`).
  SubscriptionResponse(SubscriptionResponse),
  /// Application-level heartbeat response (`{"channel":"pong"}`).
  Pong,
  /// Correlated response to a `"method": "post"` request (`"post"`).
  Post(WsPostResponse<I, A>),
  /// Server-reported WebSocket error string (`"error"`).
  Error(Utf8Bytes),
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
  /// A WebSocket `"channel"` not recognized by this version of the crate.
  ///
  /// When decoded by `hypercurl_proto::ws::decode_raw_ws_message_bytes_with`,
  /// [`UnknownMessage::raw`] holds the whole frame octet-for-octet; when deserialized standalone
  /// via `serde::Deserialize`, it holds the message object written anew as JSON.
  Other(UnknownMessage),
}

impl<I, A> WsMessage<I, A> {
  /// Returns the wire `"channel"` name for this message.
  #[inline(always)]
  pub fn channel(&self) -> &str {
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
      Self::Other(unknown) => unknown.name(),
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  #[cfg(not(feature = "strict-serde"))]
  use crate::utils::serde::unknown_json::unknown_from_map_entries;
  use core::{fmt, marker::PhantomData};
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, IgnoredAny, MapAccess, Visitor},
    ser::SerializeStruct,
  };
  use tidecurl_utils::serde_ext::{BufferedDeserializer, BufferedValue};

  const KNOWN_POST_TYPES: &[&str] = &["info", "action", "error"];

  const KNOWN_CHANNELS: &[&str] = &[
    "subscriptionResponse",
    "pong",
    "post",
    "error",
    "allMids",
    "bbo",
    "l2Book",
    "l2",
    "trades",
    "candle",
    "activeAssetCtx",
    "activeSpotAssetCtx",
    "allDexsAssetCtxs",
    "fastAssetCtxs",
    "pac",
    "sac",
    "outcomeMetaUpdates",
    "notification",
    "webData3",
    "clearinghouseState",
    "allDexsClearinghouseState",
    "openOrders",
    "spotState",
    "orderUpdates",
    "user",
    "userFills",
    "userFundings",
    "userNonFundingLedgerUpdates",
    "activeAssetData",
    "twapStates",
    "userTwapSliceFills",
    "userTwapHistory",
    "userHistoricalOrders",
  ];

  impl<I: Serialize, A: Serialize> Serialize for WsPostResponseBody<I, A> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Info(v) => {
          let mut s = serializer.serialize_struct("WsPostResponseBody", 2)?;
          s.serialize_field("type", "info")?;
          s.serialize_field("payload", v)?;
          s.end()
        }
        Self::Action(v) => {
          let mut s = serializer.serialize_struct("WsPostResponseBody", 2)?;
          s.serialize_field("type", "action")?;
          s.serialize_field("payload", v)?;
          s.end()
        }
        Self::Error(v) => {
          let mut s = serializer.serialize_struct("WsPostResponseBody", 2)?;
          s.serialize_field("type", "error")?;
          s.serialize_field("payload", v)?;
          s.end()
        }
        Self::Other(unknown) => {
          let mut s = serializer.serialize_struct("WsPostResponseBody", 1)?;
          s.serialize_field("type", unknown.name())?;
          s.end()
        }
      }
    }
  }

  impl<'de, I, A> Deserialize<'de> for WsPostResponseBody<I, A>
  where
    I: Deserialize<'de>,
    A: Deserialize<'de>,
  {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct WsPostResponseBodyVisitor<I, A>(PhantomData<fn() -> (I, A)>);

      impl<'de, I, A> Visitor<'de> for WsPostResponseBodyVisitor<I, A>
      where
        I: Deserialize<'de>,
        A: Deserialize<'de>,
      {
        type Value = WsPostResponseBody<I, A>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a WebSocket post response object with `type` and `payload`")
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
          M: MapAccess<'de>,
        {
          let mut kind: Option<Utf8Bytes> = None;
          let mut body: Option<WsPostResponseBody<I, A>> = None;
          let mut buffered_payload: Option<BufferedValue> = None;
          #[cfg(not(feature = "strict-serde"))]
          let mut extra_entries: Vec<(BufferedValue, BufferedValue)> = Vec::new();

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            match key.as_str() {
              "type" => {
                if kind.is_some() {
                  return Err(M::Error::duplicate_field("type"));
                }
                let k: Utf8Bytes = map.next_value()?;
                #[cfg(feature = "strict-serde")]
                if !KNOWN_POST_TYPES.contains(&k.as_str()) {
                  return Err(M::Error::unknown_variant(k.as_str(), KNOWN_POST_TYPES));
                }
                kind = Some(k);
              }
              "payload" => {
                if body.is_some() || buffered_payload.is_some() {
                  return Err(M::Error::duplicate_field("payload"));
                }
                match kind.as_deref() {
                  Some("info") => body = Some(WsPostResponseBody::Info(map.next_value()?)),
                  Some("action") => body = Some(WsPostResponseBody::Action(map.next_value()?)),
                  Some("error") => body = Some(WsPostResponseBody::Error(map.next_value()?)),
                  _ => buffered_payload = Some(map.next_value()?),
                }
              }
              #[cfg(feature = "strict-serde")]
              unknown => return Err(M::Error::unknown_field(unknown, &["type", "payload"])),
              #[cfg(not(feature = "strict-serde"))]
              other_key => match kind.as_deref() {
                Some(k) if KNOWN_POST_TYPES.contains(&k) => {
                  let _: IgnoredAny = map.next_value()?;
                }
                _ => {
                  let val: BufferedValue = map.next_value()?;
                  extra_entries.push((BufferedValue::Str(other_key.to_owned()), val));
                }
              },
            }
          }

          match kind {
            None => Err(M::Error::missing_field("type")),
            Some(k) if KNOWN_POST_TYPES.contains(&k.as_str()) => {
              if let Some(b) = body {
                return Ok(b);
              }
              let buf = buffered_payload.ok_or_else(|| M::Error::missing_field("payload"))?;
              let de = BufferedDeserializer::<M::Error>::new(buf);
              match k.as_str() {
                "info" => WsPostInfoPayload::<I>::deserialize(de).map(WsPostResponseBody::Info),
                "action" => A::deserialize(de).map(WsPostResponseBody::Action),
                "error" => Utf8Bytes::deserialize(de).map(WsPostResponseBody::Error),
                _ => unreachable!(),
              }
            }
            Some(k) => {
              #[cfg(feature = "strict-serde")]
              return Err(M::Error::unknown_variant(k.as_str(), KNOWN_POST_TYPES));
              #[cfg(not(feature = "strict-serde"))]
              {
                let mut entries = Vec::with_capacity(2 + extra_entries.len());
                entries.push((
                  BufferedValue::Str(String::from("type")),
                  BufferedValue::Str(k.as_str().to_owned()),
                ));
                if let Some(buf) = buffered_payload {
                  entries.push((BufferedValue::Str(String::from("payload")), buf));
                }
                entries.extend(extra_entries);
                Ok(WsPostResponseBody::Other(unknown_from_map_entries(
                  k, entries,
                )))
              }
            }
          }
        }
      }

      deserializer.deserialize_map(WsPostResponseBodyVisitor(PhantomData))
    }
  }

  fn decode_known_channel_data<'de, I, A, D>(
    channel: &str,
    deserializer: D,
  ) -> Result<WsMessage<I, A>, D::Error>
  where
    I: Deserialize<'de>,
    A: Deserialize<'de>,
    D: Deserializer<'de>,
  {
    match channel {
      "subscriptionResponse" => {
        SubscriptionResponse::deserialize(deserializer).map(WsMessage::SubscriptionResponse)
      }
      "post" => WsPostResponse::<I, A>::deserialize(deserializer).map(WsMessage::Post),
      "error" => Utf8Bytes::deserialize(deserializer).map(WsMessage::Error),
      "allMids" => WsAllMids::deserialize(deserializer).map(WsMessage::AllMids),
      "bbo" => WsBbo::deserialize(deserializer).map(WsMessage::Bbo),
      "l2Book" => L2Book::deserialize(deserializer).map(WsMessage::L2Book),
      "l2" => WsL2::deserialize(deserializer).map(WsMessage::L2),
      "trades" => ImmutableSlice::<WsTrade>::deserialize(deserializer).map(WsMessage::Trades),
      "candle" => Candle::deserialize(deserializer).map(WsMessage::Candle),
      "activeAssetCtx" => {
        WsActiveAssetCtx::deserialize(deserializer).map(WsMessage::ActiveAssetCtx)
      }
      "activeSpotAssetCtx" => {
        WsActiveSpotAssetCtx::deserialize(deserializer).map(WsMessage::ActiveSpotAssetCtx)
      }
      "allDexsAssetCtxs" => {
        WsAllDexsAssetCtxs::deserialize(deserializer).map(WsMessage::AllDexsAssetCtxs)
      }
      "fastAssetCtxs" => String::deserialize(deserializer).map(WsMessage::FastAssetCtxs),
      "pac" => String::deserialize(deserializer).map(WsMessage::Pac),
      "sac" => String::deserialize(deserializer).map(WsMessage::Sac),
      "outcomeMetaUpdates" => ImmutableSlice::<WsOutcomeMetaUpdate>::deserialize(deserializer)
        .map(WsMessage::OutcomeMetaUpdates),
      "notification" => WsNotification::deserialize(deserializer).map(WsMessage::Notification),
      "webData3" => WsWebData3::deserialize(deserializer).map(WsMessage::WebData3),
      "clearinghouseState" => {
        WsClearinghouseState::deserialize(deserializer).map(WsMessage::ClearinghouseState)
      }
      "allDexsClearinghouseState" => WsAllDexsClearinghouseState::deserialize(deserializer)
        .map(WsMessage::AllDexsClearinghouseState),
      "openOrders" => WsOpenOrders::deserialize(deserializer).map(WsMessage::OpenOrders),
      "spotState" => WsSpotState::deserialize(deserializer).map(WsMessage::SpotState),
      "orderUpdates" => {
        ImmutableSlice::<WsOrder>::deserialize(deserializer).map(WsMessage::OrderUpdates)
      }
      "user" => WsUserEvent::deserialize(deserializer).map(WsMessage::User),
      "userFills" => WsUserFills::deserialize(deserializer).map(WsMessage::UserFills),
      "userFundings" => WsUserFundings::deserialize(deserializer).map(WsMessage::UserFundings),
      "userNonFundingLedgerUpdates" => WsUserNonFundingLedgerUpdates::deserialize(deserializer)
        .map(WsMessage::UserNonFundingLedgerUpdates),
      "activeAssetData" => {
        ActiveAssetData::deserialize(deserializer).map(WsMessage::ActiveAssetData)
      }
      "twapStates" => WsTwapStates::deserialize(deserializer).map(WsMessage::TwapStates),
      "userTwapSliceFills" => {
        WsUserTwapSliceFills::deserialize(deserializer).map(WsMessage::UserTwapSliceFills)
      }
      "userTwapHistory" => {
        WsUserTwapHistory::deserialize(deserializer).map(WsMessage::UserTwapHistory)
      }
      "userHistoricalOrders" => {
        WsUserHistoricalOrders::deserialize(deserializer).map(WsMessage::UserHistoricalOrders)
      }
      _ => unreachable!("called only for known non-pong channels"),
    }
  }

  impl<I: Serialize, A: Serialize> Serialize for WsMessage<I, A> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Pong => {
          let mut s = serializer.serialize_struct("WsMessage", 1)?;
          s.serialize_field("channel", "pong")?;
          return s.end();
        }
        Self::Other(unknown) => {
          let mut s = serializer.serialize_struct("WsMessage", 1)?;
          s.serialize_field("channel", unknown.name())?;
          return s.end();
        }
        _ => {}
      }
      let mut s = serializer.serialize_struct("WsMessage", 2)?;
      s.serialize_field("channel", self.channel())?;
      match self {
        Self::SubscriptionResponse(v) => s.serialize_field("data", v)?,
        Self::Pong | Self::Other(_) => unreachable!(),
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
          let mut channel: Option<Utf8Bytes> = None;
          let mut message: Option<WsMessage<I, A>> = None;
          let mut buffered_data: Option<BufferedValue> = None;
          #[cfg(not(feature = "strict-serde"))]
          let mut extra_entries: Vec<(BufferedValue, BufferedValue)> = Vec::new();

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            match key.as_str() {
              "channel" => {
                if channel.is_some() {
                  return Err(M::Error::duplicate_field("channel"));
                }
                let ch: Utf8Bytes = map.next_value()?;
                if ch.as_str() == "pong" {
                  message = Some(WsMessage::Pong);
                } else {
                  #[cfg(feature = "strict-serde")]
                  if !KNOWN_CHANNELS.contains(&ch.as_str()) {
                    return Err(M::Error::custom(format_args!(
                      "unknown Hyperliquid WebSocket channel `{ch}`"
                    )));
                  }
                }
                channel = Some(ch);
              }
              "data" => {
                if let Some(ref ch) = channel {
                  if ch.as_str() == "pong" {
                    let _: Option<IgnoredAny> = map.next_value()?;
                    continue;
                  }
                  if message.is_some() || buffered_data.is_some() {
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
                    _ => {
                      buffered_data = Some(map.next_value()?);
                      continue;
                    }
                  };
                  message = Some(parsed);
                } else {
                  if buffered_data.is_some() {
                    return Err(M::Error::duplicate_field("data"));
                  }
                  buffered_data = Some(map.next_value()?);
                }
              }
              unknown => {
                #[cfg(feature = "strict-serde")]
                return Err(M::Error::unknown_field(unknown, &["channel", "data"]));
                #[cfg(not(feature = "strict-serde"))]
                match channel.as_deref() {
                  Some(ch) if KNOWN_CHANNELS.contains(&ch) => {
                    let _: IgnoredAny = map.next_value()?;
                  }
                  _ => {
                    let val: BufferedValue = map.next_value()?;
                    extra_entries.push((BufferedValue::Str(unknown.to_owned()), val));
                  }
                }
              }
            }
          }

          match channel {
            None => Err(M::Error::missing_field("channel")),
            Some(ch) if ch.as_str() == "pong" => Ok(WsMessage::Pong),
            Some(ch) if KNOWN_CHANNELS.contains(&ch.as_str()) => {
              if let Some(msg) = message {
                return Ok(msg);
              }
              let buf = buffered_data.ok_or_else(|| M::Error::missing_field("data"))?;
              decode_known_channel_data(ch.as_str(), BufferedDeserializer::<M::Error>::new(buf))
            }
            Some(ch) => {
              #[cfg(feature = "strict-serde")]
              return Err(M::Error::custom(format_args!(
                "unknown Hyperliquid WebSocket channel `{ch}`"
              )));
              #[cfg(not(feature = "strict-serde"))]
              {
                let mut entries = Vec::with_capacity(2 + extra_entries.len());
                entries.push((
                  BufferedValue::Str(String::from("channel")),
                  BufferedValue::Str(ch.as_str().to_owned()),
                ));
                if let Some(buf) = buffered_data {
                  entries.push((BufferedValue::Str(String::from("data")), buf));
                }
                entries.extend(extra_entries);
                Ok(WsMessage::Other(unknown_from_map_entries(ch, entries)))
              }
            }
          }
        }
      }

      deserializer.deserialize_map(WsMessageVisitor(PhantomData))
    }
  }
};
