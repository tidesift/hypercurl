#![cfg(any(feature = "reqwest", feature = "ureq"))]

use std::{
  collections::BTreeSet,
  env, fs,
  path::{Component, Path, PathBuf},
};

use hypercurl::{
  http::ResponseData,
  info::{perps, prediction, spot},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Deserialize)]
struct Manifest {
  version: u8,
  cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
  name: String,
  network: String,
  model: String,
  shape: String,
  status: Option<u16>,
  baseline: String,
  file: String,
  request: Value,
}

// These paths are Option fields whose serializer omits a null input.
fn omitted_null(model: &str, path: &str) -> bool {
  let spot_meta = [
    "tokens[].evmContract",
    "tokens[].fullName",
    "tokens[].deployerLabel",
  ];
  let perp_meta = [
    "universe[].onlyIsolated",
    "universe[].isDelisted",
    "universe[].marginMode",
    "universe[].growthMode",
    "universe[].lastGrowthModeChangeTime",
    "universe[].lastFeeScaleChangeTime",
    "universe[].deployerFeeScale",
  ];
  match model {
    "spot_meta" => spot_meta.iter().any(|field| path == format!("$.{field}")),
    "spot_meta_contexts" => {
      spot_meta
        .iter()
        .any(|field| path == format!("$[0].{field}"))
        || path == "$[1][].midPx"
    }
    "perp_meta" => perp_meta.iter().any(|field| path == format!("$.{field}")),
    "perp_meta_contexts" | "perp_meta_contexts_optional" => {
      perp_meta
        .iter()
        .any(|field| path == format!("$[0].{field}"))
        || ["$[1][].midPx", "$[1][].premium", "$[1][].impactPxs"].contains(&path)
    }
    "perp_dexs" => [
      "$[].oracleUpdater",
      "$[].feeRecipient",
      "$[].deployerFeeScale",
    ]
    .contains(&path),
    "auction" => ["$.currentGas", "$.endGas"].contains(&path),
    "spot_deploy" => [
      "$.states[].fullName",
      "$.states[].maxSupply",
      "$.gasAuction.currentGas",
      "$.gasAuction.endGas",
    ]
    .contains(&path),
    "spot_clearing" => [
      "$.portfolioMarginEnabled",
      "$.portfolioMarginRatio",
      "$.evmEscrows",
      "$.tokenToPortfolioBorrowRatio",
      "$.tokenToPortfolioSupplyRatio",
      "$.tokenToAvailableAfterMaintenance",
      "$.balances[].spotHold",
      "$.balances[].ltv",
      "$.balances[].borrowed",
      "$.balances[].supplied",
    ]
    .contains(&path),
    "settled_outcome" => [
      "$.question",
      "$.spec.deployer",
      "$.spec.venue",
      "$.spec.deployerFeeScale",
      "$.spec.sideSpecs[].token",
    ]
    .contains(&path),
    "token_details" => [
      "$.midPx",
      "$.genesis",
      "$.deployer",
      "$.deployGas",
      "$.deployTime",
    ]
    .contains(&path),
    "outcome_meta" => [
      "$.outcomes[].deployer",
      "$.outcomes[].venue",
      "$.outcomes[].deployerFeeScale",
      "$.outcomes[].sideSpecs[].token",
    ]
    .contains(&path),
    "outcome_limits" => false,
    _ => false,
  }
}

fn describe(value: Option<&Value>) -> String {
  match value {
    None => "missing".into(),
    Some(Value::Null) => "null".into(),
    Some(Value::Bool(value)) => format!("boolean {value}"),
    Some(Value::Number(value)) => format!("number {value}"),
    Some(Value::String(value)) => {
      let prefix: String = value.chars().take(64).collect();
      format!("string {prefix:?} ({} characters)", value.chars().count())
    }
    Some(Value::Array(value)) => format!("array ({} items)", value.len()),
    Some(Value::Object(value)) => format!("object ({} fields)", value.len()),
  }
}

