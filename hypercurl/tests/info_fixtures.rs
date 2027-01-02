#![cfg(any(feature = "reqwest", feature = "ureq"))]

use alloy_primitives::Address;
use hypercurl::{
  http::ResponseData,
  info::prediction::{
    OutcomeId, ParentQuestionSummary, QuestionId, QuestionIdentifier, SettledOutcome,
  },
};

#[test]
fn perp_dexs_serde_preserves_leading_null() {
  use hypercurl::{http::ResponseData, info::perps::Dex};
  use serde_json::{Value, json};

  let raw: Value =
    serde_json::from_str(include_str!("../../tests/fixtures/testnet/perp_dexs.json")).unwrap();
  let dexes: ResponseData<Vec<Dex>> = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(dexes.as_inner()[0].name(), "test");
  let dex = dexes
    .as_inner()
    .iter()
    .find(|dex| !dex.sub_deployer_permissions_ref().is_empty())
    .unwrap();
  let permissions: &[hypercurl::info::perps::SubDeployerPermission] =
    dex.sub_deployer_permissions_ref();
  assert_eq!(dex.sub_deployer_permissions().len(), permissions.len());
  assert!(permissions[0].function_name().is_some() || permissions[0].grant().is_some());
  let encoded = serde_json::to_value(dexes).unwrap();
  assert!(encoded[0].is_null());
  assert_eq!(encoded[1]["name"], "test");
  assert_eq!(
    encoded.as_array().unwrap().len(),
    raw.as_array().unwrap().len()
  );
  assert!(serde_json::from_value::<ResponseData<Vec<Dex>>>(json!([])).is_err());
  assert!(serde_json::from_value::<ResponseData<Vec<Dex>>>(json!([raw[1].clone()])).is_err());
  assert!(serde_json::from_value::<ResponseData<Vec<Dex>>>(json!([null, null])).is_err());
}

#[test]
fn perp_dex_limits_mainnet_fixture_round_trips() {
  use hypercurl::{Decimal, http::ResponseData, info::perps::DexLimits};
  use serde_json::{Value, json};

  let raw: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpDexLimits.json"
  ))
  .unwrap();
  let resp: ResponseData<Option<DexLimits>> = serde_json::from_value(raw.clone()).unwrap();
  let limits = resp.as_inner().as_ref().unwrap();
  assert_eq!(
    limits.total_oi_cap(),
    &Decimal::try_from("10000000000.0").unwrap()
  );
  assert_eq!(
    limits.oi_sz_cap_per_perp(),
    &Decimal::try_from("20000000000.0").unwrap()
  );
  assert_eq!(
    limits.max_transfer_ntl(),
    &Decimal::try_from("3000000000.0").unwrap()
  );
  assert!(!limits.coin_to_oi_cap_ref().is_empty());
  assert_eq!(serde_json::to_value(&resp).unwrap(), raw);

  let null_resp: ResponseData<Option<DexLimits>> = serde_json::from_value(json!(null)).unwrap();
  assert!(null_resp.into_inner().is_none());
}

#[test]
fn perp_annotation_and_categories_mainnet_fixtures_round_trip() {
  use hypercurl::{
    http::ResponseData,
    info::perps::{Annotation, CoinCategory},
  };
  use serde_json::{Value, json};

  let raw_annotation: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpAnnotation.json"
  ))
  .unwrap();
  assert!(raw_annotation.is_null());
  let null_annotation: ResponseData<Option<Annotation>> =
    serde_json::from_value(raw_annotation).unwrap();
  assert!(null_annotation.as_inner().is_none());
  assert_eq!(serde_json::to_value(&null_annotation).unwrap(), json!(null));

  let raw_categories: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpCategories.json"
  ))
  .unwrap();
  let categories: ResponseData<Vec<CoinCategory>> =
    serde_json::from_value(raw_categories.clone()).unwrap();
  assert_eq!(categories.len(), 241);
  assert!(categories.iter().any(|entry| entry.category() == "FX"));
  assert!(categories.iter().any(|entry| entry.category() == "fx"));
  assert!(categories.iter().any(|entry| entry.category() == "stock"));
  assert!(categories.iter().any(|entry| entry.category() == "stocks"));
  assert_eq!(serde_json::to_value(&categories).unwrap(), raw_categories);
}

