use alloy_primitives::Address;
use derive_more::Display;
use jiff::Timestamp;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  Decimal, ImmutableSlice, IntoUtf8Bytes, UnknownMessage, Utf8Bytes,
  info::{
    BasicOpenOrder, FrontendOpenOrder, HistoricalOrder, LedgerUpdate, MarketIdentifier,
    NonFundingLedgerDelta, OrderId, OrderSide, OrderStatusKind, TwapId, TwapSliceFill, UserFill,
    perps::{self, PerpsMarketIdentifier},
    spot,
  },
};

/// User notification delivered on `"channel": "notification"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsNotification {
  /// The notification text.
  #[view(new(into))]
  notification: Utf8Bytes,
}

/// User order status update delivered inside `"channel": "orderUpdates"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOrder {
  /// The underlying order snapshot.
  order: BasicOpenOrder,
  /// The current lifecycle status of the order.
  status: OrderStatusKind,
  /// The UTC timestamp when this status was recorded.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  status_timestamp: Timestamp,
}

/// User fills snapshot or streaming update delivered on `"channel": "userFills"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserFills {
  /// The raw optional `isSnapshot` wire flag.
  #[view(get(rename = is_snapshot_flag))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The fills in this message.
  #[view(get(const = false))]
  fills: ImmutableSlice<UserFill>,
}

impl WsUserFills {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }
}

/// Single perpetual funding payment delivered inside `"channel": "userFundings"` and
/// [`WsUserEvent::Funding`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserFunding {
  /// The UTC funding settlement timestamp.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  time: Timestamp,
  /// The perpetual market identifier.
  coin: PerpsMarketIdentifier,
  /// The net USDC funding payment (positive for received, negative for paid).
  usdc: Decimal,
  /// The signed position size at settlement.
  szi: Decimal,
  /// The applied funding rate.
  funding_rate: Decimal,
  /// The number of aggregated hourly samples when present.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  n_samples: Option<u64>,
}

/// User funding snapshot or streaming update delivered on `"channel": "userFundings"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserFundings {
  /// The raw optional `isSnapshot` wire flag.
  #[view(get(rename = is_snapshot_flag))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The funding records in this message.
  #[view(get(const = false))]
  fundings: ImmutableSlice<WsUserFunding>,
}

impl WsUserFundings {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }
}

/// Non-funding ledger updates delivered on `"channel": "userNonFundingLedgerUpdates"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserNonFundingLedgerUpdates {
  /// The raw optional `isSnapshot` wire flag.
  #[view(get(rename = is_snapshot_flag))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The non-funding ledger update entries in this message.
  #[view(get(rename = updates, const = false))]
  non_funding_ledger_updates: ImmutableSlice<LedgerUpdate<NonFundingLedgerDelta>>,
}

impl WsUserNonFundingLedgerUpdates {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }
}

/// Liquidation summary delivered inside [`WsUserEvent::Liquidation`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsLiquidation {
  /// The liquidation ID (`lid`).
  lid: u64,
  /// The liquidator address.
  #[view(get(by = copy))]
  liquidator: Address,
  /// The liquidated user address.
  #[view(get(by = copy))]
  liquidated_user: Address,
  /// The liquidated notional position value.
  liquidated_ntl_pos: Decimal,
  /// The liquidated account value.
  liquidated_account_value: Decimal,
}

/// Exchange-initiated order cancellation delivered inside [`WsUserEvent::NonUserCancel`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsNonUserCancel {
  /// The market identifier.
  coin: MarketIdentifier,
  /// The canceled order ID.
  oid: OrderId,
}

/// Non-order user event delivered on `"channel": "user"` (from `userEvents` subscription).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[non_exhaustive]
pub enum WsUserEvent {
  /// One or more executed fills (`"fills"`).
  Fills(ImmutableSlice<UserFill>),
  /// A funding payment (`"funding"`).
  Funding(WsUserFunding),
  /// A liquidation event (`"liquidation"`).
  Liquidation(WsLiquidation),
  /// Exchange-initiated cancellations (`"nonUserCancel"`).
  NonUserCancel(ImmutableSlice<WsNonUserCancel>),
  /// A user event variant not recognized by this version of the crate.
  ///
  /// When deserialized standalone via `serde::Deserialize`, [`UnknownMessage::raw`] holds the
  /// event value written anew as JSON.
  Other(UnknownMessage),
}

