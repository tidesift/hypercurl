use super::*;

#[test]
fn encoded_body_static_and_owned_helpers() {
  let static_body = EncodedBody::from_static_str(r#"{"type":"meta"}"#);
  assert!(static_body.is_static());
  assert_eq!(static_body.len(), 15);
  assert!(!static_body.is_empty());
  assert_eq!(static_body.as_str().unwrap(), r#"{"type":"meta"}"#);
  assert!(matches!(static_body.clone().into_cow(), Cow::Borrowed(_)));
  assert_eq!(static_body.into_vec(), br#"{"type":"meta"}"#);

  let owned = EncodedBody::from_string(r#"{"type":"isVip"}"#.to_owned());
  assert!(!owned.is_static());
  assert!(owned.is_owned());
  assert_eq!(owned.unwrap_owned_ref(), br#"{"type":"isVip"}"#);
  assert_eq!(owned.as_str().unwrap(), r#"{"type":"isVip"}"#);
  assert!(matches!(owned.clone().into_cow(), Cow::Owned(_)));

  let from_utf8 = EncodedBody::from(packvec::format_utf8bytes!(r#"{{"type":"{}"}}"#, "meta"));
  assert_eq!(from_utf8.as_str().unwrap(), r#"{"type":"meta"}"#);
}

#[test]
fn request_and_response_data_ref_cast() {
  let value = 42u32;
  assert_eq!(RequestData::ref_cast(&value).as_inner(), &42);
  assert_eq!(ResponseData::ref_cast(&value).as_inner(), &42);

  let mut wrapped = ResponseData::new(10u32);
  *wrapped.as_inner_mut() = 20;
  assert_eq!(wrapped.into_inner(), 20);
}
