<div align="center">
<h1>hypercurl</h1>
</div>
<div align="center">

A Sans-I/O **Hyperliquid Core API** client family for Rust — pure wire data models, transport-blind protocol & EIP-712 signing cores, pluggable HTTP drivers, and a CLI, behind one umbrella crate.

[<img alt="github" src="https://img.shields.io/badge/github-tidesift/hypercurl-8da0cb?style=for-the-badge&logo=Github" height="22">][Github-url]
<img alt="LoC" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fgist.githubusercontent.com%2Fal8n%2F327b2a8aef9003246e45c6e47fe63937%2Fraw%2Fhypercurl" height="22">
[<img alt="Build" src="https://img.shields.io/github/actions/workflow/status/tidesift/hypercurl/ci.yml?logo=Github-Actions&style=for-the-badge" height="22">][CI-url]
[<img alt="codecov" src="https://img.shields.io/codecov/c/gh/tidesift/hypercurl?style=for-the-badge&logo=codecov" height="22">][codecov-url]

[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-hypercurl-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">][doc-url]
[<img alt="crates.io" src="https://img.shields.io/crates/v/hypercurl?style=for-the-badge&logo=rust" height="22">][crates-url]
[<img alt="crates.io" src="https://img.shields.io/crates/d/hypercurl?color=critical&logo=rust&style=for-the-badge" height="22">][crates-url]
<img alt="license" src="https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg?style=for-the-badge" height="22">

</div>

## Overview

`hypercurl` is the umbrella crate for the Hypercurl Hyperliquid Core API family. It re-exports the
pure wire data models from [`hypercurl-types`] (`types`, `info`, `exchange`, `explorer`, `error`)
and the transport-blind Sans-I/O protocol and signing layer from [`hypercurl-proto`] (`proto`,
`signing`), together with HTTP request/response wrappers, optional `reqwest` (async) and `ureq`
(sync) clients, and the optional `hypercurl` CLI binary — each behind feature flags.

No features are enabled by default.

```toml
# Asynchronous HTTP client (reqwest) + pure-Rust EIP-712 / MsgPack signing
hypercurl = { version = "0.0.0", features = ["reqwest", "signing"] }

# Synchronous HTTP client (ureq) with SIMD JSON decoding (sonic-rs)
hypercurl = { version = "0.0.0", features = ["ureq", "sonic-rs"] }

# Pure models & Sans-I/O protocol only (WASM / FFI / custom transport; no HTTP/TLS)
hypercurl = { version = "0.0.0", features = ["serde", "signing"] }
```

## Example (shape of the API)

With the asynchronous `reqwest` client (`reqwest` feature):

```rust,no_run
#[cfg(feature = "reqwest")]
async fn run() -> Result<(), Box<dyn std::error::Error>> {
  use hypercurl::http::AsyncClient;

  let client = AsyncClient::mainnet_info();
  let response = client.all_mids("").await?;
  if let Some(mids) = response.body().as_inner() {
    println!("status: {}, markets: {}", response.status(), mids.len());
  }
  Ok(())
}
```

With the synchronous `ureq` client (`ureq` feature):

```rust,no_run
#[cfg(feature = "ureq")]
fn run() -> Result<(), Box<dyn std::error::Error>> {
  use hypercurl::http::Client;

  let client = Client::mainnet_info();
  let response = client.all_mids_default()?;
  println!("status: {}, markets: {}", response.status(), response.body().as_inner().len());
  Ok(())
}
```

Or drive the transport-blind Sans-I/O protocol core (`proto::*`) directly on any transport,
runtime, WASM target, or test harness (`serde` feature):

```rust
#[cfg(feature = "serde")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
  use hypercurl::proto::{Endpoints, HttpOperation, http::info::AllMids};

  let endpoints = Endpoints::mainnet();
  let req = AllMids.encode_request()?;
  assert_eq!(req.url_for(&endpoints).as_str(), "https://api.hyperliquid.xyz/info");
  assert_eq!(req.body_bytes(), br#"{"type":"allMids"}"#);

  let mids = AllMids.decode_response(200, br#"{"BTC":"95000.5"}"#)?;
  assert_eq!(mids.len(), 1);
  assert_eq!(mids.as_slice()[0].value().to_string(), "95000.5");
  Ok(())
}

#[cfg(not(feature = "serde"))]
fn main() {}
```

## Re-exported modules

| Module | Underlying crate | Feature | HTTP / TLS? |
|--------|------------------|---------|:-----------:|
| `types` | [`hypercurl-types`] | *(always)* | no |
| `info`, `exchange`, `explorer`, `error` | [`hypercurl-types`] | *(always)* | no |
| `proto` | [`hypercurl-proto`] | *(always)* | no |
| `signing` | [`hypercurl-proto`] | `signing` | no |
| `http` | `hypercurl` | *(always; `AsyncClient` under `reqwest`, `Client` under `ureq`)* | optional |
| `cli` | `hypercurl` | `cli` | yes (sync) |

## Feature flags

| Flag | What it enables | HTTP / TLS? |
|------|-----------------|:-----------:|
| `serde` | `serde` serialization & deserialization across `hypercurl-types` and `hypercurl-proto` (`serde_json` by default) | no |
| `strict-serde` | `serde` + rejects unknown fields and unknown open-enum variants on supported models | no |
| `sonic-rs` | `serde` + switches `DefaultJsonCodec` to SIMD-accelerated `sonic-rs` | no |
| `signing` | `serde` + pure-Rust `k256` EIP-712 & canonical MsgPack signing engine for `/exchange` actions | no |
| `reqwest` | `serde` + asynchronous `http::AsyncClient` backed by `reqwest` | yes (async) |
| `ureq` | `serde` + synchronous `http::Client` backed by `ureq` | yes (sync) |
| `cli` | `ureq` + `signing` + `cli` module + `hypercurl` CLI binary (`/info`, `/explorer`, `/exchange`) | yes (sync) |

## CLI usage

Build or run the `hypercurl` binary with `--features cli`. Configuration follows deterministic
`CLI > environment (HYPERCURL_*) > JSON config file (--config) > default` precedence, and all
duration flags/fields (`--timeout`, `--connect-timeout`, `--expires-in`) accept `jiff` friendly
durations such as `5s`, `1500ms`, or `1m 30s`:

```sh
# Inspect resolved endpoints for a privately deployed HyperCore node
cargo run -p hypercurl --features cli -- \
  --base-url https://node.internal.example:8443 --timeout 5s endpoints

# Query mainnet mid prices
cargo run -p hypercurl --features cli -- info all-mids

# Inspect an Explorer block with lightweight action tags
cargo run -p hypercurl --features cli -- explorer block 300000000 --action-tag

# Sign a limit order offline with a friendly relative expiration duration
HYPERCURL_PRIVATE_KEY=0x0123... cargo run -p hypercurl --features cli -- \
  --network testnet exchange --dry-run --expires-in 30s \
  order --asset 0 --side buy --price 95000.5 --size 0.01 --tif gtc
```

MSRV: **1.95**.

## License

`hypercurl` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 Al Liu.

[`hypercurl-types`]: https://crates.io/crates/hypercurl-types
[`hypercurl-proto`]: https://crates.io/crates/hypercurl-proto
[Github-url]: https://github.com/tidesift/hypercurl/
[CI-url]: https://github.com/tidesift/hypercurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/hypercurl/
[doc-url]: https://docs.rs/hypercurl
[crates-url]: https://crates.io/crates/hypercurl
