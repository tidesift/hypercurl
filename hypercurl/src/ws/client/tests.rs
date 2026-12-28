use std::{
  collections::VecDeque,
  sync::{Arc, Mutex},
};

use hypercurl_proto::{
  http::info::AllMids,
  ws::{PostFailure, WsSessionConfig},
};

use super::*;
use crate::ws::{ReconnectPolicy, ResolvedWsConnectOptions, WsMessage};

struct MockError(&'static str);

impl fmt::Display for MockError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.write_str(self.0)
  }
}

#[derive(Default)]
struct MockState {
  connections: usize,
  writes: Vec<(usize, WsFrame)>,
  fail_next_write: bool,
  reads: usize,
  inbound: VecDeque<WsFrame>,
  closes: usize,
}

struct MockTransport {
  state: Arc<Mutex<MockState>>,
  connection: usize,
}

impl SyncWsTransport for MockTransport {
  type Error = MockError;

  fn send_frame(&mut self, frame: WsFrame) -> Result<(), Self::Error> {
    let mut state = self.state.lock().unwrap();
    state.writes.push((self.connection, frame));
    if state.fail_next_write {
      state.fail_next_write = false;
      return Err(MockError("write failed"));
    }
    Ok(())
  }

  fn read_frame(&mut self, _timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
    let mut state = self.state.lock().unwrap();
    state.reads += 1;
    Ok(state.inbound.pop_front())
  }

  fn close(&mut self) -> Result<(), Self::Error> {
    self.state.lock().unwrap().closes += 1;
    Ok(())
  }
}

struct MockConnector {
  state: Arc<Mutex<MockState>>,
}

impl SyncWsConnector for MockConnector {
  type Transport = MockTransport;

  fn connect(&self, _options: &ResolvedWsConnectOptions) -> Result<Self::Transport, MockError> {
    let connection = {
      let mut state = self.state.lock().unwrap();
      state.connections += 1;
      state.connections
    };
    Ok(MockTransport {
      state: Arc::clone(&self.state),
      connection,
    })
  }
}

fn client_with_clock(options: WsOptions, state: &Arc<Mutex<MockState>>) -> Client<MockConnector> {
  let Ok(mut client) = Client::connect_with_connector(
    &options,
    MockConnector {
      state: Arc::clone(state),
    },
  ) else {
    panic!("mock connection failed");
  };
  client.now_ms_override = Some(0);
  assert!(matches!(client.try_next_event(), Some(WsEvent::Connected)));
  client
}

