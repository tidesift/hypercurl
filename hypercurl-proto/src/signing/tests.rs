use alloy_primitives::{Address, B128, B256, address, b256};
use hypercurl_types::{
  Decimal,
  exchange::{
    ApproveAgentAction, ApproveBuilderFeeAction, ExchangeAction, HyperliquidChain, OrderAction,
    OrderType, OrderWire, SignatureChainId, Tif, UsdSendAction,
  },
};

use super::*;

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
