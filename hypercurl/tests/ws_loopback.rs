#![cfg(any(feature = "tungstenite", feature = "tokio-tungstenite"))]
#![allow(clippy::result_large_err)]

#[cfg(feature = "tungstenite")]
mod sync_loopback {
  use core::time::Duration;
  use std::{
    net::TcpListener,
    sync::{
      Arc,
      atomic::{AtomicUsize, Ordering},
    },
    thread,
  };

  use hypercurl::{
    info::perps::PerpsMarketIdentifier,
    proto::http::info::AllMids,
    ws::{Client, ReconnectPolicy, Subscription, WsEvent, WsMessage, WsOptions, WsSessionConfig},
  };
  use tungstenite::{
    Message,
    handshake::server::{Request, Response},
  };

  #[test]
  fn tungstenite_client_handles_auth_headers_stream_post_ping_and_reconnect_replay() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let conn_count = Arc::new(AtomicUsize::new(0));
    let conn_count_srv = Arc::clone(&conn_count);

    let server = thread::spawn(move || {
      // Connection 1: check handshake headers, reply to subscribe + post + ping, then drop socket.
      let (stream1, _) = listener.accept().unwrap();
      let mut ws1 = tungstenite::accept_hdr(stream1, |req: &Request, resp: Response| {
        assert_eq!(
          req.headers().get("authorization").unwrap(),
          "Bearer sync-test-token"
        );
        assert_eq!(req.headers().get("x-api-key").unwrap(), "sync-key");
        assert_eq!(
          req.headers().get("user-agent").unwrap(),
          "hypercurl-sync-test"
        );
        Ok(resp)
      })
      .unwrap();
      conn_count_srv.fetch_add(1, Ordering::SeqCst);

      // Expect subscribe bbo BTC.
      let sub_msg = ws1.read().unwrap().into_text().unwrap();
      assert!(sub_msg.contains(r#""method":"subscribe""#));
      ws1
        .send(Message::Text(
          r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"bbo","coin":"BTC"}}}"#
            .into(),
        ))
        .unwrap();

      // Expect post allMids; interleave a bbo update before sending the post response!
      let post_msg = ws1.read().unwrap().into_text().unwrap();
      assert!(post_msg.contains(r#""method":"post""#));
      ws1
        .send(Message::Text(
          r#"{"channel":"bbo","data":{"coin":"BTC","time":1796566881978,"bbo":[{"px":"46039.0","sz":"19.1","n":76},{"px":"46040.0","sz":"1.0","n":1}]}}"#
            .into(),
        ))
        .unwrap();
      ws1
        .send(Message::Text(
          r#"{"channel":"post","data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":{"BTC":"46039.5"}}}}}"#
            .into(),
        ))
        .unwrap();

      // Wait for automatic ping triggered by short ping_interval_ms, reply pong, then close!
      let ping_msg = ws1.read().unwrap().into_text().unwrap();
      assert_eq!(ping_msg.as_str(), r#"{"method":"ping"}"#);
      ws1
        .send(Message::Text(r#"{"channel":"pong"}"#.into()))
        .unwrap();
      ws1.close(None).unwrap();
      drop(ws1);

      // Connection 2 (after automatic reconnect): expect replayed subscribe!
      let (stream2, _) = listener.accept().unwrap();
      let mut ws2 = tungstenite::accept(stream2).unwrap();
      conn_count_srv.fetch_add(1, Ordering::SeqCst);

      let replay_msg = ws2.read().unwrap().into_text().unwrap();
      assert!(replay_msg.contains(r#""type":"bbo""#));
      ws2
        .send(Message::Text(
          r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"bbo","coin":"BTC"}}}"#
            .into(),
        ))
        .unwrap();
      let _ = ws2.read();
    });

    let btc: hypercurl::info::MarketIdentifier =
      "BTC".parse::<PerpsMarketIdentifier>().unwrap().into();
    let options = WsOptions::mainnet()
      .with_ws_url(format!("ws://{addr}/ws"))
      .with_bearer_token("sync-test-token")
      .unwrap()
      .with_header("x-api-key", "sync-key")
      .unwrap()
      .with_user_agent("hypercurl-sync-test")
      .with_session_config(
        WsSessionConfig::public_default()
          .with_ping_interval_ms(40)
          .with_pong_timeout_ms(2_000),
      )
      .with_reconnect_policy(
        ReconnectPolicy::exponential(
          Duration::from_millis(10),
          Duration::from_millis(50),
          Some(3),
        )
        .unwrap(),
      );

    let mut client = Client::connect_options(&options).unwrap();
    assert!(matches!(client.next_event().unwrap(), WsEvent::Connected));
    assert!(client.subscribe(Subscription::bbo(btc.clone())).unwrap());
    assert!(matches!(
      client.next_event().unwrap(),
      WsEvent::Subscribed(Subscription::Bbo(_))
    ));

    let mids = client.execute_op(&AllMids).unwrap();
    assert_eq!(mids.len(), 1);

    // Interleaved BBO message arrived during execute_op and must still be delivered!
    assert!(matches!(
      client.next_event().unwrap(),
      WsEvent::Message(WsMessage::Bbo(_))
    ));

    // Automatic heartbeat ping -> pong after ~40ms of silence.
    assert!(matches!(
      client.next_event().unwrap(),
      WsEvent::Pong(Some(_))
    ));

    // Server closed connection -> Disconnected -> automatic reconnect -> Connected -> subscription replayed -> ACK!
    assert!(matches!(
      client.next_event().unwrap(),
      WsEvent::Disconnected(Some(_))
    ));
    assert!(matches!(client.next_event().unwrap(), WsEvent::Connected));
    assert!(matches!(
      client.next_event().unwrap(),
      WsEvent::Subscribed(Subscription::Bbo(_))
    ));

    client.close().unwrap();
    server.join().unwrap();
    assert_eq!(conn_count.load(Ordering::SeqCst), 2);
  }

  /// Read-only live mainnet `wss://api.hyperliquid.xyz/ws` smoke test verifying `rustls`
  /// (`aws-lc-rs` + `webpki-roots`) TLS handshake, `bbo` subscription, and `allMids` post RPC.
  #[test]
  #[ignore = "requires live network access to wss://api.hyperliquid.xyz/ws"]
  fn live_mainnet_tungstenite_bbo_and_all_mids_post() {
    let btc: hypercurl::info::MarketIdentifier =
      "BTC".parse::<PerpsMarketIdentifier>().unwrap().into();
    let mut client = Client::connect_mainnet().unwrap();
    assert!(client.subscribe(Subscription::bbo(btc)).unwrap());

    let mids = client.execute_op(&AllMids).unwrap();
    assert!(!mids.is_empty());

    let mut saw_sub = false;
    let mut saw_bbo = false;
    for _ in 0..20 {
      match client.next_event().unwrap() {
        WsEvent::Subscribed(Subscription::Bbo(_)) => saw_sub = true,
        WsEvent::Message(WsMessage::Bbo(_)) => saw_bbo = true,
        _ => {}
      }
      if saw_sub && saw_bbo {
        break;
      }
    }
    assert!(saw_sub, "expected subscriptionResponse for bbo");
    assert!(saw_bbo, "expected live bbo message");
    client.close().unwrap();
  }

  /// Read-only live testnet `wss://api.hyperliquid-testnet.xyz/ws` smoke test verifying `rustls`
  /// TLS handshake, `bbo` subscription, `l2` incremental book (when `deflate` is enabled), and
  /// `allMids` post RPC against Hyperliquid Testnet.
  #[test]
  #[ignore = "requires live network access to wss://api.hyperliquid-testnet.xyz/ws"]
  fn live_testnet_tungstenite_bbo_l2_and_all_mids_post() {
    let btc: hypercurl::info::MarketIdentifier =
      "BTC".parse::<PerpsMarketIdentifier>().unwrap().into();
    let mut client = Client::connect_testnet().unwrap();
    assert!(client.subscribe(Subscription::bbo(btc.clone())).unwrap());
    assert!(client.subscribe(Subscription::l2(btc)).unwrap());
    assert!(client.subscribe(Subscription::FastAssetCtxs).unwrap());

    let mids = client.execute_op(&AllMids).unwrap();
    assert!(!mids.is_empty());

    let mut saw_bbo_sub = false;
    let mut saw_l2_sub = false;
    let mut saw_fast_sub = false;
    let mut saw_fast_msg = false;
    #[cfg(feature = "deflate")]
    let mut l2_book: Option<hypercurl::ws::L2BookState> = None;
    let mut saw_l2_snap = false;

    for _ in 0..40 {
      match client.next_event().unwrap() {
        WsEvent::Subscribed(Subscription::Bbo(_)) => saw_bbo_sub = true,
        WsEvent::Subscribed(Subscription::L2(_)) => saw_l2_sub = true,
        WsEvent::Subscribed(Subscription::FastAssetCtxs) => saw_fast_sub = true,
        WsEvent::Message(WsMessage::FastAssetCtxs(encoded)) => {
          #[cfg(feature = "deflate")]
          {
            let fast = hypercurl::ws::decode_fast_asset_ctxs(&encoded).unwrap();
            assert!(!fast.is_empty());
          }
          #[cfg(not(feature = "deflate"))]
          assert!(!encoded.is_empty());
          saw_fast_msg = true;
        }
        WsEvent::Message(WsMessage::L2(payload)) => {
          #[cfg(feature = "deflate")]
          match hypercurl::ws::decode_l2(payload).unwrap() {
            hypercurl::ws::DecodedWsL2::Snapshot(snap) => {
              l2_book = Some(hypercurl::ws::L2BookState::from_snapshot(&snap));
              saw_l2_snap = true;
            }
            hypercurl::ws::DecodedWsL2::Diff(diff) => {
              if let Some(book) = l2_book.as_mut() {
                book.apply_diff(&diff).unwrap();
              }
            }
            _ => {}
          }
          #[cfg(not(feature = "deflate"))]
          {
            saw_l2_snap |= payload.is_snapshot();
          }
        }
        _ => {}
      }
      if saw_bbo_sub && saw_l2_sub && saw_fast_sub && saw_fast_msg && saw_l2_snap {
        break;
      }
    }
    assert!(saw_bbo_sub, "expected testnet subscriptionResponse for bbo");
    assert!(saw_l2_sub, "expected testnet subscriptionResponse for l2");
    assert!(
      saw_fast_sub,
      "expected testnet subscriptionResponse for fastAssetCtxs"
    );
    assert!(saw_fast_msg, "expected live testnet fastAssetCtxs frame");
    assert!(saw_l2_snap, "expected live testnet l2 snapshot");
    client.close().unwrap();
  }
}

#[cfg(feature = "tokio-tungstenite")]
mod async_loopback {
  use core::time::Duration;
  use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
  };

  use futures_util::{SinkExt, StreamExt};
  use hypercurl::{
    info::perps::PerpsMarketIdentifier,
    proto::http::info::AllMids,
    ws::{
      AsyncClient, ReconnectPolicy, Subscription, WsEvent, WsMessage, WsOptions, WsSessionConfig,
    },
  };
  use tokio::net::TcpListener;
  use tokio_tungstenite::tungstenite::{
    Message,
    handshake::server::{Request, Response},
  };

  #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
  async fn tokio_tungstenite_client_handles_split_post_ping_and_reconnect_replay() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let conn_count = Arc::new(AtomicUsize::new(0));
    let conn_count_srv = Arc::clone(&conn_count);

    let server = tokio::spawn(async move {
      // Connection 1: check handshake headers.
      let (stream1, _) = listener.accept().await.unwrap();
      let mut ws1 =
        tokio_tungstenite::accept_hdr_async(stream1, |req: &Request, resp: Response| {
          assert_eq!(
            req.headers().get("authorization").unwrap(),
            "Bearer async-test-token"
          );
          assert_eq!(req.headers().get("x-api-key").unwrap(), "async-key");
          assert_eq!(
            req.headers().get("user-agent").unwrap(),
            "hypercurl-async-test"
          );
          Ok(resp)
        })
        .await
        .unwrap();
      conn_count_srv.fetch_add(1, Ordering::SeqCst);

      let sub_msg = ws1.next().await.unwrap().unwrap().into_text().unwrap();
      assert!(sub_msg.contains(r#""method":"subscribe""#));
      ws1
        .send(Message::Text(
          r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"bbo","coin":"BTC"}}}"#
            .into(),
        ))
        .await
        .unwrap();

      let post_msg = ws1.next().await.unwrap().unwrap().into_text().unwrap();
      assert!(post_msg.contains(r#""method":"post""#));
      // Push a streaming BBO frame before the post response to prove split event routing.
      ws1
        .send(Message::Text(
          r#"{"channel":"bbo","data":{"coin":"BTC","time":1796566881978,"bbo":[{"px":"46039.0","sz":"19.1","n":76},{"px":"46040.0","sz":"1.0","n":1}]}}"#
            .into(),
        ))
        .await
        .unwrap();
      ws1
        .send(Message::Text(
          r#"{"channel":"post","data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":{"BTC":"46039.5","@107":"62.096"}}}}}"#
            .into(),
        ))
        .await
        .unwrap();

      // Expect automatic ping -> send pong -> close to trigger reconnect.
      let ping_msg = ws1.next().await.unwrap().unwrap().into_text().unwrap();
      assert_eq!(ping_msg.as_str(), r#"{"method":"ping"}"#);
      ws1
        .send(Message::Text(r#"{"channel":"pong"}"#.into()))
        .await
        .unwrap();
      ws1.close(None).await.unwrap();
      drop(ws1);

      // Connection 2: verify automatic subscription replay!
      let (stream2, _) = listener.accept().await.unwrap();
      let mut ws2 = tokio_tungstenite::accept_async(stream2).await.unwrap();
      conn_count_srv.fetch_add(1, Ordering::SeqCst);

      let replay_msg = ws2.next().await.unwrap().unwrap().into_text().unwrap();
      assert!(replay_msg.contains(r#""type":"bbo""#));
      ws2
        .send(Message::Text(
          r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"bbo","coin":"BTC"}}}"#
            .into(),
        ))
        .await
        .unwrap();
      let _ = ws2.next().await;
    });

    let btc: hypercurl::info::MarketIdentifier =
      "BTC".parse::<PerpsMarketIdentifier>().unwrap().into();
    let options = WsOptions::mainnet()
      .with_ws_url(format!("ws://{addr}/ws"))
      .with_bearer_token("async-test-token")
      .unwrap()
      .with_header("x-api-key", "async-key")
      .unwrap()
      .with_user_agent("hypercurl-async-test")
      .with_session_config(
        WsSessionConfig::public_default()
          .with_ping_interval_ms(40)
          .with_pong_timeout_ms(2_000),
      )
      .with_reconnect_policy(
        ReconnectPolicy::exponential(
          Duration::from_millis(10),
          Duration::from_millis(50),
          Some(3),
        )
        .unwrap(),
      );

    let client = AsyncClient::connect_options(&options).await.unwrap();
    let (handle, mut events) = client.split();

    assert!(matches!(events.recv().await, Some(WsEvent::Connected)));
    assert!(handle.subscribe(Subscription::bbo(btc)).await.unwrap());
    assert!(matches!(
      events.recv().await,
      Some(WsEvent::Subscribed(Subscription::Bbo(_)))
    ));

    // Concurrent RPC via cloned handle while streaming frames flow into `events`!
    let handle2 = handle.clone();
    let mids = handle2.execute_op(&AllMids).await.unwrap();
    assert_eq!(mids.len(), 2);

    assert!(matches!(
      events.recv().await,
      Some(WsEvent::Message(WsMessage::Bbo(_)))
    ));
    assert!(matches!(events.recv().await, Some(WsEvent::Pong(Some(_)))));
    // Reconnect -> Disconnected -> Connected -> automatic replay ACK!
    assert!(matches!(
      events.recv().await,
      Some(WsEvent::Disconnected(Some(_)))
    ));
    assert!(matches!(events.recv().await, Some(WsEvent::Connected)));
    assert!(matches!(
      events.recv().await,
      Some(WsEvent::Subscribed(Subscription::Bbo(_)))
    ));

    handle.close().await;
    server.await.unwrap();
    assert_eq!(conn_count.load(Ordering::SeqCst), 2);
  }

  /// Read-only live mainnet `wss://api.hyperliquid.xyz/ws` smoke test verifying async `rustls`
  /// (`aws-lc-rs` + `webpki-roots`) TLS handshake, `.split()`, `bbo` stream, and `allMids` post.
  #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
  #[ignore = "requires live network access to wss://api.hyperliquid.xyz/ws"]
  async fn live_mainnet_tokio_tungstenite_bbo_and_all_mids_post() {
    let btc: hypercurl::info::MarketIdentifier =
      "BTC".parse::<PerpsMarketIdentifier>().unwrap().into();
    let client = AsyncClient::connect_mainnet().await.unwrap();
    let (handle, mut events) = client.split();

    assert!(handle.subscribe(Subscription::bbo(btc)).await.unwrap());
    let mids = handle.execute_op(&AllMids).await.unwrap();
    assert!(!mids.is_empty());

    let mut saw_sub = false;
    let mut saw_bbo = false;
    for _ in 0..20 {
      match events.recv().await.unwrap() {
        WsEvent::Subscribed(Subscription::Bbo(_)) => saw_sub = true,
        WsEvent::Message(WsMessage::Bbo(_)) => saw_bbo = true,
        _ => {}
      }
      if saw_sub && saw_bbo {
        break;
      }
    }
    assert!(saw_sub, "expected subscriptionResponse for bbo");
    assert!(saw_bbo, "expected live bbo message");
    handle.close().await;
  }

  /// Read-only live testnet `wss://api.hyperliquid-testnet.xyz/ws` smoke test verifying async
  /// `rustls` TLS handshake, `.split()`, `bbo`/`l2`/`fastAssetCtxs` streams, and `allMids` post.
  #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
  #[ignore = "requires live network access to wss://api.hyperliquid-testnet.xyz/ws"]
  async fn live_testnet_tokio_tungstenite_bbo_l2_and_all_mids_post() {
    let btc: hypercurl::info::MarketIdentifier =
      "BTC".parse::<PerpsMarketIdentifier>().unwrap().into();
    let client = AsyncClient::connect_testnet().await.unwrap();
    let (handle, mut events) = client.split();

    assert!(
      handle
        .subscribe(Subscription::bbo(btc.clone()))
        .await
        .unwrap()
    );
    assert!(handle.subscribe(Subscription::l2(btc)).await.unwrap());
    assert!(handle.subscribe(Subscription::FastAssetCtxs).await.unwrap());

    let mids = handle.execute_op(&AllMids).await.unwrap();
    assert!(!mids.is_empty());

    let mut saw_bbo_sub = false;
    let mut saw_l2_sub = false;
    let mut saw_fast_sub = false;
    let mut saw_fast_msg = false;
    #[cfg(feature = "deflate")]
    let mut l2_book: Option<hypercurl::ws::L2BookState> = None;
    let mut saw_l2_snap = false;

    for _ in 0..40 {
      match events.recv().await.unwrap() {
        WsEvent::Subscribed(Subscription::Bbo(_)) => saw_bbo_sub = true,
        WsEvent::Subscribed(Subscription::L2(_)) => saw_l2_sub = true,
        WsEvent::Subscribed(Subscription::FastAssetCtxs) => saw_fast_sub = true,
        WsEvent::Message(WsMessage::FastAssetCtxs(encoded)) => {
          #[cfg(feature = "deflate")]
          {
            let fast = hypercurl::ws::decode_fast_asset_ctxs(&encoded).unwrap();
            assert!(!fast.is_empty());
          }
          #[cfg(not(feature = "deflate"))]
          assert!(!encoded.is_empty());
          saw_fast_msg = true;
        }
        WsEvent::Message(WsMessage::L2(payload)) => {
          #[cfg(feature = "deflate")]
          match hypercurl::ws::decode_l2(payload).unwrap() {
            hypercurl::ws::DecodedWsL2::Snapshot(snap) => {
              l2_book = Some(hypercurl::ws::L2BookState::from_snapshot(&snap));
              saw_l2_snap = true;
            }
            hypercurl::ws::DecodedWsL2::Diff(diff) => {
              if let Some(book) = l2_book.as_mut() {
                book.apply_diff(&diff).unwrap();
              }
            }
            _ => {}
          }
          #[cfg(not(feature = "deflate"))]
          {
            saw_l2_snap |= payload.is_snapshot();
          }
        }
        _ => {}
      }
      if saw_bbo_sub && saw_l2_sub && saw_fast_sub && saw_fast_msg && saw_l2_snap {
        break;
      }
    }
    assert!(saw_bbo_sub, "expected testnet subscriptionResponse for bbo");
    assert!(saw_l2_sub, "expected testnet subscriptionResponse for l2");
    assert!(
      saw_fast_sub,
      "expected testnet subscriptionResponse for fastAssetCtxs"
    );
    assert!(saw_fast_msg, "expected live testnet fastAssetCtxs frame");
    assert!(saw_l2_snap, "expected live testnet l2 snapshot");
    handle.close().await;
  }
}

#[cfg(all(feature = "tungstenite", feature = "tokio-tungstenite"))]
#[test]
fn both_clients_tell_a_reconnect() {
  use core::time::Duration;
  use std::{net::TcpListener as StdTcpListener, thread};

  use hypercurl::{
    info::perps::PerpsMarketIdentifier,
    ws::{AsyncClient, Client, ReconnectPolicy, Subscription, WsEvent, WsOptions},
  };

  let btc: hypercurl::info::MarketIdentifier =
    "BTC".parse::<PerpsMarketIdentifier>().unwrap().into();
  let eth: hypercurl::info::MarketIdentifier =
    "ETH".parse::<PerpsMarketIdentifier>().unwrap().into();
  let sub_bbo = Subscription::bbo(btc);
  let sub_trades = Subscription::trades(eth);
  let ack_bbo = r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"bbo","coin":"BTC"}}}"#;
  let ack_trades = r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"trades","coin":"ETH"}}}"#;

  // Blocking client
  {
    use tungstenite::Message;

    let listener = StdTcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
      let (stream1, _) = listener.accept().unwrap();
      let mut ws1 = tungstenite::accept(stream1).unwrap();
      let s1 = ws1.read().unwrap().into_text().unwrap();
      assert!(s1.contains(r#""type":"bbo""#));
      ws1.send(Message::Text(ack_bbo.into())).unwrap();
      let s2 = ws1.read().unwrap().into_text().unwrap();
      assert!(s2.contains(r#""type":"trades""#));
      ws1.send(Message::Text(ack_trades.into())).unwrap();
      ws1.close(None).unwrap();
      let _ = ws1.read();
      drop(ws1);

      let (stream2, _) = listener.accept().unwrap();
      let mut ws2 = tungstenite::accept(stream2).unwrap();
      let r1 = ws2.read().unwrap().into_text().unwrap();
      assert!(r1.contains(r#""type":"bbo""#));
      ws2.send(Message::Text(ack_bbo.into())).unwrap();
      let r2 = ws2.read().unwrap().into_text().unwrap();
      assert!(r2.contains(r#""type":"trades""#));
      ws2.send(Message::Text(ack_trades.into())).unwrap();
      let _ = ws2.read();
    });

    let options = WsOptions::mainnet()
      .with_ws_url(format!("ws://{addr}/ws"))
      .with_reconnect_policy(
        ReconnectPolicy::exponential(
          Duration::from_millis(10),
          Duration::from_millis(50),
          Some(3),
        )
        .unwrap(),
      );
    let mut client = Client::connect_options(&options).unwrap();
    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Connected)),
      "expected initial Connected, got {ev:?}"
    );
    assert!(client.subscribe(sub_bbo.clone()).unwrap());
    assert!(client.subscribe(sub_trades.clone()).unwrap());
    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Subscribed(ref s)) if *s == sub_bbo),
      "expected Subscribed(bbo), got {ev:?}"
    );
    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Subscribed(ref s)) if *s == sub_trades),
      "expected Subscribed(trades), got {ev:?}"
    );

    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Disconnected(Some(ref reason))) if !reason.is_empty()),
      "expected Disconnected with reason, got {ev:?}"
    );
    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Connected)),
      "expected Connected after reconnect, got {ev:?}"
    );
    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Subscribed(ref s)) if *s == sub_bbo),
      "expected replayed Subscribed(bbo), got {ev:?}"
    );
    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Subscribed(ref s)) if *s == sub_trades),
      "expected replayed Subscribed(trades), got {ev:?}"
    );

    client.close().unwrap();
    server.join().unwrap();
  }

  // Async client
  {
    use futures_util::{SinkExt, StreamExt};
    use tokio::net::TcpListener;
    use tokio_tungstenite::tungstenite::Message;

    let rt = tokio::runtime::Builder::new_multi_thread()
      .worker_threads(2)
      .enable_all()
      .build()
      .unwrap();
    rt.block_on(async {
      let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
      let addr = listener.local_addr().unwrap();
      let server = tokio::spawn(async move {
        let (stream1, _) = listener.accept().await.unwrap();
        let mut ws1 = tokio_tungstenite::accept_async(stream1).await.unwrap();
        let s1 = ws1.next().await.unwrap().unwrap().into_text().unwrap();
        assert!(s1.contains(r#""type":"bbo""#));
        ws1.send(Message::Text(ack_bbo.into())).await.unwrap();
        let s2 = ws1.next().await.unwrap().unwrap().into_text().unwrap();
        assert!(s2.contains(r#""type":"trades""#));
        ws1.send(Message::Text(ack_trades.into())).await.unwrap();
        ws1.close(None).await.unwrap();
        let _ = ws1.next().await;
        drop(ws1);

        let (stream2, _) = listener.accept().await.unwrap();
        let mut ws2 = tokio_tungstenite::accept_async(stream2).await.unwrap();
        let r1 = ws2.next().await.unwrap().unwrap().into_text().unwrap();
        assert!(r1.contains(r#""type":"bbo""#));
        ws2.send(Message::Text(ack_bbo.into())).await.unwrap();
        let r2 = ws2.next().await.unwrap().unwrap().into_text().unwrap();
        assert!(r2.contains(r#""type":"trades""#));
        ws2.send(Message::Text(ack_trades.into())).await.unwrap();
        let _ = ws2.next().await;
      });

      let options = WsOptions::mainnet()
        .with_ws_url(format!("ws://{addr}/ws"))
        .with_reconnect_policy(
          ReconnectPolicy::exponential(
            Duration::from_millis(10),
            Duration::from_millis(50),
            Some(3),
          )
          .unwrap(),
        );
      let mut client = AsyncClient::connect_options(&options).await.unwrap();
      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Connected)),
        "expected initial Connected, got {ev:?}"
      );
      assert!(client.subscribe(sub_bbo.clone()).await.unwrap());
      assert!(client.subscribe(sub_trades.clone()).await.unwrap());
      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Subscribed(ref s)) if *s == sub_bbo),
        "expected Subscribed(bbo), got {ev:?}"
      );
      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Subscribed(ref s)) if *s == sub_trades),
        "expected Subscribed(trades), got {ev:?}"
      );

      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Disconnected(Some(ref reason))) if !reason.is_empty()),
        "expected Disconnected with reason, got {ev:?}"
      );
      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Connected)),
        "expected Connected after reconnect, got {ev:?}"
      );
      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Subscribed(ref s)) if *s == sub_bbo),
        "expected replayed Subscribed(bbo), got {ev:?}"
      );
      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Subscribed(ref s)) if *s == sub_trades),
        "expected replayed Subscribed(trades), got {ev:?}"
      );

      client.close().await;
      server.await.unwrap();
    });
  }
}

