use super::*;

#[test]
fn raw_operations_encode_and_decode() {
  let op = RawInfoOp::new(r#"{"type":"meta"}"#).with_weight(2);
  let req = op.encode_request().unwrap();
  assert_eq!(req.endpoint(), EndpointKind::Info);
  assert_eq!(req.method(), "POST");
  assert_eq!(req.path(), "/info");
  assert_eq!(
    req.url(Network::Mainnet),
    "https://api.hyperliquid.xyz/info"
  );
  assert_eq!(req.content_type(), JSON_CONTENT_TYPE);
  assert_eq!(req.weight(), 2);
  assert_eq!(req.body_bytes(), br#"{"type":"meta"}"#);

  assert_eq!(op.decode_response(200, b"{}").unwrap(), b"{}");
  let err = op.decode_response(429, b"slow down").unwrap_err();
  assert_eq!(err.status(), Some(429));
  assert_eq!(err.body_text(), Some("slow down"));

  let ex = RawExchangeOp::new(b"{}".as_slice());
  fn encode_via_trait<Op: HttpOperation>(op: Op) -> EncodedRequest {
    op.encode_request().unwrap()
  }
  let ex_req = encode_via_trait(&ex);
  assert_eq!(ex_req.endpoint(), EndpointKind::Exchange);
  assert_eq!(ex_req.weight(), 1);
  assert_eq!(ex_req.path(), "/exchange");
  assert_eq!(
    ex_req.url(Network::Testnet),
    "https://api.hyperliquid-testnet.xyz/exchange"
  );

  let exp = RawExplorerOp::new(r#"{"type":"blockDetails","height":1}"#);
  let exp_req = encode_via_trait(&exp);
  assert_eq!(exp_req.endpoint(), EndpointKind::Explorer);
  assert_eq!(exp_req.weight(), 1);
  assert_eq!(exp_req.path(), "/explorer");
  assert_eq!(
    exp_req.url(Network::Mainnet),
    "https://rpc.hyperliquid.xyz/explorer"
  );
  assert_eq!(
    exp_req.url(Network::Testnet),
    "https://rpc.hyperliquid-testnet.xyz/explorer"
  );
  assert_eq!(exp.decode_response(200, b"null").unwrap(), b"null");

  let custom_endpoints =
    crate::EndpointOptions::private_node(Network::Mainnet, "https://node.private.internal/hl")
      .with_exchange_url("https://api.hyperliquid.xyz/exchange")
      .resolve()
      .unwrap();
  assert_eq!(
    req.url_for(&custom_endpoints).as_str(),
    "https://node.private.internal/hl/info"
  );
  assert_eq!(
    exp_req.url_for(&custom_endpoints).as_str(),
    "https://node.private.internal/hl/explorer"
  );
  assert_eq!(
    ex_req.url_for(&custom_endpoints).as_str(),
    "https://api.hyperliquid.xyz/exchange"
  );
}
