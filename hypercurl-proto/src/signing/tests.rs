use alloy_primitives::{Address, B128, B256, address, b256};
use hypercurl_types::{
  Decimal, Utf8Bytes,
  exchange::{
    ApproveAgentAction, ApproveBuilderFeeAction, ExchangeAction, HyperliquidChain, MultiSigAction,
    MultiSigPayload, NoopAction, OrderAction, OrderType, OrderWire, ReserveRequestWeightAction,
    Signature, SignatureChainId, Tif, UsdClassTransferAction, UsdSendAction, Withdraw3Action,
  },
};
use serde::Deserialize;

use super::*;

const REQUEST_NONCE: u64 = 1_700_000_000_000;

fn withdrawal() -> ExchangeAction {
  ExchangeAction::Withdraw3(Withdraw3Action::new(
    HyperliquidChain::Mainnet,
    SignatureChainId::ARBITRUM_SEPOLIA,
    Address::ZERO,
    Decimal::ONE,
    REQUEST_NONCE,
  ))
}

#[test]
fn withdrawal_time_must_match_request_nonce() {
  let action = withdrawal();
  assert!(
    action
      .signing_hash(Network::Mainnet, REQUEST_NONCE, None, None)
      .is_ok()
  );
  assert!(
    action
      .signing_hash(Network::Mainnet, REQUEST_NONCE + 1, None, None)
      .is_err()
  );
}

#[test]
fn transfer_nonce_must_match_request_nonce() {
  let action = ExchangeAction::UsdClassTransfer(UsdClassTransferAction::new(
    HyperliquidChain::Testnet,
    SignatureChainId::ARBITRUM_MAINNET,
    Utf8Bytes::from_static("1"),
    true,
    REQUEST_NONCE,
  ));
  assert!(
    action
      .signing_hash(Network::Testnet, REQUEST_NONCE, None, None)
      .is_ok()
  );
  assert!(
    action
      .signing_hash(Network::Testnet, REQUEST_NONCE - 1, None, None)
      .is_err()
  );
}

#[test]
fn user_action_chain_must_match_the_selected_network() {
  let action = withdrawal();
  assert!(
    action
      .signing_hash(Network::Mainnet, REQUEST_NONCE, None, None)
      .is_ok()
  );
  assert!(
    action
      .signing_hash(Network::Testnet, REQUEST_NONCE, None, None)
      .is_err()
  );
}

#[test]
fn user_action_rejects_an_unsupported_expiry() {
  let action = withdrawal();
  assert!(
    action
      .signing_hash(Network::Mainnet, REQUEST_NONCE, None, None)
      .is_ok()
  );
  assert!(
    action
      .signing_hash(
        Network::Mainnet,
        REQUEST_NONCE,
        None,
        Some(REQUEST_NONCE + 30_000),
      )
      .is_err()
  );
}

#[test]
fn reservation_omits_only_an_unset_destination() {
  let addressed = ExchangeAction::ReserveRequestWeight(ReserveRequestWeightAction::new(
    10,
    Some(Address::repeat_byte(0x11)),
  ));
  assert_eq!(
    encode_action_msgpack(&addressed).unwrap().as_slice(),
    b"\x83\xa4type\xb4reserveRequestWeight\xa6weight\x0a\xabdestination\xd9\x2a0x1111111111111111111111111111111111111111"
  );
  assert_eq!(
    serde_json::to_value(addressed).unwrap()["destination"],
    "0x1111111111111111111111111111111111111111"
  );

  let own = ExchangeAction::ReserveRequestWeight(ReserveRequestWeightAction::new(10, None));
  assert_eq!(
    encode_action_msgpack(&own).unwrap().as_slice(),
    b"\x82\xa4type\xb4reserveRequestWeight\xa6weight\x0a"
  );
  assert_eq!(
    serde_json::to_value(own).unwrap(),
    serde_json::json!({"type": "reserveRequestWeight", "weight": 10})
  );
}

// Well-known Hardhat/Foundry test account #0 private key (public test vector only).
const TEST_PRIVATE_KEY_HEX: &str =
  "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
const TEST_ADDRESS: Address = address!("0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266");

