use derive_more::Into;
use smol_str::SmolStr;

/// Error returned when parsing a perpetual market identifier fails.
#[derive(Debug, Clone, thiserror::Error, Into)]
#[error("`{0}` is not a valid perpetual market identifier")]
pub struct ParsePerpsMarketIdentifierError(pub(super) SmolStr);
