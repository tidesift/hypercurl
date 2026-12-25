#![cfg(feature = "serde")]

use alloy_primitives::{address, b256};
use hypercurl::{
  explorer::{ActionTag, BlockDetails, BlockHeight, ExplorerResponse, TxDetails, UserDetails},
  http::{SerdeJson, decode_json, decode_json_with, encode_json},
  proto::http::explorer as explorer_ops,
};

const MAINNET_BLOCK_1000000_TENDERMINT: &[u8] = br#"{"type":"blockDetails","blockDetails":{"height":1000000,"blockTime":1677766055181,"hash":"0x4cbc2e566e291d2eb647d2ed97b97b3a6071b1ecd7fca95773b9c26ee027f481","proposer":"215276B4CE7C916FCDCD26B485C3E2F3EFF92B09","numTxs":2,"txs":[{"time":1677766055181,"user":"0xb7b6f3cea3f66bf525f5d8f965f6dbf6d9b017b2","action":{"type":"cancel","cancels":[{"a":3,"o":2021383}]},"block":1000000,"hash":"0xc3f59f95512c6f24eb43030f42400000e3a6ff43c6ef25d2df24881419374640","error":null},{"time":1677766055181,"user":"0x5e9ee1089755c3435139848e47e6635505d5a13a","action":{"type":"order","orders":[{"a":3,"b":true,"p":"10.5","s":"1.0","r":false,"t":{"limit":{"tif":"Gtc"}}}],"grouping":"na"},"block":1000000,"hash":"0x4f0f4c4be7dc88b0313a00000000000000000000000000000000000000000001","error":"Invalid nonce"}]}}"#;

const MAINNET_TX_DETAILS: &[u8] = br#"{"type":"txDetails","tx":{"time":1733776136428,"user":"0xe86b057f5eb764c9738d6b0d38170befd0723664","action":{"type":"cancelByCloid","cancels":[{"asset":15,"cloid":"0x0000000000000000003f21b00010004b"}]},"block":416632723,"hash":"0xd1cd453424b3eb295e660418d54f930101005f5a5d0ce924c088dbda99877da2","error":null}}"#;

const MAINNET_USER_DETAILS: &[u8] = br#"{"type":"userDetails","txs":[{"time":1795889862321,"user":"0x643b713c5c6b86f74c0bbd77d0fe257acc772801","action":{"type":"agentSetAbstraction","abstraction":"u"},"block":1238182491,"hash":"0x400ff1946866351741890449cd2a5b020147007a036953e9e3d89ce7276a0f01","error":"Abstraction transition not allowed"}]}"#;

const TESTNET_USER_DETAILS_TUPLE_ACTION: &[u8] =
  include_bytes!("../../tests/fixtures/testnet/explorer_user_details_tuple_action.json");

