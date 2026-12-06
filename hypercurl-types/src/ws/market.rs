use alloy_primitives::{Address, B256};
use derive_more::{From, Into, IsVariant, TryUnwrap, Unwrap};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use super::PatchField;
use crate::{
  Decimal, ImmutableSlice,
  info::{
    AllMids, L2Book, L2Level, MarketIdentifier, OrderSide, TradeId,
    perps::{self, ImpactPrices, PerpsMarketIdentifier},
    prediction::{Outcome, OutcomeId, OutcomeQuestion, QuestionId},
    spot::{self, SpotMarketIdentifier},
  },
};

/// Payload for `"channel": "allMids"` (`{"mids": { ... }}`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAllMids {
  mids: AllMids,
}

impl WsAllMids {
  /// Creates a new [`WsAllMids`] wrapper.
  #[inline(always)]
  pub const fn new(mids: AllMids) -> Self {
    Self { mids }
  }

  /// Returns the collection of mid prices.
  #[inline(always)]
  pub const fn mids(&self) -> &AllMids {
    &self.mids
  }

  /// Consumes this payload and returns the inner [`AllMids`].
  #[inline(always)]
  pub fn into_mids(self) -> AllMids {
    self.mids
  }
}

/// Public trade execution delivered inside `"channel": "trades"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTrade {
  coin: MarketIdentifier,
  side: OrderSide,
  px: Decimal,
  sz: Decimal,
  hash: B256,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  tid: TradeId,
  users: [Address; 2],
}

impl WsTrade {
  /// Returns the market identifier of the executed trade.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the aggressor side (`"B"` for buy, `"A"` for sell).
  #[inline(always)]
  pub const fn side(&self) -> OrderSide {
    self.side
  }

  /// Returns the execution price.
  #[inline(always)]
  pub const fn px(&self) -> &Decimal {
    &self.px
  }

  /// Returns the executed size.
  #[inline(always)]
  pub const fn sz(&self) -> &Decimal {
    &self.sz
  }

  /// Returns the L1 transaction hash.
  #[inline(always)]
  pub const fn hash(&self) -> &B256 {
    &self.hash
  }

  /// Returns the UTC block timestamp of the trade.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the trade ID (50-bit hash of buyer/seller order IDs).
  #[inline(always)]
  pub const fn tid(&self) -> TradeId {
    self.tid
  }

  /// Returns `[buyer, seller]` addresses for this trade.
  #[inline(always)]
  pub const fn users(&self) -> &[Address; 2] {
    &self.users
  }

  /// Returns the buyer address (`users()[0]`).
  #[inline(always)]
  pub const fn buyer(&self) -> Address {
    self.users[0]
  }

  /// Returns the seller address (`users()[1]`).
  #[inline(always)]
  pub const fn seller(&self) -> Address {
    self.users[1]
  }
}

/// Top-of-book (best bid / best offer) update delivered on `"channel": "bbo"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsBbo {
  coin: MarketIdentifier,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  bbo: [Option<L2Level>; 2],
}

impl WsBbo {
  /// Returns the market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the UTC block timestamp.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the raw `[best_bid, best_ask]` pair.
  #[inline(always)]
  pub const fn bbo(&self) -> &[Option<L2Level>; 2] {
    &self.bbo
  }

  /// Returns the best bid level, if the bid side is non-empty.
  #[inline(always)]
  pub const fn best_bid(&self) -> Option<&L2Level> {
    self.bbo[0].as_ref()
  }

  /// Returns the best ask level, if the ask side is non-empty.
  #[inline(always)]
  pub const fn best_ask(&self) -> Option<&L2Level> {
    self.bbo[1].as_ref()
  }
}

/// Added or modified price level inside an incremental [`WsL2Diff`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsL2LevelUpdate {
  #[cfg_attr(feature = "serde", serde(rename = "p"))]
  px: Decimal,
  #[cfg_attr(feature = "serde", serde(rename = "s"))]
  sz: Decimal,
}

impl WsL2LevelUpdate {
  /// Creates a new [`WsL2LevelUpdate`].
  #[inline(always)]
  pub const fn new(px: Decimal, sz: Decimal) -> Self {
    Self { px, sz }
  }

