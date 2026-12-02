#![cfg(feature = "serde")]

use serde::Deserialize;
use serde_json::Value;

use hypercurl::{
  exchange::{ExchangeAction, ExchangeResponse, ExchangeResponseData, UnsignedExchangeRequest},
  http::{SerdeJson, decode_exchange_response, decode_json_with, encode_json_with},
};

#[derive(Debug, Deserialize)]
struct FixtureFile {
  cases: Vec<FixtureCase>,
}

#[derive(Debug, Deserialize)]
struct FixtureCase {
  metadata: FixtureMetadata,
  request: Value,
}

#[derive(Debug, Deserialize)]
struct FixtureMetadata {
  id: String,
  action: String,
}

fn load_exchange_fixtures() -> FixtureFile {
  let raw = include_str!("../../tests/fixtures/mainnet/exchange_requests.json");
  serde_json::from_str(raw).expect("failed to parse exchange_requests.json")
}

/// Normalizes numeric string differences (e.g. `"1.0"` vs `"1"`) and address casing when
/// checking round-trip parity against raw Postman-derived fixture JSON.
fn values_equivalent(expected: &Value, actual: &Value) -> bool {
  match (expected, actual) {
    (Value::Null, Value::Null) => true,
    (Value::Bool(a), Value::Bool(b)) => a == b,
    (Value::Number(a), Value::Number(b)) => a == b,
    (Value::String(a), Value::String(b)) => {
      if a == b || a.eq_ignore_ascii_case(b) {
        return true;
      }
      if let (Ok(da), Ok(db)) = (
        a.parse::<hypercurl::Decimal>(),
        b.parse::<hypercurl::Decimal>(),
      ) {
        return da == db;
      }
      false
    }
    (Value::Array(a), Value::Array(b)) => {
      a.len() == b.len() && a.iter().zip(b).all(|(x, y)| values_equivalent(x, y))
    }
    (Value::Object(a), Value::Object(b)) => {
      if a.len() != b.len() {
        return false;
      }
      a.iter()
        .all(|(k, v)| b.get(k).is_some_and(|bv| values_equivalent(v, bv)))
    }
    _ => false,
  }
}

#[test]
fn all_129_mainnet_exchange_fixtures_round_trip() {
  let file = load_exchange_fixtures();
  assert!(
    file.cases.len() >= 129,
    "expected at least 129 exchange fixture cases, got {}",
    file.cases.len()
  );

  for case in &file.cases {
    let raw_bytes = serde_json::to_vec(&case.request).unwrap();
    let parsed: UnsignedExchangeRequest<ExchangeAction> =
      decode_json_with::<_, SerdeJson>(&raw_bytes).unwrap_or_else(|err| {
        panic!(
          "case `{}` (action `{}`) failed to deserialize: {err}\njson: {}",
          case.metadata.id, case.metadata.action, case.request
        )
      });

    assert_eq!(
      parsed.action().action_type(),
      case.metadata.action,
      "case `{}` action_type() mismatch",
      case.metadata.id
    );

    let reencoded_bytes = encode_json_with::<_, SerdeJson>(&parsed).unwrap();
    let reencoded_val: Value = serde_json::from_slice(&reencoded_bytes).unwrap();
    assert!(
      values_equivalent(&case.request, &reencoded_val),
      "case `{}` round-trip mismatch:\nexpected: {}\nactual:   {}",
      case.metadata.id,
      case.request,
      reencoded_val
    );

    // Ensure re-parsing our serialized output yields an identical typed value.
    let reparsed: UnsignedExchangeRequest<ExchangeAction> =
      decode_json_with::<_, SerdeJson>(&reencoded_bytes).unwrap();
    assert_eq!(
      reparsed, parsed,
      "case `{}` re-parse equality failed",
      case.metadata.id
    );
  }
}

#[cfg(all(feature = "sonic-rs", not(miri)))]
#[test]
fn all_129_mainnet_exchange_fixtures_match_between_serde_and_sonic() {
  use hypercurl::http::SonicJson;

  let file = load_exchange_fixtures();
  for case in &file.cases {
    let raw_bytes = serde_json::to_vec(&case.request).unwrap();
    let from_serde: UnsignedExchangeRequest<ExchangeAction> =
      decode_json_with::<_, SerdeJson>(&raw_bytes).unwrap();
    let from_sonic: UnsignedExchangeRequest<ExchangeAction> =
      decode_json_with::<_, SonicJson>(&raw_bytes)
        .unwrap_or_else(|err| panic!("case `{}` failed sonic-rs decode: {err}", case.metadata.id));
    assert_eq!(
      from_sonic, from_serde,
      "case `{}` sonic vs serde decode mismatch",
      case.metadata.id
    );

    let sonic_encoded = encode_json_with::<_, SonicJson>(&from_sonic).unwrap();
    let sonic_roundtrip: UnsignedExchangeRequest<ExchangeAction> =
      decode_json_with::<_, SerdeJson>(&sonic_encoded).unwrap();
    assert_eq!(
      sonic_roundtrip, from_serde,
      "case `{}` sonic encode -> serde decode mismatch",
      case.metadata.id
    );
  }
}

