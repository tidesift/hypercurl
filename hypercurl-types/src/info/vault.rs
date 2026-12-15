use alloy_primitives::Address;
use derive_more::{Display, From};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, ImmutableSlice, IntoUtf8Bytes, Utf8Bytes, error::ParseVaultFollowerUserError,
};

/// Time window label in `portfolio` and `vaultDetails.portfolio` responses.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum PortfolioPeriod {
  /// Rolling 24-hour combined portfolio (`"day"`).
  Day,
  /// Rolling 7-day combined portfolio (`"week"`).
  Week,
  /// Rolling 30-day combined portfolio (`"month"`).
  Month,
  /// All-time combined portfolio (`"allTime"`).
  AllTime,
  /// Rolling 24-hour perpetuals-only portfolio (`"perpDay"`).
  PerpDay,
  /// Rolling 7-day perpetuals-only portfolio (`"perpWeek"`).
  PerpWeek,
  /// Rolling 30-day perpetuals-only portfolio (`"perpMonth"`).
  PerpMonth,
  /// All-time perpetuals-only portfolio (`"perpAllTime"`).
  PerpAllTime,
  /// A portfolio period not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl PortfolioPeriod {
  /// Returns the wire-format portfolio period string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::Day => "day",
      Self::Week => "week",
      Self::Month => "month",
      Self::AllTime => "allTime",
      Self::PerpDay => "perpDay",
      Self::PerpWeek => "perpWeek",
      Self::PerpMonth => "perpMonth",
      Self::PerpAllTime => "perpAllTime",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "day" => Self::Day,
      "week" => Self::Week,
      "month" => Self::Month,
      "allTime" => Self::AllTime,
      "perpDay" => Self::PerpDay,
      "perpWeek" => Self::PerpWeek,
      "perpMonth" => Self::PerpMonth,
      "perpAllTime" => Self::PerpAllTime,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

open_str_enum_impls!(PortfolioPeriod, "a portfolio period string");

/// A timestamped numeric sample (`[timestampMs, decimalString]`) in portfolio time series.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
pub struct PortfolioDataPoint {
  /// The sample's UTC timestamp.
  #[view(get(by = copy))]
  time: Timestamp,
  /// The sample's decimal value.
  value: Decimal,
}

impl PortfolioDataPoint {
  /// Consumes the data point and returns `(time, value)`.
  #[inline(always)]
  pub const fn into_parts(self) -> (Timestamp, Decimal) {
    (self.time, self.value)
  }
}

impl From<(Timestamp, Decimal)> for PortfolioDataPoint {
  #[inline(always)]
  fn from((time, value): (Timestamp, Decimal)) -> Self {
    Self::new(time, value)
  }
}

impl From<PortfolioDataPoint> for (Timestamp, Decimal) {
  #[inline(always)]
  fn from(point: PortfolioDataPoint) -> Self {
    point.into_parts()
  }
}

