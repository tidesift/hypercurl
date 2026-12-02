<div align="center">
<h1>hypercurl</h1>
</div>
<div align="center">

Rust models and an asynchronous HTTP client for Hyperliquid's information API.

[<img alt="github" src="https://img.shields.io/badge/github-tidesift/hypercurl-8da0cb?style=for-the-badge&logo=Github" height="22">][Github-url]
<img alt="LoC" src="https://img.shields.io/endpoint?url=https%3A%2F%2Fgist.githubusercontent.com%2Fal8n%2F327b2a8aef9003246e45c6e47fe63937%2Fraw%2Fhypercurl" height="22">
[<img alt="Build" src="https://img.shields.io/github/actions/workflow/status/tidesift/hypercurl/ci.yml?logo=Github-Actions&style=for-the-badge" height="22">][CI-url]
[<img alt="codecov" src="https://img.shields.io/codecov/c/gh/tidesift/hypercurl?style=for-the-badge&logo=codecov" height="22">][codecov-url]

[<img alt="docs.rs" src="https://img.shields.io/badge/docs.rs-hypercurl-66c2a5?style=for-the-badge&labelColor=555555&logo=data:image/svg+xml;base64,PHN2ZyByb2xlPSJpbWciIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgdmlld0JveD0iMCAwIDUxMiA1MTIiPjxwYXRoIGZpbGw9IiNmNWY1ZjUiIGQ9Ik00ODguNiAyNTAuMkwzOTIgMjE0VjEwNS41YzAtMTUtOS4zLTI4LjQtMjMuNC0zMy43bC0xMDAtMzcuNWMtOC4xLTMuMS0xNy4xLTMuMS0yNS4zIDBsLTEwMCAzNy41Yy0xNC4xIDUuMy0yMy40IDE4LjctMjMuNCAzMy43VjIxNGwtOTYuNiAzNi4yQzkuMyAyNTUuNSAwIDI2OC45IDAgMjgzLjlWMzk0YzAgMTMuNiA3LjcgMjYuMSAxOS45IDMyLjJsMTAwIDUwYzEwLjEgNS4xIDIyLjEgNS4xIDMyLjIgMGwxMDMuOS01MiAxMDMuOSA1MmMxMC4xIDUuMSAyMi4xIDUuMSAzMi4yIDBsMTAwLTUwYzEyLjItNi4xIDE5LjktMTguNiAxOS45LTMyLjJWMjgzLjljMC0xNS05LjMtMjguNC0yMy40LTMzLjd6TTM1OCAyMTQuOGwtODUgMzEuOXYtNjguMmw4NS0zN3Y3My4zek0xNTQgMTA0LjFsMTAyLTM4LjIgMTAyIDM4LjJ2LjZsLTEwMiA0MS40LTEwMi00MS40di0uNnptODQgMjkxLjFsLTg1IDQyLjV2LTc5LjFsODUtMzguOHY3NS40em0wLTExMmwtMTAyIDQxLjQtMTAyLTQxLjR2LS42bDEwMi0zOC4yIDEwMiAzOC4ydi42em0yNDAgMTEybC04NSA0Mi41di03OS4xbDg1LTM4Ljh2NzUuNHptMC0xMTJsLTEwMiA0MS40LTEwMi00MS40di0uNmwxMDItMzguMiAxMDIgMzguMnYuNnoiPjwvcGF0aD48L3N2Zz4K" height="20">][doc-url]
[<img alt="crates.io" src="https://img.shields.io/crates/v/hypercurl?style=for-the-badge&logo=data:image/svg+xml;base64,PD94bWwgdmVyc2lvbj0iMS4wIiBlbmNvZGluZz0iaXNvLTg4NTktMSI/Pg0KPCEtLSBHZW5lcmF0b3I6IEFkb2JlIElsbHVzdHJhdG9yIDE5LjAuMCwgU1ZHIEV4cG9ydCBQbHVnLUluIC4gU1ZHIFZlcnNpb246IDYuMDAgQnVpbGQgMCkgIC0tPg0KPHN2ZyB2ZXJzaW9uPSIxLjEiIGlkPSJMYXllcl8xIiB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHhtbG5zOnhsaW5rPSJodHRwOi8vd3d3LnczLm9yZy8xOTk5L3hsaW5rIiB4PSIwcHgiIHk9IjBweCINCgkgdmlld0JveD0iMCAwIDUxMiA1MTIiIHhtbDpzcGFjZT0icHJlc2VydmUiPg0KPGc+DQoJPGc+DQoJCTxwYXRoIGQ9Ik0yNTYsMEwzMS41MjgsMTEyLjIzNnYyODcuNTI4TDI1Niw1MTJsMjI0LjQ3Mi0xMTIuMjM2VjExMi4yMzZMMjU2LDB6IE0yMzQuMjc3LDQ1Mi41NjRMNzQuOTc0LDM3Mi45MTNWMTYwLjgxDQoJCQlsMTU5LjMwMyw3OS42NTFWNDUyLjU2NHogTTEwMS44MjYsMTI1LjY2MkwyNTYsNDguNTc2bDE1NC4xNzQsNzcuMDg3TDI1NiwyMDIuNzQ5TDEwMS44MjYsMTI1LjY2MnogTTQzNy4wMjYsMzcyLjkxMw0KCQkJbC0xNTkuMzAzLDc5LjY1MVYyNDAuNDYxbDE1OS4zMDMtNzkuNjUxVjM3Mi45MTN6IiBmaWxsPSIjRkZGIi8+DQoJPC9nPg0KPC9nPg0KPGc+DQo8L2c+DQo8Zz4NCjwvZz4NCjxnPg0KPC9nPg0KPGc+DQo8L2c+DQo8Zz4NCjwvZz4NCjxnPg0KPC9nPg0KPGc+DQo8L2c+DQo8Zz4NCjwvZz4NCjxnPg0KPC9nPg0KPGc+DQo8L2c+DQo8Zz4NCjwvZz4NCjxnPg0KPC9nPg0KPGc+DQo8L2c+DQo8Zz4NCjwvZz4NCjxnPg0KPC9nPg0KPC9zdmc+DQo=" height="22">][crates-url]
[<img alt="crates.io" src="https://img.shields.io/crates/d/hypercurl?color=critical&logo=data:image/svg+xml;base64,PD94bWwgdmVyc2lvbj0iMS4wIiBzdGFuZGFsb25lPSJubyI/PjwhRE9DVFlQRSBzdmcgUFVCTElDICItLy9XM0MvL0RURCBTVkcgMS4xLy9FTiIgImh0dHA6Ly93d3cudzMub3JnL0dyYXBoaWNzL1NWRy8xLjEvRFREL3N2ZzExLmR0ZCI+PHN2ZyB0PSIxNjQ1MTE3MzMyOTU5IiBjbGFzcz0iaWNvbiIgdmlld0JveD0iMCAwIDEwMjQgMTAyNCIgdmVyc2lvbj0iMS4xIiB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHAtaWQ9IjM0MjEiIGRhdGEtc3BtLWFuY2hvci1pZD0iYTMxM3guNzc4MTA2OS4wLmkzIiB3aWR0aD0iNDgiIGhlaWdodD0iNDgiIHhtbG5zOnhsaW5rPSJodHRwOi8vd3d3LnczLm9yZy8xOTk5L3hsaW5rIj48ZGVmcz48c3R5bGUgdHlwZT0idGV4dC9jc3MiPjwvc3R5bGU+PC9kZWZzPjxwYXRoIGQ9Ik00NjkuMzEyIDU3MC4yNHYtMjU2aDg1LjM3NnYyNTZoMTI4TDUxMiA3NTYuMjg4IDM0MS4zMTIgNTcwLjI0aDEyOHpNMTAyNCA2NDAuMTI4QzEwMjQgNzgyLjkxMiA5MTkuODcyIDg5NiA3ODcuNjQ4IDg5NmgtNTEyQzEyMy45MDQgODk2IDAgNzYxLjYgMCA1OTcuNTA0IDAgNDUxLjk2OCA5NC42NTYgMzMxLjUyIDIyNi40MzIgMzAyLjk3NiAyODQuMTYgMTk1LjQ1NiAzOTEuODA4IDEyOCA1MTIgMTI4YzE1Mi4zMiAwIDI4Mi4xMTIgMTA4LjQxNiAzMjMuMzkyIDI2MS4xMkM5NDEuODg4IDQxMy40NCAxMDI0IDUxOS4wNCAxMDI0IDY0MC4xOTJ6IG0tMjU5LjItMjA1LjMxMmMtMjQuNDQ4LTEyOS4wMjQtMTI4Ljg5Ni0yMjIuNzItMjUyLjgtMjIyLjcyLTk3LjI4IDAtMTgzLjA0IDU3LjM0NC0yMjQuNjQgMTQ3LjQ1NmwtOS4yOCAyMC4yMjQtMjAuOTI4IDIuOTQ0Yy0xMDMuMzYgMTQuNC0xNzguMzY4IDEwNC4zMi0xNzguMzY4IDIxNC43MiAwIDExNy45NTIgODguODMyIDIxNC40IDE5Ni45MjggMjE0LjRoNTEyYzg4LjMyIDAgMTU3LjUwNC03NS4xMzYgMTU3LjUwNC0xNzEuNzEyIDAtODguMDY0LTY1LjkyLTE2NC45MjgtMTQ0Ljk2LTE3MS43NzZsLTI5LjUwNC0yLjU2LTUuODg4LTMwLjk3NnoiIGZpbGw9IiNmZmZmZmYiIHAtaWQ9IjM0MjIiIGRhdGEtc3BtLWFuY2hvci1pZD0iYTMxM3guNzc4MTA2OS4wLmkwIiBjbGFzcz0iIj48L3BhdGg+PC9zdmc+&style=for-the-badge" height="22">][crates-url]
<img alt="license" src="https://img.shields.io/badge/License-Apache%202.0/MIT-blue.svg?style=for-the-badge&fontColor=white&logoColor=f5c076&logo=data:image/svg+xml;base64,PCFET0NUWVBFIHN2ZyBQVUJMSUMgIi0vL1czQy8vRFREIFNWRyAxLjEvL0VOIiAiaHR0cDovL3d3dy53My5vcmcvR3JhcGhpY3MvU1ZHLzEuMS9EVEQvc3ZnMTEuZHRkIj4KDTwhLS0gVXBsb2FkZWQgdG86IFNWRyBSZXBvLCB3d3cuc3ZncmVwby5jb20sIFRyYW5zZm9ybWVkIGJ5OiBTVkcgUmVwbyBNaXhlciBUb29scyAtLT4KPHN2ZyBmaWxsPSIjZmZmZmZmIiBoZWlnaHQ9IjgwMHB4IiB3aWR0aD0iODAwcHgiIHZlcnNpb249IjEuMSIgaWQ9IkNhcGFfMSIgeG1sbnM9Imh0dHA6Ly93d3cudzMub3JnLzIwMDAvc3ZnIiB4bWxuczp4bGluaz0iaHR0cDovL3d3dy53My5vcmcvMTk5OS94bGluayIgdmlld0JveD0iMCAwIDI3Ni43MTUgMjc2LjcxNSIgeG1sOnNwYWNlPSJwcmVzZXJ2ZSIgc3Ryb2tlPSIjZmZmZmZmIj4KDTxnIGlkPSJTVkdSZXBvX2JnQ2FycmllciIgc3Ryb2tlLXdpZHRoPSIwIi8+Cg08ZyBpZD0iU1ZHUmVwb190cmFjZXJDYXJyaWVyIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiLz4KDTxnIGlkPSJTVkdSZXBvX2ljb25DYXJyaWVyIj4gPGc+IDxwYXRoIGQ9Ik0xMzguMzU3LDBDNjIuMDY2LDAsMCw2Mi4wNjYsMCwxMzguMzU3czYyLjA2NiwxMzguMzU3LDEzOC4zNTcsMTM4LjM1N3MxMzguMzU3LTYyLjA2NiwxMzguMzU3LTEzOC4zNTcgUzIxNC42NDgsMCwxMzguMzU3LDB6IE0xMzguMzU3LDI1OC43MTVDNzEuOTkyLDI1OC43MTUsMTgsMjA0LjcyMywxOCwxMzguMzU3UzcxLjk5MiwxOCwxMzguMzU3LDE4IHMxMjAuMzU3LDUzLjk5MiwxMjAuMzU3LDEyMC4zNTdTMjA0LjcyMywyNTguNzE1LDEzOC4zNTcsMjU4LjcxNXoiLz4gPHBhdGggZD0iTTE5NC43OTgsMTYwLjkwM2MtNC4xODgtMi42NzctOS43NTMtMS40NTQtMTIuNDMyLDIuNzMyYy04LjY5NCwxMy41OTMtMjMuNTAzLDIxLjcwOC0zOS42MTQsMjEuNzA4IGMtMjUuOTA4LDAtNDYuOTg1LTIxLjA3OC00Ni45ODUtNDYuOTg2czIxLjA3Ny00Ni45ODYsNDYuOTg1LTQ2Ljk4NmMxNS42MzMsMCwzMC4yLDcuNzQ3LDM4Ljk2OCwyMC43MjMgYzIuNzgyLDQuMTE3LDguMzc1LDUuMjAxLDEyLjQ5NiwyLjQxOGM0LjExOC0yLjc4Miw1LjIwMS04LjM3NywyLjQxOC0xMi40OTZjLTEyLjExOC0xNy45MzctMzIuMjYyLTI4LjY0NS01My44ODItMjguNjQ1IGMtMzUuODMzLDAtNjQuOTg1LDI5LjE1Mi02NC45ODUsNjQuOTg2czI5LjE1Miw2NC45ODYsNjQuOTg1LDY0Ljk4NmMyMi4yODEsMCw0Mi43NTktMTEuMjE4LDU0Ljc3OC0zMC4wMDkgQzIwMC4yMDgsMTY5LjE0NywxOTguOTg1LDE2My41ODIsMTk0Ljc5OCwxNjAuOTAzeiIvPiA8L2c+IDwvZz4KDTwvc3ZnPg==" height="22">

