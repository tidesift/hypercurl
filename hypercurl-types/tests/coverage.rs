use core::{
  borrow::Borrow,
  cmp::Ordering,
  hash::{Hash, Hasher},
};
use std::collections::hash_map::DefaultHasher;

use alloy_primitives::{Address, B128, B256};
use hypercurl_types::{
  Decimal, ImmutableSlice, Utf8Bytes,
  exchange::{
    BatchModifyAction, BorrowLendAction, BorrowLendOperation, CSignerAction, CancelAction,
    CancelByCloidAction, CancelByCloidWire, CancelWire, ExchangeAction, ExchangeResponse,
    ExchangeResponseData, HyperliquidChain, ModifyWire, NoopAction, OrderAction, OrderType,
    OrderWire, ScheduleCancelAction, Signature, SignatureChainId, Tif, Tpsl,
    UnsignedExchangeRequest,
  },
  explorer::{
    ActionTag, BlockDetailsRequest, BlockHeight, ExplorerRequest, ExplorerResponse, Proposer,
    TxDetailsRequest, UserDetails, UserDetailsRequest,
  },
  info::{
    ActiveAssetDataRequest, AgentRole, AllMids, BorrowLendHealth, BuilderFeeRate, CandleInterval,
    CandleSnapshotRequest, ClearinghouseStateRequest, DeployerFeeScale, FillDirection,
    FillLiquidationMethod, FrontendOpenOrdersRequest, FundingHistoryRequest, InfoRequest,
    L2BookRequest, MarketIdentifier, MaxBuilderFeeRequest, NonFundingLedgerDelta,
    OpenOrdersRequest, OrderId, OrderLookupId, OrderSide, OrderStatusKind, OrderStatusRequest,
    OrderStatusResponse, OrderType as InfoOrderType, PortfolioDataPoint, SubAccountRole,
    TimeInForce, TimeRange, TokenSymbol, TransferDex, UserAbstraction, UserFillsByTimeRequest,
    UserFillsRequest, UserFundingRequest, UserNonFundingLedgerUpdatesRequest, UserRole,
    VaultDetailsRequest, VaultFollowerUser,
    perps::{
      DexName, Leverage, MaxLeverage, PerpDexIndex, PerpsMarketIdentifier, PerpsMarketIndex,
    },
    prediction::{OutcomeBalanceIdentifier, OutcomeId, OutcomeSide, TemplatedText},
    spot::{
      DeployerTradingFeeShare, SpotMarketIdentifier, SpotPairIdentifier, SpotPairIndex, TokenIndex,
    },
  },
  ws::{
    ActiveAssetDataSubscription, CandleSubscription, L2BookSubscription, L2Subscription,
    SpotStateSubscription, Subscription, TwapStatusKind, UserDexSubscription,
    UserFillsSubscription, WsMessage, WsPostPayload, WsPostRequest, WsPostResponse,
    WsPostResponseBody, WsRequest,
  },
};
use jiff::Timestamp;

fn hash_of<T: Hash>(value: &T) -> u64 {
  let mut hasher = DefaultHasher::new();
  value.hash(&mut hasher);
  hasher.finish()
}

#[test]
fn account_roles_abstractions_and_builder_fee_rate() {
  let rate = BuilderFeeRate::new(15);
  assert_eq!(rate.as_tenths_of_bps(), 15);
  assert_eq!(rate.value(), 15);

  let addr_a = Address::repeat_byte(0x11);
  let addr_b = Address::repeat_byte(0x22);

  let missing = UserRole::Missing;
  let user = UserRole::User;
  let vault = UserRole::Vault;
  let agent = UserRole::Agent(AgentRole::new(addr_a));
  let sub = UserRole::SubAccount(SubAccountRole::new(addr_b));

  assert_eq!(missing.role_str(), "missing");
  assert_eq!(user.role_str(), "user");
  assert_eq!(vault.role_str(), "vault");
  assert_eq!(agent.role_str(), "agent");
  assert_eq!(sub.role_str(), "subAccount");

  assert_eq!(agent.agent_user(), Some(&addr_a));
  assert_eq!(user.agent_user(), None);
  assert_eq!(missing.agent_user(), None);

  assert_eq!(sub.sub_account_master(), Some(&addr_b));
  assert_eq!(user.sub_account_master(), None);
  assert_eq!(vault.sub_account_master(), None);

  for (wire, expected) in [
    ("default", UserAbstraction::Default),
    ("disabled", UserAbstraction::Disabled),
    ("unifiedAccount", UserAbstraction::UnifiedAccount),
    ("portfolioMargin", UserAbstraction::PortfolioMargin),
    ("dexAbstraction", UserAbstraction::DexAbstraction),
    (
      "customMode",
      UserAbstraction::Other(Utf8Bytes::from_static("customMode")),
    ),
  ] {
    assert_eq!(expected.as_str(), wire);
    assert_eq!(expected.as_ref(), wire);
    assert_eq!(UserAbstraction::from(wire), expected);
    assert_eq!(UserAbstraction::from(wire.to_owned()), expected);
    assert_eq!(
      UserAbstraction::from(Utf8Bytes::copy_from_str(wire)),
      expected
    );
    assert_eq!(wire.parse::<UserAbstraction>().unwrap(), expected);
    assert!(<UserAbstraction as PartialEq<str>>::eq(&expected, wire));
    assert!(<UserAbstraction as PartialEq<&str>>::eq(&expected, &wire));
    assert!(<str as PartialEq<UserAbstraction>>::eq(wire, &expected));
    assert!(<&str as PartialEq<UserAbstraction>>::eq(&wire, &expected));
  }
}