#[test]
fn perp_concise_annotations_mainnet_fixture_round_trips() {
  use hypercurl::{http::ResponseData, info::perps::CoinConciseAnnotation};
  use serde_json::Value;

  let raw: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpConciseAnnotations.json"
  ))
  .unwrap();
  let entries: ResponseData<Vec<CoinConciseAnnotation>> =
    serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(entries.len(), 241);
  assert!(
    entries
      .iter()
      .any(|entry| entry.annotation().display_name().is_none()
        && entry.annotation().keywords().is_none())
  );
  assert!(
    entries
      .iter()
      .any(|entry| entry.annotation().display_name().is_some()
        && entry.annotation().keywords().is_none())
  );
  assert!(
    entries
      .iter()
      .any(|entry| entry.annotation().display_name().is_none()
        && entry.annotation().keywords().is_some())
  );
  assert!(
    entries
      .iter()
      .any(|entry| entry.annotation().display_name().is_some()
        && entry.annotation().keywords().is_some())
  );
  assert_eq!(serde_json::to_value(&entries).unwrap(), raw);
}

#[test]
fn all_perp_metas_mainnet_fixture_round_trips() {
  use hypercurl::{
    http::ResponseData,
    info::perps::{Dex, Meta, PerpDexIndex, PerpsMarketIndex},
  };
  use serde_json::Value;

  let raw: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/allPerpMetas.json"
  ))
  .unwrap();
  let metas: ResponseData<Vec<Meta>> = serde_json::from_value(raw.clone()).unwrap();
  assert_eq!(metas.len(), 11);
  assert_eq!(metas[0].universe()[0].name_ref(), "BTC");
  assert_eq!(metas[1].universe()[0].name_ref(), "xyz:XYZ100");
  assert_eq!(
    PerpsMarketIndex::new(0).to_asset_id(PerpDexIndex::MAINNET),
    0
  );
  assert_eq!(
    PerpsMarketIndex::new(0).to_asset_id(PerpDexIndex::new(1)),
    110_000
  );

  // Builder DEXs at indices 1.. align 1-to-1 with `perpDexs`.
  let dexs: ResponseData<Vec<Dex>> = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpDexs.json"
  ))
  .unwrap();
  assert_eq!(metas.len(), dexs.len() + 1);
  for (offset, dex) in dexs.iter().enumerate() {
    let meta = &metas[offset + 1];
    assert_eq!(
      meta.universe()[0].name().split_dex().0,
      Some(dex.name_ref())
    );
  }

  let encoded = serde_json::to_value(&metas).unwrap();
  assert_eq!(
    encoded.as_array().unwrap().len(),
    raw.as_array().unwrap().len()
  );
  let redecoded: ResponseData<Vec<Meta>> = serde_json::from_value(encoded.clone()).unwrap();
  assert_eq!(redecoded, metas);
  assert_eq!(serde_json::to_value(&redecoded).unwrap(), encoded);
}

#[test]
fn funding_mainnet_fixtures_round_trip() {
  use hypercurl::{
    Decimal,
    info::perps::{
      CoinPredictedFundings, FundingHistory, FundingIntervalHours, FundingVenue, UserFundingUpdate,
    },
  };
  use serde_json::Value;

  // fundingHistory
  let raw_history: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/fundingHistory.json"
  ))
  .unwrap();
  let history: ResponseData<Vec<FundingHistory>> =
    serde_json::from_value(raw_history.clone()).unwrap();
  assert_eq!(history.len(), 1);
  assert_eq!(history[0].coin_ref(), "BTC");
  assert_eq!(
    history[0].funding_rate(),
    &"-0.000000128".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    history[0].premium(),
    &"-0.0005010243".parse::<Decimal>().unwrap()
  );
  assert_eq!(history[0].time().as_millisecond(), 1_795_932_000_102);
  assert_eq!(serde_json::to_value(&history).unwrap(), raw_history);

  // predictedFundings (all 235 mainnet coins, including null venues and omitted fundingIntervalHours)
  let raw_predicted: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/predictedFundings.json"
  ))
  .unwrap();
  let predicted: ResponseData<Vec<CoinPredictedFundings>> =
    serde_json::from_value(raw_predicted.clone()).unwrap();
  assert_eq!(predicted.len(), 235);
  let mut null_venues = 0usize;
  let mut missing_intervals = 0usize;
  let mut saw_other = false;
  for coin in predicted.iter() {
    for venue in coin.venues_ref() {
      if venue.venue().is_other() {
        saw_other = true;
      }
      match venue.funding() {
        None => null_venues += 1,
        Some(f) if f.funding_interval_hours().is_none() => missing_intervals += 1,
        Some(_) => {}
      }
    }
  }
  assert!(!saw_other);
  assert_eq!(null_venues, 74);
  assert_eq!(missing_intervals, 21);
  let zero_g = predicted
    .iter()
    .find(|c| c.coin().as_str() == "0G")
    .unwrap();
  assert_eq!(
    zero_g
      .funding_for(&FundingVenue::HyperliquidPerp)
      .unwrap()
      .funding_interval_hours(),
    Some(FundingIntervalHours::ONE_HOUR)
  );
  assert_eq!(
    zero_g
      .funding_for(&FundingVenue::BinancePerp)
      .unwrap()
      .funding_interval_hours(),
    Some(FundingIntervalHours::FOUR_HOURS)
  );
  assert_eq!(serde_json::to_value(&predicted).unwrap(), raw_predicted);

  // userFunding empty fixture
  let raw_user_funding: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userFunding.json"
  ))
  .unwrap();
  let user_funding: ResponseData<Vec<UserFundingUpdate>> =
    serde_json::from_value(raw_user_funding.clone()).unwrap();
  assert!(user_funding.is_empty());
  assert_eq!(
    serde_json::to_value(&user_funding).unwrap(),
    raw_user_funding
  );
}

