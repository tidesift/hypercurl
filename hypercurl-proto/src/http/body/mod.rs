use std::borrow::Cow;

use derive_more::{AsMut, AsRef, Deref, DerefMut, From, IsVariant, TryUnwrap, Unwrap};
use smol_str::SmolStr;

#[cfg(feature = "serde")]
use hypercurl_types::{
  exchange, explorer,
  info::{self, perps, prediction, spot},
};

/// Serialized HTTP request payload produced by a protocol operation.
///
/// Zero-parameter Hyperliquid `/info` requests use [`EncodedBody::Static`] to avoid
/// heap allocation and JSON re-serialization on the hot path.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
pub enum EncodedBody {
  /// Static pre-encoded payload bytes (zero heap allocation).
  Static(&'static [u8]),
  /// Dynamically serialized payload bytes.
  Owned(Vec<u8>),
}

impl EncodedBody {
  /// Creates a zero-allocation body from a static UTF-8 JSON string slice.
  #[inline(always)]
  pub const fn from_static_str(s: &'static str) -> Self {
    Self::Static(s.as_bytes())
  }

  /// Creates a zero-allocation body from a static byte slice.
  #[inline(always)]
  pub const fn from_static_bytes(bytes: &'static [u8]) -> Self {
    Self::Static(bytes)
  }

  /// Creates an owned body from a byte vector.
  #[inline(always)]
  pub const fn from_vec(bytes: Vec<u8>) -> Self {
    Self::Owned(bytes)
  }

  /// Creates an owned body from a UTF-8 `String`.
  #[inline(always)]
  pub fn from_string(s: String) -> Self {
    Self::Owned(s.into_bytes())
  }

  /// Returns the encoded payload bytes.
  #[inline(always)]
  pub fn as_bytes(&self) -> &[u8] {
    match self {
      Self::Static(bytes) => bytes,
      Self::Owned(bytes) => bytes.as_slice(),
    }
  }

  /// Returns the encoded payload as a UTF-8 string slice.
  #[inline(always)]
  pub fn as_str(&self) -> Result<&str, core::str::Utf8Error> {
    core::str::from_utf8(self.as_bytes())
  }

  /// Returns the payload length in bytes.
  #[inline(always)]
  pub fn len(&self) -> usize {
    self.as_bytes().len()
  }

  /// Returns `true` if the payload is empty.
  #[inline(always)]
  pub fn is_empty(&self) -> bool {
    self.as_bytes().is_empty()
  }

  /// Consumes this body into a `Vec<u8>`, cloning only if backed by a static slice.
  #[inline]
  pub fn into_vec(self) -> Vec<u8> {
    match self {
      Self::Static(bytes) => bytes.to_vec(),
      Self::Owned(bytes) => bytes,
    }
  }

  /// Consumes this body into a [`Cow<'static, [u8]>`] without allocating.
  #[inline(always)]
  pub fn into_cow(self) -> Cow<'static, [u8]> {
    match self {
      Self::Static(bytes) => Cow::Borrowed(bytes),
      Self::Owned(bytes) => Cow::Owned(bytes),
    }
  }
}

impl AsRef<[u8]> for EncodedBody {
  #[inline(always)]
  fn as_ref(&self) -> &[u8] {
    self.as_bytes()
  }
}

impl core::ops::Deref for EncodedBody {
  type Target = [u8];

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    self.as_bytes()
  }
}

impl From<&'static [u8]> for EncodedBody {
  #[inline(always)]
  fn from(bytes: &'static [u8]) -> Self {
    Self::Static(bytes)
  }
}

impl From<&'static str> for EncodedBody {
  #[inline(always)]
  fn from(s: &'static str) -> Self {
    Self::from_static_str(s)
  }
}

impl From<Vec<u8>> for EncodedBody {
  #[inline(always)]
  fn from(bytes: Vec<u8>) -> Self {
    Self::Owned(bytes)
  }
}

