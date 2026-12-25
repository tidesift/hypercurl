//! Offline regression guard verifying:
//! 1. Every concrete `HttpOperation` in `hypercurl-proto` (all 69) is classified into exactly one
//!    of five disjoint buckets — Read (`READ_HTTP_OPS`), Do and undo (`DO_AND_UNDO_HTTP_OPS`),
//!    Pay a little (`PAY_A_LITTLE_HTTP_OPS`), Refused on purpose (`REFUSED_ON_PURPOSE_HTTP_OPS`),
//!    or Left out with a non-empty reason (`LEFT_OUT_HTTP_OPS`) — and referenced in the matching
//!    live test file (`tests/live_wire.rs` or `tests/exchange_testnet_live.rs`).
//! 2. Every `ExchangeAction` variant in `hypercurl-types/src/exchange/mod.rs` (all 61) is
//!    classified into exactly one of five disjoint buckets — Do and undo (`DO_AND_UNDO_ACTIONS`),
//!    Pay a little (`PAY_A_LITTLE_ACTIONS`), Refused on purpose with ephemeral key only
//!    (`REFUSED_EPHEMERAL_ONLY_ACTIONS`), Refused on purpose with benign nonexistent targets
//!    (`REFUSED_AGENT_ACTIONS`), or Left out with a non-empty reason (`LEFT_OUT_ACTIONS`) — and
//!    referenced in the matching test functions of `tests/exchange_testnet_live.rs`.
//! 3. Ephemeral-only isolation: none of the 28 `REFUSED_EPHEMERAL_ONLY_ACTIONS` variants (nor
//!    their builder helper) may ever be referenced inside any `tier2_*` CI-agent-key test function.

#![cfg(not(miri))]

use std::{
  collections::{BTreeMap, BTreeSet},
  fs,
  path::{Path, PathBuf},
};

/// Public read `HttpOperation`s exercised in `tests/live_wire.rs` (all 67).
const READ_HTTP_OPS: &[&str] = &[
  "ActiveAssetData",
  "AllBorrowLendReserveStates",
  "AllMids",
  "AllMidsWithDex",
  "AllPerpMetas",
  "ApprovedBuilders",
  "BlockDetails",
  "BorrowLendReserveState",
  "BorrowLendUserState",
  "CandleSnapshot",
  "ClearinghouseState",
  "Delegations",
  "DelegatorHistory",
  "DelegatorRewards",
  "DelegatorSummary",
  "FrontendOpenOrders",
  "FundingHistory",
  "HistoricalOrders",
  "IsVip",
  "L2Book",
  "MaxBuilderFee",
  "Meta",
  "MetaAndAssetCtxs",
  "MetaAndAssetCtxsWithDex",
  "MetaWithDex",
  "OpenOrders",
  "OrderStatus",
  "OutcomeDeployerLimits",
  "OutcomeMeta",
  "OutcomeTemplates",
  "PerpAnnotation",
  "PerpCategories",
  "PerpConciseAnnotations",
  "PerpDeployAuctionStatus",
  "PerpDexLimits",
  "PerpDexStatus",
  "PerpDexs",
  "PerpsAtOpenInterestCap",
  "PerpsAtOpenInterestCapWithDex",
  "Portfolio",
  "PredictedFundings",
  "RawExplorerOp",
  "RawInfoOp",
  "Referral",
  "SettledOutcome",
  "SpotClearinghouseState",
  "SpotDeployState",
  "SpotMeta",
  "SpotMetaAndAssetCtxs",
  "SpotPairDeployAuctionStatus",
  "SubAccounts",
  "TokenDetails",
  "TxDetails",
  "UserAbstraction",
  "UserDetails",
  "UserDexAbstraction",
  "UserFees",
  "UserFills",
  "UserFillsByTime",
  "UserFunding",
  "UserNonFundingLedgerUpdates",
  "UserRateLimit",
  "UserRole",
  "UserStarState",
  "UserTwapSliceFills",
  "UserVaultEquities",
  "VaultDetails",
];

/// Mutating `/exchange` `HttpOperation` wrappers exercised live in `tests/exchange_testnet_live.rs`
/// (and never called in `tests/live_wire.rs`).
const DO_AND_UNDO_HTTP_OPS: &[&str] = &["ExchangeOp", "RawExchangeOp"];

/// `HttpOperation`s that spend a small bounded amount on Testnet.
const PAY_A_LITTLE_HTTP_OPS: &[&str] = &[];

/// `HttpOperation`s exercised solely by expected-refusal probes.
const REFUSED_ON_PURPOSE_HTTP_OPS: &[&str] = &[];

