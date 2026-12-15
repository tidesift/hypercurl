//! Error types returned by parsing and conversion APIs.

use crate::Utf8Bytes;
use derive_more::Into;
use vitrina::View;

/// Error returned when parsing a [`Decimal`](crate::Decimal) fails.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("{0}")]
pub struct ParseDecimalError(pub(crate) rust_decimal::Error);

/// Error returned when parsing a [`SpotPairIdentifier`](crate::info::spot::SpotPairIdentifier) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid spot pair name")]
pub struct ParseSpotPairIdentifierError(pub(crate) Utf8Bytes);

/// Error returned when parsing a [`SpotMarketIdentifier`](crate::info::spot::SpotMarketIdentifier) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum ParseSpotMarketIdentifierError {
  /// Error returned when parsing a spot pair identifier fails.
  #[error(transparent)]
  Spot(#[from] ParseSpotPairIdentifierError),
  /// Error returned when parsing an outcome market identifier fails.
  #[error(transparent)]
  Outcome(#[from] ParseOutcomeIdentifierError),
  /// Error returned when the market identifier is empty.
  #[error("empty spot market identifier")]
  Empty,
  /// Error returned when the input does not match a spot pair or outcome market format.
  #[error("`{0}` is not a valid spot or outcome market identifier")]
  Invalid(Utf8Bytes),
}

/// Error returned when parsing a [`PerpsMarketIdentifier`](crate::info::perps::PerpsMarketIdentifier) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid perpetual market identifier")]
pub struct ParsePerpsMarketIdentifierError(pub(crate) Utf8Bytes);

/// Error returned when parsing a [`GrowthMode`](crate::info::perps::GrowthMode) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid growth mode")]
pub struct ParseGrowthModeError(pub(crate) Utf8Bytes);

/// Error returned when parsing a [`MarginMode`](crate::info::perps::MarginMode) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid margin mode")]
pub struct ParseMarginModeError(pub(crate) Utf8Bytes);

/// Error returned when parsing a [`LiquidationLeverageType`](crate::info::LiquidationLeverageType) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid liquidation leverage type")]
pub struct ParseLiquidationLeverageTypeError(pub(crate) Utf8Bytes);

/// Error returned when parsing an outcome identifier fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid outcome identifier")]
pub struct ParseOutcomeIdentifierError(pub(crate) Utf8Bytes);

/// Error returned when an unknown [`OutcomeSide`](crate::info::prediction::OutcomeSide) discriminant is encountered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid outcome side value")]
pub struct UnknownOutcomeSideValue(pub(crate) u8);

/// Error returned when parsing a [`ValueFormat`](crate::info::prediction::ValueFormat) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid value format")]
pub struct ParseValueFormatError(pub(crate) Utf8Bytes);

/// Error returned when parsing a [`CandleInterval`](crate::info::CandleInterval) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid candle interval")]
pub struct ParseCandleIntervalError(pub(crate) Utf8Bytes);

/// Error returned when parsing an [`OrderSide`](crate::info::OrderSide) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid order side")]
pub struct ParseOrderSideError(pub(crate) Utf8Bytes);

/// Error returned when parsing a [`VaultFollowerUser`](crate::info::VaultFollowerUser) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid vault follower user (`\"Leader\"` or hex address)")]
pub struct ParseVaultFollowerUserError(pub(crate) Utf8Bytes);

/// Error returned when parsing a [`MarketIdentifier`](crate::info::MarketIdentifier) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum ParseMarketIdentifierError {
  /// Error returned when parsing a spot market identifier fails.
  #[error(transparent)]
  Spot(#[from] ParseSpotPairIdentifierError),
  /// Error returned when parsing a perpetual market identifier fails.
  #[error(transparent)]
  Perps(#[from] ParsePerpsMarketIdentifierError),
  /// Error returned when parsing an outcome market identifier fails.
  #[error(transparent)]
  Outcome(#[from] ParseOutcomeIdentifierError),
  /// Error returned when the market identifier is empty.
  #[error("empty market identifier")]
  Empty,
}
