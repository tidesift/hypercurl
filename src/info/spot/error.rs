use derive_more::Into;
use smol_str::SmolStr;

/// Error returned when parsing a spot name fails.
#[derive(Debug, Clone, thiserror::Error, Into)]
#[error("`{0}` is not a valid spot pair name")]
pub struct ParseSpotPairIdentifierError(pub(super) SmolStr);