// Jiff formats these civil times canonically, removing trailing fractional zeros.
fn canonical_civil_time(model: &str, path: &str, expected: &str, actual: &str) -> bool {
  let prefix = match model {
    "perp_meta" => "$.universe[]",
    "perp_meta_contexts" | "perp_meta_contexts_optional" => "$[0].universe[]",
    _ => return false,
  };
  if path != format!("{prefix}.lastFeeScaleChangeTime")
    && path != format!("{prefix}.lastGrowthModeChangeTime")
  {
    return false;
  }
  let Some((seconds, fraction)) = expected.rsplit_once('.') else {
    return false;
  };
  if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
    return false;
  }
  let trimmed = fraction.trim_end_matches('0');
  if trimmed == fraction {
    return false;
  }
  let canonical = if trimmed.is_empty() {
    seconds.to_owned()
  } else {
    format!("{seconds}.{trimmed}")
  };
  if actual != canonical {
    return false;
  }
  match (
    expected.parse::<jiff::civil::DateTime>(),
    actual.parse::<jiff::civil::DateTime>(),
  ) {
    (Ok(left), Ok(right)) => left == right && right.to_string() == actual,
    _ => false,
  }
}

fn compare_wire(
  expected: &Value,
  actual: &Value,
  model: &str,
  shape: &str,
  pattern: &str,
  location: &str,
) -> Result<(), String> {
  match (expected, actual) {
    (Value::Object(left), Value::Object(right)) => {
      let keys: BTreeSet<_> = left.keys().chain(right.keys()).collect();
      for key in keys {
        let next_pattern = format!("{pattern}.{key}");
        let next_location = format!("{location}.{key}");
        match (left.get(key), right.get(key)) {
          (Some(a), Some(b)) => compare_wire(a, b, model, shape, &next_pattern, &next_location)?,
          (Some(Value::Null), None) if omitted_null(model, &next_pattern) => {}
          (a, b) => {
            return Err(format!(
              "{next_location}: expected {}, got {}",
              describe(a),
              describe(b)
            ));
          }
        }
      }
      Ok(())
    }
    (Value::Array(left), Value::Array(right)) => {
      if left.len() != right.len() {
        return Err(format!(
          "{location}: expected array length {}, got {}",
          left.len(),
          right.len()
        ));
      }
      for (index, (a, b)) in left.iter().zip(right).enumerate() {
        let next_pattern = if pattern == "$" && shape == "meta_contexts" {
          format!("$[{index}]")
        } else {
          format!("{pattern}[]")
        };
        compare_wire(
          a,
          b,
          model,
          shape,
          &next_pattern,
          &format!("{location}[{index}]"),
        )?;
      }
      Ok(())
    }
    (Value::String(left), Value::String(right))
      if canonical_civil_time(model, pattern, left, right) =>
    {
      Ok(())
    }
    _ if expected == actual => Ok(()),
    _ => Err(format!(
      "{location}: expected {}, got {}",
      describe(Some(expected)),
      describe(Some(actual))
    )),
  }
}

fn assert_shape(value: &Value, case: &Case) {
  let valid = match case.shape.as_str() {
    "object" => value.as_object().is_some_and(|object| !object.is_empty()),
    "array" => value.is_array(),
    "meta_contexts" => value.as_array().is_some_and(|array| {
      array.len() == 2
        && array[0]
          .as_object()
          .is_some_and(|object| !object.is_empty())
        && array[1].is_array()
    }),
    "perp_dexs" => value.as_array().is_some_and(|array| {
      array.len() > 1 && array[0].is_null() && array[1..].iter().all(Value::is_object)
    }),
    "null" => value.is_null(),
    other => panic!("{}: unknown shape {other}", case.name),
  };
  assert!(valid, "{}: unexpected {} root shape", case.name, case.shape);
}

fn replay<T>(raw: &[u8], case: &Case, expected: &Value)
where
  T: for<'de> Deserialize<'de> + Serialize,
{
  let decoded: T = serde_json::from_slice(raw)
    .unwrap_or_else(|error| panic!("{}: decode failed: {error}", case.name));
  let encoded = serde_json::to_vec(&decoded)
    .unwrap_or_else(|error| panic!("{}: encode failed: {error}", case.name));
  let actual: Value = serde_json::from_slice(&encoded).unwrap();
  compare_wire(expected, &actual, &case.model, &case.shape, "$", "$")
    .unwrap_or_else(|error| panic!("{}: wire mismatch: {error}", case.name));
  let decoded_again: T = serde_json::from_slice(&encoded)
    .unwrap_or_else(|error| panic!("{}: re-decode failed: {error}", case.name));
  let encoded_again: Value =
    serde_json::from_slice(&serde_json::to_vec(&decoded_again).unwrap()).unwrap();
  compare_wire(&actual, &encoded_again, "", &case.shape, "$", "$")
    .unwrap_or_else(|error| panic!("{}: serialization is not stable: {error}", case.name));
}

