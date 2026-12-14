#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use vitrina::View;

use super::PerpsMarketIdentifier;
use crate::ImmutableSlice;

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
  (
    /// Per-coin concise annotation entry (`[coin, annotation]`) returned by `perpConciseAnnotations`.
    CoinConciseAnnotation {
      coin: PerpsMarketIdentifier => "perpetual market identifier",
      annotation: ConciseAnnotation => "concise annotation metadata",
    }
  ),
);

/// Concise annotation metadata for a perpetual market in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ConciseAnnotation {
  /// The category of the perpetual market.
  #[view(get(name = category_ref, type = &str, fn = Category::as_str, attrs(inline)))]
  category: Category,
  /// The display name of the perpetual market, if configured.
  #[view(get(by = as_ref), get(name = display_name_ref, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_name: Option<SmolStr>,
  /// The search keywords, if present.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  keywords: Option<ImmutableSlice<SmolStr>>,
}

impl ConciseAnnotation {
  /// Returns the search keywords as a slice, or an empty slice when omitted.
  #[inline(always)]
  pub fn keywords_ref(&self) -> &[SmolStr] {
    self.keywords.as_deref().unwrap_or_default()
  }
}

impl From<Annotation> for ConciseAnnotation {
  #[inline(always)]
  fn from(annotation: Annotation) -> Self {
    Self {
      category: annotation.category,
      display_name: annotation.display_name,
      keywords: annotation.keywords,
    }
  }
}

/// Detailed annotation metadata for a perpetual market in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Annotation {
  /// The category of the perpetual market.
  #[view(get(name = category_ref, type = &str, fn = Category::as_str, attrs(inline)))]
  category: Category,
  /// The description of the perpetual market.
  #[view(get(by = ref), get(name = description_ref, attrs(inline)))]
  description: SmolStr,
  /// The display name of the perpetual market, if configured.
  #[view(get(by = as_ref), get(name = display_name_ref, attrs(inline)))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  display_name: Option<SmolStr>,
  /// The search keywords, if present.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  keywords: Option<ImmutableSlice<SmolStr>>,
}

impl Annotation {
  /// Returns the search keywords as a slice, or an empty slice when omitted.
  #[inline(always)]
  pub fn keywords_ref(&self) -> &[SmolStr] {
    self.keywords.as_deref().unwrap_or_default()
  }
}
