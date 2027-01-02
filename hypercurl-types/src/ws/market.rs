use alloy_primitives::{Address, B256};
use derive_more::{From, Into};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use super::PatchField;
use crate::{
  Decimal, ImmutableSlice, UnknownMessage, Utf8Bytes,
  info::{
    AllMids, L2Book, L2Level, MarketIdentifier, OrderSide, TradeId,
    perps::{self, ImpactPrices, PerpsMarketIdentifier},
    prediction::{Outcome, OutcomeId, OutcomeQuestion, QuestionId},
    spot::{self, SpotMarketIdentifier},
  },
};

/// Payload for `"channel": "allMids"` (`{"mids": { ... }}`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  get(const, attrs(inline)),
  into(attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAllMids {
  /// The collection of mid prices.
  mids: AllMids,
}

/// Public trade execution delivered inside `"channel": "trades"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTrade {
  /// The market identifier of the executed trade.
  coin: MarketIdentifier,
  /// The aggressor side (`"B"` for buy, `"A"` for sell).
  side: OrderSide,
  /// The execution price.
  px: Decimal,
  /// The executed size.
  sz: Decimal,
  /// The L1 transaction hash.
  #[view(get(by = ref))]
  hash: B256,
  /// The UTC block timestamp of the trade.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  /// The trade ID (50-bit hash of buyer/seller order IDs).
  tid: TradeId,
  /// `[buyer, seller]` addresses for this trade.
  #[view(get(by = ref))]
  users: [Address; 2],
}

impl WsTrade {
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsBbo {
  /// The market identifier.
  coin: MarketIdentifier,
  /// The UTC block timestamp.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  /// The raw `[best_bid, best_ask]` pair.
  #[view(get(by = ref))]
  bbo: [Option<L2Level>; 2],
}

impl WsBbo {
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsL2LevelUpdate {
  /// The level price (wire field `"p"`).
  #[cfg_attr(feature = "serde", serde(rename = "p"))]
  px: Decimal,
  /// The resting size at this price level (wire field `"s"`).
  #[cfg_attr(feature = "serde", serde(rename = "s"))]
  sz: Decimal,
}

/// Incremental L2 order book diff delivered on `"channel": "l2"` (either uncompressed under
/// `"u"` or decoded from base64 + raw DEFLATE under `"c"`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsL2Diff {
  /// The market identifier (wire field `"c"`).
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  coin: MarketIdentifier,
  /// The UTC block timestamp of this diff (wire field `"t"`).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(rename = "t", with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  /// The `[bids, asks]` levels added or updated by price (wire field `"l"`).
  #[view(get(by = ref))]
  #[cfg_attr(feature = "serde", serde(rename = "l"))]
  levels: [ImmutableSlice<WsL2LevelUpdate>; 2],
  /// `[bid_indices, ask_indices]` removed from the previous book before applying
  /// [`levels`](Self::levels) (wire field `"r"`).
  #[view(get(by = ref))]
  #[cfg_attr(feature = "serde", serde(rename = "r"))]
  removed: [ImmutableSlice<usize>; 2],
}

impl WsL2Diff {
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
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsL2 {
  /// Initial L2 book snapshot with up to 20 levels per side (wire key `"s"`).
  Snapshot(L2Book),
  /// Uncompressed incremental diff (wire key `"u"`).
  UncompressedDiff(WsL2Diff),
  /// Base64-encoded raw DEFLATE (RFC 1951) compressed [`WsL2Diff`] JSON (wire key `"c"`).
  CompressedDiff(String),
  /// An L2 payload variant not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// payload value written anew as JSON.
  Other(UnknownMessage),
}

/// Real-time perpetual asset context delivered on `"channel": "activeAssetCtx"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsActiveAssetCtx {
  /// The perpetual market identifier.
  coin: PerpsMarketIdentifier,
  /// The perpetual asset context.
  ctx: perps::AssetContext,
}

/// Real-time spot asset context delivered on `"channel": "activeSpotAssetCtx"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsActiveSpotAssetCtx {
  /// The spot market identifier.
  coin: MarketIdentifier,
  /// The spot asset context.
  ctx: spot::AssetContext,
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[dex, ctxs]` tuple entry inside [`WsAllDexsAssetCtxs`].
    DexAssetContexts {
      dex: Utf8Bytes => "perpetual DEX name (empty string for the native DEX)",
      ctxs: ImmutableSlice<perps::AssetContext> => "perpetual asset contexts ordered by universe index",
    }
  ),
);

/// Perpetual asset contexts across all DEXs delivered on `"channel": "allDexsAssetCtxs"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAllDexsAssetCtxs {
  /// The `[dex, ctxs]` list across all perpetual DEXs.
  ctxs: ImmutableSlice<DexAssetContexts>,
}

/// Incremental mark/mid price update for a single market inside decoded `fastAssetCtxs`.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FastAssetContext {
  /// The updated mark price, if changed in this message.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_px: Option<Decimal>,
  /// The tri-state mid price patch (`Unchanged`, `Clear` on `null`, or `Set(px)`).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "PatchField::is_unchanged")
  )]
  mid_px: PatchField<Decimal>,
}

