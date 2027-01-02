use derive_more::From;
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use super::{Leverage, MaxLeverage, PerpsMarketIdentifier};
use crate::{Decimal, ImmutableSlice, UnknownMessage};

/// Account margin summary for perpetual trading (used for both total and cross margin summaries).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarginSummary {
  /// The total account equity value in USD.
  account_value: Decimal,
  /// The total notional position value across open positions.
  total_ntl_pos: Decimal,
  /// The total raw USD balance (collateral plus realized PnL, excluding unrealized PnL).
  total_raw_usd: Decimal,
  /// The total initial margin currently used.
  total_margin_used: Decimal,
}

/// Cumulative funding paid or received for a perpetual position.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CumulativeFunding {
  /// The cumulative funding across the lifetime of the account for this market.
  all_time: Decimal,
  /// The cumulative funding accrued since the current position was opened.
  since_open: Decimal,
  /// The cumulative funding accrued since the last position size change.
  since_change: Decimal,
}

/// Cross-margin leverage parameters (`{"type": "cross", "value": ...}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct CrossLeverage {
  /// The configured leverage multiplier.
  value: Leverage,
}

/// Isolated-margin leverage parameters (`{"type": "isolated", "value": ..., "rawUsd": ...}`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct IsolatedLeverage {
  /// The configured leverage multiplier.
  value: Leverage,
  /// The raw USD collateral allocated to the isolated position.
  raw_usd: Decimal,
}

/// Leverage mode and parameters configured for an open perpetual position.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum PositionLeverage {
  /// Cross-margin leverage (`{"type": "cross", "value": ...}`).
  Cross(CrossLeverage),
  /// Isolated-margin leverage (`{"type": "isolated", "value": ..., "rawUsd": ...}`).
  Isolated(IsolatedLeverage),
  /// A leverage `"type"` not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// leverage object written anew as JSON.
  Other(UnknownMessage),
}

impl PositionLeverage {
  /// Returns the configured leverage multiplier, or `None` for [`PositionLeverage::Other`].
  #[inline(always)]
  pub const fn value(&self) -> Option<Leverage> {
    match self {
      Self::Cross(cross) => Some(cross.value()),
      Self::Isolated(isolated) => Some(isolated.value()),
      Self::Other(_) => None,
    }
  }

  /// Returns the raw USD collateral allocated to an isolated position, or `None` for cross margin
  /// or [`PositionLeverage::Other`].
  #[inline(always)]
  pub const fn raw_usd(&self) -> Option<&Decimal> {
    match self {
      Self::Cross(_) | Self::Other(_) => None,
      Self::Isolated(isolated) => Some(isolated.raw_usd()),
    }
  }
}

/// Open perpetual position details within a [`ClearinghouseState`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Position {
  /// The perpetual market identifier.
  #[view(get(name = coin_ref, type = &str, fn = PerpsMarketIdentifier::as_str, attrs(inline)))]
  coin: PerpsMarketIdentifier,
  /// The signed position size (positive for long, negative for short).
  szi: Decimal,
  /// The leverage configuration for this position.
  leverage: PositionLeverage,
  /// The average entry price, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  entry_px: Option<Decimal>,
  /// The current notional position value.
  position_value: Decimal,
  /// The unrealized profit and loss.
  unrealized_pnl: Decimal,
  /// The return on equity for this position.
  return_on_equity: Decimal,
  /// The estimated liquidation price, if applicable.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  liquidation_px: Option<Decimal>,
  /// The margin currently used by this position.
  margin_used: Decimal,
  /// The maximum leverage allowed for this market.
  max_leverage: MaxLeverage,
  /// The cumulative funding breakdown for this position.
  cum_funding: CumulativeFunding,
}

/// Position entry wrapper in [`ClearinghouseState::asset_positions`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[allow(clippy::large_enum_variant)]
#[non_exhaustive]
pub enum AssetPosition {
  /// Standard one-way perpetual position (`{"type": "oneWay", "position": {...}}`).
  OneWay(Position),
  /// A position entry `"type"` not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// position wrapper object written anew as JSON.
  Other(UnknownMessage),
}

impl AssetPosition {
  /// Returns a reference to the underlying perpetual position, or `None` for
  /// [`AssetPosition::Other`].
  #[inline(always)]
  pub const fn position(&self) -> Option<&Position> {
    match self {
      Self::OneWay(position) => Some(position),
      Self::Other(_) => None,
    }
  }

