#![cfg(feature = "serde")]

use alloy_primitives::Address;
use hypercurl::{
  Decimal,
  info::{
    SizeDecimals,
    spot::{TokenDetails, TokenIndex, WeiDecimals},
  },
};
use serde_json::{Value, json};

fn parse_details(raw: &str) -> TokenDetails {
  serde_json::from_str(raw).unwrap()
}

#[test]
fn carsea_details_preserve_genesis_tuples_and_deploy_gas() {
  let raw = include_str!("../../tests/fixtures/testnet/token_details_carsea.json");
  let details = parse_details(raw);
  assert_eq!(details.name_ref(), "CARSEA");
  assert_eq!(details.size_decimals(), SizeDecimals::new(0));
  assert_eq!(details.wei_decimals(), WeiDecimals::new(5));
  assert_eq!(
    details.mark_price(),
    &"0.00002701".parse::<Decimal>().unwrap()
  );
  let deployer: Address = "0xfe636473dcb6d86bbbb6165dd4b080c2f0decc31"
    .parse()
    .unwrap();
  assert_eq!(details.deployer(), Some(&deployer));
  assert_eq!(
    details.deploy_gas(),
    Some(&"1718.332065".parse::<Decimal>().unwrap())
  );
  assert_eq!(
    details.deploy_time().unwrap().to_string(),
    "2024-07-06T20:00:48.846Z"
  );
  let genesis = details.genesis().unwrap();
  let users = genesis.user_balances_ref();
  assert_eq!(users.len(), 2);
  assert_eq!(users[0].address(), &deployer);
  assert_eq!(
    users[0].balance(),
    &"69420000.0".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    users[1].address(),
    &"0xffffffffffffffffffffffffffffffffffffffff"
      .parse::<Address>()
      .unwrap()
  );
  assert_eq!(
    users[1].balance(),
    &"277680000.0".parse::<Decimal>().unwrap()
  );
  let tokens = genesis.existing_token_balances_ref();
  assert_eq!(tokens.len(), 2);
  assert_eq!(
    (tokens[0].token(), tokens[0].balance()),
    (
      TokenIndex::new(1),
      &"69420000.0".parse::<Decimal>().unwrap()
    )
  );
  assert_eq!(
    (tokens[1].token(), tokens[1].balance()),
    (
      TokenIndex::new(2),
      &"277680000.0".parse::<Decimal>().unwrap()
    )
  );
  assert!(genesis.blacklist_users_ref().is_empty());
  assert_eq!(
    details.non_circulating_user_balances_ref()[0].balance(),
    &"1079.21534".parse::<Decimal>().unwrap()
  );

  let captured: Value = serde_json::from_str(raw).unwrap();
  let encoded = serde_json::to_value(details).unwrap();
  assert_eq!(encoded["genesis"], captured["genesis"]);
  assert_eq!(encoded["totalSupply"], "694195051.3731900454");
  assert_eq!(encoded["midPx"], "0.00002697");
  assert_eq!(encoded["deployGas"], "1718.332065");
  assert_eq!(encoded["deployTime"], "2024-07-06T20:00:48.846");
}

#[test]
fn purr_and_usdc_distinguish_zero_deploy_gas_from_absence() {
  for (raw, name, size, wei, gas) in [
    (
      include_str!("../../tests/fixtures/testnet/token_details_purr.json"),
      "PURR",
      0,
      5,
      Some("0.0"),
    ),
    (
      include_str!("../../tests/fixtures/testnet/token_details_usdc.json"),
      "USDC",
      8,
      0,
      None,
    ),
  ] {
    let details = parse_details(raw);
    assert_eq!(details.name_ref(), name);
    assert_eq!(details.size_decimals(), SizeDecimals::new(size));
    assert_eq!(details.wei_decimals(), WeiDecimals::new(wei));
    assert!(details.genesis().is_none());
    assert!(details.deployer().is_none());
    assert!(details.deploy_time().is_none());
    assert_eq!(
      details.deploy_gas().map(ToString::to_string).as_deref(),
      gas
    );
    let encoded = serde_json::to_value(details).unwrap();
    match gas {
      Some(value) => assert_eq!(encoded.get("deployGas"), Some(&json!(value))),
      None => assert!(encoded.get("deployGas").is_none()),
    }
  }
}
