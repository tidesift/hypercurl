use alloy_primitives::Address;
use derive_more::{Display, IsVariant};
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

/// Hyperliquid WebSocket subscription descriptor sent in `subscribe` / `unsubscribe` requests
/// and echoed back inside `subscriptionResponse`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "type", rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub enum Subscription {
  /// User notification messages (`"notification"`).
  Notification {
    /// Target user address.
    user: Address,
  },
  /// Aggregate frontend state for a user (`"webData3"`).
  WebData3 {
    /// Target user address.
    user: Address,
  },
  /// Active TWAP order states for a user on a perpetual DEX (`"twapStates"`).
  TwapStates {
    /// Target user address.
    user: Address,
    /// Optional perpetual DEX name (empty string or omitted for the native DEX).
    #[cfg_attr(
      feature = "serde",
      serde(default, skip_serializing_if = "Option::is_none")
    )]
    dex: Option<SmolStr>,
  },
  /// Perpetual clearinghouse state for a user on a single DEX (`"clearinghouseState"`).
  ClearinghouseState {
    /// Target user address.
    user: Address,
    /// Optional perpetual DEX name (empty string or omitted for the native DEX).
    #[cfg_attr(
      feature = "serde",
      serde(default, skip_serializing_if = "Option::is_none")
    )]
    dex: Option<SmolStr>,
  },
  /// Open orders for a user on a single DEX (`"openOrders"`).
  OpenOrders {
    /// Target user address.
    user: Address,
    /// Optional perpetual DEX name (empty string or omitted for the native DEX).
    #[cfg_attr(
      feature = "serde",
      serde(default, skip_serializing_if = "Option::is_none")
    )]
    dex: Option<SmolStr>,
  },
  /// Real-time candlestick updates (`"candle"`).
  Candle {
    /// Target market identifier.
    coin: MarketIdentifier,
    /// Candle interval (`"1m"`, `"1h"`, `"1d"`, etc.).
    interval: CandleInterval,
  },
  /// Snapshot-based L2 order book stream (`"l2Book"`).
  L2Book {
    /// Target market identifier.
    coin: MarketIdentifier,
    /// Optional significant figures aggregation (`2..=5`).
    #[cfg_attr(
      feature = "serde",
      serde(default, rename = "nSigFigs", skip_serializing_if = "Option::is_none")
    )]
    n_sig_figs: Option<u32>,
    /// Optional mantissa aggregation (`2` or `5`, only valid when `n_sig_figs == Some(5)`).
    #[cfg_attr(
      feature = "serde",
      serde(default, skip_serializing_if = "Option::is_none")
    )]
    mantissa: Option<u64>,
    /// Optional fast-mode flag echoed by the server in `subscriptionResponse`.
    #[cfg_attr(
      feature = "serde",
      serde(default, skip_serializing_if = "Option::is_none")
    )]
    fast: Option<bool>,
  },
  /// Real-time public trade stream (`"trades"`).
  Trades {
    /// Target market identifier.
    coin: MarketIdentifier,
  },
  /// User order lifecycle updates (`"orderUpdates"`).
  OrderUpdates {
    /// Target user address.
    user: Address,
  },
  /// Non-order user events (`"userEvents"`; delivered on `"channel": "user"`).
  UserEvents {
    /// Target user address.
    user: Address,
  },
  /// User trade fills snapshot followed by streaming fills (`"userFills"`).
  UserFills {
    /// Target user address.
    user: Address,
    /// When `true`, partial fills crossing in the same block are aggregated.
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        rename = "aggregateByTime",
        skip_serializing_if = "Option::is_none"
      )
    )]
    aggregate_by_time: Option<bool>,
  },
  /// User funding payments snapshot followed by hourly funding updates (`"userFundings"`).
  UserFundings {
    /// Target user address.
    user: Address,
  },
  /// User non-funding ledger updates (`"userNonFundingLedgerUpdates"`).
  UserNonFundingLedgerUpdates {
    /// Target user address.
    user: Address,
  },
  /// Real-time asset context for a single perpetual or spot market (`"activeAssetCtx"`).
  ///
  /// Delivers on `"channel": "activeAssetCtx"` for perpetuals and
  /// `"channel": "activeSpotAssetCtx"` for spot markets.
  ActiveAssetCtx {
    /// Target market identifier.
    coin: MarketIdentifier,
  },
  /// User-specific active trading parameters for a perpetual market (`"activeAssetData"`).
  ActiveAssetData {
    /// Target user address.
    user: Address,
    /// Target perpetual market identifier.
    coin: PerpsMarketIdentifier,
  },
  /// User TWAP slice fills snapshot followed by streaming slice fills (`"userTwapSliceFills"`).
  UserTwapSliceFills {
    /// Target user address.
    user: Address,
  },
  /// User TWAP lifecycle history (`"userTwapHistory"`).
  UserTwapHistory {
    /// Target user address.
    user: Address,
  },
  /// Real-time best bid/offer updates (`"bbo"`).
  Bbo {
    /// Target market identifier.
    coin: MarketIdentifier,
  },
  /// Spot clearinghouse state for a user (`"spotState"`).
  SpotState {
    /// Target user address.
    user: Address,
    /// Optional portfolio-margin exclusion flag (wire field `"ignorePortfolioMargin"`).
    #[cfg_attr(
      feature = "serde",
      serde(
        default,
        rename = "ignorePortfolioMargin",
        skip_serializing_if = "Option::is_none"
      )
    )]
    ignore_portfolio_margin: Option<bool>,
  },
  /// Clearinghouse states across all perpetual DEXs for a user (`"allDexsClearinghouseState"`).
  AllDexsClearinghouseState {
    /// Target user address.
    user: Address,
  },
  /// HIP-4 prediction market outcome & question metadata updates (`"outcomeMetaUpdates"`).
  OutcomeMetaUpdates,
  /// Compressed incremental mark/mid price stream across all coins (`"fastAssetCtxs"`).
  FastAssetCtxs,
  /// Incremental L2 order book stream (`"l2"`): initial snapshot followed by diffs.
  L2 {
    /// Target market identifier (wire field `"c"`).
    #[cfg_attr(feature = "serde", serde(rename = "c"))]
    coin: MarketIdentifier,
    /// Optional significant figures aggregation (wire field `"s"`).
    #[cfg_attr(
      feature = "serde",
      serde(default, rename = "s", skip_serializing_if = "Option::is_none")
    )]
    n_sig_figs: Option<u32>,
    /// Optional mantissa aggregation (wire field `"m"`).
    #[cfg_attr(
      feature = "serde",
      serde(default, rename = "m", skip_serializing_if = "Option::is_none")
    )]
    mantissa: Option<u64>,
  },
  /// Compressed incremental perpetual asset contexts across all DEXs (`"pac"`).
  Pac,
  /// Compressed incremental spot asset contexts (`"sac"`).
  Sac,
  /// Mid prices for all markets on a DEX (`"allMids"`; deprecated in favor of `fastAssetCtxs`).
  AllMids {
    /// Optional perpetual DEX name (omitted for the native DEX + spot mids).
    #[cfg_attr(
      feature = "serde",
      serde(default, skip_serializing_if = "Option::is_none")
    )]
    dex: Option<SmolStr>,
  },
  /// Asset contexts across all perpetual DEXs (`"allDexsAssetCtxs"`; deprecated in favor of `pac`).
  AllDexsAssetCtxs,
  /// Historical order stream for a user (`"userHistoricalOrders"`).
  UserHistoricalOrders {
    /// Target user address.
    user: Address,
  },
}

