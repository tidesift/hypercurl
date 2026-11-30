use derive_more::Into;
use smol_str::SmolStr;

/// Error returned when parsing an outcome identifier fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid outcome identifier")]
pub struct ParseOutcomeIdentifierError(pub(super) SmolStr);

/// Error returned when an unknown outcome side value is encountered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid outcome side value")]
pub struct UnknownOutcomeSideValue(pub(super) u8);

/// Error returned when parsing a [`ValueFormat`](super::ValueFormat) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid value format")]
pub struct ParseValueFormatError(pub(super) SmolStr);
