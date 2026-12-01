use core::net::SocketAddr;

use derive_more::{AsMut, AsRef, Deref, DerefMut};

#[cfg(feature = "serde")]
use super::Json;
#[cfg(feature = "serde")]
use crate::info::{self, perps, prediction, spot};

/// The response data wrapper.
#[derive(Debug, Clone, PartialEq, Eq, Hash, AsRef, AsMut, Deref, DerefMut)]
#[repr(transparent)]
pub struct ResponseData<D: ?Sized>(pub(crate) D);

impl<D> From<D> for ResponseData<D> {
  #[inline(always)]
  fn from(data: D) -> Self {
    ResponseData(data)
  }
}

impl<D> ResponseData<D> {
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
    // SAFETY: `ResponseData` is `#[repr(transparent)]`
    unsafe { &*(data as *const D as *const Self) }
  }
}

/// The HTTP response
#[derive(Debug, Clone)]
pub struct Response<D> {
  resp: ::http::Response<ResponseData<D>>,
  remote_addr: Option<SocketAddr>,
}

impl<D> From<Response<D>> for ::http::Response<ResponseData<D>> {
  #[inline(always)]
  fn from(resp: Response<D>) -> Self {
    resp.resp
  }
}

impl<D> core::ops::Deref for Response<D> {
  type Target = ::http::Response<ResponseData<D>>;

  #[inline(always)]
  fn deref(&self) -> &Self::Target {
    &self.resp
  }
}

impl<D> core::ops::DerefMut for Response<D> {
  #[inline(always)]
  fn deref_mut(&mut self) -> &mut Self::Target {
    &mut self.resp
  }
}

impl<D> AsRef<::http::Response<ResponseData<D>>> for Response<D> {
  #[inline(always)]
  fn as_ref(&self) -> &::http::Response<ResponseData<D>> {
    &self.resp
  }
}

impl<D> AsMut<::http::Response<ResponseData<D>>> for Response<D> {
  #[inline(always)]
  fn as_mut(&mut self) -> &mut ::http::Response<ResponseData<D>> {
    &mut self.resp
  }
}

impl<D> AsRef<D> for Response<D> {
  #[inline(always)]
  fn as_ref(&self) -> &D {
    self.resp.body().as_inner()
  }
}

impl<D> AsMut<D> for Response<D> {
  #[inline(always)]
  fn as_mut(&mut self) -> &mut D {
    self.resp.body_mut().as_inner_mut()
  }
}

impl<D> Response<D> {
  /// Creates a new `Response` from an [`::http::Response<ResponseData<D>>`].
  #[inline(always)]
  pub const fn new(resp: ::http::Response<ResponseData<D>>) -> Self {
    Self {
      remote_addr: None,
      resp,
    }
  }

  /// Returns the remote address of the HTTP response, if available.
  #[inline(always)]
  pub const fn remote_addr(&self) -> Option<SocketAddr> {
    self.remote_addr
  }

  /// Sets the remote address on this response.
  #[must_use]
  #[inline(always)]
  pub const fn with_remote_addr(mut self, remote_addr: Option<SocketAddr>) -> Self {
    self.remote_addr = remote_addr;
    self
  }

  /// Consumes the response and returns the inner response body.
  #[inline(always)]
  pub fn into_data(self) -> ResponseData<D> {
    self.resp.into_body()
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{SeqAccess, Visitor},
    ser::SerializeSeq,
  };

  impl<T> Serialize for ResponseData<Option<T>>
  where
    ResponseData<T>: Serialize,
  {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self.as_inner() {
        Some(inner) => ResponseData::ref_cast(inner).serialize(serializer),
        None => serializer.serialize_none(),
      }
    }
  }

  impl<'de, T> Deserialize<'de> for ResponseData<Option<T>>
  where
    ResponseData<T>: Deserialize<'de>,
  {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let opt = Option::<ResponseData<T>>::deserialize(deserializer)?;
      Ok(opt.map(|inner| inner.into_inner()).into())
    }
  }

  impl<T> Serialize for ResponseData<Vec<T>>
  where
    ResponseData<T>: Serialize,
  {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let slice: &[T] = self.as_inner();
      let mut seq = serializer.serialize_seq(Some(slice.len()))?;
      for element in slice {
        seq.serialize_element(ResponseData::ref_cast(element))?;
      }
      seq.end()
    }
  }

  struct ResponseVecVisitor<T>(core::marker::PhantomData<T>);

  impl<'de, T> Visitor<'de> for ResponseVecVisitor<T>
  where
    ResponseData<T>: Deserialize<'de>,
  {
    type Value = ResponseData<Vec<T>>;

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
      Ok(ResponseData(values))
    }
  }

  impl<'de, T> Deserialize<'de> for ResponseData<Vec<T>>
  where
    ResponseData<T>: Deserialize<'de>,
  {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      deserializer.deserialize_seq(ResponseVecVisitor::<T>(core::marker::PhantomData))
    }
  }

  impl<T: Serialize> Serialize for ResponseData<Json<T>> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.0.serialize(serializer)
    }
  }

  impl<'de, T: Deserialize<'de>> Deserialize<'de> for ResponseData<Json<T>> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      Json::<T>::deserialize(deserializer).map(ResponseData)
    }
  }

  impl<T: Serialize> Serialize for ResponseData<info::LedgerUpdate<T>> {
    #[inline]
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      self.0.serialize(serializer)
    }
  }

  impl<'de, T: Deserialize<'de>> Deserialize<'de> for ResponseData<info::LedgerUpdate<T>> {
    #[inline]
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      info::LedgerUpdate::<T>::deserialize(deserializer).map(ResponseData)
    }
  }

  impl Serialize for ResponseData<Vec<perps::Dex>> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let mut seq = serializer.serialize_seq(Some(self.len() + 1))?;
      seq.serialize_element(&Option::<perps::Dex>::None)?;
      for dex in &self.0 {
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

  impl<'de> Deserialize<'de> for ResponseData<Vec<perps::Dex>> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      deserializer
        .deserialize_seq(PerpDexsVisitor)
        .map(ResponseData)
    }
  }
};

#[cfg(feature = "serde")]
macro_rules! serde_response_data {
  (@forward $($ty:ty),+$(,)?) => {
    $(
      const _: () = {
        impl<'de> ::serde::Deserialize<'de> for $crate::http::ResponseData<$ty> {
          fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
          where
            D: ::serde::Deserializer<'de>,
          {
            ::serde::Deserialize::deserialize(deserializer).map($crate::http::ResponseData)
          }
        }

        impl ::serde::Serialize for $crate::http::ResponseData<$ty> {
          fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
          where
            S: ::serde::Serializer,
          {
            ::serde::Serialize::serialize(&self.0, serializer)
          }
        }
      };
    )*
  };
}

#[cfg(feature = "serde")]
serde_response_data!(@forward
  bool,
  info::AllMids,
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
);