/// `HttpOperation`s intentionally left out, each with a non-empty justification.
const LEFT_OUT_HTTP_OPS: &[(&str, &str)] = &[];

/// `ExchangeAction` variants exercised via reversible do-and-undo flows in Tier 2 (11 variants).
const DO_AND_UNDO_ACTIONS: &[&str] = &[
  "BatchModify",
  "Cancel",
  "CancelByCloid",
  "EvmUserModify",
  "Modify",
  "Noop",
  "ScheduleCancel",
  "SetDisplayName",
  "SpotUser",
  "TwapCancel",
  "UpdateLeverage",
];

/// `ExchangeAction` variants that spend a tiny bounded amount (`<< 1.0 USDC` total) in Tier 2
/// when account balance >= 100 USDC (4 variants).
const PAY_A_LITTLE_ACTIONS: &[&str] = &[
  "Order",
  "ReserveRequestWeight",
  "TwapOrder",
  "UpdateIsolatedMargin",
];

/// `ExchangeAction` variants that MUST ONLY ever be signed with an ephemeral unfunded key in
/// Tier 1 (18 user-signed EIP-712 master-only actions + 10 irreversible/high-cost/one-way L1
/// actions = 28 variants). NEVER allowed inside any `tier2_*` CI-agent-key function.
const REFUSED_EPHEMERAL_ONLY_ACTIONS: &[&str] = &[
  "AgentEnableDexAbstraction",
  "AgentSendAsset",
  "AgentSetAbstraction",
  "ApproveAgent",
  "ApproveBuilderFee",
  "CDeposit",
  "CDeposit2",
  "CWithdraw",
  "ClaimRewards",
  "ConvertToMultiSigUser",
  "CreateSubAccount",
  "CreateVault",
  "GossipPriorityBid",
  "LinkStakingUser",
  "MultiSig",
  "RegisterReferrer",
  "SendAsset",
  "SendToEvmWithData",
  "SetReferrer",
  "SpotSend",
  "StakingLinkDisableTradingUser",
  "TokenDelegate",
  "UsdClassTransfer",
  "UsdSend",
  "UserDexAbstraction",
  "UserPortfolioMargin",
  "UserSetAbstraction",
  "Withdraw3",
];

/// Benign nonexistent-target / non-validator / non-deployer / flat-market L1 `ExchangeAction`
/// variants probed for refusal in both Tier 1 (ephemeral key) and Tier 2 (CI agent key) (18).
const REFUSED_AGENT_ACTIONS: &[&str] = &[
  "AuthorizeAqav2Role",
  "BorrowLend",
  "CSignerAction",
  "CValidatorAction",
  "FinalizeEvmContract",
  "Hip3LiquidatorTransfer",
  "PerpDeploy",
  "SpotDeploy",
  "SubAccountModify",
  "SubAccountSpotTransfer",
  "SubAccountTransfer",
  "TopUpIsolatedOnlyMargin",
  "TrailingStop",
  "UserOutcome",
  "ValidatorL1Stream",
  "VaultDistribute",
  "VaultModify",
  "VaultTransfer",
];

/// `ExchangeAction` variants intentionally left out, each with a non-empty justification.
const LEFT_OUT_ACTIONS: &[(&str, &str)] = &[];

#[derive(Debug, PartialEq, Eq)]
enum Tok {
  Ident(String),
  Punct(char),
}

fn is_ident_start(b: u8) -> bool {
  b.is_ascii_alphabetic() || b == b'_'
}

fn is_ident_continue(b: u8) -> bool {
  b.is_ascii_alphanumeric() || b == b'_'
}

