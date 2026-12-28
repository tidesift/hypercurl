use super::*;

#[test]
fn limits_match_documented_hyperliquid_constants() {
  assert_eq!(SERVER_IDLE_TIMEOUT_MS, 60_000);
  assert_eq!(DEFAULT_PING_INTERVAL_MS, 50_000);
  assert_eq!(DEFAULT_PONG_TIMEOUT_MS, 10_000);
  assert_eq!(MAX_CONNECTIONS_PER_IP, 10);
  assert_eq!(MAX_NEW_CONNECTIONS_PER_MINUTE, 30);
  assert_eq!(MAX_SUBSCRIPTIONS_PER_IP, 1_000);
  assert_eq!(MAX_UNIQUE_USERS_PER_IP, 10);
  assert_eq!(MAX_OUTBOUND_MESSAGES_PER_MINUTE, 2_000);
  assert_eq!(MAX_INFLIGHT_POSTS_PER_IP, 100);
}

#[cfg(feature = "serde")]
mod serde_tests {
  use alloy_primitives::Address;
  use hypercurl_types::{
    Decimal,
    info::{L2Book, MarketIdentifier, perps::PerpsMarketIdentifier},
    ws::{Subscription, WsL2Diff, WsMessage},
  };
  use jiff::Timestamp;

  use super::*;
  use crate::http::{RawExchangeOp, RawExplorerOp, info::AllMids};

  fn btc() -> MarketIdentifier {
    MarketIdentifier::from("BTC".parse::<PerpsMarketIdentifier>().unwrap())
  }

  fn eth() -> MarketIdentifier {
    MarketIdentifier::from("ETH".parse::<PerpsMarketIdentifier>().unwrap())
  }