/// One `(coin, ctx)` entry inside [`WsFastAssetCtxs`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct FastAssetContextEntry {
  /// The market identifier.
  coin: MarketIdentifier,
  /// The mark/mid context patch.
  ctx: FastAssetContext,
}

/// Decoded JSON body of `"channel": "fastAssetCtxs"` (`Record<MarketIdentifier, FastAssetContext>`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, From, Into, View)]
#[view(get(attrs(inline)), into(attrs(inline)))]
#[repr(transparent)]
pub struct WsFastAssetCtxs(
  /// All entries as a slice.
  #[view(get(rename = as_slice), into(rename = into_vec))]
  Vec<FastAssetContextEntry>,
);

impl core::ops::Deref for WsFastAssetCtxs {
  type Target = [FastAssetContextEntry];

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

/// Partial perpetual asset context diff inside decoded `"channel": "pac"`.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PerpsAssetContextDiff {
  /// The updated previous day's price, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_day_px: Option<Decimal>,
  /// The updated 24h notional volume, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  day_ntl_vlm: Option<Decimal>,
  /// The updated mark price, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_px: Option<Decimal>,
  /// The tri-state mid price patch.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "PatchField::is_unchanged")
  )]
  mid_px: PatchField<Decimal>,
  /// The updated funding rate, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  funding: Option<Decimal>,
  /// The updated open interest, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  open_interest: Option<Decimal>,
  /// The tri-state premium patch.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "PatchField::is_unchanged")
  )]
  premium: PatchField<Decimal>,
  /// The updated oracle price, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  oracle_px: Option<Decimal>,
  /// The tri-state impact prices patch.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "PatchField::is_unchanged")
  )]
  impact_pxs: PatchField<ImpactPrices>,
  /// The updated 24h base volume, if changed.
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
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[dex, diffs]` tuple entry inside decoded [`WsPac`].
    DexPerpsAssetContextDiffs {
      dex: Utf8Bytes => "perpetual DEX name (empty string for the native DEX)",
      ctxs: ImmutableSlice<PerpsAssetContextDiff> => "positional asset context diffs for this DEX",
    }
  ),
);

/// Decoded JSON body of `"channel": "pac"` (`Array<[dex, Array<PerpsAssetContextDiff>]>`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, From, Into, View)]
#[view(get(attrs(inline)), into(attrs(inline)))]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct WsPac(
  /// All DEX entries as a slice.
  #[view(get(rename = as_slice), into(rename = into_vec))]
  Vec<DexPerpsAssetContextDiffs>,
);

impl core::ops::Deref for WsPac {
  type Target = [DexPerpsAssetContextDiffs];

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

/// Partial spot asset context diff inside decoded `"channel": "sac"`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SpotAssetContextDiff {
  /// The updated previous day's price, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  prev_day_px: Option<Decimal>,
  /// The updated 24h notional volume, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  day_ntl_vlm: Option<Decimal>,
  /// The updated mark price, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mark_px: Option<Decimal>,
  /// The tri-state mid price patch.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "PatchField::is_unchanged")
  )]
  mid_px: PatchField<Decimal>,
  /// The updated circulating supply, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  circulating_supply: Option<Decimal>,
  /// The spot market identifier, if present in the diff.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  coin: Option<SpotMarketIdentifier>,
  /// The updated total supply, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  total_supply: Option<Decimal>,
  /// The updated 24h base volume, if changed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  day_base_vlm: Option<Decimal>,
}

/// One `(coin, ctx)` entry inside [`WsSac`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct SpotAssetContextDiffEntry {
  /// The market identifier key.
  coin: MarketIdentifier,
  /// The spot asset context diff.
  ctx: SpotAssetContextDiff,
}

/// Decoded JSON body of `"channel": "sac"` (`Record<MarketIdentifier, SpotAssetContextDiff>`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, From, Into, View)]
#[view(get(attrs(inline)), into(attrs(inline)))]
#[repr(transparent)]
pub struct WsSac(
  /// All entries as a slice.
  #[view(get(rename = as_slice), into(rename = into_vec))]
  Vec<SpotAssetContextDiffEntry>,
);

impl core::ops::Deref for WsSac {
  type Target = [SpotAssetContextDiffEntry];

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    &self.0
  }
}

/// Single event entry delivered inside `"channel": "outcomeMetaUpdates"`.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsOutcomeMetaUpdate {
  /// A new HIP-4 prediction outcome was created (`"outcomeCreated"`).
  OutcomeCreated(Outcome),
  /// A prediction outcome settled (`"outcomeSettled"`).
  OutcomeSettled(OutcomeId),
  /// A prediction question specification was created or updated (`"questionUpdated"`).
  QuestionUpdated(OutcomeQuestion),
  /// A prediction question settled (`"questionSettled"`).
  QuestionSettled(QuestionId),
  /// An outcome metadata update variant not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// update value written anew as JSON.
  Other(UnknownMessage),
}

#[cfg(feature = "serde")]
const _: () = {
  #[cfg(not(feature = "strict-serde"))]
  use crate::utils::serde::unknown_json::{unknown_from_buffered, unknown_from_map_entries};
  use core::fmt;
  use serde::{
    Deserializer, Serializer,
    de::{Error, IgnoredAny, MapAccess, Visitor},
    ser::SerializeMap,
  };
  #[cfg(not(feature = "strict-serde"))]
  use tidecurl_utils::serde_ext::BufferedValue;

  impl Serialize for WsL2 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Snapshot(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("s", v)?;
          map.end()
        }
        Self::UncompressedDiff(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("u", v)?;
          map.end()
        }
        Self::CompressedDiff(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("c", v)?;
          map.end()
        }
        Self::Other(unknown) => serializer.serialize_str(unknown.name()),
      }
    }
  }

  impl<'de> Deserialize<'de> for WsL2 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      const KNOWN: &[&str] = &["s", "u", "c"];

      struct WsL2Visitor;

      impl<'de> Visitor<'de> for WsL2Visitor {
        type Value = WsL2;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("an externally tagged L2 payload object (`s`, `u`, or `c`)")
        }

        fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
          if KNOWN.contains(&value) {
            return Err(Error::custom(format_args!(
              "L2 variant `{value}` requires a payload object"
            )));
          }
          #[cfg(feature = "strict-serde")]
          return Err(Error::unknown_variant(value, KNOWN));
          #[cfg(not(feature = "strict-serde"))]
          Ok(WsL2::Other(unknown_from_buffered(
            Utf8Bytes::copy_from_str(value),
            &BufferedValue::Str(value.to_owned()),
          )))
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
          let Some(key) = map.next_key::<Utf8Bytes>()? else {
            return Err(Error::custom("empty WsL2 object"));
          };
          let parsed = match key.as_str() {
            "s" => WsL2::Snapshot(map.next_value()?),
            "u" => WsL2::UncompressedDiff(map.next_value()?),
            "c" => WsL2::CompressedDiff(map.next_value()?),
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(key.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              {
                let first_val: BufferedValue = map.next_value()?;
                let mut entries = vec![(BufferedValue::Str(key.as_str().to_owned()), first_val)];
                while let Some((k, v)) = map.next_entry::<Utf8Bytes, BufferedValue>()? {
                  entries.push((BufferedValue::Str(k.as_str().to_owned()), v));
                }
                return Ok(WsL2::Other(unknown_from_map_entries(key, entries)));
              }
            }
          };
          if map.next_key::<IgnoredAny>()?.is_some() {
            return Err(Error::custom("expected single-entry WsL2 object"));
          }
          Ok(parsed)
        }
      }

      deserializer.deserialize_any(WsL2Visitor)
    }
  }

  impl Serialize for WsOutcomeMetaUpdate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::OutcomeCreated(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("outcomeCreated", v)?;
          map.end()
        }
        Self::OutcomeSettled(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("outcomeSettled", v)?;
          map.end()
        }
        Self::QuestionUpdated(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("questionUpdated", v)?;
          map.end()
        }
        Self::QuestionSettled(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("questionSettled", v)?;
          map.end()
        }
        Self::Other(unknown) => serializer.serialize_str(unknown.name()),
      }
    }
  }

  impl<'de> Deserialize<'de> for WsOutcomeMetaUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      const KNOWN: &[&str] = &[
        "outcomeCreated",
        "outcomeSettled",
        "questionUpdated",
        "questionSettled",
      ];

      struct WsOutcomeMetaUpdateVisitor;

      impl<'de> Visitor<'de> for WsOutcomeMetaUpdateVisitor {
        type Value = WsOutcomeMetaUpdate;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("an externally tagged outcome metadata update object")
        }

        fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
          if KNOWN.contains(&value) {
            return Err(Error::custom(format_args!(
              "outcomeMetaUpdates variant `{value}` requires a payload object"
            )));
          }
          #[cfg(feature = "strict-serde")]
          return Err(Error::unknown_variant(value, KNOWN));
          #[cfg(not(feature = "strict-serde"))]
          Ok(WsOutcomeMetaUpdate::Other(unknown_from_buffered(
            Utf8Bytes::copy_from_str(value),
            &BufferedValue::Str(value.to_owned()),
          )))
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
          let Some(key) = map.next_key::<Utf8Bytes>()? else {
            return Err(Error::custom("empty WsOutcomeMetaUpdate object"));
          };
          let parsed = match key.as_str() {
            "outcomeCreated" => WsOutcomeMetaUpdate::OutcomeCreated(map.next_value()?),
            "outcomeSettled" => WsOutcomeMetaUpdate::OutcomeSettled(map.next_value()?),
            "questionUpdated" => WsOutcomeMetaUpdate::QuestionUpdated(map.next_value()?),
            "questionSettled" => WsOutcomeMetaUpdate::QuestionSettled(map.next_value()?),
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(key.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              {
                let first_val: BufferedValue = map.next_value()?;
                let mut entries = vec![(BufferedValue::Str(key.as_str().to_owned()), first_val)];
                while let Some((k, v)) = map.next_entry::<Utf8Bytes, BufferedValue>()? {
                  entries.push((BufferedValue::Str(k.as_str().to_owned()), v));
                }
                return Ok(WsOutcomeMetaUpdate::Other(unknown_from_map_entries(
                  key, entries,
                )));
              }
            }
          };
          if map.next_key::<IgnoredAny>()?.is_some() {
            return Err(Error::custom(
              "expected single-entry WsOutcomeMetaUpdate object",
            ));
          }
          Ok(parsed)
        }
      }

      deserializer.deserialize_any(WsOutcomeMetaUpdateVisitor)
    }
  }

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
