//! Sans-I/O JSON wire encoders and decoders for Hyperliquid Core's WebSocket API.

#[cfg(not(feature = "strict-serde"))]
use hypercurl_types::Bytes;
use hypercurl_types::{
  UnknownMessage,
  ws::{
    PING_REQUEST_BODY, Subscription, WsMessage, WsPostInfoPayload, WsPostResponse,
    WsPostResponseBody, WsRequest,
  },
};
use packvec::Utf8Bytes;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::value::RawValue;
use vitrina::View;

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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[error("unexpected WebSocket post response kind: expected `{expected}`, got `{actual}`")]
pub struct UnexpectedPostResponseKind {
  /// The expected post response kind (`"info"` or `"action"`).
  expected: &'static str,
  /// The actual post response kind received from the server.
  actual: &'static str,
}

/// Error returned while decoding a correlated WebSocket `"channel": "post"` response into an
/// [`HttpOperation::Output`].
#[derive(Debug, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsPostDecodeError {
  /// The server returned a `"type": "error"` post response payload.
  #[error("WebSocket post server error: {0}")]
  ServerError(Utf8Bytes),

  /// The response kind (`info` vs `action`) did not match the target [`HttpOperation::ENDPOINT`].
  #[error(transparent)]
  UnexpectedResponseKind(#[from] UnexpectedPostResponseKind),

  /// The server returned an unrecognized WebSocket `post` response `"type"`.
  #[error("unknown WebSocket post response type `{}`", .0.name())]
  UnknownResponse(UnknownMessage),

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
    channel: Utf8Bytes,
    #[serde(borrow, default)]
    data: Option<&'a RawValue>,
  }

  #[derive(Deserialize)]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  struct RawPostEnvelope<'a> {
    id: u64,
    #[serde(borrow)]
    response: &'a RawValue,
  }

  #[derive(Deserialize)]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  struct RawPostBody<'a> {
    #[serde(rename = "type")]
    kind: Utf8Bytes,
    #[serde(borrow, default)]
    payload: Option<&'a RawValue>,
  }

  let env: RawEnvelope<'_> = serde_json::from_slice(bytes)?;
  if env.channel.as_str() == "pong" {
    return Ok(WsMessage::Pong);
  }

  fn require_data(data: Option<&RawValue>) -> Result<&[u8], DecodeError> {
    data
      .map(|raw| raw.get().as_bytes())
      .ok_or(DecodeError::UnexpectedResponse(
        "missing `data` field in WebSocket message",
      ))
  }

  let msg = match env.channel.as_str() {
    "subscriptionResponse" => {
      WsMessage::SubscriptionResponse(C::from_slice(require_data(env.data)?)?)
    }
    "post" => {
      let post: RawPostEnvelope<'_> = serde_json::from_slice(require_data(env.data)?)?;
      let post_body: RawPostBody<'_> = serde_json::from_str(post.response.get())?;
      let body = match post_body.kind.as_str() {
        "info" => {
          let payload = post_body.payload.ok_or(DecodeError::UnexpectedResponse(
            "missing `payload` field in WebSocket `post` response",
          ))?;
          let info: WsPostInfoPayload<Box<RawValue>> = serde_json::from_str(payload.get())?;
          WsPostResponseBody::Info(info)
        }
        "action" => {
          let payload = post_body.payload.ok_or(DecodeError::UnexpectedResponse(
            "missing `payload` field in WebSocket `post` response",
          ))?;
          WsPostResponseBody::Action(payload.to_owned())
        }
        "error" => {
          let payload = post_body.payload.ok_or(DecodeError::UnexpectedResponse(
            "missing `payload` field in WebSocket `post` response",
          ))?;
          let err: Utf8Bytes = serde_json::from_str(payload.get())?;
          WsPostResponseBody::Error(err)
        }
        _ => {
          #[cfg(feature = "strict-serde")]
          return Err(DecodeError::UnexpectedResponse(
            "unknown `post` response type (expected `info`, `action`, or `error`)",
          ));
          #[cfg(not(feature = "strict-serde"))]
          WsPostResponseBody::Other(UnknownMessage::new(
            post_body.kind,
            Bytes::copy_from_slice(post.response.get().as_bytes()),
          ))
        }
      };
      WsMessage::Post(WsPostResponse::new(post.id, body))
    }
    "error" => WsMessage::Error(C::from_slice(require_data(env.data)?)?),
    "allMids" => WsMessage::AllMids(C::from_slice(require_data(env.data)?)?),
    "bbo" => WsMessage::Bbo(C::from_slice(require_data(env.data)?)?),
    "l2Book" => WsMessage::L2Book(C::from_slice(require_data(env.data)?)?),
    "l2" => WsMessage::L2(C::from_slice(require_data(env.data)?)?),
    "trades" => WsMessage::Trades(C::from_slice(require_data(env.data)?)?),
    "candle" => WsMessage::Candle(C::from_slice(require_data(env.data)?)?),
    "activeAssetCtx" => WsMessage::ActiveAssetCtx(C::from_slice(require_data(env.data)?)?),
    "activeSpotAssetCtx" => WsMessage::ActiveSpotAssetCtx(C::from_slice(require_data(env.data)?)?),
    "allDexsAssetCtxs" => WsMessage::AllDexsAssetCtxs(C::from_slice(require_data(env.data)?)?),
    "fastAssetCtxs" => WsMessage::FastAssetCtxs(C::from_slice(require_data(env.data)?)?),
    "pac" => WsMessage::Pac(C::from_slice(require_data(env.data)?)?),
    "sac" => WsMessage::Sac(C::from_slice(require_data(env.data)?)?),
    "outcomeMetaUpdates" => WsMessage::OutcomeMetaUpdates(C::from_slice(require_data(env.data)?)?),
    "notification" => WsMessage::Notification(C::from_slice(require_data(env.data)?)?),
    "webData3" => WsMessage::WebData3(C::from_slice(require_data(env.data)?)?),
    "clearinghouseState" => WsMessage::ClearinghouseState(C::from_slice(require_data(env.data)?)?),
    "allDexsClearinghouseState" => {
      WsMessage::AllDexsClearinghouseState(C::from_slice(require_data(env.data)?)?)
    }
    "openOrders" => WsMessage::OpenOrders(C::from_slice(require_data(env.data)?)?),
    "spotState" => WsMessage::SpotState(C::from_slice(require_data(env.data)?)?),
    "orderUpdates" => WsMessage::OrderUpdates(C::from_slice(require_data(env.data)?)?),
    "user" => WsMessage::User(C::from_slice(require_data(env.data)?)?),
    "userFills" => WsMessage::UserFills(C::from_slice(require_data(env.data)?)?),
    "userFundings" => WsMessage::UserFundings(C::from_slice(require_data(env.data)?)?),
    "userNonFundingLedgerUpdates" => {
      WsMessage::UserNonFundingLedgerUpdates(C::from_slice(require_data(env.data)?)?)
    }
    "activeAssetData" => WsMessage::ActiveAssetData(C::from_slice(require_data(env.data)?)?),
    "twapStates" => WsMessage::TwapStates(C::from_slice(require_data(env.data)?)?),
    "userTwapSliceFills" => WsMessage::UserTwapSliceFills(C::from_slice(require_data(env.data)?)?),
    "userTwapHistory" => WsMessage::UserTwapHistory(C::from_slice(require_data(env.data)?)?),
    "userHistoricalOrders" => {
      WsMessage::UserHistoricalOrders(C::from_slice(require_data(env.data)?)?)
    }
    _ => {
      #[cfg(feature = "strict-serde")]
      return Err(DecodeError::UnexpectedResponse(
        "unknown Hyperliquid WebSocket channel",
      ));
      #[cfg(not(feature = "strict-serde"))]
      WsMessage::Other(UnknownMessage::new(
        env.channel,
        Bytes::copy_from_slice(bytes),
      ))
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
    WsPostResponseBody::Other(unknown) => Err(WsPostDecodeError::UnknownResponse(unknown.clone())),
    _ => Err(WsPostDecodeError::Decode(DecodeError::UnexpectedResponse(
      "unsupported WebSocket post response variant",
    ))),
  }
}
