# hypercurl-types

Pure data models and wire `serde` codecs for Hyperliquid's Core API, with no HTTP transport, I/O runtime, or cryptographic dependencies.

## Features

No features are enabled by default.

| Feature | What it adds |
| --- | --- |
| `serde` | Serialization and deserialization for Hyperliquid Core API models. |
| `strict-serde` | Enables `serde` and rejects unknown fields and unknown open-enum variants during deserialization. |

## License

`hypercurl-types` is dual-licensed under the MIT license and the Apache License (Version 2.0).