#[test]
fn fixture_roundtrip() {
  let manifest: Manifest =
    serde_json::from_str(include_str!("../../tests/fixtures/manifest.json")).unwrap();
  assert_eq!(manifest.version, 1);
  assert!(!manifest.cases.is_empty());
  let root = env::var_os("HYPERCURL_FIXTURE_DIR")
    .map(PathBuf::from)
    .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures"));
  let mut names = BTreeSet::new();
  let mut files = BTreeSet::new();
  let mut request_types = BTreeSet::new();
  let mut network_types = BTreeSet::new();
  for case in &manifest.cases {
    assert!(names.insert(&case.name), "duplicate case: {}", case.name);
    assert!(files.insert(&case.file), "duplicate fixture: {}", case.file);
    assert!(["mainnet", "testnet"].contains(&case.network.as_str()));
    assert!(["full", "sampled"].contains(&case.baseline.as_str()));
    assert!(
      case.status.is_none()
        || case.status == Some(200)
        || (case.status == Some(500) && case.shape == "null"),
      "{}: invalid expected status",
      case.name
    );
    assert!(
      Path::new(&case.file)
        .components()
        .all(|part| matches!(part, Component::Normal(_))),
      "invalid fixture path: {}",
      case.file
    );
    let request_type = case.request["type"].as_str().expect("request type");
    request_types.insert(request_type);
    if case.status.unwrap_or(200) == 200 && case.shape != "null" {
      network_types.insert((case.network.as_str(), request_type));
    }
    let raw = fs::read(root.join(&case.file))
      .unwrap_or_else(|error| panic!("{}: cannot read {}: {error}", case.name, case.file));
    let expected: Value = serde_json::from_slice(&raw)
      .unwrap_or_else(|error| panic!("{}: invalid JSON: {error}", case.name));
    assert_shape(&expected, case);
    match (case.model.as_str(), request_type) {
      ("spot_meta", "spotMeta") => replay::<ResponseData<spot::Meta>>(&raw, case, &expected),
      ("spot_meta_contexts", "spotMetaAndAssetCtxs") => {
        replay::<ResponseData<spot::MetaAndAssetContexts>>(&raw, case, &expected)
      }
      ("perp_meta", "meta") => replay::<ResponseData<perps::Meta>>(&raw, case, &expected),
      ("perp_meta_contexts", "metaAndAssetCtxs") => {
        replay::<ResponseData<perps::MetaAndAssetContexts>>(&raw, case, &expected)
      }
      ("perp_meta_contexts_optional", "metaAndAssetCtxs") => {
        replay::<ResponseData<Option<perps::MetaAndAssetContexts>>>(&raw, case, &expected)
      }
      ("perp_dexs", "perpDexs") => replay::<ResponseData<Vec<perps::Dex>>>(&raw, case, &expected),
      ("auction", "perpDeployAuctionStatus" | "spotPairDeployAuctionStatus") => {
        replay::<ResponseData<spot::PairDeployAuctionStatus>>(&raw, case, &expected)
      }
      ("spot_deploy", "spotDeployState") => {
        replay::<ResponseData<spot::DeployState>>(&raw, case, &expected)
      }
      ("spot_clearing", "spotClearinghouseState") => {
        replay::<ResponseData<spot::ClearinghouseState>>(&raw, case, &expected)
      }
      ("settled_outcome", "settledOutcome") => {
        replay::<ResponseData<Option<prediction::SettledOutcome>>>(&raw, case, &expected)
      }
      ("outcome_meta", "outcomeMeta") => {
        replay::<ResponseData<prediction::OutcomeMeta>>(&raw, case, &expected)
      }
      ("outcome_limits", "outcomeDeployerLimits") => {
        replay::<ResponseData<Option<prediction::OutcomeDeployerLimits>>>(&raw, case, &expected)
      }
      ("token_details", "tokenDetails") => {
        replay::<ResponseData<Option<spot::TokenDetails>>>(&raw, case, &expected)
      }
      // Testnet baseline: full https://api.hyperliquid-testnet.xyz/info response, 2026-11-29.
      ("outcome_templates", "outcomeTemplates") => {
        replay::<ResponseData<Vec<prediction::OutcomeTemplate>>>(&raw, case, &expected)
      }
      _ => panic!("{}: model/request mismatch", case.name),
    }
  }
  assert_eq!(
    request_types,
    BTreeSet::from([
      "spotMeta",
      "spotMetaAndAssetCtxs",
      "meta",
      "metaAndAssetCtxs",
      "perpDexs",
      "perpDeployAuctionStatus",
      "spotPairDeployAuctionStatus",
      "spotDeployState",
      "spotClearinghouseState",
      "settledOutcome",
      "outcomeDeployerLimits",
      "outcomeMeta",
      "tokenDetails",
      "outcomeTemplates",
    ])
  );
  for request_type in request_types {
    for network in ["mainnet", "testnet"] {
      assert!(
        network_types.contains(&(network, request_type)),
        "{network}: no successful typed fixture for {request_type}"
      );
    }
  }
}