impl From<String> for EncodedBody {
  #[inline(always)]
  fn from(s: String) -> Self {
    Self::from_string(s)
  }
}

impl From<SmolStr> for EncodedBody {
  #[inline(always)]
  fn from(s: SmolStr) -> Self {
    Self::Owned(s.as_bytes().to_vec())
  }
}

/// Marks a payload `T` to be serialized as JSON in HTTP requests or deserialized
/// directly as JSON in [`ResponseData`].
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, AsRef, AsMut, Deref, DerefMut, From,
)]
#[repr(transparent)]
pub struct Json<T>(pub T);

impl<T> Json<T> {
  /// Creates a new JSON payload wrapper.
  #[inline(always)]
  pub const fn new(data: T) -> Self {
    Self(data)
  }

  /// Consumes the wrapper and returns the inner value.
  #[inline(always)]
  pub fn into_inner(self) -> T {
    self.0
  }

  /// Returns a reference to the inner value.
  #[inline(always)]
  pub const fn as_inner(&self) -> &T {
    &self.0
  }

  /// Returns a mutable reference to the inner value.
  #[inline(always)]
  pub const fn as_inner_mut(&mut self) -> &mut T {
    &mut self.0
  }
}

/// Marks a pre-encoded raw JSON payload (`&'static str`, `String`, `Vec<u8>`, etc.)
/// to be sent as-is with `Content-Type: application/json` without re-serialization.
#[derive(
  Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, AsRef, AsMut, Deref, DerefMut, From,
)]
#[repr(transparent)]
pub struct RawJson<B>(pub B);

impl<B> RawJson<B> {
  /// Creates a new raw JSON payload wrapper.
  #[inline(always)]
  pub const fn new(body: B) -> Self {
    Self(body)
  }

  /// Consumes the wrapper and returns the inner body.
  #[inline(always)]
  pub fn into_inner(self) -> B {
    self.0
  }

  /// Returns a reference to the inner body.
  #[inline(always)]
  pub const fn as_inner(&self) -> &B {
    &self.0
  }

  /// Returns a mutable reference to the inner body.
  #[inline(always)]
  pub const fn as_inner_mut(&mut self) -> &mut B {
    &mut self.0
  }
}

/// The request data wrapper, symmetric to [`ResponseData`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, AsRef, AsMut, Deref, DerefMut)]
#[repr(transparent)]
pub struct RequestData<B: ?Sized>(pub(crate) B);

impl<B> From<B> for RequestData<B> {
  #[inline(always)]
  fn from(data: B) -> Self {
    Self(data)
  }
}

impl<B> RequestData<B> {
  /// Creates a new `RequestData` wrapper around the given payload.
  #[inline(always)]
  pub const fn new(data: B) -> Self {
    Self(data)
  }

  /// Consumes the `RequestData` and returns the inner payload.
  #[inline(always)]
  pub fn into_inner(self) -> B {
    self.0
  }

  /// Returns a reference to the inner payload.
  #[inline(always)]
  pub const fn as_inner(&self) -> &B {
    &self.0
  }

  /// Returns a mutable reference to the inner payload.
  #[inline(always)]
  pub const fn as_inner_mut(&mut self) -> &mut B {
    &mut self.0
  }

  /// Casts a reference to the inner payload to a reference to `RequestData`.
  #[inline(always)]
  pub const fn ref_cast(data: &B) -> &Self {
    // SAFETY: `RequestData` is `#[repr(transparent)]`.
    unsafe { &*(data as *const B as *const Self) }
  }
}

/// The wire response data wrapper.
///
/// Encapsulates Hyperliquid-specific wire encodings (such as `perpDexs`'s leading `null`
/// element) without polluting the pure domain models in `hypercurl-types`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, AsRef, AsMut, Deref, DerefMut)]
#[repr(transparent)]
pub struct ResponseData<D: ?Sized>(pub(crate) D);

