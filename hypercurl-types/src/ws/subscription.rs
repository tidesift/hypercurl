use alloy_primitives::Address;
use derive_more::{Display, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;

use crate::info::{CandleInterval, MarketIdentifier, perps::PerpsMarketIdentifier};

/// Subscription control method echoed inside [`SubscriptionResponse`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[display("{}", self.as_str())]
pub enum SubscriptionMethod {
  /// Subscribe to a channel (`"subscribe"`).
  Subscribe,
  /// Unsubscribe from a channel (`"unsubscribe"`).
  Unsubscribe,
}

impl SubscriptionMethod {
  /// Returns the wire-format method string (`"subscribe"` or `"unsubscribe"`).
  #[inline(always)]
  pub const fn as_str(&self) -> &'static str {
    match self {
      Self::Subscribe => "subscribe",
      Self::Unsubscribe => "unsubscribe",
    }
  }
}

/// Parameters for user-scoped perpetual DEX subscriptions (`twapStates`, `clearinghouseState`,
/// and `openOrders`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserDexSubscription {
  user: Address,
  dex: Option<SmolStr>,
}

impl UserDexSubscription {
  /// Creates a subscription scoped to `user` on the native perpetual DEX.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self { user, dex: None }
  }

  /// Creates a subscription scoped to `user` and an explicit HIP-3 perpetual DEX name.
  #[inline]
  pub fn with_dex(user: Address, dex: impl Into<SmolStr>) -> Self {
    Self {
      user,
      dex: Some(dex.into()),
    }
  }

  /// Creates a subscription from explicit `(user, dex)` parts.
  #[inline(always)]
  pub const fn from_parts(user: Address, dex: Option<SmolStr>) -> Self {
    Self { user, dex }
  }

  /// Returns the target user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the optional perpetual DEX name (`None` for the native DEX).
  #[inline(always)]
  pub fn dex(&self) -> Option<&str> {
    self.dex.as_deref()
  }
}

/// Parameters for [`Subscription::Candle`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CandleSubscription {
  coin: MarketIdentifier,
  interval: CandleInterval,
}

impl CandleSubscription {
  /// Creates a candlestick subscription for `coin` and `interval`.
  #[inline]
  pub fn new(coin: impl Into<MarketIdentifier>, interval: CandleInterval) -> Self {
    Self {
      coin: coin.into(),
      interval,
    }
  }

  /// Returns the target market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the candle interval.
  #[inline(always)]
  pub const fn interval(&self) -> CandleInterval {
    self.interval
  }
}

/// Parameters for [`Subscription::L2Book`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct L2BookSubscription {
  coin: MarketIdentifier,
  n_sig_figs: Option<u32>,
  mantissa: Option<u64>,
  fast: Option<bool>,
}

impl L2BookSubscription {
  /// Creates an L2 order book snapshot subscription for `coin` with default aggregation.
  #[inline]
  pub fn new(coin: impl Into<MarketIdentifier>) -> Self {
    Self {
      coin: coin.into(),
      n_sig_figs: None,
      mantissa: None,
      fast: None,
    }
  }

  /// Configures significant figures price aggregation (`2..=5`).
  #[must_use]
  #[inline(always)]
  pub const fn with_n_sig_figs(mut self, n_sig_figs: u32) -> Self {
    self.n_sig_figs = Some(n_sig_figs);
    self
  }

  /// Configures mantissa aggregation (`2` or `5`, valid when `n_sig_figs == Some(5)`).
  #[must_use]
  #[inline(always)]
  pub const fn with_mantissa(mut self, mantissa: u64) -> Self {
    self.mantissa = Some(mantissa);
    self
  }

  /// Configures the fast-mode flag.
  #[must_use]
  #[inline(always)]
  pub const fn with_fast(mut self, fast: bool) -> Self {
    self.fast = Some(fast);
    self
  }

  /// Returns the target market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the optional significant figures aggregation (`2..=5`).
  #[inline(always)]
  pub const fn n_sig_figs(&self) -> Option<u32> {
    self.n_sig_figs
  }

  /// Returns the optional mantissa aggregation (`2` or `5`).
  #[inline(always)]
  pub const fn mantissa(&self) -> Option<u64> {
    self.mantissa
  }

  /// Returns the optional fast-mode flag.
  #[inline(always)]
  pub const fn fast(&self) -> Option<bool> {
    self.fast
  }
}