  #[test]
  fn l2_book_state_applies_diffs_atomically_and_rejects_errors() {
    let snap: L2Book = serde_json::from_str(
      r#"{"coin":"BTC","time":1000,"levels":[[{"px":"100.0","sz":"2.0","n":3},{"px":"99.0","sz":"4.0","n":5}],[{"px":"101.0","sz":"1.5","n":2},{"px":"102.0","sz":"3.0","n":4}]]}"#,
    )
    .unwrap();
    let mut book = L2BookState::from_snapshot(&snap);
    assert_eq!(
      book.best_bid().unwrap().px(),
      &"100.0".parse::<Decimal>().unwrap()
    );
    assert_eq!(book.best_bid().unwrap().num_orders(), Some(3));
    assert_eq!(
      book.best_ask().unwrap().px(),
      &"101.0".parse::<Decimal>().unwrap()
    );
    assert_eq!(book.mid_px(), Some("100.5".parse::<Decimal>().unwrap()));
    assert_eq!(book.spread(), Some("1.0".parse::<Decimal>().unwrap()));

    // Out-of-bounds removal must fail atomically without mutating the book.
    let bad_oob: WsL2Diff = serde_json::from_str(
      r#"{"c":"BTC","t":1500,"l":[[{"p":"100.5","s":"1.0"}],[]],"r":[[0,99],[]]}"#,
    )
    .unwrap();
    let before = book.clone();
    assert_eq!(
      book.apply_diff(&bad_oob),
      Err(L2BookError::RemovedIndexOutOfBounds(
        L2IndexOutOfBounds::new(BookSide::Bid, 99, 2),
      ))
    );
    assert_eq!(book, before);

    // Coin mismatch must also fail atomically.
    let bad_coin: WsL2Diff =
      serde_json::from_str(r#"{"c":"ETH","t":1500,"l":[[],[]],"r":[[],[]]}"#).unwrap();
    assert_eq!(
      book.apply_diff(&bad_coin),
      Err(L2BookError::CoinMismatch(L2CoinMismatch::new(btc(), eth())))
    );
    assert_eq!(book, before);

    // Valid diff: remove top bid (index 0 -> 100.0), update 99.0 size, insert 98.5, insert ask 100.5.
    let diff: WsL2Diff = serde_json::from_str(
      r#"{"c":"BTC","t":2000,"l":[[{"p":"99.0","s":"9.0"},{"p":"98.5","s":"1.0"}],[{"p":"100.5","s":"0.5"}]],"r":[[0],[]]}"#,
    )
    .unwrap();
    book.apply_diff(&diff).unwrap();
    assert_eq!(book.time(), Timestamp::from_millisecond(2000).unwrap());
    assert_eq!(book.bids().len(), 2);
    assert_eq!(book.bids()[0].px(), &"99.0".parse::<Decimal>().unwrap());
    assert_eq!(book.bids()[0].sz(), &"9.0".parse::<Decimal>().unwrap());
    assert_eq!(book.bids()[0].num_orders(), None);
    assert_eq!(book.bids()[1].px(), &"98.5".parse::<Decimal>().unwrap());
    assert_eq!(book.asks().len(), 3);
    assert_eq!(book.asks()[0].px(), &"100.5".parse::<Decimal>().unwrap());
    assert_eq!(book.asks()[0].num_orders(), None);
    // Untouched snapshot ask retains its order count.
    assert_eq!(book.asks()[1].px(), &"101.0".parse::<Decimal>().unwrap());
    assert_eq!(book.asks()[1].num_orders(), Some(2));

    // Reset snapshot restores fresh state.
    book.reset_snapshot(&snap);
    assert_eq!(book, before);
  }

  #[test]
  fn codec_post_operation_encode_and_decode() {
    let op = AllMids;
    let frame = encode_post_operation(7, &op).unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&frame).unwrap();
    assert_eq!(
      parsed,
      serde_json::json!({
        "method": "post",
        "id": 7,
        "request": {
          "type": "info",
          "payload": { "type": "allMids" }
        }
      })
    );

    let resp_msg = decode_raw_ws_message(
      r#"{"channel":"post","data":{"id":7,"response":{"type":"info","payload":{"type":"allMids","data":{"BTC":"46039.5"}}}}}"#,
    )
    .unwrap();
    let post = resp_msg.unwrap_post();
    let mids = decode_post_operation(&op, &post).unwrap();
    assert_eq!(mids.len(), 1);

    // Mismatched response kind fails cleanly.
    let action_msg = decode_raw_ws_message(
      r#"{"channel":"post","data":{"id":8,"response":{"type":"action","payload":{"status":"err","response":"bad sig"}}}}"#,
    )
    .unwrap();
    let action_post = action_msg.unwrap_post();
    assert!(matches!(
      decode_post_operation(&op, &action_post),
      Err(WsPostDecodeError::UnexpectedResponseKind(kind))
        if kind.expected() == "info" && kind.actual() == "action"
    ));

    // Server error payload maps to WsPostDecodeError::ServerError.
    let err_msg = decode_raw_ws_message(
      r#"{"channel":"post","data":{"id":9,"response":{"type":"error","payload":"Rate limited"}}}"#,
    )
    .unwrap();
    let err_post = err_msg.unwrap_post();
    assert!(matches!(
      decode_post_operation(&op, &err_post),
      Err(WsPostDecodeError::ServerError(msg)) if msg == "Rate limited"
    ));

    // Raw exchange op works over WS post; explorer op is rejected.
    let ex_op = RawExchangeOp::new(
      r#"{"action":{"type":"noop"},"nonce":1,"signature":{"r":"0x1","s":"0x2","v":27}}"#,
    );
    let ex_frame = encode_post_operation(10, &ex_op).unwrap();
    assert!(ex_frame.contains(r#""type":"action""#));
    let ex_bytes = decode_post_operation(&ex_op, &action_post).unwrap();
    assert_eq!(ex_bytes, br#"{"status":"err","response":"bad sig"}"#);

    let exp_op = RawExplorerOp::new(r#"{"type":"blockDetails","height":1}"#);
    assert!(encode_post_operation(11, &exp_op).is_err());

    // Out-of-order JSON keys (`data` before `channel`, `payload` before `type`) decode cleanly.
    let reversed = decode_raw_ws_message(
      r#"{"data":{"response":{"payload":{"data":{"BTC":"46039.5"},"type":"allMids"},"type":"info"},"id":12},"channel":"post"}"#,
    )
    .unwrap();
    let rev_post = reversed.unwrap_post();
    assert_eq!(rev_post.id(), 12);
    let rev_mids = decode_post_operation(&op, &rev_post).unwrap();
    assert_eq!(rev_mids.len(), 1);
  }

  #[test]
  fn trailing_stop_success_decodes_and_round_trips_over_websocket() {
    use alloy_primitives::B256;
    use hypercurl_types::exchange::{ExchangeAction, ExchangeRequest, NoopAction, Signature};

    use crate::http::exchange::ExchangeOp;

    let request = ExchangeRequest::new(
      ExchangeAction::Noop(NoopAction),
      0,
      Signature::new(B256::ZERO, B256::ZERO, 27),
      None,
      None,
    );
    let op: ExchangeOp<ExchangeAction> = ExchangeOp::for_action(request);
    let message = decode_raw_ws_message(
      r#"{"channel":"post","data":{"id":7,"response":{"type":"action","payload":{"status":"ok","response":{"type":"trailingStop","data":{"oid":77738308}}}}}}"#,
    )
    .unwrap();
    let post = message.unwrap_post();
    assert_eq!(post.id(), 7);
    let response = decode_post_operation(&op, &post).unwrap();
    assert_eq!(
      serde_json::to_value(response).unwrap(),
      serde_json::json!({
        "status": "ok",
        "response": { "type": "trailingStop", "data": { "oid": 77738308 } }
      })
    );

    let invalid = decode_raw_ws_message(
      r#"{"channel":"post","data":{"id":7,"response":{"type":"action","payload":{"status":"ok","response":{"type":"trailingStop","data":{}}}}}}"#,
    )
    .unwrap()
    .unwrap_post();
    assert!(decode_post_operation(&op, &invalid).is_err());
  }

  #[test]
  fn replacing_a_connection_resolves_posts_and_replays_only_subscriptions() {
    let config = WsSessionConfig::public_default()
      .with_ping_interval_ms(0)
      .with_outbound_rate_limit(0, 100);
    let mut session = WsSession::new(config);
    session.handle_connected(0);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));

    assert!(session.subscribe(Subscription::FastAssetCtxs).unwrap());
    assert_eq!(
      session.poll_transmit(0).unwrap().kind(),
      WsOutboundKind::Subscribe
    );
    let sent = session.post_operation(0, &AllMids).unwrap();
    assert_eq!(
      session.poll_transmit(0).unwrap().kind(),
      WsOutboundKind::Post(sent)
    );
    let queued = session.post_operation(0, &AllMids).unwrap();

    session.handle_connected(10);
    assert_eq!(session.inflight_post_count(), 0);
    let mut failures = Vec::new();
    let mut connected = 0;
    while let Some(event) = session.poll_event() {
      match event {
        WsEvent::PostFailed(failure) => failures.push((failure.id(), failure.reason())),
        WsEvent::Connected => connected += 1,
        WsEvent::Disconnected(_) => {}
        other => panic!("unexpected event: {other:?}"),
      }
    }
    assert_eq!(
      failures,
      [(sent, PostFailure::Unknown), (queued, PostFailure::NotSent)]
    );
    assert_eq!(connected, 1);
    assert_eq!(
      session.poll_transmit(10).unwrap().kind(),
      WsOutboundKind::Subscribe
    );
    assert!(session.poll_transmit(10).is_none());
  }

  #[test]
  fn session_subscription_lifecycle_canonical_ack_and_reconnect_replay() {
    let mut session = WsSession::with_defaults();
    let sub_l2 = Subscription::l2(btc());
    let sub_bbo = Subscription::bbo(eth());

    // Register before connect; nothing transmits while disconnected.
    assert!(session.subscribe(sub_l2.clone()).unwrap());
    assert!(!session.subscribe(sub_l2.clone()).unwrap());
    assert!(session.subscribe(sub_bbo.clone()).unwrap());
    assert_eq!(session.poll_transmit(0), None);
    assert_eq!(session.poll_timeout(), None);

    // Connect queues both subscriptions in FIFO order.
    session.handle_connected(1_000);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));
    let tx1 = session.poll_transmit(1_000).unwrap();
    assert_eq!(tx1.kind(), WsOutboundKind::Subscribe);
    assert!(tx1.as_str().contains(r#""type":"l2""#));
    let tx2 = session.poll_transmit(1_000).unwrap();
    assert_eq!(tx2.kind(), WsOutboundKind::Subscribe);
    assert!(tx2.as_str().contains(r#""type":"bbo""#));
    assert_eq!(session.poll_transmit(1_000), None);

    // Server ACKs `l2` with explicit `s: null, m: null` — canonicalization matches it!
    session
      .handle_text(
        1_050,
        r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"l2","c":"BTC","s":null,"m":null}}}"#,
      )
      .unwrap();
    assert_eq!(
      session.subscription_state(&sub_l2),
      Some(SubscriptionState::Active)
    );
    assert_eq!(session.active_subscription_count(), 1);
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Subscribed(s)) if s == sub_l2
    ));

    // Unsubscribe `bbo` while pending, then disconnect before unsubscribe ACK arrives.
    assert!(session.unsubscribe(&sub_bbo).unwrap());
    assert_eq!(
      session.subscription_state(&sub_bbo),
      Some(SubscriptionState::PendingUnsubscribe)
    );
    let unsub_tx = session.poll_transmit(1_100).unwrap();
    assert_eq!(unsub_tx.kind(), WsOutboundKind::Unsubscribe);

    // Inflight post fails on disconnect.
    let post_id = session.post_operation(1_150, &AllMids).unwrap();
    assert_eq!(session.inflight_post_count(), 1);
    let _post_tx = session.poll_transmit(1_150).unwrap();

    session.handle_disconnected();
    assert!(!session.is_connected());
    assert_eq!(session.inflight_post_count(), 0);
    // `bbo` was PendingUnsubscribe so it is dropped; `l2` resets to PendingSubscribe.
    assert_eq!(session.subscription_state(&sub_bbo), None);
    assert_eq!(
      session.subscription_state(&sub_l2),
      Some(SubscriptionState::PendingSubscribe)
    );
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Disconnected(None))
    ));
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::PostFailed(failure))
        if failure.id() == post_id && failure.reason() == PostFailure::Unknown
    ));

    // Reconnect replays `l2` automatically and does NOT replay `bbo`.
    session.handle_connected(5_000);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));
    let replay = session.poll_transmit(5_000).unwrap();
    assert_eq!(replay.kind(), WsOutboundKind::Subscribe);
    assert!(replay.as_str().contains(r#""type":"l2""#));
    assert_eq!(session.poll_transmit(5_000), None);
  }

  #[test]
  fn session_enforces_limits_and_outbound_rate_budget() {
    let config = WsSessionConfig::public_default()
      .with_max_subscriptions(3)
      .with_max_unique_users(2)
      .with_max_inflight_posts(1)
      .with_post_timeout_ms(60_000)
      .with_outbound_rate_limit(2, 60_000);
    let mut session = WsSession::new(config);

    let u1 = Address::from([1u8; 20]);
    let u2 = Address::from([2u8; 20]);
    let u3 = Address::from([3u8; 20]);

    // Post while disconnected fails with NotConnected.
    assert!(matches!(
      session.post_operation(0, &AllMids),
      Err(WsSessionError::NotConnected)
    ));

    // User 1 with two subscriptions only counts as 1 unique user.
    assert!(session.subscribe(Subscription::user_fills(u1)).unwrap());
    assert!(session.subscribe(Subscription::open_orders(u1)).unwrap());
    assert_eq!(session.unique_user_count(), 1);

    // User 2 hits max_unique_users = 2 and max_subscriptions = 3.
    assert!(session.subscribe(Subscription::user_fills(u2)).unwrap());
    assert_eq!(session.unique_user_count(), 2);

    // Exceeding max_subscriptions returns SubscriptionLimitExceeded.
    assert!(matches!(
      session.subscribe(Subscription::FastAssetCtxs),
      Err(WsSessionError::SubscriptionLimitExceeded(3))
    ));

    // Drop one subscription of u1, then try u3 -> UniqueUserLimitExceeded.
    assert!(session.unsubscribe(&Subscription::open_orders(u1)).unwrap());
    assert!(matches!(
      session.subscribe(Subscription::user_fills(u3)),
      Err(WsSessionError::UniqueUserLimitExceeded(2))
    ));

    // Connect and test outbound rate pacing (2 messages per 60_000 ms).
    session.handle_connected(10_000);
    // 2 subscriptions queued -> both transmit immediately.
    assert!(session.poll_transmit(10_000).is_some());
    assert!(session.poll_transmit(10_000).is_some());

    // Queue a post -> budget exhausted, so poll_transmit returns None and arms timeout.
    let id1 = session.post_operation(10_000, &AllMids).unwrap();
    assert_eq!(id1, 1);
    assert!(matches!(
      session.post_operation(10_000, &AllMids),
      Err(WsSessionError::InflightPostLimitExceeded(1))
    ));
    assert_eq!(session.poll_transmit(10_000), None);
    let wake = session.poll_timeout().unwrap();
    // 2 msgs / 60_000 ms => 30_000 ms per message -> unblock at 40_000 ms.
    assert_eq!(wake, 40_000);
    assert!(session.poll_transmit(39_999).is_none());
    assert_eq!(
      session.poll_transmit(40_000).unwrap().kind(),
      WsOutboundKind::Post(id1)
    );
  }

  fn session_with_spent_budget(post_timeout_ms: u64) -> WsSession {
    let config = WsSessionConfig::public_default()
      .with_ping_interval_ms(0)
      .with_post_timeout_ms(post_timeout_ms)
      .with_outbound_rate_limit(1, 100);
    let mut session = WsSession::new(config);
    session.handle_connected(0);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));
    assert!(session.subscribe(Subscription::FastAssetCtxs).unwrap());
    assert_eq!(
      session.poll_transmit(0).unwrap().kind(),
      WsOutboundKind::Subscribe
    );
    session
  }

  #[test]
  fn queued_post_cancellation_and_uncorrelated_answers_do_not_transmit() {
    let mut session = session_with_spent_budget(1_000);
    let queued = session.post_operation(0, &AllMids).unwrap();
    let answer = r#"{"channel":"post","data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":{}}}}}"#;
    session.handle_text_or_keep(1, answer).unwrap();
    assert!(matches!(
      session.poll_event_with_raw(),
      Some((WsEvent::PostResponse(response), None)) if response.id() == queued
    ));
    assert_eq!(session.inflight_post_count(), 1);
    assert!(session.cancel_queued_post(queued));
    assert!(!session.cancel_queued_post(queued));
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::PostFailed(failure))
        if failure.id() == queued && failure.reason() == PostFailure::NotSent
    ));
    assert!(session.poll_transmit(100).is_none());
    assert!(session.poll_event().is_none());
    assert_eq!(session.inflight_post_count(), 0);
  }

  #[test]
  fn malformed_correlated_reply_keeps_the_original_frame() {
    let config = WsSessionConfig::public_default()
      .with_ping_interval_ms(0)
      .with_outbound_rate_limit(0, 100);
    let mut session = WsSession::new(config);
    session.handle_connected(0);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));
    let id = session.post_operation(0, &AllMids).unwrap();
    assert_eq!(
      session.poll_transmit(0).unwrap().kind(),
      WsOutboundKind::Post(id)
    );
    assert!(!session.cancel_queued_post(id));
    let raw =
      r#"{ "data": { "id": 1, "response": {"type":"newKind", "payload":{}} }, "channel":"post" }"#;
    session.handle_text_or_keep(1, raw).unwrap();
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::PostFailed(failure))
        if failure.id() == id
          && failure.reason() == PostFailure::Unknown
          && failure.raw_response() == Some(raw)
    ));
    assert_eq!(session.inflight_post_count(), 0);
    assert!(session.poll_event().is_none());

    let unmatched =
      r#"{"channel":"post","data":{"id":99,"response":{"type":"newKind","payload":{}}}}"#;
    session.handle_text_or_keep(2, unmatched).unwrap();
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Unreadable(unreadable)) if unreadable.text() == unmatched
    ));
  }

  #[test]
  fn correlated_response_retains_frame_for_typed_decoding() {
    let mut session = WsSession::with_defaults();
    session.handle_connected(0);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));
    let id = session.post_operation(0, &AllMids).unwrap();
    assert_eq!(
      session.poll_transmit(0).unwrap().kind(),
      WsOutboundKind::Post(id)
    );
    let raw = r#"{ "channel":"post", "data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":{}}}} }"#;
    session.handle_text(1, raw).unwrap();
    assert!(matches!(
      session.poll_event_with_raw(),
      Some((WsEvent::PostResponse(response), Some(frame)))
        if response.id() == id && frame == raw
    ));
    assert_eq!(session.inflight_post_count(), 0);
  }

  #[test]
  fn expired_queued_post_never_transmits_or_spends_budget() {
    for timer_first in [true, false] {
      for deadline_check in [10, 100] {
        let mut session = session_with_spent_budget(10);
        let expired = session.post_operation(0, &AllMids).unwrap();
        assert!(session.poll_transmit(0).is_none());

        if deadline_check == 10 {
          if timer_first {
            session.handle_timeout(10);
          } else {
            assert!(session.poll_transmit(10).is_none());
          }
          assert!(matches!(
            session.poll_event(),
            Some(WsEvent::PostFailed(failure))
              if failure.id() == expired && failure.reason() == PostFailure::NotSent
          ));
          assert_eq!(session.inflight_post_count(), 0);
        }

        let live = session.post_operation(95, &AllMids).unwrap();
        if deadline_check == 100 && timer_first {
          session.handle_timeout(100);
        }
        assert_eq!(
          session.poll_transmit(100).unwrap().kind(),
          WsOutboundKind::Post(live),
          "timer_first={timer_first}, check={deadline_check}"
        );
        if deadline_check == 100 {
          assert!(matches!(
            session.poll_event(),
            Some(WsEvent::PostFailed(failure))
              if failure.id() == expired && failure.reason() == PostFailure::NotSent
          ));
        }
        assert!(session.poll_event().is_none());
        assert_eq!(session.inflight_post_count(), 1);
        assert_eq!(session.queued_outbound_count(), 0);
      }
    }
  }

  #[test]
  fn removing_expired_posts_preserves_fifo_for_live_posts() {
    let mut session = session_with_spent_budget(250);
    let expired = session.post_operation(0, &AllMids).unwrap();
    let first = session.post_operation(200, &AllMids).unwrap();
    let second = session.post_operation(201, &AllMids).unwrap();
    assert_eq!(
      session.poll_transmit(300).unwrap().kind(),
      WsOutboundKind::Post(first)
    );
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::PostFailed(failure))
        if failure.id() == expired && failure.reason() == PostFailure::NotSent
    ));
    assert_eq!(
      session.poll_transmit(400).unwrap().kind(),
      WsOutboundKind::Post(second)
    );
    assert!(session.poll_event().is_none());
    assert_eq!(session.inflight_post_count(), 2);
  }

  #[test]
  fn post_expiry_wins_a_tie_with_budget_refill() {
    for timer_first in [true, false] {
      let mut session = session_with_spent_budget(100);
      let expired = session.post_operation(0, &AllMids).unwrap();
      assert!(session.poll_transmit(0).is_none());
      let live = session.post_operation(95, &AllMids).unwrap();
      if timer_first {
        session.handle_timeout(100);
      }
      assert_eq!(
        session.poll_transmit(100).unwrap().kind(),
        WsOutboundKind::Post(live)
      );
      assert!(matches!(
        session.poll_event(),
        Some(WsEvent::PostFailed(failure))
          if failure.id() == expired && failure.reason() == PostFailure::NotSent
      ));
      assert!(session.poll_event().is_none());
      assert_eq!(session.inflight_post_count(), 1);
      assert_eq!(session.queued_outbound_count(), 0);
    }
  }

  #[test]
  fn sent_late_replies_and_disabled_post_timeouts_remain_observable() {
    let config = WsSessionConfig::public_default()
      .with_ping_interval_ms(0)
      .with_post_timeout_ms(10);
    let mut session = WsSession::new(config);
    session.handle_connected(0);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));
    let sent = session.post_operation(0, &AllMids).unwrap();
    assert_eq!(
      session.poll_transmit(0).unwrap().kind(),
      WsOutboundKind::Post(sent)
    );
    session.handle_timeout(10);
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::PostFailed(failure))
        if failure.id() == sent && failure.reason() == PostFailure::Unknown
    ));
    session
      .handle_text(
        11,
        r#"{"channel":"post","data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":{}}}}}"#,
      )
      .unwrap();
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::PostResponse(response)) if response.id() == sent
    ));
    assert!(session.poll_event().is_none());

    let mut session = session_with_spent_budget(0);
    let pending = session.post_operation(0, &AllMids).unwrap();
    session.handle_timeout(100);
    assert_eq!(
      session.poll_transmit(100).unwrap().kind(),
      WsOutboundKind::Post(pending)
    );
    assert_eq!(session.inflight_post_count(), 1);
    assert!(session.poll_event().is_none());
  }

  #[test]
  fn session_heartbeat_and_post_timeouts() {
    let config = WsSessionConfig::public_default()
      .with_ping_interval_ms(50_000)
      .with_pong_timeout_ms(10_000)
      .with_post_timeout_ms(15_000);
    let mut session = WsSession::new(config);
    session.handle_connected(1_000);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));

    // First deadline is ping at 51_000.
    assert_eq!(session.poll_timeout(), Some(51_000));

    // Inbound message at 20_000 defers ping deadline to 70_000.
    session
      .handle_text(
        20_000,
        r#"{"channel":"notification","data":{"notification":"hello"}}"#,
      )
      .unwrap();
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Message(WsMessage::Notification(_)))
    ));
    assert_eq!(session.poll_timeout(), Some(70_000));

    // Post at 25_000 creates an earlier deadline at 40_000.
    let id = session.post_operation(25_000, &AllMids).unwrap();
    let _ = session.poll_transmit(25_000).unwrap();
    assert_eq!(session.poll_timeout(), Some(40_000));

    // Timeout at 40_000 expires the post.
    session.handle_timeout(40_000);
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::PostFailed(failure))
        if failure.id() == id && failure.reason() == PostFailure::Unknown
    ));
    assert_eq!(session.inflight_post_count(), 0);
    assert_eq!(session.poll_timeout(), Some(70_000));

    // Silence until 70_000 queues a ping.
    session.handle_timeout(70_000);
    let ping = session.poll_transmit(70_000).unwrap();
    assert_eq!(ping.kind(), WsOutboundKind::Ping);
    assert_eq!(ping.as_str(), r#"{"method":"ping"}"#);
    // Pong deadline is 70_000 + 10_000 = 80_000.
    assert_eq!(session.poll_timeout(), Some(80_000));

    // Pong arrives at 70_042 -> reports RTT 42ms.
    session
      .handle_text(70_042, r#"{"channel":"pong"}"#)
      .unwrap();
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Pong(Some(42)))
    ));
    assert_eq!(session.poll_timeout(), Some(120_042));

    // Next ping goes unanswered -> emits HeartbeatTimeout.
    session.handle_timeout(120_042);
    let _ = session.poll_transmit(120_042).unwrap();
    assert_eq!(session.poll_timeout(), Some(130_042));
    session.handle_timeout(130_042);
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::HeartbeatTimeout)
    ));
  }

  #[test]
  fn a_break_is_told_before_its_consequences() {
    let mut session = WsSession::with_defaults();
    session.handle_connected(1_000);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));

    let post_id = session.post_operation(1_010, &AllMids).unwrap();
    let _ = session.poll_transmit(1_010).unwrap();

    session.handle_disconnected_because("closed by the server");
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Disconnected(Some(reason))) if reason == "closed by the server"
    ));
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::PostFailed(failure))
        if failure.id() == post_id && failure.reason() == PostFailure::Unknown
    ));
    assert!(session.poll_event().is_none());
  }

  #[test]
  fn a_break_is_told_once() {
    let mut session = WsSession::with_defaults();
    session.handle_disconnected();
    assert!(session.poll_event().is_none());

    session.handle_connected(1_000);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));

    session.handle_disconnected();
    session.handle_disconnected();
    session.handle_disconnected_because("duplicate");
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Disconnected(None))
    ));
    assert!(session.poll_event().is_none());
  }

  #[test]
  fn an_unknown_channel_is_kept() {
    let mut session = WsSession::with_defaults();
    session.handle_connected(1_000);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));

    let raw = r#"{"channel":"new","data":{}}"#;
    session.handle_text_or_keep(1_050, raw).unwrap();
    let unreadable = session.poll_event().unwrap().unwrap_unreadable();
    assert_eq!(unreadable.text(), raw);
    assert!(!unreadable.error().is_empty());
    let cloned = unreadable.clone();
    assert_eq!(cloned.into_text().as_str(), raw);
    assert!(!unreadable.into_error().is_empty());

    // Subsequent valid frames decode normally.
    session
      .handle_text_or_keep(
        1_100,
        r#"{"channel":"notification","data":{"notification":"after"}}"#,
      )
      .unwrap();
    assert!(matches!(
      session.poll_event(),
      Some(WsEvent::Message(WsMessage::Notification(n))) if n.notification() == "after"
    ));

    // Direct `handle_text` still returns the decode error without queuing an event.
    assert!(matches!(
      session.handle_text(1_150, raw),
      Err(WsSessionError::Decode(_))
    ));
    assert!(session.poll_event().is_none());

    // Large unreadable payloads are kept whole without truncation.
    let large = format!(r#"{{"channel":"new","data":"{}"}}"#, "x".repeat(1_024));
    session.handle_text_or_keep(1_200, &large).unwrap();
    let kept = session.poll_event().unwrap().unwrap_unreadable();
    assert_eq!(kept.text(), large.as_str());
  }

  #[test]
  fn an_unreadable_frame_is_a_sign_of_life() {
    let mut session = WsSession::with_defaults();
    session.handle_connected(0);
    assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));

    let raw = r#"{"channel":"new","data":{}}"#;
    for step in 1..=6u64 {
      let now_ms = step * 10_000;
      session.handle_timeout(now_ms);
      assert_eq!(session.poll_transmit(now_ms), None);

      session.handle_text_or_keep(now_ms, raw).unwrap();
      assert!(matches!(session.poll_event(), Some(WsEvent::Unreadable(_))));
      assert_eq!(
        session.poll_timeout(),
        Some(now_ms + DEFAULT_PING_INTERVAL_MS)
      );
    }

    session.handle_timeout(60_000);
    assert_eq!(session.poll_transmit(60_000), None);
    assert!(session.poll_event().is_none());

    // Direct `handle_text` also refreshes inbound liveness even when returning an error.
    assert!(matches!(
      session.handle_text(100_000, raw),
      Err(WsSessionError::Decode(_))
    ));
    assert_eq!(
      session.poll_timeout(),
      Some(100_000 + DEFAULT_PING_INTERVAL_MS)
    );
    session.handle_timeout(110_000);
    assert_eq!(session.poll_transmit(110_000), None);
  }

  #[cfg(feature = "deflate")]
  #[test]
  fn deflate_official_vector_and_live_l2_diffs_and_zip_bomb_guard() {
    use hypercurl_types::ws::PatchField;

    // Official test vector verbatim from Hyperliquid docs `subscriptions.md`:
    let official_b64 =
      "q1ZyCnFWsqpWyk0syg6oULJSsjQ3NTDQM1Wq1VFyDfFAkTI2MzXQMwJLVVRWWfmFuTiiyBuamOoZKdXWAgA=";
    let fast = decode_fast_asset_ctxs(official_b64).unwrap();
    assert_eq!(fast.len(), 3);
    assert_eq!(fast[0].coin().to_string(), "BTC");
    assert_eq!(
      fast[0].ctx().mark_px(),
      Some(&"97500.5".parse::<Decimal>().unwrap())
    );
    assert_eq!(fast[0].ctx().mid_px(), PatchField::Unchanged);
    assert_eq!(fast[1].coin().to_string(), "ETH");
    assert_eq!(fast[2].coin().to_string(), "xyz:NVDA");

    // Output limit guard rejects payloads exceeding max_bytes.
    assert!(matches!(
      decompress_raw_deflate_base64_with_limit(official_b64, 16),
      Err(WsDecompressError::OutputLimitExceeded(16))
    ));

    // Invalid base64 & invalid deflate errors.
    assert!(matches!(
      decompress_raw_deflate_base64("not-valid-base64!!!"),
      Err(WsDecompressError::Base64(_))
    ));
    assert!(matches!(
      decompress_raw_deflate_base64("AAAA"),
      Err(WsDecompressError::Deflate(_))
    ));

    // Live mainnet BTC `l2` snapshot + 2 real compressed diffs captured from wss://api.hyperliquid.xyz/ws!
    let live_snap = r#"{"channel":"l2","data":{"s":{"coin":"BTC","time":1796567054599,"levels":[[{"px":"45981.0","sz":"0.002","n":1},{"px":"45975.0","sz":"0.087","n":1},{"px":"45974.0","sz":"0.087","n":1},{"px":"45973.0","sz":"0.19575","n":2},{"px":"45972.0","sz":"0.093","n":2},{"px":"45971.0","sz":"0.96312","n":3},{"px":"45970.0","sz":"0.09301","n":2},{"px":"45969.0","sz":"0.96316","n":3},{"px":"45968.0","sz":"0.22445","n":2},{"px":"45967.0","sz":"0.11419","n":2},{"px":"45966.0","sz":"0.66598","n":2},{"px":"45965.0","sz":"1.68076","n":4},{"px":"45964.0","sz":"0.55982","n":5},{"px":"45963.0","sz":"1.18507","n":5},{"px":"45962.0","sz":"1.31654","n":5},{"px":"45961.0","sz":"0.71605","n":6},{"px":"45960.0","sz":"3.12113","n":17},{"px":"45959.0","sz":"4.75259","n":10},{"px":"45958.0","sz":"2.37954","n":9},{"px":"45957.0","sz":"2.28724","n":5}],[{"px":"45982.0","sz":"15.97699","n":58},{"px":"45983.0","sz":"4.02566","n":13},{"px":"45984.0","sz":"7.02325","n":13},{"px":"45985.0","sz":"1.26385","n":5},{"px":"45986.0","sz":"19.60491","n":27},{"px":"45987.0","sz":"19.45755","n":54},{"px":"45988.0","sz":"1.34233","n":6},{"px":"45989.0","sz":"1.06616","n":6},{"px":"45990.0","sz":"2.10795","n":5},{"px":"45991.0","sz":"0.36559","n":2},{"px":"45992.0","sz":"1.58546","n":10},{"px":"45993.0","sz":"1.42041","n":5},{"px":"45994.0","sz":"0.91082","n":8},{"px":"45995.0","sz":"2.9668","n":6},{"px":"45996.0","sz":"31.20743","n":10},{"px":"45997.0","sz":"4.21158","n":6},{"px":"45998.0","sz":"1.18265","n":6},{"px":"45999.0","sz":"2.35963","n":7},{"px":"46000.0","sz":"0.84588","n":8},{"px":"46001.0","sz":"1.12634","n":5}]]}}}"#;
    let live_diff_1 = r#"{"channel":"l2","data":{"c":"XZSxjh0xCEX/xbWFuGAwvDL5hXSrqdKmiJJ0q/33+K2e7GG7GZ0BwwHPe/vZHu3bj++tt3/tgZluPtkMGr39ao+3t/f2e30yLKcRt97+rjcnAbO2j34oNmXiVMadem4qxIwphcamTKI8rNB5ow6JUajfaPjQWeipGZTCX84dt1hXzSixuikICa6ZVx8vG0IQeAnFDmWakiiqfAl6hSpFJEpDdlflmSXUjiklHmHFo819LMgjLO9F2TG1yvtUcfXbeA+WlRpSOpontRB0SEk9T1lMKsKlo3k6UjJXFM1xbKwnZ6sUuyWhkCklc8imEJrBRUcsRS/PTMIqZa3iDF/JBFbGG7YzM2HEqFX5pkLDUPuN4wrEy1UZYdxdOWRUelyBYMGl5uR9LigDda8SmzKt+5rFRsqmz1iJ0m8eVyCsAZbrm8cVk9vIshtpO/MgDXmee129/Xn+PnjtGEaHdXjH7IiOvK6P/w=="}}"#;
    let live_diff_2 = r#"{"channel":"l2","data":{"c":"XZQ9bt1ADITvsrVAkLv8fWVyhXSGqrQpAtud4bubLrxLvkoQPg05HBL6GH/HY/z683tc4308yEJFDUXycY1/4/Hy8jH+5ycsYQI4rvGWb0TAbrjG53Uwb4yA0dkqbLnNJpwFkvjkRqlQ0yXeaLb68QTCTamxlQSEQVKVapsicKg1w6qbEkyiFU17kliw3J+0NYhFbl17oiBgl25q7rYCLoF9INpUYS1SbaZw0wlC01vIUsPgCLOqFd/aXK0hRhefNAxmLiEb31e5DN1yBGbCpjYrlHBhG9lOa8wtPdNjOys7cnY+J+e4K1MG4rNV9hMXQvjkdjk+tzZptu2Vz4YRRKntweu4rqq9bR2XXVfX1nGXO7WovI5LKN6OMrBYVpa+w6jjMnuPKubWEqhZMxVrQ8x7RmsDBRfKi70lFSepCVPxyfKJitI9PaURNav8w3yXvu9rvH7/ePLC7PL7/vwC"}}"#;

    let snap_l2 = decode_l2(decode_raw_ws_message(live_snap).unwrap().unwrap_l2()).unwrap();
    let mut book = L2BookState::from_snapshot(&snap_l2.unwrap_snapshot());
    assert_eq!(book.bids().len(), 20);
    assert_eq!(book.asks().len(), 20);
    assert_eq!(
      book.best_bid().unwrap().px(),
      &"45981.0".parse::<Decimal>().unwrap()
    );
    assert_eq!(
      book.best_ask().unwrap().px(),
      &"45982.0".parse::<Decimal>().unwrap()
    );

    let diff1 = decode_l2(decode_raw_ws_message(live_diff_1).unwrap().unwrap_l2())
      .unwrap()
      .unwrap_diff();
    book.apply_diff(&diff1).unwrap();
    assert_eq!(book.bids().len(), 20);
    assert_eq!(book.asks().len(), 20);
    assert_eq!(
      book.best_bid().unwrap().px(),
      &"45975.0".parse::<Decimal>().unwrap()
    );
    assert_eq!(
      book.best_ask().unwrap().px(),
      &"45976.0".parse::<Decimal>().unwrap()
    );

    let diff2 = decode_l2(decode_raw_ws_message(live_diff_2).unwrap().unwrap_l2())
      .unwrap()
      .unwrap_diff();
    book.apply_diff(&diff2).unwrap();
    assert_eq!(book.bids().len(), 20);
    assert_eq!(book.asks().len(), 20);
    assert_eq!(
      book.best_bid().unwrap().px(),
      &"45975.0".parse::<Decimal>().unwrap()
    );
    assert_eq!(
      book.best_bid().unwrap().sz(),
      &"11.48703".parse::<Decimal>().unwrap()
    );
    assert_eq!(
      book.best_ask().unwrap().px(),
      &"45976.0".parse::<Decimal>().unwrap()
    );
    assert_eq!(
      book.asks().last().unwrap().px(),
      &"45997.0".parse::<Decimal>().unwrap()
    );
  }
}