impl<D> From<D> for ResponseData<D> {
  #[inline(always)]
  fn from(data: D) -> Self {
    Self(data)
  }
}

impl<D> ResponseData<D> {
  /// Creates a new `ResponseData` wrapper around the given payload.
  #[inline(always)]
  pub const fn new(data: D) -> Self {
    Self(data)
  }

  /// Consumes the `ResponseData` and returns the inner data.
  #[inline(always)]
  pub fn into_inner(self) -> D {
    self.0
  }

  /// Returns a reference to the inner data.
  #[inline(always)]
  pub const fn as_inner(&self) -> &D {
    &self.0
  }

  /// Returns a mutable reference to the inner data.
  #[inline(always)]
  pub const fn as_inner_mut(&mut self) -> &mut D {
    &mut self.0
  }

  /// Casts a reference to the inner data to a reference to `ResponseData`.
  #[inline(always)]
  pub const fn ref_cast(data: &D) -> &Self {
    // SAFETY: `ResponseData` is `#[repr(transparent)]`.
    unsafe { &*(data as *const D as *const Self) }
  }
}

/// Wire-level serializer backing [`ResponseData`].
///
/// Types implementing this trait define how they are encoded as Hyperliquid HTTP
/// response payloads (for example, [`Vec<perps::Dex>`](hypercurl_types::info::perps::Dex)'s
/// leading `null` wire element) while keeping pure domain models in `hypercurl-types`
/// independent of HTTP quirks.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub trait ResponseSerialize {
  /// Serializes `self` into Hyperliquid's wire representation.
  fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
  where
    S: serde::Serializer;
}

