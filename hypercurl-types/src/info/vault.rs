use alloy_primitives::Address;
use derive_more::{Display, From, IsVariant, TryUnwrap, Unwrap};
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::{Decimal, ImmutableSlice, error::ParseVaultFollowerUserError};

/// Time window label in `portfolio` and `vaultDetails.portfolio` responses.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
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
  Other(SmolStr),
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
    S: AsRef<str> + Into<SmolStr>,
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
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(PortfolioPeriod, "a portfolio period string");

/// A timestamped numeric sample (`[timestampMs, decimalString]`) in portfolio time series.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct PortfolioDataPoint {
  time: Timestamp,
  value: Decimal,
}

impl PortfolioDataPoint {
  /// Creates a new portfolio data point from a UTC timestamp and value.
  #[inline(always)]
  pub const fn new(time: Timestamp, value: Decimal) -> Self {
    Self { time, value }
  }

  /// Returns the sample's UTC timestamp.
  #[inline(always)]
  pub const fn time(&self) -> Timestamp {
    self.time
  }

  /// Returns the sample's decimal value.
  #[inline(always)]
  pub const fn value(&self) -> &Decimal {
    &self.value
  }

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
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct PortfolioHistory {
  account_value_history: ImmutableSlice<PortfolioDataPoint>,
  pnl_history: ImmutableSlice<PortfolioDataPoint>,
  vlm: Decimal,
}

impl PortfolioHistory {
  /// Returns account value samples as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn account_value_history(&self) -> &ImmutableSlice<PortfolioDataPoint> {
    &self.account_value_history
  }

  /// Returns account value samples as a slice.
  #[inline(always)]
  pub fn account_value_history_ref(&self) -> &[PortfolioDataPoint] {
    self.account_value_history.as_ref()
  }

  /// Returns PnL samples as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn pnl_history(&self) -> &ImmutableSlice<PortfolioDataPoint> {
    &self.pnl_history
  }

  /// Returns PnL samples as a slice.
  #[inline(always)]
  pub fn pnl_history_ref(&self) -> &[PortfolioDataPoint] {
    self.pnl_history.as_ref()
  }

  /// Returns cumulative trading volume over this period.
  #[inline(always)]
  pub const fn vlm(&self) -> &Decimal {
    &self.vlm
  }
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultEquity {
  vault_address: Address,
  equity: Decimal,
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

impl VaultEquity {
  /// Returns the vault's L1 address.
  #[inline(always)]
  pub const fn vault_address(&self) -> &Address {
    &self.vault_address
  }

  /// Returns the user's current equity in the vault (denominated in USDC).
  #[inline(always)]
  pub const fn equity(&self) -> &Decimal {
    &self.equity
  }

  /// Returns the lockup expiry UTC timestamp, if the deposit is currently locked.
  #[inline(always)]
  pub const fn locked_until_timestamp(&self) -> Option<Timestamp> {
    self.locked_until_timestamp
  }
}

/// Identifies a participant in [`VaultFollower::user`]: either the `"Leader"` sentinel
/// or a follower's [`Address`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
    S: AsRef<str> + Into<SmolStr>,
  {
    let s = src.as_ref();
    if s == "Leader" {
      return Ok(Self::Leader);
    }
    s.parse::<Address>()
      .map(Self::Address)
      .map_err(|_| ParseVaultFollowerUserError(src.into()))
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
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultFollower {
  user: VaultFollowerUser,
  vault_equity: Decimal,
  pnl: Decimal,
  all_time_pnl: Decimal,
  days_following: u64,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  vault_entry_time: Timestamp,
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  lockup_until: Timestamp,
}

impl VaultFollower {
  /// Returns the follower identifier (`"Leader"` or wallet [`Address`]).
  #[inline(always)]
  pub const fn user(&self) -> &VaultFollowerUser {
    &self.user
  }

  /// Returns the follower's current equity in the vault.
  #[inline(always)]
  pub const fn vault_equity(&self) -> &Decimal {
    &self.vault_equity
  }

  /// Returns the follower's current-period PnL.
  #[inline(always)]
  pub const fn pnl(&self) -> &Decimal {
    &self.pnl
  }

  /// Returns the follower's all-time PnL in this vault.
  #[inline(always)]
  pub const fn all_time_pnl(&self) -> &Decimal {
    &self.all_time_pnl
  }

  /// Returns the number of days the user has followed this vault.
  #[inline(always)]
  pub const fn days_following(&self) -> u64 {
    self.days_following
  }

  /// Returns the UTC timestamp when the follower entered the vault.
  #[inline(always)]
  pub const fn vault_entry_time(&self) -> Timestamp {
    self.vault_entry_time
  }

  /// Returns the UTC timestamp until which the follower's deposit is locked.
  #[inline(always)]
  pub const fn lockup_until(&self) -> Timestamp {
    self.lockup_until
  }
}

/// Payload for [`VaultRelationship::Parent`] listing subordinate child vault addresses.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ParentVaultRelationship {
  child_addresses: ImmutableSlice<Address>,
}

impl ParentVaultRelationship {
  /// Creates a new [`ParentVaultRelationship`] with the given child vault addresses.
  #[inline(always)]
  pub const fn new(child_addresses: ImmutableSlice<Address>) -> Self {
    Self { child_addresses }
  }

  /// Returns the subordinate child vault addresses as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn child_addresses(&self) -> &ImmutableSlice<Address> {
    &self.child_addresses
  }

  /// Returns the subordinate child vault addresses as a slice.
  #[inline(always)]
  pub fn child_addresses_ref(&self) -> &[Address] {
    self.child_addresses.as_ref()
  }
}