</div>

## Workspace crates

| Crate | Role |
| --- | --- |
| [`hypercurl-types`](hypercurl-types) | Pure data models and wire `serde` codecs for Hyperliquid's Core API (`/info`, `/exchange`, `/explorer`; zero HTTP/I/O dependencies). |
| [`hypercurl-proto`](hypercurl-proto) | Transport-blind Sans-I/O protocol layer: typed `HttpOperation` codecs, pure-Rust MsgPack/EIP-712 signing engine, network/endpoint resolution, nonce generator, and rate-limit accounting. |
| [`hypercurl`](hypercurl) | Umbrella crate re-exporting `hypercurl-types` and `hypercurl-proto` alongside HTTP request/response wrappers, optional `reqwest`/`ureq` clients, and the optional `clap`-based `hypercurl` CLI binary (`--features cli`). |

## Installation

For a local checkout, depend on the umbrella crate or just the lower-level crates:

```toml
[dependencies]
hypercurl = { path = "../hypercurl/hypercurl", features = ["reqwest"] }
# Or synchronous HTTP via ureq:
hypercurl = { path = "../hypercurl/hypercurl", features = ["ureq"] }
# Or transport-blind Sans-I/O protocol layer (WASM / FFI / custom I/O):
hypercurl-proto = { path = "../hypercurl/hypercurl-proto", features = ["serde"] }
# Or pure data models without HTTP dependencies:
hypercurl-types = { path = "../hypercurl/hypercurl-types", features = ["serde"] }
```

