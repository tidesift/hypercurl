use super::*;
#[cfg(feature = "serde")]
use alloy_primitives::B256;
#[cfg(feature = "serde")]
use hypercurl_types::{
  Decimal,
  exchange::{
    CancelAction, CancelWire, NoopAction, OrderAction, OrderType, OrderWire, Signature, Tif,
  },
};

#[test]
fn exchange_batch_weight_scales_every_40_items() {
  assert_eq!(exchange_batch_weight(0), 1);
  assert_eq!(exchange_batch_weight(1), 1);
  assert_eq!(exchange_batch_weight(39), 1);
  assert_eq!(exchange_batch_weight(40), 2);
  assert_eq!(exchange_batch_weight(79), 2);
  assert_eq!(exchange_batch_weight(80), 3);
}

#[cfg(feature = "serde")]
#[test]
fn exchange_op_encodes_signed_request_and_decodes_responses() {
  let sig = Signature::new(B256::repeat_byte(0x11), B256::repeat_byte(0x22), 27);
  let orders: Vec<OrderWire> = (0..40)
    .map(|i| {
      OrderWire::new(
        i,
        true,
        "100.00".parse::<Decimal>().unwrap(),
        "0.01".parse::<Decimal>().unwrap(),
        false,
        OrderType::limit(Tif::Gtc),
      )
    })
    .collect();
  let req = ExchangeRequest::new(
    ExchangeAction::Order(OrderAction::new(orders)),
    1_700_000_000_000,
    sig,
    None,
    Some(1_700_000_060_000),
  );
  let op: ExchangeOp<ExchangeAction> = ExchangeOp::for_action(req);
  let encoded = op.encode_request().unwrap();
  assert_eq!(encoded.endpoint(), EndpointKind::Exchange);
  assert_eq!(encoded.weight(), 2);

  let json_val: serde_json::Value = serde_json::from_slice(encoded.body_bytes()).unwrap();
  assert_eq!(json_val["action"]["type"], "order");
  assert_eq!(json_val["nonce"], 1_700_000_000_000_u64);
  assert_eq!(json_val["expiresAfter"], 1_700_000_060_000_u64);
  assert_eq!(json_val["signature"]["v"], 27);
  assert!(json_val.get("vaultAddress").is_none());

  let ok = op
    .decode_response(
      200,
      br#"{"status":"ok","response":{"type":"order","data":{"statuses":[{"resting":{"oid":42}}]}}}"#,
    )
    .unwrap();
  assert_eq!(
    ok.unwrap_ok_ref().unwrap_order_ref().statuses()[0]
      .unwrap_resting_ref()
      .oid()
      .value(),
    42
  );

  let err_payload = op
    .decode_response(
      200,
      br#"{"status":"err","response":"User or API Wallet does not exist."}"#,
    )
    .unwrap();
  assert_eq!(
    err_payload.unwrap_err_ref(),
    "User or API Wallet does not exist."
  );

  let rate_limited = op.decode_response(429, b"rate limited").unwrap_err();
  assert_eq!(rate_limited.status(), Some(429));

  let cancel_op: ExchangeOp<ExchangeAction> = ExchangeOp::for_action(ExchangeRequest::new(
    ExchangeAction::Cancel(CancelAction::new(vec![CancelWire::new(0, 42)])),
    1_700_000_000_001,
    sig,
    None,
    None,
  ));
  assert_eq!(cancel_op.weight(), 1);
  let noop_op: ExchangeOp<ExchangeAction> = ExchangeOp::for_action(ExchangeRequest::new(
    ExchangeAction::Noop(NoopAction),
    1_700_000_000_002,
    sig,
    None,
    None,
  ));
  assert_eq!(
    noop_op
      .decode_response(200, br#"{"status":"ok","response":{"type":"default"}}"#)
      .unwrap(),
    ExchangeResponse::Ok(ExchangeResponseData::Default)
  );
}

#[cfg(feature = "serde")]
#[test]
fn trailing_stop_success_decodes_and_round_trips_over_http() {
  let body = br#"{"status":"ok","response":{"type":"trailingStop","data":{"oid":77738308}}}"#;
  let response = decode_exchange_response::<ExchangeResponseData>(200, body).unwrap();
  assert_eq!(
    serde_json::to_value(response).unwrap(),
    serde_json::json!({
      "status": "ok",
      "response": { "type": "trailingStop", "data": { "oid": 77738308 } }
    })
  );

  assert!(
    decode_exchange_response::<ExchangeResponseData>(
      200,
      br#"{"status":"ok","response":{"type":"trailingStop","data":{}}}"#,
    )
    .is_err()
  );
}