#[cfg(feature = "serde")]
const _: () = {
  #[cfg(not(feature = "strict-serde"))]
  use crate::utils::serde::unknown_json::{unknown_from_buffered, unknown_from_map_entries};
  use core::fmt;
  use serde::{
    Deserializer, Serializer,
    de::{Error, IgnoredAny, MapAccess, Visitor},
    ser::SerializeMap,
  };
  #[cfg(not(feature = "strict-serde"))]
  use tidecurl_utils::serde_ext::BufferedValue;

  const KNOWN: &[&str] = &["fills", "funding", "liquidation", "nonUserCancel"];

  impl Serialize for WsUserEvent {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Fills(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("fills", v)?;
          map.end()
        }
        Self::Funding(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("funding", v)?;
          map.end()
        }
        Self::Liquidation(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("liquidation", v)?;
          map.end()
        }
        Self::NonUserCancel(v) => {
          let mut map = serializer.serialize_map(Some(1))?;
          map.serialize_entry("nonUserCancel", v)?;
          map.end()
        }
        Self::Other(unknown) => serializer.serialize_str(unknown.name()),
      }
    }
  }

  impl<'de> Deserialize<'de> for WsUserEvent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct WsUserEventVisitor;

      impl<'de> Visitor<'de> for WsUserEventVisitor {
        type Value = WsUserEvent;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("an externally tagged user event object")
        }

        fn visit_str<E: Error>(self, value: &str) -> Result<Self::Value, E> {
          if KNOWN.contains(&value) {
            return Err(Error::custom(format_args!(
              "user event `{value}` requires a payload object"
            )));
          }
          #[cfg(feature = "strict-serde")]
          return Err(Error::unknown_variant(value, KNOWN));
          #[cfg(not(feature = "strict-serde"))]
          Ok(WsUserEvent::Other(unknown_from_buffered(
            Utf8Bytes::copy_from_str(value),
            &BufferedValue::Str(value.to_owned()),
          )))
        }

        fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
          let Some(key) = map.next_key::<Utf8Bytes>()? else {
            return Err(Error::custom("empty WsUserEvent object"));
          };
          let parsed = match key.as_str() {
            "fills" => WsUserEvent::Fills(map.next_value()?),
            "funding" => WsUserEvent::Funding(map.next_value()?),
            "liquidation" => WsUserEvent::Liquidation(map.next_value()?),
            "nonUserCancel" => WsUserEvent::NonUserCancel(map.next_value()?),
            _ => {
              #[cfg(feature = "strict-serde")]
              return Err(Error::unknown_variant(key.as_str(), KNOWN));
              #[cfg(not(feature = "strict-serde"))]
              {
                let first_val: BufferedValue = map.next_value()?;
                let mut entries = vec![(BufferedValue::Str(key.as_str().to_owned()), first_val)];
                while let Some((k, v)) = map.next_entry::<Utf8Bytes, BufferedValue>()? {
                  entries.push((BufferedValue::Str(k.as_str().to_owned()), v));
                }
                return Ok(WsUserEvent::Other(unknown_from_map_entries(key, entries)));
              }
            }
          };
          if map.next_key::<IgnoredAny>()?.is_some() {
            return Err(Error::custom("expected single-entry WsUserEvent object"));
          }
          Ok(parsed)
        }
      }

      deserializer.deserialize_any(WsUserEventVisitor)
    }
  }
};

/// Single-DEX perpetual clearinghouse state delivered on `"channel": "clearinghouseState"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsClearinghouseState {
  /// The perpetual DEX name (empty string for the native DEX).
  #[view(get(const = false))]
  dex: Utf8Bytes,
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The perpetual clearinghouse state.
  clearinghouse_state: perps::ClearinghouseState,
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[dex, clearinghouseState]` tuple entry inside [`WsAllDexsClearinghouseState`].
    DexClearinghouseState {
      dex: Utf8Bytes => "perpetual DEX name (empty string for the native DEX)",
      state: perps::ClearinghouseState => "perpetual clearinghouse state for this DEX",
    }
  ),
);

/// Multi-DEX perpetual clearinghouse state delivered on `"channel": "allDexsClearinghouseState"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsAllDexsClearinghouseState {
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The `[dex, state]` entries across all perpetual DEXs.
  #[view(get(const = false))]
  clearinghouse_states: ImmutableSlice<DexClearinghouseState>,
}