#[cfg(feature = "signing")]
#[test]
fn all_129_mainnet_exchange_fixtures_sign_and_recover() {
  use hypercurl::{
    http::Network,
    signing::{LocalSigner, SignableAction, Signer, recover_address},
  };

  let signer =
    LocalSigner::from_hex_str("0x0123456789012345678901234567890123456789012345678901234567890123")
      .unwrap();

  let file = load_exchange_fixtures();
  let mut miri_checked_l1 = false;
  let mut miri_checked_user_signed = false;
  for case in &file.cases {
    let raw_bytes = serde_json::to_vec(&case.request).unwrap();
    let unsigned: UnsignedExchangeRequest<ExchangeAction> =
      decode_json_with::<_, SerdeJson>(&raw_bytes).unwrap();

    let digest = unsigned
      .action()
      .signing_hash(
        Network::Mainnet,
        unsigned.nonce(),
        unsigned.vault_address(),
        unsigned.expires_after(),
      )
      .unwrap_or_else(|err| panic!("case `{}` signing_hash failed: {err}", case.metadata.id));

    let run_ecdsa = if cfg!(miri) {
      if unsigned.action().is_user_signed() {
        let should = !miri_checked_user_signed;
        miri_checked_user_signed = true;
        should
      } else {
        let should = !miri_checked_l1;
        miri_checked_l1 = true;
        should
      }
    } else {
      true
    };

    if run_ecdsa {
      let signed = signer
        .sign_action(
          unsigned.action().clone(),
          Network::Mainnet,
          unsigned.nonce(),
          unsigned.vault_address(),
          unsigned.expires_after(),
        )
        .unwrap_or_else(|err| panic!("case `{}` sign_action failed: {err}", case.metadata.id));

      let recovered = recover_address(digest, signed.signature())
        .unwrap_or_else(|err| panic!("case `{}` recover_address failed: {err}", case.metadata.id));
      assert_eq!(
        recovered,
        signer.address(),
        "case `{}` recovered address mismatch",
        case.metadata.id
      );
    }
  }
}

#[test]
fn exchange_response_variants_decode_and_round_trip() {
  let samples: &[(&str, &[u8])] = &[
    ("default", br#"{"status":"ok","response":{"type":"default"}}"#),
    (
      "order",
      br#"{"status":"ok","response":{"type":"order","data":{"statuses":[{"resting":{"oid":123,"cloid":"0x00000000000000000000000000000001"}},{"filled":{"totalSz":"1.5","avgPx":"95000.5","oid":124}},{"error":"Order could not immediately match against any resting orders."},"waitingForFill","waitingForTrigger"]}}}"#,
    ),
    (
      "cancel",
      br#"{"status":"ok","response":{"type":"cancel","data":{"statuses":["success",{"error":"Order was never placed, already canceled, or filled."}]}}}"#,
    ),
    (
      "twapOrder",
      br#"{"status":"ok","response":{"type":"twapOrder","data":{"status":{"running":{"twapId":777}}}}}"#,
    ),
    (
      "twapCancel",
      br#"{"status":"ok","response":{"type":"twapCancel","data":{"status":"success"}}}"#,
    ),
    (
      "createSubAccount",
      br#"{"status":"ok","response":{"type":"createSubAccount","data":"0x1111111111111111111111111111111111111111"}}"#,
    ),
    (
      "createVault",
      br#"{"status":"ok","response":{"type":"createVault","data":"0x2222222222222222222222222222222222222222"}}"#,
    ),
    (
      "err",
      br#"{"status":"err","response":"User or API Wallet 0x0000000000000000000000000000000000000000 does not exist."}"#,
    ),
  ];

  for (label, raw) in samples {
    let decoded: ExchangeResponse<ExchangeResponseData> =
      decode_exchange_response(200, raw).unwrap_or_else(|e| panic!("{label} decode failed: {e}"));
    let encoded = encode_json_with::<_, SerdeJson>(&decoded).unwrap();
    let reparsed: ExchangeResponse<ExchangeResponseData> =
      decode_exchange_response(200, &encoded).unwrap();
    assert_eq!(reparsed, decoded, "{label} round-trip mismatch");
  }
}
