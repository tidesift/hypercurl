use derive_more::Into;
use smol_str::SmolStr;

/// Error returned when parsing a perpetual market identifier fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid perpetual market identifier")]
pub struct ParsePerpsMarketIdentifierError(pub(super) SmolStr);

/// Error returned when parsing a [`GrowthMode`](super::GrowthMode) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid growth mode")]
pub struct ParseGrowthModeError(pub(super) SmolStr);

/// Error returned when parsing a [`MarginMode`](super::MarginMode) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid margin mode")]
pub struct ParseMarginModeError(pub(super) SmolStr);