/// Tokenizes Rust source into identifiers and single-character punctuation while stripping line
/// comments, nested block comments, normal/byte/raw string literals, and char literals.
fn tokenize(src: &str) -> Vec<Tok> {
  let bytes = src.as_bytes();
  let mut out = Vec::new();
  let mut i = 0usize;

  while i < bytes.len() {
    let b = bytes[i];

    if b.is_ascii_whitespace() {
      i += 1;
      continue;
    }

    // Line comment
    if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
      i += 2;
      while i < bytes.len() && bytes[i] != b'\n' {
        i += 1;
      }
      continue;
    }

    // Nested block comment
    if b == b'/' && bytes.get(i + 1) == Some(&b'*') {
      i += 2;
      let mut depth = 1usize;
      while i < bytes.len() && depth > 0 {
        if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
          depth += 1;
          i += 2;
        } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
          depth -= 1;
          i += 2;
        } else {
          i += 1;
        }
      }
      continue;
    }

    // Raw string literal: r"...", r#"..."#, br#"..."#, cr#"..."#
    if let Some(after_raw) = try_skip_raw_string(bytes, i) {
      i = after_raw;
      continue;
    }

    // Byte / C string literal: b"...", c"..."
    if matches!(b, b'b' | b'c') && bytes.get(i + 1) == Some(&b'"') {
      i = skip_quoted_string(bytes, i + 1);
      continue;
    }

    // Normal string literal
    if b == b'"' {
      i = skip_quoted_string(bytes, i);
      continue;
    }

    // Byte char literal: b'...'
    if b == b'b' && bytes.get(i + 1) == Some(&b'\'') {
      i = skip_char_literal(src, i + 1);
      continue;
    }

    // Char literal vs lifetime ('a)
    if b == b'\'' {
      if let Some(after_char) = try_skip_char_literal(src, i) {
        i = after_char;
      } else {
        out.push(Tok::Punct('\''));
        i += 1;
      }
      continue;
    }

    // Identifier
    if is_ident_start(b) {
      let start = i;
      i += 1;
      while i < bytes.len() && is_ident_continue(bytes[i]) {
        i += 1;
      }
      out.push(Tok::Ident(src[start..i].to_owned()));
      continue;
    }

    // Non-ASCII character
    if !b.is_ascii() {
      if let Some(ch) = src[i..].chars().next() {
        i += ch.len_utf8();
      } else {
        i += 1;
      }
      continue;
    }

    out.push(Tok::Punct(char::from(b)));
    i += 1;
  }

  out
}

fn try_skip_raw_string(bytes: &[u8], start: usize) -> Option<usize> {
  let r_pos = match bytes[start] {
    b'r' => start,
    b'b' | b'c' if bytes.get(start + 1) == Some(&b'r') => start + 1,
    _ => return None,
  };
  let mut j = r_pos + 1;
  while bytes.get(j) == Some(&b'#') {
    j += 1;
  }
  if bytes.get(j) != Some(&b'"') {
    return None;
  }
  let hashes = j - (r_pos + 1);
  j += 1;
  while j < bytes.len() {
    if bytes[j] == b'"' {
      let mut matched = 0usize;
      while matched < hashes && bytes.get(j + 1 + matched) == Some(&b'#') {
        matched += 1;
      }
      if matched == hashes {
        return Some(j + 1 + hashes);
      }
    }
    j += 1;
  }
  Some(bytes.len())
}

fn skip_quoted_string(bytes: &[u8], quote_pos: usize) -> usize {
  let mut i = quote_pos + 1;
  while i < bytes.len() {
    if bytes[i] == b'\\' {
      i = (i + 2).min(bytes.len());
    } else if bytes[i] == b'"' {
      return i + 1;
    } else {
      i += 1;
    }
  }
  bytes.len()
}

fn try_skip_char_literal(src: &str, quote_pos: usize) -> Option<usize> {
  let bytes = src.as_bytes();
  let next = *bytes.get(quote_pos + 1)?;
  if next == b'\\' {
    return Some(skip_char_literal(src, quote_pos));
  }
  let ch = src[quote_pos + 1..].chars().next()?;
  let closing = quote_pos + 1 + ch.len_utf8();
  if bytes.get(closing) == Some(&b'\'') {
    Some(closing + 1)
  } else {
    None
  }
}

fn skip_char_literal(src: &str, quote_pos: usize) -> usize {
  let bytes = src.as_bytes();
  let mut i = quote_pos + 1;
  while i < bytes.len() {
    if bytes[i] == b'\\' {
      i = (i + 2).min(bytes.len());
    } else if bytes[i] == b'\'' {
      return i + 1;
    } else {
      i += 1;
    }
  }
  bytes.len()
}

/// Skips balanced angle brackets `< ... >` starting at `tokens[idx] == Tok::Punct('<')`.
fn skip_angle_brackets(tokens: &[Tok], start: usize) -> Option<usize> {
  if tokens.get(start) != Some(&Tok::Punct('<')) {
    return None;
  }
  let mut depth = 1usize;
  let mut i = start + 1;
  while i < tokens.len() && depth > 0 {
    match tokens[i] {
      Tok::Punct('<') => depth += 1,
      Tok::Punct('>') => depth -= 1,
      _ => {}
    }
    i += 1;
  }
  (depth == 0).then_some(i)
}

