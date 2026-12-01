use core::time::Duration;

use derive_more::{Display, From, Into, IsVariant};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use jiff::Timestamp;

use super::PerpsMarketIdentifier;
use crate::{Decimal, ImmutableSlice};

/// Funding settlement interval in hours reported by `predictedFundings` (e.g., `1`, `4`, `8`).
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct FundingIntervalHours(u8);

impl FundingIntervalHours {
  /// One-hour funding settlement interval (`1`).
  pub const ONE_HOUR: Self = Self(1);

  /// Four-hour funding settlement interval (`4`).
  pub const FOUR_HOURS: Self = Self(4);

  /// Eight-hour funding settlement interval (`8`).
  pub const EIGHT_HOURS: Self = Self(8);

  /// Creates a funding interval from a number of hours.
  #[inline(always)]
  pub const fn new(hours: u8) -> Self {
    Self(hours)
  }

  /// Returns the funding settlement interval in hours.
  #[inline(always)]
  pub const fn hours(&self) -> u8 {
    self.0
  }

  /// Returns the funding settlement interval as a [`Duration`].
  #[inline(always)]
  pub const fn as_duration(&self) -> Duration {
    Duration::from_secs(self.0 as u64 * 3_600)
  }
}

numeric_str_impls!(FundingIntervalHours, u8);

/// Derivatives exchange venue reported by `predictedFundings`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum FundingVenue {
  /// Binance perpetual futures (`"BinPerp"`).
  BinancePerp,
  /// Hyperliquid perpetual futures (`"HlPerp"`).
  HyperliquidPerp,
  /// Bybit perpetual futures (`"BybitPerp"`).
  BybitPerp,
  /// A funding venue identifier not recognized by this version of the crate.
  Other(SmolStr),
}

impl FundingVenue {
  /// Returns the wire-format venue identifier.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::BinancePerp => "BinPerp",
      Self::HyperliquidPerp => "HlPerp",
      Self::BybitPerp => "BybitPerp",
      Self::Other(other) => other.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "BinPerp" => Self::BinancePerp,
      "HlPerp" => Self::HyperliquidPerp,
      "BybitPerp" => Self::BybitPerp,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(FundingVenue, "a funding venue name string");

/// A historical funding rate record returned by `fundingHistory`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct FundingHistory {
  coin: PerpsMarketIdentifier,
  funding_rate: Decimal,
  premium: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
}

impl FundingHistory {
  /// Returns the perpetual market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &PerpsMarketIdentifier {
    &self.coin
  }

  /// Returns the perpetual market identifier as a string slice.
  #[inline(always)]
  pub fn coin_ref(&self) -> &str {
    self.coin.as_str()
  }

  /// Returns the applied funding rate for this settlement period.
  #[inline(always)]
  pub const fn funding_rate(&self) -> &Decimal {
    &self.funding_rate
  }

  /// Returns the market premium component used to compute the funding rate.
  #[inline(always)]
  pub const fn premium(&self) -> &Decimal {
    &self.premium
  }

  /// Returns the UTC settlement timestamp.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }
}

/// Predicted funding rate details for a perpetual market on a single venue.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PredictedFunding {
  funding_rate: Decimal,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  next_funding_time: Timestamp,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  funding_interval_hours: Option<FundingIntervalHours>,
}

impl PredictedFunding {
  /// Returns the predicted funding rate.
  #[inline(always)]
  pub const fn funding_rate(&self) -> &Decimal {
    &self.funding_rate
  }

  /// Returns the UTC timestamp of the next funding settlement.
  #[inline(always)]
  pub const fn next_funding_time(&self) -> Timestamp {
    self.next_funding_time
  }

  /// Returns the venue's funding settlement interval in hours, when reported.
  #[inline(always)]
  pub const fn funding_interval_hours(&self) -> Option<FundingIntervalHours> {
    self.funding_interval_hours
  }
}

crate::utils::array_key_value_newtype!(
  (
    /// Per-venue predicted funding entry (`[venue, funding]`) in `predictedFundings`.
    VenuePredictedFunding {
      venue: FundingVenue => "funding venue",
      @option funding: PredictedFunding => "predicted funding details",
    }
  ),
  (
    /// Per-coin predicted funding entries (`[coin, venues]`) returned by `predictedFundings`.
    CoinPredictedFundings {
      coin: PerpsMarketIdentifier => "perpetual market identifier",
      venues: ImmutableSlice<VenuePredictedFunding> => "per-venue predicted funding entries",
    }
  ),
);

