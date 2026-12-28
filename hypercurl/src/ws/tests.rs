use core::time::Duration;

use hypercurl_proto::Network;

use super::*;

#[test]
fn reconnect_policy_validation_and_exponential_backoff() {
  let disabled = ReconnectPolicy::disabled();
  assert!(!disabled.is_enabled());
  assert_eq!(disabled.delay_for_attempt(0), None);
  assert_eq!(disabled.initial_delay(), None);

  assert!(matches!(
    ReconnectPolicy::exponential(Duration::ZERO, Duration::from_secs(5), None),
    Err(WsConnectOptionsError::ZeroReconnectDelay)
  ));
  let bounds_err =
    ReconnectPolicy::exponential(Duration::from_secs(5), Duration::from_secs(1), None).unwrap_err();
  let bounds = bounds_err.unwrap_invalid_reconnect_bounds_ref();
  assert_eq!(bounds.initial(), Duration::from_secs(5));
  assert_eq!(bounds.max(), Duration::from_secs(1));
  assert_eq!(
    bounds_err.try_unwrap_invalid_reconnect_bounds_ref().ok(),
    Some(bounds)
  );

  let policy = ReconnectPolicy::exponential(
    Duration::from_millis(100),
    Duration::from_millis(350),
    Some(4),
  )
  .unwrap();
  assert!(policy.is_enabled());
  assert_eq!(
    policy.delay_for_attempt(0),
    Some(Duration::from_millis(100))
  );
  assert_eq!(
    policy.delay_for_attempt(1),
    Some(Duration::from_millis(200))
  );
  assert_eq!(
    policy.delay_for_attempt(2),
    Some(Duration::from_millis(350))
  );
  assert_eq!(
    policy.delay_for_attempt(3),
    Some(Duration::from_millis(350))
  );
  assert_eq!(policy.delay_for_attempt(4), None);

  // Huge attempt counts must saturate to max_delay without overflow panics.
  let unbounded = ReconnectPolicy::default_exponential();
  assert_eq!(
    unbounded.delay_for_attempt(100),
    Some(DEFAULT_RECONNECT_MAX_DELAY)
  );
}

#[test]
fn ws_options_resolves_endpoints_auth_headers_and_validates_invariants() {
  let mut opts = WsOptions::private_node(Network::Testnet, "https://node.internal.example:8443")
    .with_bearer_token("secret-token")
    .unwrap()
    .with_header("x-api-key", "k123")
    .unwrap()
    .with_user_agent("hypercurl-test/1.0")
    .with_connect_timeout(Duration::from_secs(5))
    .with_read_timeout(Duration::from_secs(2))
    .with_event_buffer(64)
    .with_reconnect_policy(ReconnectPolicy::default_exponential());

  assert_eq!(opts.connect_timeout(), Some(Duration::from_secs(5)));
  assert_eq!(opts.read_timeout(), Some(Duration::from_secs(2)));
  assert_eq!(opts.user_agent(), Some("hypercurl-test/1.0"));
  assert_eq!(opts.endpoints_mut().network(), Network::Testnet);
  assert!(opts.default_headers_mut().contains_key("x-api-key"));

  let frame = WsFrame::Text("hello".to_owned());
  assert_eq!(frame.unwrap_text_ref().as_str(), "hello");
  assert_eq!(
    frame.try_unwrap_text_ref().ok().map(String::as_str),
    Some("hello")
  );

  let resolved = opts.resolve().unwrap();
  assert_eq!(resolved.network(), Network::Testnet);
  assert_eq!(
    resolved.ws_url().as_str(),
    "wss://node.internal.example:8443/ws"
  );
  assert_eq!(resolved.connect_timeout(), Some(Duration::from_secs(5)));
  assert_eq!(resolved.read_timeout(), Some(Duration::from_secs(2)));
  assert_eq!(resolved.event_buffer(), 64);

  let headers = resolved.build_handshake_headers();
  assert_eq!(headers.get("authorization").unwrap(), "Bearer secret-token");
  assert!(headers.get("authorization").unwrap().is_sensitive());
  assert_eq!(headers.get("x-api-key").unwrap(), "k123");
  assert_eq!(headers.get("user-agent").unwrap(), "hypercurl-test/1.0");

  // Validation error cases.
  assert!(matches!(
    WsOptions::mainnet()
      .with_connect_timeout(Duration::ZERO)
      .resolve(),
    Err(WsOptionsError::Connect(WsConnectOptionsError::ZeroTimeout(
      WsTimeoutField::Connect
    )))
  ));
  assert!(matches!(
    WsOptions::mainnet()
      .with_read_timeout(Duration::ZERO)
      .resolve(),
    Err(WsOptionsError::Connect(WsConnectOptionsError::ZeroTimeout(
      WsTimeoutField::Read
    )))
  ));
  assert!(matches!(
    WsOptions::mainnet().with_user_agent("   ").resolve(),
    Err(WsOptionsError::Connect(
      WsConnectOptionsError::EmptyUserAgent
    ))
  ));
  assert!(matches!(
    WsOptions::mainnet().with_event_buffer(0).resolve(),
    Err(WsOptionsError::Connect(
      WsConnectOptionsError::ZeroEventBuffer
    ))
  ));
}