/// Skips balanced delimiters `( ... )`, `[ ... ]`, or `{ ... }`.
fn skip_balanced(tokens: &[Tok], start: usize, open: char, close: char) -> usize {
  if tokens.get(start) != Some(&Tok::Punct(open)) {
    return start;
  }
  let mut depth = 1usize;
  let mut i = start + 1;
  while i < tokens.len() && depth > 0 {
    if tokens[i] == Tok::Punct(open) {
      depth += 1;
    } else if tokens[i] == Tok::Punct(close) {
      depth -= 1;
    }
    i += 1;
  }
  i
}

/// Extracts all concrete `HttpOperation` implementations from Rust source.
fn extract_concrete_http_operations(src: &str) -> Vec<String> {
  let tokens = tokenize(src);
  let mut ops = Vec::new();
  let mut i = 0usize;

  while i < tokens.len() {
    // 1. Macro invocations defining info operations: `static_info_op! { ... pub struct Name ... }`
    if matches!(
      &tokens[i],
      Tok::Ident(id) if matches!(id.as_str(), "static_info_op" | "str_info_op" | "user_info_op")
    ) && tokens.get(i + 1) == Some(&Tok::Punct('!'))
      && tokens.get(i + 2) == Some(&Tok::Punct('{'))
    {
      let mut depth = 1usize;
      let mut k = i + 3;
      while k < tokens.len() && depth > 0 {
        match &tokens[k] {
          Tok::Punct('{') => depth += 1,
          Tok::Punct('}') => depth -= 1,
          Tok::Ident(id)
            if depth == 1
              && id == "pub"
              && matches!(tokens.get(k + 1), Some(Tok::Ident(s)) if s == "struct") =>
          {
            if let Some(Tok::Ident(op_name)) = tokens.get(k + 2) {
              ops.push(op_name.clone());
              k += 3;
              continue;
            }
          }
          _ => {}
        }
        k += 1;
      }
      i = k;
      continue;
    }

    // 2. Direct or generic `impl [<...>] HttpOperation for <Name> [<...>] [where ...] {`
    if matches!(&tokens[i], Tok::Ident(id) if id == "impl") {
      let mut j = i + 1;
      if tokens.get(j) == Some(&Tok::Punct('<'))
        && let Some(after) = skip_angle_brackets(&tokens, j)
      {
        j = after;
      }
      if matches!(tokens.get(j), Some(Tok::Ident(id)) if id == "HttpOperation")
        && matches!(tokens.get(j + 1), Some(Tok::Ident(id)) if id == "for")
        && let Some(Tok::Ident(op_name)) = tokens.get(j + 2)
      {
        let mut k = j + 3;
        if tokens.get(k) == Some(&Tok::Punct('<'))
          && let Some(after) = skip_angle_brackets(&tokens, k)
        {
          k = after;
        }
        let is_body_or_where = match tokens.get(k) {
          Some(Tok::Punct('{')) => true,
          Some(Tok::Ident(w)) => w == "where",
          _ => false,
        };
        if is_body_or_where {
          ops.push(op_name.clone());
          i = k + 1;
          continue;
        }
      }
    }

    i += 1;
  }

  ops
}

/// Extracts all top-level variant names of `pub enum <enum_name> { ... }` from Rust source.
fn extract_enum_variants(src: &str, enum_name: &str) -> Vec<String> {
  let tokens = tokenize(src);
  let mut i = 0usize;
  while i + 2 < tokens.len() {
    if matches!(&tokens[i], Tok::Ident(id) if id == "enum")
      && matches!(&tokens[i + 1], Tok::Ident(id) if id == enum_name)
    {
      let mut j = i + 2;
      while j < tokens.len() && tokens[j] != Tok::Punct('{') {
        j += 1;
      }
      if tokens.get(j) != Some(&Tok::Punct('{')) {
        return Vec::new();
      }
      let mut variants = Vec::new();
      let mut k = j + 1;
      while k < tokens.len() && tokens[k] != Tok::Punct('}') {
        // Skip attributes `#[...]`
        if tokens[k] == Tok::Punct('#') && tokens.get(k + 1) == Some(&Tok::Punct('[')) {
          k = skip_balanced(&tokens, k + 1, '[', ']');
          continue;
        }
        if let Tok::Ident(variant) = &tokens[k] {
          variants.push(variant.clone());
          k += 1;
          // Skip tuple `( ... )`, struct `{ ... }`, or discriminant `= ...` until `,` or `}`.
          while k < tokens.len() && tokens[k] != Tok::Punct(',') && tokens[k] != Tok::Punct('}') {
            match tokens[k] {
              Tok::Punct('(') => k = skip_balanced(&tokens, k, '(', ')'),
              Tok::Punct('{') => k = skip_balanced(&tokens, k, '{', '}'),
              Tok::Punct('[') => k = skip_balanced(&tokens, k, '[', ']'),
              _ => k += 1,
            }
          }
          if tokens.get(k) == Some(&Tok::Punct(',')) {
            k += 1;
          }
          continue;
        }
        k += 1;
      }
      return variants;
    }
    i += 1;
  }
  Vec::new()
}