#[test]
fn direct_post_flush_failure_disconnects_and_never_sends_later_posts() {
  let state = Arc::new(Mutex::new(MockState::default()));
  let config = WsSessionConfig::public_default()
    .with_ping_interval_ms(0)
    .with_post_timeout_ms(1_000)
    .with_outbound_rate_limit(1, 100);
  let reconnect =
    ReconnectPolicy::exponential(Duration::from_millis(1), Duration::from_millis(1), Some(1))
      .unwrap();
  let options = WsOptions::mainnet()
    .with_session_config(config)
    .with_reconnect_policy(reconnect);
  let mut client = client_with_clock(options, &state);
  assert!(matches!(
    client.subscribe(Subscription::FastAssetCtxs),
    Ok(true)
  ));
  let Ok(first) = client.post_operation(&AllMids) else {
    panic!("first post should queue");
  };
  assert_eq!(first, 1);

  client.now_ms_override = Some(100);
  state.lock().unwrap().fail_next_write = true;
  let Err(error) = client.post_operation(&AllMids) else {
    panic!("second post must fail when the first write fails");
  };
  assert!(matches!(
    error.as_transport(),
    Some(MockError("write failed"))
  ));
  let failure = error.as_post_failed().unwrap();
  assert_eq!(failure.id(), 2);
  assert_eq!(failure.reason(), PostFailure::NotSent);
  assert!(!client.session().is_connected());
  assert_eq!(client.session().inflight_post_count(), 0);
  assert_eq!(client.session().queued_outbound_count(), 0);
  assert!(matches!(
    client.try_next_event(),
    Some(WsEvent::Disconnected(_))
  ));
  let mut failed = Vec::new();
  while let Some(event) = client.try_next_event() {
    match event {
      WsEvent::PostFailed(failure) => {
        assert_eq!(failure.reason(), PostFailure::Unknown);
        failed.push(failure.id());
      }
      _ => panic!("unexpected event after disconnect"),
    }
  }
  assert_eq!(failed, [1]);

  client.now_ms_override = Some(200);
  assert!(matches!(client.next_event(), Ok(WsEvent::Connected)));
  let state = state.lock().unwrap();
  assert_eq!(state.connections, 2);
  assert_eq!(state.closes, 1);
  assert_eq!(state.writes.len(), 3);
  assert!(matches!(&state.writes[0], (1, WsFrame::Text(text)) if text.contains("subscribe")));
  assert!(matches!(&state.writes[1], (1, WsFrame::Text(text)) if text.contains(r#""id":1"#)));
  assert!(matches!(&state.writes[2], (2, WsFrame::Text(text)) if text.contains("subscribe")));
}

#[test]
fn failed_initiating_write_retains_the_transport_cause_and_id() {
  let state = Arc::new(Mutex::new(MockState::default()));
  let options = WsOptions::mainnet().with_reconnect_policy(ReconnectPolicy::disabled());
  let mut client = client_with_clock(options, &state);
  state.lock().unwrap().fail_next_write = true;

  let Err(error) = client.post_operation(&AllMids) else {
    panic!("the write must fail");
  };
  assert!(matches!(
    error.as_transport(),
    Some(MockError("write failed"))
  ));
  let failure = error.as_post_failed().unwrap();
  assert_eq!(failure.id(), 1);
  assert_eq!(failure.reason(), PostFailure::Unknown);
  assert!(matches!(
    client.try_next_event(),
    Some(WsEvent::Disconnected(_))
  ));
  assert!(client.try_next_event().is_none());
  assert_eq!(state.lock().unwrap().writes.len(), 1);
}

#[test]
fn malformed_or_mismatched_post_replies_are_unknown_with_raw_frame() {
  for raw in [
    r#"{ "channel":"post", "data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":[]}}}}"#,
    r#"{ "channel":"post", "data":{"id":1,"response":{"type":"action","payload":{"status":"ok","response":{"type":"trailingStop","data":{}}}}}}"#,
  ] {
    let state = Arc::new(Mutex::new(MockState::default()));
    state
      .lock()
      .unwrap()
      .inbound
      .push_back(WsFrame::Text(raw.to_owned()));
    let options = WsOptions::mainnet().with_reconnect_policy(ReconnectPolicy::disabled());
    let mut client = client_with_clock(options, &state);
    let Err(error) = client.execute_op(&AllMids) else {
      panic!("undecodable or mismatched response must fail");
    };
    let failure = error.as_post_failed().unwrap();
    assert_eq!(failure.id(), 1);
    assert_eq!(failure.reason(), PostFailure::Unknown);
    assert_eq!(failure.raw_response(), Some(raw));
  }
}

#[test]
fn explicit_server_error_remains_a_server_answer() {
  let state = Arc::new(Mutex::new(MockState::default()));
  state.lock().unwrap().inbound.push_back(WsFrame::Text(
    r#"{"channel":"post","data":{"id":1,"response":{"type":"error","payload":"denied"}}}"#
      .to_owned(),
  ));
  let options = WsOptions::mainnet().with_reconnect_policy(ReconnectPolicy::disabled());
  let mut client = client_with_clock(options, &state);
  assert!(matches!(
    client.execute_op(&AllMids),
    Err(WsError::PostDecode(WsPostDecodeError::ServerError(message))) if message == "denied"
  ));
}

#[test]
fn receive_only_client_sends_idle_ping_and_detects_silence() {
  use std::sync::mpsc::{self, Receiver, Sender};

  struct IdleTransport {
    incoming: Receiver<WsFrame>,
    incoming_tx: Sender<WsFrame>,
    sent: Arc<Mutex<Vec<WsFrame>>>,
    answer_ping: bool,
  }

  impl SyncWsTransport for IdleTransport {
    type Error = MockError;

    fn send_frame(&mut self, frame: WsFrame) -> Result<(), Self::Error> {
      let is_ping = matches!(&frame, WsFrame::Text(text) if text == r#"{"method":"ping"}"#);
      self.sent.lock().unwrap().push(frame);
      if is_ping && self.answer_ping {
        self
          .incoming_tx
          .send(WsFrame::Text(r#"{"channel":"pong"}"#.to_owned()))
          .unwrap();
      }
      Ok(())
    }

    fn read_frame(&mut self, timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
      match self.incoming.recv_timeout(timeout.unwrap()) {
        Ok(frame) => Ok(Some(frame)),
        Err(mpsc::RecvTimeoutError::Timeout) => Ok(None),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(MockError("channel closed")),
      }
    }

    fn close(&mut self) -> Result<(), Self::Error> {
      Ok(())
    }
  }

  struct IdleConnector(Mutex<Option<IdleTransport>>);
  impl SyncWsConnector for IdleConnector {
    type Transport = IdleTransport;

    fn connect(&self, _: &ResolvedWsConnectOptions) -> Result<Self::Transport, MockError> {
      self
        .0
        .lock()
        .unwrap()
        .take()
        .ok_or(MockError("no connection"))
    }
  }

  for answer_ping in [true, false] {
    let (incoming_tx, incoming) = mpsc::channel();
    let sent = Arc::new(Mutex::new(Vec::new()));
    let transport = IdleTransport {
      incoming,
      incoming_tx,
      sent: Arc::clone(&sent),
      answer_ping,
    };
    let options = WsOptions::mainnet()
      .with_reconnect_policy(ReconnectPolicy::disabled())
      .with_session_config(
        WsSessionConfig::public_default()
          .with_ping_interval_ms(10)
          .with_pong_timeout_ms(5),
      );
    let Ok(mut client) =
      Client::connect_with_connector(&options, IdleConnector(Mutex::new(Some(transport))))
    else {
      panic!("mock connection failed");
    };
    assert!(matches!(client.next_event(), Ok(WsEvent::Connected)));
    if answer_ping {
      assert!(matches!(client.next_event(), Ok(WsEvent::Pong(Some(_)))));
    } else {
      assert!(matches!(client.next_event(), Ok(WsEvent::HeartbeatTimeout)));
      assert!(matches!(
        client.next_event(),
        Ok(WsEvent::Disconnected(Some(reason))) if reason == "no pong for 5 ms"
      ));
    }
    let frames = sent.lock().unwrap();
    assert_eq!(frames.len(), 1);
    assert!(matches!(&frames[0], WsFrame::Text(text) if text == r#"{"method":"ping"}"#));
  }
}

#[test]
fn due_post_failure_is_delivered_before_reading_an_unrelated_frame() {
  let state = Arc::new(Mutex::new(MockState::default()));
  let config = WsSessionConfig::public_default()
    .with_ping_interval_ms(0)
    .with_post_timeout_ms(10)
    .with_outbound_rate_limit(0, 100);
  let options = WsOptions::mainnet()
    .with_session_config(config)
    .with_reconnect_policy(ReconnectPolicy::disabled());
  let mut client = client_with_clock(options, &state);
  let Ok(id) = client.post_operation(&AllMids) else {
    panic!("post should be sent");
  };
  client.now_ms_override = Some(10);
  state.lock().unwrap().inbound.push_back(WsFrame::Text(
    r#"{"channel":"notification","data":{"notification":"unrelated"}}"#.to_owned(),
  ));

  assert!(matches!(
    client.next_event(),
    Ok(WsEvent::PostFailed(failure))
      if failure.id() == id && failure.reason() == PostFailure::Unknown
  ));
  assert_eq!(state.lock().unwrap().reads, 0);
  assert!(matches!(
    client.next_event(),
    Ok(WsEvent::Message(WsMessage::Notification(message)))
      if message.notification() == "unrelated"
  ));
}

#[test]
fn due_heartbeat_is_processed_before_a_readable_frame() {
  let state = Arc::new(Mutex::new(MockState::default()));
  let config = WsSessionConfig::public_default()
    .with_ping_interval_ms(0)
    .with_pong_timeout_ms(10)
    .with_outbound_rate_limit(0, 100);
  let options = WsOptions::mainnet()
    .with_session_config(config)
    .with_reconnect_policy(ReconnectPolicy::disabled());
  let mut client = client_with_clock(options, &state);
  assert!(matches!(client.send_ping(), Ok(true)));
  client.now_ms_override = Some(10);
  state.lock().unwrap().inbound.push_back(WsFrame::Text(
    r#"{"channel":"notification","data":{"notification":"unrelated"}}"#.to_owned(),
  ));
  assert!(matches!(client.next_event(), Ok(WsEvent::HeartbeatTimeout)));
  assert_eq!(state.lock().unwrap().reads, 0);
}

#[test]
fn direct_operations_do_not_require_transport_error_formatting() {
  struct OpaqueError;
  struct OpaqueTransport;
  impl SyncWsTransport for OpaqueTransport {
    type Error = OpaqueError;

    fn send_frame(&mut self, _frame: WsFrame) -> Result<(), Self::Error> {
      Ok(())
    }

    fn read_frame(&mut self, _timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
      Ok(None)
    }

    fn close(&mut self) -> Result<(), Self::Error> {
      Ok(())
    }
  }
  struct OpaqueConnector;
  impl SyncWsConnector for OpaqueConnector {
    type Transport = OpaqueTransport;

    fn connect(&self, _options: &ResolvedWsConnectOptions) -> Result<Self::Transport, OpaqueError> {
      Ok(OpaqueTransport)
    }
  }

  let Ok(mut client) = Client::connect_with_connector(&WsOptions::mainnet(), OpaqueConnector)
  else {
    panic!("mock connection failed");
  };
  assert!(matches!(
    client.subscribe(Subscription::FastAssetCtxs),
    Ok(true)
  ));
  assert!(client.post_operation(&AllMids).is_ok());
  assert!(matches!(client.send_ping(), Ok(true)));
  assert!(matches!(
    client.unsubscribe(&Subscription::FastAssetCtxs),
    Ok(true)
  ));
}
