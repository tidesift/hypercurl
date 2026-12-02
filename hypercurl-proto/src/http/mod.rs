//! Sans-I/O HTTP operation codecs for Hyperliquid's Core API.

mod body;
#[cfg(feature = "serde")]
mod codec;
pub mod exchange;
pub mod explorer;
pub mod info;
mod operation;

pub use body::{EncodedBody, Json, RawJson, RequestData, ResponseData};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use body::{ResponseDeserialize, ResponseSerialize};
#[cfg(feature = "sonic-rs")]
#[cfg_attr(docsrs, doc(cfg(feature = "sonic-rs")))]
pub use codec::SonicJson;
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use codec::{
  DefaultJsonCodec, JsonCodec, SerdeJson, decode_json, decode_json_with, encode_json,
  encode_json_with,
};
pub use operation::{
  EncodedRequest, HttpOperation, JSON_CONTENT_TYPE, RawExchangeOp, RawExplorerOp, RawInfoOp,
};
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub use operation::{
  decode_json_response, decode_json_response_with, decode_response_data, decode_response_data_with,
};