/// Wire-level deserializer backing [`ResponseData`].
///
/// Types implementing this trait define how they are decoded from Hyperliquid HTTP
/// response payloads while keeping pure domain models in `hypercurl-types` independent
/// of HTTP quirks.
#[cfg(feature = "serde")]
#[cfg_attr(docsrs, doc(cfg(feature = "serde")))]
pub trait ResponseDeserialize<'de>: Sized {
  /// Deserializes `Self` from Hyperliquid's wire representation.
  fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
  where
    D: serde::Deserializer<'de>;
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{SeqAccess, Visitor},
    ser::SerializeSeq,
  };

  impl<T: Serialize> Serialize for Json<T> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.0.serialize(serializer)
    }
  }

  impl<'de, T: Deserialize<'de>> Deserialize<'de> for Json<T> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      T::deserialize(deserializer).map(Self)
    }
  }

  impl<B: Serialize + ?Sized> Serialize for RequestData<B> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.0.serialize(serializer)
    }
  }

  impl<'de, B: Deserialize<'de>> Deserialize<'de> for RequestData<B> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      B::deserialize(deserializer).map(Self)
    }
  }

  impl<T: ResponseSerialize + ?Sized> Serialize for ResponseData<T> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.0.serialize_response(serializer)
    }
  }

  impl<'de, T: ResponseDeserialize<'de>> Deserialize<'de> for ResponseData<T> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      T::deserialize_response(deserializer).map(ResponseData)
    }
  }

  impl<T: ResponseSerialize> ResponseSerialize for Option<T> {
    fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Some(inner) => inner.serialize_response(serializer),
        None => serializer.serialize_none(),
      }
    }
  }

  impl<'de, T: ResponseDeserialize<'de>> ResponseDeserialize<'de> for Option<T> {
    fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let opt = Option::<ResponseData<T>>::deserialize(deserializer)?;
      Ok(opt.map(ResponseData::into_inner))
    }
  }

  impl<T: ResponseSerialize> ResponseSerialize for Vec<T> {
    fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let slice: &[T] = self;
      let mut seq = serializer.serialize_seq(Some(slice.len()))?;
      for element in slice {
        seq.serialize_element(ResponseData::ref_cast(element))?;
      }
      seq.end()
    }
  }

  struct ResponseVecVisitor<T>(core::marker::PhantomData<T>);

  impl<'de, T: ResponseDeserialize<'de>> Visitor<'de> for ResponseVecVisitor<T> {
    type Value = Vec<T>;

    fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
      formatter.write_str("a sequence of response values")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
      A: SeqAccess<'de>,
    {
      // Bound the initial allocation implied by an untrusted size hint.
      let max_initial = (1024 * 1024usize)
        .checked_div(core::mem::size_of::<T>())
        .unwrap_or(0);
      let capacity = seq.size_hint().unwrap_or_default().min(max_initial);
      let mut values = Vec::with_capacity(capacity);
      while let Some(ResponseData(value)) = seq.next_element::<ResponseData<T>>()? {
        values.push(value);
      }
      Ok(values)
    }
  }

  impl<'de, T: ResponseDeserialize<'de>> ResponseDeserialize<'de> for Vec<T> {
    fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      deserializer.deserialize_seq(ResponseVecVisitor::<T>(core::marker::PhantomData))
    }
  }

  impl<T: Serialize> ResponseSerialize for Json<T> {
    #[inline]
    fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.0.serialize(serializer)
    }
  }

  impl<'de, T: Deserialize<'de>> ResponseDeserialize<'de> for Json<T> {
    #[inline]
    fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      T::deserialize(deserializer).map(Json)
    }
  }

  impl<T: Serialize> ResponseSerialize for info::LedgerUpdate<T> {
    #[inline]
    fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.serialize(serializer)
    }
  }

  impl<'de, T: Deserialize<'de>> ResponseDeserialize<'de> for info::LedgerUpdate<T> {
    #[inline]
    fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      info::LedgerUpdate::<T>::deserialize(deserializer)
    }
  }

  impl<A: Serialize> ResponseSerialize for explorer::TxDetails<A> {
    #[inline]
    fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.serialize(serializer)
    }
  }

  impl<'de, A: Deserialize<'de>> ResponseDeserialize<'de> for explorer::TxDetails<A> {
    #[inline]
    fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      explorer::TxDetails::<A>::deserialize(deserializer)
    }
  }

  impl<A: Serialize> ResponseSerialize for explorer::BlockDetails<A> {
    #[inline]
    fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.serialize(serializer)
    }
  }

  impl<'de, A: Deserialize<'de>> ResponseDeserialize<'de> for explorer::BlockDetails<A> {
    #[inline]
    fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      explorer::BlockDetails::<A>::deserialize(deserializer)
    }
  }

  impl<A: Serialize> ResponseSerialize for explorer::UserDetails<A> {
    #[inline]
    fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.serialize(serializer)
    }
  }

  impl<'de, A: Deserialize<'de>> ResponseDeserialize<'de> for explorer::UserDetails<A> {
    #[inline]
    fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      explorer::UserDetails::<A>::deserialize(deserializer)
    }
  }

  impl<A: Serialize> ResponseSerialize for explorer::ExplorerResponse<A> {
    #[inline]
    fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.serialize(serializer)
    }
  }

  impl<'de, A: Deserialize<'de>> ResponseDeserialize<'de> for explorer::ExplorerResponse<A> {
    #[inline]
    fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      explorer::ExplorerResponse::<A>::deserialize(deserializer)
    }
  }

  impl<T: Serialize> ResponseSerialize for exchange::ExchangeResponse<T> {
    #[inline]
    fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.serialize(serializer)
    }
  }

  impl<'de, T: Deserialize<'de>> ResponseDeserialize<'de> for exchange::ExchangeResponse<T> {
    #[inline]
    fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      exchange::ExchangeResponse::<T>::deserialize(deserializer)
    }
  }

  impl ResponseSerialize for Vec<perps::Dex> {
    fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut seq = serializer.serialize_seq(Some(self.len() + 1))?;
      seq.serialize_element(&Option::<perps::Dex>::None)?;
      for dex in self {
        seq.serialize_element(&Some(dex))?;
      }
      seq.end()
    }
  }

  struct PerpDexsVisitor;

  impl<'de> Visitor<'de> for PerpDexsVisitor {
    type Value = Vec<perps::Dex>;

    fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
      formatter.write_str("a sequence starting with null followed by Dex objects")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
      A: SeqAccess<'de>,
    {
      match seq.next_element::<Option<perps::Dex>>()? {
        Some(Some(_)) => {
          return Err(serde::de::Error::custom(
            "first element of perpDexs must be null",
          ));
        }
        Some(None) => {}
        None => return Err(serde::de::Error::custom("perpDexs cannot be empty")),
      }

      // Bound the initial allocation implied by an untrusted size hint.
      let max_initial = (1024 * 1024usize)
        .checked_div(size_of::<perps::Dex>())
        .unwrap_or(0);
      let capacity = seq
        .size_hint()
        .unwrap_or_default()
        .saturating_sub(1)
        .min(max_initial);
      let mut dexes = Vec::with_capacity(capacity);
      while let Some(dex) = seq.next_element()? {
        dexes.push(dex);
      }
      Ok(dexes)
    }
  }

  impl<'de> ResponseDeserialize<'de> for Vec<perps::Dex> {
    fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      deserializer.deserialize_seq(PerpDexsVisitor)
    }
  }
};