/// Parameters for [`Subscription::UserFills`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct UserFillsSubscription {
  user: Address,
  aggregate_by_time: Option<bool>,
}

impl UserFillsSubscription {
  /// Creates a user fills subscription without time aggregation.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self {
      user,
      aggregate_by_time: None,
    }
  }

  /// Configures whether partial fills crossing in the same block are aggregated.
  #[must_use]
  #[inline(always)]
  pub const fn with_aggregate_by_time(mut self, aggregate_by_time: bool) -> Self {
    self.aggregate_by_time = Some(aggregate_by_time);
    self
  }

  /// Returns the target user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the optional time-aggregation flag.
  #[inline(always)]
  pub const fn aggregate_by_time(&self) -> Option<bool> {
    self.aggregate_by_time
  }
}

/// Parameters for [`Subscription::ActiveAssetData`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ActiveAssetDataSubscription {
  user: Address,
  coin: PerpsMarketIdentifier,
}

impl ActiveAssetDataSubscription {
  /// Creates an `activeAssetData` subscription for `user` and perpetual market `coin`.
  #[inline]
  pub fn new(user: Address, coin: impl Into<PerpsMarketIdentifier>) -> Self {
    Self {
      user,
      coin: coin.into(),
    }
  }

  /// Returns the target user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the target perpetual market identifier.
  #[inline(always)]
  pub const fn coin(&self) -> &PerpsMarketIdentifier {
    &self.coin
  }
}

/// Parameters for [`Subscription::SpotState`].
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct SpotStateSubscription {
  user: Address,
  ignore_portfolio_margin: Option<bool>,
}

impl SpotStateSubscription {
  /// Creates a `spotState` subscription for `user`.
  #[inline(always)]
  pub const fn new(user: Address) -> Self {
    Self {
      user,
      ignore_portfolio_margin: None,
    }
  }

  /// Configures the portfolio-margin exclusion flag (`ignorePortfolioMargin`).
  #[must_use]
  #[inline(always)]
  pub const fn with_ignore_portfolio_margin(mut self, ignore_portfolio_margin: bool) -> Self {
    self.ignore_portfolio_margin = Some(ignore_portfolio_margin);
    self
  }

  /// Returns the target user address.
  #[inline(always)]
  pub const fn user(&self) -> &Address {
    &self.user
  }

  /// Returns the optional portfolio-margin exclusion flag.
  #[inline(always)]
  pub const fn ignore_portfolio_margin(&self) -> Option<bool> {
    self.ignore_portfolio_margin
  }
}

/// Parameters for [`Subscription::L2`] (incremental snapshot + diff order book feed).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct L2Subscription {
  coin: MarketIdentifier,
  n_sig_figs: Option<u32>,
  mantissa: Option<u64>,
}

impl L2Subscription {
  /// Creates an incremental `l2` order book subscription for `coin` with default aggregation.
  #[inline]
  pub fn new(coin: impl Into<MarketIdentifier>) -> Self {
    Self {
      coin: coin.into(),
      n_sig_figs: None,
      mantissa: None,
    }
  }

  /// Configures significant figures aggregation (wire field `"s"`).
  #[must_use]
  #[inline(always)]
  pub const fn with_n_sig_figs(mut self, n_sig_figs: u32) -> Self {
    self.n_sig_figs = Some(n_sig_figs);
    self
  }

  /// Configures mantissa aggregation (wire field `"m"`).
  #[must_use]
  #[inline(always)]
  pub const fn with_mantissa(mut self, mantissa: u64) -> Self {
    self.mantissa = Some(mantissa);
    self
  }

  /// Returns the target market identifier (wire field `"c"`).
  #[inline(always)]
  pub const fn coin(&self) -> &MarketIdentifier {
    &self.coin
  }

  /// Returns the optional significant figures aggregation (wire field `"s"`).
  #[inline(always)]
  pub const fn n_sig_figs(&self) -> Option<u32> {
    self.n_sig_figs
  }

  /// Returns the optional mantissa aggregation (wire field `"m"`).
  #[inline(always)]
  pub const fn mantissa(&self) -> Option<u64> {
    self.mantissa
  }
}

