# Changelog

All notable changes to this crate are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request, and `release.yml` publishes the released section as the GitHub Release notes.

## Unreleased

### Changed

- **Breaking:** `hypercurl::http::Error::Decode` now holds `FailedResponse<DecodeError>` instead of a bare `DecodeError`, preserving the full HTTP status, version, headers (including `Retry-After`), and raw body on every decode failure. Bare `DecodeError` no longer converts directly into `Error`; `Error::as_decode()` now returns `Option<&FailedResponse<DecodeError>>`, and `Error::status()` now returns `Some(status)` for every failed HTTP response (not only `DecodeError::HttpStatus`) and is no longer `const fn`.
- Re-export `FailedResponse` from `hypercurl::http` alongside `RawHttpRequest` and `RawHttpResponse`, and decode HTTP operation responses through `RawHttpResponse::decode_with`.

## 0.0.3 (2026-12-20)

### Changed

- Adopt `tidecurl-utils` (`0.0.1`) in `hypercurl-proto` for shared HTTP status/content-type/UTF-8 truncation helpers and SIMD-accelerated Base64 decoding under `deflate` (replacing the direct `base64` dependency and re-exporting `Base64Error` in `ws`).
- Adopt `tidecurl-transport` (`0.0.1`) in `hypercurl` for shared HTTP (`UreqTransport`, `ReqwestTransport`, `HttpClientOptions`, `ResolvedHttpClientOptions`, `TimeoutField`) and WebSocket (`TungsteniteTransport`, `TungsteniteConnector`, `TokioTungsteniteTransport`, `TokioTungsteniteConnector`, `WsConnectOptions`, `ResolvedWsConnectOptions`, `ReconnectPolicy`, `WsFrame`, and transport traits) adapters, removing direct `rustls`, `webpki-roots`, `futures-util`, `tungstenite`, and `tokio-tungstenite` library dependencies.

### Fixed

- Add optional `assetToFundingPremiumFormula` (`FundingPremiumFormula`) and `assetToExternalPerpPxBound` (`ExternalPerpPxBound`) fields to `hypercurl_types::info::perps::Dex` to match live Hyperliquid mainnet and testnet `perpDexs` payloads.

## 0.0.2 (2026-12-16)

### Added

- Add `hypercurl-types::ws` pure wire models covering all 28 Hyperliquid Core WebSocket subscription types, 33 server channels, `PatchField<T>` tri-state incremental diffs, and `FillDirection::NetChildVaults`.
- Add `hypercurl-proto::ws` transport-blind Sans-I/O WebSocket protocol layer (`WsSession`, `L2BookState`, `limits`, zero-copy `RawValue` envelope codecs bridging `HttpOperation` over WebSocket `post`, and optional `deflate` bounded raw-DEFLATE decoders for `fastAssetCtxs`, `l2`, `pac`, and `sac`).
- Re-export `ws` and the optional `deflate` feature from the `hypercurl` umbrella crate.
- Add `hypercurl::ws` clients (`WsOptions`, `ResolvedWsOptions`, `ReconnectPolicy`, `WsError`, transport-agnostic `SyncWsTransport`/`AsyncWsTransport` traits, synchronous `ws::Client` under `tungstenite`, and asynchronous `ws::AsyncClient` / `AsyncClientHandle` / `WsEventStream` under `tokio-tungstenite`).

### Changed

- Adopt `vitrina` (`0.1`) across `hypercurl-types`, `hypercurl-proto`, and `hypercurl` to derive constructors, getters, builders, `as_str`/`Display`, and enum helpers (`is_*`, `unwrap_*`, `try_unwrap_*`), removing `derive_more` from `hypercurl` and dropping `is_variant`, `unwrap`, and `try_unwrap` from the workspace `derive_more` features.
- `try_unwrap_*` enum helpers now return `Result<T, Self>` (`vitrina` convention) instead of `derive_more::TryUnwrapError<Self>`.
- Digit-bearing enum variant helpers now use `heck` snake_case naming (for example `is_l2`, `unwrap_l2`, `unwrap_l2_book`, `unwrap_web_data3`, and `is_base64` instead of `is_l_2`, `unwrap_l_2`, `unwrap_l_2_book`, `unwrap_web_data_3`, and `is_base_64`).
- Migrate compact string fields, error payloads, and formatting helpers across `hypercurl-types`, `hypercurl-proto`, and `hypercurl` to `packvec::Utf8Bytes` and `packvec::format_utf8bytes!` (`packvec 0.1.1` with native `vitrina` support), re-exporting `Utf8Bytes` from `hypercurl-types` and `hypercurl`.

### Fixed

- Allow `null` responses from the `userStarState` info endpoint in `UserStarState`, `Client::user_star_state`, `AsyncClient::user_star_state`, and the live fixture catalog (`Option<info::UserStarState>`).
