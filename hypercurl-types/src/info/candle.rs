use core::time::Duration;

use derive_more::{Display, IsVariant};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{Decimal, error::ParseCandleIntervalError, info::MarketIdentifier};

/// Supported candlestick timeframe intervals for the `candleSnapshot` info endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, IsVariant, Display)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[display("{}", self.as_str())]
pub enum CandleInterval {
  /// 1-minute interval (`"1m"`).
  #[cfg_attr(feature = "serde", serde(rename = "1m"))]
  OneMinute,
  /// 3-minute interval (`"3m"`).
  #[cfg_attr(feature = "serde", serde(rename = "3m"))]
  ThreeMinutes,
  /// 5-minute interval (`"5m"`).
  #[cfg_attr(feature = "serde", serde(rename = "5m"))]
  FiveMinutes,
  /// 15-minute interval (`"15m"`).
  #[cfg_attr(feature = "serde", serde(rename = "15m"))]
  FifteenMinutes,
  /// 30-minute interval (`"30m"`).
  #[cfg_attr(feature = "serde", serde(rename = "30m"))]
  ThirtyMinutes,
  /// 1-hour interval (`"1h"`).
  #[cfg_attr(feature = "serde", serde(rename = "1h"))]
  OneHour,
  /// 2-hour interval (`"2h"`).
  #[cfg_attr(feature = "serde", serde(rename = "2h"))]
  TwoHours,
  /// 4-hour interval (`"4h"`).
  #[cfg_attr(feature = "serde", serde(rename = "4h"))]
  FourHours,
  /// 8-hour interval (`"8h"`).
  #[cfg_attr(feature = "serde", serde(rename = "8h"))]
  EightHours,
  /// 12-hour interval (`"12h"`).
  #[cfg_attr(feature = "serde", serde(rename = "12h"))]
  TwelveHours,
  /// 1-day interval (`"1d"`).
  #[cfg_attr(feature = "serde", serde(rename = "1d"))]
  OneDay,
  /// 3-day interval (`"3d"`).
  #[cfg_attr(feature = "serde", serde(rename = "3d"))]
  ThreeDays,
  /// 1-week interval (`"1w"`).
  #[cfg_attr(feature = "serde", serde(rename = "1w"))]
  OneWeek,
  /// 1-month calendar interval (`"1M"`).
  #[cfg_attr(feature = "serde", serde(rename = "1M"))]
  OneMonth,
}

impl CandleInterval {
  /// Returns the wire-format interval string (e.g., `"1m"`, `"4h"`, `"1M"`).
  #[inline(always)]
  pub const fn as_str(&self) -> &'static str {
    match self {
      Self::OneMinute => "1m",
      Self::ThreeMinutes => "3m",
      Self::FiveMinutes => "5m",
      Self::FifteenMinutes => "15m",
      Self::ThirtyMinutes => "30m",
      Self::OneHour => "1h",
      Self::TwoHours => "2h",
      Self::FourHours => "4h",
      Self::EightHours => "8h",
      Self::TwelveHours => "12h",
      Self::OneDay => "1d",
      Self::ThreeDays => "3d",
      Self::OneWeek => "1w",
      Self::OneMonth => "1M",
    }
  }

  /// Returns the fixed [`Duration`] for this interval, or `None` for calendar-length
  /// [`CandleInterval::OneMonth`].
  #[inline(always)]
  pub const fn as_duration(&self) -> Option<Duration> {
    let secs = match self {
      Self::OneMinute => 60,
      Self::ThreeMinutes => 3 * 60,
      Self::FiveMinutes => 5 * 60,
      Self::FifteenMinutes => 15 * 60,
      Self::ThirtyMinutes => 30 * 60,
      Self::OneHour => 60 * 60,
      Self::TwoHours => 2 * 60 * 60,
      Self::FourHours => 4 * 60 * 60,
      Self::EightHours => 8 * 60 * 60,
      Self::TwelveHours => 12 * 60 * 60,
      Self::OneDay => 24 * 60 * 60,
      Self::ThreeDays => 3 * 24 * 60 * 60,
      Self::OneWeek => 7 * 24 * 60 * 60,
      Self::OneMonth => return None,
    };
    Some(Duration::from_secs(secs))
  }

  fn from_str_inner<S>(src: S) -> Result<Self, ParseCandleIntervalError>
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "1m" => Ok(Self::OneMinute),
      "3m" => Ok(Self::ThreeMinutes),
      "5m" => Ok(Self::FiveMinutes),
      "15m" => Ok(Self::FifteenMinutes),
      "30m" => Ok(Self::ThirtyMinutes),
      "1h" => Ok(Self::OneHour),
      "2h" => Ok(Self::TwoHours),
      "4h" => Ok(Self::FourHours),
      "8h" => Ok(Self::EightHours),
      "12h" => Ok(Self::TwelveHours),
      "1d" => Ok(Self::OneDay),
      "3d" => Ok(Self::ThreeDays),
      "1w" => Ok(Self::OneWeek),
      "1M" => Ok(Self::OneMonth),
      _ => Err(ParseCandleIntervalError(src.into())),
    }
  }
}

