#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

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

/// The mid price within the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MidPrice {
  name: SmolStr,
  value: SmolStr,
}

impl MidPrice {
  /// Returns the name of the mid price.
  #[inline(always)]
  pub const fn name(&self) -> &SmolStr {
    &self.name
  }

  /// Returns the name of the mid price as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    &self.name
  }

  /// Returns the value of the mid price.
  #[inline(always)]
  pub const fn value(&self) -> &SmolStr {
    &self.value
  }

  /// Returns the value of the mid price as a string slice.
  #[inline(always)]
  pub fn value_ref(&self) -> &str {
    &self.value
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{Deserializer, Serializer, ser::SerializeMap};

  use crate::http::ResponseData;

  impl Serialize for ResponseData<Vec<MidPrice>> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut state = serializer.serialize_map(Some(self.len()))?;
      for mid_price in &self.0 {
        state.serialize_entry(mid_price.name(), mid_price.value())?;
      }
      state.end()
    }
  }

  impl<'de> Deserialize<'de> for ResponseData<Vec<MidPrice>> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      use core::fmt;
      use serde::de::{MapAccess, Visitor};

      struct MidPriceVisitor;

      impl<'de> Visitor<'de> for MidPriceVisitor {
        type Value = Vec<MidPrice>;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a map with a single key-value pair representing the mid price")
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
          M: MapAccess<'de>,
        {
          let mut mid_prices = Vec::with_capacity(map.size_hint().unwrap_or(0));
          while let Some((name, value)) = map.next_entry::<SmolStr, SmolStr>()? {
            mid_prices.push(MidPrice { name, value });
          }
          Ok(mid_prices)
        }
      }

      deserializer
        .deserialize_map(MidPriceVisitor)
        .map(ResponseData)
    }
  }
};
