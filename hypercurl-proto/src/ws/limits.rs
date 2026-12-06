//! Official Hyperliquid Core WebSocket protocol limits and heartbeat defaults.

/// Idle duration in milliseconds after which Hyperliquid closes a WebSocket connection
/// that has received no server messages (`60,000` ms / 60 seconds).
pub const SERVER_IDLE_TIMEOUT_MS: u64 = 60_000;

/// Default interval in milliseconds of inbound silence before sending an application-level
/// `{"method":"ping"}` heartbeat (`50,000` ms / 50 seconds).
pub const DEFAULT_PING_INTERVAL_MS: u64 = 50_000;

/// Default duration in milliseconds to wait for a `{"channel":"pong"}` response before
/// signaling `WsEvent::HeartbeatTimeout` (`10,000` ms).
pub const DEFAULT_PONG_TIMEOUT_MS: u64 = 10_000;

/// Default duration in milliseconds before an unanswered WebSocket `post` request times out
/// (`30,000` ms / 30 seconds).
pub const DEFAULT_POST_TIMEOUT_MS: u64 = 30_000;

/// Documented maximum concurrent WebSocket connections per IP address.
pub const MAX_CONNECTIONS_PER_IP: usize = 10;

/// Documented maximum new WebSocket connections per minute per IP address.
pub const MAX_NEW_CONNECTIONS_PER_MINUTE: usize = 30;

/// Documented maximum active WebSocket subscriptions per IP address.
pub const MAX_SUBSCRIPTIONS_PER_IP: usize = 1_000;

/// Documented maximum unique user addresses across user-specific subscriptions per IP address.
pub const MAX_UNIQUE_USERS_PER_IP: usize = 10;

/// Documented maximum client-to-server WebSocket messages per minute across all connections per IP.
pub const MAX_OUTBOUND_MESSAGES_PER_MINUTE: u32 = 2_000;

/// Rolling rate-limit window in milliseconds for outbound WebSocket messages (`60,000` ms).
pub const OUTBOUND_RATE_WINDOW_MS: u64 = 60_000;

/// Documented maximum simultaneous inflight `"method": "post"` requests across all connections per IP.
pub const MAX_INFLIGHT_POSTS_PER_IP: usize = 100;

/// Default safety upper bound in bytes for raw-DEFLATE decompression of compressed feeds
/// (`fastAssetCtxs`, `l2`, `pac`, `sac`) to guard against decompression bombs (`16 MiB`).
pub const DEFAULT_MAX_DECOMPRESSED_BYTES: usize = 16 * 1024 * 1024;
