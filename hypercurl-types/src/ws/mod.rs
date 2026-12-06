//! Pure wire data models and `serde` codecs for Hyperliquid Core's WebSocket API
//! (`wss://api.hyperliquid.xyz/ws`).

mod market;
mod message;
mod patch;
mod request;
mod subscription;
mod user;

pub use market::{
  DexAssetContexts, DexPerpsAssetContextDiffs, FastAssetContext, FastAssetContextEntry,
  PerpsAssetContextDiff, SpotAssetContextDiff, SpotAssetContextDiffEntry, WsActiveAssetCtx,
  WsActiveSpotAssetCtx, WsAllDexsAssetCtxs, WsAllMids, WsBbo, WsFastAssetCtxs, WsL2, WsL2Diff,
  WsL2LevelUpdate, WsOutcomeMetaUpdate, WsPac, WsSac, WsTrade,
};
pub use message::{WsMessage, WsPostInfoPayload, WsPostResponse, WsPostResponseBody};
pub use patch::PatchField;
pub use request::{PING_REQUEST_BODY, WsPostRequest, WsRequest};
pub use subscription::{Subscription, SubscriptionMethod, SubscriptionResponse};
pub use user::{
  DexClearinghouseState, TwapState, TwapStateEntry, TwapStatus, TwapStatusKind,
  WsAllDexsClearinghouseState, WsClearinghouseState, WsLeadingVault, WsLiquidation,
  WsNonUserCancel, WsNotification, WsOpenOrders, WsOrder, WsPerpDexState, WsSpotState,
  WsTwapHistory, WsTwapStates, WsUserEvent, WsUserFills, WsUserFunding, WsUserFundings,
  WsUserHistoricalOrders, WsUserNonFundingLedgerUpdates, WsUserTwapHistory, WsUserTwapSliceFills,
  WsWebData3, WsWebData3UserState,
};

#[cfg(all(test, feature = "serde"))]
mod tests;
