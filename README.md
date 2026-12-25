<div align="center">

<h1>hypercurl</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**A Sans-I/O Hyperliquid Core API client family for Rust.**

Pure wire data models, transport-blind protocol & EIP-712 signing cores, pluggable HTTP & WebSocket drivers, and an optional CLI.

</div>

---

## Introduction

`hypercurl` splits Hyperliquid's wire models and protocol logic from I/O, following a three-crate
Sans-I/O architecture. [`hypercurl-types`] defines exact wire models for `/info`, `/exchange`,
`/explorer`, and `/ws` with zero HTTP, runtime, or cryptographic dependencies. [`hypercurl-proto`]
layers transport-blind `HttpOperation` request/response codecs, WebSocket `WsSession` / `L2BookState`
state machines, endpoint resolution, deterministic nonce and rate-limit accounting, and pure-Rust
canonical MsgPack + EIP-712 signing on top — owning **no sockets, no async runtime, and no system
clock**.

The same protocol and signing core therefore runs identically under asynchronous `reqwest`,
synchronous `ureq`, future Sans-I/O `fulmar` async/thread-per-core drivers, WebAssembly
(`wasm32-unknown-unknown` / `fetch()`), language FFI boundaries, or an offline test harness. The
[`hypercurl`] umbrella crate re-exports both lower crates alongside ready-to-use `reqwest` and
`ureq` clients and an optional `clap`-based CLI binary behind feature flags.

## Status

**Pre-release (`0.0.3`).** Full REST coverage of Hyperliquid Core's `/info`, `/exchange`, and
`/explorer` endpoints, full WebSocket wire models (`hypercurl-types::ws`), Sans-I/O session /
`post` RPC / compressed-feed (`deflate`) / incremental `l2` book state machines
(`hypercurl-proto::ws`), synchronous (`ureq` / `tungstenite`) and asynchronous
(`reqwest` / `tokio-tungstenite`) HTTP & WebSocket clients, pure-Rust canonical MsgPack & EIP-712
signing (L1 actions and user-signed actions), and the `hypercurl` CLI are implemented and verified
by offline and live testnet CI (see *Correctness & Conformance* below). Native `fulmar` HTTP and
WebSocket transport drivers are under active development; the public API may still change before
`1.0`.

## The family

| Crate | Role |
|-------|------|
| [`hypercurl`] | umbrella facade re-exporting `hypercurl-types` (`types`, `info`, `exchange`, `explorer`) and `hypercurl-proto` (`proto`, `signing`), plus HTTP (`reqwest` async & `ureq` sync) and WebSocket (`tokio-tungstenite` async & `tungstenite` sync) clients, transport-agnostic WS traits, and the optional `hypercurl` CLI binary |
| [`hypercurl-proto`] | transport-blind Sans-I/O protocol core — typed `HttpOperation` codecs, WebSocket `WsSession` / `L2BookState` / `post` RPC & optional raw-DEFLATE (`deflate`) decoders, pluggable `JsonCodec` (`serde_json` / `sonic-rs`), official & private HyperCore `Endpoints`, `NonceGenerator`, `RateLimitBudget`, and pure-Rust `k256` MsgPack/EIP-712 `signing` |
| [`hypercurl-types`] | pure wire data models and `serde` / `strict-serde` codecs for `/info` (perps, HIP-3 DEXs, spot, prediction markets, books, fills, candles, ledgers, staking, vaults), `/exchange`, `/explorer`, and `/ws` (all 28 subscription types and 33 channels), backed by lossless string-serialized `Decimal` and `ImmutableSlice` |

## Features

- **Exact wire models (`hypercurl-types`)**: lossless string-serialized `Decimal` (preserving
  trailing fractional zeros for round-trips, with `.normalize()` for canonical `/exchange`
  signing), HIP-3 dex-prefixed perpetual market identifiers, and optional `strict-serde` mode that
  rejects unknown fields and unknown open-enum variants.
