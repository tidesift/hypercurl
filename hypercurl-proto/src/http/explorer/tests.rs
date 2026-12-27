use alloy_primitives::{address, b256};

use super::*;

#[test]
fn explorer_ops_encode_requests_and_decode_envelopes() {
  let block_op = BlockDetails::<serde_json::Value>::new(300_000_000_u64);
  let block_req = block_op.encode_request().unwrap();
  assert_eq!(block_req.endpoint(), EndpointKind::Explorer);
  assert_eq!(block_req.weight(), 40);
  assert_eq!(block_req.path(), "/explorer");
  assert_eq!(
    block_req.body_bytes(),
    br#"{"type":"blockDetails","height":300000000}"#
  );

  let block_body = br#"{"type":"blockDetails","blockDetails":{"height":300000000,"blockTime":1726386357810,"hash":"0xbc8ca29934aec997faad38f467279faa782c518b70f7937f8f70b06fbaeb7679","proposer":"0x5ac99df645f3414876c816caa18b2d234024b487","numTxs":1,"txs":[{"time":1726386357810,"user":"0x8bf3ac5c417624b3bde7901de3c4ad7659599060","action":{"type":"cancel","cancels":[{"a":14,"o":37936165424}]},"block":300000000,"hash":"0xd922352fa7994f92f5e60411e1a3000000779f001a040bc0e0698f45b5e8955c","error":null}]}}"#;
  let block = block_op.decode_response(200, block_body).unwrap().unwrap();
  assert_eq!(block.height(), BlockHeight::new(300_000_000));
  assert_eq!(block.num_txs(), 1);
  assert_eq!(block.txs_ref()[0].action()["type"], "cancel");

  // Lightweight ActionTag projection works without Value allocations.
  let tag_block = BlockDetails::<ActionTag>::new(300_000_000_u64)
    .decode_response(200, block_body)
    .unwrap()
    .unwrap();
  assert_eq!(tag_block.txs_ref()[0].action().kind_ref(), "cancel");

  // HTTP 200 null -> Ok(None)
  assert!(block_op.decode_response(200, b"null").unwrap().is_none());

  // HTTP 200 explorer error -> Err(DecodeError::Explorer(..))
  let err = block_op
    .decode_response(
      200,
      br#"{"type":"error","message":"invalid block height: 999999999999999"}"#,
    )
    .unwrap_err();
  assert!(err.is_explorer());
  assert_eq!(
    err.unwrap_explorer_ref().message_ref(),
    "invalid block height: 999999999999999"
  );

  // txDetails
  let hash = b256!("0xd1cd453424b3eb295e660418d54f930101005f5a5d0ce924c088dbda99877da2");
  let tx_op = TxDetails::<ActionTag>::new(hash);
  let tx_req = tx_op.encode_request().unwrap();
  assert_eq!(tx_req.weight(), 40);
  assert_eq!(
    tx_req.body_bytes(),
    br#"{"type":"txDetails","hash":"0xd1cd453424b3eb295e660418d54f930101005f5a5d0ce924c088dbda99877da2"}"#
  );
  let tx_body = br#"{"type":"txDetails","tx":{"time":1733776136428,"user":"0xe86b057f5eb764c9738d6b0d38170befd0723664","action":{"type":"cancelByCloid","cancels":[{"asset":15,"cloid":"0x0000000000000000003f21b00010004b"}]},"block":416632723,"hash":"0xd1cd453424b3eb295e660418d54f930101005f5a5d0ce924c088dbda99877da2","error":null}}"#;
  let tx = tx_op.decode_response(200, tx_body).unwrap().unwrap();
  assert_eq!(tx.hash(), &hash);
  assert_eq!(tx.action().kind_ref(), "cancelByCloid");

  // userDetails
  let user = address!("0x643b713c5c6b86f74c0bbd77d0fe257acc772801");
  let user_op = UserDetails::<ActionTag>::new(user);
  let user_req = user_op.encode_request().unwrap();
  assert_eq!(user_req.weight(), 40);
  assert_eq!(
    user_req.body_bytes(),
    br#"{"type":"userDetails","user":"0x643b713c5c6b86f74c0bbd77d0fe257acc772801"}"#
  );
  let empty_user = user_op
    .decode_response(200, br#"{"type":"userDetails","txs":[]}"#)
    .unwrap()
    .unwrap();
  assert!(empty_user.is_empty());

  // Mismatched envelope variant returns UnexpectedResponse
  let mismatch = user_op.decode_response(200, tx_body).unwrap_err();
  assert!(mismatch.is_unexpected_response());

  // Non-2xx status returns HttpStatus
  let http_err = block_op.decode_response(503, b"unavailable").unwrap_err();
  assert_eq!(http_err.status(), Some(503));
}
