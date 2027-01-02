#[cfg(feature = "serde")]
use alloy_primitives::{Address, b256};
use alloy_primitives::{B128, B256};

use super::*;
use crate::Decimal;

#[test]
fn signature_and_chain_id_round_trip_without_serde() {
  let chain = SignatureChainId::ARBITRUM_MAINNET;
  assert_eq!(chain.get(), 42_161);
  assert_eq!(chain.to_string(), "0xa4b1");
  assert_eq!("0xa4b1".parse::<SignatureChainId>().unwrap(), chain);
  assert_eq!(
    "0x66eee".parse::<SignatureChainId>().unwrap().get(),
    421_614
  );
  assert!("12345".parse::<SignatureChainId>().is_err());

  let mut raw = [0u8; 65];
  raw[..32].fill(0x11);
  raw[32..64].fill(0x22);
  raw[64] = 1;
  let sig = Signature::from_bytes(&raw);
  assert_eq!(sig.r(), B256::repeat_byte(0x11));
  assert_eq!(sig.s(), B256::repeat_byte(0x22));
  assert_eq!(sig.v(), 28);
  let encoded = sig.to_bytes();
  assert_eq!(&encoded[..64], &raw[..64]);
  assert_eq!(encoded[64], 28);
}

#[test]
fn order_wire_normalizes_decimal_trailing_zeros() {
  let order = OrderWire::new(
    0,
    true,
    "100.000".parse::<Decimal>().unwrap(),
    "0.0100".parse::<Decimal>().unwrap(),
    false,
    OrderType::limit(Tif::Gtc),
  )
  .with_cloid(B128::repeat_byte(0xab));

  assert_eq!(order.limit_px().to_string(), "100");
  assert_eq!(order.sz().to_string(), "0.01");
  assert_eq!(order.cloid(), Some(B128::repeat_byte(0xab)));

  let action = ExchangeAction::Order(OrderAction::new(vec![order]));
  assert_eq!(action.action_type(), "order");
  assert!(!action.is_user_signed());
  assert_eq!(action.batch_len(), 1);
}

