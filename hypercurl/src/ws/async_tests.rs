use std::{sync::Mutex, time::Duration};

use hypercurl_proto::http::info::AllMids;
use tokio::sync::mpsc;

use super::*;

type Inbound = Result<Option<WsFrame>, &'static str>;

struct MockTransport {
  inbound: mpsc::UnboundedReceiver<Inbound>,
  sent: mpsc::UnboundedSender<WsFrame>,
}

impl AsyncWsTransport for MockTransport {
  type Error = &'static str;

  fn send_frame(&mut self, frame: WsFrame) -> BoxWsFuture<'_, Result<(), Self::Error>> {
    let _ = self.sent.send(frame);
    Box::pin(async { Ok(()) })
  }

  fn read_frame(&mut self) -> BoxWsFuture<'_, Result<Option<WsFrame>, Self::Error>> {
    Box::pin(async { self.inbound.recv().await.unwrap_or(Ok(None)) })
  }

  fn close(&mut self) -> BoxWsFuture<'_, Result<(), Self::Error>> {
    Box::pin(async { Ok(()) })
  }
}

struct MockConnector(Mutex<Option<MockTransport>>);

impl AsyncWsConnector for MockConnector {
  type Transport = MockTransport;

  fn connect<'a>(
    &'a self,
    _options: &'a ResolvedWsConnectOptions,
  ) -> BoxWsFuture<'a, Result<Self::Transport, &'static str>> {
    let transport = self.0.lock().unwrap().take().ok_or("no connection");
    Box::pin(async move { transport })
  }
}

#[tokio::test]
async fn saturated_stream_resolves_posts_and_allows_close() {
  let (inbound_tx, inbound) = mpsc::unbounded_channel();
  let (sent, mut sent_rx) = mpsc::unbounded_channel();
  let options = WsOptions::mainnet()
    .with_event_buffer(1)
    .with_session_config(WsSessionConfig::public_default().with_ping_interval_ms(0))
    .with_reconnect_policy(ReconnectPolicy::disabled());
  let mut client = AsyncClient::connect_with_connector(
    &options,
    MockConnector(Mutex::new(Some(MockTransport { inbound, sent }))),
  )
  .await
  .unwrap();

  let handle = client.handle();
  let post = tokio::spawn(async move { handle.execute_op(&AllMids).await });
  let sent = tokio::time::timeout(Duration::from_secs(1), sent_rx.recv())
    .await
    .unwrap()
    .unwrap();
  assert!(matches!(sent, WsFrame::Text(text) if text.contains(r#""id":1"#)));

  inbound_tx
    .send(Ok(Some(WsFrame::Text(
      r#"{"channel":"notification","data":{"notification":"unrelated"}}"#.to_owned(),
    ))))
    .unwrap();
  let result = tokio::time::timeout(Duration::from_secs(1), post)
    .await
    .expect("post blocked behind the stream")
    .unwrap();
  assert!(matches!(result, Err(WsError::PostFailed(failure)) if failure.id() == 1));
  tokio::time::timeout(Duration::from_secs(1), client.close())
    .await
    .expect("close blocked behind the stream");

  assert!(matches!(
    client.next_event().await,
    Some(WsEvent::Connected)
  ));
  let mut saw_disconnect = false;
  while let Some(event) = tokio::time::timeout(Duration::from_secs(1), client.next_event())
    .await
    .expect("stream did not finish")
  {
    if matches!(event, WsEvent::Disconnected(Some(reason)) if reason == "the reader of the stream is behind")
    {
      saw_disconnect = true;
    }
  }
  assert!(saw_disconnect);
}
