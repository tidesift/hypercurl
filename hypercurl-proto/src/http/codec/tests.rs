use alloy_primitives::Address;
use hypercurl_types::info::{InfoRequest, UserRole};

use super::*;

#[test]
fn serde_json_codec_encodes_and_decodes_round_trip() {
  let req = InfoRequest::UserRole(Address::ZERO);
  let bytes = encode_json_with::<_, SerdeJson>(&req).unwrap();
  assert_eq!(
    bytes,
    br#"{"type":"userRole","user":"0x0000000000000000000000000000000000000000"}"#
  );

  let decoded: UserRole = decode_json_with::<_, SerdeJson>(br#"{"role":"user"}"#).unwrap();
  assert_eq!(decoded, UserRole::User);

  let err = decode_json_with::<UserRole, SerdeJson>(b"{not-json").unwrap_err();
  assert!(err.is_json());
  assert!(err.unwrap_json_ref().is_serde());
}

#[cfg(all(feature = "sonic-rs", not(miri)))]
#[test]
fn sonic_json_codec_matches_serde_json_round_trip() {
  let req = InfoRequest::UserRole(Address::ZERO);
  let sonic_bytes = encode_json_with::<_, SonicJson>(&req).unwrap();
  let serde_bytes = encode_json_with::<_, SerdeJson>(&req).unwrap();
  assert_eq!(sonic_bytes, serde_bytes);

  let decoded: UserRole = decode_json_with::<_, SonicJson>(br#"{"role":"user"}"#).unwrap();
  assert_eq!(decoded, UserRole::User);

  let err = decode_json_with::<UserRole, SonicJson>(b"{not-json").unwrap_err();
  assert!(err.is_json());
  assert!(err.unwrap_json_ref().is_sonic());
}