## Features

No features are enabled by default.

| Feature | What it adds |
| --- | --- |
| `serde` | Serialization and deserialization for API models and protocol operations (uses `serde_json` by default). |
| `signing` | Enables `serde` and the pure-Rust `k256` EIP-712 / canonical MsgPack signing engine for `/exchange` actions. |
| `sonic-rs` | Enables `serde` and switches the default JSON codec to the SIMD-accelerated `sonic-rs` backend. |
| `strict-serde` | Enables `serde` and rejects unknown fields on supported models. |
| `reqwest` | Enables `serde` and the asynchronous `AsyncClient` (`reqwest`) adapter. |
| `ureq` | Enables `serde` and the synchronous `Client` (`ureq`) adapter. |
| `cli` | Enables `ureq`, `signing`, `hypercurl::cli`, and builds the `hypercurl` CLI binary. |

## Fixture tests

The [official Hyperliquid API documentation](https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api)
is the source for the [documented contract index](tests/fixtures/official_contract.json), including
network qualifications and deployer action variants. The [mainnet evidence index](tests/fixtures/mainnet/info_evidence.json)
records actual read-only node responses, requests, statuses, dates, and file hashes. An observed
response can differ from the documentation; expected errors are labeled separately from successful
responses, and observed endpoints not described in the reviewed request sections remain distinct.