#[test]
fn l1_msgpack_and_eip712_hashes_match_python_sdk_reference_vectors() {
  let order = OrderWire::new(
    0,
    true,
    "100.00".parse::<Decimal>().unwrap(),
    "0.010".parse::<Decimal>().unwrap(),
    false,
    OrderType::limit(Tif::Gtc),
  )
  .with_cloid(B128::repeat_byte(0x11));
  let action = ExchangeAction::Order(OrderAction::new(vec![order]));

  let nonce = 1_700_000_000_000_u64;
  let vault = address!("0x0000000000000000000000000000000000000001");
  let expires = 1_700_000_060_000_u64;

  let ah_plain = l1_action_hash(&action, nonce, None, None).unwrap();
  assert_eq!(
    ah_plain,
    b256!("0x82a192a5faf761ed81940eb784b406f6b9972d6c4d6b05342845bcb239f39823")
  );

  let ah_full = l1_action_hash(&action, nonce, Some(vault), Some(expires)).unwrap();
  assert_eq!(
    ah_full,
    b256!("0x7441759690b41970e5e97090529a26ceee56b90b16e742edd1bed231da80c77a")
  );

  assert_eq!(
    l1_domain_separator(),
    b256!("0xd79297fcdf2ffcd4ae223d01edaa2ba214ff8f401d7c9300d995d17c82aa4040")
  );

  let main_digest = action
    .signing_hash(Network::Mainnet, nonce, None, None)
    .unwrap();
  assert_eq!(
    main_digest,
    b256!("0x3acbb57eda4fdadc0cdaf08e7ef86554fd212fb2860f17c050b2c0c4d9dc516d")
  );

  let test_digest = action
    .signing_hash(Network::Testnet, nonce, Some(vault), Some(expires))
    .unwrap();
  assert_eq!(
    test_digest,
    b256!("0x18e7614eeab5f7c3c5b4b8b7027bcc8e7e3330b13a6bc0117d47fbcad29afdb3")
  );
}

#[test]
fn user_signed_eip712_digests_match_python_sdk_reference_vectors() {
  let usd_send = UsdSendAction::new(
    HyperliquidChain::Mainnet,
    SignatureChainId::ARBITRUM_MAINNET,
    address!("0x0000000000000000000000000000000000000001"),
    "12.50".parse().unwrap(),
    1_700_000_000_000,
  );
  assert_eq!(
    user_signed_signing_hash(&usd_send),
    b256!("0x3d9af7a0ac85a053f6eb5d94f2e58203c2eac17a6201d6822ab360a7162a83fa")
  );
  assert_eq!(
    ExchangeAction::UsdSend(usd_send)
      .signing_hash(Network::Mainnet, 1_700_000_000_000, None, None)
      .unwrap(),
    b256!("0x3d9af7a0ac85a053f6eb5d94f2e58203c2eac17a6201d6822ab360a7162a83fa")
  );

  let builder_fee = ApproveBuilderFeeAction::new(
    HyperliquidChain::Mainnet,
    SignatureChainId::ARBITRUM_MAINNET,
    address!("0x0000000000000000000000000000000000000002"),
    "0.001%",
    1_700_000_000_000,
  );
  assert_eq!(
    user_signed_signing_hash(&builder_fee),
    b256!("0x833a3c3b521686a065b815c821fbb216684b2c29dce8bdf89ba77f1e8b3c8562")
  );

  let approve_agent = ApproveAgentAction::new(
    HyperliquidChain::Testnet,
    SignatureChainId::ARBITRUM_SEPOLIA,
    address!("0x0000000000000000000000000000000000000003"),
    None,
    42,
  );
  assert_eq!(
    user_signed_signing_hash(&approve_agent),
    b256!("0xd02539e2846e722a9290ed80384cbdd6a69f7dc52d1c20111fa4032984a12fe6")
  );
  assert_eq!(
    ExchangeAction::ApproveAgent(approve_agent)
      .signing_hash(Network::Testnet, 42, None, None)
      .unwrap(),
    b256!("0xd02539e2846e722a9290ed80384cbdd6a69f7dc52d1c20111fa4032984a12fe6")
  );
}