#[test]
fn empty_outcome_templates_response_round_trips() {
  let templates: ResponseData<Vec<prediction::OutcomeTemplate>> =
    serde_json::from_str("[]").unwrap();
  assert!(templates.as_inner().is_empty());
  assert_eq!(serde_json::to_string(&templates).unwrap(), "[]");
}

#[test]
fn mainnet_fixtures_cover_token_account_outcome_and_dex_branches() {
  fn token(raw: &[u8]) -> spot::TokenDetails {
    serde_json::from_slice::<ResponseData<Option<spot::TokenDetails>>>(raw)
      .unwrap()
      .into_inner()
      .unwrap()
  }
  let usdc = token(include_bytes!(
    "../../tests/fixtures/mainnet/token_details_usdc.json"
  ));
  let purr = token(include_bytes!(
    "../../tests/fixtures/mainnet/token_details_purr.json"
  ));
  let hfun = token(include_bytes!(
    "../../tests/fixtures/mainnet/token_details_hfun.json"
  ));
  let ubtc = token(include_bytes!(
    "../../tests/fixtures/mainnet/token_details_ubtc.json"
  ));
  assert_eq!(usdc.name_ref(), "USDC");
  assert!(usdc.genesis().is_none() && usdc.deploy_gas().is_none());
  assert_eq!(purr.name_ref(), "PURR");
  assert!(purr.genesis().is_none() && purr.deployer().is_none() && purr.deploy_time().is_none());
  assert_eq!(
    purr.deploy_gas().map(ToString::to_string).as_deref(),
    Some("0.0")
  );
  assert_eq!(hfun.name_ref(), "HFUN");
  assert!(hfun.genesis().is_some() && hfun.deployer().is_some() && hfun.deploy_time().is_some());
  assert_eq!(
    hfun.deploy_gas().map(ToString::to_string).as_deref(),
    Some("0.0")
  );
  assert_eq!(ubtc.name_ref(), "UBTC");
  assert!(ubtc.genesis().is_some() && ubtc.deployer().is_some() && ubtc.deploy_time().is_some());
  assert_eq!(
    ubtc.deploy_gas().map(ToString::to_string).as_deref(),
    Some("263397.569889")
  );

  let deploy: spot::DeployState = serde_json::from_slice(include_bytes!(
    "../../tests/fixtures/mainnet/spot_deploy_ubtc.json"
  ))
  .unwrap();
  let clearing: spot::ClearinghouseState = serde_json::from_slice(include_bytes!(
    "../../tests/fixtures/mainnet/spot_clearing_ubtc.json"
  ))
  .unwrap();
  assert!(!deploy.token_states_ref().is_empty());
  assert_eq!(deploy.token_states().len(), deploy.token_states_ref().len());
  assert!(!clearing.balances_ref().is_empty());

  let settled: prediction::SettledOutcome = serde_json::from_slice(include_bytes!(
    "../../tests/fixtures/mainnet/raw/settledOutcome.json"
  ))
  .unwrap();
  assert!(matches!(
    settled.parent_question().unwrap().question(),
    prediction::QuestionIdentifier::Settled(_)
  ));
  let standalone: prediction::SettledOutcome = serde_json::from_slice(include_bytes!(
    "../../tests/fixtures/mainnet/settled_outcome_10970.json"
  ))
  .unwrap();
  assert!(standalone.parent_question().is_none());
  let missing: Option<prediction::SettledOutcome> = serde_json::from_slice(include_bytes!(
    "../../tests/fixtures/mainnet/settled_outcome_missing.json"
  ))
  .unwrap();
  assert!(missing.is_none());

  let dex: Option<perps::MetaAndAssetContexts> = serde_json::from_slice(include_bytes!(
    "../../tests/fixtures/mainnet/perp_meta_contexts_xyz.json"
  ))
  .unwrap();
  let missing_dex: Option<perps::MetaAndAssetContexts> = serde_json::from_slice(include_bytes!(
    "../../tests/fixtures/mainnet/perp_meta_contexts_invalid.json"
  ))
  .unwrap();
  assert!(dex.is_some() && missing_dex.is_none());
}

