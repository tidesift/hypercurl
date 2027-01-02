# Changelog

All notable changes to this crate are documented here. The project follows semantic versioning;
before 1.0, a minor bump (0.x to 0.y) signals a breaking change.

New entries go under `## Unreleased`. A release renames that section to `## X.Y.Z (YYYY-MM-DD)` and
opens a new, empty `## Unreleased` above it. `ci/changelog.sh` checks this structure on every pull
request, and `release.yml` publishes the released section as the GitHub Release notes.

## Unreleased

### Added

- Add `Bytes`, `UnknownMessage`, and `WireWord` re-exports from `tidecurl-utils` in `hypercurl-types` and `hypercurl`, and forward `strict-serde` to `tidecurl-utils/strict-serde`.
- Add `OrderGrouping::Priority(u64)` (`{"p": u64}`), `SubBuilderFee`, `BuilderFee::sub_builders` (`s`), `CancelAction::fast` (`f`), and `CancelByCloidAction::fast` (`f`) to support Hyperliquid priority fees, sub-builder fee splits, and fast cancels.
- Add `WsPostDecodeError::UnknownResponse(UnknownMessage)` to `hypercurl-proto::ws`.
- Add `WsEvent::Connected`, `WsEvent::Disconnected(Option<Utf8Bytes>)`, `WsEvent::Unreadable(WsUnreadable)`, and `WsUnreadable` to `hypercurl-proto::ws` (re-exported by `hypercurl::ws`), alongside `WsSession::handle_disconnected_because` and `WsSession::handle_text_or_keep`.
- Emit `WsEvent::Connected` and `WsEvent::Disconnected(Some(...))` (carrying `"closed by the server"`, the transport error text, or `"no pong for <timeout> ms"`) from both `hypercurl::ws::Client` and `hypercurl::ws::AsyncClient`, including before closing when reconnection is disabled.
- Add `RequestedStakingLink`, `StakingLink::Requested`, `TokenFeeTrialEscrowEntry`, `UserFees::token_to_fee_trial_escrow`, `UserFees::token_to_fee_trial_escrow_ref`, `UserFees::last_finished_trial`, and optional `trial_min_account_value` on `VipFeeTier` and `MakerFeeTier` to match live Hyperliquid `userFees` responses.
- Add zero-secret live REST and WebSocket wire-contract tests (`tests/live_wire.rs`), an offline HTTP operation and `ExchangeAction` coverage guard (`tests/live_coverage_guard.rs`), and the `Live Public Wire` workflow (`.github/workflows/live-public.yml`) exercising all 67 public `/info`, `/explorer`, `RawInfoOp`, and `RawExplorerOp` read operations under `strict-serde` against Hyperliquid Mainnet and Testnet.
- Expand live Testnet `/exchange` coverage (`tests/exchange_testnet_live.rs`) and `.github/workflows/testnet-exchange.yml` to classify and exercise all 69 concrete `HttpOperation`s and all 61 `ExchangeAction` variants with ephemeral-only refusal isolation, weekly/manual-only scheduling, pre- and post-run (`if: always()`) account cleanup, balance-loss (`<= 1.0 USDC`) and flat-account post-run verification, low-balance (`< 100 USDC`) gating, and redacted log output.

### Changed