#[test]
fn local_signer_signs_recovers_and_redacts_debug() {
  let signer = LocalSigner::from_hex_str(TEST_PRIVATE_KEY_HEX).unwrap();
  assert_eq!(signer.address(), TEST_ADDRESS);

  let debug = format!("{signer:?}");
  assert!(debug.contains("<redacted>"));
  assert!(!debug.contains("ac0974bec39a17e3"));

  let action = ExchangeAction::UsdSend(UsdSendAction::new(
    HyperliquidChain::Mainnet,
    SignatureChainId::ARBITRUM_MAINNET,
    address!("0x0000000000000000000000000000000000000001"),
    "12.5".parse().unwrap(),
    1_700_000_000_000,
  ));
  let digest = action
    .signing_hash(Network::Mainnet, 1_700_000_000_000, None, None)
    .unwrap();
  let signed = signer
    .sign_action(action, Network::Mainnet, 1_700_000_000_000, None, None)
    .unwrap();
  assert!(matches!(signed.signature().v(), 27 | 28));
  assert_eq!(
    recover_address(digest, signed.signature()).unwrap(),
    TEST_ADDRESS
  );

  assert!(LocalSigner::from_hex_str("not-hex").is_err());
  assert!(recover_address(digest, Signature::new(B256::ZERO, B256::ZERO, 99)).is_err());
}

fn decode_hex_bytes(hex: &str) -> Vec<u8> {
  let raw = hex.strip_prefix("0x").unwrap_or(hex).as_bytes();
  assert!(raw.len().is_multiple_of(2), "expected even hex length");
  let nibble = |b: u8| -> u8 {
    match b {
      b'0'..=b'9' => b - b'0',
      b'a'..=b'f' => b - b'a' + 10,
      b'A'..=b'F' => b - b'A' + 10,
      other => panic!("invalid hex byte {other}"),
    }
  };
  raw
    .as_chunks::<2>()
    .0
    .iter()
    .map(|pair| (nibble(pair[0]) << 4) | nibble(pair[1]))
    .collect()
}

#[derive(Debug, Deserialize)]
struct MultiSigFixtureFile {
  cases: Vec<MultiSigFixtureCase>,
}

#[derive(Debug, Deserialize)]
struct MultiSigFixtureCase {
  name: String,
  is_mainnet: bool,
  signature_chain_id: SignatureChainId,
  multi_sig_user: Address,
  outer_signer: Address,
  nonce: u64,
  vault_address: Option<Address>,
  expires_after: Option<u64>,
  signatures_padded: Vec<serde_json::Value>,
  signatures_wire: Vec<serde_json::Value>,
  msgpack_hex: String,
  multi_sig_action_hash: B256,
  outer_signature: Signature,
}

#[test]
fn signature_msgpack_uses_quantity_hex_and_round_trips() {
  let samples = [
    // One leading zero digit in both scalars.
    Signature::new(
      b256!("0x0a11111111111111111111111111111111111111111111111111111111111111"),
      b256!("0x0b22222222222222222222222222222222222222222222222222222222222222"),
      27,
    ),
    // Whole leading zero byte and zero scalar.
    Signature::new(
      b256!("0x00ab333333333333333333333333333333333333333333333333333333333333"),
      B256::ZERO,
      28,
    ),
    // No leading zero digits.
    Signature::new(
      b256!("0xab55555555555555555555555555555555555555555555555555555555555555"),
      b256!("0xcd66666666666666666666666666666666666666666666666666666666666666"),
      27,
    ),
  ];

  for sig in samples {
    let human_bytes = encode_action_msgpack(&sig).unwrap();
    let compact_bytes = rmp_serde::to_vec_named(&sig).unwrap();
    assert_eq!(
      human_bytes, compact_bytes,
      "Signature MessagePack bytes must be identical in human-readable and compact modes"
    );

    let decoded_compact: Signature = rmp_serde::from_slice(&compact_bytes).unwrap();
    assert_eq!(decoded_compact, sig);

    let mut de = rmp_serde::Deserializer::from_read_ref(&human_bytes).with_human_readable();
    let decoded_human = Signature::deserialize(&mut de).unwrap();
    assert_eq!(decoded_human, sig);
    assert_eq!(encode_action_msgpack(&decoded_human).unwrap(), human_bytes);
  }
}

