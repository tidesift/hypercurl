use core::str::FromStr;

use alloy_primitives::{Address, B256};
use derive_more::{AsRef, Deref, From, Into};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{ImmutableSlice, Utf8Bytes};

mod req;

pub use req::{BlockDetailsRequest, ExplorerRequest, TxDetailsRequest, UserDetailsRequest};

/// Non-negative Hyperliquid L1 block height.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into, View)]
#[view(view = copy, new(const, attrs(inline)), get(const, attrs(inline)))]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct BlockHeight(
  /// The underlying `u64` block height.
  #[view(rename = value)]
  u64,
);

impl core::fmt::Display for BlockHeight {
  #[inline]
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    self.0.fmt(f)
  }
}

impl FromStr for BlockHeight {
  type Err = core::num::ParseIntError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    s.parse::<u64>().map(Self)
  }
}

/// Block proposer identifier reported by `blockDetails`.
///
/// Preserves the exact wire representation across both historical CometBFT/Tendermint blocks
/// (40 uppercase hex characters without `0x`) and modern HyperBFT blocks (`0x`-prefixed
/// 20-byte addresses). Use [`Proposer::to_address`] to parse either form into an [`Address`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, Into, Deref, AsRef, View)]
#[view(new(const, attrs(inline)), get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Proposer(
  /// The raw wire proposer identifier as a string slice.
  #[view(rename = as_str)]
  Utf8Bytes,
);

impl Proposer {
  /// Parses the proposer string into a 20-byte [`Address`], accepting both `0x`-prefixed
  /// HyperBFT addresses and bare 40-hex Tendermint validator addresses.
  #[inline]
  pub fn to_address(&self) -> Option<Address> {
    self.0.parse::<Address>().ok()
  }
}

impl core::fmt::Display for Proposer {
  #[inline]
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    f.write_str(self.as_str())
  }
}

impl AsRef<str> for Proposer {
  #[inline(always)]
  fn as_ref(&self) -> &str {
    self.as_str()
  }
}

impl core::borrow::Borrow<str> for Proposer {
  #[inline(always)]
  fn borrow(&self) -> &str {
    self.as_str()
  }
}

impl From<&str> for Proposer {
  #[inline(always)]
  fn from(s: &str) -> Self {
    Self(Utf8Bytes::copy_from_str(s))
  }
}

impl From<String> for Proposer {
  #[inline(always)]
  fn from(s: String) -> Self {
    Self(crate::utf8_from_string(s))
  }
}

impl FromStr for Proposer {
  type Err = core::convert::Infallible;

  #[inline(always)]
  fn from_str(s: &str) -> Result<Self, Self::Err> {
    Ok(Self::from(s))
  }
}

impl PartialEq<str> for Proposer {
  #[inline(always)]
  fn eq(&self, other: &str) -> bool {
    self.as_str() == other
  }
}

impl PartialEq<&str> for Proposer {
  #[inline(always)]
  fn eq(&self, other: &&str) -> bool {
    self.as_str() == *other
  }
}

/// Lightweight projection of an explorer transaction's `action` payload capturing only its
/// wire type tag.
///
/// Useful when indexing blocks or user transaction histories at high throughput without
/// allocating a full dynamic JSON value tree for every action payload.
///
/// Supports both standard object-encoded actions (`{"type": "order", ...}`) and legacy
/// positional-array actions returned by `/explorer` (`["PerpDexClassTransfer", ...]`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize))]
pub struct ActionTag {
  /// The wire `"type"` discriminator of the transaction action.
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  #[view(new(into), get(by = ref), get(name = kind_ref, attrs(inline)))]
  kind: Utf8Bytes,
}

/// A single Hyperliquid L1 transaction returned by `txDetails`, `blockDetails`, and `userDetails`.
///
/// Generic over the action payload type `A` so callers can decode full dynamic JSON values,
/// lightweight [`ActionTag`] projections, or strongly-typed action models.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TxDetails<A> {
  /// The UTC execution timestamp of the transaction.
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  #[view(get(by = copy))]
  time: Timestamp,
  /// The resolved sender wallet address.
  #[view(get(by = ref))]
  user: Address,
  /// The transaction action payload.
  #[view(get(by = ref), into(attrs(inline)))]
  action: A,
  /// The L1 block height in which this transaction was included.
  block: BlockHeight,
  /// The 32-byte L1 transaction hash.
  #[view(get(by = ref))]
  hash: B256,
  /// The top-level execution error message, or `None` if the transaction succeeded.
  #[cfg_attr(feature = "serde", serde(default))]
  #[view(get(by = as_ref), get(name = error_ref, attrs(inline)))]
  error: Option<Utf8Bytes>,
}