#[test]
fn perps_oi_cap_and_clearinghouse_state_mainnet_fixtures_round_trip() {
  use hypercurl::{
    Decimal,
    info::perps::{ClearinghouseState, PerpsMarketIdentifier},
  };
  use serde_json::Value;

  let raw_oi: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/perpsAtOpenInterestCap.json"
  ))
  .unwrap();
  let oi_coins: ResponseData<Vec<PerpsMarketIdentifier>> =
    serde_json::from_value(raw_oi.clone()).unwrap();
  assert_eq!(oi_coins.len(), 10);
  assert_eq!(oi_coins[0].as_str(), "ACE");
  assert_eq!(serde_json::to_value(&oi_coins).unwrap(), raw_oi);

  let raw_state: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/clearinghouseState.json"
  ))
  .unwrap();
  let state: ResponseData<ClearinghouseState> = serde_json::from_value(raw_state.clone()).unwrap();
  assert_eq!(
    state.margin_summary().account_value(),
    &"565.136441".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    state.cross_margin_summary().account_value(),
    &"565.136441".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    state.withdrawable(),
    &"565.136441".parse::<Decimal>().unwrap()
  );
  assert!(state.asset_positions_ref().is_empty());
  assert_eq!(state.time().as_millisecond(), 1_795_932_870_778);
  assert_eq!(serde_json::to_value(&state).unwrap(), raw_state);

  let raw_ledger: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userNonFundingLedgerUpdates.json"
  ))
  .unwrap();
  let ledger: ResponseData<Vec<hypercurl::info::UserNonFundingLedgerUpdate>> =
    serde_json::from_value(raw_ledger.clone()).unwrap();
  assert!(ledger.is_empty());
  assert_eq!(serde_json::to_value(&ledger).unwrap(), raw_ledger);
}

#[test]
fn test_settled_outcome_active_question_fixture() {
  let resp: ResponseData<Option<SettledOutcome>> = serde_json::from_str(include_str!(
    "../../tests/fixtures/testnet/settled_outcome_active_10235.json"
  ))
  .unwrap();
  let outcome = resp.into_inner().unwrap();
  assert_eq!(outcome.spec().outcome(), OutcomeId::new(10235));
  let parent: &ParentQuestionSummary = outcome.parent_question().unwrap();
  let QuestionIdentifier::Active(question) = parent.question() else {
    panic!("expected an active question");
  };
  assert_eq!(question.active(), QuestionId::new(823));
}

#[test]
fn test_settled_outcome_constructed_deployer() {
  let mut response: serde_json::Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/testnet/settled_outcome_10970.json"
  ))
  .unwrap();
  let captured: ResponseData<Option<SettledOutcome>> =
    serde_json::from_value(response.clone()).unwrap();
  let spec = captured.as_inner().as_ref().unwrap().spec();
  let deployer: serde_json::Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/testnet/outcome_meta_deployer_am.json"
  ))
  .unwrap();
  assert_eq!(
    spec.venue().map(|venue| venue.as_str()),
    deployer["venue"].as_str()
  );
  assert_eq!(spec.venue().map(|venue| venue.as_str()), Some("am"));
  assert!(spec.deployer().is_none());

  let address = deployer["deployer"].as_str().unwrap();
  assert_eq!(address, "0x8a7d7deb55c7e3ddf34c9243ce2fe5895975a550");

  // Construct the explicit address form using the deployer from the matching venue record;
  // the captured settled-outcome response does not contain this field.
  response["spec"]["deployer"] = address.into();
  let resp: ResponseData<Option<SettledOutcome>> = serde_json::from_value(response).unwrap();
  let expected: Address = address.parse().unwrap();
  assert_eq!(
    resp.as_inner().as_ref().unwrap().spec().deployer(),
    Some(&expected)
  );
}

