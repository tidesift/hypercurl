//! Sans-I/O JSON wire encoders and decoders for Hyperliquid Core's WebSocket API.

use derive_more::{IsVariant, TryUnwrap, Unwrap};
use hypercurl_types::ws::{
  PING_REQUEST_BODY, Subscription, WsMessage, WsPostInfoPayload, WsPostResponse,
  WsPostResponseBody, WsRequest,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::value::RawValue;
use smol_str::SmolStr;

use crate::{
  error::{DecodeError, EncodeError},
  http::{DefaultJsonCodec, HttpOperation, JsonCodec},
  network::EndpointKind,
};

/// Server-to-client [`WsMessage`] carrying raw unparsed JSON slices for `post` payloads so
/// callers can decode them directly with any [`HttpOperation::decode_response`].
pub type WsRawMessage = WsMessage<Box<RawValue>, Box<RawValue>>;

/// Response envelope carried inside [`WsMessage::Post`] when decoded as [`WsRawMessage`].
pub type WsRawPostResponse = WsPostResponse<Box<RawValue>, Box<RawValue>>;

/// Mismatch details carried by [`WsPostDecodeError::UnexpectedResponseKind`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("unexpected WebSocket post response kind: expected `{expected}`, got `{actual}`")]
pub struct UnexpectedPostResponseKind {
  expected: &'static str,
  actual: &'static str,
}

impl UnexpectedPostResponseKind {
  /// Creates a new [`UnexpectedPostResponseKind`].
  #[inline(always)]
  pub const fn new(expected: &'static str, actual: &'static str) -> Self {
    Self { expected, actual }
  }

  /// Returns the expected post response kind (`"info"` or `"action"`).
  #[inline(always)]
  pub const fn expected(&self) -> &'static str {
    self.expected
  }

  /// Returns the actual post response kind received from the server.
  #[inline(always)]
  pub const fn actual(&self) -> &'static str {
    self.actual
  }
}

/// Error returned while decoding a correlated WebSocket `"channel": "post"` response into an
/// [`HttpOperation::Output`].
#[derive(Debug, thiserror::Error, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum WsPostDecodeError {
  /// The server returned a `"type": "error"` post response payload.
  #[error("WebSocket post server error: {0}")]
  ServerError(SmolStr),

  /// The response kind (`info` vs `action`) did not match the target [`HttpOperation::ENDPOINT`].
  #[error(transparent)]
  UnexpectedResponseKind(#[from] UnexpectedPostResponseKind),

  /// Decoding the inner response payload via [`HttpOperation::decode_response`] failed.
  #[error(transparent)]
  Decode(#[from] DecodeError),
}

/// Returns the static JSON payload for an application-level WebSocket ping (`{"method":"ping"}`).
#[inline(always)]
pub const fn encode_ping() -> &'static str {
  PING_REQUEST_BODY
}

/// Encodes a [`WsRequest`] into a compact UTF-8 JSON text frame using explicit [`JsonCodec`] `C`.
pub fn encode_ws_request_with<I, A, C>(request: &WsRequest<I, A>) -> Result<String, EncodeError>
where
  I: Serialize,
  A: Serialize,
  C: JsonCodec,
{
  let bytes = C::to_vec(request)?;
  String::from_utf8(bytes)
    .map_err(|_| EncodeError::InvalidInput("JSON codec produced non-UTF-8 output"))
}

/// Encodes a [`WsRequest`] into a compact UTF-8 JSON text frame using [`DefaultJsonCodec`].
#[inline]
pub fn encode_ws_request<I, A>(request: &WsRequest<I, A>) -> Result<String, EncodeError>
where
  I: Serialize,
  A: Serialize,
{
  encode_ws_request_with::<I, A, DefaultJsonCodec>(request)
}

/// Encodes a `"method": "subscribe"` frame using explicit [`JsonCodec`] `C`.
#[inline]
pub fn encode_subscribe_with<C: JsonCodec>(
  subscription: &Subscription,
) -> Result<String, EncodeError> {
  #[derive(Serialize)]
  struct Wire<'a> {
    method: &'static str,
    subscription: &'a Subscription,
  }
  let bytes = C::to_vec(&Wire {
    method: "subscribe",
    subscription,
  })?;
  String::from_utf8(bytes)
    .map_err(|_| EncodeError::InvalidInput("JSON codec produced non-UTF-8 output"))
}

/// Encodes a `"method": "subscribe"` frame using [`DefaultJsonCodec`].
#[inline]
pub fn encode_subscribe(subscription: &Subscription) -> Result<String, EncodeError> {
  encode_subscribe_with::<DefaultJsonCodec>(subscription)
}