impl<A> TxDetails<A> {
  /// Returns `true` if the transaction succeeded (`error` is `None`).
  #[inline(always)]
  pub const fn is_ok(&self) -> bool {
    self.error.is_none()
  }

  /// Returns `true` if the transaction failed with an execution error (`error` is `Some`).
  #[inline(always)]
  pub const fn is_err(&self) -> bool {
    self.error.is_some()
  }

  /// Transforms the inner action payload while preserving all transaction metadata.
  #[inline]
  pub fn map_action<B>(self, f: impl FnOnce(A) -> B) -> TxDetails<B> {
    TxDetails {
      time: self.time,
      user: self.user,
      action: f(self.action),
      block: self.block,
      hash: self.hash,
      error: self.error,
    }
  }
}

/// Block metadata and execution-ordered transactions returned by `blockDetails`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BlockDetails<A> {
  /// The L1 block height.
  height: BlockHeight,
  /// The UTC block timestamp.
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  #[view(get(by = copy))]
  block_time: Timestamp,
  /// The 32-byte consensus block hash.
  #[view(get(by = ref))]
  hash: B256,
  /// The block proposer identifier.
  #[view(get(name = proposer_ref, type = &str, fn = Proposer::as_str, attrs(inline)))]
  proposer: Proposer,
  /// The number of transactions reported for this block.
  num_txs: u64,
  /// The ordered transactions in this block.
  #[view(
    get(by = ref),
    get(name = txs_ref, type = &[TxDetails<A>], fn = ImmutableSlice::as_slice, attrs(inline)),
  )]
  txs: ImmutableSlice<TxDetails<A>>,
}

/// User transaction list returned by `userDetails`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserDetails<A> {
  /// The user's recent transactions.
  #[view(
    get(by = ref),
    get(name = txs_ref, type = &[TxDetails<A>], fn = ImmutableSlice::as_slice, attrs(inline)),
  )]
  txs: ImmutableSlice<TxDetails<A>>,
}

impl<A> UserDetails<A> {
  /// Returns `true` if no transactions were returned for the user.
  #[inline(always)]
  pub fn is_empty(&self) -> bool {
    self.txs.is_empty()
  }

  /// Returns the number of transactions returned for the user.
  #[inline(always)]
  pub fn len(&self) -> usize {
    self.txs.len()
  }
}

/// Application-level error payload returned with HTTP 200 by the Hyperliquid `/explorer` endpoint
/// (`{"type": "error", "message": "..."}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[error("{message}")]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerError {
  /// The explorer RPC error message.
  #[view(new(into), get(by = ref), get(name = message_ref, attrs(inline)))]
  message: Utf8Bytes,
}

/// Tagged top-level response envelope returned by the Hyperliquid `/explorer` endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum ExplorerResponse<A> {
  /// Block metadata and transactions (`{"type": "blockDetails", "blockDetails": {...}}`).
  BlockDetails(BlockDetails<A>),
  /// Single transaction details (`{"type": "txDetails", "tx": {...}}`).
  TxDetails(Box<TxDetails<A>>),
  /// Recent transactions for a user (`{"type": "userDetails", "txs": [...]}`).
  UserDetails(UserDetails<A>),
  /// Application-level explorer RPC error (`{"type": "error", "message": "..."}`).
  Error(ExplorerError),
}

impl<A> From<TxDetails<A>> for ExplorerResponse<A> {
  #[inline(always)]
  fn from(tx: TxDetails<A>) -> Self {
    Self::TxDetails(Box::new(tx))
  }
}