/// Extracts `fn <name>(...) { ... }` identifier sets from Rust source, keyed by function name.
fn extract_fn_body_idents(src: &str) -> BTreeMap<String, BTreeSet<String>> {
  let tokens = tokenize(src);
  let mut result = BTreeMap::new();
  let mut i = 0usize;
  while i + 2 < tokens.len() {
    if matches!(&tokens[i], Tok::Ident(id) if id == "fn")
      && let Tok::Ident(fn_name) = &tokens[i + 1]
    {
      let mut j = i + 2;
      while j < tokens.len() && tokens[j] != Tok::Punct('{') && tokens[j] != Tok::Punct(';') {
        j += 1;
      }
      if tokens.get(j) == Some(&Tok::Punct('{')) {
        let mut depth = 1usize;
        let mut k = j + 1;
        let mut idents = BTreeSet::new();
        while k < tokens.len() && depth > 0 {
          match &tokens[k] {
            Tok::Punct('{') => depth += 1,
            Tok::Punct('}') => depth -= 1,
            Tok::Ident(id) => {
              idents.insert(id.clone());
            }
            Tok::Punct(_) => {}
          }
          k += 1;
        }
        result.insert(fn_name.clone(), idents);
        i = k;
        continue;
      }
    }
    i += 1;
  }
  result
}

fn collect_proto_src_files(dir: &Path, out: &mut Vec<PathBuf>) {
  let entries =
    fs::read_dir(dir).unwrap_or_else(|err| panic!("failed to read {}: {err}", dir.display()));
  for entry in entries {
    let path = entry
      .unwrap_or_else(|err| panic!("failed to read entry in {}: {err}", dir.display()))
      .path();
    if path.is_dir() {
      collect_proto_src_files(&path, out);
    } else if path.extension().is_some_and(|ext| ext == "rs")
      && path.file_name().is_none_or(|name| name != "tests.rs")
    {
      out.push(path);
    }
  }
}

/// Validates that `buckets` and `left_out` are duplicate-free, pairwise disjoint, carry non-empty
/// reasons for every left-out item, and partition `discovered` exactly.
fn assert_exact_partition(
  kind: &str,
  discovered: &BTreeSet<String>,
  buckets: &[(&str, &[&str])],
  left_out: &[(&str, &str)],
) {
  let mut seen: BTreeMap<String, String> = BTreeMap::new();

  for &(bucket_name, items) in buckets {
    for &item in items {
      if let Some(prev) = seen.insert(item.to_owned(), bucket_name.to_owned()) {
        panic!("{kind} `{item}` duplicated across `{prev}` and `{bucket_name}`");
      }
    }
  }

  for &(item, reason) in left_out {
    assert!(
      !reason.trim().is_empty(),
      "{kind} left-out entry `{item}` must carry a non-empty reason"
    );
    if let Some(prev) = seen.insert(item.to_owned(), String::from("LEFT_OUT")) {
      panic!("{kind} `{item}` duplicated across `{prev}` and `LEFT_OUT`");
    }
  }

  let classified: BTreeSet<String> = seen.keys().cloned().collect();
  let missing: Vec<&String> = discovered.difference(&classified).collect();
  let stale: Vec<&String> = classified.difference(discovered).collect();
  assert!(
    missing.is_empty() && stale.is_empty(),
    "{kind} classification mismatch:\n  missing from buckets: {missing:?}\n  stale in buckets: {stale:?}"
  );
}