/// Hyperliquid WebSocket subscription descriptor sent in `subscribe` / `unsubscribe` requests
/// and echoed back inside `subscriptionResponse`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
#[non_exhaustive]
pub enum Subscription {
  /// User notification messages (`"notification"`).
  Notification(Address),
  /// Aggregate frontend state for a user (`"webData3"`).
  WebData3(Address),
  /// Active TWAP order states for a user on a perpetual DEX (`"twapStates"`).
  TwapStates(UserDexSubscription),
  /// Perpetual clearinghouse state for a user on a single DEX (`"clearinghouseState"`).
  ClearinghouseState(UserDexSubscription),
  /// Open orders for a user on a single DEX (`"openOrders"`).
  OpenOrders(UserDexSubscription),
  /// Real-time candlestick updates (`"candle"`).
  Candle(CandleSubscription),
  /// Snapshot-based L2 order book stream (`"l2Book"`).
  L2Book(L2BookSubscription),
  /// Real-time public trade stream (`"trades"`).
  Trades(MarketIdentifier),
  /// User order lifecycle updates (`"orderUpdates"`).
  OrderUpdates(Address),
  /// Non-order user events (`"userEvents"`; delivered on `"channel": "user"`).
  UserEvents(Address),
  /// User trade fills snapshot followed by streaming fills (`"userFills"`).
  UserFills(UserFillsSubscription),
  /// User funding payments snapshot followed by hourly funding updates (`"userFundings"`).
  UserFundings(Address),
  /// User non-funding ledger updates (`"userNonFundingLedgerUpdates"`).
  UserNonFundingLedgerUpdates(Address),
  /// Real-time asset context for a single perpetual or spot market (`"activeAssetCtx"`).
  ///
  /// Delivers on `"channel": "activeAssetCtx"` for perpetuals and
  /// `"channel": "activeSpotAssetCtx"` for spot markets.
  ActiveAssetCtx(MarketIdentifier),
  /// User-specific active trading parameters for a perpetual market (`"activeAssetData"`).
  ActiveAssetData(ActiveAssetDataSubscription),
  /// User TWAP slice fills snapshot followed by streaming slice fills (`"userTwapSliceFills"`).
  UserTwapSliceFills(Address),
  /// User TWAP lifecycle history (`"userTwapHistory"`).
  UserTwapHistory(Address),
  /// Real-time best bid/offer updates (`"bbo"`).
  Bbo(MarketIdentifier),
  /// Spot clearinghouse state for a user (`"spotState"`).
  SpotState(SpotStateSubscription),
  /// Clearinghouse states across all perpetual DEXs for a user (`"allDexsClearinghouseState"`).
  AllDexsClearinghouseState(Address),
  /// HIP-4 prediction market outcome & question metadata updates (`"outcomeMetaUpdates"`).
  OutcomeMetaUpdates,
  /// Compressed incremental mark/mid price stream across all coins (`"fastAssetCtxs"`).
  FastAssetCtxs,
  /// Incremental L2 order book stream (`"l2"`): initial snapshot followed by diffs.
  L2(L2Subscription),
  /// Compressed incremental perpetual asset contexts across all DEXs (`"pac"`).
  Pac,
  /// Compressed incremental spot asset contexts (`"sac"`).
  Sac,
  /// Mid prices for all markets on a DEX (`"allMids"`; deprecated in favor of `fastAssetCtxs`).
  AllMids(Option<SmolStr>),
  /// Asset contexts across all perpetual DEXs (`"allDexsAssetCtxs"`; deprecated in favor of `pac`).
  AllDexsAssetCtxs,
  /// Historical order stream for a user (`"userHistoricalOrders"`).
  UserHistoricalOrders(Address),
}

