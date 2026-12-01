//! Sans-I/O HTTP operation codecs for Hyperliquid's Core API.

mod body;
pub mod info;
mod operation;

pub use body::{EncodedBody, Json, RawJson, RequestData, ResponseData};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use body::{ResponseDeserialize, ResponseSerialize};
pub use operation::{EncodedRequest, HttpOperation, JSON_CONTENT_TYPE, RawExchangeOp, RawInfoOp};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use operation::{decode_json_response, decode_response_data};