#[cfg(feature = "serde")]
macro_rules! serde_response_data {
  (@forward $($ty:ty),+$(,)?) => {
    $(
      const _: () = {
        impl<'de> ResponseDeserialize<'de> for $ty {
          #[inline]
          fn deserialize_response<D>(deserializer: D) -> Result<Self, D::Error>
          where
            D: ::serde::Deserializer<'de>,
          {
            ::serde::Deserialize::deserialize(deserializer)
          }
        }

        impl ResponseSerialize for $ty {
          #[inline]
          fn serialize_response<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
          where
            S: ::serde::Serializer,
          {
            ::serde::Serialize::serialize(self, serializer)
          }
        }
      };
    )*
  };
}

#[cfg(feature = "serde")]
serde_response_data!(@forward
  bool,
  alloy_primitives::Address,
  explorer::ExplorerError,
  info::AllMids,
  info::L2Book,
  info::Candle,
  info::BasicOpenOrder,
  info::FrontendOpenOrder,
  info::HistoricalOrder,
  info::OrderStatusResponse,
  info::UserFill,
  info::TwapSliceFill,
  info::BuilderFeeRate,
  info::UserRateLimit,
  info::UserRole,
  info::UserFees,
  info::UserAbstraction,
  info::UserStarState,
  info::SubAccount,
  info::ReferralInfo,
  info::PortfolioPeriodEntry,
  info::VaultEquity,
  info::VaultDetails,
  info::Delegation,
  info::DelegatorSummary,
  info::DelegatorReward,
  info::BorrowLendUserState,
  info::BorrowLendReserveState,
  info::BorrowLendReserveStateEntry,
  spot::PairDeployAuctionStatus,
  spot::DeployState,
  spot::ClearinghouseState,
  spot::MetaAndAssetContexts,
  spot::Meta,
  prediction::OutcomeDeployerLimits,
  prediction::SettledOutcome,
  spot::TokenDetails,
  prediction::OutcomeTemplate,
  prediction::OutcomeMeta,
  perps::MetaAndAssetContexts,
  perps::Meta,
  perps::DexStatus,
  perps::DexLimits,
  perps::Annotation,
  perps::CoinCategory,
  perps::CoinConciseAnnotation,
  perps::FundingHistory,
  perps::CoinPredictedFundings,
  perps::PerpsMarketIdentifier,
  perps::ClearinghouseState,
  perps::ActiveAssetData,
);

#[cfg(test)]
mod tests;
