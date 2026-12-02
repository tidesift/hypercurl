# hypercurl

Umbrella crate for Hyperliquid's Core API: re-exports the pure data models from [`hypercurl-types`](https://docs.rs/hypercurl-types) and the Sans-I/O protocol layer from [`hypercurl-proto`](https://docs.rs/hypercurl-proto) together with HTTP request/response wrappers and optional `reqwest`/`ureq` client adapters.

## Features

No features are enabled by default.

| Feature | What it adds |
| --- | --- |
| `serde` | Serialization and deserialization for API models and protocol operations (uses `serde_json` by default). |
| `signing` | Enables `serde` and the pure-Rust `k256` EIP-712 / canonical MsgPack signing engine for `/exchange` actions. |
| `sonic-rs` | Enables `serde` and switches the default JSON codec to the SIMD-accelerated `sonic-rs` backend. |
| `strict-serde` | Enables `serde` and rejects unknown fields and unknown open-enum variants on supported models. |
| `reqwest` | Enables `serde` and the asynchronous `AsyncClient` (`reqwest`) HTTP client. |
| `ureq` | Enables `serde` and the synchronous `Client` (`ureq`) HTTP client. |
| `cli` | Enables `ureq`, `signing`, `hypercurl::cli`, and the `hypercurl` CLI binary (`/info`, `/explorer`, `/exchange` with offline `--dry-run` signing, and private HyperCore nodes). |

## CLI Usage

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

## License

`hypercurl` is dual-licensed under the MIT license and the Apache License (Version 2.0).