impl Subscription {
  /// Returns the wire subscription type tag (`"type"` field).
  #[inline(always)]
  pub const fn subscription_type(&self) -> &'static str {
    match self {
      Self::Notification(_) => "notification",
      Self::WebData3(_) => "webData3",
      Self::TwapStates(_) => "twapStates",
      Self::ClearinghouseState(_) => "clearinghouseState",
      Self::OpenOrders(_) => "openOrders",
      Self::Candle(_) => "candle",
      Self::L2Book(_) => "l2Book",
      Self::Trades(_) => "trades",
      Self::OrderUpdates(_) => "orderUpdates",
      Self::UserEvents(_) => "userEvents",
      Self::UserFills(_) => "userFills",
      Self::UserFundings(_) => "userFundings",
      Self::UserNonFundingLedgerUpdates(_) => "userNonFundingLedgerUpdates",
      Self::ActiveAssetCtx(_) => "activeAssetCtx",
      Self::ActiveAssetData(_) => "activeAssetData",
      Self::UserTwapSliceFills(_) => "userTwapSliceFills",
      Self::UserTwapHistory(_) => "userTwapHistory",
      Self::Bbo(_) => "bbo",
      Self::SpotState(_) => "spotState",
      Self::AllDexsClearinghouseState(_) => "allDexsClearinghouseState",
      Self::OutcomeMetaUpdates => "outcomeMetaUpdates",
      Self::FastAssetCtxs => "fastAssetCtxs",
      Self::L2(_) => "l2",
      Self::Pac => "pac",
      Self::Sac => "sac",
      Self::AllMids(_) => "allMids",
      Self::AllDexsAssetCtxs => "allDexsAssetCtxs",
      Self::UserHistoricalOrders(_) => "userHistoricalOrders",
    }
  }

  /// Returns the primary incoming WebSocket `"channel"` name for this subscription.
  ///
  /// Note that [`Subscription::ActiveAssetCtx`] delivers on `"activeSpotAssetCtx"` when `coin`
  /// is a spot market and `"activeAssetCtx"` for perpetual markets; [`Subscription::UserEvents`]
  /// delivers on `"user"`.
  #[inline(always)]
  pub const fn expected_channel(&self) -> &'static str {
    match self {
      Self::UserEvents(_) => "user",
      Self::ActiveAssetCtx(coin) => match coin {
        MarketIdentifier::Spot(_) => "activeSpotAssetCtx",
        MarketIdentifier::Perps(_) | MarketIdentifier::Outcome(_) => "activeAssetCtx",
      },
      _ => self.subscription_type(),
    }
  }

  /// Returns the user [`Address`] scoped by this subscription, or `None` for public feeds.
  ///
  /// Useful for tracking Hyperliquid's per-IP limit of 10 unique users across WebSocket
  /// subscriptions.
  #[inline(always)]
  pub const fn user(&self) -> Option<&Address> {
    match self {
      Self::Notification(user)
      | Self::WebData3(user)
      | Self::OrderUpdates(user)
      | Self::UserEvents(user)
      | Self::UserFundings(user)
      | Self::UserNonFundingLedgerUpdates(user)
      | Self::UserTwapSliceFills(user)
      | Self::UserTwapHistory(user)
      | Self::AllDexsClearinghouseState(user)
      | Self::UserHistoricalOrders(user) => Some(user),
      Self::TwapStates(sub) | Self::ClearinghouseState(sub) | Self::OpenOrders(sub) => {
        Some(sub.user())
      }
      Self::UserFills(sub) => Some(sub.user()),
      Self::ActiveAssetData(sub) => Some(sub.user()),
      Self::SpotState(sub) => Some(sub.user()),
      Self::Candle(_)
      | Self::L2Book(_)
      | Self::Trades(_)
      | Self::ActiveAssetCtx(_)
      | Self::Bbo(_)
      | Self::OutcomeMetaUpdates
      | Self::FastAssetCtxs
      | Self::L2(_)
      | Self::Pac
      | Self::Sac
      | Self::AllMids(_)
      | Self::AllDexsAssetCtxs => None,
    }
  }

  /// Returns a canonicalized copy with server-echoed default fields normalized
  /// (`dex: Some("") -> None`, `fast: Some(false) -> None`,
  /// `aggregate_by_time: Some(false) -> None`, `ignore_portfolio_margin: Some(false) -> None`).
  ///
  /// Use this key when deduplicating subscriptions or correlating a server
  /// `subscriptionResponse` against a pending client subscription.
  #[must_use]
  pub fn canonicalize(&self) -> Self {
    let normalize_dex = |dex: &Option<SmolStr>| {
      dex
        .as_ref()
        .and_then(|d| (!d.is_empty()).then(|| d.clone()))
    };
    let normalize_false = |flag: Option<bool>| flag.filter(|&v| v);

    match self {
      Self::TwapStates(sub) => Self::TwapStates(UserDexSubscription {
        user: sub.user,
        dex: normalize_dex(&sub.dex),
      }),
      Self::ClearinghouseState(sub) => Self::ClearinghouseState(UserDexSubscription {
        user: sub.user,
        dex: normalize_dex(&sub.dex),
      }),
      Self::OpenOrders(sub) => Self::OpenOrders(UserDexSubscription {
        user: sub.user,
        dex: normalize_dex(&sub.dex),
      }),
      Self::L2Book(sub) => Self::L2Book(L2BookSubscription {
        coin: sub.coin.clone(),
        n_sig_figs: sub.n_sig_figs,
        mantissa: sub.mantissa,
        fast: normalize_false(sub.fast),
      }),
      Self::UserFills(sub) => Self::UserFills(UserFillsSubscription {
        user: sub.user,
        aggregate_by_time: normalize_false(sub.aggregate_by_time),
      }),
      Self::SpotState(sub) => Self::SpotState(SpotStateSubscription {
        user: sub.user,
        ignore_portfolio_margin: normalize_false(sub.ignore_portfolio_margin),
      }),
      Self::AllMids(dex) => Self::AllMids(normalize_dex(dex)),
      other => other.clone(),
    }
  }

  /// Convenience constructor for [`Subscription::AllMids`] on the default DEX.
  #[inline(always)]
  pub const fn all_mids() -> Self {
    Self::AllMids(None)
  }

  /// Convenience constructor for [`Subscription::Bbo`].
  #[inline(always)]
  pub fn bbo(coin: impl Into<MarketIdentifier>) -> Self {
    Self::Bbo(coin.into())
  }

  /// Convenience constructor for [`Subscription::L2Book`] with default aggregation.
  #[inline(always)]
  pub fn l2_book(coin: impl Into<MarketIdentifier>) -> Self {
    Self::L2Book(L2BookSubscription::new(coin))
  }

  /// Convenience constructor for [`Subscription::L2`] (incremental diff feed) with default aggregation.
  #[inline(always)]
  pub fn l2(coin: impl Into<MarketIdentifier>) -> Self {
    Self::L2(L2Subscription::new(coin))
  }

  /// Convenience constructor for [`Subscription::Trades`].
  #[inline(always)]
  pub fn trades(coin: impl Into<MarketIdentifier>) -> Self {
    Self::Trades(coin.into())
  }

  /// Convenience constructor for [`Subscription::Candle`].
  #[inline(always)]
  pub fn candle(coin: impl Into<MarketIdentifier>, interval: CandleInterval) -> Self {
    Self::Candle(CandleSubscription::new(coin, interval))
  }

  /// Convenience constructor for [`Subscription::ActiveAssetCtx`].
  #[inline(always)]
  pub fn active_asset_ctx(coin: impl Into<MarketIdentifier>) -> Self {
    Self::ActiveAssetCtx(coin.into())
  }

  /// Convenience constructor for [`Subscription::ActiveAssetData`].
  #[inline(always)]
  pub fn active_asset_data(user: Address, coin: impl Into<PerpsMarketIdentifier>) -> Self {
    Self::ActiveAssetData(ActiveAssetDataSubscription::new(user, coin))
  }

  /// Convenience constructor for [`Subscription::UserFills`] without time aggregation.
  #[inline(always)]
  pub const fn user_fills(user: Address) -> Self {
    Self::UserFills(UserFillsSubscription::new(user))
  }

  /// Convenience constructor for [`Subscription::ClearinghouseState`] on the native DEX.
  #[inline(always)]
  pub const fn clearinghouse_state(user: Address) -> Self {
    Self::ClearinghouseState(UserDexSubscription::new(user))
  }

  /// Convenience constructor for [`Subscription::OpenOrders`] on the native DEX.
  #[inline(always)]
  pub const fn open_orders(user: Address) -> Self {
    Self::OpenOrders(UserDexSubscription::new(user))
  }

  /// Convenience constructor for [`Subscription::SpotState`].
  #[inline(always)]
  pub const fn spot_state(user: Address) -> Self {
    Self::SpotState(SpotStateSubscription::new(user))
  }

  /// Convenience constructor for [`Subscription::TwapStates`] on the native DEX.
  #[inline(always)]
  pub const fn twap_states(user: Address) -> Self {
    Self::TwapStates(UserDexSubscription::new(user))
  }
}

