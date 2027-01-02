use core::time::Duration;

use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, IntoUtf8Bytes, WireWord, error::ParseCandleIntervalError, info::MarketIdentifier,
};

/// Supported candlestick timeframe intervals for the `candleSnapshot` info endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, View)]
#[view(view = copy, as_str(attrs(inline)), display, is(attrs(inline)))]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum CandleInterval {
  /// 1-minute interval (`"1m"`).
  #[view(str = "1m")]
  #[cfg_attr(feature = "serde", serde(rename = "1m"))]
  OneMinute,
  /// 3-minute interval (`"3m"`).
  #[view(str = "3m")]
  #[cfg_attr(feature = "serde", serde(rename = "3m"))]
  ThreeMinutes,
  /// 5-minute interval (`"5m"`).
  #[view(str = "5m")]
  #[cfg_attr(feature = "serde", serde(rename = "5m"))]
  FiveMinutes,
  /// 15-minute interval (`"15m"`).
  #[view(str = "15m")]
  #[cfg_attr(feature = "serde", serde(rename = "15m"))]
  FifteenMinutes,
  /// 30-minute interval (`"30m"`).
  #[view(str = "30m")]
  #[cfg_attr(feature = "serde", serde(rename = "30m"))]
  ThirtyMinutes,
  /// 1-hour interval (`"1h"`).
  #[view(str = "1h")]
  #[cfg_attr(feature = "serde", serde(rename = "1h"))]
  OneHour,
  /// 2-hour interval (`"2h"`).
  #[view(str = "2h")]
  #[cfg_attr(feature = "serde", serde(rename = "2h"))]
  TwoHours,
  /// 4-hour interval (`"4h"`).
  #[view(str = "4h")]
  #[cfg_attr(feature = "serde", serde(rename = "4h"))]
  FourHours,
  /// 8-hour interval (`"8h"`).
  #[view(str = "8h")]
  #[cfg_attr(feature = "serde", serde(rename = "8h"))]
  EightHours,
  /// 12-hour interval (`"12h"`).
  #[view(str = "12h")]
  #[cfg_attr(feature = "serde", serde(rename = "12h"))]
  TwelveHours,
  /// 1-day interval (`"1d"`).
  #[view(str = "1d")]
  #[cfg_attr(feature = "serde", serde(rename = "1d"))]
  OneDay,
  /// 3-day interval (`"3d"`).
  #[view(str = "3d")]
  #[cfg_attr(feature = "serde", serde(rename = "3d"))]
  ThreeDays,
  /// 1-week interval (`"1w"`).
  #[view(str = "1w")]
  #[cfg_attr(feature = "serde", serde(rename = "1w"))]
  OneWeek,
  /// 1-month calendar interval (`"1M"`).
  #[view(str = "1M")]
  #[cfg_attr(feature = "serde", serde(rename = "1M"))]
  OneMonth,
}

impl CandleInterval {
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
    S: IntoUtf8Bytes,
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
      _ => Err(ParseCandleIntervalError(src.into_utf8_bytes())),
    }
  }
}

closed_str_enum_impls!(CandleInterval, ParseCandleIntervalError);

/// A single OHLCV candlestick bar returned by the `candleSnapshot` info endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Candle {
  /// The UTC open timestamp of the candle (wire field `"t"`).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(rename = "t", with = "crate::utils::serde::timestamp_millis")
  )]
  open_time: Timestamp,
  /// The UTC close timestamp of the candle (wire field `"T"`).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(rename = "T", with = "crate::utils::serde::timestamp_millis")
  )]
  close_time: Timestamp,
  /// The market identifier for this candle (wire field `"s"`).
  #[cfg_attr(feature = "serde", serde(rename = "s"))]
  coin: MarketIdentifier,
  /// The candle timeframe interval (wire field `"i"`).
  #[view(get(by = ref))]
  #[cfg_attr(feature = "serde", serde(rename = "i"))]
  interval: WireWord<CandleInterval>,
  /// The opening price (wire field `"o"`).
  #[cfg_attr(feature = "serde", serde(rename = "o"))]
  open: Decimal,
  /// The closing price (wire field `"c"`).
  #[cfg_attr(feature = "serde", serde(rename = "c"))]
  close: Decimal,
  /// The highest trade price during the interval (wire field `"h"`).
  #[cfg_attr(feature = "serde", serde(rename = "h"))]
  high: Decimal,
  /// The lowest trade price during the interval (wire field `"l"`).
  #[cfg_attr(feature = "serde", serde(rename = "l"))]
  low: Decimal,
  /// The traded base asset volume during the interval (wire field `"v"`).
  #[cfg_attr(feature = "serde", serde(rename = "v"))]
  volume: Decimal,
  /// The number of trades executed during the interval (wire field `"n"`).
  #[cfg_attr(feature = "serde", serde(rename = "n"))]
  num_trades: u64,
}