The [typed manifest](tests/fixtures/manifest.json) defines the Rust model replay cases; the
[info catalog](tests/fixtures/info_catalog.json) lists additional read-only network requests.
Exchange samples are unsigned, offline illustrations linked to their actual source and are not
evidence of a successful transaction. Committed typed fixtures run offline. Four large testnet
catalog fixtures are representative samples; other typed baseline fixtures are complete captures.
The Rust tests deserialize, serialize, and check the wire representation, accounting for documented
null and omission behavior.

Run the committed fixtures with:

```sh
cargo test -p hypercurl --features reqwest,strict-serde --test fixture_roundtrip
```

To fetch full responses from the public mainnet and testnet endpoints and replay them locally:

```sh
scratch=$(mktemp -d)
python3 -B ci/fetch_fixtures.py --output "$scratch/responses"
HYPERCURL_FIXTURE_DIR="$scratch/responses" cargo test -p hypercurl --features reqwest,strict-serde --test fixture_roundtrip
```

The output directory must not already exist. The refresh preserves the checked-in snapshots and
writes an `index.json` with typed and raw `/info` results, expected errors, skipped cases, and
unsigned offline `/exchange` request templates and documented response examples. The official
contract index and real mainnet captures are checked independently. Two additional names mentioned
in rate-limit documentation have no verified request schema and remain unverified. It never sends, signs, or submits an exchange request. Successful captures and diagnostics remain available when a
case fails; unexpected failures make the command fail. Public `/info` requests are paced and retry
rate limits, so a full refresh takes several minutes. A capture stops attempting requests for a
network after repeated service failures; the unattempted cases are recorded as errors.

