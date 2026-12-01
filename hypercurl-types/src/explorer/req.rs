use alloy_primitives::{Address, B256};
use derive_more::{From, IsVariant, TryUnwrap, Unwrap};

use super::BlockHeight;

/// Request parameters for the `blockDetails` explorer endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From)]
pub struct BlockDetailsRequest {
  height: BlockHeight,
}

impl BlockDetailsRequest {
  /// Creates a `blockDetails` request for the given block height.
  #[inline(always)]
  pub fn new(height: impl Into<BlockHeight>) -> Self {
    Self {
      height: height.into(),
    }
  }

  /// Returns the requested block height.
  #[inline(always)]
  pub const fn height(&self) -> BlockHeight {
    self.height
  }
}

impl From<u64> for BlockDetailsRequest {
  #[inline(always)]
  fn from(height: u64) -> Self {
    Self {
      height: BlockHeight::new(height),
    }
  }
}

/// Request parameters for the `txDetails` explorer endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From)]
pub struct TxDetailsRequest {
  hash: B256,
}

impl TxDetailsRequest {
  /// Creates a `txDetails` request for the given 32-byte L1 transaction hash.
  #[inline(always)]
  pub const fn new(hash: B256) -> Self {
    Self { hash }
  }

  /// Returns the requested transaction hash.
  #[inline(always)]
  pub const fn hash(&self) -> &B256 {
    &self.hash
  }
}

/// Request parameters for the `userDetails` explorer endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From)]
pub struct UserDetailsRequest {
  user: Address,
}

impl UserDetailsRequest {
  /// Creates a `userDetails` request for the given user wallet address.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self { user }
  }

  /// Returns the requested user wallet address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }
}

/// Request payload for the Hyperliquid Core `/explorer` endpoint.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum ExplorerRequest {
  /// Retrieves block metadata and execution-ordered transactions (`"blockDetails"`).
  BlockDetails(BlockDetailsRequest),
  /// Retrieves a single L1 transaction by hash (`"txDetails"`).
  TxDetails(TxDetailsRequest),
  /// Retrieves recent L1 transactions for a user address (`"userDetails"`).
  UserDetails(UserDetailsRequest),
}

impl ExplorerRequest {
  /// Creates a [`ExplorerRequest::BlockDetails`] request.
  #[inline(always)]
  pub fn block_details(height: impl Into<BlockHeight>) -> Self {
    Self::BlockDetails(BlockDetailsRequest::new(height))
  }

  /// Creates a [`ExplorerRequest::TxDetails`] request.
  #[inline(always)]
  pub const fn tx_details(hash: B256) -> Self {
    Self::TxDetails(TxDetailsRequest::new(hash))
  }

  /// Creates a [`ExplorerRequest::UserDetails`] request.
  #[inline(always)]
  pub const fn user_details(user: Address) -> Self {
    Self::UserDetails(UserDetailsRequest::new(user))
  }

  /// Returns the wire `"type"` discriminator for this explorer request.
  #[inline(always)]
  pub const fn request_type(&self) -> &'static str {
    match self {
      Self::BlockDetails(_) => "blockDetails",
      Self::TxDetails(_) => "txDetails",
      Self::UserDetails(_) => "userDetails",
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, MapAccess, Visitor},
    ser::SerializeStruct,
  };
  use smol_str::SmolStr;

  impl Serialize for ExplorerRequest {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut state = serializer.serialize_struct("ExplorerRequest", 2)?;
      match self {
        Self::BlockDetails(req) => {
          state.serialize_field("type", "blockDetails")?;
          state.serialize_field("height", &req.height())?;
        }
        Self::TxDetails(req) => {
          state.serialize_field("type", "txDetails")?;
          state.serialize_field("hash", req.hash())?;
        }
        Self::UserDetails(req) => {
          state.serialize_field("type", "userDetails")?;
          state.serialize_field("user", req.user())?;
        }
      }
      state.end()
    }
  }

  impl<'de> Deserialize<'de> for ExplorerRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct ExplorerRequestVisitor;

      impl<'de> Visitor<'de> for ExplorerRequestVisitor {
        type Value = ExplorerRequest;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("an explorer request object")
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
          M: MapAccess<'de>,
        {
          let mut kind: Option<SmolStr> = None;
          let mut height: Option<BlockHeight> = None;
          let mut hash: Option<B256> = None;
          let mut user: Option<Address> = None;

          while let Some(key) = map.next_key::<SmolStr>()? {
            match key.as_str() {
              "type" => {
                if kind.is_some() {
                  return Err(Error::duplicate_field("type"));
                }
                kind = Some(map.next_value()?);
              }
              "height" => {
                if height.is_some() {
                  return Err(Error::duplicate_field("height"));
                }
                height = Some(map.next_value()?);
              }
              "hash" => {
                if hash.is_some() {
                  return Err(Error::duplicate_field("hash"));
                }
                hash = Some(map.next_value()?);
              }
              "user" => {
                if user.is_some() {
                  return Err(Error::duplicate_field("user"));
                }
                user = Some(map.next_value()?);
              }
              #[cfg(feature = "strict-serde")]
              unknown => {
                return Err(Error::unknown_field(
                  unknown,
                  &["type", "height", "hash", "user"],
                ));
              }
              #[cfg(not(feature = "strict-serde"))]
              _ => {
                let _ = map.next_value::<IgnoredAny>()?;
              }
            }
          }

          match kind.as_deref() {
            Some("blockDetails") => {
              if hash.is_some() || user.is_some() {
                return Err(Error::custom(
                  "unexpected field for `blockDetails` explorer request",
                ));
              }
              let height = height.ok_or_else(|| Error::missing_field("height"))?;
              Ok(ExplorerRequest::BlockDetails(BlockDetailsRequest {
                height,
              }))
            }
            Some("txDetails") => {
              if height.is_some() || user.is_some() {
                return Err(Error::custom(
                  "unexpected field for `txDetails` explorer request",
                ));
              }
              let hash = hash.ok_or_else(|| Error::missing_field("hash"))?;
              Ok(ExplorerRequest::TxDetails(TxDetailsRequest { hash }))
            }
            Some("userDetails") => {
              if height.is_some() || hash.is_some() {
                return Err(Error::custom(
                  "unexpected field for `userDetails` explorer request",
                ));
              }
              let user = user.ok_or_else(|| Error::missing_field("user"))?;
              Ok(ExplorerRequest::UserDetails(UserDetailsRequest { user }))
            }
            Some(other) => Err(Error::unknown_variant(
              other,
              &["blockDetails", "txDetails", "userDetails"],
            )),
            None => Err(Error::missing_field("type")),
          }
        }
      }

      deserializer.deserialize_map(ExplorerRequestVisitor)
    }
  }
};
