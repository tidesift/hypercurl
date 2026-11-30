use derive_more::Into;
use smol_str::SmolStr;

/// Error returned when parsing an outcome identifier fails.
#[derive(Debug, Clone, thiserror::Error, Into)]
#[error("`{0}` is not a valid outcome identifier")]
pub struct ParseOutcomeIdentifierError(pub(super) SmolStr);

/// Error returned when an unknown outcome side value is encountered.
#[derive(Debug, Clone, thiserror::Error, Into)]
#[error("`{0}` is not a valid outcome side value")]
pub struct UnknownOutcomeSideValue(pub(super) u8);