#[test]
fn l2_book_and_candle_snapshot_mainnet_fixtures_round_trip() {
  use hypercurl::{
    Decimal,
    info::{Candle, CandleInterval, L2Book},
  };
  use serde_json::{Value, json};

  // l2Book
  let raw_book: Value =
    serde_json::from_str(include_str!("../../tests/fixtures/mainnet/raw/l2Book.json")).unwrap();
  let book_resp: ResponseData<Option<L2Book>> = serde_json::from_value(raw_book.clone()).unwrap();
  let book = book_resp.as_inner().as_ref().unwrap();
  assert_eq!(book.coin().to_string(), "BTC");
  assert_eq!(book.time().as_millisecond(), 1_795_932_889_955);
  assert_eq!(book.bids().len(), 20);
  assert_eq!(book.asks().len(), 20);
  assert_eq!(
    book.best_bid().unwrap().px(),
    &"59468.0".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    book.best_ask().unwrap().px(),
    &"59470.0".parse::<Decimal>().unwrap()
  );
  assert_eq!(book.best_bid().unwrap().n(), 10);
  assert_eq!(book.best_ask().unwrap().n(), 50);
  assert_eq!(book.spread(), Some(&"1.0".parse::<Decimal>().unwrap()));
  assert_eq!(serde_json::to_value(&book_resp).unwrap(), raw_book);

  let null_book: ResponseData<Option<L2Book>> = serde_json::from_value(json!(null)).unwrap();
  assert!(null_book.into_inner().is_none());

  // candleSnapshot (all 61 real 1m BTC candles)
  let raw_candles: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/candleSnapshot.json"
  ))
  .unwrap();
  let candles: ResponseData<Vec<Candle>> = serde_json::from_value(raw_candles.clone()).unwrap();
  assert_eq!(candles.len(), 61);
  assert_eq!(candles[0].coin().to_string(), "BTC");
  assert_eq!(
    candles[0].interval().as_known(),
    Some(&CandleInterval::OneMinute)
  );
  assert_eq!(candles[0].open_time().as_millisecond(), 1_795_929_180_000);
  assert_eq!(candles[0].close_time().as_millisecond(), 1_795_929_239_999);
  assert_eq!(candles[0].open(), &"59389.0".parse::<Decimal>().unwrap());
  assert_eq!(candles[0].close(), &"59388.0".parse::<Decimal>().unwrap());
  assert_eq!(candles[0].high(), &"59395.0".parse::<Decimal>().unwrap());
  assert_eq!(candles[0].low(), &"59387.0".parse::<Decimal>().unwrap());
  assert_eq!(candles[0].volume(), &"3.3042".parse::<Decimal>().unwrap());
  assert_eq!(candles[0].num_trades(), 52);
  assert_eq!(serde_json::to_value(&candles).unwrap(), raw_candles);
}

#[test]
fn orders_and_order_status_mainnet_fixtures_round_trip() {
  use hypercurl::info::{
    BasicOpenOrder, FrontendOpenOrder, HistoricalOrder, OrderId, OrderSide, OrderStatusKind,
    OrderStatusResponse, OrderType, TimeInForce,
  };
  use serde_json::{Value, json};

  // Empty mainnet raw fixtures
  let raw_open: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/openOrders.json"
  ))
  .unwrap();
  let open: ResponseData<Vec<BasicOpenOrder>> = serde_json::from_value(raw_open.clone()).unwrap();
  assert!(open.is_empty());
  assert_eq!(serde_json::to_value(&open).unwrap(), raw_open);

  let raw_fe_open: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/frontendOpenOrders.json"
  ))
  .unwrap();
  let fe_open: ResponseData<Vec<FrontendOpenOrder>> =
    serde_json::from_value(raw_fe_open.clone()).unwrap();
  assert!(fe_open.is_empty());
  assert_eq!(serde_json::to_value(&fe_open).unwrap(), raw_fe_open);

  let raw_hist_empty: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/historicalOrders.json"
  ))
  .unwrap();
  let hist_empty: ResponseData<Vec<HistoricalOrder>> =
    serde_json::from_value(raw_hist_empty.clone()).unwrap();
  assert!(hist_empty.is_empty());
  assert_eq!(serde_json::to_value(&hist_empty).unwrap(), raw_hist_empty);

  // Full 1,094 real mainnet historical orders (including 74 nested child orders,
  // triggers, TP/SL brackets, IOC/GTC/LiquidationMarket TIFs, and 7 distinct statuses).
  let raw_hist: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/historicalOrders_active.json"
  ))
  .unwrap();
  let hist: ResponseData<Vec<HistoricalOrder>> = serde_json::from_value(raw_hist.clone()).unwrap();
  assert_eq!(hist.len(), 1_094);
  let with_children = hist
    .iter()
    .filter(|item| !item.order().children_ref().is_empty())
    .count();
  assert_eq!(with_children, 67);
  assert!(hist.iter().all(|item| !item.status().is_other()));
  assert!(
    hist
      .iter()
      .all(|item| !item.order().order_type().is_other())
  );
  assert!(
    hist
      .iter()
      .all(|item| item.order().tif().is_none_or(|tif| !tif.is_other()))
  );
  assert!(hist.iter().any(|item| item.status().is_filled()));
  assert!(
    hist
      .iter()
      .any(|item| item.status().is_reduce_only_canceled())
  );
  assert!(
    hist
      .iter()
      .any(|item| item.status().is_sibling_filled_canceled())
  );
  assert!(
    hist
      .iter()
      .any(|item| item.order().order_type().is_take_profit_market())
  );
  assert!(
    hist
      .iter()
      .any(|item| item.order().tif() == Some(&TimeInForce::LiquidationMarket))
  );
  assert_eq!(serde_json::to_value(&hist).unwrap(), raw_hist);

  // orderStatus unknownOid mainnet fixture
  let raw_unknown: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/orderStatus.json"
  ))
  .unwrap();
  let unknown: ResponseData<OrderStatusResponse> =
    serde_json::from_value(raw_unknown.clone()).unwrap();
  assert!(unknown.is_unknown_oid());
  assert!(unknown.order().is_none());
  assert_eq!(serde_json::to_value(&unknown).unwrap(), raw_unknown);

  // orderStatus found order wrapped around the first real mainnet historical order
  let found_raw = json!({
    "status": "order",
    "order": raw_hist[0].clone()
  });
  let found: ResponseData<OrderStatusResponse> = serde_json::from_value(found_raw.clone()).unwrap();
  assert!(found.is_order());
  let matched = found.order().unwrap();
  assert_eq!(found.unwrap_order_ref().as_ref(), matched);
  assert_eq!(matched, &hist[0]);
  assert_eq!(
    matched.order().oid(),
    OrderId::new(hist[0].order().oid().value())
  );
  assert!(matches!(
    matched.order().side(),
    OrderSide::Bid | OrderSide::Ask
  ));
  assert_ne!(matched.order().order_type(), &OrderType::Other("".into()));
  assert_ne!(matched.status(), &OrderStatusKind::Other("".into()));
  assert_eq!(serde_json::to_value(&found).unwrap(), found_raw);
}