#[test]
fn multi_sig_msgpack_and_hashes_match_python_sdk_fixture() {
  let raw = include_str!("../../tests/fixtures/multisig_msgpack.json");
  let fixture: MultiSigFixtureFile =
    serde_json::from_str(raw).expect("failed to parse multisig_msgpack.json");
  assert_eq!(fixture.cases.len(), 3);

  let signer = LocalSigner::from_hex_str(TEST_PRIVATE_KEY_HEX).unwrap();
  assert_eq!(signer.address(), TEST_ADDRESS);

  for case in &fixture.cases {
    let from_padded: Vec<Signature> = case
      .signatures_padded
      .iter()
      .map(|val| serde_json::from_value(val.clone()).unwrap())
      .collect();
    let from_wire: Vec<Signature> = case
      .signatures_wire
      .iter()
      .map(|val| serde_json::from_value(val.clone()).unwrap())
      .collect();
    assert_eq!(
      from_padded, from_wire,
      "case `{}` padded vs stripped signature decode mismatch",
      case.name
    );

    // Writing back must match the exact Python SDK wire JSON (leading zeros stripped).
    let rewritten_wire: Vec<serde_json::Value> = from_padded
      .iter()
      .map(|sig| serde_json::to_value(sig).unwrap())
      .collect();
    assert_eq!(
      rewritten_wire, case.signatures_wire,
      "case `{}` JSON wire serialization mismatch",
      case.name
    );

    let network = if case.is_mainnet {
      Network::Mainnet
    } else {
      Network::Testnet
    };
    let inner_action = ExchangeAction::Noop(NoopAction);

    // For SDK-signed cases, verify Rust's inner ECDSA signature matches Python SDK directly.
    if case.name.starts_with("sdk_signed_") {
      let inner_digest = multi_sig_l1_signing_hash(
        case.multi_sig_user,
        case.outer_signer,
        &inner_action,
        network,
        case.nonce,
        case.vault_address,
        case.expires_after,
      )
      .unwrap();
      let rust_inner_sig = signer.sign_digest(inner_digest).unwrap();
      assert_eq!(
        vec![rust_inner_sig],
        from_wire,
        "case `{}` inner ECDSA signature mismatch",
        case.name
      );
    }

    let action = MultiSigAction::new(
      case.signature_chain_id,
      from_wire,
      MultiSigPayload::new(case.multi_sig_user, case.outer_signer, inner_action),
    );

    // Exact MessagePack byte parity with `hyperliquid-python-sdk`'s `msgpack.packb`.
    let expected_msgpack = decode_hex_bytes(&case.msgpack_hex);
    let actual_msgpack = encode_action_msgpack(&action).unwrap();
    assert_eq!(
      actual_msgpack, expected_msgpack,
      "case `{}` MessagePack bytes mismatch",
      case.name
    );

    // Read MessagePack back into `MultiSigAction` and write it back identically.
    let mut de = rmp_serde::Deserializer::from_read_ref(&expected_msgpack).with_human_readable();
    let decoded = MultiSigAction::<ExchangeAction>::deserialize(&mut de).unwrap();
    assert_eq!(
      decoded, action,
      "case `{}` MessagePack decode mismatch",
      case.name
    );
    assert_eq!(
      encode_action_msgpack(&decoded).unwrap(),
      expected_msgpack,
      "case `{}` MessagePack round-trip mismatch",
      case.name
    );

    // Exact `multiSigActionHash` and outer `SendMultiSig` ECDSA signature parity.
    let actual_hash =
      l1_action_hash(&action, case.nonce, case.vault_address, case.expires_after).unwrap();
    assert_eq!(
      actual_hash, case.multi_sig_action_hash,
      "case `{}` multiSigActionHash mismatch",
      case.name
    );

    let signed = signer
      .sign_action(
        ExchangeAction::MultiSig(Box::new(action)),
        network,
        case.nonce,
        case.vault_address,
        case.expires_after,
      )
      .unwrap();
    assert_eq!(
      signed.signature(),
      case.outer_signature,
      "case `{}` outer SendMultiSig signature mismatch",
      case.name
    );
  }
}