/// Account value history, PnL history, and volume for a single [`PortfolioPeriod`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PortfolioHistory {
  /// The account value samples.
  #[view(get(by = ref), get(name = account_value_history_ref, attrs(inline)))]
  account_value_history: ImmutableSlice<PortfolioDataPoint>,
  /// The PnL samples.
  #[view(get(by = ref), get(name = pnl_history_ref, attrs(inline)))]
  pnl_history: ImmutableSlice<PortfolioDataPoint>,
  /// The cumulative trading volume over this period.
  vlm: Decimal,
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[period, history]` entry returned by the `portfolio` info endpoint and inside [`VaultDetails`].
    PortfolioPeriodEntry {
      period: PortfolioPeriod => "portfolio period",
      history: PortfolioHistory => "portfolio history for the period",
    }
  ),
);

/// User deposit equity in a single vault returned by `userVaultEquities`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultEquity {
  /// The vault's L1 address.
  #[view(get(by = ref))]
  vault_address: Address,
  /// The user's current equity in the vault (denominated in USDC).
  equity: Decimal,
  /// The lockup expiry UTC timestamp, if the deposit is currently locked.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(
      default,
      skip_serializing_if = "Option::is_none",
      with = "crate::utils::serde::optional_timestamp_millis"
    )
  )]
  locked_until_timestamp: Option<Timestamp>,
}

/// Identifies a participant in [`VaultFollower::user`]: either the `"Leader"` sentinel
/// or a follower's [`Address`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
pub enum VaultFollowerUser {
  /// The vault leader entry (`"Leader"`).
  Leader,
  /// A follower wallet address (`"0x..."`).
  Address(Address),
}

impl VaultFollowerUser {
  /// Returns the follower wallet address, or `None` if this entry is [`VaultFollowerUser::Leader`].
  #[inline(always)]
  pub const fn address(&self) -> Option<&Address> {
    match self {
      Self::Leader => None,
      Self::Address(addr) => Some(addr),
    }
  }

  fn from_str_inner<S>(src: S) -> Result<Self, ParseVaultFollowerUserError>
  where
    S: IntoUtf8Bytes,
  {
    let s = src.as_ref();
    if s == "Leader" {
      return Ok(Self::Leader);
    }
    s.parse::<Address>()
      .map(Self::Address)
      .map_err(|_| ParseVaultFollowerUserError(src.into_utf8_bytes()))
  }
}

impl core::fmt::Display for VaultFollowerUser {
  fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
    match self {
      Self::Leader => f.write_str("Leader"),
      Self::Address(addr) => write!(f, "{addr:#x}"),
    }
  }
}

try_from_str_impls!(VaultFollowerUser, ParseVaultFollowerUserError);

/// Follower position summary inside [`VaultDetails::followers`] and [`VaultDetails::follower_state`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultFollower {
  /// The follower identifier (`"Leader"` or wallet [`Address`]).
  user: VaultFollowerUser,
  /// The follower's current equity in the vault.
  vault_equity: Decimal,
  /// The follower's current-period PnL.
  pnl: Decimal,
  /// The follower's all-time PnL in this vault.
  all_time_pnl: Decimal,
  /// The number of days the user has followed this vault.
  days_following: u64,
  /// The UTC timestamp when the follower entered the vault.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  vault_entry_time: Timestamp,
  /// The UTC timestamp until which the follower's deposit is locked.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  lockup_until: Timestamp,
}

/// Payload for [`VaultRelationship::Parent`] listing subordinate child vault addresses.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ParentVaultRelationship {
  /// The subordinate child vault addresses.
  #[view(get(by = ref), get(name = child_addresses_ref, attrs(inline)))]
  child_addresses: ImmutableSlice<Address>,
}

/// Payload for [`VaultRelationship::Child`] identifying the controlling parent vault.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(new(const, attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ChildVaultRelationship {
  /// The controlling parent vault address.
  #[view(get(by = ref))]
  parent_address: Address,
}

/// Parent/child structural hierarchy of a Hyperliquid vault inside [`VaultDetails`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum VaultRelationship {
  /// Standard standalone vault (`{"type": "normal"}`).
  Normal,
  /// Master vault coordinating one or more child strategy vaults
  /// (`{"type": "parent", "data": {"childAddresses": [...]}}`).
  Parent(ParentVaultRelationship),
  /// Child strategy vault managed under a parent vault
  /// (`{"type": "child", "data": {"parentAddress": "0x..."}}`).
  Child(ChildVaultRelationship),
}

/// Detailed metadata, performance history, and followers returned by `vaultDetails`.
#[derive(Debug, Clone, PartialEq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultDetails {
  /// The vault's display name.
  #[view(get(by = ref), get(name = name_ref, attrs(inline)))]
  name: Utf8Bytes,
  /// The vault's L1 address.
  #[view(get(by = ref))]
  vault_address: Address,
  /// The vault leader's address.
  #[view(get(by = ref))]
  leader: Address,
  /// The vault's description text.
  #[view(get(by = ref), get(name = description_ref, attrs(inline)))]
  description: Utf8Bytes,
  /// The vault's portfolio time series across periods.
  #[view(get(by = ref), get(name = portfolio_ref, attrs(inline)))]
  portfolio: ImmutableSlice<PortfolioPeriodEntry>,
  /// The vault's annualized percentage return (as reported on the wire as a JSON float).
  apr: f64,
  /// The queried user's follower state in this vault, if `user` was supplied and follows this vault.
  #[cfg_attr(feature = "serde", serde(default))]
  follower_state: Option<VaultFollower>,
  /// The fraction of vault equity owned by the leader.
  leader_fraction: f64,
  /// The leader's profit-share commission rate.
  leader_commission: f64,
  /// The top vault followers.
  #[view(get(by = ref), get(name = followers_ref, attrs(inline)))]
  followers: ImmutableSlice<VaultFollower>,
  /// The maximum distributable amount in USD.
  max_distributable: f64,
  /// The maximum withdrawable amount in USD.
  max_withdrawable: f64,
  /// `true` if the vault is closed.
  is_closed: bool,
  /// The vault's parent/child hierarchy relationship.
  relationship: VaultRelationship,
  /// `true` if the vault currently accepts deposits.
  allow_deposits: bool,
  /// `true` if withdrawals always close proportional positions.
  always_close_on_withdraw: bool,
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

  impl Serialize for VaultFollowerUser {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Leader => serializer.serialize_str("Leader"),
        Self::Address(addr) => addr.serialize(serializer),
      }
    }
  }

  impl<'de> Deserialize<'de> for VaultFollowerUser {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct VaultFollowerUserVisitor;

      impl Visitor<'_> for VaultFollowerUserVisitor {
        type Value = VaultFollowerUser;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("`\"Leader\"` or a 42-character hex Ethereum address")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: Error,
        {
          VaultFollowerUser::from_str_inner(value).map_err(Error::custom)
        }

        fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
        where
          E: Error,
        {
          VaultFollowerUser::from_str_inner(value).map_err(Error::custom)
        }
      }

      deserializer.deserialize_str(VaultFollowerUserVisitor)
    }
  }

  impl Serialize for PortfolioDataPoint {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      (self.time.as_millisecond(), &self.value).serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for PortfolioDataPoint {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let (millis, value) = <(i64, Decimal)>::deserialize(deserializer)?;
      let time = Timestamp::from_millisecond(millis).map_err(Error::custom)?;
      Ok(Self { time, value })
    }
  }

  #[derive(Deserialize)]
  #[serde(rename_all = "camelCase")]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  struct AnyRelationshipData {
    #[serde(default)]
    child_addresses: Option<ImmutableSlice<Address>>,
    #[serde(default)]
    parent_address: Option<Address>,
  }

  impl Serialize for VaultRelationship {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Normal => {
          let mut state = serializer.serialize_struct("VaultRelationship", 1)?;
          state.serialize_field("type", "normal")?;
          state.end()
        }
        Self::Parent(parent) => {
          let mut state = serializer.serialize_struct("VaultRelationship", 2)?;
          state.serialize_field("type", "parent")?;
          state.serialize_field("data", parent)?;
          state.end()
        }
        Self::Child(child) => {
          let mut state = serializer.serialize_struct("VaultRelationship", 2)?;
          state.serialize_field("type", "child")?;
          state.serialize_field("data", child)?;
          state.end()
        }
      }
    }
  }

  impl<'de> Deserialize<'de> for VaultRelationship {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct VaultRelationshipVisitor;

      impl<'de> Visitor<'de> for VaultRelationshipVisitor {
        type Value = VaultRelationship;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a vault relationship object")
        }

        fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          let mut kind: Option<Utf8Bytes> = None;
          let mut data: Option<AnyRelationshipData> = None;

          while let Some(key) = map.next_key::<Utf8Bytes>()? {
            match key.as_str() {
              "type" => {
                if kind.is_some() {
                  return Err(Error::duplicate_field("type"));
                }
                kind = Some(map.next_value()?);
              }
              "data" => {
                if data.is_some() {
                  return Err(Error::duplicate_field("data"));
                }
                data = Some(map.next_value()?);
              }
              #[cfg(feature = "strict-serde")]
              unknown => return Err(Error::unknown_field(unknown, &["type", "data"])),
              #[cfg(not(feature = "strict-serde"))]
              _ => {
                let _ = map.next_value::<IgnoredAny>()?;
              }
            }
          }

          match kind.as_deref() {
            Some("normal") => {
              if data.is_some() {
                return Err(Error::custom(
                  "unexpected `data` field for `normal` vault relationship",
                ));
              }
              Ok(VaultRelationship::Normal)
            }
            Some("parent") => {
              let data = data.ok_or_else(|| Error::missing_field("data"))?;
              if data.parent_address.is_some() {
                return Err(Error::custom(
                  "unexpected `parentAddress` field for `parent` vault relationship",
                ));
              }
              let child_addresses = data
                .child_addresses
                .ok_or_else(|| Error::missing_field("childAddresses"))?;
              Ok(VaultRelationship::Parent(ParentVaultRelationship {
                child_addresses,
              }))
            }
            Some("child") => {
              let data = data.ok_or_else(|| Error::missing_field("data"))?;
              if data.child_addresses.is_some() {
                return Err(Error::custom(
                  "unexpected `childAddresses` field for `child` vault relationship",
                ));
              }
              let parent_address = data
                .parent_address
                .ok_or_else(|| Error::missing_field("parentAddress"))?;
              Ok(VaultRelationship::Child(ChildVaultRelationship {
                parent_address,
              }))
            }
            Some(other) => Err(Error::unknown_variant(
              other,
              &["normal", "parent", "child"],
            )),
            None => Err(Error::missing_field("type")),
          }
        }
      }

      deserializer.deserialize_map(VaultRelationshipVisitor)
    }
  }
};
