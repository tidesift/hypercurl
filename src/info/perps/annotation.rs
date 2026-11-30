use smol_str::SmolStr;
use triomphe::Arc;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use super::PerpsMarketIdentifier;
#[cfg(feature = "serde")]
use crate::utils::serde::optional_arc_array;

string_value!(
  Category,
  "The asset category label assigned to a perpetual market (e.g., `\"stocks\"`, `\"crypto\"`, `\"commodities\"`, `\"indices\"`, `\"fx\"`)."
);

crate::utils::array_key_value_newtype!(
  (
    /// Per-coin category entry (`[coin, category]`) returned by `perpCategories`.
    CoinCategory {
      coin: PerpsMarketIdentifier => "perpetual market identifier",
      category: Category => "asset category",
    }
  ),
);

/// Detailed annotation metadata for a perpetual market in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Annotation {
  category: Category,
  description: SmolStr,
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_name: Option<SmolStr>,
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "optional_arc_array"
    )
  )]
  keywords: Option<Arc<[SmolStr]>>,
}

impl Annotation {
  /// Returns the category of the perpetual market.
  #[inline(always)]
  pub const fn category(&self) -> &Category {
    &self.category
  }

  /// Returns the category of the perpetual market as a string slice.
  #[inline(always)]
  pub fn category_ref(&self) -> &str {
    self.category.as_str()
  }

  /// Returns the description of the perpetual market.
  #[inline(always)]
  pub const fn description(&self) -> &SmolStr {
    &self.description
  }

  /// Returns the description of the perpetual market as a string slice.
  #[inline(always)]
  pub fn description_ref(&self) -> &str {
    self.description.as_str()
  }

  /// Returns the display name of the perpetual market, if configured.
  #[inline(always)]
  pub const fn display_name(&self) -> Option<&SmolStr> {
    self.display_name.as_ref()
  }

  /// Returns the display name of the perpetual market as a string slice, if configured.
  #[inline(always)]
  pub fn display_name_ref(&self) -> Option<&str> {
    self.display_name.as_deref()
  }

  /// Returns the search keywords as an `Arc` slice, if present.
  #[inline(always)]
  pub const fn keywords(&self) -> Option<&Arc<[SmolStr]>> {
    self.keywords.as_ref()
  }

  /// Returns the search keywords as a slice, or an empty slice when omitted.
  #[inline(always)]
  pub fn keywords_ref(&self) -> &[SmolStr] {
    self.keywords.as_deref().unwrap_or_default()
  }
}
