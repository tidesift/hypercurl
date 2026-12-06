<div align="center">
<h1>hypercurl-proto</h1>
</div>
<div align="center">

Transport-blind Sans-I/O protocol layer for Hyperliquid's Core API — typed `HttpOperation`
codecs, official & private HyperCore endpoint resolution, deterministic nonce & rate-limit
accounting, and pure-Rust MsgPack / EIP-712 signing.

No sockets, no async runtime, no system clock.

[<img alt="github" src="https://img.shields.io/badge/github-tidesift/hypercurl-8da0cb?style=for-the-badge&logo=Github" height="22">][Github-url]
<img alt="LoC" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fgist.githubusercontent.com%2Fal8n%2F327b2a8aef9003246e45c6e47fe63937%2Fraw%2Fhypercurl-proto" height="22">
[<img alt="Build" src="https://img.shields.io/github/actions/workflow/status/tidesift/hypercurl/ci.yml?logo=Github-Actions&style=for-the-badge" height="22">][CI-url]
[<img alt="codecov" src="https://img.shields.io/codecov/c/gh/tidesift/hypercurl?style=for-the-badge&logo=codecov" height="22">][codecov-url]

[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-hypercurl--proto-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">][doc-url]
[<img alt="crates.io" src="https://img.shields.io/crates/v/hypercurl-proto?style=for-the-badge&logo=rust" height="22">][crates-url]
[<img alt="crates.io" src="https://img.shields.io/crates/d/hypercurl-proto?color=critical&logo=rust&style=for-the-badge" height="22">][crates-url]
<img alt="license" src="https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg?style=for-the-badge" height="22">

</div>

## What it is

`hypercurl-proto` is the transport-blind Sans-I/O protocol core for Hyperliquid's Core API. It
owns no sockets, no threads, no async runtime, and no system clock. Callers supply transport I/O
and timestamps explicitly, so the exact same protocol logic runs identically under `reqwest`,
`ureq`, future [`fulmar`] async / thread-per-core drivers, Browser WASM (`fetch()`), Python/C/Go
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

## License

`hypercurl-proto` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 Al Liu.

[`fulmar`]: https://github.com/al8n/fulmar
[Github-url]: https://github.com/tidesift/hypercurl/
[CI-url]: https://github.com/tidesift/hypercurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/hypercurl/
[doc-url]: https://docs.rs/hypercurl-proto
[crates-url]: https://crates.io/crates/hypercurl-proto
