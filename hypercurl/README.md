# hypercurl

Umbrella crate for Hyperliquid's Core API: re-exports the pure data models from [`hypercurl-types`](https://docs.rs/hypercurl-types) and the Sans-I/O protocol layer from [`hypercurl-proto`](https://docs.rs/hypercurl-proto) together with HTTP request/response wrappers and optional `reqwest`/`ureq` client adapters.

## Features

No features are enabled by default.

| Feature | What it adds |
| --- | --- |
| `serde` | Serialization and deserialization for API models and protocol operations (uses `serde_json` by default). |
| `sonic-rs` | Enables `serde` and switches the default JSON codec to the SIMD-accelerated `sonic-rs` backend. |
| `strict-serde` | Enables `serde` and rejects unknown fields and unknown open-enum variants on supported models. |
| `reqwest` | Enables `serde` and the asynchronous `AsyncClient` (`reqwest`) HTTP client. |
| `ureq` | Enables `serde` and the synchronous `Client` (`ureq`) HTTP client. |

## License

`hypercurl` is dual-licensed under the MIT license and the Apache License (Version 2.0).