#[cfg(feature = "serde")]
mod serde_impls {
  use serde::{Deserialize, Deserializer, Serialize, Serializer};

  use super::*;

  #[derive(Serialize)]
  #[serde(tag = "type", rename_all = "camelCase")]
  enum SubscriptionWireRef<'a> {
    Notification {
      user: &'a Address,
    },
    WebData3 {
      user: &'a Address,
    },
    TwapStates {
      user: &'a Address,
      #[serde(skip_serializing_if = "Option::is_none")]
      dex: Option<&'a str>,
    },
    ClearinghouseState {
      user: &'a Address,
      #[serde(skip_serializing_if = "Option::is_none")]
      dex: Option<&'a str>,
    },
    OpenOrders {
      user: &'a Address,
      #[serde(skip_serializing_if = "Option::is_none")]
      dex: Option<&'a str>,
    },
    Candle {
      coin: &'a MarketIdentifier,
      interval: CandleInterval,
    },
    L2Book {
      coin: &'a MarketIdentifier,
      #[serde(rename = "nSigFigs", skip_serializing_if = "Option::is_none")]
      n_sig_figs: Option<u32>,
      #[serde(skip_serializing_if = "Option::is_none")]
      mantissa: Option<u64>,
      #[serde(skip_serializing_if = "Option::is_none")]
      fast: Option<bool>,
    },
    Trades {
      coin: &'a MarketIdentifier,
    },
    OrderUpdates {
      user: &'a Address,
    },
    UserEvents {
      user: &'a Address,
    },
    UserFills {
      user: &'a Address,
      #[serde(rename = "aggregateByTime", skip_serializing_if = "Option::is_none")]
      aggregate_by_time: Option<bool>,
    },
    UserFundings {
      user: &'a Address,
    },
    UserNonFundingLedgerUpdates {
      user: &'a Address,
    },
    ActiveAssetCtx {
      coin: &'a MarketIdentifier,
    },
    ActiveAssetData {
      user: &'a Address,
      coin: &'a PerpsMarketIdentifier,
    },
    UserTwapSliceFills {
      user: &'a Address,
    },
    UserTwapHistory {
      user: &'a Address,
    },
    Bbo {
      coin: &'a MarketIdentifier,
    },
    SpotState {
      user: &'a Address,
      #[serde(
        rename = "ignorePortfolioMargin",
        skip_serializing_if = "Option::is_none"
      )]
      ignore_portfolio_margin: Option<bool>,
    },
    AllDexsClearinghouseState {
      user: &'a Address,
    },
    OutcomeMetaUpdates,
    FastAssetCtxs,
    L2 {
      #[serde(rename = "c")]
      coin: &'a MarketIdentifier,
      #[serde(rename = "s", skip_serializing_if = "Option::is_none")]
      n_sig_figs: Option<u32>,
      #[serde(rename = "m", skip_serializing_if = "Option::is_none")]
      mantissa: Option<u64>,
    },
    Pac,
    Sac,
    AllMids {
      #[serde(skip_serializing_if = "Option::is_none")]
      dex: Option<&'a str>,
    },
    AllDexsAssetCtxs,
    UserHistoricalOrders {
      user: &'a Address,
    },
  }

  #[derive(Deserialize)]
  #[serde(tag = "type", rename_all = "camelCase")]
  #[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
  enum SubscriptionWire {
    Notification {
      user: Address,
    },
    WebData3 {
      user: Address,
    },
    TwapStates {
      user: Address,
      #[serde(default)]
      dex: Option<SmolStr>,
    },
    ClearinghouseState {
      user: Address,
      #[serde(default)]
      dex: Option<SmolStr>,
    },
    OpenOrders {
      user: Address,
      #[serde(default)]
      dex: Option<SmolStr>,
    },
    Candle {
      coin: MarketIdentifier,
      interval: CandleInterval,
    },
    L2Book {
      coin: MarketIdentifier,
      #[serde(default, rename = "nSigFigs")]
      n_sig_figs: Option<u32>,
      #[serde(default)]
      mantissa: Option<u64>,
      #[serde(default)]
      fast: Option<bool>,
    },
    Trades {
      coin: MarketIdentifier,
    },
    OrderUpdates {
      user: Address,
    },
    UserEvents {
      user: Address,
    },
    UserFills {
      user: Address,
      #[serde(default, rename = "aggregateByTime")]
      aggregate_by_time: Option<bool>,
    },
    UserFundings {
      user: Address,
    },
    UserNonFundingLedgerUpdates {
      user: Address,
    },
    ActiveAssetCtx {
      coin: MarketIdentifier,
    },
    ActiveAssetData {
      user: Address,
      coin: PerpsMarketIdentifier,
    },
    UserTwapSliceFills {
      user: Address,
    },
    UserTwapHistory {
      user: Address,
    },
    Bbo {
      coin: MarketIdentifier,
    },
    SpotState {
      user: Address,
      #[serde(default, rename = "ignorePortfolioMargin")]
      ignore_portfolio_margin: Option<bool>,
    },
    AllDexsClearinghouseState {
      user: Address,
    },
    OutcomeMetaUpdates,
    FastAssetCtxs,
    L2 {
      #[serde(rename = "c")]
      coin: MarketIdentifier,
      #[serde(default, rename = "s")]
      n_sig_figs: Option<u32>,
      #[serde(default, rename = "m")]
      mantissa: Option<u64>,
    },
    Pac,
    Sac,
    AllMids {
      #[serde(default)]
      dex: Option<SmolStr>,
    },
    AllDexsAssetCtxs,
    UserHistoricalOrders {
      user: Address,
    },
  }

  impl Serialize for Subscription {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      let wire = match self {
        Self::Notification(user) => SubscriptionWireRef::Notification { user },
        Self::WebData3(user) => SubscriptionWireRef::WebData3 { user },
        Self::TwapStates(sub) => SubscriptionWireRef::TwapStates {
          user: &sub.user,
          dex: sub.dex.as_deref(),
        },
        Self::ClearinghouseState(sub) => SubscriptionWireRef::ClearinghouseState {
          user: &sub.user,
          dex: sub.dex.as_deref(),
        },
        Self::OpenOrders(sub) => SubscriptionWireRef::OpenOrders {
          user: &sub.user,
          dex: sub.dex.as_deref(),
        },
        Self::Candle(sub) => SubscriptionWireRef::Candle {
          coin: &sub.coin,
          interval: sub.interval,
        },
        Self::L2Book(sub) => SubscriptionWireRef::L2Book {
          coin: &sub.coin,
          n_sig_figs: sub.n_sig_figs,
          mantissa: sub.mantissa,
          fast: sub.fast,
        },
        Self::Trades(coin) => SubscriptionWireRef::Trades { coin },
        Self::OrderUpdates(user) => SubscriptionWireRef::OrderUpdates { user },
        Self::UserEvents(user) => SubscriptionWireRef::UserEvents { user },
        Self::UserFills(sub) => SubscriptionWireRef::UserFills {
          user: &sub.user,
          aggregate_by_time: sub.aggregate_by_time,
        },
        Self::UserFundings(user) => SubscriptionWireRef::UserFundings { user },
        Self::UserNonFundingLedgerUpdates(user) => {
          SubscriptionWireRef::UserNonFundingLedgerUpdates { user }
        }
        Self::ActiveAssetCtx(coin) => SubscriptionWireRef::ActiveAssetCtx { coin },
        Self::ActiveAssetData(sub) => SubscriptionWireRef::ActiveAssetData {
          user: &sub.user,
          coin: &sub.coin,
        },
        Self::UserTwapSliceFills(user) => SubscriptionWireRef::UserTwapSliceFills { user },
        Self::UserTwapHistory(user) => SubscriptionWireRef::UserTwapHistory { user },
        Self::Bbo(coin) => SubscriptionWireRef::Bbo { coin },
        Self::SpotState(sub) => SubscriptionWireRef::SpotState {
          user: &sub.user,
          ignore_portfolio_margin: sub.ignore_portfolio_margin,
        },
        Self::AllDexsClearinghouseState(user) => {
          SubscriptionWireRef::AllDexsClearinghouseState { user }
        }
        Self::OutcomeMetaUpdates => SubscriptionWireRef::OutcomeMetaUpdates,
        Self::FastAssetCtxs => SubscriptionWireRef::FastAssetCtxs,
        Self::L2(sub) => SubscriptionWireRef::L2 {
          coin: &sub.coin,
          n_sig_figs: sub.n_sig_figs,
          mantissa: sub.mantissa,
        },
        Self::Pac => SubscriptionWireRef::Pac,
        Self::Sac => SubscriptionWireRef::Sac,
        Self::AllMids(dex) => SubscriptionWireRef::AllMids {
          dex: dex.as_deref(),
        },
        Self::AllDexsAssetCtxs => SubscriptionWireRef::AllDexsAssetCtxs,
        Self::UserHistoricalOrders(user) => SubscriptionWireRef::UserHistoricalOrders { user },
      };
      wire.serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for Subscription {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      let wire = SubscriptionWire::deserialize(deserializer)?;
      Ok(match wire {
        SubscriptionWire::Notification { user } => Self::Notification(user),
        SubscriptionWire::WebData3 { user } => Self::WebData3(user),
        SubscriptionWire::TwapStates { user, dex } => {
          Self::TwapStates(UserDexSubscription { user, dex })
        }
        SubscriptionWire::ClearinghouseState { user, dex } => {
          Self::ClearinghouseState(UserDexSubscription { user, dex })
        }
        SubscriptionWire::OpenOrders { user, dex } => {
          Self::OpenOrders(UserDexSubscription { user, dex })
        }
        SubscriptionWire::Candle { coin, interval } => {
          Self::Candle(CandleSubscription { coin, interval })
        }
        SubscriptionWire::L2Book {
          coin,
          n_sig_figs,
          mantissa,
          fast,
        } => Self::L2Book(L2BookSubscription {
          coin,
          n_sig_figs,
          mantissa,
          fast,
        }),
        SubscriptionWire::Trades { coin } => Self::Trades(coin),
        SubscriptionWire::OrderUpdates { user } => Self::OrderUpdates(user),
        SubscriptionWire::UserEvents { user } => Self::UserEvents(user),
        SubscriptionWire::UserFills {
          user,
          aggregate_by_time,
        } => Self::UserFills(UserFillsSubscription {
          user,
          aggregate_by_time,
        }),
        SubscriptionWire::UserFundings { user } => Self::UserFundings(user),
        SubscriptionWire::UserNonFundingLedgerUpdates { user } => {
          Self::UserNonFundingLedgerUpdates(user)
        }
        SubscriptionWire::ActiveAssetCtx { coin } => Self::ActiveAssetCtx(coin),
        SubscriptionWire::ActiveAssetData { user, coin } => {
          Self::ActiveAssetData(ActiveAssetDataSubscription { user, coin })
        }
        SubscriptionWire::UserTwapSliceFills { user } => Self::UserTwapSliceFills(user),
        SubscriptionWire::UserTwapHistory { user } => Self::UserTwapHistory(user),
        SubscriptionWire::Bbo { coin } => Self::Bbo(coin),
        SubscriptionWire::SpotState {
          user,
          ignore_portfolio_margin,
        } => Self::SpotState(SpotStateSubscription {
          user,
          ignore_portfolio_margin,
        }),
        SubscriptionWire::AllDexsClearinghouseState { user } => {
          Self::AllDexsClearinghouseState(user)
        }
        SubscriptionWire::OutcomeMetaUpdates => Self::OutcomeMetaUpdates,
        SubscriptionWire::FastAssetCtxs => Self::FastAssetCtxs,
        SubscriptionWire::L2 {
          coin,
          n_sig_figs,
          mantissa,
        } => Self::L2(L2Subscription {
          coin,
          n_sig_figs,
          mantissa,
        }),
        SubscriptionWire::Pac => Self::Pac,
        SubscriptionWire::Sac => Self::Sac,
        SubscriptionWire::AllMids { dex } => Self::AllMids(dex),
        SubscriptionWire::AllDexsAssetCtxs => Self::AllDexsAssetCtxs,
        SubscriptionWire::UserHistoricalOrders { user } => Self::UserHistoricalOrders(user),
      })
    }
  }
}

/// Server acknowledgment returned on `"channel": "subscriptionResponse"`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubscriptionResponse {
  method: SubscriptionMethod,
  subscription: Subscription,
}

impl SubscriptionResponse {
  /// Creates a new [`SubscriptionResponse`].
  #[inline(always)]
  pub const fn new(method: SubscriptionMethod, subscription: Subscription) -> Self {
    Self {
      method,
      subscription,
    }
  }

  /// Returns whether this acknowledges a subscribe or unsubscribe request.
  #[inline(always)]
  pub const fn method(&self) -> SubscriptionMethod {
    self.method
  }

  /// Returns the normalized subscription echoed by the server.
  #[inline(always)]
  pub const fn subscription(&self) -> &Subscription {
    &self.subscription
  }

  /// Consumes the response and returns its `(method, subscription)` parts.
  #[inline(always)]
  pub fn into_parts(self) -> (SubscriptionMethod, Subscription) {
    (self.method, self.subscription)
  }
}
