//! HTTP clients invoke their configured transport once for each request. The transport's
//! own retry and redirect policies still apply, including those of a caller-supplied client
//! or agent. Configure those policies explicitly when submitting exchange actions.

pub use error::{Error, RequestDisposition};
#[cfg(feature = "sonic-rs")]
#[cfg_attr(docsrs, doc(cfg(feature = "sonic-rs")))]
pub use hypercurl_proto::http::SonicJson;
pub use hypercurl_proto::http::exchange::{ExchangeOp, exchange_batch_weight};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use hypercurl_proto::http::exchange::{
  decode_exchange_response, decode_exchange_response_with,
};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use hypercurl_proto::http::{
  DefaultJsonCodec, JsonCodec, SerdeJson, decode_json, decode_json_with, encode_json,
  encode_json_with,
};
pub use hypercurl_proto::http::{EncodedBody, EncodedRequest, HttpOperation};
pub use hypercurl_proto::{
  EndpointConfigError, EndpointKind, EndpointOptions, EndpointUrlField, Endpoints,
  InvalidEndpointScheme, InvalidEndpointUrl, Network, Url, UrlParseError,
};
pub use options::{
  ClientOptions, ClientOptionsError, HttpClientOptions, HttpOptionsError, ResolvedClientOptions,
  ResolvedHttpClientOptions, TimeoutField,
};
pub use req::{Json, RawJson, Request, RequestData};
pub use resp::{Response, ResponseData};
#[cfg(feature = "reqwest")]
#[cfg_attr(docsrs, doc(cfg(feature = "reqwest")))]
pub use tidecurl_transport::ReqwestTransport;
#[cfg(feature = "ureq")]
#[cfg_attr(docsrs, doc(cfg(feature = "ureq")))]
pub use tidecurl_transport::UreqTransport;
pub use tidecurl_transport::{
  AsyncHttpTransport, BoxHttpFuture, FailedResponse, RawHttpRequest, RawHttpResponse,
  SyncHttpTransport,
};

mod error;
mod options;
mod req;
mod resp;

#[cfg(feature = "reqwest")]
#[cfg_attr(docsrs, doc(cfg(feature = "reqwest")))]
pub use async_client::{AsyncClient, AsyncClientError, IntoReqwestBody};

#[cfg(feature = "reqwest")]
mod async_client;

#[cfg(feature = "ureq")]
#[cfg_attr(docsrs, doc(cfg(feature = "ureq")))]
pub use client::{Client, ClientError};

#[cfg(feature = "ureq")]
mod client;

/// The official mainnet information endpoint URL.
pub const OFFICIAL_INFORMATION_ENDPOINT: &str = hypercurl_proto::OFFICIAL_MAINNET_INFO_URL;

/// The official testnet information endpoint URL.
pub const OFFICIAL_INFORMATION_TESTNET_ENDPOINT: &str = hypercurl_proto::OFFICIAL_TESTNET_INFO_URL;

/// The official mainnet exchange endpoint URL.
pub const OFFICIAL_EXCHANGE_ENDPOINT: &str = hypercurl_proto::OFFICIAL_MAINNET_EXCHANGE_URL;

/// The official testnet exchange endpoint URL.
pub const OFFICIAL_EXCHANGE_TESTNET_ENDPOINT: &str = hypercurl_proto::OFFICIAL_TESTNET_EXCHANGE_URL;

/// The official mainnet explorer RPC endpoint URL.
pub const OFFICIAL_EXPLORER_ENDPOINT: &str = hypercurl_proto::OFFICIAL_MAINNET_EXPLORER_URL;

/// The official testnet explorer RPC endpoint URL.
pub const OFFICIAL_EXPLORER_TESTNET_ENDPOINT: &str = hypercurl_proto::OFFICIAL_TESTNET_EXPLORER_URL;

pub use crate::info::{
  ALL_MIDS_REQUEST_BODY, ALL_PERP_METAS_REQUEST_BODY, META_AND_ASSET_CTXS_REQUEST_BODY,
  META_REQUEST_BODY, OUTCOME_META_REQUEST_BODY, OUTCOME_TEMPLATES_REQUEST_BODY,
  PERP_CATEGORIES_REQUEST_BODY, PERP_CONCISE_ANNOTATIONS_REQUEST_BODY, PERP_DEXS_REQUEST_BODY,
  PERPS_AT_OPEN_INTEREST_CAP_REQUEST_BODY, PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
  PREDICTED_FUNDINGS_REQUEST_BODY, SPOT_META_AND_ASSET_CTXS_REQUEST_BODY, SPOT_META_REQUEST_BODY,
  SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
};

#[cfg(any(feature = "reqwest", feature = "ureq"))]
pub(crate) fn http_method_from_http(method: &::http::Method) -> tidecurl_utils::HttpMethod {
  match *method {
    ::http::Method::GET => tidecurl_utils::HttpMethod::Get,
    ::http::Method::POST => tidecurl_utils::HttpMethod::Post,
    ::http::Method::PUT => tidecurl_utils::HttpMethod::Put,
    ::http::Method::DELETE => tidecurl_utils::HttpMethod::Delete,
    ::http::Method::PATCH => tidecurl_utils::HttpMethod::Patch,
    ::http::Method::HEAD => tidecurl_utils::HttpMethod::Head,
    ::http::Method::OPTIONS => tidecurl_utils::HttpMethod::Options,
    _ => tidecurl_utils::HttpMethod::Post,
  }
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
pub(crate) fn mainnet_endpoints() -> std::sync::Arc<Endpoints> {
  static MAINNET: std::sync::LazyLock<std::sync::Arc<Endpoints>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(Endpoints::mainnet()));
  std::sync::Arc::clone(&MAINNET)
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
pub(crate) fn testnet_endpoints() -> std::sync::Arc<Endpoints> {
  static TESTNET: std::sync::LazyLock<std::sync::Arc<Endpoints>> =
    std::sync::LazyLock::new(|| std::sync::Arc::new(Endpoints::testnet()));
  std::sync::Arc::clone(&TESTNET)
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
mod sealed {
  pub trait Endpoint {}
}

/// The information endpoint.
pub struct Info(());

/// The exchange endpoint.
pub struct Exchange(());

/// The explorer RPC endpoint.
pub struct Explorer(());

#[cfg(any(feature = "reqwest", feature = "ureq"))]
impl sealed::Endpoint for Info {}
#[cfg(any(feature = "reqwest", feature = "ureq"))]
impl sealed::Endpoint for Exchange {}
#[cfg(any(feature = "reqwest", feature = "ureq"))]
impl sealed::Endpoint for Explorer {}
#[cfg(any(feature = "reqwest", feature = "ureq"))]
impl sealed::Endpoint for () {}
