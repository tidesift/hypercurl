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

/// The body of the spot metadata request.
pub const SPOT_META_REQUEST_BODY: &str = r#"{"type":"spotMeta"}"#;
/// The body of the spot meta and asset contexts request.
pub const SPOT_META_AND_ASSET_CTXS_REQUEST_BODY: &str = r#"{"type":"spotMetaAndAssetCtxs"}"#;
/// The body of the meta request.
pub const META_REQUEST_BODY: &str = r#"{"type":"meta"}"#;
/// The body of the all perpetual metas request.
pub const ALL_PERP_METAS_REQUEST_BODY: &str = r#"{"type":"allPerpMetas"}"#;
/// The body of the meta and asset contexts request.
pub const META_AND_ASSET_CTXS_REQUEST_BODY: &str = r#"{"type":"metaAndAssetCtxs"}"#;
/// The body of the perpetual DEXs request.
pub const PERP_DEXS_REQUEST_BODY: &str = r#"{"type":"perpDexs"}"#;
/// The body of the perpetual categories request.
pub const PERP_CATEGORIES_REQUEST_BODY: &str = r#"{"type":"perpCategories"}"#;
/// The body of the perpetual concise annotations request.
pub const PERP_CONCISE_ANNOTATIONS_REQUEST_BODY: &str = r#"{"type":"perpConciseAnnotations"}"#;
/// The body of the predicted fundings request.
pub const PREDICTED_FUNDINGS_REQUEST_BODY: &str = r#"{"type":"predictedFundings"}"#;
/// The body of the perpetuals at open interest cap request (default DEX).
pub const PERPS_AT_OPEN_INTEREST_CAP_REQUEST_BODY: &str = r#"{"type":"perpsAtOpenInterestCap"}"#;
/// The body of the spot pair deploy auction status request.
pub const SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY: &str =
  r#"{"type":"spotPairDeployAuctionStatus"}"#;
/// The body of the perps pair deploy auction status request.
pub const PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY: &str =
  r#"{"type":"perpDeployAuctionStatus"}"#;

/// The body of the outcome templates request.
pub const OUTCOME_TEMPLATES_REQUEST_BODY: &str = r#"{"type":"outcomeTemplates"}"#;
/// The body of the outcome meta request.
pub const OUTCOME_META_REQUEST_BODY: &str = r#"{"type":"outcomeMeta"}"#;
/// The body of the all mids request (default DEX).
pub const ALL_MIDS_REQUEST_BODY: &str = r#"{"type":"allMids"}"#;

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