  /// Returns the level price (wire field `"p"`).
  #[inline(always)]
  pub const fn px(&self) -> &Decimal {
    &self.px
  }

  /// Returns the resting size at this price level (wire field `"s"`).
  #[inline(always)]
  pub const fn sz(&self) -> &Decimal {
    &self.sz
  }
}

/// Incremental L2 order book diff delivered on `"channel": "l2"` (either uncompressed under
/// `"u"` or decoded from base64 + raw DEFLATE under `"c"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsL2Diff {
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  coin: MarketIdentifier,
  #[cfg_attr(
    feature = "serde",
    serde(rename = "t", with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  #[cfg_attr(feature = "serde", serde(rename = "l"))]
  levels: [ImmutableSlice<WsL2LevelUpdate>; 2],
  #[cfg_attr(feature = "serde", serde(rename = "r"))]
  removed: [ImmutableSlice<usize>; 2],
}

impl WsL2Diff {
  /// Returns the market identifier (wire field `"c"`).
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the UTC block timestamp of this diff (wire field `"t"`).
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the `[bids, asks]` levels added or updated by price (wire field `"l"`).
  #[inline(always)]
  pub const fn levels(&self) -> &[ImmutableSlice<WsL2LevelUpdate>; 2] {
    &self.levels
  }

  /// Returns added or updated bid levels (`levels()[0]`).
  #[inline(always)]
  pub fn bid_updates(&self) -> &[WsL2LevelUpdate] {
    self.levels[0].as_ref()
  }

  /// Returns added or updated ask levels (`levels()[1]`).
  #[inline(always)]
  pub fn ask_updates(&self) -> &[WsL2LevelUpdate] {
    self.levels[1].as_ref()
  }

  /// Returns `[bid_indices, ask_indices]` removed from the previous book before applying
  /// [`levels`](Self::levels) (wire field `"r"`).
  #[inline(always)]
  pub const fn removed(&self) -> &[ImmutableSlice<usize>; 2] {
    &self.removed
  }

  /// Returns removed bid indices (`removed()[0]`).
  #[inline(always)]
  pub fn removed_bids(&self) -> &[usize] {
    self.removed[0].as_ref()
  }

  /// Returns removed ask indices (`removed()[1]`).
  #[inline(always)]
  pub fn removed_asks(&self) -> &[usize] {
    self.removed[1].as_ref()
  }
}

/// Wire payload delivered on `"channel": "l2"`: an initial [`L2Book`] snapshot (`"s"`),
/// an uncompressed [`WsL2Diff`] (`"u"`), or a base64 + raw-DEFLATE compressed diff (`"c"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum WsL2 {
  /// Initial L2 book snapshot with up to 20 levels per side (wire key `"s"`).
  #[cfg_attr(feature = "serde", serde(rename = "s"))]
  Snapshot(L2Book),
  /// Uncompressed incremental diff (wire key `"u"`).
  #[cfg_attr(feature = "serde", serde(rename = "u"))]
  UncompressedDiff(WsL2Diff),
  /// Base64-encoded raw DEFLATE (RFC 1951) compressed [`WsL2Diff`] JSON (wire key `"c"`).
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  CompressedDiff(String),
}

/// Real-time perpetual asset context delivered on `"channel": "activeAssetCtx"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsActiveAssetCtx {
  coin: PerpsMarketIdentifier,
  ctx: perps::AssetContext,
}

impl WsActiveAssetCtx {
  /// Returns the perpetual market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &PerpsMarketIdentifier {
    &self.coin
  }

  /// Returns the perpetual asset context.
  #[inline(always)]
  pub const fn ctx(&self) -> &perps::AssetContext {
    &self.ctx
  }
}

/// Real-time spot asset context delivered on `"channel": "activeSpotAssetCtx"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsActiveSpotAssetCtx {
  coin: MarketIdentifier,
  ctx: spot::AssetContext,
}

