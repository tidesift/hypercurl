<div align="center">

<h1>hypercurl-proto</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**Transport-blind Sans-I/O protocol core for Hyperliquid's Core API.**

Typed `HttpOperation` codecs, WebSocket session & book state machines, endpoint resolution, deterministic nonce & rate-limit accounting, and pure-Rust MsgPack / EIP-712 signing — no sockets, no async runtime, no system clock.

</div>

---

## What it is

`hypercurl-proto` is the transport-blind Sans-I/O protocol core for Hyperliquid's Core API. It
owns no sockets, no threads, no async runtime, and no system clock. Callers supply transport I/O
and timestamps explicitly, so the exact same protocol logic runs identically under `reqwest`,
`ureq`, future `fulmar` async / thread-per-core drivers, Browser WASM (`fetch()`), Python/C/Go
FFI, or deterministic offline tests.

The crate provides:

- **Network & endpoint resolution** (`Network`, `EndpointKind`, `EndpointOptions`, `Endpoints`):
  resolves official mainnet and testnet URLs as well as privately deployed HyperCore nodes and
  per-endpoint overrides (`/info`, `/exchange`, `/explorer`, `/ws`).
- **Typed HTTP operations & pluggable JSON codecs** (`HttpOperation`, `EncodedBody`,
  `EncodedRequest`, `ResponseData`, `JsonCodec`, `SerdeJson`, optional `SonicJson`): pairs every
  Hyperliquid `/info`, `/explorer`, and `/exchange` request with its wire JSON encoding (using
  zero-allocation `&'static str` fast paths for parameterless requests) and response decoding
  (including documented wire quirks such as `perpDexs`'s leading `null`).
- **Deterministic accounting** (`NonceGenerator`, `RateLimitBudget`, `RateLimitConfig`):
  strictly monotonic millisecond nonces and rolling IP weight-budget tracking driven purely by
  caller-supplied timestamps.
- **Sans-I/O WebSocket protocol (`ws`)**: Hyperliquid rate-limit & heartbeat constants
  (`ws::limits`), incremental `l2` order-book state applier (`L2BookState`), wire JSON codecs
  bridging `HttpOperation` over WebSocket `post`, deterministic `WsSession` state machine
  (canonical subscription dedup/ACKs, reconnect replay, heartbeat ping/pong & RTT, outbound pacing,
  `post` correlation/timeouts), and optional bounded raw-DEFLATE decoders (`deflate` feature) for
  `fastAssetCtxs`, `l2`, `pac`, and `sac`.
- **Pure-Rust signing (`signing` feature)**: canonical MessagePack hashing for L1 actions,
  EIP-712 typed-data hashing for user-signed actions, inline `k256` RFC 6979 deterministic
  secp256k1 ECDSA (`LocalSigner` / `Signer`, with redacted `Debug`), and two-phase external digest
  signing for MetaMask, KMS, HSMs, or hardware wallets.

### What belongs here

- **Below (`hypercurl-types`)**: pure wire data structures and `serde` models with zero protocol
  or cryptographic logic.
- **Here (`hypercurl-proto`)**: endpoint resolution, request/response framing codecs, deterministic
  nonce & rate-limit state, and pure-Rust signing — everything that depends on Hyperliquid's
  protocol rules rather than a particular socket or runtime.
- **Above (`hypercurl` or caller drivers)**: TCP/TLS/HTTP/WebSocket transports, connection
  pooling, timeouts, retries, and CLI binaries.

## Feature flags

No features are enabled by default.

| Feature | Default | Enables |
|---------|:-------:|---------|
| `serde` | | JSON request encoding and response decoding (`HttpOperation` impls, `JsonCodec`, `SerdeJson`, `serde_json`) |
| `strict-serde` | | `serde` + forwards `hypercurl-types/strict-serde` to reject unknown fields and unknown open-enum variants |
| `sonic-rs` | | `serde` + switches `DefaultJsonCodec` to SIMD-accelerated `SonicJson` (`sonic-rs`) |
| `signing` | | `serde` + pure-Rust `k256` canonical MsgPack & EIP-712 signing engine (`signing::*`) |
| `deflate` | | `serde` + bounded base64 & raw-DEFLATE (RFC 1951) decoders (`miniz_oxide`) for `fastAssetCtxs`, `l2`, `pac`, and `sac` |

## Quick start

Encoding and decoding a typed `/info` operation without any HTTP runtime (`serde` feature):

```rust
#[cfg(feature = "serde")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
  use hypercurl_proto::{Endpoints, HttpOperation, http::info::AllMids};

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

Deterministic monotonic nonces and endpoint resolution work with zero features enabled:

```rust
use hypercurl_proto::{Endpoints, NonceGenerator};

let endpoints = Endpoints::testnet();
assert_eq!(endpoints.info_url().as_str(), "https://api.hyperliquid-testnet.xyz/info");

let mut nonces = NonceGenerator::new();
assert_eq!(nonces.next(1_700_000_000_000), 1_700_000_000_000);
assert_eq!(nonces.next(1_700_000_000_000), 1_700_000_000_001);
```

## MSRV

MSRV: **1.95**. The MSRV may be raised in a minor release.

## Disclaimer

This project is an independent, unofficial open-source SDK developed by the TideSift Authors. It is not affiliated with, endorsed by, sponsored by, or officially connected to Hyperliquid or any of its affiliates. All product names, trademarks, and registered trademarks are the property of their respective owners.

This software is provided "as is" and "as available", without warranty of any kind, express or implied, including but not limited to warranties of merchantability, fitness for a particular purpose, accuracy, reliability, or uninterrupted operation.

Digital asset, perpetual futures, and derivatives trading involve substantial risk of loss and are not suitable for every user. You are solely responsible for your API credentials, private keys, trading strategies, order execution, risk management, and compliance with Hyperliquid's terms of service and applicable laws and regulations in your jurisdiction. Test thoroughly on testnet (where available) or with small amounts before using real funds.

Nothing in this repository constitutes financial, investment, legal, or tax advice. To the maximum extent permitted by applicable law, the authors and contributors shall not be liable for any direct, indirect, incidental, special, consequential, or punitive damages, including trading losses, missed executions, liquidations, or loss of funds or data, arising out of or in connection with the use of or inability to use this software, even if advised of the possibility of such damages.

## License

`hypercurl-proto` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[github-badge]: https://img.shields.io/badge/github-tidesift%2Fhypercurl-134E4A?style=flat-square&logo=github&logoColor=97FCE4&labelColor=0B1B19
[crates-badge]: https://img.shields.io/crates/v/hypercurl-proto?style=flat-square&logo=rust&logoColor=97FCE4&label=crates.io&labelColor=0B1B19&color=0D9488
[docs-badge]: https://img.shields.io/docsrs/hypercurl-proto?style=flat-square&logo=docsdotrs&logoColor=97FCE4&label=docs.rs&labelColor=0B1B19&color=0F766E
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/hypercurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=97FCE4&label=ci&labelColor=0B1B19
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/hypercurl?style=flat-square&logo=codecov&logoColor=50D2C1&label=coverage&labelColor=0B1B19
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1E3A36?style=flat-square&labelColor=0B1B19

[github-url]: https://github.com/tidesift/hypercurl
[crates-url]: https://crates.io/crates/hypercurl-proto
[docs-url]: https://docs.rs/hypercurl-proto
[ci-url]: https://github.com/tidesift/hypercurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/hypercurl