  /// Consumes the wrapper and returns the underlying perpetual position, or `None` for
  /// [`AssetPosition::Other`].
  #[inline(always)]
  pub fn into_position(self) -> Option<Position> {
    match self {
      Self::OneWay(position) => Some(position),
      Self::Other(_) => None,
    }
  }
}

/// Perpetual account summary and open positions returned by `clearinghouseState`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ClearinghouseState {
  /// The overall account margin summary (cross and isolated combined).
  margin_summary: MarginSummary,
  /// The cross-margin account summary.
  cross_margin_summary: MarginSummary,
  /// The maintenance margin required for cross-margin positions.
  cross_maintenance_margin_used: Decimal,
  /// The balance currently available for withdrawal.
  withdrawable: Decimal,
  /// The open perpetual positions.
  #[view(
    get(by = ref),
    get(name = asset_positions_ref, attrs(inline)),
    take(attrs(inline)),
    into(attrs(inline)),
  )]
  asset_positions: ImmutableSlice<AssetPosition>,
  /// The UTC server snapshot timestamp.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
}

#[cfg(feature = "serde")]
const _: () = {
  use crate::Utf8Bytes;
  #[cfg(not(feature = "strict-serde"))]
  use crate::utils::serde::unknown_json::unknown_from_map_entries;
  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{
      Error, MapAccess, Visitor,
      value::{MapAccessDeserializer, MapDeserializer},
    },
    ser::SerializeStruct,
  };
  use tidecurl_utils::serde_ext::{BufferedDeserializer, BufferedValue};

  impl Serialize for PositionLeverage {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Cross(cross) => {
          let mut state = serializer.serialize_struct("PositionLeverage", 2)?;
          state.serialize_field("type", "cross")?;
          state.serialize_field("value", &cross.value())?;
          state.end()
        }
        Self::Isolated(isolated) => {
          let mut state = serializer.serialize_struct("PositionLeverage", 3)?;
          state.serialize_field("type", "isolated")?;
          state.serialize_field("value", &isolated.value())?;
          state.serialize_field("rawUsd", isolated.raw_usd())?;
          state.end()
        }
        Self::Other(unknown) => {
          let mut state = serializer.serialize_struct("PositionLeverage", 1)?;
          state.serialize_field("type", unknown.name())?;
          state.end()
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for PositionLeverage {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      #[cfg(feature = "strict-serde")]
      const KNOWN: &[&str] = &["cross", "isolated"];

      struct PositionLeverageVisitor;

      impl<'de> Visitor<'de> for PositionLeverageVisitor {
        type Value = PositionLeverage;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a position leverage object with a `type` discriminator")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let Some(first_key) = map.next_key::<Utf8Bytes>()? else {
            return Err(Error::missing_field("type"));
          };

          if first_key.as_str() == "type" {
            let kind: Utf8Bytes = map.next_value()?;
            return match kind.as_str() {
              "cross" => CrossLeverage::deserialize(MapAccessDeserializer::new(map))
                .map(PositionLeverage::Cross),
              "isolated" => IsolatedLeverage::deserialize(MapAccessDeserializer::new(map))
                .map(PositionLeverage::Isolated),
              _ => {
                #[cfg(feature = "strict-serde")]
                return Err(Error::unknown_variant(kind.as_str(), KNOWN));
                #[cfg(not(feature = "strict-serde"))]
                {
                  let mut entries = vec![(
                    BufferedValue::Str(String::from("type")),
                    BufferedValue::Str(kind.as_str().to_owned()),
                  )];
                  while let Some((k, v)) = map.next_entry::<Utf8Bytes, BufferedValue>()? {
                    entries.push((BufferedValue::Str(k.as_str().to_owned()), v));
                  }
                  Ok(PositionLeverage::Other(unknown_from_map_entries(
                    kind, entries,
                  )))
                }
              }
            };
          }

          let first_val: BufferedValue = map.next_value()?;
          let mut entries = vec![(BufferedValue::Str(first_key.as_str().to_owned()), first_val)];
          let mut kind: Option<Utf8Bytes> = None;

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            if key.as_str() == "type" {
              if kind.is_some() {
                return Err(Error::duplicate_field("type"));
              }
              let k: Utf8Bytes = map.next_value()?;
              entries.push((
                BufferedValue::Str(String::from("type")),
                BufferedValue::Str(k.as_str().to_owned()),
              ));
              kind = Some(k);
            } else {
              let v: BufferedValue = map.next_value()?;
              entries.push((BufferedValue::Str(key.as_str().to_owned()), v));
            }
          }

          let Some(kind) = kind else {
            return Err(Error::missing_field("type"));
          };
          match kind.as_str() {
            "cross" => {
              let rest = entries
                .into_iter()
                .filter(|(k, _)| !matches!(k, BufferedValue::Str(s) if s == "type"));
              CrossLeverage::deserialize(MapAccessDeserializer::new(MapDeserializer::new(rest)))
                .map(PositionLeverage::Cross)
            }
            "isolated" => {
              let rest = entries
                .into_iter()
                .filter(|(k, _)| !matches!(k, BufferedValue::Str(s) if s == "type"));
              IsolatedLeverage::deserialize(MapAccessDeserializer::new(MapDeserializer::new(rest)))
                .map(PositionLeverage::Isolated)
            }
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(kind.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              Ok(PositionLeverage::Other(unknown_from_map_entries(
                kind, entries,
              )))
            }
          }
        }
      }

      deserializer.deserialize_map(PositionLeverageVisitor)
    }
  }

  impl Serialize for AssetPosition {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::OneWay(position) => {
          let mut state = serializer.serialize_struct("AssetPosition", 2)?;
          state.serialize_field("type", "oneWay")?;
          state.serialize_field("position", position)?;
          state.end()
        }
        Self::Other(unknown) => {
          let mut state = serializer.serialize_struct("AssetPosition", 1)?;
          state.serialize_field("type", unknown.name())?;
          state.end()
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for AssetPosition {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      #[cfg(feature = "strict-serde")]
      const KNOWN: &[&str] = &["oneWay"];

      struct AssetPositionVisitor;

      impl<'de> Visitor<'de> for AssetPositionVisitor {
        type Value = AssetPosition;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("an asset position wrapper object")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let mut kind: Option<Utf8Bytes> = None;
          let mut position: Option<Position> = None;
          let mut buffered_position: Option<BufferedValue> = None;
          #[cfg(not(feature = "strict-serde"))]
          let mut extra_entries: Vec<(BufferedValue, BufferedValue)> = Vec::new();

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            match key.as_str() {
              "type" => {
                if kind.is_some() {
                  return Err(Error::duplicate_field("type"));
                }
                let k: Utf8Bytes = map.next_value()?;
                #[cfg(feature = "strict-serde")]
                if k.as_str() != "oneWay" {
                  return Err(Error::unknown_variant(k.as_str(), KNOWN));
                }
                kind = Some(k);
              }
              "position" => {
                if position.is_some() || buffered_position.is_some() {
                  return Err(Error::duplicate_field("position"));
                }
                match kind.as_deref() {
                  Some("oneWay") => position = Some(map.next_value()?),
                  _ => buffered_position = Some(map.next_value()?),
                }
              }
              #[cfg(feature = "strict-serde")]
              unknown => return Err(Error::unknown_field(unknown, &["type", "position"])),
              #[cfg(not(feature = "strict-serde"))]
              other_key => match kind.as_deref() {
                Some("oneWay") => {
                  let _ = map.next_value::<IgnoredAny>()?;
                }
                _ => {
                  let val: BufferedValue = map.next_value()?;
                  extra_entries.push((BufferedValue::Str(other_key.to_owned()), val));
                }
              },
            }
          }

          match kind {
            None => Err(Error::missing_field("type")),
            Some(k) if k.as_str() == "oneWay" => {
              let pos = match (position, buffered_position) {
                (Some(p), _) => p,
                (None, Some(buf)) => {
                  Position::deserialize(BufferedDeserializer::<A::Error>::new(buf))?
                }
                (None, None) => return Err(Error::missing_field("position")),
              };
              Ok(AssetPosition::OneWay(pos))
            }
            Some(k) => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(k.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              {
                let mut entries = Vec::with_capacity(2 + extra_entries.len());
                entries.push((
                  BufferedValue::Str(String::from("type")),
                  BufferedValue::Str(k.as_str().to_owned()),
                ));
                if let Some(buf) = buffered_position {
                  entries.push((BufferedValue::Str(String::from("position")), buf));
                }
                entries.extend(extra_entries);
                Ok(AssetPosition::Other(unknown_from_map_entries(k, entries)))
              }
            }
          }
        }
      }

      deserializer.deserialize_map(AssetPositionVisitor)
    }
  }
};