#[test]
fn explorer_historical_tendermint_and_modern_wire_payloads_round_trip() {
  let block_env: ExplorerResponse<serde_json::Value> =
    decode_json(MAINNET_BLOCK_1000000_TENDERMINT).unwrap();
  let block: &BlockDetails<serde_json::Value> = block_env.unwrap_block_details_ref();
  assert_eq!(block.height(), BlockHeight::new(1_000_000));
  assert_eq!(
    block.proposer_ref(),
    "215276B4CE7C916FCDCD26B485C3E2F3EFF92B09"
  );
  assert_eq!(
    block.proposer().to_address(),
    Some(address!("0x215276B4CE7C916FCDCD26B485C3E2F3EFF92B09"))
  );
  assert_eq!(block.num_txs(), 2);
  assert!(block.txs_ref()[0].is_ok());
  assert!(block.txs_ref()[1].is_err());
  assert_eq!(block.txs_ref()[1].error_ref(), Some("Invalid nonce"));
  let reencoded = encode_json(&block_env).unwrap();
  assert_eq!(
    serde_json::from_slice::<serde_json::Value>(&reencoded).unwrap(),
    serde_json::from_slice::<serde_json::Value>(MAINNET_BLOCK_1000000_TENDERMINT).unwrap()
  );

  // ActionTag lightweight decode on txDetails and userDetails
  let tx_env: ExplorerResponse<ActionTag> =
    decode_json_with::<_, SerdeJson>(MAINNET_TX_DETAILS).unwrap();
  let tx: &TxDetails<ActionTag> = tx_env.unwrap_tx_details_ref();
  assert_eq!(
    tx.hash(),
    &b256!("0xd1cd453424b3eb295e660418d54f930101005f5a5d0ce924c088dbda99877da2")
  );
  assert_eq!(tx.action().kind_ref(), "cancelByCloid");

  let user_env: ExplorerResponse<ActionTag> =
    decode_json_with::<_, SerdeJson>(MAINNET_USER_DETAILS).unwrap();
  let user_details: &UserDetails<ActionTag> = user_env.unwrap_user_details_ref();
  assert_eq!(user_details.len(), 1);
  assert_eq!(
    user_details.txs_ref()[0].action().kind_ref(),
    "agentSetAbstraction"
  );
  assert_eq!(
    user_details.txs_ref()[0].error_ref(),
    Some("Abstraction transition not allowed")
  );

  // Real Testnet userDetails mixing object-encoded and legacy positional-array actions
  let tuple_env: ExplorerResponse<ActionTag> =
    decode_json_with::<_, SerdeJson>(TESTNET_USER_DETAILS_TUPLE_ACTION).unwrap();
  let tuple_details: &UserDetails<ActionTag> = tuple_env.unwrap_user_details_ref();
  assert_eq!(tuple_details.len(), 2);
  assert_eq!(
    tuple_details.txs_ref()[0].action().kind_ref(),
    "vaultTransfer"
  );
  assert_eq!(
    tuple_details.txs_ref()[1].action().kind_ref(),
    "PerpDexClassTransfer"
  );
  assert!(tuple_details.txs_ref()[1].is_ok());

  // Sans-I/O explorer envelope decoder
  let decoded =
    explorer_ops::decode_explorer_envelope::<serde_json::Value>(200, MAINNET_TX_DETAILS)
      .unwrap()
      .unwrap();
  assert!(decoded.is_tx_details());
}

#[cfg(all(feature = "sonic-rs", not(miri)))]
fn assert_sonic_matches_serde<T>(bytes: &[u8])
where
  T: serde::de::DeserializeOwned + serde::Serialize + PartialEq + core::fmt::Debug,
{
  use hypercurl::http::{SonicJson, encode_json_with};

  let from_serde: T = decode_json_with::<T, SerdeJson>(bytes).expect("SerdeJson decode failed");
  let from_sonic: T = decode_json_with::<T, SonicJson>(bytes).expect("SonicJson decode failed");
  assert_eq!(from_sonic, from_serde);

  let sonic_encoded =
    encode_json_with::<T, SonicJson>(&from_sonic).expect("SonicJson encode failed");
  let serde_encoded =
    encode_json_with::<T, SerdeJson>(&from_serde).expect("SerdeJson encode failed");

  let sonic_roundtrip: T = decode_json_with::<T, SerdeJson>(&sonic_encoded)
    .expect("SerdeJson decode of SonicJson output failed");
  let serde_roundtrip: T = decode_json_with::<T, SonicJson>(&serde_encoded)
    .expect("SonicJson decode of SerdeJson output failed");
  assert_eq!(sonic_roundtrip, from_serde);
  assert_eq!(serde_roundtrip, from_serde);
}

