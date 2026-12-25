use alloy_primitives::{Address, B256, address, b256};

use super::*;

#[test]
fn block_height_and_proposer_helpers_cover_historical_and_hyperbft_formats() {
  let height: BlockHeight = "416632723".parse().unwrap();
  assert_eq!(height, BlockHeight::new(416_632_723));
  assert_eq!(height.value(), 416_632_723);
  assert_eq!(height.to_string(), "416632723");

  let hyperbft = Proposer::from("0x80f0cd23da5bf3a0101110cfd0f89c8a69a1384d");
  assert_eq!(
    hyperbft.to_address(),
    Some(address!("0x80f0cd23da5bf3a0101110cfd0f89c8a69a1384d"))
  );
  assert_eq!(hyperbft, "0x80f0cd23da5bf3a0101110cfd0f89c8a69a1384d");

  // Historical Tendermint/CometBFT proposer without 0x prefix.
  let tendermint = Proposer::from("215276B4CE7C916FCDCD26B485C3E2F3EFF92B09");
  assert_eq!(
    tendermint.to_address(),
    Some(address!("0x215276B4CE7C916FCDCD26B485C3E2F3EFF92B09"))
  );
  assert_eq!(
    tendermint.as_str(),
    "215276B4CE7C916FCDCD26B485C3E2F3EFF92B09"
  );
}

#[test]
fn explorer_request_constructors_and_accessors() {
  let block_req = ExplorerRequest::block_details(300_000_000_u64);
  assert!(block_req.is_block_details());
  assert_eq!(block_req.request_type(), "blockDetails");
  assert_eq!(
    block_req.unwrap_block_details_ref().height(),
    BlockHeight::new(300_000_000)
  );

  let hash: B256 = b256!("0xd1cd453424b3eb295e660418d54f930101005f5a5d0ce924c088dbda99877da2");
  let tx_req = ExplorerRequest::tx_details(hash);
  assert!(tx_req.is_tx_details());
  assert_eq!(tx_req.request_type(), "txDetails");
  assert_eq!(tx_req.unwrap_tx_details_ref().hash(), &hash);

  let user: Address = address!("0x643b713c5c6b86f74c0bbd77d0fe257acc772801");
  let user_req = ExplorerRequest::user_details(user);
  assert!(user_req.is_user_details());
  assert_eq!(user_req.request_type(), "userDetails");
  assert_eq!(user_req.unwrap_user_details_ref().user(), &user);
}

#[cfg(feature = "serde")]
#[test]
fn explorer_request_and_response_round_trip_and_strict_serde() {
  use serde_json::json;

  // Request round-trip
  let req = ExplorerRequest::block_details(416_632_723_u64);
  let req_val = serde_json::to_value(req).unwrap();
  assert_eq!(
    req_val,
    json!({"type": "blockDetails", "height": 416_632_723_u64})
  );
  assert_eq!(
    serde_json::from_value::<ExplorerRequest>(req_val).unwrap(),
    req
  );

  // txDetails response with ActionTag projection
  let tx_raw = json!({
    "type": "txDetails",
    "tx": {
      "time": 1_733_776_136_428_i64,
      "user": "0xe86b057f5eb764c9738d6b0d38170befd0723664",
      "action": {
        "type": "cancelByCloid",
        "cancels": [{"asset": 15, "cloid": "0x0000000000000000003f21b00010004b"}]
      },
      "block": 416_632_723_u64,
      "hash": "0xd1cd453424b3eb295e660418d54f930101005f5a5d0ce924c088dbda99877da2",
      "error": null
    }
  });
  let tx_resp: ExplorerResponse<ActionTag> = serde_json::from_value(tx_raw.clone()).unwrap();
  assert!(tx_resp.is_tx_details());
  let tx = tx_resp.unwrap_tx_details_ref();
  assert!(tx.is_ok());
  assert_eq!(tx.action().kind_ref(), "cancelByCloid");
  assert_eq!(tx.block(), BlockHeight::new(416_632_723));

  // Full Value round-trip preserves exact action payload
  let tx_full: ExplorerResponse<serde_json::Value> =
    serde_json::from_value(tx_raw.clone()).unwrap();
  assert_eq!(serde_json::to_value(&tx_full).unwrap(), tx_raw);

  // Error response round-trip
  let err_raw = json!({"type": "error", "message": "invalid block height: 999999999999999"});
  let err_resp: ExplorerResponse<ActionTag> = serde_json::from_value(err_raw.clone()).unwrap();
  assert!(err_resp.is_error());
  assert_eq!(
    err_resp.unwrap_error_ref().message_ref(),
    "invalid block height: 999999999999999"
  );
  assert_eq!(serde_json::to_value(&err_resp).unwrap(), err_raw);

  // strict-serde rejects unknown fields on top-level envelope
  let extra = json!({"type": "error", "message": "boom", "extra": 1});
  let extra_res = serde_json::from_value::<ExplorerResponse<ActionTag>>(extra);
  if cfg!(feature = "strict-serde") {
    assert!(extra_res.is_err());
  } else {
    assert!(extra_res.unwrap().is_error());
  }

  // ActionTag handles legacy positional-array actions and rejects malformed payloads.
  let tuple_tag: ActionTag = serde_json::from_value(json!([
    "PerpDexClassTransfer",
    "0x1",
    "Testnet",
    "test",
    "USDC",
    "123",
    true,
    1_745_838_293_432_u64
  ]))
  .unwrap();
  assert_eq!(tuple_tag.kind_ref(), "PerpDexClassTransfer");
  assert_eq!(
    serde_json::to_value(&tuple_tag).unwrap(),
    json!({"type": "PerpDexClassTransfer"})
  );

  let single_tag: ActionTag = serde_json::from_value(json!(["noop"])).unwrap();
  assert_eq!(single_tag.kind_ref(), "noop");

  for bad in [
    "[]",
    "[123]",
    "{}",
    r#"{"other":1}"#,
    r#"{"type":"a","type":"b"}"#,
    "123",
    "null",
    r#""noop""#,
  ] {
    assert!(
      serde_json::from_str::<ActionTag>(bad).is_err(),
      "expected err for ActionTag input {bad}"
    );
  }
}
