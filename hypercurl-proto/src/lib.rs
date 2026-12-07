#![doc = include_str!("../README.md")]
#![cfg_attr(docsrs, feature(doc_cfg))]
#![cfg_attr(docsrs, allow(unused_attributes))]
#![deny(missing_docs)]

/// The version of this crate, as `Cargo.toml` declares it.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Pure Hyperliquid Core API data models.
pub use hypercurl_types as types;

/// Configurable and resolved endpoint URLs for official and private HyperCore nodes.
pub mod endpoints;
/// Protocol encoding and response decoding errors.
pub mod error;
/// Transport-blind HTTP operations, bodies, and wire codecs.
pub mod http;
/// Hyperliquid network environments, hosts, paths, and endpoint URLs.
pub mod network;
/// Deterministic millisecond nonce generator for `/exchange` actions.
pub mod nonce;
/// Deterministic weight-based REST rate-limit budget tracker.
pub mod rate_limit;
/// Deterministic MsgPack + EIP-712 signing engine for Hyperliquid `/exchange` actions.
#[cfg(feature = "signing")]
#[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
pub mod signing;
pub mod ws;

pub use endpoints::{
  EndpointConfigError, EndpointOptions, EndpointUrlField, Endpoints, InvalidEndpointScheme,
  InvalidEndpointUrl, Url, UrlParseError,
};

#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use error::JsonError;
pub use error::{DecodeError, EncodeError, HttpStatusError};
#[cfg(feature = "sonic-rs")]
#[cfg_attr(docsrs, doc(cfg(feature = "sonic-rs")))]
pub use http::SonicJson;
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use http::{DefaultJsonCodec, JsonCodec, SerdeJson};
pub use http::{EncodedBody, EncodedRequest, HttpOperation};
pub use network::{
  EXCHANGE_PATH, EXPLORER_PATH, EndpointKind, INFO_PATH, MAINNET_HOST, MAINNET_RPC_HOST, Network,
  OFFICIAL_MAINNET_EXCHANGE_URL, OFFICIAL_MAINNET_EXPLORER_URL, OFFICIAL_MAINNET_INFO_URL,
  OFFICIAL_MAINNET_WS_URL, OFFICIAL_TESTNET_EXCHANGE_URL, OFFICIAL_TESTNET_EXPLORER_URL,
  OFFICIAL_TESTNET_INFO_URL, OFFICIAL_TESTNET_WS_URL, TESTNET_HOST, TESTNET_RPC_HOST, WS_PATH,
};
pub use nonce::NonceGenerator;
pub use rate_limit::{DEFAULT_WEIGHT_LIMIT, DEFAULT_WINDOW_MS, RateLimitBudget, RateLimitConfig};
#[cfg(feature = "signing")]
#[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
pub use signing::{LocalSigner, SignableAction, Signer, SigningError, UserSignedAction};

#[cfg(test)]
mod tests;