/// Open orders stream delivered on `"channel": "openOrders"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsOpenOrders {
  /// The perpetual DEX name (empty string for the native DEX).
  #[view(get(const = false))]
  dex: Utf8Bytes,
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The currently open orders.
  #[view(get(const = false))]
  orders: ImmutableSlice<FrontendOpenOrder>,
}

/// Spot clearinghouse state delivered on `"channel": "spotState"`.
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsSpotState {
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The user's spot clearinghouse state.
  spot_state: spot::ClearinghouseState,
}

/// Historical order stream delivered on `"channel": "userHistoricalOrders"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserHistoricalOrders {
  /// The raw optional `isSnapshot` wire flag.
  #[view(get(rename = is_snapshot_flag))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The historical order records.
  #[view(get(const = false))]
  order_history: ImmutableSlice<HistoricalOrder>,
}

impl WsUserHistoricalOrders {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }
}

/// Active or historical TWAP order state delivered inside `twapStates` and `userTwapHistory`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapState {
  /// The market identifier.
  coin: MarketIdentifier,
  /// The owning user address.
  #[view(get(by = copy))]
  user: Address,
  /// The TWAP order side (`"B"` or `"A"`).
  side: OrderSide,
  /// The total target TWAP size.
  sz: Decimal,
  /// The cumulative executed size.
  executed_sz: Decimal,
  /// The cumulative executed notional value.
  executed_ntl: Decimal,
  /// The configured TWAP duration in minutes.
  minutes: u64,
  /// Whether the TWAP is reduce-only.
  reduce_only: bool,
  /// Whether slice timing/sizing is randomized.
  randomize: bool,
  /// The UTC creation timestamp of the TWAP order.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  timestamp: Timestamp,
}

crate::utils::array_key_value_newtype!(
  (
    /// A `[twapId, TwapState]` tuple entry inside [`WsTwapStates`].
    TwapStateEntry {
      @copy twap_id: TwapId => "TWAP order identifier",
      state: TwapState => "active TWAP order state",
    }
  ),
);

/// Active TWAP states delivered on `"channel": "twapStates"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTwapStates {
  /// The perpetual DEX name (empty string for the native DEX).
  #[view(get(const = false))]
  dex: Utf8Bytes,
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The active `[twap_id, state]` entries.
  #[view(get(const = false))]
  states: ImmutableSlice<TwapStateEntry>,
}

/// Lifecycle status tag inside [`TwapStatus`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Display, View)]
#[view(is(attrs(inline)), unwrap(attrs(inline)), try_unwrap(attrs(inline)))]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum TwapStatusKind {
  /// TWAP is waiting for its trigger price before activating (`"waitingForTrigger"`).
  WaitingForTrigger,
  /// TWAP activated (`"activated"`).
  Activated,
  /// TWAP canceled/terminated (`"terminated"`).
  Terminated,
  /// TWAP stopped (`"stopped"`).
  Stopped,
  /// TWAP completed (`"finished"`).
  Finished,
  /// TWAP failed with an error (`"error"`).
  Error,
  /// A TWAP status string not yet explicitly modeled by this crate.
  Other(Utf8Bytes),
}

impl TwapStatusKind {
  /// Returns the wire-format TWAP status string.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::WaitingForTrigger => "waitingForTrigger",
      Self::Activated => "activated",
      Self::Terminated => "terminated",
      Self::Stopped => "stopped",
      Self::Finished => "finished",
      Self::Error => "error",
      Self::Other(s) => s.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: IntoUtf8Bytes,
  {
    match src.as_ref() {
      "waitingForTrigger" => Self::WaitingForTrigger,
      "activated" => Self::Activated,
      "terminated" => Self::Terminated,
      "stopped" => Self::Stopped,
      "finished" => Self::Finished,
      "error" => Self::Error,
      _ => Self::Other(src.into_utf8_bytes()),
    }
  }
}

