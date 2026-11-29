macro_rules! numeric_value {
  ($name:ident, $inner:ty, $description:literal) => {
    #[doc = $description]
    #[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
    #[derive(derive_more::From, derive_more::Into)]
    #[repr(transparent)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    #[cfg_attr(feature = "serde", serde(transparent))]
    pub struct $name($inner);

    impl $name {
      /// Creates a value from its underlying integer.
      #[inline(always)]
      pub const fn new(value: $inner) -> Self {
        Self(value)
      }

      /// Returns the underlying integer.
      #[inline(always)]
      pub const fn value(&self) -> $inner {
        self.0
      }
    }
  };
}

numeric_value!(
  SizeDecimals,
  u8,
  "The maximum number of decimal places allowed in an order quantity."
);

/// The data structures for the hyperliquid core API spot info.
pub mod spot;

/// The data structures for the hyperliquid core API perpetuals info.
pub mod derivatives;

/// The status of pair deploy auctions within the Hyperliquid Core API.
mod pair_deploy_auction_status;
