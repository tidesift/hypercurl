use super::*;

#[test]
fn http_status_error_helpers_and_display() {
  let err = DecodeError::http_status(429, b"rate limit exceeded".to_vec());
  assert!(err.is_http_status());
  assert_eq!(err.unwrap_http_status_ref().status(), 429);
  assert_eq!(err.status(), Some(429));
  assert_eq!(err.body(), Some(&b"rate limit exceeded"[..]));
  assert_eq!(err.body_text(), Some("rate limit exceeded"));
  assert_eq!(
    err.to_string(),
    "unexpected HTTP status 429: rate limit exceeded"
  );
  let inner = err.try_unwrap_http_status().unwrap();
  assert_eq!(inner.into_body(), b"rate limit exceeded");

  let empty = DecodeError::from(HttpStatusError::new(502, Vec::new()));
  assert_eq!(empty.to_string(), "unexpected HTTP status 502");

  let binary = DecodeError::http_status(500, vec![0xff, 0xfe]);
  assert_eq!(binary.body_text(), None);
  assert_eq!(
    binary.to_string(),
    "unexpected HTTP status 500 (2 non-UTF-8 bytes)"
  );

  let long_utf8 = format!("{}é", "a".repeat(255));
  let truncated = DecodeError::http_status(503, long_utf8.into_bytes());
  assert_eq!(
    truncated.to_string(),
    format!("unexpected HTTP status 503: {}...", "a".repeat(255))
  );
}