#[test]
fn order_fill_borrow_lend_and_twap_enum_conversions() {
  assert_eq!("B".parse::<OrderSide>().unwrap(), OrderSide::Bid);
  assert_eq!("A".parse::<OrderSide>().unwrap(), OrderSide::Ask);
  let other_side = "Z".parse::<OrderSide>().unwrap();
  assert!(other_side.is_other());
  assert_eq!(other_side.as_str(), "Z");
  assert_eq!(OrderSide::Bid.as_ref(), "B");
  assert!(<OrderSide as PartialEq<str>>::eq(&OrderSide::Bid, "B"));
  assert!(<OrderSide as PartialEq<&str>>::eq(&OrderSide::Ask, &"A"));
  assert!(<str as PartialEq<OrderSide>>::eq("B", &OrderSide::Bid));
  assert!(<&str as PartialEq<OrderSide>>::eq(&"A", &OrderSide::Ask));
  assert_eq!(OrderSide::from("B"), OrderSide::Bid);
  assert_eq!(OrderSide::from("A".to_owned()), OrderSide::Ask);
  assert_eq!(OrderSide::from(Utf8Bytes::from_static("B")), OrderSide::Bid);
  assert_eq!(
    OrderSide::from("Z"),
    OrderSide::Other(Utf8Bytes::from_static("Z"))
  );

  for (wire, expected) in [
    ("Limit", InfoOrderType::Limit),
    ("Market", InfoOrderType::Market),
    ("Stop Limit", InfoOrderType::StopLimit),
    ("Stop Market", InfoOrderType::StopMarket),
    ("Take Profit Limit", InfoOrderType::TakeProfitLimit),
    ("Take Profit Market", InfoOrderType::TakeProfitMarket),
    ("TWAP", InfoOrderType::Twap),
    (
      "OtherOrder",
      InfoOrderType::Other(Utf8Bytes::from_static("OtherOrder")),
    ),
  ] {
    assert_eq!(expected.as_str(), wire);
    assert_eq!(InfoOrderType::from(wire), expected);
    assert_eq!(wire.parse::<InfoOrderType>().unwrap(), expected);
  }

  for (wire, expected) in [
    ("Gtc", TimeInForce::Gtc),
    ("Ioc", TimeInForce::Ioc),
    ("Alo", TimeInForce::Alo),
    ("FrontendMarket", TimeInForce::FrontendMarket),
    ("LiquidationMarket", TimeInForce::LiquidationMarket),
    (
      "CustomTif",
      TimeInForce::Other(Utf8Bytes::from_static("CustomTif")),
    ),
  ] {
    assert_eq!(expected.as_str(), wire);
    assert_eq!(TimeInForce::from(wire), expected);
    assert_eq!(wire.parse::<TimeInForce>().unwrap(), expected);
  }

  for (wire, expected) in [
    ("open", OrderStatusKind::Open),
    ("filled", OrderStatusKind::Filled),
    ("canceled", OrderStatusKind::Canceled),
    ("triggered", OrderStatusKind::Triggered),
    ("rejected", OrderStatusKind::Rejected),
    ("marginCanceled", OrderStatusKind::MarginCanceled),
    (
      "vaultWithdrawalCanceled",
      OrderStatusKind::VaultWithdrawalCanceled,
    ),
    (
      "openInterestCapCanceled",
      OrderStatusKind::OpenInterestCapCanceled,
    ),
    ("selfTradeCanceled", OrderStatusKind::SelfTradeCanceled),
    ("reduceOnlyCanceled", OrderStatusKind::ReduceOnlyCanceled),
    (
      "siblingFilledCanceled",
      OrderStatusKind::SiblingFilledCanceled,
    ),
    ("delistedCanceled", OrderStatusKind::DelistedCanceled),
    ("liquidatedCanceled", OrderStatusKind::LiquidatedCanceled),
    ("scheduledCancel", OrderStatusKind::ScheduledCancel),
    ("tickRejected", OrderStatusKind::TickRejected),
    ("minTradeNtlRejected", OrderStatusKind::MinTradeNtlRejected),
    ("perpMarginRejected", OrderStatusKind::PerpMarginRejected),
    ("reduceOnlyRejected", OrderStatusKind::ReduceOnlyRejected),
    ("badAloPxRejected", OrderStatusKind::BadAloPxRejected),
    ("iocCancelRejected", OrderStatusKind::IocCancelRejected),
    (
      "badTriggerPxRejected",
      OrderStatusKind::BadTriggerPxRejected,
    ),
    (
      "marketOrderNoLiquidityRejected",
      OrderStatusKind::MarketOrderNoLiquidityRejected,
    ),
    (
      "positionIncreaseAtOpenInterestCapRejected",
      OrderStatusKind::PositionIncreaseAtOpenInterestCapRejected,
    ),
    (
      "positionFlipAtOpenInterestCapRejected",
      OrderStatusKind::PositionFlipAtOpenInterestCapRejected,
    ),
    (
      "tooAggressiveAtOpenInterestCapRejected",
      OrderStatusKind::TooAggressiveAtOpenInterestCapRejected,
    ),
    (
      "openInterestIncreaseRejected",
      OrderStatusKind::OpenInterestIncreaseRejected,
    ),
    (
      "insufficientSpotBalanceRejected",
      OrderStatusKind::InsufficientSpotBalanceRejected,
    ),
    ("oracleRejected", OrderStatusKind::OracleRejected),
    (
      "perpMaxPositionRejected",
      OrderStatusKind::PerpMaxPositionRejected,
    ),
    (
      "futureStatus",
      OrderStatusKind::Other(Utf8Bytes::from_static("futureStatus")),
    ),
  ] {
    assert_eq!(expected.as_str(), wire);
    assert_eq!(OrderStatusKind::from(wire), expected);
    assert_eq!(wire.parse::<OrderStatusKind>().unwrap(), expected);
  }

  for (wire, expected) in [
    ("Open Long", FillDirection::OpenLong),
    ("Open Short", FillDirection::OpenShort),
    ("Close Long", FillDirection::CloseLong),
    ("Close Short", FillDirection::CloseShort),
    ("Buy", FillDirection::Buy),
    ("Sell", FillDirection::Sell),
    ("Long > Short", FillDirection::LongToShort),
    ("Short > Long", FillDirection::ShortToLong),
    ("Spot Dust Conversion", FillDirection::SpotDustConversion),
    ("Auto-Deleveraging", FillDirection::AutoDeleveraging),
    (
      "Liquidated Isolated Long",
      FillDirection::LiquidatedIsolatedLong,
    ),
    (
      "Liquidated Isolated Short",
      FillDirection::LiquidatedIsolatedShort,
    ),
    ("Settlement", FillDirection::Settlement),
    ("Net Child Vaults", FillDirection::NetChildVaults),
    (
      "CustomDir",
      FillDirection::Other(Utf8Bytes::from_static("CustomDir")),
    ),
  ] {
    assert_eq!(expected.as_str(), wire);
    assert_eq!(FillDirection::from(wire), expected);
  }

  for (wire, expected) in [
    ("market", FillLiquidationMethod::Market),
    ("backstop", FillLiquidationMethod::Backstop),
    (
      "otherLiq",
      FillLiquidationMethod::Other(Utf8Bytes::from_static("otherLiq")),
    ),
  ] {
    assert_eq!(expected.as_str(), wire);
    assert_eq!(FillLiquidationMethod::from(wire), expected);
  }

  for (wire, expected) in [
    ("healthy", BorrowLendHealth::Healthy),
    ("atRisk", BorrowLendHealth::AtRisk),
    ("unhealthy", BorrowLendHealth::Unhealthy),
    ("marketLiquidatable", BorrowLendHealth::MarketLiquidatable),
    (
      "backstopLiquidatable",
      BorrowLendHealth::BackstopLiquidatable,
    ),
    ("liquidatable", BorrowLendHealth::Liquidatable),
    (
      "customHealth",
      BorrowLendHealth::Other(Utf8Bytes::from_static("customHealth")),
    ),
  ] {
    assert_eq!(expected.as_str(), wire);
    assert_eq!(BorrowLendHealth::from(wire), expected);
  }

  for (wire, expected) in [
    ("waitingForTrigger", TwapStatusKind::WaitingForTrigger),
    ("activated", TwapStatusKind::Activated),
    ("terminated", TwapStatusKind::Terminated),
    ("stopped", TwapStatusKind::Stopped),
    ("finished", TwapStatusKind::Finished),
    ("error", TwapStatusKind::Error),
    (
      "customTwap",
      TwapStatusKind::Other(Utf8Bytes::from_static("customTwap")),
    ),
  ] {
    assert_eq!(expected.as_str(), wire);
    assert_eq!(TwapStatusKind::from(wire), expected);
  }

  assert!(OrderStatusResponse::UnknownOid.order().is_none());
  assert!(OrderStatusResponse::UnknownOid.into_order().is_none());
}

