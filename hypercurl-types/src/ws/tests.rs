use alloy_primitives::address;
use jiff::Timestamp;
use serde_json::{Value, from_str, to_string, to_value};

use super::*;
use crate::{
  Decimal,
  info::{CandleInterval, InfoRequest, MarketIdentifier, OrderSide, perps::PerpsMarketIdentifier},
};

type JsonWsMessage = WsMessage<Value, Value>;

fn roundtrip_ws_message(json: &str) -> JsonWsMessage {
  let msg: JsonWsMessage = from_str(json).unwrap_or_else(|err| {
    panic!("failed to deserialize WsMessage:\nerror: {err}\njson: {json}");
  });
  let encoded = to_string(&msg).expect("serialize WsMessage");
  let decoded: JsonWsMessage = from_str(&encoded).unwrap_or_else(|err| {
    panic!("failed to round-trip WsMessage:\nerror: {err}\nencoded: {encoded}");
  });
  assert_eq!(msg, decoded, "round-trip mismatch for {encoded}");
  msg
}

#[test]
fn patch_field_tri_state_roundtrip_and_apply() {
  #[derive(Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
  struct Sample {
    #[serde(default, skip_serializing_if = "PatchField::is_unchanged")]
    v: PatchField<u64>,
  }

  let omitted: Sample = from_str("{}").unwrap();
  assert_eq!(omitted.v, PatchField::Unchanged);
  assert_eq!(to_string(&omitted).unwrap(), "{}");

  let cleared: Sample = from_str(r#"{"v":null}"#).unwrap();
  assert_eq!(cleared.v, PatchField::Clear);
  assert_eq!(to_string(&cleared).unwrap(), r#"{"v":null}"#);

  let set: Sample = from_str(r#"{"v":42}"#).unwrap();
  assert_eq!(set.v, PatchField::Set(42));
  assert_eq!(set.v.as_set(), Some(&42));
  assert_eq!(to_string(&set).unwrap(), r#"{"v":42}"#);

  let mut slot = Some(7u64);
  PatchField::Unchanged.apply_to(&mut slot);
  assert_eq!(slot, Some(7));
  PatchField::Set(99).apply_ref_to(&mut slot);
  assert_eq!(slot, Some(99));
  PatchField::<u64>::Clear.apply_to(&mut slot);
  assert_eq!(slot, None);
}

#[test]
fn subscription_canonicalize_user_and_expected_channel() {
  let user = address!("0x010461c14e146ac35fe42271bdc1134ee31c703a");

  let btc_perp: PerpsMarketIdentifier = "BTC".parse().unwrap();
  let btc = MarketIdentifier::from(btc_perp);
  let spot_hype: MarketIdentifier = from_str(r#""@107""#).unwrap();

  let sub_l2_book_client = Subscription::l2_book(btc.clone());
  let sub_l2_book_server: Subscription =
    from_str(r#"{"type":"l2Book","coin":"BTC","nSigFigs":null,"mantissa":null,"fast":false}"#)
      .unwrap();
  assert_eq!(
    sub_l2_book_client.canonicalize(),
    sub_l2_book_server.canonicalize()
  );
  assert_eq!(sub_l2_book_client.user(), None);
  assert_eq!(sub_l2_book_client.expected_channel(), "l2Book");

  let sub_l2_client = Subscription::l2(btc.clone());
  let sub_l2_server: Subscription =
    from_str(r#"{"type":"l2","c":"BTC","s":null,"m":null}"#).unwrap();
  assert_eq!(sub_l2_client.canonicalize(), sub_l2_server.canonicalize());
  assert_eq!(sub_l2_client.expected_channel(), "l2");

  let sub_fills_client = Subscription::user_fills(user);
  let sub_fills_server: Subscription = from_str(
    r#"{"type":"userFills","user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","aggregateByTime":false}"#,
  )
  .unwrap();
  assert_eq!(
    sub_fills_client.canonicalize(),
    sub_fills_server.canonicalize()
  );
  assert_eq!(sub_fills_client.user(), Some(&user));

  let sub_orders_client = Subscription::open_orders(user);
  let sub_orders_server: Subscription = from_str(
    r#"{"type":"openOrders","dex":"","user":"0x010461c14e146ac35fe42271bdc1134ee31c703a"}"#,
  )
  .unwrap();
  assert_eq!(
    sub_orders_client.canonicalize(),
    sub_orders_server.canonicalize()
  );

  let sub_ch_client = Subscription::clearinghouse_state(user);
  let sub_ch_server: Subscription = from_str(
    r#"{"type":"clearinghouseState","dex":"","user":"0x010461c14e146ac35fe42271bdc1134ee31c703a"}"#,
  )
  .unwrap();
  assert_eq!(sub_ch_client.canonicalize(), sub_ch_server.canonicalize());

  let sub_twap_client = Subscription::twap_states(user);
  let sub_twap_server: Subscription = from_str(
    r#"{"type":"twapStates","dex":"","user":"0x010461c14e146ac35fe42271bdc1134ee31c703a"}"#,
  )
  .unwrap();
  assert_eq!(
    sub_twap_client.canonicalize(),
    sub_twap_server.canonicalize()
  );

  let sub_spot_client = Subscription::spot_state(user);
  let sub_spot_server: Subscription = from_str(
    r#"{"type":"spotState","user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","ignorePortfolioMargin":false}"#,
  )
  .unwrap();
  assert_eq!(
    sub_spot_client.canonicalize(),
    sub_spot_server.canonicalize()
  );

  let sub_mids_client = Subscription::all_mids();
  let sub_mids_empty_dex = Subscription::AllMids(Some("".into()));
  assert_eq!(
    sub_mids_client.canonicalize(),
    sub_mids_empty_dex.canonicalize()
  );

  assert_eq!(Subscription::UserEvents(user).expected_channel(), "user");
  assert_eq!(Subscription::UserEvents(user).unwrap_user_events(), user);
  assert_eq!(
    Subscription::active_asset_ctx(btc).expected_channel(),
    "activeAssetCtx"
  );
  assert_eq!(
    Subscription::active_asset_ctx(spot_hype).expected_channel(),
    "activeSpotAssetCtx"
  );
}

#[test]
fn all_subscription_variants_roundtrip() {
  let user = address!("0xdfc24b077bc1425ad1dea75bcb6f8158e10df303");
  let btc_perp: PerpsMarketIdentifier = "BTC".parse().unwrap();
  let btc = MarketIdentifier::from(btc_perp.clone());

  let subs = [
    Subscription::Notification(user),
    Subscription::WebData3(user),
    Subscription::twap_states(user),
    Subscription::clearinghouse_state(user),
    Subscription::open_orders(user),
    Subscription::candle(btc.clone(), CandleInterval::OneMinute),
    Subscription::L2Book(
      L2BookSubscription::new(btc.clone())
        .with_n_sig_figs(5)
        .with_mantissa(2)
        .with_fast(true),
    ),
    Subscription::trades(btc.clone()),
    Subscription::OrderUpdates(user),
    Subscription::UserEvents(user),
    Subscription::UserFills(UserFillsSubscription::new(user).with_aggregate_by_time(true)),
    Subscription::UserFundings(user),
    Subscription::UserNonFundingLedgerUpdates(user),
    Subscription::active_asset_ctx(btc.clone()),
    Subscription::active_asset_data(user, btc_perp),
    Subscription::UserTwapSliceFills(user),
    Subscription::UserTwapHistory(user),
    Subscription::bbo(btc.clone()),
    Subscription::SpotState(SpotStateSubscription::new(user).with_ignore_portfolio_margin(true)),
    Subscription::AllDexsClearinghouseState(user),
    Subscription::OutcomeMetaUpdates,
    Subscription::FastAssetCtxs,
    Subscription::L2(L2Subscription::new(btc).with_n_sig_figs(4)),
    Subscription::Pac,
    Subscription::Sac,
    Subscription::AllMids(Some("xyz".into())),
    Subscription::AllDexsAssetCtxs,
    Subscription::UserHistoricalOrders(user),
  ];

  assert_eq!(subs.len(), 28);
  for sub in subs {
    let encoded = to_string(&sub).unwrap();
    let decoded: Subscription = from_str(&encoded).unwrap();
    assert_eq!(sub, decoded, "subscription round-trip failed for {encoded}");
  }
}

#[test]
fn ws_requests_serialize_to_expected_wire_format() {
  assert_eq!(to_string(&WsRequest::ping()).unwrap(), PING_REQUEST_BODY);

  let sub_req = WsRequest::subscribe(Subscription::FastAssetCtxs);
  assert_eq!(
    to_value(&sub_req).unwrap(),
    serde_json::json!({
      "method": "subscribe",
      "subscription": { "type": "fastAssetCtxs" }
    })
  );

  let unsub_req = WsRequest::unsubscribe(Subscription::Pac);
  assert_eq!(
    to_value(&unsub_req).unwrap(),
    serde_json::json!({
      "method": "unsubscribe",
      "subscription": { "type": "pac" }
    })
  );

  let post_info: WsRequest<InfoRequest<'static>, ()> =
    WsRequest::post_info(7, InfoRequest::AllMids(None));
  assert_eq!(
    to_value(&post_info).unwrap(),
    serde_json::json!({
      "method": "post",
      "id": 7,
      "request": {
        "type": "info",
        "payload": { "type": "allMids" }
      }
    })
  );

  let post_action: WsRequest<(), Value> =
    WsRequest::post_action(99, serde_json::json!({"nonce": 1}));
  assert_eq!(
    to_value(&post_action).unwrap(),
    serde_json::json!({
      "method": "post",
      "id": 99,
      "request": {
        "type": "action",
        "payload": { "nonce": 1 }
      }
    })
  );
}

#[test]
fn control_and_post_messages_roundtrip() {
  let pong = roundtrip_ws_message(r#"{"channel":"pong"}"#);
  assert!(pong.is_pong());
  assert_eq!(to_string(&pong).unwrap(), r#"{"channel":"pong"}"#);

  let pong_with_null: JsonWsMessage = from_str(r#"{"channel":"pong","data":null}"#).unwrap();
  assert!(pong_with_null.is_pong());

  let sub_ack = roundtrip_ws_message(
    r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"l2","c":"BTC","s":null,"m":null}}}"#,
  );
  let ack = sub_ack.unwrap_subscription_response();
  assert_eq!(ack.method(), SubscriptionMethod::Subscribe);
  assert!(ack.subscription().is_l2());

  let unsub_ack = roundtrip_ws_message(
    r#"{"channel":"subscriptionResponse","data":{"method":"unsubscribe","subscription":{"type":"bbo","coin":"ETH"}}}"#,
  );
  assert_eq!(
    unsub_ack.unwrap_subscription_response().method(),
    SubscriptionMethod::Unsubscribe
  );

  let err_msg = roundtrip_ws_message(
    r#"{"channel":"error","data":"Invalid subscription: {\"type\":\"webData2\"}"}"#,
  );
  assert_eq!(
    err_msg.unwrap_error().as_str(),
    "Invalid subscription: {\"type\":\"webData2\"}"
  );

  let post_info = roundtrip_ws_message(
    r#"{"channel":"post","data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":{"BTC":"46039.5"}}}}}"#,
  );
  let post = post_info.unwrap_post();
  assert_eq!(post.id(), 1);
  assert_eq!(post.response().unwrap_info_ref().kind(), "allMids");

  let post_action = roundtrip_ws_message(
    r#"{"channel":"post","data":{"id":99,"response":{"type":"action","payload":{"status":"err","response":"Unable to recover signer."}}}}"#,
  );
  assert_eq!(post_action.unwrap_post().id(), 99);

  let post_err = roundtrip_ws_message(
    r#"{"channel":"post","data":{"id":42,"response":{"type":"error","payload":"Rate limited"}}}"#,
  );
  assert_eq!(
    post_err
      .unwrap_post()
      .response()
      .unwrap_error_ref()
      .as_str(),
    "Rate limited"
  );
}

#[test]
fn market_data_channels_roundtrip() {
  let mids = roundtrip_ws_message(
    r#"{"channel":"allMids","data":{"mids":{"BTC":"46039.5","@107":"62.096"}}}"#,
  );
  assert_eq!(mids.unwrap_all_mids().mids().len(), 2);

  let bbo = roundtrip_ws_message(
    r#"{"channel":"bbo","data":{"coin":"BTC","time":1796566881978,"bbo":[{"px":"46039.0","sz":"19.10496","n":76},null]}}"#,
  );
  let bbo = bbo.unwrap_bbo();
  assert!(bbo.best_bid().is_some());
  assert!(bbo.best_ask().is_none());

  let l2_book = roundtrip_ws_message(
    r#"{"channel":"l2Book","data":{"coin":"BTC","time":1796566881978,"levels":[[{"px":"46039.0","sz":"19.1","n":5}],[{"px":"46040.0","sz":"1.0","n":1}]]}}"#,
  );
  assert_eq!(l2_book.unwrap_l2_book().bids().len(), 1);

  let l2_snap = roundtrip_ws_message(
    r#"{"channel":"l2","data":{"s":{"coin":"BTC","time":1796567054599,"levels":[[{"px":"45981.0","sz":"0.002","n":1}],[{"px":"45982.0","sz":"15.97699","n":58}]]}}}"#,
  );
  assert!(l2_snap.unwrap_l2().is_snapshot());

  let l2_u = roundtrip_ws_message(
    r#"{"channel":"l2","data":{"u":{"c":"BTC","t":1796567055000,"l":[[{"p":"45980.0","s":"1.5"}],[]],"r":[[0],[]]}}}"#,
  );
  let diff = l2_u.unwrap_l2().unwrap_uncompressed_diff();
  assert_eq!(diff.bid_updates().len(), 1);
  assert_eq!(diff.removed_bids(), &[0]);

  let l2_c = roundtrip_ws_message(r#"{"channel":"l2","data":{"c":"eJztwQEBAAAAgiD/r25IQAE="}}"#);
  assert!(l2_c.unwrap_l2().is_compressed_diff());

  let trades = roundtrip_ws_message(
    r#"{"channel":"trades","data":[{"coin":"BTC","side":"B","px":"46040.0","sz":"0.1","hash":"0x5029a68a9d7bdbd151a3044a5f224802055f0070387efaa3f3f251dd5c7fb5bb","time":1796566881978,"tid":3315633771949,"users":["0x010461c14e146ac35fe42271bdc1134ee31c703a","0xdfc24b077bc1425ad1dea75bcb6f8158e10df303"]}]}"#,
  );
  let trades = trades.unwrap_trades();
  assert_eq!(trades.len(), 1);
  assert_eq!(trades[0].side(), &OrderSide::Bid);
  assert_eq!(
    trades[0].buyer(),
    address!("0x010461c14e146ac35fe42271bdc1134ee31c703a")
  );

  let candle = roundtrip_ws_message(
    r#"{"channel":"candle","data":{"t":1796566860000,"T":1796566919999,"s":"BTC","i":"1m","o":"46034.0","c":"46040.0","h":"46077.0","l":"46013.0","v":"160.70531","n":748}}"#,
  );
  assert_eq!(candle.unwrap_candle().num_trades(), 748);

  let actx = roundtrip_ws_message(
    r#"{"channel":"activeAssetCtx","data":{"coin":"BTC","ctx":{"funding":"0.0000125","openInterest":"51600.55682","prevDayPx":"43579.0","dayNtlVlm":"4690588860.1738357544","premium":"0.0001890059","oraclePx":"46030.3","markPx":"46027.0","midPx":"46039.5","impactPxs":["46039.0","46040.0"],"dayBaseVlm":"106374.38278"}}}"#,
  );
  assert_eq!(actx.unwrap_active_asset_ctx().coin().as_str(), "BTC");

  let sctx = roundtrip_ws_message(
    r#"{"channel":"activeSpotAssetCtx","data":{"coin":"@107","ctx":{"prevDayPx":"58.435","dayNtlVlm":"139423343.181599915","markPx":"62.093","midPx":"62.096","circulatingSupply":"300682956.3461465836","coin":"@107","totalSupply":"998597448.2411614656","dayBaseVlm":"2327783.339999998"}}}"#,
  );
  assert!(sctx.unwrap_active_spot_asset_ctx().coin().is_spot());

  let all_dexs = roundtrip_ws_message(
    r#"{"channel":"allDexsAssetCtxs","data":{"ctxs":[["",[{"funding":"0.0000125","openInterest":"51600.5","prevDayPx":"43579.0","dayNtlVlm":"100.0","premium":null,"oraclePx":"46030.3","markPx":"46027.0","midPx":null,"impactPxs":null,"dayBaseVlm":"10.0"}]]]}}"#,
  );
  assert_eq!(all_dexs.unwrap_all_dexs_asset_ctxs().ctxs().len(), 1);

  assert!(
    roundtrip_ws_message(r#"{"channel":"fastAssetCtxs","data":"eJztwQ=="}"#).is_fast_asset_ctxs()
  );
  assert!(roundtrip_ws_message(r#"{"channel":"pac","data":"eJztwQ=="}"#).is_pac());
  assert!(roundtrip_ws_message(r#"{"channel":"sac","data":"eJztwQ=="}"#).is_sac());

  let outcomes = roundtrip_ws_message(
    r#"{"channel":"outcomeMetaUpdates","data":[{"outcomeCreated":{"outcome":61213,"name":"template:binaryPrice","description":"perp:BTC","sideSpecs":[{"name":"template:Yes"},{"name":"template:No"}],"quoteToken":"USDC","venue":"fox"}},{"outcomeSettled":61213},{"questionUpdated":{"question":7,"name":"Q","description":"D","fallbackOutcome":61213,"namedOutcomes":[61213],"settledNamedOutcomes":[]}},{"questionSettled":7}]}"#,
  );
  assert_eq!(outcomes.unwrap_outcome_meta_updates().len(), 4);
}

#[test]
fn decoded_compressed_diff_payloads_roundtrip() {
  let fast_json = r#"{"BTC":{"markPx":"46027.0","midPx":"46039.5"},"ETH":{"midPx":null},"SOL":{"markPx":"140.2"}}"#;
  let fast: WsFastAssetCtxs = from_str(fast_json).unwrap();
  assert_eq!(fast.len(), 3);
  assert_eq!(
    fast[0].ctx().mid_px(),
    PatchField::Set("46039.5".parse::<Decimal>().unwrap())
  );
  assert_eq!(fast[1].ctx().mid_px(), PatchField::Clear);
  assert_eq!(fast[2].ctx().mid_px(), PatchField::Unchanged);
  let fast_rt: WsFastAssetCtxs = from_str(&to_string(&fast).unwrap()).unwrap();
  assert_eq!(fast, fast_rt);

  let pac_json =
    r#"[["",[{},{"markPx":"46028.0","midPx":null,"impactPxs":["46027.0","46029.0"]}]]]"#;
  let pac: WsPac = from_str(pac_json).unwrap();
  assert_eq!(pac.len(), 1);
  assert!(pac[0].ctxs()[0].is_empty());
  assert_eq!(pac[0].ctxs()[1].mid_px(), PatchField::Clear);
  assert!(pac[0].ctxs()[1].impact_pxs().is_set());
  let pac_rt: WsPac = from_str(&to_string(&pac).unwrap()).unwrap();
  assert_eq!(pac, pac_rt);

  let sac_json = r#"{"@107":{"markPx":"62.1","midPx":null},"PURR/USDC":{"dayNtlVlm":"500.0"}}"#;
  let sac: WsSac = from_str(sac_json).unwrap();
  assert_eq!(sac.len(), 2);
  assert_eq!(sac[0].ctx().mid_px(), PatchField::Clear);
  assert_eq!(sac[1].ctx().mid_px(), PatchField::Unchanged);
  let sac_rt: WsSac = from_str(&to_string(&sac).unwrap()).unwrap();
  assert_eq!(sac, sac_rt);
}

#[test]
fn user_channels_roundtrip() {
  let notif =
    roundtrip_ws_message(r#"{"channel":"notification","data":{"notification":"Order filled"}}"#);
  assert_eq!(notif.unwrap_notification().notification(), "Order filled");

  let web3 = roundtrip_ws_message(
    r#"{"channel":"webData3","data":{"userState":{"agentAddress":null,"agentValidUntil":null,"cumLedger":"3683591.74","serverTime":1796566882586,"isVault":true,"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303"},"perpDexStates":[{"totalVaultEquity":"139583887.63","perpsAtOpenInterestCap":["CANTO"],"leadingVaults":[{"address":"0x010461c14e146ac35fe42271bdc1134ee31c703a","name":"HLP Strategy A"}]},{"totalVaultEquity":"0.0"}]}}"#,
  );
  let web3 = web3.unwrap_web_data3();
  assert!(web3.user_state().is_vault());
  assert_eq!(web3.perp_dex_states().len(), 2);

  let ch_state = roundtrip_ws_message(
    r#"{"channel":"clearinghouseState","data":{"dex":"","user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","clearinghouseState":{"marginSummary":{"accountValue":"100.0","totalNtlPos":"0.0","totalRawUsd":"100.0","totalMarginUsed":"0.0"},"crossMarginSummary":{"accountValue":"100.0","totalNtlPos":"0.0","totalRawUsd":"100.0","totalMarginUsed":"0.0"},"crossMaintenanceMarginUsed":"0.0","withdrawable":"100.0","assetPositions":[],"time":1796566882586}}}"#,
  );
  assert_eq!(ch_state.unwrap_clearinghouse_state().dex(), "");

  let all_ch = roundtrip_ws_message(
    r#"{"channel":"allDexsClearinghouseState","data":{"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","clearinghouseStates":[["",{"marginSummary":{"accountValue":"100.0","totalNtlPos":"0.0","totalRawUsd":"100.0","totalMarginUsed":"0.0"},"crossMarginSummary":{"accountValue":"100.0","totalNtlPos":"0.0","totalRawUsd":"100.0","totalMarginUsed":"0.0"},"crossMaintenanceMarginUsed":"0.0","withdrawable":"100.0","assetPositions":[],"time":1796566882586}]]}}"#,
  );
  assert_eq!(
    all_ch
      .unwrap_all_dexs_clearinghouse_state()
      .clearinghouse_states()
      .len(),
    1
  );

  let open_orders = roundtrip_ws_message(
    r#"{"channel":"openOrders","data":{"dex":"","user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","orders":[]}}"#,
  );
  assert!(open_orders.unwrap_open_orders().orders().is_empty());

  let spot_state = roundtrip_ws_message(
    r#"{"channel":"spotState","data":{"user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","spotState":{"balances":[]}}}"#,
  );
  assert!(
    spot_state
      .unwrap_spot_state()
      .spot_state()
      .balances()
      .is_empty()
  );

  let order_updates = roundtrip_ws_message(
    r#"{"channel":"orderUpdates","data":[{"order":{"coin":"BTC","side":"B","limitPx":"45000.0","sz":"0.1","oid":123,"timestamp":1796566882586,"origSz":"0.1"},"status":"open","statusTimestamp":1796566882586}]}"#,
  );
  assert_eq!(order_updates.unwrap_order_updates().len(), 1);

  let user_fills_ev = roundtrip_ws_message(
    r#"{"channel":"user","data":{"fills":[{"coin":"RESOLV","px":"0.010033","sz":"913.0","side":"A","time":1796567057703,"startPosition":"-67487.0","dir":"Net Child Vaults","closedPnl":"0.0","hash":"0x9240b3a2d0b5862c93ba044a5f225902049e00886bb8a4fe36095ef58fb96017","oid":627197751358,"crossed":false,"fee":"0.0","tid":1121941332475958,"feeToken":"USDC","twapId":null}]}}"#,
  );
  assert!(user_fills_ev.unwrap_user().is_fills());

  let user_funding_ev = roundtrip_ws_message(
    r#"{"channel":"user","data":{"funding":{"time":1796565600000,"coin":"BTC","usdc":"-1.25","szi":"0.5","fundingRate":"0.0000125","nSamples":1}}}"#,
  );
  assert_eq!(
    user_funding_ev.unwrap_user().unwrap_funding().n_samples(),
    Some(1)
  );

  let user_liq_ev = roundtrip_ws_message(
    r#"{"channel":"user","data":{"liquidation":{"lid":7,"liquidator":"0x010461c14e146ac35fe42271bdc1134ee31c703a","liquidated_user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","liquidated_ntl_pos":"1000.0","liquidated_account_value":"50.0"}}}"#,
  );
  assert_eq!(user_liq_ev.unwrap_user().unwrap_liquidation().lid(), 7);

  let user_cancel_ev = roundtrip_ws_message(
    r#"{"channel":"user","data":{"nonUserCancel":[{"coin":"BTC","oid":555}]}}"#,
  );
  assert_eq!(
    user_cancel_ev.unwrap_user().unwrap_non_user_cancel().len(),
    1
  );

  let fills_snap = roundtrip_ws_message(
    r#"{"channel":"userFills","data":{"isSnapshot":true,"user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","fills":[]}}"#,
  );
  assert!(fills_snap.unwrap_user_fills().is_snapshot());

  let fills_stream = roundtrip_ws_message(
    r#"{"channel":"userFills","data":{"user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","fills":[]}}"#,
  )
  .unwrap_user_fills();
  assert!(!fills_stream.is_snapshot());
  assert_eq!(fills_stream.is_snapshot_flag(), None);

  let fundings = roundtrip_ws_message(
    r#"{"channel":"userFundings","data":{"isSnapshot":true,"user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","fundings":[{"time":1796565600000,"coin":"ETH","usdc":"0.42","szi":"1.0","fundingRate":"0.00001","nSamples":null}]}}"#,
  );
  assert_eq!(
    fundings.unwrap_user_fundings().fundings()[0].n_samples(),
    None
  );

  let ledger = roundtrip_ws_message(
    r#"{"channel":"userNonFundingLedgerUpdates","data":{"isSnapshot":true,"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","nonFundingLedgerUpdates":[]}}"#,
  );
  assert!(
    ledger
      .unwrap_user_non_funding_ledger_updates()
      .is_snapshot()
  );

  let active_data = roundtrip_ws_message(
    r#"{"channel":"activeAssetData","data":{"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","coin":"BTC","leverage":{"type":"cross","value":20},"maxTradeSzs":["2351.53417","2351.53417"],"availableToTrade":["5411703.1692019999","5411703.1692019999"],"markPx":"46027.0"}}"#,
  );
  assert_eq!(
    active_data.unwrap_active_asset_data().coin().as_str(),
    "BTC"
  );

  let twap_states = roundtrip_ws_message(
    r#"{"channel":"twapStates","data":{"dex":"","user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","states":[[42,{"coin":"BTC","user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","side":"B","sz":"1.0","executedSz":"0.25","executedNtl":"11500.0","minutes":30,"reduceOnly":false,"randomize":true,"timestamp":1796566882586}]]}}"#,
  );
  let twap_states = twap_states.unwrap_twap_states();
  assert_eq!(twap_states.states().len(), 1);
  assert_eq!(twap_states.states()[0].twap_id().value(), 42);

  let twap_fills = roundtrip_ws_message(
    r#"{"channel":"userTwapSliceFills","data":{"isSnapshot":true,"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","twapSliceFills":[]}}"#,
  );
  assert!(twap_fills.unwrap_user_twap_slice_fills().is_snapshot());

  let twap_history = roundtrip_ws_message(
    r#"{"channel":"userTwapHistory","data":{"isSnapshot":true,"user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","history":[{"state":{"coin":"BTC","user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","side":"B","sz":"1.0","executedSz":"1.0","executedNtl":"46000.0","minutes":10,"reduceOnly":false,"randomize":false,"timestamp":1796566882586},"status":{"status":"finished","description":""},"time":1796567482},{"state":{"coin":"ETH","user":"0xdfc24b077bc1425ad1dea75bcb6f8158e10df303","side":"A","sz":"2.0","executedSz":"0.0","executedNtl":"0.0","minutes":10,"reduceOnly":false,"randomize":false,"timestamp":1796566882586},"status":{"status":"waitingForTrigger","description":""},"time":1796567500}]}}"#,
  );
  let hist = twap_history.unwrap_user_twap_history();
  assert_eq!(hist.history().len(), 2);
  assert_eq!(
    hist.history()[0].time(),
    Timestamp::from_second(1_796_567_482).unwrap()
  );
  assert_eq!(
    hist.history()[0].state().timestamp(),
    Timestamp::from_millisecond(1_796_566_882_586).unwrap()
  );
  assert!(hist.history()[0].status().status().is_finished());
  assert!(hist.history()[1].status().status().is_waiting_for_trigger());

  let unknown_status = from_str::<TwapStatusKind>(r#""futureStatus""#);
  #[cfg(feature = "strict-serde")]
  assert!(unknown_status.is_err());
  #[cfg(not(feature = "strict-serde"))]
  assert!(unknown_status.unwrap().is_other());

  let hist_orders = roundtrip_ws_message(
    r#"{"channel":"userHistoricalOrders","data":{"isSnapshot":true,"user":"0x010461c14e146ac35fe42271bdc1134ee31c703a","orderHistory":[]}}"#,
  );
  assert!(hist_orders.unwrap_user_historical_orders().is_snapshot());
}

#[test]
fn ws_message_error_handling_and_open_receive_matrix() {
  assert!(from_str::<JsonWsMessage>(r#"{}"#).is_err());
  assert!(from_str::<JsonWsMessage>(r#"{"channel":"bbo"}"#).is_err());
  assert!(from_str::<JsonWsMessage>(r#"{"channel":"pong","channel":"pong"}"#).is_err());
  assert!(from_str::<JsonWsMessage>(r#"{"channel":"error","data":"a","data":"b"}"#).is_err());
  assert!(from_str::<JsonWsMessage>(r#"{"data":"a","data":"b","channel":"error"}"#).is_err());

  // Known channel with `data` preceding `channel` decodes in both modes.
  let reversed: JsonWsMessage =
    from_str(r#"{"data":{"notification":"hi"},"channel":"notification"}"#).unwrap();
  assert_eq!(reversed.unwrap_notification().notification(), "hi");

  // Known channel with malformed payload stays an error in both modes (never becomes Other).
  assert!(from_str::<JsonWsMessage>(r#"{"channel":"bbo","data":{"coin":123}}"#).is_err());
  assert!(from_str::<JsonWsMessage>(r#"{"data":{"coin":123},"channel":"bbo"}"#).is_err());

  // Unknown channel -> Other(UnknownMessage) by default, error under strict-serde.
  let unknown_res =
    from_str::<JsonWsMessage>(r#"{"channel":"futureChannel","data":{"secret":"tok"}}"#);
  #[cfg(feature = "strict-serde")]
  assert!(unknown_res.is_err());
  #[cfg(not(feature = "strict-serde"))]
  {
    let msg = unknown_res.unwrap();
    assert_eq!(msg.channel(), "futureChannel");
    let unknown = msg.unwrap_other();
    assert_eq!(unknown.name(), "futureChannel");
    let raw_json: Value = serde_json::from_slice(unknown.raw()).unwrap();
    assert_eq!(
      raw_json,
      serde_json::json!({"channel": "futureChannel", "data": {"secret": "tok"}})
    );
    let dbg = format!("{unknown:?}");
    assert!(dbg.contains("futureChannel"));
    assert!(!dbg.contains("tok"));
  }

  // Unknown channel without `data` and with `data`-first order.
  let unknown_no_data = from_str::<JsonWsMessage>(r#"{"channel":"heartbeat"}"#);
  let unknown_data_first =
    from_str::<JsonWsMessage>(r#"{"data":{"k":1},"channel":"futureChannel"}"#);
  #[cfg(feature = "strict-serde")]
  {
    assert!(unknown_no_data.is_err());
    assert!(unknown_data_first.is_err());
  }
  #[cfg(not(feature = "strict-serde"))]
  {
    assert_eq!(unknown_no_data.unwrap().unwrap_other().name(), "heartbeat");
    let u = unknown_data_first.unwrap().unwrap_other();
    assert_eq!(u.name(), "futureChannel");
    assert_eq!(
      serde_json::from_slice::<Value>(u.raw()).unwrap(),
      serde_json::json!({"channel": "futureChannel", "data": {"k": 1}})
    );
  }

  // Unknown post response body -> Other(UnknownMessage) by default, error under strict-serde.
  let unknown_post = from_str::<JsonWsMessage>(
    r#"{"channel":"post","data":{"id":7,"response":{"type":"futurePost","payload":{"x":1}}}}"#,
  );
  #[cfg(feature = "strict-serde")]
  assert!(unknown_post.is_err());
  #[cfg(not(feature = "strict-serde"))]
  {
    let post = unknown_post.unwrap().unwrap_post();
    assert_eq!(post.id(), 7);
    assert_eq!(post.response().unwrap_other_ref().name(), "futurePost");
  }
  // Known post response type with invalid payload stays an error.
  assert!(
    from_str::<JsonWsMessage>(
      r#"{"channel":"post","data":{"id":7,"response":{"type":"error","payload":123}}}"#
    )
    .is_err()
  );

  // Unknown item inside `outcomeMetaUpdates` list never breaks sibling known items.
  let mixed_outcomes = from_str::<JsonWsMessage>(
    r#"{"channel":"outcomeMetaUpdates","data":[{"outcomeSettled":61213},{"futureUpdate":{"id":1}},{"questionSettled":7}]}"#,
  );
  #[cfg(feature = "strict-serde")]
  assert!(mixed_outcomes.is_err());
  #[cfg(not(feature = "strict-serde"))]
  {
    let items = mixed_outcomes.unwrap().unwrap_outcome_meta_updates();
    assert_eq!(items.len(), 3);
    assert!(items[0].is_outcome_settled());
    assert_eq!(items[1].unwrap_other_ref().name(), "futureUpdate");
    assert!(items[2].is_question_settled());
  }

  // Unknown `WsUserEvent` and `WsL2` variants.
  let unknown_user =
    from_str::<JsonWsMessage>(r#"{"channel":"user","data":{"futureEvent":{"x":1}}}"#);
  let unknown_l2 = from_str::<JsonWsMessage>(r#"{"channel":"l2","data":{"z":{"x":1}}}"#);
  #[cfg(feature = "strict-serde")]
  {
    assert!(unknown_user.is_err());
    assert!(unknown_l2.is_err());
  }
  #[cfg(not(feature = "strict-serde"))]
  {
    assert_eq!(
      unknown_user.unwrap().unwrap_user().unwrap_other().name(),
      "futureEvent"
    );
    assert_eq!(unknown_l2.unwrap().unwrap_l2().unwrap_other().name(), "z");
  }
  // Known `WsUserEvent` / `WsL2` tag with invalid payload stays an error.
  assert!(from_str::<JsonWsMessage>(r#"{"channel":"user","data":{"funding":{}}}"#).is_err());
  assert!(from_str::<JsonWsMessage>(r#"{"channel":"l2","data":{"s":{}}}"#).is_err());

  // Outbound `WsRequest` always rejects unknown fields and unknown methods (closed).
  assert!(from_str::<WsRequest<Value, Value>>(r#"{"method":"ping","extra":1}"#).is_err());
  assert!(from_str::<WsRequest<Value, Value>>(r#"{"method":"futureMethod"}"#).is_err());
  assert!(
    from_str::<WsRequest<Value, Value>>(
      r#"{"method":"subscribe","subscription":{"type":"candle","coin":"BTC","interval":"2m"}}"#
    )
    .is_err()
  );

  // Inbound `WsMessage` extra field: ignored by default, rejected under strict-serde.
  let extra = from_str::<JsonWsMessage>(r#"{"channel":"pong","extra":123}"#);
  #[cfg(feature = "strict-serde")]
  assert!(extra.is_err());
  #[cfg(not(feature = "strict-serde"))]
  assert!(extra.unwrap().is_pong());
}