#[test]
fn fills_twap_and_active_asset_data_mainnet_fixtures_round_trip() {
  use alloy_primitives::address;
  use hypercurl::{
    Decimal,
    info::{
      FillDirection, OrderSide, TokenSymbol, TwapSliceFill, UserFill,
      perps::{ActiveAssetData, Leverage},
    },
  };
  use serde_json::Value;

  // userFills (all 2,000 real mainnet settlement fills on xyz:SNDK)
  let raw_fills: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userFills.json"
  ))
  .unwrap();
  let fills: ResponseData<Vec<UserFill>> = serde_json::from_value(raw_fills.clone()).unwrap();
  assert_eq!(fills.len(), 2_000);
  assert!(fills.iter().all(|f| !f.dir().is_other()));
  assert!(fills.iter().all(|f| f.dir() == &FillDirection::Settlement));
  assert_eq!(fills[0].coin().to_string(), "xyz:SNDK");
  let usdc = TokenSymbol::USDC;
  assert_eq!(fills[0].fee_token(), &usdc);
  assert_eq!(serde_json::to_value(&fills).unwrap(), raw_fills);

  // userFillsByTime empty & active (8 real fills with builderFee & cloid)
  let raw_fills_empty: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userFillsByTime.json"
  ))
  .unwrap();
  let fills_empty: ResponseData<Vec<UserFill>> =
    serde_json::from_value(raw_fills_empty.clone()).unwrap();
  assert!(fills_empty.is_empty());
  assert_eq!(serde_json::to_value(&fills_empty).unwrap(), raw_fills_empty);

  let raw_fills_active: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userFillsByTime_active.json"
  ))
  .unwrap();
  let fills_active: ResponseData<Vec<UserFill>> =
    serde_json::from_value(raw_fills_active.clone()).unwrap();
  assert_eq!(fills_active.len(), 8);
  assert!(fills_active.iter().all(|f| f.builder_fee().is_some()));
  assert!(fills_active.iter().all(|f| f.cloid().is_some()));
  assert!(fills_active.iter().all(|f| !f.dir().is_other()));
  assert!(fills_active.iter().any(|f| f.side() == &OrderSide::Bid));
  assert!(fills_active.iter().any(|f| f.side() == &OrderSide::Ask));
  assert_eq!(
    serde_json::to_value(&fills_active).unwrap(),
    raw_fills_active
  );

  // userTwapSliceFills empty mainnet fixture
  let raw_twap: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userTwapSliceFills.json"
  ))
  .unwrap();
  let twap: ResponseData<Vec<TwapSliceFill>> = serde_json::from_value(raw_twap.clone()).unwrap();
  assert!(twap.is_empty());
  assert_eq!(serde_json::to_value(&twap).unwrap(), raw_twap);

  // activeAssetData mainnet fixture
  let raw_active: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/activeAssetData.json"
  ))
  .unwrap();
  let active: ResponseData<ActiveAssetData> = serde_json::from_value(raw_active.clone()).unwrap();
  assert_eq!(
    active.user(),
    &address!("0x0000000000000000000000000000000000000000")
  );
  assert_eq!(active.coin_ref(), "BTC");
  assert!(active.leverage().is_cross());
  assert_eq!(active.leverage().value(), Some(Leverage::new(20)));
  assert_eq!(active.max_long_sz(), &"0.0".parse::<Decimal>().unwrap());
  assert_eq!(active.max_short_sz(), &"0.0".parse::<Decimal>().unwrap());
  assert_eq!(
    active.available_to_trade_long(),
    &"0.0".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    active.available_to_trade_short(),
    &"0.0".parse::<Decimal>().unwrap()
  );
  assert_eq!(
    active.mark_px(),
    Some(&"59487.6".parse::<Decimal>().unwrap())
  );
  assert_eq!(serde_json::to_value(&active).unwrap(), raw_active);
}