#[cfg(all(feature = "tungstenite", feature = "tokio-tungstenite"))]
#[test]
fn both_clients_keep_an_unreadable_frame() {
  use std::{net::TcpListener as StdTcpListener, thread};

  use hypercurl::ws::{AsyncClient, Client, WsEvent, WsMessage, WsOptions};

  let raw = r#"{"channel":"new","data":{"payload":"keep-me-whole"}}"#;
  let next_good = r#"{"channel":"notification","data":{"notification":"after-unreadable"}}"#;

  // Blocking client
  {
    use tungstenite::Message;

    let listener = StdTcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
      let (stream, _) = listener.accept().unwrap();
      let mut ws = tungstenite::accept(stream).unwrap();
      ws.send(Message::Text(raw.into())).unwrap();
      ws.send(Message::Text(next_good.into())).unwrap();
      let _ = ws.read();
    });

    let options = WsOptions::mainnet().with_ws_url(format!("ws://{addr}/ws"));
    let mut client = Client::connect_options(&options).unwrap();
    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Connected)),
      "expected initial Connected, got {ev:?}"
    );
    let unreadable = client.next_event().unwrap().unwrap_unreadable();
    assert_eq!(unreadable.text(), raw);
    assert!(!unreadable.error().is_empty());
    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Message(WsMessage::Notification(ref n))) if n.notification() == "after-unreadable"),
      "expected Notification after unreadable frame, got {ev:?}"
    );

    client.close().unwrap();
    server.join().unwrap();
  }

  // Async client
  {
    use futures_util::{SinkExt, StreamExt};
    use tokio::net::TcpListener;
    use tokio_tungstenite::tungstenite::Message;

    let rt = tokio::runtime::Builder::new_multi_thread()
      .worker_threads(2)
      .enable_all()
      .build()
      .unwrap();
    rt.block_on(async {
      let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
      let addr = listener.local_addr().unwrap();
      let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        ws.send(Message::Text(raw.into())).await.unwrap();
        ws.send(Message::Text(next_good.into())).await.unwrap();
        let _ = ws.next().await;
      });

      let options = WsOptions::mainnet().with_ws_url(format!("ws://{addr}/ws"));
      let mut client = AsyncClient::connect_options(&options).await.unwrap();
      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Connected)),
        "expected initial Connected, got {ev:?}"
      );
      let unreadable = client.next_event().await.unwrap().unwrap_unreadable();
      assert_eq!(unreadable.text(), raw);
      assert!(!unreadable.error().is_empty());
      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Message(WsMessage::Notification(ref n))) if n.notification() == "after-unreadable"),
        "expected Notification after unreadable frame, got {ev:?}"
      );

      client.close().await;
      server.await.unwrap();
    });
  }
}

