use derive_more::{Display, From, Into};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, ImmutableSlice, IntoUtf8Bytes, Utf8Bytes,
  info::{
    DeployerFeeScale, SizeDecimals,
    perps::{MaxLeverage, PerpsMarketIdentifier},
    spot::TokenIndex,
  },
};

/// The margin tier for derivatives trading.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarginTier {
  /// The lower bound of the margin tier.
  lower_bound: Decimal,
  /// The maximum leverage of the margin tier.
  max_leverage: MaxLeverage,
}

/// The ID of a margin table.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct MarginTableId(
  /// The value of the margin table ID.
  #[view(rename = value)]
  u64,
);

numeric_str_impls!(MarginTableId, u64);

/// Margin tier specification for a perpetual margin table.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct MarginTable {
  /// The description of the margin table.
  #[view(get(by = ref), get(name = description_ref, attrs(inline)))]
  description: Utf8Bytes,
  /// The margin tiers of the margin table.
  #[view(
    get(by = ref),
    get(name = margin_tiers_ref, attrs(inline)),
    take(attrs(inline)),
    into(attrs(inline)),
  )]
  margin_tiers: ImmutableSlice<MarginTier>,
}

crate::utils::array_key_value_newtype!(
  (
    /// A margin table entry (`[id, table]`) in perpetual market metadata.
    MarginTableEntry {
      @copy id: MarginTableId => "margin table ID",
      table: MarginTable => "margin table specification",
    }
  ),
);

/// Growth mode for a perpetual market.
/// Determines how fee scaling and growth incentives are managed.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum GrowthMode {
  /// Growth mode is enabled (`"enabled"`).
  Enabled,
  /// Growth mode is disabled (`"disabled"`).
  Disabled,
  /// A growth mode string not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl GrowthMode {
  /// Returns the wire-format growth mode string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Enabled => "enabled",
      Self::Disabled => "disabled",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "enabled" => Self::Enabled,
      "disabled" => Self::Disabled,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

crate::info::open_str_enum_impls!(GrowthMode, "a growth mode string");

/// Margin mode for a perpetual market.
/// Determines how margin is managed across positions.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum MarginMode {
  /// Standard margin mode allowing both cross and isolated margin (`"normal"`).
  Normal,
  /// Strict isolated margin mode (`"strictIsolated"`).
  StrictIsolated,
  /// No cross margin mode (`"noCross"`).
  NoCross,
  /// A margin mode string not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl MarginMode {
  /// Returns the wire-format margin mode string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Normal => "normal",
      Self::StrictIsolated => "strictIsolated",
      Self::NoCross => "noCross",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "normal" => Self::Normal,
      "strictIsolated" => Self::StrictIsolated,
      "noCross" => Self::NoCross,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

crate::info::open_str_enum_impls!(MarginMode, "a margin mode string");

/// Trading pair metadata for derivatives trading.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AssetMeta {
  /// The number of decimal places for size precision.
  sz_decimals: SizeDecimals,
  /// The trading pair symbol.
  #[view(get(name = name_ref, type = &str, fn = PerpsMarketIdentifier::as_str, attrs(inline)))]
  name: PerpsMarketIdentifier,
  /// The maximum leverage allowed for this pair.
  max_leverage: MaxLeverage,
  /// The ID referencing the margin table configuration.
  margin_table_id: MarginTableId,
  /// Whether this pair can only be traded in isolated margin mode.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  only_isolated: Option<bool>,
  /// Whether this trading pair has been delisted.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_delisted: Option<bool>,
  /// The margin mode for this trading pair.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  margin_mode: Option<MarginMode>,
  /// The growth mode for this trading pair.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  growth_mode: Option<GrowthMode>,
  /// UTC timestamp of the last growth mode change (reported on the wire without a UTC offset).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_utc_timestamp"
    )
  )]
  last_growth_mode_change_time: Option<Timestamp>,
  /// UTC timestamp of the last fee scale change (reported on the wire without a UTC offset).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_utc_timestamp"
    )
  )]
  last_fee_scale_change_time: Option<Timestamp>,
  /// The deployer fee scale.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  deployer_fee_scale: Option<DeployerFeeScale>,
}