impl CoinPredictedFundings {
  /// Returns the per-venue predicted funding entries as a slice.
  #[inline(always)]
  pub fn venues_ref(&self) -> &[VenuePredictedFunding] {
    self.venues().as_ref()
  }

  /// Looks up the predicted funding details for a specific venue, if present and non-null.
  #[inline]
  pub fn funding_for(&self, venue: &FundingVenue) -> Option<&PredictedFunding> {
    self
      .venues_ref()
      .iter()
      .find(|entry| entry.venue() == venue)
      .and_then(VenuePredictedFunding::funding)
  }
}

/// Type alias for a perpetual funding ledger update entry returned by `userFunding`.
pub type UserFundingUpdate = crate::info::LedgerUpdate<FundingDelta>;

/// Funding payment delta payload inside a `userFunding` ledger update.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FundingDelta {
  coin: PerpsMarketIdentifier,
  usdc: Decimal,
  szi: Decimal,
  funding_rate: Decimal,
  n_samples: Option<u64>,
}

impl FundingDelta {
  /// Returns the perpetual market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &PerpsMarketIdentifier {
    &self.coin
  }

  /// Returns the perpetual market identifier as a string slice.
  #[inline(always)]
  pub fn coin_ref(&self) -> &str {
    self.coin.as_str()
  }

  /// Returns the net funding payment in USDC (positive for received, negative for paid).
  #[inline(always)]
  pub const fn usdc(&self) -> &Decimal {
    &self.usdc
  }

  /// Returns the signed position size at the time of the funding payment.
  #[inline(always)]
  pub const fn szi(&self) -> &Decimal {
    &self.szi
  }

  /// Returns the applied funding rate for this settlement period.
  #[inline(always)]
  pub const fn funding_rate(&self) -> &Decimal {
    &self.funding_rate
  }

  /// Returns the number of aggregated hourly funding samples for historical folded entries, if present.
  #[inline(always)]
  pub const fn n_samples(&self) -> Option<u64> {
    self.n_samples
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, Unexpected, Visitor},
    ser::SerializeStruct,
  };

  #[derive(Debug, Default, Copy, Clone)]
  struct FundingTag;

  impl<'de> Deserialize<'de> for FundingTag {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct FundingTagVisitor;

      impl Visitor<'_> for FundingTagVisitor {
        type Value = FundingTag;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str(r#"the string "funding""#)
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: Error,
        {
          if value == "funding" {
            Ok(FundingTag)
          } else {
            Err(Error::invalid_value(Unexpected::Str(value), &self))
          }
        }
      }

      deserializer.deserialize_str(FundingTagVisitor)
    }
  }

  #[derive(Deserialize)]
  #[serde(rename_all = "camelCase")]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  struct FundingDeltaWire {
    #[serde(rename = "type")]
    _kind: FundingTag,
    coin: PerpsMarketIdentifier,
    usdc: Decimal,
    szi: Decimal,
    funding_rate: Decimal,
    #[serde(default)]
    n_samples: Option<u64>,
  }

  impl<'de> Deserialize<'de> for FundingDelta {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let wire = FundingDeltaWire::deserialize(deserializer)?;
      Ok(Self {
        coin: wire.coin,
        usdc: wire.usdc,
        szi: wire.szi,
        funding_rate: wire.funding_rate,
        n_samples: wire.n_samples,
      })
    }
  }

  impl Serialize for FundingDelta {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let field_count = 5 + usize::from(self.n_samples.is_some());
      let mut state = serializer.serialize_struct("FundingDelta", field_count)?;
      state.serialize_field("type", "funding")?;
      state.serialize_field("coin", &self.coin)?;
      state.serialize_field("usdc", &self.usdc)?;
      state.serialize_field("szi", &self.szi)?;
      state.serialize_field("fundingRate", &self.funding_rate)?;
      if let Some(n_samples) = self.n_samples {
        state.serialize_field("nSamples", &n_samples)?;
      }
      state.end()
    }
  }
};