#[test]
fn market_identifiers_time_range_vault_and_transfer_dex() {
  // TokenSymbol / string_newtype_impls!
  let sym = TokenSymbol::USDC;
  assert_eq!(<TokenSymbol as AsRef<str>>::as_ref(&sym), "USDC");
  assert_eq!(<TokenSymbol as Borrow<str>>::borrow(&sym), "USDC");
  assert_eq!(TokenSymbol::from("HYPE").as_str(), "HYPE");
  assert_eq!(TokenSymbol::from("ETH".to_owned()).as_str(), "ETH");
  assert_eq!("SOL".parse::<TokenSymbol>().unwrap().as_str(), "SOL");
  assert!(<TokenSymbol as PartialEq<str>>::eq(&sym, "USDC"));
  assert!(<TokenSymbol as PartialEq<&str>>::eq(&sym, &"USDC"));
  assert!(<str as PartialEq<TokenSymbol>>::eq("USDC", &sym));
  assert!(<&str as PartialEq<TokenSymbol>>::eq(&"USDC", &sym));

  // DeployerFeeScale & DeployerTradingFeeShare
  let scale: DeployerFeeScale = "5.5".parse().unwrap();
  assert!(scale.is_valid());
  let scale_too_big: DeployerFeeScale = "11".parse().unwrap();
  assert!(!scale_too_big.is_valid());
  let share = DeployerTradingFeeShare::try_from(Utf8Bytes::from_static("0.5")).unwrap();
  assert!(share.is_valid());
  let share_str = DeployerTradingFeeShare::try_from("0.25".to_owned()).unwrap();
  assert!(share_str.is_valid());

  // AllMids AsRef & IntoIterator
  let mids = AllMids::default();
  assert!(mids.as_ref().is_empty());
  assert_eq!(IntoIterator::into_iter(&mids).count(), 0);
  assert_eq!(mids.into_iter().count(), 0);

  // SpotPairIndex & SpotPairIdentifier & SpotMarketIdentifier & MarketIdentifier
  let purr_idx = SpotPairIndex::PURR_USDC;
  let purr_id = purr_idx.name();
  assert_eq!(purr_id, SpotPairIdentifier::from(purr_idx));
  assert_eq!(SpotPairIndex::from(purr_id), purr_idx);
  assert_eq!(Utf8Bytes::from(purr_id).as_str(), "PURR/USDC");

  let pair_107 = SpotPairIdentifier::from_index(SpotPairIndex::new(107));
  assert_eq!(Utf8Bytes::from(pair_107).as_str(), "@107");

  let outcome_id = OutcomeId::new(42);
  assert_eq!(outcome_id.encoding(OutcomeSide::Yes), 420);
  assert_eq!(outcome_id.encoding(OutcomeSide::No), 421);
  assert_eq!(outcome_id.to_asset_id(OutcomeSide::No), 100_000_421);

  let outcome_mkt = outcome_id.market_identifier(OutcomeSide::Yes);
  assert_eq!(outcome_mkt.encoding(), 420);
  assert_eq!(outcome_mkt.decode(), (outcome_id, OutcomeSide::Yes));
  assert_eq!(Utf8Bytes::from(outcome_mkt).as_str(), "#420");

  let outcome_tok = outcome_id.token_identifier(OutcomeSide::No);
  assert_eq!(outcome_tok.encoding(), 421);
  assert_eq!(outcome_tok.decode(), (outcome_id, OutcomeSide::No));
  assert_eq!(Utf8Bytes::from(outcome_tok).as_str(), "+421");

  let active_bal = OutcomeBalanceIdentifier::Active(outcome_tok);
  let settled_bal = OutcomeBalanceIdentifier::Settled(outcome_id);
  assert_eq!(active_bal.outcome(), outcome_id);
  assert_eq!(settled_bal.outcome(), outcome_id);
  assert_eq!(active_bal.side(), Some(OutcomeSide::No));
  assert_eq!(settled_bal.side(), None);
  assert_eq!(Utf8Bytes::from(active_bal).as_str(), "+421");
  assert_eq!(Utf8Bytes::from(settled_bal).as_str(), "o42");

  let spot_mkt_pair = SpotMarketIdentifier::Spot(pair_107);
  let spot_mkt_out = SpotMarketIdentifier::Outcome(outcome_mkt);
  assert_eq!(Utf8Bytes::from(spot_mkt_pair).as_str(), "@107");
  assert_eq!(Utf8Bytes::from(spot_mkt_out).as_str(), "#420");

  let perp_btc: PerpsMarketIdentifier = "BTC".parse().unwrap();
  let perp_hip3: PerpsMarketIdentifier = "xyz:AAPL".parse().unwrap();
  assert!(!perp_btc.is_hip3());
  assert!(perp_hip3.is_hip3());
  assert_eq!(perp_btc.split_dex(), (None, "BTC"));
  assert_eq!(perp_hip3.split_dex(), (Some("xyz"), "AAPL"));
  assert_eq!(
    <PerpsMarketIdentifier as AsRef<str>>::as_ref(&perp_btc),
    "BTC"
  );
  assert_eq!(
    <PerpsMarketIdentifier as Borrow<str>>::borrow(&perp_btc),
    "BTC"
  );
  assert!(<PerpsMarketIdentifier as PartialEq<&str>>::eq(
    &perp_btc, &"BTC"
  ));
  assert!(<str as PartialEq<PerpsMarketIdentifier>>::eq(
    "BTC", &perp_btc
  ));
  assert!(<&str as PartialEq<PerpsMarketIdentifier>>::eq(
    &"BTC", &perp_btc
  ));

  assert_eq!(Leverage::from(MaxLeverage::new(50)).value(), 50);
  assert!(PerpDexIndex::MAINNET.is_mainnet());
  assert!(!PerpDexIndex::new(1).is_mainnet());
  assert_eq!(
    PerpsMarketIndex::new(3).to_asset_id(PerpDexIndex::MAINNET),
    3
  );
  assert_eq!(
    PerpsMarketIndex::new(3).to_asset_id(PerpDexIndex::new(2)),
    120_003
  );

  let mkt_spot = MarketIdentifier::Spot(pair_107);
  let mkt_perp = MarketIdentifier::Perps(perp_btc.clone());
  let mkt_out = MarketIdentifier::Outcome(outcome_mkt);
  assert_eq!(mkt_spot.to_string(), "@107");
  assert_eq!(mkt_perp.to_string(), "BTC");
  assert_eq!(mkt_out.to_string(), "#420");
  assert_eq!(
    SpotMarketIdentifier::try_from(mkt_spot.clone()).unwrap(),
    spot_mkt_pair
  );
  assert_eq!(
    SpotMarketIdentifier::try_from(mkt_out.clone()).unwrap(),
    spot_mkt_out
  );
  assert_eq!(
    SpotMarketIdentifier::try_from(mkt_perp.clone()).unwrap_err(),
    perp_btc
  );
  assert_eq!(Utf8Bytes::from(mkt_spot).as_str(), "@107");
  assert_eq!(Utf8Bytes::from(mkt_perp).as_str(), "BTC");
  assert_eq!(Utf8Bytes::from(mkt_out).as_str(), "#420");

  // TemplatedText
  let plain = TemplatedText::from("plain text");
  let templ = TemplatedText::from("template:price_target");
  assert!(!plain.is_template());
  assert!(templ.is_template());
  assert_eq!(templ.template_name(), Some("price_target"));

  // TransferDex trait impls
  for (wire, expected) in [
    ("", TransferDex::MainPerp),
    ("spot", TransferDex::Spot),
    ("xyz", TransferDex::Hip3(DexName::from("xyz"))),
  ] {
    assert_eq!(expected.as_ref(), wire);
    assert_eq!(TransferDex::from(wire), expected);
    assert_eq!(TransferDex::from(Utf8Bytes::copy_from_str(wire)), expected);
    assert_eq!(TransferDex::from(wire.to_owned()), expected);
    assert!(<TransferDex as PartialEq<str>>::eq(&expected, wire));
    assert!(<TransferDex as PartialEq<&str>>::eq(&expected, &wire));
    assert!(<str as PartialEq<TransferDex>>::eq(wire, &expected));
    assert!(<&str as PartialEq<TransferDex>>::eq(&wire, &expected));
  }

  // TimeRange
  let t0 = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
  let t1 = Timestamp::from_millisecond(1_700_000_060_000).unwrap();
  let open_r = TimeRange::since(t0);
  assert_eq!(open_r.start_time(), t0);
  assert_eq!(open_r.end_time(), None);
  assert_eq!(TimeRange::from(t0), open_r);
  assert_eq!(TimeRange::from(t0..), open_r);
  assert_eq!(TimeRange::from(t0..=t1), TimeRange::between(t0, t1));

  // PortfolioDataPoint & VaultFollowerUser
  let pt = PortfolioDataPoint::from((t0, Decimal::ONE));
  let parts: (Timestamp, Decimal) = pt.into();
  assert_eq!(parts, (t0, Decimal::ONE));
  assert_eq!(pt.into_parts(), (t0, Decimal::ONE));

  let leader = VaultFollowerUser::Leader;
  let addr = Address::repeat_byte(0xab);
  let follower = VaultFollowerUser::Address(addr);
  assert_eq!(leader.address(), None);
  assert_eq!(follower.address(), Some(&addr));
  assert_eq!(leader.to_string(), "Leader");
  assert_eq!(follower.to_string(), format!("{addr:#x}"));
  assert!("not-an-address".parse::<VaultFollowerUser>().is_err());

  // NonFundingLedgerDelta::Other kind
  let other_delta = NonFundingLedgerDelta::Other(hypercurl_types::UnknownMessage::new(
    "futureDelta",
    hypercurl_types::Bytes::from_static(br#"{"type":"futureDelta"}"#),
  ));
  assert_eq!(other_delta.kind(), "futureDelta");
}

#[test]
fn immutable_slice_explorer_exchange_ws_and_info_request_non_serde() {
  // ImmutableSlice uncovered paths
  let empty = ImmutableSlice::<u32>::from_slice(&[]);
  assert!(empty.is_empty());
  let slice = ImmutableSlice::from_slice(&[1u32, 2, 3]);
  assert_eq!(slice.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
  assert_eq!(
    <ImmutableSlice<u32> as Borrow<[u32]>>::borrow(&slice),
    &[1, 2, 3]
  );
  assert_eq!(
    IntoIterator::into_iter(&slice).copied().collect::<Vec<_>>(),
    vec![1, 2, 3]
  );
  assert_eq!(format!("{slice:?}"), "[1, 2, 3]");
  assert!(<ImmutableSlice<u32> as PartialEq<[u32]>>::eq(
    &slice,
    &[1, 2, 3]
  ));
  let raw_ref: &[u32] = &[1, 2, 3];
  assert!(<ImmutableSlice<u32> as PartialEq<&[u32]>>::eq(
    &slice, &raw_ref
  ));
  let expected_vec = vec![1u32, 2, 3];
  assert!(<ImmutableSlice<u32> as PartialEq<Vec<u32>>>::eq(
    &slice,
    &expected_vec
  ));

  let slice2 = ImmutableSlice::from(vec![1u32, 2, 4].into_boxed_slice());
  let slice3 = ImmutableSlice::from(&[1u32, 2, 3][..]);
  assert_eq!(slice.partial_cmp(&slice2), Some(Ordering::Less));
  assert_eq!(slice.cmp(&slice2), Ordering::Less);
  assert_eq!(hash_of(&slice), hash_of(&slice3));

  // Explorer non-serde paths
  let p = Proposer::from("0x1111111111111111111111111111111111111111".to_owned());
  assert_eq!(p.to_string(), "0x1111111111111111111111111111111111111111");
  assert_eq!(
    <Proposer as AsRef<str>>::as_ref(&p),
    "0x1111111111111111111111111111111111111111"
  );
  assert_eq!(
    <Proposer as Borrow<str>>::borrow(&p),
    "0x1111111111111111111111111111111111111111"
  );
  assert_eq!("ABC".parse::<Proposer>().unwrap().as_str(), "ABC");
  assert!(<Proposer as PartialEq<str>>::eq(
    &p,
    "0x1111111111111111111111111111111111111111"
  ));

  let bd_req = BlockDetailsRequest::from(123u64);
  assert_eq!(bd_req.height(), BlockHeight::new(123));
  assert_eq!(
    ExplorerRequest::block_details(123u64).request_type(),
    "blockDetails"
  );
  assert_eq!(
    ExplorerRequest::tx_details(B256::ZERO).request_type(),
    "txDetails"
  );
  assert_eq!(
    ExplorerRequest::user_details(Address::ZERO).request_type(),
    "userDetails"
  );

  // Exchange non-serde paths
  assert_eq!(
    SignatureChainId::default(),
    SignatureChainId::ARBITRUM_SEPOLIA
  );
  let cid = SignatureChainId::from(42_161u64);
  assert_eq!(u64::from(cid), 42_161u64);
  assert!("0xZZZZ".parse::<SignatureChainId>().is_err());

  let mut sig_bytes = [0u8; 65];
  sig_bytes[64] = 28;
  assert_eq!(Signature::from_bytes(&sig_bytes).v(), 28);
  sig_bytes[64] = 0;
  let sig = Signature::from_bytes(&sig_bytes);
  assert_eq!(sig.v(), 27);

  let unsigned = UnsignedExchangeRequest::new(NoopAction, 1, None, None);
  let signed = unsigned.into_signed(sig);
  assert_eq!(signed.signature(), sig);

  let order_wire = OrderWire::new(
    0,
    true,
    Decimal::ONE,
    Decimal::ONE,
    false,
    OrderType::trigger(true, Decimal::TEN, Tpsl::Tp),
  );
  let cancel_cloid =
    ExchangeAction::CancelByCloid(CancelByCloidAction::new(vec![CancelByCloidWire::new(
      0,
      B128::ZERO,
    )]));
  assert_eq!(cancel_cloid.batch_len(), 1);
  let batch_mod = ExchangeAction::BatchModify(BatchModifyAction::new(vec![ModifyWire::new(
    1u64, order_wire,
  )]));
  assert_eq!(batch_mod.batch_len(), 1);
  assert_eq!(
    ExchangeAction::Order(OrderAction::new(vec![order_wire])).batch_len(),
    1
  );
  assert_eq!(
    ExchangeAction::Cancel(CancelAction::new(vec![CancelWire::new(0, 1)])).batch_len(),
    1
  );
  assert_eq!(ExchangeAction::Noop(NoopAction).batch_len(), 0);

  assert_eq!(ScheduleCancelAction::clear().time(), None);
  assert_eq!(ScheduleCancelAction::at(123).time(), Some(123));
  assert!(CSignerAction::jail_self().is_jail_self());
  assert!(CSignerAction::unjail_self().is_unjail_self());

  let bl_action = BorrowLendAction::new(
    BorrowLendOperation::Supply,
    0,
    Some("1.500".parse().unwrap()),
  );
  assert_eq!(bl_action.amount().unwrap().to_string(), "1.5");

  let ok_resp: ExchangeResponse<ExchangeResponseData> =
    ExchangeResponse::Ok(ExchangeResponseData::Default);
  assert_eq!(ok_resp.into_result(), Ok(ExchangeResponseData::Default));
  let err_resp: ExchangeResponse<ExchangeResponseData> =
    ExchangeResponse::Err(Utf8Bytes::from_static("failed"));
  assert_eq!(
    err_resp.into_result(),
    Err(Utf8Bytes::from_static("failed"))
  );

  // WS non-serde paths
  let addr = Address::repeat_byte(0x33);
  let btc_perp: PerpsMarketIdentifier = "BTC".parse().unwrap();
  let btc: MarketIdentifier = btc_perp.clone().into();
  let uds = UserDexSubscription::with_dex(addr, "xyz");
  assert_eq!(uds.dex(), Some("xyz"));

  let subs = [
    (Subscription::Notification(addr), "notification", Some(addr)),
    (Subscription::WebData3(addr), "webData3", Some(addr)),
    (
      Subscription::TwapStates(uds.clone()),
      "twapStates",
      Some(addr),
    ),
    (
      Subscription::ClearinghouseState(uds.clone()),
      "clearinghouseState",
      Some(addr),
    ),
    (Subscription::OpenOrders(uds), "openOrders", Some(addr)),
    (
      Subscription::Candle(CandleSubscription::new(
        btc.clone(),
        CandleInterval::OneMinute,
      )),
      "candle",
      None,
    ),
    (
      Subscription::L2Book(L2BookSubscription::new(btc.clone())),
      "l2Book",
      None,
    ),
    (Subscription::Trades(btc.clone()), "trades", None),
    (Subscription::OrderUpdates(addr), "orderUpdates", Some(addr)),
    (Subscription::UserEvents(addr), "userEvents", Some(addr)),
    (
      Subscription::UserFills(UserFillsSubscription::new(addr)),
      "userFills",
      Some(addr),
    ),
    (Subscription::UserFundings(addr), "userFundings", Some(addr)),
    (
      Subscription::UserNonFundingLedgerUpdates(addr),
      "userNonFundingLedgerUpdates",
      Some(addr),
    ),
    (
      Subscription::ActiveAssetCtx(btc.clone()),
      "activeAssetCtx",
      None,
    ),
    (
      Subscription::ActiveAssetData(ActiveAssetDataSubscription::new(addr, btc_perp)),
      "activeAssetData",
      Some(addr),
    ),
    (
      Subscription::UserTwapSliceFills(addr),
      "userTwapSliceFills",
      Some(addr),
    ),
    (
      Subscription::UserTwapHistory(addr),
      "userTwapHistory",
      Some(addr),
    ),
    (Subscription::Bbo(btc.clone()), "bbo", None),
    (
      Subscription::SpotState(SpotStateSubscription::new(addr)),
      "spotState",
      Some(addr),
    ),
    (
      Subscription::AllDexsClearinghouseState(addr),
      "allDexsClearinghouseState",
      Some(addr),
    ),
    (Subscription::OutcomeMetaUpdates, "outcomeMetaUpdates", None),
    (Subscription::FastAssetCtxs, "fastAssetCtxs", None),
    (Subscription::L2(L2Subscription::new(btc)), "l2", None),
    (Subscription::Pac, "pac", None),
    (Subscription::Sac, "sac", None),
    (Subscription::AllMids(None), "allMids", None),
    (Subscription::AllDexsAssetCtxs, "allDexsAssetCtxs", None),
    (
      Subscription::UserHistoricalOrders(addr),
      "userHistoricalOrders",
      Some(addr),
    ),
  ];
  for (sub, kind, expected_user) in subs {
    assert_eq!(sub.subscription_type(), kind);
    assert_eq!(sub.user().copied(), expected_user);
  }

  let payload = WsPostPayload::new(7, WsPostRequest::<u32, u32>::Info(42));
  assert_eq!(payload.into_parts(), (7, WsPostRequest::Info(42)));
  let post_resp = WsPostResponse::<u32, u32>::new(7, WsPostResponseBody::Action(99));
  assert_eq!(post_resp.into_parts(), (7, WsPostResponseBody::Action(99)));
  assert_eq!(WsMessage::<u32, u32>::Pong.channel(), "pong");
  assert!(WsRequest::subscribe(Subscription::Pac).is_subscribe());
  assert!(WsRequest::unsubscribe(Subscription::Pac).is_unsubscribe());
  assert!(WsRequest::ping().is_ping());
  assert!(WsRequest::<u32, u32>::post_info(1, 2).is_post());
  assert!(WsRequest::<u32, u32>::post_action(1, 2).is_post());

  // InfoRequest request_type + as_static_json + FrontendOpenOrdersRequest::with_dex
  let t0 = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
  let t1 = Timestamp::from_millisecond(1_700_000_060_000).unwrap();
  let range = TimeRange::between(t0, t1);
  let fe_dex = FrontendOpenOrdersRequest::with_dex(addr, "xyz");
  assert_eq!(fe_dex.dex(), Some("xyz"));
  assert_eq!(
    InfoRequest::AllBorrowLendReserveStates.as_static_json(),
    Some(r#"{"type":"allBorrowLendReserveStates"}"#)
  );

  let info_reqs: [(InfoRequest<'_>, &str); 32] = [
    (
      InfoRequest::ActiveAssetData(ActiveAssetDataRequest::new(addr, "BTC")),
      "activeAssetData",
    ),
    (InfoRequest::SpotDeployState(addr), "spotDeployState"),
    (
      InfoRequest::SpotClearinghouseState(addr),
      "spotClearinghouseState",
    ),
    (
      InfoRequest::SettledOutcome(OutcomeId::new(1)),
      "settledOutcome",
    ),
    (
      InfoRequest::OutcomeDeployerLimits("venue"),
      "outcomeDeployerLimits",
    ),
    (InfoRequest::TokenDetails(B128::ZERO), "tokenDetails"),
    (InfoRequest::IsVip(addr), "isVip"),
    (InfoRequest::L2Book(L2BookRequest::new("BTC")), "l2Book"),
    (
      InfoRequest::CandleSnapshot(CandleSnapshotRequest::new(
        "BTC",
        CandleInterval::OneHour,
        range,
      )),
      "candleSnapshot",
    ),
    (
      InfoRequest::OpenOrders(OpenOrdersRequest::with_dex(addr, "xyz")),
      "openOrders",
    ),
    (
      InfoRequest::FrontendOpenOrders(fe_dex),
      "frontendOpenOrders",
    ),
    (InfoRequest::HistoricalOrders(addr), "historicalOrders"),
    (
      InfoRequest::OrderStatus(OrderStatusRequest::new(
        addr,
        OrderLookupId::Oid(OrderId::new(1)),
      )),
      "orderStatus",
    ),
    (
      InfoRequest::UserFills(UserFillsRequest::new(addr).with_aggregate_by_time(true)),
      "userFills",
    ),
    (
      InfoRequest::UserFillsByTime(
        UserFillsByTimeRequest::new(addr, range)
          .with_aggregate_by_time(true)
          .with_reversed(false),
      ),
      "userFillsByTime",
    ),
    (
      InfoRequest::MaxBuilderFee(MaxBuilderFeeRequest::new(addr, addr)),
      "maxBuilderFee",
    ),
    (
      InfoRequest::VaultDetails(VaultDetailsRequest::with_user(addr, addr)),
      "vaultDetails",
    ),
    (
      InfoRequest::BorrowLendReserveState(TokenIndex::new(0)),
      "borrowLendReserveState",
    ),
    (
      InfoRequest::AllBorrowLendReserveStates,
      "allBorrowLendReserveStates",
    ),
    (
      InfoRequest::ClearinghouseState(ClearinghouseStateRequest::with_dex(addr, "xyz")),
      "clearinghouseState",
    ),
    (
      InfoRequest::FundingHistory(FundingHistoryRequest::new("BTC", range)),
      "fundingHistory",
    ),
    (
      InfoRequest::UserFunding(UserFundingRequest::new(addr, range)),
      "userFunding",
    ),
    (
      InfoRequest::UserNonFundingLedgerUpdates(UserNonFundingLedgerUpdatesRequest::new(
        addr, range,
      )),
      "userNonFundingLedgerUpdates",
    ),
    (InfoRequest::UserTwapSliceFills(addr), "userTwapSliceFills"),
    (InfoRequest::UserRateLimit(addr), "userRateLimit"),
    (InfoRequest::UserRole(addr), "userRole"),
    (InfoRequest::UserFees(addr), "userFees"),
    (InfoRequest::UserAbstraction(addr), "userAbstraction"),
    (InfoRequest::UserDexAbstraction(addr), "userDexAbstraction"),
    (InfoRequest::UserStarState(addr), "userStarState"),
    (InfoRequest::ApprovedBuilders(addr), "approvedBuilders"),
    (InfoRequest::SubAccounts(addr), "subAccounts"),
  ];
  for (req, expected) in info_reqs {
    assert_eq!(req.request_type(), expected);
  }

  assert_eq!(OrderType::limit(Tif::Gtc).unwrap_limit().tif(), Tif::Gtc);
  assert_eq!(HyperliquidChain::Mainnet.as_str(), "Mainnet");
  assert_eq!(ActionTag::new("order").kind_ref(), "order");
  assert_eq!(TxDetailsRequest::new(B256::ZERO).hash(), &B256::ZERO);
  assert_eq!(
    UserDetailsRequest::new(Address::ZERO).user(),
    &Address::ZERO
  );
  let u_resp = ExplorerResponse::<()>::UserDetails(UserDetails::new(ImmutableSlice::new()));
  assert_eq!(u_resp.response_type(), "userDetails");

  // Decimal conversions & arithmetic
  let d = Decimal::try_from("1.50").unwrap();
  assert_eq!(
    Decimal::try_from(Utf8Bytes::from_static("1.50")).unwrap(),
    d
  );
  assert_eq!(Decimal::try_from("1.50".to_owned()).unwrap(), d);
  assert!(d.is_positive() && !d.is_zero() && !d.is_negative());
  assert!((-d).is_negative());
  assert_eq!((-d).abs(), d);
  assert_eq!(d.checked_add(Decimal::ONE), Some(d + Decimal::ONE));
  assert_eq!(d.checked_sub(Decimal::ONE), Some(d - Decimal::ONE));
  assert_eq!(d.checked_mul(Decimal::TEN), Some(Decimal::from(15u8)));
  assert_eq!(Decimal::TEN.checked_div(Decimal::ZERO), None);
  assert_eq!(Decimal::from(1u16), Decimal::from(1i8));
  assert_eq!(Decimal::from(1u32), Decimal::from(1i16));
  assert_eq!(Decimal::from(1u64), Decimal::from(1i32));
  assert_eq!(Decimal::from(1i64), Decimal::ONE);
}

#[cfg(feature = "serde")]
mod serde_coverage {
  use super::*;
  use hypercurl_types::{
    exchange::NullPayload,
    explorer::TxDetails,
    info::{
      HistoricalOrder, ReferrerState, StakingLink, TwapSliceFill, VaultRelationship,
      perps::{
        AssetContext as PerpAssetContext, Meta as PerpMeta, MetaAndAssetContexts as PerpMetaAndCtxs,
      },
      prediction::{
        OutcomeMarketIdentifier, OutcomeTokenIdentifier, QuestionIdentifier, TemplateRole,
      },
      spot::{
        AssetContext as SpotAssetContext, ClearinghouseState as SpotClearinghouseState,
        Meta as SpotMeta, MetaAndAssetContexts as SpotMetaAndCtxs, PairMeta, TokenInfo,
      },
    },
    ws::{WsFastAssetCtxs, WsSac, WsTrade, WsUserFundings, WsUserTwapHistory},
  };
  use serde_json::{Value, json};

  #[test]
  fn account_custom_deserializers_error_paths() {
    let addr = "0x1111111111111111111111111111111111111111";

    // UserRole errors
    for bad in [
      "123",
      r#"{"role":"user","role":"user"}"#,
      r#"{"role":"agent","data":{},"data":{}}"#,
      r#"{"role":"missing","data":{}}"#,
      r#"{"role":"user","data":{}}"#,
      r#"{"role":"vault","data":{}}"#,
      &format!(r#"{{"role":"agent","data":{{"master":"{addr}"}}}}"#),
      &format!(r#"{{"role":"subAccount","data":{{"user":"{addr}"}}}}"#),
      r#"{}"#,
    ] {
      assert!(
        serde_json::from_str::<UserRole>(bad).is_err(),
        "expected err for {bad}"
      );
    }
    let unknown_role = serde_json::from_str::<UserRole>(r#"{"role":"unknownRole"}"#);
    if cfg!(feature = "strict-serde") {
      assert!(unknown_role.is_err());
    } else {
      let role = unknown_role.unwrap();
      assert!(role.is_other());
      assert_eq!(role.role_str(), "unknownRole");
      assert_eq!(role.unwrap_other_ref().name(), "unknownRole");
    }
    assert_eq!(
      serde_json::from_str::<UserRole>(r#"{"role":"user","extra":1}"#).is_err(),
      cfg!(feature = "strict-serde")
    );

    // StakingLink errors
    for bad in [
      "123",
      r#"{"type":"tradingUser","type":"tradingUser"}"#,
      &format!(r#"{{"type":"requested","stakingUser":"{addr}","tradingUser":"{addr}"}}"#),
      &format!(r#"{{"type":"tradingUser","stakingUser":"{addr}","stakingUser":"{addr}"}}"#),
      &format!(r#"{{"type":"stakingUser","tradingUser":"{addr}","tradingUser":"{addr}"}}"#),
      &format!(r#"{{"type":"tradingUser","stakingUser":"{addr}","tradingUser":"{addr}"}}"#),
      &format!(r#"{{"type":"stakingUser","stakingUser":"{addr}","tradingUser":"{addr}"}}"#),
      r#"{}"#,
    ] {
      assert!(
        serde_json::from_str::<StakingLink>(bad).is_err(),
        "expected err for {bad}"
      );
    }
    let unknown_link = serde_json::from_str::<StakingLink>(r#"{"type":"unknownLink"}"#);
    if cfg!(feature = "strict-serde") {
      assert!(unknown_link.is_err());
    } else {
      let link = unknown_link.unwrap();
      assert!(link.is_other());
      assert_eq!(link.unwrap_other_ref().name(), "unknownLink");
    }
    let sl_extra = format!(r#"{{"type":"tradingUser","stakingUser":"{addr}","extra":1}}"#);
    assert_eq!(
      serde_json::from_str::<StakingLink>(&sl_extra).is_err(),
      cfg!(feature = "strict-serde")
    );

    // ReferrerState errors
    for bad in [
      "123",
      r#"{"stage":"disabled","stage":"disabled"}"#,
      r#"{"stage":"ready","data":{},"data":{}}"#,
      r#"{"stage":"ready","data":{"required":"10.0","code":"A","referralStates":[]}}"#,
      r#"{"stage":"ready","data":{"code":"A"}}"#,
      r#"{"stage":"needToCreateCode","data":{}}"#,
      r#"{"stage":"needToTrade","data":{"code":"A","required":"10.0"}}"#,
      r#"{"stage":"needToTrade","data":{}}"#,
      r#"{"stage":"disabled","data":{}}"#,
      r#"{}"#,
    ] {
      assert!(
        serde_json::from_str::<ReferrerState>(bad).is_err(),
        "expected err for {bad}"
      );
    }
    let unknown_stage = serde_json::from_str::<ReferrerState>(r#"{"stage":"unknownStage"}"#);
    if cfg!(feature = "strict-serde") {
      assert!(unknown_stage.is_err());
    } else {
      let stage = unknown_stage.unwrap();
      assert!(stage.is_other());
      assert_eq!(stage.unwrap_other_ref().name(), "unknownStage");
    }
    let rs_extra = r#"{"stage":"disabled","extra":1}"#;
    assert_eq!(
      serde_json::from_str::<ReferrerState>(rs_extra).is_err(),
      cfg!(feature = "strict-serde")
    );
  }

  #[test]
  fn order_status_vault_and_explorer_serde_errors_and_helpers() {
    let addr = "0x1111111111111111111111111111111111111111";
    let hash = "0xd922352fa7994f92f5e60411e1a3000000779f001a040bc0e0698f45b5e8955c";

    // OrderStatusResponse From<HistoricalOrder>, order(), into_order(), and serde errors
    let hist: HistoricalOrder = serde_json::from_value(json!({
      "order": {
        "coin": "BTC",
        "side": "B",
        "limitPx": "95000.0",
        "sz": "1.0",
        "oid": 42,
        "timestamp": 1700000000000u64,
        "triggerCondition": "N/A",
        "isTrigger": false,
        "triggerPx": "0.0",
        "children": [],
        "isPositionTpsl": false,
        "reduceOnly": false,
        "orderType": "Limit",
        "origSz": "1.0",
        "tif": "Gtc",
        "cloid": null
      },
      "status": "filled",
      "statusTimestamp": 1700000000001u64
    }))
    .unwrap();
    let hist_str = serde_json::to_string(&hist).unwrap();
    let resp = OrderStatusResponse::from(hist.clone());
    assert_eq!(resp.order(), Some(&hist));
    assert_eq!(resp.into_order(), Some(hist));

    let dup_order = format!(r#"{{"status":"order","order":{hist_str},"order":{hist_str}}}"#);
    let unexpected_order = format!(r#"{{"status":"unknownOid","order":{hist_str}}}"#);
    for bad in [
      "123",
      r#"{"status":"unknownOid","status":"unknownOid"}"#,
      dup_order.as_str(),
      unexpected_order.as_str(),
      r#"{}"#,
    ] {
      assert!(
        serde_json::from_str::<OrderStatusResponse>(bad).is_err(),
        "expected err for {bad}"
      );
    }
    let unknown_os = serde_json::from_str::<OrderStatusResponse>(r#"{"status":"otherStatus"}"#);
    if cfg!(feature = "strict-serde") {
      assert!(unknown_os.is_err());
    } else {
      let os = unknown_os.unwrap();
      assert!(os.is_other());
      assert_eq!(os.unwrap_other_ref().name(), "otherStatus");
    }
    assert_eq!(
      serde_json::from_str::<OrderStatusResponse>(r#"{"status":"unknownOid","extra":1}"#).is_err(),
      cfg!(feature = "strict-serde")
    );

    // VaultFollowerUser & VaultRelationship errors
    assert!(serde_json::from_str::<VaultFollowerUser>("123").is_err());
    for bad in [
      "123",
      r#"{"type":"normal","type":"normal"}"#,
      r#"{"type":"normal","data":{},"data":{}}"#,
      r#"{"type":"normal","data":{}}"#,
      &format!(r#"{{"type":"parent","data":{{"parentAddress":"{addr}"}}}}"#),
      r#"{"type":"parent","data":{}}"#,
      r#"{"type":"child","data":{"childAddresses":[]}}"#,
      r#"{"type":"child","data":{}}"#,
      r#"{}"#,
    ] {
      assert!(
        serde_json::from_str::<VaultRelationship>(bad).is_err(),
        "expected err for {bad}"
      );
    }
    let unknown_rel = serde_json::from_str::<VaultRelationship>(r#"{"type":"unknownRel"}"#);
    if cfg!(feature = "strict-serde") {
      assert!(unknown_rel.is_err());
    } else {
      let rel = unknown_rel.unwrap();
      assert!(rel.is_other());
      assert_eq!(rel.unwrap_other_ref().name(), "unknownRel");
    }
    assert_eq!(
      serde_json::from_str::<VaultRelationship>(r#"{"type":"normal","extra":1}"#).is_err(),
      cfg!(feature = "strict-serde")
    );

    // ExplorerRequest serde roundtrip & error paths
    let tx_req_json = format!(r#"{{"type":"txDetails","hash":"{hash}"}}"#);
    let user_req_json = format!(r#"{{"type":"userDetails","user":"{addr}"}}"#);
    assert!(serde_json::from_str::<ExplorerRequest>(&tx_req_json).is_ok());
    assert!(serde_json::from_str::<ExplorerRequest>(&user_req_json).is_ok());

    for bad in [
      "123",
      r#"{"type":"blockDetails","type":"blockDetails","height":1}"#,
      r#"{"type":"blockDetails","height":1,"height":2}"#,
      &format!(r#"{{"type":"txDetails","hash":"{hash}","hash":"{hash}"}}"#),
      &format!(r#"{{"type":"userDetails","user":"{addr}","user":"{addr}"}}"#),
      &format!(r#"{{"type":"blockDetails","height":1,"hash":"{hash}"}}"#),
      &format!(r#"{{"type":"txDetails","hash":"{hash}","height":1}}"#),
      &format!(r#"{{"type":"userDetails","user":"{addr}","height":1}}"#),
      r#"{"type":"unknownReq"}"#,
      r#"{}"#,
    ] {
      assert!(
        serde_json::from_str::<ExplorerRequest>(bad).is_err(),
        "expected err for {bad}"
      );
    }
    let req_extra = r#"{"type":"blockDetails","height":1,"extra":true}"#;
    assert_eq!(
      serde_json::from_str::<ExplorerRequest>(req_extra).is_err(),
      cfg!(feature = "strict-serde")
    );

    // ExplorerResponse serde errors, TxDetails::map_action, From<TxDetails>, response_type
    let tx_json = json!({
      "time": 1700000000000u64,
      "user": addr,
      "action": {"type": "cancel"},
      "block": 100,
      "hash": hash,
      "error": null
    });
    let tx: TxDetails<ActionTag> = serde_json::from_value(tx_json.clone()).unwrap();
    let mapped = tx.clone().map_action(|tag| tag.kind_ref().to_owned());
    assert_eq!(mapped.action(), "cancel");
    let tx_resp = ExplorerResponse::from(tx);
    assert_eq!(tx_resp.response_type(), "txDetails");
    let err_resp: ExplorerResponse<ActionTag> =
      serde_json::from_str(r#"{"type":"error","message":"boom"}"#).unwrap();
    assert_eq!(err_resp.response_type(), "error");
    let user_resp: ExplorerResponse<ActionTag> =
      serde_json::from_str(r#"{"type":"userDetails","txs":[]}"#).unwrap();
    assert_eq!(user_resp.response_type(), "userDetails");
    let block_resp: ExplorerResponse<ActionTag> = serde_json::from_value(json!({
      "type": "blockDetails",
      "blockDetails": {
        "height": 1,
        "blockTime": 1700000000000u64,
        "hash": hash,
        "proposer": addr,
        "numTxs": 0,
        "txs": []
      }
    }))
    .unwrap();
    assert_eq!(block_resp.response_type(), "blockDetails");

    for bad in [
      "123".to_owned(),
      r#"{"type":"error","type":"error","message":"a"}"#.to_owned(),
      json!({"type":"blockDetails","blockDetails":null,"txs":[]}).to_string(),
      format!(
        r#"{{"type":"blockDetails","blockDetails":{{"height":1,"blockTime":1,"hash":"{hash}","proposer":"{addr}","numTxs":0,"txs":[]}},"blockDetails":{{"height":1,"blockTime":1,"hash":"{hash}","proposer":"{addr}","numTxs":0,"txs":[]}}}}"#
      ),
      format!(r#"{{"type":"txDetails","tx":{tx_json},"tx":{tx_json}}}"#),
      r#"{"type":"userDetails","txs":[],"txs":[]}"#.to_owned(),
      r#"{"type":"error","message":"a","message":"b"}"#.to_owned(),
      format!(
        r#"{{"type":"blockDetails","blockDetails":{{"height":1,"blockTime":1,"hash":"{hash}","proposer":"{addr}","numTxs":0,"txs":[]}},"message":"x"}}"#
      ),
      format!(r#"{{"type":"txDetails","tx":{tx_json},"message":"x"}}"#),
      r#"{"type":"userDetails","txs":[],"message":"x"}"#.to_owned(),
      r#"{"type":"error","message":"x","txs":[]}"#.to_owned(),
      r#"{"type":"unknownResp"}"#.to_owned(),
      r#"{}"#.to_owned(),
    ] {
      assert!(
        serde_json::from_str::<ExplorerResponse<Value>>(&bad).is_err(),
        "expected err for {bad}"
      );
    }
    assert_eq!(
      serde_json::from_str::<ExplorerResponse<Value>>(
        r#"{"type":"userDetails","txs":[],"extra":1}"#
      )
      .is_err(),
      cfg!(feature = "strict-serde")
    );
  }

  #[test]
  fn ledger_prediction_spot_perps_exchange_and_ws_serde_coverage() {
    let addr = "0x1111111111111111111111111111111111111111";
    let addr2 = "0x2222222222222222222222222222222222222222";
    let hash = "0xd922352fa7994f92f5e60411e1a3000000779f001a040bc0e0698f45b5e8955c";

    // NonFundingLedgerDelta::kind() for all 19 known + Other serialization
    let deltas = [
      ("deposit", r#"{"type":"deposit","usdc":"1.0"}"#),
      (
        "withdraw",
        r#"{"type":"withdraw","usdc":"1.0","nonce":1,"fee":"0.0"}"#,
      ),
      (
        "internalTransfer",
        &format!(
          r#"{{"type":"internalTransfer","usdc":"1.0","user":"{addr}","destination":"{addr2}","fee":"0.0"}}"#
        ),
      ),
      (
        "subAccountTransfer",
        &format!(
          r#"{{"type":"subAccountTransfer","usdc":"1.0","user":"{addr}","destination":"{addr2}"}}"#
        ),
      ),
      (
        "accountClassTransfer",
        r#"{"type":"accountClassTransfer","usdc":"1.0","toPerp":true}"#,
      ),
      (
        "spotTransfer",
        &format!(
          r#"{{"type":"spotTransfer","token":"USDC","amount":"1.0","usdcValue":"1.0","user":"{addr}","destination":"{addr2}","fee":"0.0","nativeTokenFee":"0.0","nonce":null,"feeToken":""}}"#
        ),
      ),
      (
        "send",
        &format!(
          r#"{{"type":"send","user":"{addr}","destination":"{addr2}","sourceDex":"","destinationDex":"spot","token":"USDC","amount":"1.0","usdcValue":"1.0","fee":"0.0","nativeTokenFee":"0.0","nonce":1,"feeToken":""}}"#
        ),
      ),
      (
        "spotGenesis",
        r#"{"type":"spotGenesis","token":"PURR","amount":"1.0"}"#,
      ),
      (
        "cStakingTransfer",
        r#"{"type":"cStakingTransfer","token":"HYPE","amount":"1.0","isDeposit":true}"#,
      ),
      (
        "deployGasAuction",
        r#"{"type":"deployGasAuction","token":"HYPE","amount":"1.0"}"#,
      ),
      (
        "rewardsClaim",
        r#"{"type":"rewardsClaim","amount":"1.0","token":""}"#,
      ),
      (
        "liquidation",
        r#"{"type":"liquidation","liquidatedNtlPos":"1.0","accountValue":"1.0","leverageType":"Cross","liquidatedPositions":[]}"#,
      ),
      (
        "vaultCreate",
        &format!(r#"{{"type":"vaultCreate","vault":"{addr}","usdc":"1.0","fee":"0.0"}}"#),
      ),
      (
        "vaultDeposit",
        &format!(r#"{{"type":"vaultDeposit","vault":"{addr}","usdc":"1.0"}}"#),
      ),
      (
        "vaultDistribution",
        &format!(r#"{{"type":"vaultDistribution","vault":"{addr}","usdc":"1.0"}}"#),
      ),
      (
        "vaultWithdraw",
        &format!(
          r#"{{"type":"vaultWithdraw","vault":"{addr}","user":"{addr2}","requestedUsd":"1.0","commission":"0.0","closingCost":"0.0","basis":"1.0","netWithdrawnUsd":"1.0"}}"#
        ),
      ),
      (
        "vaultLeaderCommission",
        &format!(r#"{{"type":"vaultLeaderCommission","user":"{addr}","usdc":"1.0"}}"#),
      ),
      (
        "activateDexAbstraction",
        r#"{"type":"activateDexAbstraction","dex":"xyz","token":"USDC","amount":"1.0"}"#,
      ),
      (
        "borrowLend",
        r#"{"type":"borrowLend","token":"USDC","operation":"supply","amount":"1.0","interestAmount":"0.0"}"#,
      ),
    ];
    for (expected, raw) in deltas {
      let delta: NonFundingLedgerDelta = serde_json::from_str(raw).unwrap();
      assert_eq!(delta.kind(), expected);
    }
    let other_delta = NonFundingLedgerDelta::Other(hypercurl_types::UnknownMessage::new(
      "futureType",
      hypercurl_types::Bytes::from_static(br#"{"type":"futureType"}"#),
    ));
    assert_eq!(
      serde_json::to_string(&other_delta).unwrap(),
      r#"{"type":"futureType"}"#
    );
    assert!(serde_json::from_str::<TransferDex>("123").is_err());

    // Market/Outcome/Spot/SignatureChainId/NullPayload/QuestionIdentifier visitor error paths
    assert!(serde_json::from_str::<MarketIdentifier>("123").is_err());
    assert!(serde_json::from_str::<SpotMarketIdentifier>("123").is_err());
    assert!(serde_json::from_str::<OutcomeMarketIdentifier>("123").is_err());
    assert!(serde_json::from_str::<OutcomeMarketIdentifier>(r##""#420""##).is_ok());
    assert!(serde_json::from_str::<OutcomeTokenIdentifier>("123").is_err());
    assert!(serde_json::from_str::<OutcomeTokenIdentifier>(r#""+421""#).is_ok());
    assert!(serde_json::from_str::<OutcomeBalanceIdentifier>("123").is_err());
    assert!(serde_json::from_str::<SignatureChainId>("123").is_err());
    assert!(serde_json::from_str::<NullPayload>("123").is_err());
    assert!(serde_json::from_str::<QuestionIdentifier>("123").is_err());
    assert!(serde_json::from_str::<QuestionIdentifier>(r#"{"badKey":1}"#).is_err());

    // TemplateRole::standalone_outcome
    let role_sa: TemplateRole =
      serde_json::from_str(r#"{"standaloneOutcome":{"sideNames":["Yes","No"]}}"#).unwrap();
    assert!(role_sa.standalone_outcome().is_some());
    let role_q: TemplateRole = serde_json::from_str(r#""question""#).unwrap();
    assert!(role_q.standalone_outcome().is_none());

    // Spot Meta, TokenInfo, MetaAndAssetContexts, ClearinghouseState helpers
    let spot_meta: SpotMeta = serde_json::from_value(json!({
      "universe": [{
        "tokens": [0, 1],
        "name": "PURR/USDC",
        "index": 0,
        "isCanonical": true
      }],
      "tokens": [{
        "name": "USDC",
        "szDecimals": 8,
        "weiDecimals": 8,
        "index": 0,
        "tokenId": "0x00000000000000000000000000000000",
        "isCanonical": true,
        "deployerTradingFeeShare": "0.0"
      }]
    }))
    .unwrap();
    let tok = &spot_meta.tokens_ref()[0];
    assert_eq!(tok.name_ref(), "USDC");
    assert_eq!(tok.sz_decimals().value(), 8);
    assert_eq!(tok.wei_decimals().value(), 8);
    let tokens: ImmutableSlice<TokenInfo> = spot_meta.clone().into();
    assert_eq!(tokens.len(), 1);
    let pairs: ImmutableSlice<PairMeta> = spot_meta.clone().into();
    assert_eq!(pairs.len(), 1);
    let (u, t): (ImmutableSlice<PairMeta>, ImmutableSlice<TokenInfo>) =
      spot_meta.clone().into_parts();
    assert_eq!((u.len(), t.len()), (1, 1));

    let spot_mctx: SpotMetaAndCtxs = serde_json::from_value(json!([
      serde_json::to_value(&spot_meta).unwrap(),
      [{
        "prevDayPx": "1.0",
        "dayNtlVlm": "10.0",
        "markPx": "1.0",
        "circulatingSupply": "100.0",
        "coin": "PURR/USDC",
        "totalSupply": "100.0",
        "dayBaseVlm": "10.0"
      }]
    ]))
    .unwrap();
    let m: SpotMeta = spot_mctx.clone().into();
    assert_eq!(m.tokens_ref().len(), 1);
    let c: ImmutableSlice<SpotAssetContext> = spot_mctx.clone().into();
    assert_eq!(c.len(), 1);
    let (m2, c2) = spot_mctx.into_parts();
    assert_eq!((m2.universe_ref().len(), c2.len()), (1, 1));

    let spot_state: SpotClearinghouseState = serde_json::from_str(r#"{"balances":[]}"#).unwrap();
    assert!(spot_state.token_to_portfolio_supply_ratio_ref().is_empty());
    assert!(
      spot_state
        .token_to_available_after_maintenance_ref()
        .is_empty()
    );

    // Perps Meta & MetaAndAssetContexts conversions
    let perp_meta: PerpMeta = serde_json::from_value(json!({
      "universe": [],
      "marginTables": [],
      "collateralToken": 0
    }))
    .unwrap();
    let (u, mt, ct) = perp_meta.clone().into_parts();
    assert_eq!((u.len(), mt.len(), ct.value()), (0, 0, 0));
    let perp_mctx: PerpMetaAndCtxs = serde_json::from_value(json!([
      serde_json::to_value(&perp_meta).unwrap(),
      [{
        "prevDayPx": "100.0",
        "dayNtlVlm": "1000.0",
        "markPx": "101.0",
        "funding": "0.0001",
        "openInterest": "50.0",
        "oraclePx": "100.5",
        "dayBaseVlm": "10.0"
      }]
    ]))
    .unwrap();
    let pm: PerpMeta = perp_mctx.clone().into();
    assert_eq!(pm.collateral_token().value(), 0);
    let pc: ImmutableSlice<PerpAssetContext> = perp_mctx.clone().into();
    assert_eq!(pc.len(), 1);
    let (pm2, pc2) = perp_mctx.into_parts();
    assert_eq!((pm2.universe().len(), pc2.len()), (0, 1));

    // TwapSliceFill::into_parts
    let twap_fill: TwapSliceFill = serde_json::from_value(json!({
      "fill": {
        "coin": "BTC",
        "px": "95000.0",
        "sz": "0.1",
        "side": "B",
        "time": 1700000000000u64,
        "startPosition": "0.0",
        "dir": "Open Long",
        "closedPnl": "0.0",
        "hash": hash,
        "oid": 1,
        "crossed": true,
        "fee": "0.01",
        "tid": 9,
        "feeToken": "USDC"
      },
      "twapId": 77
    }))
    .unwrap();
    let (f, tid) = twap_fill.into_parts();
    assert_eq!((f.tid().value(), tid.value()), (9, 77));

    assert!(matches!(
      serde_json::from_str::<ExchangeResponse>(r#"{"response":"x","status":"err"}"#).unwrap(),
      ExchangeResponse::Err(message) if message == "x"
    ));

    // ExchangeResponse serde errors
    for bad in [
      "123",
      r#"{"status":"ok","status":"ok","response":{"type":"default"}}"#,
      r#"{"status":"ok","response":{"type":"default"},"response":{"type":"default"}}"#,
      r#"{"status":"err","response":"a","response":"b"}"#,
      r#"{"status":"weird","response":"x"}"#,
      r#"{"response":"x","status":"err","status":"err"}"#,
      r#"{"status":"weird"}"#,
      r#"{}"#,
    ] {
      assert!(
        serde_json::from_str::<ExchangeResponse>(bad).is_err(),
        "expected err for {bad}"
      );
    }
    let er_extra = r#"{"status":"err","response":"bad","extra":1}"#;
    assert_eq!(
      serde_json::from_str::<ExchangeResponse>(er_extra).is_err(),
      cfg!(feature = "strict-serde")
    );

    // InfoRequest optional fields serialization (endTime, nSigFigs, mantissa, dex, aggregateByTime, reversed)
    let t0 = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
    let t1 = Timestamp::from_millisecond(1_700_000_060_000).unwrap();
    let range = TimeRange::between(t0, t1);
    let addr_val: Address = addr.parse().unwrap();
    for req in [
      InfoRequest::FundingHistory(FundingHistoryRequest::new("BTC", range)),
      InfoRequest::L2Book(
        L2BookRequest::new("BTC")
          .with_n_sig_figs(5)
          .with_mantissa(2),
      ),
      InfoRequest::OpenOrders(OpenOrdersRequest::with_dex(addr_val, "xyz")),
      InfoRequest::FrontendOpenOrders(FrontendOpenOrdersRequest::with_dex(addr_val, "xyz")),
      InfoRequest::UserFills(UserFillsRequest::new(addr_val).with_aggregate_by_time(true)),
      InfoRequest::UserFillsByTime(
        UserFillsByTimeRequest::new(addr_val, range)
          .with_aggregate_by_time(true)
          .with_reversed(true),
      ),
    ] {
      assert!(serde_json::to_string(&req).unwrap().starts_with('{'));
    }

    // WS serde paths: WsRequest Deserialize, WsTrade::seller, WsFastAssetCtxs/WsSac/WsMessage expecting, WsUserFundings/WsUserTwapHistory::is_snapshot
    let req_sub: WsRequest<Value, Value> =
      serde_json::from_str(r#"{"method":"subscribe","subscription":{"type":"pac"}}"#).unwrap();
    assert!(req_sub.is_subscribe());
    let req_unsub: WsRequest<Value, Value> =
      serde_json::from_str(r#"{"method":"unsubscribe","subscription":{"type":"sac"}}"#).unwrap();
    assert!(req_unsub.is_unsubscribe());
    let req_ping: WsRequest<Value, Value> = serde_json::from_str(r#"{"method":"ping"}"#).unwrap();
    assert!(req_ping.is_ping());
    let req_post: WsRequest<Value, Value> = serde_json::from_str(
      r#"{"method":"post","id":1,"request":{"type":"info","payload":{"type":"allMids"}}}"#,
    )
    .unwrap();
    assert!(req_post.is_post());

    let trade: WsTrade = serde_json::from_value(json!({
      "coin": "BTC",
      "side": "B",
      "px": "95000.0",
      "sz": "0.5",
      "hash": hash,
      "time": 1700000000000u64,
      "tid": 123,
      "users": [addr, addr2]
    }))
    .unwrap();
    assert_eq!(trade.seller(), addr2.parse::<Address>().unwrap());

    assert!(serde_json::from_str::<WsFastAssetCtxs>("123").is_err());
    assert!(serde_json::from_str::<WsSac>("123").is_err());
    assert!(serde_json::from_str::<WsMessage<Value, Value>>("123").is_err());

    let uf: WsUserFundings = serde_json::from_value(json!({
      "isSnapshot": true,
      "user": addr,
      "fundings": []
    }))
    .unwrap();
    assert!(uf.is_snapshot());
    let uth: WsUserTwapHistory = serde_json::from_value(json!({
      "isSnapshot": false,
      "user": addr,
      "history": []
    }))
    .unwrap();
    assert!(!uth.is_snapshot());
  }
}