#[cfg(feature = "serde")]
mod sync_mock_tests {
  use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
  };

  use hypercurl_proto::http::info::AllMids;

  use super::*;

  #[derive(Debug, Default)]
  struct MockState {
    connections: usize,
    sent: Vec<WsFrame>,
    inbound: VecDeque<Result<Option<WsFrame>, &'static str>>,
  }

  struct MockTransport {
    state: Arc<Mutex<MockState>>,
  }

  impl SyncWsTransport for MockTransport {
    type Error = &'static str;

    fn send_frame(&mut self, frame: WsFrame) -> Result<(), Self::Error> {
      self.state.lock().unwrap().sent.push(frame);
      Ok(())
    }

    fn read_frame(&mut self, _timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
      Ok(
        self
          .state
          .lock()
          .unwrap()
          .inbound
          .pop_front()
          .transpose()?
          .flatten(),
      )
    }

    fn close(&mut self) -> Result<(), Self::Error> {
      Ok(())
    }
  }

  struct MockConnector {
    state: Arc<Mutex<MockState>>,
  }

  impl SyncWsConnector for MockConnector {
    type Transport = MockTransport;

    fn connect(
      &self,
      _options: &ResolvedWsConnectOptions,
    ) -> Result<Self::Transport, &'static str> {
      self.state.lock().unwrap().connections += 1;
      Ok(MockTransport {
        state: Arc::clone(&self.state),
      })
    }
  }

  #[test]
  fn sync_client_execute_op_preserves_interleaved_stream_events_and_replays_on_reconnect() {
    let state = Arc::new(Mutex::new(MockState::default()));
    {
      let mut guard = state.lock().unwrap();
      // Interleaved streaming event arrives before correlated post response, then server closes,
      // triggering automatic reconnect and subscription replay!
      guard.inbound.push_back(Ok(Some(WsFrame::Text(
        r#"{"channel":"notification","data":{"notification":"interleaved"}}"#.to_owned(),
      ))));
      guard.inbound.push_back(Ok(Some(WsFrame::Text(
        r#"{"channel":"post","data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":{"BTC":"46039.5"}}}}}"#
          .to_owned(),
      ))));
      guard.inbound.push_back(Ok(Some(WsFrame::Close)));
      guard.inbound.push_back(Ok(Some(WsFrame::Text(
        r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"fastAssetCtxs"}}}"#
          .to_owned(),
      ))));
    }

    let options = WsOptions::mainnet().with_reconnect_policy(
      ReconnectPolicy::exponential(Duration::from_millis(1), Duration::from_millis(5), Some(2))
        .unwrap(),
    );

    let mut client = Client::connect_with_connector(
      &options,
      MockConnector {
        state: Arc::clone(&state),
      },
    )
    .unwrap();
    assert!(client.subscribe(Subscription::FastAssetCtxs).unwrap());

    // Execute synchronous post RPC while a streaming notification is interleaved.
    let mids = client.execute_op(&AllMids).unwrap();
    assert_eq!(mids.len(), 1);

    // Initial Connected and interleaved notification were NOT lost — next_event returns them in order!
    let ev0 = client.next_event().unwrap();
    assert!(matches!(ev0, WsEvent::Connected));
    let ev1 = client.next_event().unwrap();
    assert!(matches!(
      ev1,
      WsEvent::Message(WsMessage::Notification(ref n)) if n.notification() == "interleaved"
    ));

    // Next call observes Close -> emits Disconnected, then reconnects -> Connected -> replays subscribe -> ACK!
    let ev2 = client.next_event().unwrap();
    assert!(matches!(
      ev2,
      WsEvent::Disconnected(Some(ref r)) if r == "closed by the server"
    ));
    let ev3 = client.next_event().unwrap();
    assert!(matches!(ev3, WsEvent::Connected));
    let ev4 = client.next_event().unwrap();
    assert!(matches!(
      ev4,
      WsEvent::Subscribed(Subscription::FastAssetCtxs)
    ));

    let guard = state.lock().unwrap();
    assert_eq!(guard.connections, 2);
    let sub_frames = guard
      .sent
      .iter()
      .filter(|f| matches!(f, WsFrame::Text(s) if s.contains("fastAssetCtxs")))
      .count();
    assert_eq!(
      sub_frames, 2,
      "expected initial subscribe + reconnect replay"
    );
  }

  #[test]
  fn sync_client_returns_unreadable_and_disconnect_without_reconnect() {
    let raw = r#"{"channel":"new","data":{"k":1}}"#;
    let state = Arc::new(Mutex::new(MockState::default()));
    {
      let mut guard = state.lock().unwrap();
      guard
        .inbound
        .push_back(Ok(Some(WsFrame::Text(raw.to_owned()))));
      guard.inbound.push_back(Ok(Some(WsFrame::Text(
        r#"{"channel":"notification","data":{"notification":"ok"}}"#.to_owned(),
      ))));
      guard.inbound.push_back(Ok(Some(WsFrame::Close)));
    }

    let options = WsOptions::mainnet().with_reconnect_policy(ReconnectPolicy::disabled());
    let mut client = Client::connect_with_connector(
      &options,
      MockConnector {
        state: Arc::clone(&state),
      },
    )
    .unwrap();

    assert!(matches!(client.next_event().unwrap(), WsEvent::Connected));
    let unreadable = client.next_event().unwrap().unwrap_unreadable();
    assert_eq!(unreadable.text(), raw);
    assert!(!unreadable.error().is_empty());
    assert!(matches!(
      client.next_event().unwrap(),
      WsEvent::Message(WsMessage::Notification(ref n)) if n.notification() == "ok"
    ));
    assert!(matches!(
      client.next_event().unwrap(),
      WsEvent::Disconnected(Some(ref r)) if r == "closed by the server"
    ));
    assert!(matches!(client.next_event(), Err(WsError::Closed)));
  }

  #[test]
  fn sync_client_debug_works_without_transport_error_debug() {
    struct DisplayOnlyError(&'static str);

    impl core::fmt::Display for DisplayOnlyError {
      fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.0)
      }
    }

    #[derive(Debug)]
    struct DisplayOnlyTransport;

    impl SyncWsTransport for DisplayOnlyTransport {
      type Error = DisplayOnlyError;

      fn send_frame(&mut self, _frame: WsFrame) -> Result<(), Self::Error> {
        Ok(())
      }

      fn read_frame(&mut self, _timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
        Err(DisplayOnlyError("socket reset"))
      }

      fn close(&mut self) -> Result<(), Self::Error> {
        Ok(())
      }
    }

    #[derive(Debug)]
    struct DisplayOnlyConnector;

    impl SyncWsConnector for DisplayOnlyConnector {
      type Transport = DisplayOnlyTransport;

      fn connect(
        &self,
        _options: &ResolvedWsConnectOptions,
      ) -> Result<Self::Transport, DisplayOnlyError> {
        Ok(DisplayOnlyTransport)
      }
    }

    let options = WsOptions::mainnet().with_reconnect_policy(ReconnectPolicy::disabled());
    let Ok(mut client) = Client::connect_with_connector(&options, DisplayOnlyConnector) else {
      panic!("mock connect failed");
    };
    assert!(format!("{client:?}").contains("has_pending_error: false"));

    assert!(matches!(client.next_event(), Ok(WsEvent::Connected)));
    assert!(matches!(
      client.next_event(),
      Ok(WsEvent::Disconnected(Some(ref r))) if r == "socket reset"
    ));

    let dbg = format!("{client:?}");
    assert!(dbg.contains("has_pending_error: true"));
    assert!(!dbg.contains("socket reset"));

    let Err(WsError::Transport(err)) = client.next_event() else {
      panic!("expected transport error");
    };
    assert_eq!(err.to_string(), "socket reset");
    assert!(format!("{client:?}").contains("has_pending_error: false"));
    assert!(matches!(client.next_event(), Err(WsError::Closed)));
  }

  #[test]
  fn ws_error_post_failed_carries_structured_payload() {
    let failure = WsPostFailure::new(42, PostFailure::Unknown);
    let err: WsError<&'static str> = WsError::from(failure.clone());
    assert_eq!(err.as_post_failed(), Some(&failure));
    assert_eq!(err.unwrap_post_failed_ref().id(), 42);
    assert_eq!(err.unwrap_post_failed_ref().reason(), PostFailure::Unknown);
    assert!(err.to_string().contains("42"));
  }
}