#[test]
fn wire_comparison_only_allows_known_optional_nulls() {
  use serde_json::json;
  let compare =
    |left: Value, right: Value| compare_wire(&left, &right, "token_details", "object", "$", "$");
  assert!(compare(json!({"deployGas": null}), json!({})).is_ok());
  assert!(compare(json!({}), json!({"deployGas": null})).is_err());
  assert!(compare(json!({"deployGas": "0.0"}), json!({})).is_err());
  let clearing =
    |left: Value, right: Value| compare_wire(&left, &right, "spot_clearing", "object", "$", "$");
  assert!(clearing(json!({"evmEscrows": null}), json!({})).is_ok());
  assert!(clearing(json!({}), json!({"evmEscrows": null})).is_err());
  assert!(compare(json!({"other": null}), json!({})).is_err());
  assert!(compare(json!({"amount": "1.0"}), json!({"amount": 1.0})).is_err());
  assert!(compare(json!({"array": [1, 2]}), json!({"array": [2, 1]})).is_err());
  assert!(compare(json!({"array": [null]}), json!({"array": []})).is_err());

  let time = |left: &str, right: &str, path: &str| {
    compare_wire(
      &json!(left),
      &json!(right),
      "perp_meta",
      "object",
      path,
      path,
    )
  };
  let field = "$.universe[].lastFeeScaleChangeTime";
  let growth = "$[0].universe[].lastGrowthModeChangeTime";
  assert!(
    compare_wire(
      &json!("2026-02-01T17:33:54.214113650"),
      &json!("2026-02-01T17:33:54.21411365"),
      "perp_meta_contexts_optional",
      "meta_contexts",
      growth,
      growth,
    )
    .is_ok()
  );
  assert!(time("2026-02-31T17:33:54.50", "2026-02-31T17:33:54.5", field).is_err());
  assert!(
    time(
      "2026-02-01T17:33:54.214113650",
      "2026-02-01T17:33:54.21411365",
      field
    )
    .is_ok()
  );
  assert!(time("2026-02-01T17:33:54.000", "2026-02-01T17:33:54", field).is_ok());
  assert!(
    time(
      "2026-02-01T17:33:54.214113651",
      "2026-02-01T17:33:54.21411365",
      field
    )
    .is_err()
  );
  assert!(
    time(
      "2026-02-01T17:33:54.214113650",
      "2026-02-01T17:33:54.21411365",
      "$.universe[].name"
    )
    .is_err()
  );
  assert!(
    time(
      "2026-02-01T17:33:54.21411365",
      "2026-02-01T17:33:54.214113650",
      field
    )
    .is_err()
  );
  assert!(
    time(
      "2026-02-01T17:33:54.214113650Z",
      "2026-02-01T17:33:54.21411365Z",
      field
    )
    .is_err()
  );
}