crate::info::open_str_enum_impls!(TwapStatusKind, "a TWAP status string");

/// Status detail attached to a [`WsTwapHistory`] record.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct TwapStatus {
  /// The TWAP status kind.
  status: TwapStatusKind,
  /// The status description string.
  #[view(get(const = false))]
  description: Utf8Bytes,
}

/// Single TWAP history transition delivered inside [`WsUserTwapHistory`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsTwapHistory {
  /// The TWAP order state snapshot.
  state: TwapState,
  /// The TWAP status transition.
  status: TwapStatus,
  /// The UTC timestamp of the history transition (encoded as Unix seconds on the wire,
  /// unlike [`TwapState::timestamp`] which uses Unix milliseconds).
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_seconds")
  )]
  time: Timestamp,
}

/// User TWAP history stream delivered on `"channel": "userTwapHistory"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserTwapHistory {
  /// The raw optional `isSnapshot` wire flag.
  #[view(get(rename = is_snapshot_flag))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The TWAP history entries.
  #[view(get(const = false))]
  history: ImmutableSlice<WsTwapHistory>,
}

impl WsUserTwapHistory {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }
}

/// User TWAP slice fills delivered on `"channel": "userTwapSliceFills"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsUserTwapSliceFills {
  /// The raw optional `isSnapshot` wire flag.
  #[view(get(rename = is_snapshot_flag))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  is_snapshot: Option<bool>,
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// The TWAP slice fill records.
  #[view(get(const = false))]
  twap_slice_fills: ImmutableSlice<TwapSliceFill>,
}

impl WsUserTwapSliceFills {
  /// Returns `true` when this message is the initial subscription snapshot.
  #[inline(always)]
  pub const fn is_snapshot(&self) -> bool {
    matches!(self.is_snapshot, Some(true))
  }
}

/// Leading vault entry inside [`WsPerpDexState`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsLeadingVault {
  /// The vault address.
  #[view(get(by = copy))]
  address: Address,
  /// The vault display name.
  #[view(get(const = false))]
  name: Utf8Bytes,
}

/// Per-DEX summary inside [`WsWebData3`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsPerpDexState {
  /// Total vault equity in USD for this DEX.
  total_vault_equity: Decimal,
  /// Perpetual markets currently at their open interest cap, if present.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  perps_at_open_interest_cap: Option<ImmutableSlice<PerpsMarketIdentifier>>,
  /// Vaults led by this user on this DEX, if present.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  leading_vaults: Option<ImmutableSlice<WsLeadingVault>>,
}

/// User account summary inside [`WsWebData3`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsWebData3UserState {
  /// The authorized API agent wallet address, if any.
  #[view(get(by = copy))]
  agent_address: Option<Address>,
  /// The UTC expiry timestamp of the agent authorization, if any.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(default, with = "crate::utils::serde::optional_timestamp_millis")
  )]
  agent_valid_until: Option<Timestamp>,
  /// The server UTC timestamp.
  #[view(get(by = copy))]
  #[cfg_attr(
    feature = "serde",
    serde(with = "crate::utils::serde::timestamp_millis")
  )]
  server_time: Timestamp,
  /// The cumulative ledger net deposits/withdrawals in USD.
  cum_ledger: Decimal,
  /// Whether `user` is a vault address.
  is_vault: bool,
  /// The user address.
  #[view(get(by = copy))]
  user: Address,
  /// Whether spot dusting opt-out is set, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  opt_out_of_spot_dusting: Option<bool>,
  /// Whether DEX abstraction is enabled, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  dex_abstraction_enabled: Option<bool>,
  /// The user abstraction mode, if reported.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  abstraction: Option<crate::info::UserAbstraction>,
}

/// Aggregate frontend user state delivered on `"channel": "webData3"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct WsWebData3 {
  /// The user account summary.
  user_state: WsWebData3UserState,
  /// Per-DEX vault and OI-cap states.
  #[view(get(const = false))]
  perp_dex_states: ImmutableSlice<WsPerpDexState>,
}