impl WsActiveSpotAssetCtx {
  /// Returns the spot market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the spot asset context.
  #[inline(always)]
  pub const fn ctx(&self) -> &spot::AssetContext {
    &self.ctx
  }
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[dex, ctxs]` tuple entry inside [`WsAllDexsAssetCtxs`].
    DexAssetContexts {
      dex: SmolStr => "perpetual DEX name (empty string for the native DEX)",
      ctxs: ImmutableSlice<perps::AssetContext> => "perpetual asset contexts ordered by universe index",
    }
  ),
);

/// Perpetual asset contexts across all DEXs delivered on `"channel": "allDexsAssetCtxs"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAllDexsAssetCtxs {
  ctxs: ImmutableSlice<DexAssetContexts>,
}

impl WsAllDexsAssetCtxs {
  /// Returns the `[dex, ctxs]` list across all perpetual DEXs.
  #[inline(always)]
  pub fn ctxs(&self) -> &[DexAssetContexts] {
    self.ctxs.as_ref()
  }
}

/// Incremental mark/mid price update for a single market inside decoded `fastAssetCtxs`.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FastAssetContext {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_px: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "PatchField::is_unchanged")
  )]
  mid_px: PatchField<Decimal>,
}

impl FastAssetContext {
  /// Returns the updated mark price, if changed in this message.
  #[inline(always)]
  pub const fn mark_px(&self) -> Option<&Decimal> {
    self.mark_px.as_ref()
  }

  /// Returns the tri-state mid price patch (`Unchanged`, `Clear` on `null`, or `Set(px)`).
  #[inline(always)]
  pub const fn mid_px(&self) -> PatchField<Decimal> {
    self.mid_px
  }
}

/// One `(coin, ctx)` entry inside [`WsFastAssetCtxs`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FastAssetContextEntry {
  coin: MarketIdentifier,
  ctx: FastAssetContext,
}

impl FastAssetContextEntry {
  /// Returns the market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the mark/mid context patch.
  #[inline(always)]
  pub const fn ctx(&self) -> &FastAssetContext {
    &self.ctx
  }
}

/// Decoded JSON body of `"channel": "fastAssetCtxs"` (`Record<MarketIdentifier, FastAssetContext>`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, From, Into)]
#[repr(transparent)]
pub struct WsFastAssetCtxs(Vec<FastAssetContextEntry>);

impl WsFastAssetCtxs {
  /// Returns all entries as a slice.
  #[inline(always)]
  pub fn as_slice(&self) -> &[FastAssetContextEntry] {
    &self.0
  }

  /// Consumes the collection and returns the underlying vector.
  #[inline(always)]
  pub fn into_vec(self) -> Vec<FastAssetContextEntry> {
    self.0
  }
}

impl core::ops::Deref for WsFastAssetCtxs {
  type Target = [FastAssetContextEntry];

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

/// Partial perpetual asset context diff inside decoded `"channel": "pac"`.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpsAssetContextDiff {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_day_px: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  day_ntl_vlm: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_px: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "PatchField::is_unchanged")
  )]
  mid_px: PatchField<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  funding: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  open_interest: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "PatchField::is_unchanged")
  )]
  premium: PatchField<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  oracle_px: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "PatchField::is_unchanged")
  )]
  impact_pxs: PatchField<ImpactPrices>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  day_base_vlm: Option<Decimal>,
}

impl PerpsAssetContextDiff {
  /// Returns `true` if no fields changed (`{}`).
  #[inline(always)]
  pub const fn is_empty(&self) -> bool {
    self.prev_day_px.is_none()
      && self.day_ntl_vlm.is_none()
      && self.mark_px.is_none()
      && self.mid_px.is_unchanged()
      && self.funding.is_none()
      && self.open_interest.is_none()
      && self.premium.is_unchanged()
      && self.oracle_px.is_none()
      && self.impact_pxs.is_unchanged()
      && self.day_base_vlm.is_none()
  }

  /// Returns the updated previous day's price, if changed.
  #[inline(always)]
  pub const fn prev_day_px(&self) -> Option<&Decimal> {
    self.prev_day_px.as_ref()
  }

  /// Returns the updated 24h notional volume, if changed.
  #[inline(always)]
  pub const fn day_ntl_vlm(&self) -> Option<&Decimal> {
    self.day_ntl_vlm.as_ref()
  }

  /// Returns the updated mark price, if changed.
  #[inline(always)]
  pub const fn mark_px(&self) -> Option<&Decimal> {
    self.mark_px.as_ref()
  }