/// Encodes a `"method": "unsubscribe"` frame using explicit [`JsonCodec`] `C`.
#[inline]
pub fn encode_unsubscribe_with<C: JsonCodec>(
  subscription: &Subscription,
) -> Result<String, EncodeError> {
  #[derive(Serialize)]
  struct Wire<'a> {
    method: &'static str,
    subscription: &'a Subscription,
  }
  let bytes = C::to_vec(&Wire {
    method: "unsubscribe",
    subscription,
  })?;
  String::from_utf8(bytes)
    .map_err(|_| EncodeError::InvalidInput("JSON codec produced non-UTF-8 output"))
}

/// Encodes a `"method": "unsubscribe"` frame using [`DefaultJsonCodec`].
#[inline]
pub fn encode_unsubscribe(subscription: &Subscription) -> Result<String, EncodeError> {
  encode_unsubscribe_with::<DefaultJsonCodec>(subscription)
}

/// Encodes a `"method": "post"` frame carrying a typed `/info` request payload using [`JsonCodec`] `C`.
#[inline]
pub fn encode_post_info_with<I, C>(id: u64, payload: &I) -> Result<String, EncodeError>
where
  I: Serialize,
  C: JsonCodec,
{
  let request: WsRequest<&I, ()> = WsRequest::post_info(id, payload);
  encode_ws_request_with::<&I, (), C>(&request)
}

/// Encodes a `"method": "post"` frame carrying a typed `/info` request payload using [`DefaultJsonCodec`].
#[inline]
pub fn encode_post_info<I: Serialize>(id: u64, payload: &I) -> Result<String, EncodeError> {
  encode_post_info_with::<I, DefaultJsonCodec>(id, payload)
}

/// Encodes a `"method": "post"` frame carrying a signed `/exchange` action payload using [`JsonCodec`] `C`.
#[inline]
pub fn encode_post_action_with<A, C>(id: u64, payload: &A) -> Result<String, EncodeError>
where
  A: Serialize,
  C: JsonCodec,
{
  let request: WsRequest<(), &A> = WsRequest::post_action(id, payload);
  encode_ws_request_with::<(), &A, C>(&request)
}

/// Encodes a `"method": "post"` frame carrying a signed `/exchange` action payload using [`DefaultJsonCodec`].
#[inline]
pub fn encode_post_action<A: Serialize>(id: u64, payload: &A) -> Result<String, EncodeError> {
  encode_post_action_with::<A, DefaultJsonCodec>(id, payload)
}

/// Encodes a `"method": "post"` frame wrapping a pre-encoded JSON `/info` request body.
///
/// Validates that `payload_json` is valid UTF-8 JSON before embedding it without re-allocating
/// an intermediate JSON DOM.
pub fn encode_post_info_raw(id: u64, payload_json: &[u8]) -> Result<String, EncodeError> {
  let raw_str = core::str::from_utf8(payload_json)
    .map_err(|_| EncodeError::InvalidInput("post info payload must be valid UTF-8 JSON"))?;
  let raw: &RawValue = serde_json::from_str(raw_str)?;
  let request: WsRequest<&RawValue, ()> = WsRequest::post_info(id, raw);
  serde_json::to_string(&request).map_err(EncodeError::from)
}

/// Encodes a `"method": "post"` frame wrapping a pre-encoded JSON `/exchange` action body.
///
/// Validates that `payload_json` is valid UTF-8 JSON before embedding it without re-allocating
/// an intermediate JSON DOM.
pub fn encode_post_action_raw(id: u64, payload_json: &[u8]) -> Result<String, EncodeError> {
  let raw_str = core::str::from_utf8(payload_json)
    .map_err(|_| EncodeError::InvalidInput("post action payload must be valid UTF-8 JSON"))?;
  let raw: &RawValue = serde_json::from_str(raw_str)?;
  let request: WsRequest<(), &RawValue> = WsRequest::post_action(id, raw);
  serde_json::to_string(&request).map_err(EncodeError::from)
}

/// Encodes any `/info` or `/exchange` [`HttpOperation`] as a WebSocket `"method": "post"` frame.
///
/// Returns [`EncodeError::InvalidInput`] if `Op::ENDPOINT` is [`EndpointKind::Explorer`],
/// which Hyperliquid does not expose over WebSocket `post`.
pub fn encode_post_operation<Op: HttpOperation + ?Sized>(
  id: u64,
  op: &Op,
) -> Result<String, EncodeError> {
  let body = op.encode_body()?;
  match Op::ENDPOINT {
    EndpointKind::Info => encode_post_info_raw(id, body.as_bytes()),
    EndpointKind::Exchange => encode_post_action_raw(id, body.as_bytes()),
    EndpointKind::Explorer => Err(EncodeError::InvalidInput(
      "explorer operations are not supported over WebSocket post",
    )),
  }
}

