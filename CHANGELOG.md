# Changelog

All notable changes to this crate are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request, and `release.yml` publishes the released section as the GitHub Release notes.

## Unreleased

### Added

- Add `hypercurl-types::ws` pure wire models covering all 28 Hyperliquid Core WebSocket subscription types, 33 server channels, `PatchField<T>` tri-state incremental diffs, and `FillDirection::NetChildVaults`.
- Add `hypercurl-proto::ws` transport-blind Sans-I/O WebSocket protocol layer (`WsSession`, `L2BookState`, `limits`, zero-copy `RawValue` envelope codecs bridging `HttpOperation` over WebSocket `post`, and optional `deflate` bounded raw-DEFLATE decoders for `fastAssetCtxs`, `l2`, `pac`, and `sac`).
- Re-export `ws` and the optional `deflate` feature from the `hypercurl` umbrella crate.
- Add Layer 2 `hypercurl::ws` clients (`WsOptions`, `ResolvedWsOptions`, `ReconnectPolicy`, `WsError`, transport-agnostic `SyncWsTransport`/`AsyncWsTransport` traits, synchronous `ws::Client` under `tungstenite`, and asynchronous `ws::AsyncClient` / `AsyncClientHandle` / `WsEventStream` under `tokio-tungstenite`).

### Fixed

- Allow `null` responses from the `userStarState` info endpoint in `UserStarState`, `Client::user_star_state`, `AsyncClient::user_star_state`, and the live fixture catalog (`Option<info::UserStarState>`).