#[test]
fn scanner_self_test_handles_macros_generics_enums_comments_strings_and_blanket_impls() {
  let sample = r###"
    // impl HttpOperation for FakeLineComment { }
    /* outer /* impl HttpOperation for FakeNestedBlock { } */ */
    const RAW: &str = r#"impl HttpOperation for FakeRawString { }"#;
    const STR: &str = "impl HttpOperation for FakeString { \"escaped\" }";
    macro_rules! static_info_op {
      ($name:ident) => {
        impl HttpOperation for $name {}
      };
    }
    impl<T: HttpOperation + ?Sized> HttpOperation for &T {}
    impl HttpOperation for DirectOp {}
    impl HttpOperation for LifetimeOp<'_> {}
    impl<A, D> HttpOperation for GenericOp<A, D> where A: Copy {}
    static_info_op! {
      /// doc
      pub struct MacroStaticOp { weight: 20 }
    }
    str_info_op! {
      pub struct MacroStrOp<'a> { weight: 20 }
    }
    user_info_op! {
      pub struct MacroUserOp { weight: 20 }
    }

    #[derive(Debug)]
    pub enum SampleAction {
      /// doc comment
      UnitVar,
      #[cfg_attr(feature = "serde", serde(rename = "tupleVar"))]
      TupleVar(Box<InnerType>),
      StructVar { a: u32, b: u64 },
    }

    fn sample_tier<'a>(x: &'a str) {
      let _brace = '{';
      let _esc = '\'';
      let _s = "FakeInString";
      // FakeInComment
      let _ = (x, DirectOp, MacroStaticOp);
    }
  "###;

  assert_eq!(
    extract_concrete_http_operations(sample),
    vec![
      String::from("DirectOp"),
      String::from("LifetimeOp"),
      String::from("GenericOp"),
      String::from("MacroStaticOp"),
      String::from("MacroStrOp"),
      String::from("MacroUserOp"),
    ]
  );

  assert_eq!(
    extract_enum_variants(sample, "SampleAction"),
    vec![
      String::from("UnitVar"),
      String::from("TupleVar"),
      String::from("StructVar"),
    ]
  );

  let fns = extract_fn_body_idents(sample);
  let body = fns.get("sample_tier").expect("sample_tier extracted");
  assert!(body.contains("DirectOp"));
  assert!(body.contains("MacroStaticOp"));
  assert!(!body.contains("LifetimeOp"));
  assert!(!body.contains("FakeInString"));
  assert!(!body.contains("FakeInComment"));
}

#[test]
fn every_http_operation_is_classified_and_exercised() {
  let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
  let workspace_root = crate_dir
    .parent()
    .expect("hypercurl crate lives under workspace root");
  let proto_src_dir = workspace_root.join("hypercurl-proto").join("src");
  assert!(
    proto_src_dir.is_dir(),
    "expected hypercurl-proto src directory at {}",
    proto_src_dir.display()
  );

  // 1. Discover every concrete HttpOperation across hypercurl-proto/src/**/*.rs.
  let mut proto_files = Vec::new();
  collect_proto_src_files(&proto_src_dir, &mut proto_files);
  proto_files.sort();
  assert!(!proto_files.is_empty(), "no .rs files found in proto_src");

  let mut discovered = BTreeSet::new();
  for path in &proto_files {
    let src = fs::read_to_string(path)
      .unwrap_or_else(|err| panic!("failed to read {}: {err}", path.display()));
    for op in extract_concrete_http_operations(&src) {
      assert!(
        discovered.insert(op.clone()),
        "duplicate HttpOperation discovered for `{op}`"
      );
    }
  }
  assert_eq!(
    discovered.len(),
    69,
    "expected 69 HttpOperation impls, discovered {}",
    discovered.len()
  );

  // 2. Verify exact 5-bucket partition (zero left out).
  assert_exact_partition(
    "HttpOperation",
    &discovered,
    &[
      ("READ_HTTP_OPS", READ_HTTP_OPS),
      ("DO_AND_UNDO_HTTP_OPS", DO_AND_UNDO_HTTP_OPS),
      ("PAY_A_LITTLE_HTTP_OPS", PAY_A_LITTLE_HTTP_OPS),
      ("REFUSED_ON_PURPOSE_HTTP_OPS", REFUSED_ON_PURPOSE_HTTP_OPS),
    ],
    LEFT_OUT_HTTP_OPS,
  );

  // 3. Verify all 67 READ_HTTP_OPS are referenced in live_wire.rs Tier 0 bodies, and mutating
  //    `/exchange` ops are NEVER called in live_wire.rs.
  let live_wire_path = crate_dir.join("tests").join("live_wire.rs");
  let live_wire_src = fs::read_to_string(&live_wire_path)
    .unwrap_or_else(|err| panic!("failed to read {}: {err}", live_wire_path.display()));
  let live_wire_fns = extract_fn_body_idents(&live_wire_src);

  let mut tier0_idents = BTreeSet::new();
  for helper in [
    "pick_active_perp_coin",
    "tier0_explorer_reads",
    "tier0_public_rest_strict_serde",
  ] {
    let body = live_wire_fns
      .get(helper)
      .unwrap_or_else(|| panic!("missing expected Tier 0 function `{helper}` in live_wire.rs"));
    tier0_idents.extend(body.iter().cloned());
  }

  let missing_in_tier0: Vec<&str> = READ_HTTP_OPS
    .iter()
    .copied()
    .filter(|&op| !tier0_idents.contains(op))
    .collect();
  assert!(
    missing_in_tier0.is_empty(),
    "READ_HTTP_OPS entries not referenced in Tier 0 live_wire.rs bodies: {missing_in_tier0:?}"
  );

  let mut all_live_wire_idents = BTreeSet::new();
  for idents in live_wire_fns.values() {
    all_live_wire_idents.extend(idents.iter().cloned());
  }
  for &op in DO_AND_UNDO_HTTP_OPS {
    assert!(
      !all_live_wire_idents.contains(op),
      "mutating operation `{op}` must not be called in tests/live_wire.rs"
    );
  }

  // 4. Verify all DO_AND_UNDO_HTTP_OPS (`ExchangeOp`, `RawExchangeOp`) are referenced in
  //    tests/exchange_testnet_live.rs.
  let exchange_live_path = crate_dir.join("tests").join("exchange_testnet_live.rs");
  let exchange_live_src = fs::read_to_string(&exchange_live_path)
    .unwrap_or_else(|err| panic!("failed to read {}: {err}", exchange_live_path.display()));
  let exchange_fns = extract_fn_body_idents(&exchange_live_src);
  let mut all_exchange_idents = BTreeSet::new();
  for idents in exchange_fns.values() {
    all_exchange_idents.extend(idents.iter().cloned());
  }

  for &op in DO_AND_UNDO_HTTP_OPS {
    assert!(
      all_exchange_idents.contains(op),
      "DO_AND_UNDO_HTTP_OPS entry `{op}` must be referenced in tests/exchange_testnet_live.rs"
    );
  }
}

