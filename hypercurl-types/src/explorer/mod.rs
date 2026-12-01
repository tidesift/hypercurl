use core::str::FromStr;

use alloy_primitives::{Address, B256};
use derive_more::{AsRef, Deref, From, Into, IsVariant, TryUnwrap, Unwrap};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::ImmutableSlice;

mod req;

pub use req::{BlockDetailsRequest, ExplorerRequest, TxDetailsRequest, UserDetailsRequest};

/// Non-negative Hyperliquid L1 block height.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, From, Into)]
#[repr(transparent)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct BlockHeight(u64);

impl BlockHeight {
  /// Creates a [`BlockHeight`] from a raw `u64`.
  #[inline(always)]
  pub const fn new(value: u64) -> Self {
    Self(value)
  }

  /// Returns the underlying `u64` block height.
  #[inline(always)]
  pub const fn value(&self) -> u64 {
    self.0
  }
}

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
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, Into, Deref, AsRef)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct Proposer(SmolStr);

impl Proposer {
  /// Creates a [`Proposer`] from a [`SmolStr`].
  #[inline(always)]
  pub const fn new(value: SmolStr) -> Self {
    Self(value)
  }

  /// Returns the raw wire proposer identifier as a string slice.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    self.0.as_str()
  }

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
    Self(SmolStr::new(s))
  }
}

impl From<String> for Proposer {
  #[inline(always)]
  fn from(s: String) -> Self {
    Self(SmolStr::from(s))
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

/// Lightweight projection of an explorer transaction's `action` object capturing only its `"type"` tag.
///
/// Useful when indexing blocks or user transaction histories at high throughput without
/// allocating a full dynamic JSON value tree for every action payload.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ActionTag {
  #[cfg_attr(feature = "serde", serde(rename = "type"))]
  kind: SmolStr,
}

impl ActionTag {
  /// Creates an [`ActionTag`] with the given action `"type"` string.
  #[inline]
  pub fn new(kind: impl Into<SmolStr>) -> Self {
    Self { kind: kind.into() }
  }

  /// Returns the wire `"type"` discriminator of the transaction action.
  #[inline(always)]
  pub const fn kind(&self) -> &SmolStr {
    &self.kind
  }

  /// Returns the wire `"type"` discriminator as a string slice.
  #[inline(always)]
  pub fn kind_ref(&self) -> &str {
    self.kind.as_str()
  }
}

/// A single Hyperliquid L1 transaction returned by `txDetails`, `blockDetails`, and `userDetails`.
///
/// Generic over the action payload type `A` so callers can decode full dynamic JSON values,
/// lightweight [`ActionTag`] projections, or strongly-typed action models.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TxDetails<A> {
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  user: Address,
  action: A,
  block: BlockHeight,
  hash: B256,
  #[cfg_attr(feature = "serde", serde(default))]
  error: Option<SmolStr>,
}

impl<A> TxDetails<A> {
  /// Returns the UTC execution timestamp of the transaction.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the resolved sender wallet address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns a reference to the transaction action payload.
  #[inline(always)]
  pub const fn action(&self) -> &A {
    &self.action
  }

  /// Consumes the transaction and returns its action payload.
  #[inline(always)]
  pub fn into_action(self) -> A {
    self.action
  }

  /// Returns the L1 block height in which this transaction was included.
  #[inline(always)]
  pub const fn block(&self) -> BlockHeight {
    self.block
  }

  /// Returns the 32-byte L1 transaction hash.
  #[inline(always)]
  pub const fn hash(&self) -> &B256 {
    &self.hash
  }

  /// Returns the top-level execution error message, or `None` if the transaction succeeded.
  #[inline(always)]
  pub const fn error(&self) -> Option<&SmolStr> {
    self.error.as_ref()
  }

  /// Returns the top-level execution error message as a string slice, if any.
  #[inline(always)]
  pub fn error_ref(&self) -> Option<&str> {
    self.error.as_deref()
  }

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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct BlockDetails<A> {
  height: BlockHeight,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  block_time: Timestamp,
  hash: B256,
  proposer: Proposer,
  num_txs: u64,
  txs: ImmutableSlice<TxDetails<A>>,
}

impl<A> BlockDetails<A> {
  /// Returns the L1 block height.
  #[inline(always)]
  pub const fn height(&self) -> BlockHeight {
    self.height
  }

  /// Returns the UTC block timestamp.
  #[inline(always)]
  pub const fn block_time(&self) -> Timestamp {
    self.block_time
  }

  /// Returns the 32-byte consensus block hash.
  #[inline(always)]
  pub const fn hash(&self) -> &B256 {
    &self.hash
  }

  /// Returns the block proposer identifier.
  #[inline(always)]
  pub const fn proposer(&self) -> &Proposer {
    &self.proposer
  }

  /// Returns the block proposer identifier as a string slice.
  #[inline(always)]
  pub fn proposer_ref(&self) -> &str {
    self.proposer.as_str()
  }

  /// Returns the number of transactions reported for this block.
  #[inline(always)]
  pub const fn num_txs(&self) -> u64 {
    self.num_txs
  }

  /// Returns the ordered transactions in this block as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn txs(&self) -> &ImmutableSlice<TxDetails<A>> {
    &self.txs
  }

  /// Returns the ordered transactions in this block as a slice.
  #[inline(always)]
  pub fn txs_ref(&self) -> &[TxDetails<A>] {
    self.txs.as_ref()
  }
}

/// User transaction list returned by `userDetails`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct UserDetails<A> {
  txs: ImmutableSlice<TxDetails<A>>,
}

impl<A> UserDetails<A> {
  /// Creates a [`UserDetails`] from an [`ImmutableSlice`] of transactions.
  #[inline(always)]
  pub const fn new(txs: ImmutableSlice<TxDetails<A>>) -> Self {
    Self { txs }
  }

  /// Returns the user's recent transactions as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn txs(&self) -> &ImmutableSlice<TxDetails<A>> {
    &self.txs
  }

  /// Returns the user's recent transactions as a slice.
  #[inline(always)]
  pub fn txs_ref(&self) -> &[TxDetails<A>] {
    self.txs.as_ref()
  }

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
#[derive(Debug, Clone, PartialEq, Eq, Hash, thiserror::Error)]
#[error("{message}")]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ExplorerError {
  message: SmolStr,
}

impl ExplorerError {
  /// Creates an [`ExplorerError`] with the given message.
  #[inline]
  pub fn new(message: impl Into<SmolStr>) -> Self {
    Self {
      message: message.into(),
    }
  }

  /// Returns the explorer RPC error message.
  #[inline(always)]
  pub const fn message(&self) -> &SmolStr {
    &self.message
  }

  /// Returns the explorer RPC error message as a string slice.
  #[inline(always)]
  pub fn message_ref(&self) -> &str {
    self.message.as_str()
  }
}

/// Tagged top-level response envelope returned by the Hyperliquid `/explorer` endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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

  #[cfg(not(feature = "strict-serde"))]
  use serde::de::IgnoredAny;
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{Error, MapAccess, Visitor},
    ser::SerializeStruct,
  };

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
          let mut kind: Option<SmolStr> = None;
          let mut block_details: Option<BlockDetails<A>> = None;
          let mut tx: Option<Box<TxDetails<A>>> = None;
          let mut txs: Option<ImmutableSlice<TxDetails<A>>> = None;
          let mut message: Option<SmolStr> = None;

          while let Some(key) = map.next_key::<SmolStr>()? {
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