#[cfg(all(feature = "sonic-rs", not(miri)))]
#[test]
fn sonic_json_matches_serde_json_across_mainnet_info_and_explorer_fixtures() {
  use hypercurl::{
    http::{ResponseData, SonicJson},
    info::{
      AllMids, BorrowLendReserveStateEntry, BorrowLendUserState, Candle, HistoricalOrder, L2Book,
      OrderStatusResponse, PortfolioPeriodEntry, ReferralInfo, UserFees, UserFill, UserRole,
      VaultDetails, perps, spot,
    },
  };

  // Large & tricky mainnet /info fixtures (up to 620 KB)
  assert_sonic_matches_serde::<ResponseData<Vec<UserFill>>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/userFills.json"
  ));
  assert_sonic_matches_serde::<ResponseData<Vec<HistoricalOrder>>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/historicalOrders_active.json"
  ));
  assert_sonic_matches_serde::<ResponseData<spot::MetaAndAssetContexts>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/spotMetaAndAssetCtxs.json"
  ));
  assert_sonic_matches_serde::<ResponseData<Vec<perps::Meta>>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/allPerpMetas.json"
  ));
  assert_sonic_matches_serde::<ResponseData<perps::MetaAndAssetContexts>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/metaAndAssetCtxs.json"
  ));
  assert_sonic_matches_serde::<ResponseData<Option<VaultDetails>>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/vaultDetails.json"
  ));
  assert_sonic_matches_serde::<ResponseData<Vec<PortfolioPeriodEntry>>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/portfolio.json"
  ));
  assert_sonic_matches_serde::<ResponseData<AllMids>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/allMids.json"
  ));
  assert_sonic_matches_serde::<ResponseData<Vec<perps::Dex>>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/perpDexs.json"
  ));
  assert_sonic_matches_serde::<ResponseData<Option<L2Book>>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/l2Book.json"
  ));
  assert_sonic_matches_serde::<ResponseData<Vec<Candle>>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/candleSnapshot.json"
  ));
  assert_sonic_matches_serde::<ResponseData<UserFees>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/userFees.json"
  ));
  assert_sonic_matches_serde::<ResponseData<UserFees>>(include_bytes!(
    "../../tests/fixtures/mainnet/user_fees_live.json"
  ));
  assert_sonic_matches_serde::<ResponseData<ReferralInfo>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/referral.json"
  ));
  assert_sonic_matches_serde::<ResponseData<OrderStatusResponse>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/orderStatus.json"
  ));
  assert_sonic_matches_serde::<ResponseData<BorrowLendUserState>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/borrowLendUserState.json"
  ));
  assert_sonic_matches_serde::<ResponseData<Vec<BorrowLendReserveStateEntry>>>(include_bytes!(
    "../../tests/fixtures/mainnet/raw/allBorrowLendReserveStates.json"
  ));

  // Explorer fixtures (both dynamic Value and lightweight ActionTag)
  assert_sonic_matches_serde::<ExplorerResponse<serde_json::Value>>(
    MAINNET_BLOCK_1000000_TENDERMINT,
  );
  assert_sonic_matches_serde::<ExplorerResponse<ActionTag>>(MAINNET_BLOCK_1000000_TENDERMINT);
  assert_sonic_matches_serde::<ExplorerResponse<serde_json::Value>>(MAINNET_TX_DETAILS);
  assert_sonic_matches_serde::<ExplorerResponse<ActionTag>>(MAINNET_TX_DETAILS);
  assert_sonic_matches_serde::<ExplorerResponse<serde_json::Value>>(MAINNET_USER_DETAILS);
  assert_sonic_matches_serde::<ExplorerResponse<ActionTag>>(MAINNET_USER_DETAILS);
  assert_sonic_matches_serde::<ExplorerResponse<serde_json::Value>>(
    TESTNET_USER_DETAILS_TUPLE_ACTION,
  );
  assert_sonic_matches_serde::<ExplorerResponse<ActionTag>>(TESTNET_USER_DETAILS_TUPLE_ACTION);

  // strict-serde parity on SonicJson
  let extra_role = br#"{"role":"user","extra":1}"#;
  let serde_res = decode_json_with::<UserRole, SerdeJson>(extra_role);
  let sonic_res = decode_json_with::<UserRole, SonicJson>(extra_role);
  assert_eq!(serde_res.is_ok(), sonic_res.is_ok());
  if cfg!(feature = "strict-serde") {
    assert!(sonic_res.is_err());
    assert!(sonic_res.unwrap_err().unwrap_json_ref().is_sonic());
  } else {
    assert_eq!(sonic_res.unwrap(), UserRole::User);
  }
}