/// Decodes a UTF-8 WebSocket JSON frame into [`WsMessage<I, A>`] using explicit [`JsonCodec`] `C`.
#[inline]
pub fn decode_ws_message_with<I, A, C>(bytes: &[u8]) -> Result<WsMessage<I, A>, DecodeError>
where
  I: DeserializeOwned,
  A: DeserializeOwned,
  C: JsonCodec,
{
  C::from_slice(bytes)
}

/// Decodes a UTF-8 WebSocket JSON frame into [`WsMessage<I, A>`] using [`DefaultJsonCodec`].
#[inline]
pub fn decode_ws_message<I, A>(text: &str) -> Result<WsMessage<I, A>, DecodeError>
where
  I: DeserializeOwned,
  A: DeserializeOwned,
{
  decode_ws_message_with::<I, A, DefaultJsonCodec>(text.as_bytes())
}

/// Decodes raw UTF-8 JSON bytes into [`WsRawMessage`] (preserving raw JSON slices for `post`
/// payloads) using explicit [`JsonCodec`] `C` for streaming data-channel payloads.
///
/// Uses zero-copy borrowed `serde_json::value::RawValue` framing on the outer `{channel, data}`
/// and `post` `{type, payload}` envelopes, so JSON keys may appear in any order while data
/// channels still benefit from `C` (e.g. `SonicJson` when `feature = "sonic-rs"` is enabled).
pub fn decode_raw_ws_message_bytes_with<C: JsonCodec>(
  bytes: &[u8],
) -> Result<WsRawMessage, DecodeError> {
  #[derive(Deserialize)]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  struct RawEnvelope<'a> {
    channel: SmolStr,
    #[serde(borrow, default)]
    data: Option<&'a RawValue>,
  }

  #[derive(Deserialize)]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  struct RawPostEnvelope<'a> {
    id: u64,
    #[serde(borrow)]
    response: RawPostBody<'a>,
  }

  #[derive(Deserialize)]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  struct RawPostBody<'a> {
    #[serde(rename = "type")]
    kind: SmolStr,
    #[serde(borrow)]
    payload: &'a RawValue,
  }

  let env: RawEnvelope<'_> = serde_json::from_slice(bytes)?;
  if env.channel.as_str() == "pong" {
    return Ok(WsMessage::Pong);
  }
  let data = env.data.ok_or(DecodeError::UnexpectedResponse(
    "missing `data` field in WebSocket message",
  ))?;
  let raw_bytes = data.get().as_bytes();

  let msg = match env.channel.as_str() {
    "subscriptionResponse" => WsMessage::SubscriptionResponse(C::from_slice(raw_bytes)?),
    "post" => {
      let post: RawPostEnvelope<'_> = serde_json::from_slice(raw_bytes)?;
      let body = match post.response.kind.as_str() {
        "info" => {
          let info: WsPostInfoPayload<Box<RawValue>> =
            serde_json::from_str(post.response.payload.get())?;
          WsPostResponseBody::Info(info)
        }
        "action" => WsPostResponseBody::Action(post.response.payload.to_owned()),
        "error" => {
          let err: SmolStr = serde_json::from_str(post.response.payload.get())?;
          WsPostResponseBody::Error(err)
        }
        _ => {
          return Err(DecodeError::UnexpectedResponse(
            "unknown `post` response type (expected `info`, `action`, or `error`)",
          ));
        }
      };
      WsMessage::Post(WsPostResponse::new(post.id, body))
    }
    "error" => WsMessage::Error(C::from_slice(raw_bytes)?),
    "allMids" => WsMessage::AllMids(C::from_slice(raw_bytes)?),
    "bbo" => WsMessage::Bbo(C::from_slice(raw_bytes)?),
    "l2Book" => WsMessage::L2Book(C::from_slice(raw_bytes)?),
    "l2" => WsMessage::L2(C::from_slice(raw_bytes)?),
    "trades" => WsMessage::Trades(C::from_slice(raw_bytes)?),
    "candle" => WsMessage::Candle(C::from_slice(raw_bytes)?),
    "activeAssetCtx" => WsMessage::ActiveAssetCtx(C::from_slice(raw_bytes)?),
    "activeSpotAssetCtx" => WsMessage::ActiveSpotAssetCtx(C::from_slice(raw_bytes)?),
    "allDexsAssetCtxs" => WsMessage::AllDexsAssetCtxs(C::from_slice(raw_bytes)?),
    "fastAssetCtxs" => WsMessage::FastAssetCtxs(C::from_slice(raw_bytes)?),
    "pac" => WsMessage::Pac(C::from_slice(raw_bytes)?),
    "sac" => WsMessage::Sac(C::from_slice(raw_bytes)?),
    "outcomeMetaUpdates" => WsMessage::OutcomeMetaUpdates(C::from_slice(raw_bytes)?),
    "notification" => WsMessage::Notification(C::from_slice(raw_bytes)?),
    "webData3" => WsMessage::WebData3(C::from_slice(raw_bytes)?),
    "clearinghouseState" => WsMessage::ClearinghouseState(C::from_slice(raw_bytes)?),
    "allDexsClearinghouseState" => WsMessage::AllDexsClearinghouseState(C::from_slice(raw_bytes)?),
    "openOrders" => WsMessage::OpenOrders(C::from_slice(raw_bytes)?),
    "spotState" => WsMessage::SpotState(C::from_slice(raw_bytes)?),
    "orderUpdates" => WsMessage::OrderUpdates(C::from_slice(raw_bytes)?),
    "user" => WsMessage::User(C::from_slice(raw_bytes)?),
    "userFills" => WsMessage::UserFills(C::from_slice(raw_bytes)?),
    "userFundings" => WsMessage::UserFundings(C::from_slice(raw_bytes)?),
    "userNonFundingLedgerUpdates" => {
      WsMessage::UserNonFundingLedgerUpdates(C::from_slice(raw_bytes)?)
    }
    "activeAssetData" => WsMessage::ActiveAssetData(C::from_slice(raw_bytes)?),
    "twapStates" => WsMessage::TwapStates(C::from_slice(raw_bytes)?),
    "userTwapSliceFills" => WsMessage::UserTwapSliceFills(C::from_slice(raw_bytes)?),
    "userTwapHistory" => WsMessage::UserTwapHistory(C::from_slice(raw_bytes)?),
    "userHistoricalOrders" => WsMessage::UserHistoricalOrders(C::from_slice(raw_bytes)?),
    _ => {
      return Err(DecodeError::UnexpectedResponse(
        "unknown Hyperliquid WebSocket channel",
      ));
    }
  };

  Ok(msg)
}