- **Transport-blind Sans-I/O protocol (`hypercurl-proto`)**: every `/info`, `/exchange`, and
  `/explorer` call implements `HttpOperation`, pairing request encoding (using static `&'static str`
  JSON fast paths for parameterless calls) with response decoding and documented wire quirks (such
  as `perpDexs`'s leading `null`). Pluggable `JsonCodec` supports both `serde_json` and
  SIMD-accelerated `sonic-rs`.
- **Pure-Rust signing (`signing`)**: deterministic RFC 6979 `k256` secp256k1 ECDSA over canonical
  MsgPack (L1 actions) and EIP-712 typed data (user-signed actions), with both `LocalSigner` and
  two-phase external digest signing for MetaMask, KMS, HSMs, or hardware wallets — `wasm32`-ready
  with redacted `Debug` output.
- **Official & private HyperCore node routing**: `Endpoints` and `EndpointOptions` resolve
  mainnet, testnet, custom base URLs, and per-endpoint overrides (`/info`, `/exchange`,
  `/explorer`, `/ws`) cleanly across all drivers.
- **Pluggable HTTP clients & CLI (`hypercurl`)**: asynchronous `AsyncClient` (`reqwest`),
  synchronous `Client` (`ureq`), and the `hypercurl` CLI binary (`/info`, `/explorer`, and
  `/exchange` with offline `--dry-run` signing and `jiff` friendly durations).

## Example (shape of the API)

Add `hypercurl` to your `Cargo.toml` with the features you need (no features are enabled by
default):

```toml
# Asynchronous HTTP client (reqwest) + pure-Rust EIP-712 / MsgPack signing
hypercurl = { version = "0.0.0", features = ["reqwest", "signing"] }

# Synchronous HTTP client (ureq) with SIMD JSON decoding (sonic-rs)
hypercurl = { version = "0.0.0", features = ["ureq", "sonic-rs"] }

# Pure models & Sans-I/O protocol only (WASM / FFI / custom transport; no HTTP/TLS)
hypercurl = { version = "0.0.0", features = ["serde", "signing"] }
```

Asynchronous HTTP client (`reqwest` feature):

```rust,no_run
#[cfg(feature = "reqwest")]
async fn run() -> Result<(), Box<dyn std::error::Error>> {
  use hypercurl::http::AsyncClient;

  let client = AsyncClient::mainnet_info();
  let mids = client.all_mids("").await?;
  println!(
    "status: {}, markets: {:?}",
    mids.status(),
    mids.body().as_inner().as_ref().map(|m| m.len()),
  );
  Ok(())
}
```

Synchronous HTTP client (`ureq` feature):

```rust,no_run
#[cfg(feature = "ureq")]
fn run() -> Result<(), Box<dyn std::error::Error>> {
  use hypercurl::http::{Client, ClientError};

  let client = Client::mainnet_info();
  match client.all_mids_default() {
    Ok(mids) => {
      println!("status: {}, markets: {}", mids.status(), mids.body().as_inner().len());
    }
    Err(ClientError::Decode(failed)) => {
      eprintln!(
        "HTTP {}: {:?} (retry_after={:?})",
        failed.response().status_code(),
        failed.error(),
        failed.response().retry_after(),
      );
    }
    Err(err) => return Err(err.into()),
  }
  Ok(())
}
```

Embedding the transport-blind Sans-I/O protocol core directly (`serde` feature):

```rust
#[cfg(feature = "serde")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
  use hypercurl::proto::{Endpoints, HttpOperation, http::info::AllMids};

  let endpoints = Endpoints::mainnet();
  let req = AllMids.encode_request()?;
  assert_eq!(req.url_for(&endpoints).as_str(), "https://api.hyperliquid.xyz/info");
  assert_eq!(req.body_bytes(), br#"{"type":"allMids"}"#);

  // Feed the HTTP status and response bytes returned by any transport:
  let mids = AllMids.decode_response(200, br#"{"BTC":"95000.5"}"#)?;
  assert_eq!(mids.len(), 1);
  assert_eq!(mids.as_slice()[0].value().to_string(), "95000.5");
  Ok(())
}

#[cfg(not(feature = "serde"))]
fn main() {}
```

Command-line interface (`cli` feature):

```sh
# Query mainnet mid prices
cargo run -p hypercurl --features cli -- info all-mids

# Inspect a privately deployed HyperCore node's resolved endpoints
cargo run -p hypercurl --features cli -- \
  --base-url https://node.internal.example:8443 --timeout 5s endpoints

# Sign a testnet limit order offline without transmitting
HYPERCURL_PRIVATE_KEY=0x0123... cargo run -p hypercurl --features cli -- \
  --network testnet exchange --dry-run --expires-in 30s \
  order --asset 0 --side buy --price 95000.5 --size 0.01 --tif gtc
```

## Feature flags (`hypercurl` umbrella crate)

No features are enabled by default.

| Flag | What it enables | HTTP / TLS? |
|------|-----------------|:-----------:|
| `serde` | `serde` serialization & deserialization for `hypercurl-types` and `hypercurl-proto` (`serde_json` by default) | no |
| `strict-serde` | `serde` + rejects unknown fields and unknown open-enum variants during deserialization | no |
| `sonic-rs` | `serde` + switches `DefaultJsonCodec` to SIMD-accelerated `sonic-rs` | no |
| `signing` | `serde` + pure-Rust `k256` canonical MsgPack & EIP-712 signing engine (`signing::*`) | no |
| `deflate` | `serde` + bounded base64 & raw-DEFLATE (RFC 1951) decoders for `fastAssetCtxs`, `l2`, `pac`, and `sac` | no |
| `reqwest` | `serde` + asynchronous `http::AsyncClient` backed by `reqwest` | yes (async) |
| `ureq` | `serde` + synchronous `http::Client` backed by `ureq` | yes (sync) |
| `tokio-tungstenite` | `serde` + asynchronous `ws::AsyncClient` / `AsyncClientHandle` / `WsEventStream` backed by `tokio-tungstenite` + `rustls` | yes (async WS) |
| `tungstenite` | `serde` + synchronous `ws::Client` backed by `tungstenite` + `rustls` | yes (sync WS) |
| `cli` | `ureq` + `signing` + `cli` module + `hypercurl` CLI binary | yes (sync) |

## Correctness & Conformance

Every crate in the workspace is verified by offline, adversarial, and live-network CI gates:

- **Official contract & mainnet evidence replay**: the
  [official Hyperliquid API documentation](https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api)
  drives the [documented contract index](tests/fixtures/official_contract.json), while the
  [mainnet evidence index](tests/fixtures/mainnet/info_evidence.json) records real read-only node
  requests, responses, statuses, dates, and SHA-256 hashes. Committed typed fixtures in
  [tests/fixtures/manifest.json](tests/fixtures/manifest.json) replay offline under `strict-serde`
  to verify deserialization, re-serialization, and null/omission quirks.
- **Live testnet `/exchange` verification**: Tier 1 zero-secret L1 & User-Signed server recovery
  runs on PRs, and Tier 2 live Post-Only / IOC order round-trips run via a dedicated Testnet API
  Wallet in `.github/workflows/testnet-exchange.yml`.
- **Miri, AddressSanitizer & cross-target checks**: offline suites run under both Miri Stacked
  Borrows and Tree Borrows across 6 target triples (`hypercurl-types` + `hypercurl-proto`), Linux
  AddressSanitizer, and 15 cross-compilation targets (including `wasm32-unknown-unknown` and
  `wasm32-wasip2`).
- **Rustdoc, `cargo-deny` & packaging gates**: `RUSTDOCFLAGS="-D warnings"` is enforced under
  `--all-features`, `--no-default-features`, and nightly `--cfg docsrs`; `deny.yml` audits
  advisories, licenses, bans, and sources; `cargo publish --dry-run --workspace` runs on every PR.

Run the offline fixture replay locally:

```sh
cargo test -p hypercurl --features reqwest,strict-serde --test fixture_roundtrip
```

Fetch fresh responses from public mainnet/testnet endpoints and replay them against the typed
models (read-only; never signs or submits `/exchange` requests):

```sh
scratch=$(mktemp -d)
python3 -B ci/fetch_fixtures.py --output "$scratch/responses"
HYPERCURL_FIXTURE_DIR="$scratch/responses" cargo test -p hypercurl --features reqwest,strict-serde --test fixture_roundtrip
```

Verify documented contract coverage and mainnet evidence integrity:

```sh
python3 -B ci/check_fixture_coverage.py
# Optionally check live official documentation for contract changes:
python3 -B ci/check_fixture_coverage.py --docs-live
```

The node-only `liquidatable` case is skipped unless `--local-node-url` is given a trusted HTTPS
`/info` URL (HTTP is accepted for loopback only).

## Continuous integration

| Workflow | What it runs |
|---|---|
| `ci.yml` | Linux formatting, clippy (`cargo-hack`), feature-matrix builds and offline tests, MSRV check, rustdoc (`--all-features`, `--no-default-features`, nightly `--cfg docsrs`), 15-target cross-checks, AddressSanitizer, `cargo publish --dry-run --workspace`, and changelog validation |
| `fixtures.yml` | Fresh `/info` captures and typed replay, unsigned offline `/exchange` fixtures, zero-secret live testnet `/exchange` signature verification, and live client tests (plus live docs contract checks on manual/monthly runs) |
| `testnet-exchange.yml` | Serialized live Hyperliquid Testnet `/exchange` verification (Tier 1 zero-secret recovery + Tier 2 live API Wallet order lifecycle inside the protected `testnet-exchange` environment) |
| `macos.yml`, `windows.yml` | Clippy, builds, and offline feature tests on macOS and Windows |
| `miri-sb.yml`, `miri-tb.yml` | Offline tests for `hypercurl-types` and `hypercurl-proto` under Miri Stacked Borrows and Tree Borrows |
| `perf.yml` | Criterion benchmarks in smoke-test mode |
| `coverage.yml` | Offline and doctest coverage (`cargo-llvm-cov`) |
| `deny.yml` | Dependency advisories, bans, licenses, and registry sources |
| `loc.yml` | Lines-of-code badge update |
| `release.yml` | Release verification and crates.io Trusted Publishing |

## Releases

Release notes are maintained in [CHANGELOG.md](CHANGELOG.md). Version `0.0.0` is published by hand
to reserve the crate names on crates.io and configure Trusted Publishing; see
[.github/workflows/release.yml](.github/workflows/release.yml) for the OIDC release workflow
(note that `release.yml` currently still carries the single-crate template guard and will be
updated for multi-crate workspace releases prior to `0.1.0`).

MSRV: **1.95**.

## Disclaimer

This project is an independent, unofficial open-source SDK developed by the TideSift Authors. It is not affiliated with, endorsed by, sponsored by, or officially connected to Hyperliquid or any of its affiliates. All product names, trademarks, and registered trademarks are the property of their respective owners.

This software is provided "as is" and "as available", without warranty of any kind, express or implied, including but not limited to warranties of merchantability, fitness for a particular purpose, accuracy, reliability, or uninterrupted operation.

Digital asset, perpetual futures, and derivatives trading involve substantial risk of loss and are not suitable for every user. You are solely responsible for your API credentials, private keys, trading strategies, order execution, risk management, and compliance with Hyperliquid's terms of service and applicable laws and regulations in your jurisdiction. Test thoroughly on testnet (where available) or with small amounts before using real funds.

Nothing in this repository constitutes financial, investment, legal, or tax advice. To the maximum extent permitted by applicable law, the authors and contributors shall not be liable for any direct, indirect, incidental, special, consequential, or punitive damages, including trading losses, missed executions, liquidations, or loss of funds or data, arising out of or in connection with the use of or inability to use this software, even if advised of the possibility of such damages.

## License

`hypercurl` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](LICENSE-APACHE), [LICENSE-MIT](LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[`hypercurl`]: https://crates.io/crates/hypercurl
[`hypercurl-proto`]: https://crates.io/crates/hypercurl-proto
[`hypercurl-types`]: https://crates.io/crates/hypercurl-types
[github-badge]: https://img.shields.io/badge/github-tidesift%2Fhypercurl-134E4A?style=flat-square&logo=github&logoColor=97FCE4&labelColor=0B1B19
[crates-badge]: https://img.shields.io/crates/v/hypercurl?style=flat-square&logo=rust&logoColor=97FCE4&label=crates.io&labelColor=0B1B19&color=0D9488
[docs-badge]: https://img.shields.io/docsrs/hypercurl?style=flat-square&logo=docsdotrs&logoColor=97FCE4&label=docs.rs&labelColor=0B1B19&color=0F766E
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/hypercurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=97FCE4&label=ci&labelColor=0B1B19
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/hypercurl?style=flat-square&logo=codecov&logoColor=50D2C1&label=coverage&labelColor=0B1B19
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1E3A36?style=flat-square&labelColor=0B1B19

[github-url]: https://github.com/tidesift/hypercurl
[crates-url]: https://crates.io/crates/hypercurl
[docs-url]: https://docs.rs/hypercurl
[ci-url]: https://github.com/tidesift/hypercurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/hypercurl