impl<A> ExplorerResponse<A> {
  /// Returns the wire `"type"` discriminator for this explorer response.
  #[inline(always)]
  pub const fn response_type(&self) -> &'static str {
    match self {
      Self::BlockDetails(_) => "blockDetails",
      Self::TxDetails(_) => "txDetails",
      Self::UserDetails(_) => "userDetails",
      Self::Error(_) => "error",
    }
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use core::marker::PhantomData;

  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, IgnoredAny, MapAccess, SeqAccess, Visitor},
    ser::SerializeStruct,
  };

  impl<'de> Deserialize<'de> for ActionTag {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct ActionTagVisitor;

      impl<'de> Visitor<'de> for ActionTagVisitor {
        type Value = ActionTag;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str(
            "an explorer action object with a `type` field or a positional action array starting with its type string",
          )
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
          M: MapAccess<'de>,
        {
          let mut kind: Option<Utf8Bytes> = None;
          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            if key.as_str() == "type" {
              if kind.is_some() {
                return Err(Error::duplicate_field("type"));
              }
              kind = Some(map.next_value()?);
            } else {
              let _ = map.next_value::<IgnoredAny>()?;
            }
          }
          let kind = kind.ok_or_else(|| Error::missing_field("type"))?;
          Ok(ActionTag { kind })
        }

        fn visit_seq<S>(self, mut seq: S) -> Result<Self::Value, S::Error>
        where
          S: SeqAccess<'de>,
        {
          let kind = seq
            .next_element::<Utf8Bytes>()?
            .ok_or_else(|| Error::invalid_length(0, &self))?;
          while seq.next_element::<IgnoredAny>()?.is_some() {}
          Ok(ActionTag { kind })
        }
      }

      deserializer.deserialize_any(ActionTagVisitor)
    }
  }

  impl<A: Serialize> Serialize for ExplorerResponse<A> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut state = serializer.serialize_struct("ExplorerResponse", 2)?;
      match self {
        Self::BlockDetails(block) => {
          state.serialize_field("type", "blockDetails")?;
          state.serialize_field("blockDetails", block)?;
        }
        Self::TxDetails(tx) => {
          state.serialize_field("type", "txDetails")?;
          state.serialize_field("tx", tx)?;
        }
        Self::UserDetails(user) => {
          state.serialize_field("type", "userDetails")?;
          state.serialize_field("txs", user.txs())?;
        }
        Self::Error(err) => {
          state.serialize_field("type", "error")?;
          state.serialize_field("message", err.message())?;
        }
      }
      state.end()
    }
  }

  impl<'de, A: Deserialize<'de>> Deserialize<'de> for ExplorerResponse<A> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct ExplorerResponseVisitor<A>(PhantomData<fn() -> A>);

      impl<'de, A: Deserialize<'de>> Visitor<'de> for ExplorerResponseVisitor<A> {
        type Value = ExplorerResponse<A>;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("an explorer response object")
        }

        fn visit_map<M>(self, mut map: M) -> Result<Self::Value, M::Error>
        where
          M: MapAccess<'de>,
        {
          let mut kind: Option<Utf8Bytes> = None;
          let mut block_details: Option<BlockDetails<A>> = None;
          let mut tx: Option<Box<TxDetails<A>>> = None;
          let mut txs: Option<ImmutableSlice<TxDetails<A>>> = None;
          let mut message: Option<Utf8Bytes> = None;

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            match key.as_str() {
              "type" => {
                if kind.is_some() {
                  return Err(Error::duplicate_field("type"));
                }
                kind = Some(map.next_value()?);
              }
              "blockDetails" => {
                if block_details.is_some() {
                  return Err(Error::duplicate_field("blockDetails"));
                }
                block_details = Some(map.next_value()?);
              }
              "tx" => {
                if tx.is_some() {
                  return Err(Error::duplicate_field("tx"));
                }
                tx = Some(map.next_value()?);
              }
              "txs" => {
                if txs.is_some() {
                  return Err(Error::duplicate_field("txs"));
                }
                txs = Some(map.next_value()?);
              }
              "message" => {
                if message.is_some() {
                  return Err(Error::duplicate_field("message"));
                }
                message = Some(map.next_value()?);
              }
              #[cfg(feature = "strict-serde")]
              unknown => {
                return Err(Error::unknown_field(
                  unknown,
                  &["type", "blockDetails", "tx", "txs", "message"],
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
              if tx.is_some() || txs.is_some() || message.is_some() {
                return Err(Error::custom(
                  "unexpected field for `blockDetails` explorer response",
                ));
              }
              let block = block_details.ok_or_else(|| Error::missing_field("blockDetails"))?;
              Ok(ExplorerResponse::BlockDetails(block))
            }
            Some("txDetails") => {
              if block_details.is_some() || txs.is_some() || message.is_some() {
                return Err(Error::custom(
                  "unexpected field for `txDetails` explorer response",
                ));
              }
              let tx = tx.ok_or_else(|| Error::missing_field("tx"))?;
              Ok(ExplorerResponse::TxDetails(tx))
            }
            Some("userDetails") => {
              if block_details.is_some() || tx.is_some() || message.is_some() {
                return Err(Error::custom(
                  "unexpected field for `userDetails` explorer response",
                ));
              }
              let txs = txs.ok_or_else(|| Error::missing_field("txs"))?;
              Ok(ExplorerResponse::UserDetails(UserDetails { txs }))
            }
            Some("error") => {
              if block_details.is_some() || tx.is_some() || txs.is_some() {
                return Err(Error::custom(
                  "unexpected field for `error` explorer response",
                ));
              }
              let message = message.ok_or_else(|| Error::missing_field("message"))?;
              Ok(ExplorerResponse::Error(ExplorerError { message }))
            }
            Some(other) => Err(Error::unknown_variant(
              other,
              &["blockDetails", "txDetails", "userDetails", "error"],
            )),
            None => Err(Error::missing_field("type")),
          }
        }
      }

      deserializer.deserialize_map(ExplorerResponseVisitor(PhantomData))
    }
  }
};

#[cfg(test)]
mod tests;