#[test]
fn account_fees_referral_and_builders_mainnet_fixtures_round_trip() {
  use hypercurl::{
    Decimal,
    info::{
      BuilderFeeRate, ReferralInfo, ReferrerState, SubAccount, UserAbstraction, UserFees,
      UserRateLimit, UserRole, UserStarState, spot::TokenIndex,
    },
  };
  use serde_json::Value;

  // userRateLimit
  let raw_rl: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userRateLimit.json"
  ))
  .unwrap();
  let rl: ResponseData<UserRateLimit> = serde_json::from_value(raw_rl.clone()).unwrap();
  assert_eq!(rl.n_requests_used(), 0);
  assert_eq!(rl.n_requests_cap(), 151_402_758);
  assert_eq!(rl.n_requests_surplus(), 0);
  assert_eq!(serde_json::to_value(&rl).unwrap(), raw_rl);

  // userRole
  let raw_role: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userRole.json"
  ))
  .unwrap();
  let role: ResponseData<UserRole> = serde_json::from_value(raw_role.clone()).unwrap();
  assert_eq!(role.as_inner(), &UserRole::User);
  assert_eq!(serde_json::to_value(&role).unwrap(), raw_role);

  // userFees (15 daily volumes, 6 VIP tiers, 3 MM tiers, 7 staking discount tiers)
  let raw_fees: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userFees.json"
  ))
  .unwrap();
  let fees: ResponseData<UserFees> = serde_json::from_value(raw_fees.clone()).unwrap();
  assert_eq!(fees.daily_user_vlm_ref().len(), 15);
  assert_eq!(
    fees.daily_user_vlm_ref()[0].date().to_string(),
    "2026-11-15"
  );
  assert_eq!(fees.fee_schedule().tiers().vip_ref().len(), 6);
  assert_eq!(fees.fee_schedule().tiers().mm_ref().len(), 3);
  assert_eq!(fees.fee_schedule().staking_discount_tiers_ref().len(), 7);
  assert_eq!(
    fees.user_cross_rate(),
    &"0.0004".parse::<Decimal>().unwrap()
  );
  assert_eq!(fees.user_add_rate(), &"0.00012".parse::<Decimal>().unwrap());
  assert!(fees.trial().is_none());
  assert!(fees.staking_link().is_none());
  assert!(fees.next_trial_available_timestamp().is_none());
  assert_eq!(
    fees.fee_trial_escrow(),
    Some(&"0.0".parse::<Decimal>().unwrap())
  );
  assert!(fees.token_to_fee_trial_escrow().is_none());
  assert!(fees.last_finished_trial().is_none());
  assert_eq!(serde_json::to_value(&fees).unwrap(), raw_fees);

  // Live mainnet userFees payload (trialMinAccountValue, tokenToFeeTrialEscrow, lastFinishedTrial)
  let raw_live_fees: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/user_fees_live.json"
  ))
  .unwrap();
  let live_fees: ResponseData<UserFees> = serde_json::from_value(raw_live_fees).unwrap();
  assert_eq!(
    live_fees.fee_schedule().tiers().vip_ref()[0].trial_min_account_value(),
    Some(&"1000.0".parse::<Decimal>().unwrap())
  );
  assert_eq!(
    live_fees.fee_schedule().tiers().mm_ref()[0].trial_min_account_value(),
    Some(&"300000.0".parse::<Decimal>().unwrap())
  );
  assert!(live_fees.fee_trial_escrow().is_none());
  assert!(live_fees.token_to_fee_trial_escrow().is_some());
  assert!(live_fees.token_to_fee_trial_escrow_ref().is_empty());
  assert!(live_fees.last_finished_trial().is_none());
  let reencoded_live_fees = serde_json::to_value(&live_fees).unwrap();
  let redecoded_live_fees: ResponseData<UserFees> =
    serde_json::from_value(reencoded_live_fees).unwrap();
  assert_eq!(redecoded_live_fees, live_fees);

  // userAbstraction
  let raw_abs: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userAbstraction.json"
  ))
  .unwrap();
  let abs: ResponseData<UserAbstraction> = serde_json::from_value(raw_abs.clone()).unwrap();
  assert_eq!(abs.as_inner(), &UserAbstraction::Default);
  assert_eq!(serde_json::to_value(&abs).unwrap(), raw_abs);

  // userStarState (both object and null responses)
  let raw_star: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userStarState.json"
  ))
  .unwrap();
  let star: ResponseData<Option<UserStarState>> = serde_json::from_value(raw_star.clone()).unwrap();
  assert!(
    star
      .as_inner()
      .as_ref()
      .unwrap()
      .dex_to_state_ref()
      .is_empty()
  );
  assert_eq!(serde_json::to_value(&star).unwrap(), raw_star);
  let null_star: ResponseData<Option<UserStarState>> = serde_json::from_value(Value::Null).unwrap();
  assert!(null_star.as_inner().is_none());
  assert_eq!(serde_json::to_value(&null_star).unwrap(), Value::Null);

  // maxBuilderFee
  let raw_max_fee: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/maxBuilderFee.json"
  ))
  .unwrap();
  let max_fee: ResponseData<BuilderFeeRate> = serde_json::from_value(raw_max_fee.clone()).unwrap();
  assert_eq!(max_fee.as_inner(), &BuilderFeeRate::new(0));
  assert_eq!(serde_json::to_value(&max_fee).unwrap(), raw_max_fee);

  // approvedBuilders
  let raw_builders: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/approvedBuilders.json"
  ))
  .unwrap();
  let builders: ResponseData<Vec<Address>> = serde_json::from_value(raw_builders.clone()).unwrap();
  assert!(builders.is_empty());
  assert_eq!(serde_json::to_value(&builders).unwrap(), raw_builders);

  // subAccounts (null)
  let raw_subs: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/subAccounts.json"
  ))
  .unwrap();
  let subs: ResponseData<Option<Vec<SubAccount>>> =
    serde_json::from_value(raw_subs.clone()).unwrap();
  assert!(subs.as_inner().is_none());
  assert_eq!(serde_json::to_value(&subs).unwrap(), raw_subs);

  // referral
  let raw_ref: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/referral.json"
  ))
  .unwrap();
  let referral: ResponseData<ReferralInfo> = serde_json::from_value(raw_ref.clone()).unwrap();
  assert!(referral.referred_by().is_none());
  assert_eq!(
    referral.unclaimed_rewards(),
    &"11.56017502".parse::<Decimal>().unwrap()
  );
  assert!(matches!(
    referral.referrer_state(),
    ReferrerState::NeedToTrade(state) if state.required() == &"10000.0".parse::<Decimal>().unwrap()
  ));
  assert_eq!(referral.token_to_state_ref().len(), 1);
  assert_eq!(referral.token_to_state_ref()[0].token(), TokenIndex::new(0));
  assert_eq!(serde_json::to_value(&referral).unwrap(), raw_ref);
}