  /// Returns the tri-state mid price patch.
  #[inline(always)]
  pub const fn mid_px(&self) -> PatchField<Decimal> {
    self.mid_px
  }

  /// Returns the updated funding rate, if changed.
  #[inline(always)]
  pub const fn funding(&self) -> Option<&Decimal> {
    self.funding.as_ref()
  }

  /// Returns the updated open interest, if changed.
  #[inline(always)]
  pub const fn open_interest(&self) -> Option<&Decimal> {
    self.open_interest.as_ref()
  }

  /// Returns the tri-state premium patch.
  #[inline(always)]
  pub const fn premium(&self) -> PatchField<Decimal> {
    self.premium
  }

  /// Returns the updated oracle price, if changed.
  #[inline(always)]
  pub const fn oracle_px(&self) -> Option<&Decimal> {
    self.oracle_px.as_ref()
  }

  /// Returns the tri-state impact prices patch.
  #[inline(always)]
  pub const fn impact_pxs(&self) -> PatchField<ImpactPrices> {
    self.impact_pxs
  }

  /// Returns the updated 24h base volume, if changed.
  #[inline(always)]
  pub const fn day_base_vlm(&self) -> Option<&Decimal> {
    self.day_base_vlm.as_ref()
  }
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[dex, diffs]` tuple entry inside decoded [`WsPac`].
    DexPerpsAssetContextDiffs {
      dex: SmolStr => "perpetual DEX name (empty string for the native DEX)",
      ctxs: ImmutableSlice<PerpsAssetContextDiff> => "positional asset context diffs for this DEX",
    }
  ),
);

/// Decoded JSON body of `"channel": "pac"` (`Array<[dex, Array<PerpsAssetContextDiff>]>`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct WsPac(Vec<DexPerpsAssetContextDiffs>);

impl WsPac {
  /// Returns all DEX entries as a slice.
  #[inline(always)]
  pub fn as_slice(&self) -> &[DexPerpsAssetContextDiffs] {
    &self.0
  }

  /// Consumes the collection and returns the underlying vector.
  #[inline(always)]
  pub fn into_vec(self) -> Vec<DexPerpsAssetContextDiffs> {
    self.0
  }
}

impl core::ops::Deref for WsPac {
  type Target = [DexPerpsAssetContextDiffs];

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

/// Partial spot asset context diff inside decoded `"channel": "sac"`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotAssetContextDiff {
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_day_px: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  day_ntl_vlm: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_px: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "PatchField::is_unchanged")
  )]
  mid_px: PatchField<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  circulating_supply: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  coin: Option<SpotMarketIdentifier>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  total_supply: Option<Decimal>,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  day_base_vlm: Option<Decimal>,
}

impl SpotAssetContextDiff {
  /// Returns the updated previous day's price, if changed.
  #[inline(always)]
  pub const fn prev_day_px(&self) -> Option<&Decimal> {
    self.prev_day_px.as_ref()
  }

  /// Returns the updated 24h notional volume, if changed.
  #[inline(always)]
  pub const fn day_ntl_vlm(&self) -> Option<&Decimal> {
    self.day_ntl_vlm.as_ref()
  }

  /// Returns the updated mark price, if changed.
  #[inline(always)]
  pub const fn mark_px(&self) -> Option<&Decimal> {
    self.mark_px.as_ref()
  }

  /// Returns the tri-state mid price patch.
  #[inline(always)]
  pub const fn mid_px(&self) -> PatchField<Decimal> {
    self.mid_px
  }

  /// Returns the updated circulating supply, if changed.
  #[inline(always)]
  pub const fn circulating_supply(&self) -> Option<&Decimal> {
    self.circulating_supply.as_ref()
  }

  /// Returns the spot market identifier, if present in the diff.
  #[inline(always)]
  pub const fn coin(&self) -> Option<&SpotMarketIdentifier> {
    self.coin.as_ref()
  }

  /// Returns the updated total supply, if changed.
  #[inline(always)]
  pub const fn total_supply(&self) -> Option<&Decimal> {
    self.total_supply.as_ref()
  }

  /// Returns the updated 24h base volume, if changed.
  #[inline(always)]
  pub const fn day_base_vlm(&self) -> Option<&Decimal> {
    self.day_base_vlm.as_ref()
  }
}

/// One `(coin, ctx)` entry inside [`WsSac`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SpotAssetContextDiffEntry {
  coin: MarketIdentifier,
  ctx: SpotAssetContextDiff,
}

impl SpotAssetContextDiffEntry {
  /// Returns the market identifier key.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the spot asset context diff.
  #[inline(always)]
  pub const fn ctx(&self) -> &SpotAssetContextDiff {
    &self.ctx
  }
}

/// Decoded JSON body of `"channel": "sac"` (`Record<MarketIdentifier, SpotAssetContextDiff>`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, From, Into)]
#[repr(transparent)]
pub struct WsSac(Vec<SpotAssetContextDiffEntry>);

impl WsSac {
  /// Returns all entries as a slice.
  #[inline(always)]
  pub fn as_slice(&self) -> &[SpotAssetContextDiffEntry] {
    &self.0
  }

  /// Consumes the collection and returns the underlying vector.
  #[inline(always)]
  pub fn into_vec(self) -> Vec<SpotAssetContextDiffEntry> {
    self.0
  }
}

impl core::ops::Deref for WsSac {
  type Target = [SpotAssetContextDiffEntry];

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

/// Single event entry delivered inside `"channel": "outcomeMetaUpdates"`.
#[derive(Debug, Clone, PartialEq, Eq, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum WsOutcomeMetaUpdate {
  /// A new HIP-4 prediction outcome was created (`"outcomeCreated"`).
  OutcomeCreated(Outcome),
  /// A prediction outcome settled (`"outcomeSettled"`).
  OutcomeSettled(OutcomeId),
  /// A prediction question specification was created or updated (`"questionUpdated"`).
  QuestionUpdated(OutcomeQuestion),
  /// A prediction question settled (`"questionSettled"`).
  QuestionSettled(QuestionId),
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt;
  use serde::{
    Deserializer, Serializer,
    de::{MapAccess, Visitor},
    ser::SerializeMap,
  };

  impl Serialize for WsFastAssetCtxs {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut map = serializer.serialize_map(Some(self.0.len()))?;
      for entry in &self.0 {
        map.serialize_entry(&entry.coin, &entry.ctx)?;
      }
      map.end()
    }
  }

  impl<'de> Deserialize<'de> for WsFastAssetCtxs {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct FastVisitor;

      impl<'de> Visitor<'de> for FastVisitor {
        type Value = WsFastAssetCtxs;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a map of market identifiers to fast asset contexts")
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
          M: MapAccess<'de>,
        {
          let max_initial = (1024 * 1024usize)
            .checked_div(core::mem::size_of::<FastAssetContextEntry>())
            .unwrap_or(0);
          let capacity = map.size_hint().unwrap_or_default().min(max_initial);
          let mut entries = Vec::with_capacity(capacity);
          while let Some((coin, ctx)) = map.next_entry()? {
            entries.push(FastAssetContextEntry { coin, ctx });
          }
          Ok(WsFastAssetCtxs(entries))
        }
      }

      deserializer.deserialize_map(FastVisitor)
    }
  }

  impl Serialize for WsSac {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut map = serializer.serialize_map(Some(self.0.len()))?;
      for entry in &self.0 {
        map.serialize_entry(&entry.coin, &entry.ctx)?;
      }
      map.end()
    }
  }

  impl<'de> Deserialize<'de> for WsSac {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct SacVisitor;

      impl<'de> Visitor<'de> for SacVisitor {
        type Value = WsSac;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a map of market identifiers to spot asset context diffs")
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
          M: MapAccess<'de>,
        {
          let max_initial = (1024 * 1024usize)
            .checked_div(core::mem::size_of::<SpotAssetContextDiffEntry>())
            .unwrap_or(0);
          let capacity = map.size_hint().unwrap_or_default().min(max_initial);
          let mut entries = Vec::with_capacity(capacity);
          while let Some((coin, ctx)) = map.next_entry()? {
            entries.push(SpotAssetContextDiffEntry { coin, ctx });
          }
          Ok(WsSac(entries))
        }
      }

      deserializer.deserialize_map(SacVisitor)
    }
  }
};