#[cfg(all(feature = "tungstenite", feature = "tokio-tungstenite"))]
#[test]
fn both_clients_report_disconnect_without_reconnect() {
  use std::{net::TcpListener as StdTcpListener, thread};

  use hypercurl::ws::{AsyncClient, Client, ReconnectPolicy, WsError, WsEvent, WsOptions};

  // Blocking client
  {
    let listener = StdTcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = thread::spawn(move || {
      let (stream, _) = listener.accept().unwrap();
      let mut ws = tungstenite::accept(stream).unwrap();
      ws.close(None).unwrap();
      let _ = ws.read();
    });

    let options = WsOptions::mainnet()
      .with_ws_url(format!("ws://{addr}/ws"))
      .with_reconnect_policy(ReconnectPolicy::disabled());
    let mut client = Client::connect_options(&options).unwrap();
    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Connected)),
      "expected initial Connected, got {ev:?}"
    );
    let ev = client.next_event();
    assert!(
      matches!(ev, Ok(WsEvent::Disconnected(Some(ref reason))) if reason == "closed by the server"),
      "expected Disconnected(closed by the server), got {ev:?}"
    );
    let ev = client.next_event();
    assert!(
      matches!(ev, Err(WsError::Closed)),
      "expected Closed after disconnect, got {ev:?}"
    );
    server.join().unwrap();
  }

  // Async client
  {
    use futures_util::StreamExt;
    use tokio::net::TcpListener;

    let rt = tokio::runtime::Builder::new_multi_thread()
      .worker_threads(2)
      .enable_all()
      .build()
      .unwrap();
    rt.block_on(async {
      let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
      let addr = listener.local_addr().unwrap();
      let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
        ws.close(None).await.unwrap();
        let _ = ws.next().await;
      });

      let options = WsOptions::mainnet()
        .with_ws_url(format!("ws://{addr}/ws"))
        .with_reconnect_policy(ReconnectPolicy::disabled());
      let mut client = AsyncClient::connect_options(&options).await.unwrap();
      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Connected)),
        "expected initial Connected, got {ev:?}"
      );
      let ev = client.next_event().await;
      assert!(
        matches!(ev, Some(WsEvent::Disconnected(Some(ref reason))) if reason == "closed by the server"),
        "expected Disconnected(closed by the server), got {ev:?}"
      );
      let ev = client.next_event().await;
      assert!(ev.is_none(), "expected None after disconnect, got {ev:?}");
      server.await.unwrap();
    });
  }
}