#[test]
fn portfolio_vaults_staking_and_borrow_lend_mainnet_fixtures_round_trip() {
  use hypercurl::{
    Decimal,
    info::{
      BorrowLendHealth, BorrowLendReserveState, BorrowLendReserveStateEntry, BorrowLendUserState,
      Delegation, DelegatorHistoryUpdate, DelegatorReward, DelegatorSummary, PortfolioPeriod,
      PortfolioPeriodEntry, VaultDetails, VaultEquity, VaultRelationship, spot::TokenIndex,
    },
  };
  use serde_json::Value;

  // portfolio (all 8 periods, 30.8 KB real mainnet time series)
  let raw_pf: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/portfolio.json"
  ))
  .unwrap();
  let pf: ResponseData<Vec<PortfolioPeriodEntry>> = serde_json::from_value(raw_pf.clone()).unwrap();
  assert_eq!(pf.len(), 8);
  assert!(pf.iter().all(|entry| !entry.period().is_other()));
  assert_eq!(pf[0].period(), &PortfolioPeriod::Day);
  assert_eq!(pf[7].period(), &PortfolioPeriod::PerpAllTime);
  assert_eq!(serde_json::to_value(&pf).unwrap(), raw_pf);

  // userVaultEquities
  let raw_ve: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/userVaultEquities.json"
  ))
  .unwrap();
  let ve: ResponseData<Vec<VaultEquity>> = serde_json::from_value(raw_ve.clone()).unwrap();
  assert!(ve.is_empty());
  assert_eq!(serde_json::to_value(&ve).unwrap(), raw_ve);

  // vaultDetails (62.3 KB mainnet HLP vault with 100 followers & parent relationship)
  let raw_vd: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/vaultDetails.json"
  ))
  .unwrap();
  let vd_resp: ResponseData<Option<VaultDetails>> = serde_json::from_value(raw_vd.clone()).unwrap();
  let vd = vd_resp.as_inner().as_ref().unwrap();
  assert_eq!(vd.name_ref(), "Hyperliquidity Provider (HLP)");
  assert_eq!(vd.portfolio_ref().len(), 8);
  assert_eq!(vd.followers_ref().len(), 100);
  assert!(vd.followers_ref().iter().any(|f| f.user().is_leader()));
  assert!(vd.followers_ref().iter().any(|f| f.user().is_address()));
  assert!(vd.follower_state().is_none());
  assert!(vd.allow_deposits());
  assert!(!vd.is_closed());
  assert!(matches!(
    vd.relationship(),
    VaultRelationship::Parent(parent) if parent.child_addresses_ref().len() == 7
  ));
  assert_eq!(serde_json::to_value(&vd_resp).unwrap(), raw_vd);

  // delegations, delegatorSummary, delegatorHistory, delegatorRewards
  let raw_del: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/delegations.json"
  ))
  .unwrap();
  let del: ResponseData<Vec<Delegation>> = serde_json::from_value(raw_del.clone()).unwrap();
  assert!(del.is_empty());
  assert_eq!(serde_json::to_value(&del).unwrap(), raw_del);

  let raw_sum: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/delegatorSummary.json"
  ))
  .unwrap();
  let sum: ResponseData<DelegatorSummary> = serde_json::from_value(raw_sum.clone()).unwrap();
  assert_eq!(sum.delegated(), &"0.0".parse::<Decimal>().unwrap());
  assert_eq!(sum.n_pending_withdrawals(), 0);
  assert_eq!(serde_json::to_value(&sum).unwrap(), raw_sum);

  let raw_dh: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/delegatorHistory.json"
  ))
  .unwrap();
  let dh: ResponseData<Vec<DelegatorHistoryUpdate>> =
    serde_json::from_value(raw_dh.clone()).unwrap();
  assert!(dh.is_empty());
  assert_eq!(serde_json::to_value(&dh).unwrap(), raw_dh);

  let raw_dr: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/delegatorRewards.json"
  ))
  .unwrap();
  let dr: ResponseData<Vec<DelegatorReward>> = serde_json::from_value(raw_dr.clone()).unwrap();
  assert!(dr.is_empty());
  assert_eq!(serde_json::to_value(&dr).unwrap(), raw_dr);

  // borrowLendUserState, borrowLendReserveState, allBorrowLendReserveStates
  let raw_blu: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/borrowLendUserState.json"
  ))
  .unwrap();
  let blu: ResponseData<BorrowLendUserState> = serde_json::from_value(raw_blu.clone()).unwrap();
  assert!(blu.token_to_state_ref().is_empty());
  assert_eq!(blu.health(), &BorrowLendHealth::Healthy);
  assert!(blu.health_factor().is_none());
  assert_eq!(serde_json::to_value(&blu).unwrap(), raw_blu);

  let raw_blr: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/borrowLendReserveState.json"
  ))
  .unwrap();
  let blr: ResponseData<BorrowLendReserveState> = serde_json::from_value(raw_blr.clone()).unwrap();
  assert_eq!(
    blr.borrow_yearly_rate(),
    &"0.05".parse::<Decimal>().unwrap()
  );
  assert_eq!(blr.oracle_px(), &"1.0".parse::<Decimal>().unwrap());
  assert_eq!(serde_json::to_value(&blr).unwrap(), raw_blr);

  let raw_all_blr: Value = serde_json::from_str(include_str!(
    "../../tests/fixtures/mainnet/raw/allBorrowLendReserveStates.json"
  ))
  .unwrap();
  let all_blr: ResponseData<Vec<BorrowLendReserveStateEntry>> =
    serde_json::from_value(raw_all_blr.clone()).unwrap();
  assert_eq!(all_blr.len(), 5);
  assert_eq!(all_blr[0].token(), TokenIndex::new(0));
  assert_eq!(all_blr[1].token(), TokenIndex::new(150));
  assert_eq!(
    all_blr[1].state().ltv(),
    &"0.65".parse::<Decimal>().unwrap()
  );
  assert_eq!(serde_json::to_value(&all_blr).unwrap(), raw_all_blr);
}