closed_str_enum_impls!(CandleInterval, ParseCandleIntervalError);

/// A single OHLCV candlestick bar returned by the `candleSnapshot` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Candle {
  #[cfg_attr(
    feature = "serde",
    serde(rename = "t", with = "crate::utils::serde::timestamp_millis")
  )]
  open_time: Timestamp,
  #[cfg_attr(
    feature = "serde",
    serde(rename = "T", with = "crate::utils::serde::timestamp_millis")
  )]
  close_time: Timestamp,
  #[cfg_attr(feature = "serde", serde(rename = "s"))]
  coin: MarketIdentifier,
  #[cfg_attr(feature = "serde", serde(rename = "i"))]
  interval: CandleInterval,
  #[cfg_attr(feature = "serde", serde(rename = "o"))]
  open: Decimal,
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  close: Decimal,
  #[cfg_attr(feature = "serde", serde(rename = "h"))]
  high: Decimal,
  #[cfg_attr(feature = "serde", serde(rename = "l"))]
  low: Decimal,
  #[cfg_attr(feature = "serde", serde(rename = "v"))]
  volume: Decimal,
  #[cfg_attr(feature = "serde", serde(rename = "n"))]
  num_trades: u64,
}

impl Candle {
  /// Returns the UTC open timestamp of the candle (wire field `"t"`).
  #[inline(always)]
  pub const fn open_time(&self) -> Timestamp {
    self.open_time
  }

  /// Returns the UTC close timestamp of the candle (wire field `"T"`).
  #[inline(always)]
  pub const fn close_time(&self) -> Timestamp {
    self.close_time
  }

  /// Returns the market identifier for this candle (wire field `"s"`).
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the candle timeframe interval (wire field `"i"`).
  #[inline(always)]
  pub const fn interval(&self) -> CandleInterval {
    self.interval
  }

  /// Returns the opening price (wire field `"o"`).
  #[inline(always)]
  pub const fn open(&self) -> &Decimal {
    &self.open
  }

  /// Returns the closing price (wire field `"c"`).
  #[inline(always)]
  pub const fn close(&self) -> &Decimal {
    &self.close
  }

  /// Returns the highest trade price during the interval (wire field `"h"`).
  #[inline(always)]
  pub const fn high(&self) -> &Decimal {
    &self.high
  }

  /// Returns the lowest trade price during the interval (wire field `"l"`).
  #[inline(always)]
  pub const fn low(&self) -> &Decimal {
    &self.low
  }

  /// Returns the traded base asset volume during the interval (wire field `"v"`).
  #[inline(always)]
  pub const fn volume(&self) -> &Decimal {
    &self.volume
  }

  /// Returns the number of trades executed during the interval (wire field `"n"`).
  #[inline(always)]
  pub const fn num_trades(&self) -> u64 {
    self.num_trades
  }
}
