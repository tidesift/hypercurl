//! Transport-blind Sans-I/O WebSocket application protocol layer for Hyperliquid Core
//! (`wss://api.hyperliquid.xyz/ws`).
//!
//! This module contains zero socket I/O, zero async runtime dependencies, and zero system-clock
//! calls. It provides:
//! - [`limits`] — Hyperliquid's documented per-IP WebSocket rate limits and heartbeat defaults;
//! - [`L2BookState`] — atomic incremental order book state applier for the `"l2"` channel;
//! - wire JSON encoders/decoders bridging [`WsRequest`](hypercurl_types::ws::WsRequest),
//!   [`WsMessage`](hypercurl_types::ws::WsMessage), and [`HttpOperation`](crate::HttpOperation)
//!   (`feature = "serde"`);
//! - `WsSession` — deterministic Sans-I/O subscription, heartbeat, outbound pacing, and `post`
//!   RPC correlation state machine (`feature = "serde"`); and
//! - bounded base64 + raw-DEFLATE (RFC 1951) decoders for `fastAssetCtxs`, `l2`, `pac`, and `sac`
//!   (`feature = "deflate"`).

mod book;
#[cfg(feature = "serde")]
mod codec;
#[cfg(feature = "deflate")]
mod compress;
pub mod limits;
#[cfg(feature = "serde")]
mod session;

pub use book::{
  BookSide, L2BookError, L2BookLevel, L2BookState, L2CoinMismatch, L2IndexOutOfBounds,
};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use codec::{
  UnexpectedPostResponseKind, WsPostDecodeError, WsRawMessage, WsRawPostResponse,
  decode_post_operation, decode_raw_ws_message, decode_raw_ws_message_bytes,
  decode_raw_ws_message_bytes_with, decode_ws_message, decode_ws_message_with, encode_ping,
  encode_post_action, encode_post_action_raw, encode_post_action_with, encode_post_info,
  encode_post_info_raw, encode_post_info_with, encode_post_operation, encode_subscribe,
  encode_subscribe_with, encode_unsubscribe, encode_unsubscribe_with, encode_ws_request,
  encode_ws_request_with,
};
#[cfg(feature = "deflate")]
#[cfg_attr(docsrs, doc(cfg(feature = "deflate")))]
pub use compress::{
  Base64Error, DecodedWsL2, WsDecompressError, decode_fast_asset_ctxs, decode_fast_asset_ctxs_with,
  decode_l2, decode_l2_diff, decode_l2_diff_with, decode_l2_with, decode_pac, decode_pac_with,
  decode_sac, decode_sac_with, decompress_raw_deflate_base64,
  decompress_raw_deflate_base64_with_limit,
};
pub use limits::{
  DEFAULT_MAX_DECOMPRESSED_BYTES, DEFAULT_PING_INTERVAL_MS, DEFAULT_PONG_TIMEOUT_MS,
  DEFAULT_POST_TIMEOUT_MS, MAX_CONNECTIONS_PER_IP, MAX_INFLIGHT_POSTS_PER_IP,
  MAX_NEW_CONNECTIONS_PER_MINUTE, MAX_OUTBOUND_MESSAGES_PER_MINUTE, MAX_SUBSCRIPTIONS_PER_IP,
  MAX_UNIQUE_USERS_PER_IP, OUTBOUND_RATE_WINDOW_MS, SERVER_IDLE_TIMEOUT_MS,
};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use session::{
  PostFailure, SubscriptionState, WsEvent, WsOutboundKind, WsOutboundMessage, WsPostFailure,
  WsSession, WsSessionConfig, WsSessionError, WsUnreadable,
};

#[cfg(test)]
mod tests;