/// Decodes raw UTF-8 JSON bytes into [`WsRawMessage`] using [`DefaultJsonCodec`].
#[inline]
pub fn decode_raw_ws_message_bytes(bytes: &[u8]) -> Result<WsRawMessage, DecodeError> {
  decode_raw_ws_message_bytes_with::<DefaultJsonCodec>(bytes)
}

/// Decodes a UTF-8 JSON text frame into [`WsRawMessage`].
#[inline]
pub fn decode_raw_ws_message(text: &str) -> Result<WsRawMessage, DecodeError> {
  decode_raw_ws_message_bytes(text.as_bytes())
}

/// Decodes a correlated [`WsRawPostResponse`] into `Op::Output` using
/// [`HttpOperation::decode_response`].
pub fn decode_post_operation<Op: HttpOperation + ?Sized>(
  op: &Op,
  response: &WsRawPostResponse,
) -> Result<Op::Output, WsPostDecodeError> {
  let expected = match Op::ENDPOINT {
    EndpointKind::Info => "info",
    EndpointKind::Exchange => "action",
    EndpointKind::Explorer => {
      return Err(WsPostDecodeError::Decode(DecodeError::UnexpectedResponse(
        "explorer operations are not supported over WebSocket post",
      )));
    }
  };

  match response.response() {
    WsPostResponseBody::Error(msg) => Err(WsPostDecodeError::ServerError(msg.clone())),
    WsPostResponseBody::Info(payload) => {
      if Op::ENDPOINT != EndpointKind::Info {
        return Err(WsPostDecodeError::UnexpectedResponseKind(
          UnexpectedPostResponseKind::new(expected, "info"),
        ));
      }
      op.decode_response(200, payload.data().get().as_bytes())
        .map_err(WsPostDecodeError::Decode)
    }
    WsPostResponseBody::Action(raw) => {
      if Op::ENDPOINT != EndpointKind::Exchange {
        return Err(WsPostDecodeError::UnexpectedResponseKind(
          UnexpectedPostResponseKind::new(expected, "action"),
        ));
      }
      op.decode_response(200, raw.get().as_bytes())
        .map_err(WsPostDecodeError::Decode)
    }
  }
}
