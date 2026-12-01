# hypercurl-proto

Transport-blind Sans-I/O protocol layer for Hyperliquid's Core API.

`hypercurl-proto` owns no sockets, no async runtime, and no system clock. It defines:

- **Network & endpoint metadata** (`Network`, `EndpointKind`, official mainnet/testnet URLs and paths).
- **Typed HTTP operations** (`HttpOperation`, `EncodedBody`, `EncodedRequest`, `ResponseData`) pairing every Hyperliquid `/info` and `/exchange` request with its wire JSON encoding (including zero-allocation static JSON fast paths) and response decoding (including Hyperliquid wire quirks such as `perpDexs`'s leading `null`).
- **Deterministic accounting** (`NonceGenerator`, `RateLimitBudget`) driven purely by caller-supplied timestamps.

Any driver (`reqwest`, `ureq`, future `hypercurl-reactor` / `hypercurl-compio`, Browser WASM `fetch()`, Python `httpx`, C/Go FFI) can execute every operation through one uniform `encode_body` / `decode_response` surface without duplicating protocol logic.

## Features

No features are enabled by default.

- `serde`: enables JSON request encoding and response decoding (`HttpOperation` + `ResponseData` codecs).
- `strict-serde`: enables `serde` and forwards `hypercurl-types/strict-serde` to reject unknown fields.
