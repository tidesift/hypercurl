use derive_more::Into;
use smol_str::SmolStr;

use crate::info::prediction::error::ParseOutcomeIdentifierError;

/// Error returned when parsing a spot name fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Into)]
#[error("`{0}` is not a valid spot pair name")]
pub struct ParseSpotPairIdentifierError(pub(super) SmolStr);

/// Error returned when parsing a [`SpotMarketIdentifier`](super::SpotMarketIdentifier) fails.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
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
  Invalid(SmolStr),
}