The node-only `liquidatable` case is skipped unless `--local-node-url` is given a trusted HTTPS
`/info` URL (HTTP is accepted for loopback only). Credentials, redirects, and other endpoint paths
are rejected, and the node URL is not written to the index.

Check documented request coverage and the integrity of the committed mainnet evidence with:

```sh
python3 -B ci/check_fixture_coverage.py
# Optionally check current official documentation for contract changes.
python3 -B ci/check_fixture_coverage.py --docs-live
```

## Continuous integration

| Workflow | What it runs |
| --- | --- |
| `ci.yml` | Linux formatting, linting, feature builds and offline tests, the MSRV, documentation, cross-target model checks, the address sanitizer, package dry run, and changelog validation. |
| `fixtures.yml` | Fresh `/info` captures and typed replay, unsigned offline `/exchange` fixtures, zero-secret live testnet `/exchange` signature verification, and live client tests on branch pushes and pull requests. Manual and monthly runs also check official documentation for contract changes and run the full suite. The index and captures are available as an Actions artifact. |
| `testnet-exchange.yml` | Serialized live Hyperliquid Testnet `/exchange` workflow: Tier 1 zero-secret L1 & User-Signed server recovery plus optional Tier 2 full Post-Only order lifecycle via a dedicated Testnet API Wallet inside the protected `testnet-exchange` GitHub Environment (`main` / manual / scheduled only). |
| `macos.yml`, `windows.yml` | Clippy, builds and offline feature tests on those hosts. |
| `miri-tb.yml`, `miri-sb.yml` | Offline tests under Miri's Tree Borrows and Stacked Borrows models. |
| `perf.yml` | The Criterion benchmark in smoke-test mode. |
| `coverage.yml` | Offline tests and documentation coverage, uploaded to Codecov when configured. |
| `deny.yml` | Dependency advisories, bans, licenses, and sources. |
| `loc.yml` | The lines-of-code badge, written to a gist when configured. |
| `release.yml` | Release verification and trusted publishing. |

The eight test workflows run on the default branch on the first day of each month at 03:17 UTC
(11:17 in Shanghai). GitHub can delay scheduled runs, and disabled workflows do not run.

The live fixture workflow is separate from the offline checks, so an upstream outage does not stop
those checks from running. Fetch and replay failures are reported in the live workflow.

## Releases

Release notes are maintained in [CHANGELOG.md](CHANGELOG.md). The existing
[`release.yml`](.github/workflows/release.yml) contains a template guard that rejects a package named
`hypercurl`, so it cannot publish this crate while the guard remains. Its checks also require green
CI, macOS, Windows, and both Miri workflows on the exact release commit. Trusted publishing requires a
crates.io publisher configured for this repository, workflow, and the `crates-io` GitHub environment.

#### License

`hypercurl` is under the terms of both the MIT license and the
Apache License (Version 2.0).

See [LICENSE-APACHE](LICENSE-APACHE), [LICENSE-MIT](LICENSE-MIT) for details.

Copyright (c) 2021 Al Liu.

[Github-url]: https://github.com/tidesift/hypercurl/
[CI-url]: https://github.com/tidesift/hypercurl/actions/workflows/ci.yml
[doc-url]: https://docs.rs/hypercurl
[crates-url]: https://crates.io/crates/hypercurl
[codecov-url]: https://app.codecov.io/gh/tidesift/hypercurl/