impl Subscription {
  /// Returns the wire subscription type tag (`"type"` field).
  #[inline(always)]
  pub const fn subscription_type(&self) -> &'static str {
    match self {
      Self::Notification { .. } => "notification",
      Self::WebData3 { .. } => "webData3",
      Self::TwapStates { .. } => "twapStates",
      Self::ClearinghouseState { .. } => "clearinghouseState",
      Self::OpenOrders { .. } => "openOrders",
      Self::Candle { .. } => "candle",
      Self::L2Book { .. } => "l2Book",
      Self::Trades { .. } => "trades",
      Self::OrderUpdates { .. } => "orderUpdates",
      Self::UserEvents { .. } => "userEvents",
      Self::UserFills { .. } => "userFills",
      Self::UserFundings { .. } => "userFundings",
      Self::UserNonFundingLedgerUpdates { .. } => "userNonFundingLedgerUpdates",
      Self::ActiveAssetCtx { .. } => "activeAssetCtx",
      Self::ActiveAssetData { .. } => "activeAssetData",
      Self::UserTwapSliceFills { .. } => "userTwapSliceFills",
      Self::UserTwapHistory { .. } => "userTwapHistory",
      Self::Bbo { .. } => "bbo",
      Self::SpotState { .. } => "spotState",
      Self::AllDexsClearinghouseState { .. } => "allDexsClearinghouseState",
      Self::OutcomeMetaUpdates => "outcomeMetaUpdates",
      Self::FastAssetCtxs => "fastAssetCtxs",
      Self::L2 { .. } => "l2",
      Self::Pac => "pac",
      Self::Sac => "sac",
      Self::AllMids { .. } => "allMids",
      Self::AllDexsAssetCtxs => "allDexsAssetCtxs",
      Self::UserHistoricalOrders { .. } => "userHistoricalOrders",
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
      Self::UserEvents { .. } => "user",
      Self::ActiveAssetCtx { coin } => match coin {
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
  pub const fn user(&self) -> Option<Address> {
    match *self {
      Self::Notification { user }
      | Self::WebData3 { user }
      | Self::TwapStates { user, .. }
      | Self::ClearinghouseState { user, .. }
      | Self::OpenOrders { user, .. }
      | Self::OrderUpdates { user }
      | Self::UserEvents { user }
      | Self::UserFills { user, .. }
      | Self::UserFundings { user }
      | Self::UserNonFundingLedgerUpdates { user }
      | Self::ActiveAssetData { user, .. }
      | Self::UserTwapSliceFills { user }
      | Self::UserTwapHistory { user }
      | Self::SpotState { user, .. }
      | Self::AllDexsClearinghouseState { user }
      | Self::UserHistoricalOrders { user } => Some(user),
      Self::Candle { .. }
      | Self::L2Book { .. }
      | Self::Trades { .. }
      | Self::ActiveAssetCtx { .. }
      | Self::Bbo { .. }
      | Self::OutcomeMetaUpdates
      | Self::FastAssetCtxs
      | Self::L2 { .. }
      | Self::Pac
      | Self::Sac
      | Self::AllMids { .. }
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
      Self::TwapStates { user, dex } => Self::TwapStates {
        user: *user,
        dex: normalize_dex(dex),
      },
      Self::ClearinghouseState { user, dex } => Self::ClearinghouseState {
        user: *user,
        dex: normalize_dex(dex),
      },
      Self::OpenOrders { user, dex } => Self::OpenOrders {
        user: *user,
        dex: normalize_dex(dex),
      },
      Self::L2Book {
        coin,
        n_sig_figs,
        mantissa,
        fast,
      } => Self::L2Book {
        coin: coin.clone(),
        n_sig_figs: *n_sig_figs,
        mantissa: *mantissa,
        fast: normalize_false(*fast),
      },
      Self::UserFills {
        user,
        aggregate_by_time,
      } => Self::UserFills {
        user: *user,
        aggregate_by_time: normalize_false(*aggregate_by_time),
      },
      Self::SpotState {
        user,
        ignore_portfolio_margin,
      } => Self::SpotState {
        user: *user,
        ignore_portfolio_margin: normalize_false(*ignore_portfolio_margin),
      },
      Self::AllMids { dex } => Self::AllMids {
        dex: normalize_dex(dex),
      },
      other => other.clone(),
    }
  }

  /// Convenience constructor for [`Subscription::AllMids`] on the default DEX.
  #[inline(always)]
  pub const fn all_mids() -> Self {
    Self::AllMids { dex: None }
  }

  /// Convenience constructor for [`Subscription::Bbo`].
  #[inline(always)]
  pub fn bbo(coin: impl Into<MarketIdentifier>) -> Self {
    Self::Bbo { coin: coin.into() }
  }

  /// Convenience constructor for [`Subscription::L2Book`] with default aggregation.
  #[inline(always)]
  pub fn l2_book(coin: impl Into<MarketIdentifier>) -> Self {
    Self::L2Book {
      coin: coin.into(),
      n_sig_figs: None,
      mantissa: None,
      fast: None,
    }
  }

  /// Convenience constructor for [`Subscription::L2`] (incremental diff feed) with default aggregation.
  #[inline(always)]
  pub fn l2(coin: impl Into<MarketIdentifier>) -> Self {
    Self::L2 {
      coin: coin.into(),
      n_sig_figs: None,
      mantissa: None,
    }
  }

  /// Convenience constructor for [`Subscription::Trades`].
  #[inline(always)]
  pub fn trades(coin: impl Into<MarketIdentifier>) -> Self {
    Self::Trades { coin: coin.into() }
  }

  /// Convenience constructor for [`Subscription::Candle`].
  #[inline(always)]
  pub fn candle(coin: impl Into<MarketIdentifier>, interval: CandleInterval) -> Self {
    Self::Candle {
      coin: coin.into(),
      interval,
    }
  }

  /// Convenience constructor for [`Subscription::ActiveAssetCtx`].
  #[inline(always)]
  pub fn active_asset_ctx(coin: impl Into<MarketIdentifier>) -> Self {
    Self::ActiveAssetCtx { coin: coin.into() }
  }

  /// Convenience constructor for [`Subscription::ActiveAssetData`].
  #[inline(always)]
  pub fn active_asset_data(user: Address, coin: impl Into<PerpsMarketIdentifier>) -> Self {
    Self::ActiveAssetData {
      user,
      coin: coin.into(),
    }
  }

  /// Convenience constructor for [`Subscription::UserFills`] without time aggregation.
  #[inline(always)]
  pub const fn user_fills(user: Address) -> Self {
    Self::UserFills {
      user,
      aggregate_by_time: None,
    }
  }

  /// Convenience constructor for [`Subscription::ClearinghouseState`] on the native DEX.
  #[inline(always)]
  pub const fn clearinghouse_state(user: Address) -> Self {
    Self::ClearinghouseState { user, dex: None }
  }

  /// Convenience constructor for [`Subscription::OpenOrders`] on the native DEX.
  #[inline(always)]
  pub const fn open_orders(user: Address) -> Self {
    Self::OpenOrders { user, dex: None }
  }

  /// Convenience constructor for [`Subscription::SpotState`].
  #[inline(always)]
  pub const fn spot_state(user: Address) -> Self {
    Self::SpotState {
      user,
      ignore_portfolio_margin: None,
    }
  }

  /// Convenience constructor for [`Subscription::TwapStates`] on the native DEX.
  #[inline(always)]
  pub const fn twap_states(user: Address) -> Self {
    Self::TwapStates { user, dex: None }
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
