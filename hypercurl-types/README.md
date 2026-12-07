<div align="center">
<h1>hypercurl-types</h1>
</div>
<div align="center">

Pure wire data models and `serde` codecs for Hyperliquid's Core API (`/info`, `/exchange`,
`/explorer`, and `/ws`) — zero HTTP transport, I/O runtime, or cryptographic dependencies.

[<img alt="github" src="https://img.shields.io/badge/github-tidesift/hypercurl-8da0cb?style=for-the-badge&logo=Github" height="22">][Github-url]
<img alt="LoC" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fgist.githubusercontent.com%2Fal8n%2F327b2a8aef9003246e45c6e47fe63937%2Fraw%2Fhypercurl-types" height="22">
[<img alt="Build" src="https://img.shields.io/github/actions/workflow/status/tidesift/hypercurl/ci.yml?logo=Github-Actions&style=for-the-badge" height="22">][CI-url]
[<img alt="codecov" src="https://img.shields.io/codecov/c/gh/tidesift/hypercurl?style=for-the-badge&logo=codecov" height="22">][codecov-url]

[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-hypercurl--types-66c2a5?style=for-the-badge&labelColor=555555&logo=docs.rs" height="20">][doc-url]
[<img alt="crates.io" src="https://img.shields.io/crates/v/hypercurl-types?style=for-the-badge&logo=rust" height="22">][crates-url]
[<img alt="crates.io" src="https://img.shields.io/crates/d/hypercurl-types?color=critical&logo=rust&style=for-the-badge" height="22">][crates-url]
<img alt="license" src="https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg?style=for-the-badge" height="22">

</div>

## What it is

`hypercurl-types` holds the pure data layer of the Hypercurl family: every request and response
type for Hyperliquid Core's `/info`, `/exchange`, `/explorer`, and WebSocket (`/ws`) APIs, with no
sockets, no HTTP client, no async runtime, and no signing dependencies.

Depend on `hypercurl-types` directly when you only need strongly-typed models (for example, in
shared domain crates, analytics pipelines, WebAssembly frontends, or custom clients).

### Module layout

- `Decimal`: exact base-10 decimal serialized strictly as a JSON string on the wire, preserving
  trailing fractional zeros for lossless round-trips and providing `.normalize()` for canonical
  `/exchange` formatting.
- `ImmutableSlice`: compact reference-counted slice wrapper for cheap cloning of read-only wire
  collections.
- `info`: models for `/info` requests and responses — native perpetuals, HIP-3 builder-deployed
  perpetual DEXs (`<dex>:<coin>` market identifiers), spot markets and tokens, prediction markets
  (HIP-4 outcomes), L2 order books, candles, fills, open/historical orders, ledgers, staking,
  borrow/lend, and vaults.
- `exchange`: typed `/exchange` L1 and user-signed actions (`OrderAction`, `CancelWire`,
  `ModifyAction`, `ScheduleCancelAction`, transfers, leverage/margin, vault & staking operations,
  HIP-3 deploy actions), `ExchangeRequest`, `UnsignedExchangeRequest`, `ExchangeResponse`, and
  `Signature`.
- `explorer`: `/explorer` RPC block, transaction, and user detail models.
- `ws`: WebSocket (`wss://api.hyperliquid.xyz/ws`) subscriptions (all 28 subscription types),
  requests (`subscribe`, `unsubscribe`, `ping`, `post`), tri-state `PatchField`, and all 33 server
  channel payloads (`WsMessage`).
- `error`: typed parsing and conversion errors.

## Feature flags

No features are enabled by default.

| Feature | Default | Enables |
|---------|:-------:|---------|
| `serde` | | `serde` `Serialize` / `Deserialize` implementations across all Hyperliquid Core API models |
| `strict-serde` | | `serde` + rejects unknown fields and unknown open-enum variants during deserialization |

## Quick start

Parsing and normalizing exact wire decimals (works with zero features enabled):

```rust
use core::str::FromStr;
use hypercurl_types::Decimal;

let wire = Decimal::from_str("95000.50")?;
assert_eq!(wire.to_string(), "95000.50");
assert_eq!(wire.normalize().to_string(), "95000.5");
# Ok::<(), hypercurl_types::error::ParseDecimalError>(())
```

Deserializing an `/info` payload (`serde` feature):

```rust
#[cfg(feature = "serde")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
  use hypercurl_types::info::AllMids;

  let mids: AllMids = serde_json::from_str(r#"{"BTC":"95000.5","ETH":"3200.0"}"#)?;
  assert_eq!(mids.len(), 2);
  Ok(())
}

#[cfg(not(feature = "serde"))]
fn main() {}
```

## MSRV

MSRV: **1.95**. The MSRV may be raised in a minor release.

## License

`hypercurl-types` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 Al Liu.

[Github-url]: https://github.com/tidesift/hypercurl/
[CI-url]: https://github.com/tidesift/hypercurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/hypercurl/
[doc-url]: https://docs.rs/hypercurl-types
[crates-url]: https://crates.io/crates/hypercurl-types