- **Breaking:** Make receive-side wire models open to unknown future variants by default while preserving strict rejection under `strict-serde`:
  - `Candle::interval` now holds `WireWord<CandleInterval>` while outbound `CandleInterval` remains closed.
  - `GrowthMode`, `MarginMode`, `LiquidationLeverageType`, `ValueFormat`, and `OrderSide` are now `#[non_exhaustive]` open enums with `Other(Utf8Bytes)` (removing `ParseGrowthModeError`, `ParseMarginModeError`, `ParseLiquidationLeverageTypeError`, `ParseValueFormatError`, and `ParseOrderSideError`).
  - Tagged receive unions (`TemplateRole`, `OrderStatusResponse`, `NonFundingLedgerDelta`, `PositionLeverage`, `AssetPosition`, `UserRole`, `StakingLink`, `ReferrerState`, `VaultRelationship`, `DelegatorDelta`, `OrderStatus`, `CancelStatus`, `TwapOrderStatus`, `TwapCancelStatus`, `ExchangeResponseData`, `WsL2`, `DecodedWsL2`, `WsOutcomeMetaUpdate`, `WsUserEvent`, `WsPostResponseBody`, and `WsMessage`) are now `#[non_exhaustive]` with `Other(UnknownMessage)`; `PositionLeverage::value`, `AssetPosition::position`, and `AssetPosition::into_position` now return `Option<...>`.
  - Outbound exchange and WebSocket request structs now enforce `#[serde(deny_unknown_fields)]` unconditionally under `serde`.
- **Breaking:** `hypercurl::ws::Client::next_event` now returns `Ok(WsEvent::Unreadable(_))` instead of `Err(WsError::Session(WsSessionError::Decode(_)))` when an inbound WebSocket text frame cannot be decoded, matching `hypercurl::ws::AsyncClient`.
- **Breaking:** `hypercurl::ws::Client` event-pumping methods (`next_event`, `execute_op`, `execute_signed_action`) and `hypercurl::ws::AsyncClient` connection constructors (`connect_with_connector`, `connect_resolved`) now require the transport error type to implement `core::fmt::Display` so disconnect reasons can be formatted.
- **Breaking:** `hypercurl::http::Error::Decode` now holds `FailedResponse<DecodeError>` instead of a bare `DecodeError`, preserving the full HTTP status, version, headers (including `Retry-After`), and raw body on every decode failure. Bare `DecodeError` no longer converts directly into `Error`; `Error::as_decode()` now returns `Option<&FailedResponse<DecodeError>>`, and `Error::status()` now returns `Some(status)` for every failed HTTP response (not only `DecodeError::HttpStatus`) and is no longer `const fn`.
- Re-export `FailedResponse` from `hypercurl::http` alongside `RawHttpRequest` and `RawHttpResponse`, and decode HTTP operation responses through `RawHttpResponse::decode_with`.
- Update `WsSession::handle_bytes` to record inbound activity (`last_inbound_ms`) before decoding so unreadable frames still refresh heartbeat liveness.

### Fixed

- **Breaking:** Match live Hyperliquid REST and WebSocket schemas on optional fields: `FillLiquidation::liquidated_user`, `Outcome::quote_token`, and `ActiveAssetData::mark_px` are now `Option<...>` and omitted when unset.
- Omit `false` on `ModifyAction::a`, `BatchModifyAction::a`, `CancelAction::f`, `CancelByCloidAction::f`, and `SpotDeployGenesis::no_hyperliquidity`, and omit unset `ReserveRequestWeightAction::destination` so L1 MessagePack action hashes match Hyperliquid's signing rules.
- Encode `Signature` scalars (`r` and `s`) as `0x`-prefixed lowercase hexadecimal quantities without leading zeros (`"0x0"` for zero) in both JSON and MessagePack while accepting both stripped and zero-padded `0x`-prefixed hex up to 64 digits on read; previously zero-padded scalars changed the `multiSig` action hash whenever an inner signature's `r` or `s` began with a zero hex digit, causing about one in five and a half multi-signature actions to be refused.
- **Breaking:** Match live Hyperliquid `userFees` wire payloads under `strict-serde`: `StakingUserLink` now carries a singular `trading_user: Address` (`"tradingUser"`) instead of a list `trading_users` (`"tradingUsers"`), `StakingLink` now implements `Copy`, and `UserFees::fee_trial_escrow` is now `Option<Decimal>` (omitted on live responses in favor of `tokenToFeeTrialEscrow`).
- Accept legacy positional-array explorer actions (`["PerpDexClassTransfer", ...]`) alongside standard object-encoded actions in `hypercurl_types::explorer::ActionTag` deserialization.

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
