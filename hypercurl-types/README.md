<div align="center">

<h1>hypercurl-types</h1>

[![GitHub][github-badge]][github-url]
[![Crates.io][crates-badge]][crates-url]
[![Docs.rs][docs-badge]][docs-url]
[![CI][ci-badge]][ci-url]
[![Coverage][codecov-badge]][codecov-url]
[![License][license-badge]](#license)

**Pure wire data models and `serde` codecs for Hyperliquid's Core API.**

Typed models for `/info`, `/exchange`, `/explorer`, and `/ws` with zero HTTP transport, I/O runtime, or cryptographic dependencies.

</div>

---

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
- `Utf8Bytes`: re-export of `packvec::Utf8Bytes` for compact inline/shared UTF-8 wire strings.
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

## Disclaimer

This project is an independent, unofficial open-source SDK developed by the TideSift Authors. It is not affiliated with, endorsed by, sponsored by, or officially connected to Hyperliquid or any of its affiliates. All product names, trademarks, and registered trademarks are the property of their respective owners.

This software is provided "as is" and "as available", without warranty of any kind, express or implied, including but not limited to warranties of merchantability, fitness for a particular purpose, accuracy, reliability, or uninterrupted operation.

Digital asset, perpetual futures, and derivatives trading involve substantial risk of loss and are not suitable for every user. You are solely responsible for your API credentials, private keys, trading strategies, order execution, risk management, and compliance with Hyperliquid's terms of service and applicable laws and regulations in your jurisdiction. Test thoroughly on testnet (where available) or with small amounts before using real funds.

Nothing in this repository constitutes financial, investment, legal, or tax advice. To the maximum extent permitted by applicable law, the authors and contributors shall not be liable for any direct, indirect, incidental, special, consequential, or punitive damages, including trading losses, missed executions, liquidations, or loss of funds or data, arising out of or in connection with the use of or inability to use this software, even if advised of the possibility of such damages.

## License

`hypercurl-types` is under the terms of both the MIT license and the Apache License
(Version 2.0).

See [LICENSE-APACHE](../LICENSE-APACHE), [LICENSE-MIT](../LICENSE-MIT) for details.

Copyright (c) 2026 TideSift Authors.

[github-badge]: https://img.shields.io/badge/github-tidesift%2Fhypercurl-134E4A?style=flat-square&logo=github&logoColor=97FCE4&labelColor=0B1B19
[crates-badge]: https://img.shields.io/crates/v/hypercurl-types?style=flat-square&logo=rust&logoColor=97FCE4&label=crates.io&labelColor=0B1B19&color=0D9488
[docs-badge]: https://img.shields.io/docsrs/hypercurl-types?style=flat-square&logo=docsdotrs&logoColor=97FCE4&label=docs.rs&labelColor=0B1B19&color=0F766E
[ci-badge]: https://img.shields.io/github/actions/workflow/status/tidesift/hypercurl/ci.yml?branch=main&style=flat-square&logo=githubactions&logoColor=97FCE4&label=ci&labelColor=0B1B19
[codecov-badge]: https://img.shields.io/codecov/c/github/tidesift/hypercurl?style=flat-square&logo=codecov&logoColor=50D2C1&label=coverage&labelColor=0B1B19
[license-badge]: https://img.shields.io/badge/license-MIT%20%2F%20Apache--2.0-1E3A36?style=flat-square&labelColor=0B1B19

[github-url]: https://github.com/tidesift/hypercurl
[crates-url]: https://crates.io/crates/hypercurl-types
[docs-url]: https://docs.rs/hypercurl-types
[ci-url]: https://github.com/tidesift/hypercurl/actions/workflows/ci.yml
[codecov-url]: https://app.codecov.io/gh/tidesift/hypercurl
