pub use req::{Json, RawJson, Request, RequestData};
pub use resp::{Response, ResponseData};

mod req;
mod resp;

#[cfg(feature = "reqwest")]
#[cfg_attr(docsrs, doc(cfg(feature = "reqwest")))]
pub use async_client::{AsyncClient, IntoReqwestBody};

#[cfg(feature = "reqwest")]
mod async_client;

/// The official information endpoint URL.
pub const OFFICIAL_INFORMATION_ENDPOINT: &str = "https://api.hyperliquid.xyz/info";

/// The official information endpoint URL.
pub const OFFICIAL_INFORMATION_TESTNET_ENDPOINT: &str = "https://api.hyperliquid-testnet.xyz/info";

pub use crate::info::{
  ALL_MIDS_REQUEST_BODY, ALL_PERP_METAS_REQUEST_BODY, META_AND_ASSET_CTXS_REQUEST_BODY,
  META_REQUEST_BODY, OUTCOME_META_REQUEST_BODY, OUTCOME_TEMPLATES_REQUEST_BODY,
  PERP_CATEGORIES_REQUEST_BODY, PERP_CONCISE_ANNOTATIONS_REQUEST_BODY, PERP_DEXS_REQUEST_BODY,
  PERPS_AT_OPEN_INTEREST_CAP_REQUEST_BODY, PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
  PREDICTED_FUNDINGS_REQUEST_BODY, SPOT_META_AND_ASSET_CTXS_REQUEST_BODY, SPOT_META_REQUEST_BODY,
  SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY,
};

#[cfg(any(feature = "reqwest", feature = "ureq"))]
mod sealed {
  pub trait Endpoint {}
}

/// The information endpoint
pub struct Info(());

/// The exchange endpoint
pub struct Exchange(());

#[cfg(any(feature = "reqwest", feature = "ureq"))]
impl sealed::Endpoint for Info {}
#[cfg(any(feature = "reqwest", feature = "ureq"))]
impl sealed::Endpoint for Exchange {}
#[cfg(any(feature = "reqwest", feature = "ureq"))]
impl sealed::Endpoint for () {}