/// Metadata for the derivatives market, including the universe of assets, collateral token, and margin tables.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Meta {
  /// The universe of assets.
  #[view(get(const = false), take(attrs(inline)), into(attrs(inline)))]
  universe: ImmutableSlice<AssetMeta>,
  /// The margin table entries.
  #[view(get(const = false), take(attrs(inline)), into(attrs(inline)))]
  margin_tables: ImmutableSlice<MarginTableEntry>,
  /// The index of the collateral token.
  collateral_token: TokenIndex,
}

impl Meta {
  /// Consumes the `Meta` instance and returns its parts as a tuple.
  #[inline(always)]
  pub fn into_parts(
    self,
  ) -> (
    ImmutableSlice<AssetMeta>,
    ImmutableSlice<MarginTableEntry>,
    TokenIndex,
  ) {
    (self.universe, self.margin_tables, self.collateral_token)
  }
}

/// The impact price for a derivative asset, containing bid and ask prices.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
pub struct ImpactPrices {
  /// The bid price of the impact price.
  bid: Decimal,
  /// The ask price of the impact price.
  ask: Decimal,
}

/// Perpetual asset context.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AssetContext {
  /// The previous day's price.
  prev_day_px: Decimal,
  /// The day notional volume.
  day_ntl_vlm: Decimal,
  /// The mark price.
  mark_px: Decimal,
  /// The mid price, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  mid_px: Option<Decimal>,
  /// The funding rate.
  funding: Decimal,
  /// The open interest.
  open_interest: Decimal,
  /// The premium, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  premium: Option<Decimal>,
  /// The oracle price.
  oracle_px: Decimal,
  /// The impact prices, if available.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  impact_pxs: Option<ImpactPrices>,
  /// The day base volume.
  day_base_vlm: Decimal,
}

/// Represents the metadata and asset contexts for derivatives.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
pub struct MetaAndAssetContexts {
  /// Represents derivatives metadata.
  #[view(into(attrs(inline)))]
  meta: Meta,
  /// Represents asset contexts.
  #[view(
    get(by = ref),
    get(name = contexts_ref, attrs(inline)),
    take(attrs(inline)),
    into(attrs(inline)),
  )]
  contexts: ImmutableSlice<AssetContext>,
}

impl From<MetaAndAssetContexts> for Meta {
  #[inline(always)]
  fn from(value: MetaAndAssetContexts) -> Self {
    value.meta
  }
}

impl From<MetaAndAssetContexts> for ImmutableSlice<AssetContext> {
  #[inline(always)]
  fn from(value: MetaAndAssetContexts) -> Self {
    value.contexts
  }
}

impl From<MetaAndAssetContexts> for (Meta, ImmutableSlice<AssetContext>) {
  #[inline(always)]
  fn from(value: MetaAndAssetContexts) -> Self {
    (value.meta, value.contexts)
  }
}

impl MetaAndAssetContexts {
  /// Consumes the `MetaAndAssetContexts` instance and returns both the contained `Meta` and asset contexts.
  #[inline(always)]
  pub fn into_parts(self) -> (Meta, ImmutableSlice<AssetContext>) {
    self.into()
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer};

  impl Serialize for ImpactPrices {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      [&self.bid, &self.ask].serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for ImpactPrices {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let [bid, ask] = <[Decimal; 2]>::deserialize(deserializer)?;
      Ok(Self { bid, ask })
    }
  }

  impl<'de> Deserialize<'de> for MetaAndAssetContexts {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      <(Meta, ImmutableSlice<AssetContext>)>::deserialize(deserializer)
        .map(|(meta, contexts)| Self { meta, contexts })
    }
  }

  impl Serialize for MetaAndAssetContexts {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let contexts = self.contexts_ref();
      (&self.meta, contexts).serialize(serializer)
    }
  }
};