#[cfg(feature = "serde")]
#[test]
fn exchange_response_and_action_wire_round_trip() {
  let ok_order: ExchangeResponse = serde_json::from_str(
    r#"{"status":"ok","response":{"type":"order","data":{"statuses":[{"resting":{"oid":123}},{"filled":{"totalSz":"0.5","avgPx":"95000.5","oid":124,"cloid":"0x11111111111111111111111111111111"}},{"error":"Insufficient margin"},"waitingForFill","waitingForTrigger"]}}}"#,
  )
  .unwrap();
  let statuses = ok_order.unwrap_ok_ref().unwrap_order_ref().statuses();
  assert_eq!(statuses.len(), 5);
  assert_eq!(statuses[0].unwrap_resting_ref().oid().value(), 123);
  assert_eq!(
    statuses[1].unwrap_filled_ref().avg_px().to_string(),
    "95000.5"
  );
  assert_eq!(statuses[2].unwrap_error_ref(), "Insufficient margin");
  assert!(statuses[3].is_waiting_for_fill());
  assert!(statuses[4].is_waiting_for_trigger());

  let ok_cancel: ExchangeResponse = serde_json::from_str(
    r#"{"status":"ok","response":{"type":"cancel","data":{"statuses":["success",{"error":"Order was never placed"}]}}}"#,
  )
  .unwrap();
  let cancels = ok_cancel.unwrap_ok_ref().unwrap_cancel_ref().statuses();
  assert!(cancels[0].is_success());
  assert_eq!(cancels[1].unwrap_error_ref(), "Order was never placed");

  let ok_twap: ExchangeResponse = serde_json::from_str(
    r#"{"status":"ok","response":{"type":"twapOrder","data":{"status":{"running":{"twapId":77}}}}}"#,
  )
  .unwrap();
  assert_eq!(
    ok_twap
      .unwrap_ok_ref()
      .unwrap_twap_order_ref()
      .status()
      .unwrap_running_ref()
      .twap_id(),
    77
  );

  let err_resp: ExchangeResponse =
    serde_json::from_str(r#"{"status":"err","response":"Invalid nonce"}"#).unwrap();
  assert!(err_resp.is_err());
  assert_eq!(err_resp.unwrap_err_ref(), "Invalid nonce");

  let usd_send = ExchangeAction::UsdSend(UsdSendAction::new(
    HyperliquidChain::Mainnet,
    SignatureChainId::ARBITRUM_MAINNET,
    Address::ZERO,
    "10.50".parse().unwrap(),
    1_700_000_000_000,
  ));
  assert!(usd_send.is_user_signed());
  let json = serde_json::to_string(&usd_send).unwrap();
  assert!(json.starts_with(r#"{"type":"usdSend""#));
  let decoded: ExchangeAction = serde_json::from_str(&json).unwrap();
  assert_eq!(decoded, usd_send);
}

#[cfg(feature = "serde")]
#[test]
fn fast_cancel_and_modify_flags_omit_false_and_reject_unknown_fields() {
  let cases = [
    (
      r#"{"type":"cancel","cancels":[{"a":0,"o":42}]}"#,
      r#"{"type":"cancel","cancels":[{"a":0,"o":42}],"f":true}"#,
      r#"{"type":"cancel","cancels":[{"a":0,"o":42}],"f":false}"#,
      r#"{"type":"cancel","cancels":[{"a":0,"o":42}],"extra":1}"#,
    ),
    (
      r#"{"type":"cancelByCloid","cancels":[{"asset":0,"cloid":"0x11111111111111111111111111111111"}]}"#,
      r#"{"type":"cancelByCloid","cancels":[{"asset":0,"cloid":"0x11111111111111111111111111111111"}],"f":true}"#,
      r#"{"type":"cancelByCloid","cancels":[{"asset":0,"cloid":"0x11111111111111111111111111111111"}],"f":false}"#,
      r#"{"type":"cancelByCloid","cancels":[{"asset":0,"cloid":"0x11111111111111111111111111111111"}],"extra":1}"#,
    ),
  ];

  for (ordinary, fast_true, fast_false, unknown_field) in cases {
    let action: ExchangeAction = serde_json::from_str(ordinary).unwrap();
    assert_eq!(
      serde_json::to_value(&action).unwrap(),
      serde_json::from_str::<serde_json::Value>(ordinary).unwrap()
    );

    let fast: ExchangeAction = serde_json::from_str(fast_true).unwrap();
    assert_eq!(
      serde_json::to_value(&fast).unwrap(),
      serde_json::from_str::<serde_json::Value>(fast_true).unwrap()
    );

    // Passing `f: false` must never re-serialize `"f": false` (Hyperliquid rejects hashed `f: false`).
    let false_action: ExchangeAction = serde_json::from_str(fast_false).unwrap();
    assert_eq!(
      serde_json::to_value(&false_action).unwrap(),
      serde_json::from_str::<serde_json::Value>(ordinary).unwrap()
    );

    // Outbound actions always reject unknown fields even without `strict-serde`.
    assert!(
      serde_json::from_str::<ExchangeAction>(unknown_field).is_err(),
      "{unknown_field}"
    );
  }

  let cancel_false = CancelAction::new(vec![CancelWire::new(0, 42)]).with_fast(false);
  assert!(
    !serde_json::to_string(&cancel_false)
      .unwrap()
      .contains("\"f\"")
  );
  let cancel_cloid_false =
    CancelByCloidAction::new(vec![CancelByCloidWire::new(0, B128::repeat_byte(0x11))])
      .with_fast(false);
  assert!(
    !serde_json::to_string(&cancel_cloid_false)
      .unwrap()
      .contains("\"f\"")
  );

  // `ModifyAction.a` and `BatchModifyAction.a` never serialize `"a": false`.
  let wire = OrderWire::new(
    0,
    true,
    "100".parse::<Decimal>().unwrap(),
    "1".parse::<Decimal>().unwrap(),
    false,
    OrderType::limit(Tif::Gtc),
  );
  let modify_false = ModifyAction::new(42u64, wire).with_a(false);
  let modify_val = serde_json::to_value(modify_false).unwrap();
  assert!(modify_val.get("a").is_none());
  let modify_true = ModifyAction::new(42u64, wire).with_a(true);
  assert_eq!(serde_json::to_value(modify_true).unwrap()["a"], true);

  let batch_false = BatchModifyAction::new(vec![ModifyWire::new(42u64, wire)]).with_a(false);
  assert!(
    serde_json::to_value(&batch_false)
      .unwrap()
      .get("a")
      .is_none()
  );
  let batch_true = BatchModifyAction::new(vec![ModifyWire::new(42u64, wire)]).with_a(true);
  assert_eq!(serde_json::to_value(&batch_true).unwrap()["a"], true);
}

#[cfg(feature = "serde")]
#[test]
fn builder_fee_sub_builders_priority_grouping_reserve_and_genesis_round_trip() {
  let ordinary = r#"{"type":"order","orders":[{"a":0,"b":true,"p":"100","s":"1","r":false,"t":{"limit":{"tif":"Gtc"}}}],"grouping":"na","builder":{"b":"0x1111111111111111111111111111111111111111","f":10}}"#;
  let with_subs = r#"{"type":"order","orders":[{"a":0,"b":true,"p":"100","s":"1","r":false,"t":{"limit":{"tif":"Gtc"}}}],"grouping":{"p":12345},"builder":{"b":"0x1111111111111111111111111111111111111111","f":10,"s":[{"b":"0x2222222222222222222222222222222222222222","s":50000}]}}"#;
  let bad_split = r#"{"type":"order","orders":[{"a":0,"b":true,"p":"100","s":"1","r":false,"t":{"limit":{"tif":"Gtc"}}}],"grouping":"na","builder":{"b":"0x1111111111111111111111111111111111111111","f":10,"s":50000}}"#;

  let action: ExchangeAction = serde_json::from_str(ordinary).unwrap();
  assert_eq!(
    serde_json::to_value(&action).unwrap(),
    serde_json::from_str::<serde_json::Value>(ordinary).unwrap()
  );

  let priority_action: ExchangeAction = serde_json::from_str(with_subs).unwrap();
  let order_action = priority_action.unwrap_order_ref();
  assert_eq!(order_action.grouping(), OrderGrouping::Priority(12345));
  assert_eq!(order_action.grouping().to_string(), r#"{"p":12345}"#);
  let builder = order_action.builder().unwrap();
  assert_eq!(builder.sub_builders().unwrap().len(), 1);
  assert_eq!(builder.sub_builders().unwrap()[0].share(), 50_000);
  assert_eq!(
    serde_json::to_value(&priority_action).unwrap(),
    serde_json::from_str::<serde_json::Value>(with_subs).unwrap()
  );

  assert!(serde_json::from_str::<ExchangeAction>(bad_split).is_err());

  // `ReserveRequestWeightAction`: omits `destination` when unset; accepts explicit `null` or address.
  let reserve_none = ReserveRequestWeightAction::new(1000, None);
  let reserve_val =
    serde_json::to_value(ExchangeAction::ReserveRequestWeight(reserve_none)).unwrap();
  assert_eq!(
    reserve_val,
    serde_json::json!({"type": "reserveRequestWeight", "weight": 1000})
  );
  let from_null: ExchangeAction =
    serde_json::from_str(r#"{"type":"reserveRequestWeight","weight":1000,"destination":null}"#)
      .unwrap();
  assert_eq!(
    from_null,
    ExchangeAction::ReserveRequestWeight(reserve_none)
  );
  let from_omitted: ExchangeAction =
    serde_json::from_str(r#"{"type":"reserveRequestWeight","weight":1000}"#).unwrap();
  assert_eq!(
    from_omitted,
    ExchangeAction::ReserveRequestWeight(reserve_none)
  );
  assert!(
    serde_json::from_str::<ExchangeAction>(
      r#"{"type":"reserveRequestWeight","weight":1000,"extra":1}"#
    )
    .is_err()
  );

  // `SpotDeployGenesis`: `noHyperliquidity` optional on read and omitted when `false`.
  let genesis_omitted: ExchangeAction =
    serde_json::from_str(r#"{"type":"spotDeploy","genesis":{"token":1,"maxSupply":"1000"}}"#)
      .unwrap();
  assert_eq!(
    serde_json::to_value(&genesis_omitted).unwrap(),
    serde_json::json!({"type": "spotDeploy", "genesis": {"token": 1, "maxSupply": "1000"}})
  );
  let genesis_true: ExchangeAction = serde_json::from_str(
    r#"{"type":"spotDeploy","genesis":{"token":1,"maxSupply":"1000","noHyperliquidity":true}}"#,
  )
  .unwrap();
  assert_eq!(
    serde_json::to_value(&genesis_true).unwrap(),
    serde_json::json!({"type": "spotDeploy", "genesis": {"token": 1, "maxSupply": "1000", "noHyperliquidity": true}})
  );
}

#[cfg(feature = "serde")]
#[test]
fn exchange_response_open_receive_matrix() {
  // Unknown ExchangeResponseData type -> Other(UnknownMessage) by default, error under strict-serde.
  let unknown_resp = serde_json::from_str::<ExchangeResponse>(
    r#"{"status":"ok","response":{"type":"futureAction","data":{"id":7}}}"#,
  );
  #[cfg(feature = "strict-serde")]
  assert!(unknown_resp.is_err());
  #[cfg(not(feature = "strict-serde"))]
  {
    let data = unknown_resp.unwrap().unwrap_ok();
    let other = data.unwrap_other();
    assert_eq!(other.name(), "futureAction");
    assert_eq!(
      serde_json::from_slice::<serde_json::Value>(other.raw()).unwrap(),
      serde_json::json!({"type": "futureAction", "data": {"id": 7}})
    );
  }
  // Known ExchangeResponseData type with malformed data stays an error.
  assert!(
    serde_json::from_str::<ExchangeResponse>(
      r#"{"status":"ok","response":{"type":"order","data":{"statuses":"bad"}}}"#
    )
    .is_err()
  );

  // Unknown item inside `OrderStatuses` / `CancelStatuses` does not break sibling items.
  let mixed_orders = serde_json::from_str::<ExchangeResponse>(
    r#"{"status":"ok","response":{"type":"order","data":{"statuses":[{"resting":{"oid":1}},"futureStatus",{"futureObj":{"a":1}},"waitingForFill"]}}}"#,
  );
  let mixed_cancels = serde_json::from_str::<ExchangeResponse>(
    r#"{"status":"ok","response":{"type":"cancel","data":{"statuses":["success",{"futureCancel":true}]}}}"#,
  );
  let unknown_twap = serde_json::from_str::<ExchangeResponse>(
    r#"{"status":"ok","response":{"type":"twapOrder","data":{"status":{"queued":{"pos":3}}}}}"#,
  );
  let unknown_twap_cancel = serde_json::from_str::<ExchangeResponse>(
    r#"{"status":"ok","response":{"type":"twapCancel","data":{"status":"pending"}}}"#,
  );
  #[cfg(feature = "strict-serde")]
  {
    assert!(mixed_orders.is_err());
    assert!(mixed_cancels.is_err());
    assert!(unknown_twap.is_err());
    assert!(unknown_twap_cancel.is_err());
  }
  #[cfg(not(feature = "strict-serde"))]
  {
    let statuses = mixed_orders
      .unwrap()
      .unwrap_ok()
      .unwrap_order()
      .into_statuses();
    assert_eq!(statuses.len(), 4);
    assert!(statuses[0].is_resting());
    assert_eq!(statuses[1].unwrap_other_ref().name(), "futureStatus");
    assert_eq!(statuses[2].unwrap_other_ref().name(), "futureObj");
    assert!(statuses[3].is_waiting_for_fill());

    let cancels = mixed_cancels
      .unwrap()
      .unwrap_ok()
      .unwrap_cancel()
      .into_statuses();
    assert_eq!(cancels.len(), 2);
    assert!(cancels[0].is_success());
    assert_eq!(cancels[1].unwrap_other_ref().name(), "futureCancel");

    assert_eq!(
      unknown_twap
        .unwrap()
        .unwrap_ok()
        .unwrap_twap_order()
        .status()
        .unwrap_other_ref()
        .name(),
      "queued"
    );
    assert_eq!(
      unknown_twap_cancel
        .unwrap()
        .unwrap_ok()
        .unwrap_twap_cancel()
        .status()
        .unwrap_other_ref()
        .name(),
      "pending"
    );
  }
  // Known status variant with malformed inner payload stays an error.
  assert!(
    serde_json::from_str::<ExchangeResponse>(
      r#"{"status":"ok","response":{"type":"order","data":{"statuses":[{"resting":{}}]}}}"#
    )
    .is_err()
  );
}

#[cfg(feature = "serde")]
#[test]
fn exchange_response_decodes_in_either_field_order() {
  let status_first = r#"{"status":"ok","response":{"type":"order","data":{"statuses":[{"resting":{"oid":42}},{"error":"Insufficient margin"}]}}}"#;
  let response_first = r#"{"response":{"type":"order","data":{"statuses":[{"resting":{"oid":42}},{"error":"Insufficient margin"}]}},"status":"ok"}"#;
  let first: ExchangeResponse = serde_json::from_str(status_first).unwrap();
  let second: ExchangeResponse = serde_json::from_str(response_first).unwrap();
  assert_eq!(first, second);
  let statuses = second.unwrap_ok_ref().unwrap_order_ref().statuses();
  assert_eq!(statuses[0].unwrap_resting_ref().oid().value(), 42);
  assert_eq!(statuses[1].unwrap_error_ref(), "Insufficient margin");

  let status_first: ExchangeResponse =
    serde_json::from_str(r#"{"status":"err","response":"Invalid nonce"}"#).unwrap();
  let response_first: ExchangeResponse =
    serde_json::from_str(r#"{"response":"Invalid nonce","status":"err"}"#).unwrap();
  assert_eq!(status_first, response_first);
  assert_eq!(response_first.unwrap_err_ref(), "Invalid nonce");
}

#[cfg(feature = "serde")]
#[test]
fn exchange_response_still_rejects_invalid_envelopes() {
  for invalid in [
    r#"{"status":"ok"}"#,
    r#"{"response":{"type":"default"}}"#,
    r#"{"status":"ok","status":"ok","response":{"type":"default"}}"#,
    r#"{"status":"ok","response":{"type":"default"},"response":{"type":"default"}}"#,
    r#"{"response":{"type":"default"},"response":{"type":"default"},"status":"ok"}"#,
    r#"{"status":"unknown","response":{"type":"default"}}"#,
    r#"{"response":{"type":"default"},"status":"unknown"}"#,
  ] {
    assert!(
      serde_json::from_str::<ExchangeResponse>(invalid).is_err(),
      "{invalid}"
    );
  }

  let with_extra = r#"{"response":{"type":"default"},"extra":true,"status":"ok"}"#;
  #[cfg(feature = "strict-serde")]
  assert!(serde_json::from_str::<ExchangeResponse>(with_extra).is_err());
  #[cfg(not(feature = "strict-serde"))]
  assert!(serde_json::from_str::<ExchangeResponse>(with_extra).is_ok());
}

#[cfg(feature = "serde")]
#[test]
fn exchange_response_rejects_non_string_success_status() {
  let malformed = r#"{"status":{"ok":null},"response":{"type":"default"}}"#;
  assert!(serde_json::from_str::<ExchangeResponse>(malformed).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn exchange_response_rejects_non_string_error_status_after_response() {
  let malformed = r#"{"response":"x","status":{"err":null}}"#;
  assert!(serde_json::from_str::<ExchangeResponse>(malformed).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn exchange_response_supports_borrowed_and_optional_payloads() {
  let borrowed: ExchangeResponse<&str> =
    serde_json::from_str(r#"{"response":"borrowed","status":"ok"}"#).unwrap();
  assert_eq!(borrowed, ExchangeResponse::Ok("borrowed"));

  let absent = r#"{"status":"ok"}"#;
  assert!(serde_json::from_str::<ExchangeResponse<Option<String>>>(absent).is_err());
  let null: ExchangeResponse<Option<String>> =
    serde_json::from_str(r#"{"response":null,"status":"ok"}"#).unwrap();
  assert_eq!(null, ExchangeResponse::Ok(None));
  assert!(serde_json::from_str::<ExchangeResponse>(r#"["ok",{"type":"default"}]"#).is_err());
}

#[cfg(feature = "serde")]
#[test]
fn signature_scalar_hex_serializes_without_leading_zeros() {
  // One leading zero hex digit in both `r` and `s`.
  let one_leading_zero = Signature::new(
    b256!("0x0a11111111111111111111111111111111111111111111111111111111111111"),
    b256!("0x0b22222222222222222222222222222222222222222222222222222222222222"),
    27,
  );
  assert_eq!(
    serde_json::to_string(&one_leading_zero).unwrap(),
    r#"{"r":"0xa11111111111111111111111111111111111111111111111111111111111111","s":"0xb22222222222222222222222222222222222222222222222222222222222222","v":27}"#
  );

  // A whole leading zero byte in `r` and three leading zero hex digits in `s`.
  let whole_zero_byte = Signature::new(
    b256!("0x00ab333333333333333333333333333333333333333333333333333333333333"),
    b256!("0x000c444444444444444444444444444444444444444444444444444444444444"),
    28,
  );
  assert_eq!(
    serde_json::to_string(&whole_zero_byte).unwrap(),
    r#"{"r":"0xab333333333333333333333333333333333333333333333333333333333333","s":"0xc444444444444444444444444444444444444444444444444444444444444","v":28}"#
  );

  // Zero scalar -> `"0x0"`, single-nibble scalar -> `"0x1"`, and two-nibble scalar -> `"0x10"`.
  let zero_and_one = Signature::new(
    B256::ZERO,
    b256!("0x0000000000000000000000000000000000000000000000000000000000000001"),
    27,
  );
  assert_eq!(
    serde_json::to_string(&zero_and_one).unwrap(),
    r#"{"r":"0x0","s":"0x1","v":27}"#
  );

  let small_hex = Signature::new(
    b256!("0x000000000000000000000000000000000000000000000000000000000000000f"),
    b256!("0x0000000000000000000000000000000000000000000000000000000000000010"),
    28,
  );
  assert_eq!(
    serde_json::to_string(&small_hex).unwrap(),
    r#"{"r":"0xf","s":"0x10","v":28}"#
  );

  // Full-width 64-hex-digit scalars with no leading zero digits.
  let no_leading_zero = Signature::new(
    b256!("0xab55555555555555555555555555555555555555555555555555555555555555"),
    b256!("0xcd66666666666666666666666666666666666666666666666666666666666666"),
    28,
  );
  assert_eq!(
    serde_json::to_string(&no_leading_zero).unwrap(),
    r#"{"r":"0xab55555555555555555555555555555555555555555555555555555555555555","s":"0xcd66666666666666666666666666666666666666666666666666666666666666","v":28}"#
  );
}

#[cfg(feature = "serde")]
#[test]
fn signature_scalar_hex_reads_stripped_and_padded_and_writes_back_canonical() {
  let cases = [
    (
      // One leading zero digit in `r`, whole zero byte in `s`.
      Signature::new(
        b256!("0x0a11111111111111111111111111111111111111111111111111111111111111"),
        b256!("0x00bc222222222222222222222222222222222222222222222222222222222222"),
        27,
      ),
      r#"{"r":"0x0a11111111111111111111111111111111111111111111111111111111111111","s":"0x00bc222222222222222222222222222222222222222222222222222222222222","v":27}"#,
      r#"{"r":"0xa11111111111111111111111111111111111111111111111111111111111111","s":"0xbc222222222222222222222222222222222222222222222222222222222222","v":27}"#,
    ),
    (
      // No leading zeros in `r` or `s` (uppercase input accepted and written back lowercase).
      Signature::new(
        b256!("0xab33333333333333333333333333333333333333333333333333333333333333"),
        b256!("0xcd44444444444444444444444444444444444444444444444444444444444444"),
        28,
      ),
      r#"{"r":"0xAB33333333333333333333333333333333333333333333333333333333333333","s":"0xCD44444444444444444444444444444444444444444444444444444444444444","v":28}"#,
      r#"{"r":"0xab33333333333333333333333333333333333333333333333333333333333333","s":"0xcd44444444444444444444444444444444444444444444444444444444444444","v":28}"#,
    ),
    (
      // Zero and partially padded small scalar.
      Signature::new(
        B256::ZERO,
        b256!("0x0000000000000000000000000000000000000000000000000000000000000123"),
        27,
      ),
      r#"{"r":"0x0000000000000000000000000000000000000000000000000000000000000000","s":"0x00123","v":27}"#,
      r#"{"r":"0x0","s":"0x123","v":27}"#,
    ),
  ];

  for (expected, padded_json, canonical_json) in cases {
    let from_padded: Signature = serde_json::from_str(padded_json).unwrap();
    assert_eq!(from_padded, expected);
    let rewritten = serde_json::to_string(&from_padded).unwrap();
    assert_eq!(rewritten, canonical_json);

    let from_stripped: Signature = serde_json::from_str(canonical_json).unwrap();
    assert_eq!(from_stripped, expected);
    assert_eq!(
      serde_json::to_string(&from_stripped).unwrap(),
      canonical_json
    );
  }
}

#[cfg(feature = "serde")]
#[test]
fn signature_scalar_hex_rejects_malformed_inputs() {
  let too_long_zeros = format!("0x{}", "0".repeat(65));
  let too_long_ones = format!("0x{}", "1".repeat(65));
  let missing_prefix_64 = "ab".repeat(32);

  let bad_scalars = [
    "",
    "0x",
    "0",
    "1234",
    missing_prefix_64.as_str(),
    "0X1",
    too_long_zeros.as_str(),
    too_long_ones.as_str(),
    "0x123g",
    "0x 1",
    "0x1 ",
    "0x+1",
    "0x-1",
  ];

  for bad in bad_scalars {
    let bad_r = serde_json::json!({ "r": bad, "s": "0x1", "v": 27 });
    assert!(
      serde_json::from_value::<Signature>(bad_r).is_err(),
      "expected `r = {bad:?}` to fail deserialization"
    );

    let bad_s = serde_json::json!({ "r": "0x1", "s": bad, "v": 27 });
    assert!(
      serde_json::from_value::<Signature>(bad_s).is_err(),
      "expected `s = {bad:?}` to fail deserialization"
    );
  }
}