/// Payload for [`VaultRelationship::Child`] identifying the controlling parent vault.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct ChildVaultRelationship {
  parent_address: Address,
}

impl ChildVaultRelationship {
  /// Creates a new [`ChildVaultRelationship`] referencing `parent_address`.
  #[inline(always)]
  pub const fn new(parent_address: Address) -> Self {
    Self { parent_address }
  }

  /// Returns the controlling parent vault address.
  #[inline(always)]
  pub const fn parent_address(&self) -> &Address {
    &self.parent_address
  }
}

/// Parent/child structural hierarchy of a Hyperliquid vault inside [`VaultDetails`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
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
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct VaultDetails {
  name: SmolStr,
  vault_address: Address,
  leader: Address,
  description: SmolStr,
  portfolio: ImmutableSlice<PortfolioPeriodEntry>,
  apr: f64,
  #[cfg_attr(feature = "serde", serde(default))]
  follower_state: Option<VaultFollower>,
  leader_fraction: f64,
  leader_commission: f64,
  followers: ImmutableSlice<VaultFollower>,
  max_distributable: f64,
  max_withdrawable: f64,
  is_closed: bool,
  relationship: VaultRelationship,
  allow_deposits: bool,
  always_close_on_withdraw: bool,
}

impl VaultDetails {
  /// Returns the vault's display name.
  #[inline(always)]
  pub const fn name(&self) -> &SmolStr {
    &self.name
  }

  /// Returns the vault's display name as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    self.name.as_str()
  }

  /// Returns the vault's L1 address.
  #[inline(always)]
  pub const fn vault_address(&self) -> &Address {
    &self.vault_address
  }

  /// Returns the vault leader's address.
  #[inline(always)]
  pub const fn leader(&self) -> &Address {
    &self.leader
  }

  /// Returns the vault's description text.
  #[inline(always)]
  pub const fn description(&self) -> &SmolStr {
    &self.description
  }

  /// Returns the vault's description text as a string slice.
  #[inline(always)]
  pub fn description_ref(&self) -> &str {
    self.description.as_str()
  }

  /// Returns the vault's portfolio time series across periods as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn portfolio(&self) -> &ImmutableSlice<PortfolioPeriodEntry> {
    &self.portfolio
  }

  /// Returns the vault's portfolio time series across periods as a slice.
  #[inline(always)]
  pub fn portfolio_ref(&self) -> &[PortfolioPeriodEntry] {
    self.portfolio.as_ref()
  }

  /// Returns the vault's annualized percentage return (as reported on the wire as a JSON float).
  #[inline(always)]
  pub const fn apr(&self) -> f64 {
    self.apr
  }

  /// Returns the queried user's follower state in this vault, if `user` was supplied and follows this vault.
  #[inline(always)]
  pub const fn follower_state(&self) -> Option<&VaultFollower> {
    self.follower_state.as_ref()
  }

  /// Returns the fraction of vault equity owned by the leader.
  #[inline(always)]
  pub const fn leader_fraction(&self) -> f64 {
    self.leader_fraction
  }

  /// Returns the leader's profit-share commission rate.
  #[inline(always)]
  pub const fn leader_commission(&self) -> f64 {
    self.leader_commission
  }

  /// Returns top vault followers as an [`ImmutableSlice`].
  #[inline(always)]
  pub const fn followers(&self) -> &ImmutableSlice<VaultFollower> {
    &self.followers
  }

  /// Returns top vault followers as a slice.
  #[inline(always)]
  pub fn followers_ref(&self) -> &[VaultFollower] {
    self.followers.as_ref()
  }

  /// Returns the maximum distributable amount in USD.
  #[inline(always)]
  pub const fn max_distributable(&self) -> f64 {
    self.max_distributable
  }

  /// Returns the maximum withdrawable amount in USD.
  #[inline(always)]
  pub const fn max_withdrawable(&self) -> f64 {
    self.max_withdrawable
  }

  /// Returns `true` if the vault is closed.
  #[inline(always)]
  pub const fn is_closed(&self) -> bool {
    self.is_closed
  }

  /// Returns the vault's parent/child hierarchy relationship.
  #[inline(always)]
  pub const fn relationship(&self) -> &VaultRelationship {
    &self.relationship
  }

  /// Returns `true` if the vault currently accepts deposits.
  #[inline(always)]
  pub const fn allow_deposits(&self) -> bool {
    self.allow_deposits
  }

  /// Returns `true` if withdrawals always close proportional positions.
  #[inline(always)]
  pub const fn always_close_on_withdraw(&self) -> bool {
    self.always_close_on_withdraw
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
          let mut kind: Option<SmolStr> = None;
          let mut data: Option<AnyRelationshipData> = None;

          while let Some(key) = map.next_key::<SmolStr>()? {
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
