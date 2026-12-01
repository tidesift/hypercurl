# hypercurl

Umbrella crate for Hyperliquid's Core API: re-exports the pure data models from [`hypercurl-types`](https://docs.rs/hypercurl-types) together with HTTP request/response wrappers and optional client adapters.

## Features

No features are enabled by default.

| Feature | What it adds |
| --- | --- |
| `serde` | Serialization and deserialization for API models and HTTP wrappers. |
| `strict-serde` | Enables `serde` and rejects unknown fields and unknown open-enum variants on supported models. |
| `reqwest` | Enables `serde` and the asynchronous `reqwest` HTTP client. |
| `ureq` | Enables `serde` and the `ureq` dependency. |

## License

`hypercurl` is dual-licensed under the MIT license and the Apache License (Version 2.0).