#[test]
fn every_exchange_action_is_classified_exercised_and_isolated() {
  let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
  let workspace_root = crate_dir
    .parent()
    .expect("hypercurl crate lives under workspace root");
  let exchange_mod_path = workspace_root
    .join("hypercurl-types")
    .join("src")
    .join("exchange")
    .join("mod.rs");
  let exchange_mod_src = fs::read_to_string(&exchange_mod_path)
    .unwrap_or_else(|err| panic!("failed to read {}: {err}", exchange_mod_path.display()));

  // 1. Discover every variant of `pub enum ExchangeAction`.
  let variants_vec = extract_enum_variants(&exchange_mod_src, "ExchangeAction");
  let mut discovered = BTreeSet::new();
  for variant in variants_vec {
    assert!(
      discovered.insert(variant.clone()),
      "duplicate ExchangeAction variant discovered: `{variant}`"
    );
  }
  assert_eq!(
    discovered.len(),
    61,
    "expected 61 ExchangeAction variants, discovered {}",
    discovered.len()
  );

  // 2. Verify exact disjoint partition of all 61 variants (zero left out).
  assert_exact_partition(
    "ExchangeAction",
    &discovered,
    &[
      ("DO_AND_UNDO_ACTIONS", DO_AND_UNDO_ACTIONS),
      ("PAY_A_LITTLE_ACTIONS", PAY_A_LITTLE_ACTIONS),
      (
        "REFUSED_EPHEMERAL_ONLY_ACTIONS",
        REFUSED_EPHEMERAL_ONLY_ACTIONS,
      ),
      ("REFUSED_AGENT_ACTIONS", REFUSED_AGENT_ACTIONS),
    ],
    LEFT_OUT_ACTIONS,
  );

  // 3. Parse `tests/exchange_testnet_live.rs` function bodies.
  let exchange_live_path = crate_dir.join("tests").join("exchange_testnet_live.rs");
  let exchange_live_src = fs::read_to_string(&exchange_live_path)
    .unwrap_or_else(|err| panic!("failed to read {}: {err}", exchange_live_path.display()));
  let exchange_fns = extract_fn_body_idents(&exchange_live_src);

  // 3a. All 28 ephemeral-only refused actions are constructed in `build_ephemeral_only_refused_actions`.
  let ephemeral_builder = exchange_fns
    .get("build_ephemeral_only_refused_actions")
    .expect("missing `build_ephemeral_only_refused_actions` in exchange_testnet_live.rs");
  let missing_ephemeral: Vec<&str> = REFUSED_EPHEMERAL_ONLY_ACTIONS
    .iter()
    .copied()
    .filter(|&action| !ephemeral_builder.contains(action))
    .collect();
  assert!(
    missing_ephemeral.is_empty(),
    "REFUSED_EPHEMERAL_ONLY_ACTIONS missing from build_ephemeral_only_refused_actions: {missing_ephemeral:?}"
  );

  // 3b. All 18 benign agent-refused actions are constructed in `build_benign_l1_refused_actions`,
  //     which is called from both Tier 1 and Tier 2.
  let benign_builder = exchange_fns
    .get("build_benign_l1_refused_actions")
    .expect("missing `build_benign_l1_refused_actions` in exchange_testnet_live.rs");
  let missing_benign: Vec<&str> = REFUSED_AGENT_ACTIONS
    .iter()
    .copied()
    .filter(|&action| !benign_builder.contains(action))
    .collect();
  assert!(
    missing_benign.is_empty(),
    "REFUSED_AGENT_ACTIONS missing from build_benign_l1_refused_actions: {missing_benign:?}"
  );

  let tier1_refused = exchange_fns
    .get("tier1_zero_secret_all_refused_actions")
    .expect("missing `tier1_zero_secret_all_refused_actions` in exchange_testnet_live.rs");
  assert!(
    tier1_refused.contains("build_ephemeral_only_refused_actions"),
    "tier1_zero_secret_all_refused_actions must call build_ephemeral_only_refused_actions"
  );
  assert!(
    tier1_refused.contains("build_benign_l1_refused_actions"),
    "tier1_zero_secret_all_refused_actions must call build_benign_l1_refused_actions"
  );

  // 3c. All 11 do-and-undo actions are exercised across the Tier 2 lifecycle functions, and
  //     `tier2_testnet_agent_do_and_undo_and_refused` invokes `build_benign_l1_refused_actions`.
  let tier2_do_undo = exchange_fns
    .get("tier2_testnet_agent_do_and_undo_and_refused")
    .expect("missing `tier2_testnet_agent_do_and_undo_and_refused` in exchange_testnet_live.rs");
  assert!(
    tier2_do_undo.contains("build_benign_l1_refused_actions"),
    "tier2_testnet_agent_do_and_undo_and_refused must call build_benign_l1_refused_actions"
  );
  let tier2_pay = exchange_fns
    .get("tier2_testnet_agent_pay_a_little")
    .expect("missing `tier2_testnet_agent_pay_a_little` in exchange_testnet_live.rs");
  let tier2_cleanup = exchange_fns
    .get("tier2_testnet_cleanup")
    .expect("missing `tier2_testnet_cleanup` in exchange_testnet_live.rs");

  let mut tier2_do_undo_union = BTreeSet::new();
  tier2_do_undo_union.extend(tier2_do_undo.iter().cloned());
  tier2_do_undo_union.extend(tier2_pay.iter().cloned());
  tier2_do_undo_union.extend(tier2_cleanup.iter().cloned());

  let missing_do_undo: Vec<&str> = DO_AND_UNDO_ACTIONS
    .iter()
    .copied()
    .filter(|&action| !tier2_do_undo_union.contains(action))
    .collect();
  assert!(
    missing_do_undo.is_empty(),
    "DO_AND_UNDO_ACTIONS missing from Tier 2 functions: {missing_do_undo:?}"
  );

  // 3d. All 4 pay-a-little actions are exercised inside `tier2_testnet_agent_pay_a_little`.
  let missing_pay: Vec<&str> = PAY_A_LITTLE_ACTIONS
    .iter()
    .copied()
    .filter(|&action| !tier2_pay.contains(action))
    .collect();
  assert!(
    missing_pay.is_empty(),
    "PAY_A_LITTLE_ACTIONS missing from tier2_testnet_agent_pay_a_little: {missing_pay:?}"
  );

  // 4. Hard isolation guard: NONE of the 28 ephemeral-only refused actions (nor their builder
  //    helper) may ever appear inside any `tier2_*` function body.
  for (fn_name, body) in &exchange_fns {
    if !fn_name.starts_with("tier2_") {
      continue;
    }
    assert!(
      !body.contains("build_ephemeral_only_refused_actions"),
      "Tier 2 function `{fn_name}` must NEVER reference `build_ephemeral_only_refused_actions`"
    );
    for &forbidden in REFUSED_EPHEMERAL_ONLY_ACTIONS {
      assert!(
        !body.contains(forbidden),
        "ephemeral-only action `{forbidden}` must NEVER appear in Tier 2 function `{fn_name}`"
      );
    }
  }
}
