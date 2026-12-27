use crate::{
  Decimal, Utf8Bytes,
  exchange::{AgentSetAbstractionAction, SetReferrerAction},
  explorer::{ActionTag, ExplorerError},
  info::{
    TokenSymbol,
    perps::{GrowthMode, MarginMode},
  },
  utf8_from_string,
};

#[test]
fn utf8_bytes_constructors_views_and_conversions() {
  let empty = Utf8Bytes::new();
  assert!(empty.is_empty());
  assert_eq!(empty.len(), 0);
  assert_eq!(empty.as_str(), "");

  let static_val = Utf8Bytes::from_static("USDC");
  assert_eq!(static_val.as_str(), "USDC");
  assert_eq!(static_val, "USDC");
  let usdc = TokenSymbol::USDC;
  assert_eq!(usdc.as_str(), "USDC");

  let copied = Utf8Bytes::copy_from_str("xyz:AAPL");
  assert_eq!(copied, "xyz:AAPL");
  assert_eq!(
    Utf8Bytes::try_copy_from_str("PURR/USDC").unwrap(),
    "PURR/USDC"
  );

  let short = utf8_from_string(String::from("short"));
  assert_eq!(short, "short");
  let long_raw = "x".repeat(Utf8Bytes::INLINE_CAPACITY + 32);
  let long = utf8_from_string(long_raw.clone());
  assert_eq!(long.as_str(), long_raw.as_str());

  assert_eq!(
    Decimal::try_from(Utf8Bytes::from_static("42.50")).unwrap(),
    "42.50".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    GrowthMode::try_from(Utf8Bytes::from_static("enabled")).unwrap(),
    GrowthMode::Enabled
  );
  assert_eq!(
    MarginMode::try_from(Utf8Bytes::copy_from_str("strictIsolated")).unwrap(),
    MarginMode::StrictIsolated
  );

  let tag = ActionTag::new("order");
  assert_eq!(tag.kind(), &Utf8Bytes::from_static("order"));
  assert_eq!(tag.kind_ref(), "order");

  let err = ExplorerError::new(Utf8Bytes::copy_from_str("block not found"));
  assert_eq!(err.message(), &Utf8Bytes::from_static("block not found"));
  assert_eq!(err.message_ref(), "block not found");

  let set_ref = SetReferrerAction::new("CODE42");
  assert_eq!(set_ref.code(), "CODE42");

  let set_abs = AgentSetAbstractionAction::new("u");
  assert_eq!(set_abs.abstraction(), "u");
}

#[cfg(feature = "serde")]
#[test]
fn utf8_bytes_serde_round_trip() {
  let inline_val = Utf8Bytes::from_static("BTC");
  let inline_json = serde_json::to_string(&inline_val).unwrap();
  assert_eq!(inline_json, r#""BTC""#);
  let inline_decoded: Utf8Bytes = serde_json::from_str(&inline_json).unwrap();
  assert_eq!(inline_decoded, inline_val);

  let long_text = "hyperliquid-".repeat(8);
  let long_val = utf8_from_string(long_text.clone());
  let long_json = serde_json::to_string(&long_val).unwrap();
  let long_decoded: Utf8Bytes = serde_json::from_str(&long_json).unwrap();
  assert_eq!(long_decoded.as_str(), long_text.as_str());
}

#[cfg(feature = "serde")]
#[test]
fn decimal_serde_rejects_inexact_strings_and_preserves_exact_values() {
  for value in [
    "0.12345678901234567890123456789",
    "0.00000000000000000000000000001",
  ] {
    assert!(value.parse::<Decimal>().is_err());
    let json = format!("\"{value}\"");
    assert!(serde_json::from_str::<Decimal>(&json).is_err(), "{value}");
  }

  assert!(serde_json::from_str::<Decimal>("1.25").is_err());
  for value in ["184467440737095.53125", "1.2300"] {
    let json = format!("\"{value}\"");
    let parsed: Decimal = serde_json::from_str(&json).unwrap();
    assert_eq!(parsed.to_string(), value);
    assert_eq!(serde_json::to_string(&parsed).unwrap(), json);
  }
}
