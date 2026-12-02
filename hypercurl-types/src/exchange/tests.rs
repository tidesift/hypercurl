#[cfg(feature = "serde")]
use alloy_primitives::Address;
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
