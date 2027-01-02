#![cfg(feature = "serde")]

use serde_json::Value;

use hypercurl::{
  proto::{
    http::info::AllMids,
    ws::{
      L2BookState, WsEvent, WsOutboundKind, WsRawMessage, WsSession, decode_post_operation,
      decode_raw_ws_message, decode_ws_message, encode_subscribe,
    },
  },
  ws::{Subscription, WsMessage},
};

#[test]
fn umbrella_reexports_drive_full_ws_session_flow() {
  let mut session = WsSession::with_defaults();
  let btc: hypercurl::info::MarketIdentifier = "BTC"
    .parse::<hypercurl::info::perps::PerpsMarketIdentifier>()
    .unwrap()
    .into();

  assert!(session.subscribe(Subscription::bbo(btc.clone())).unwrap());
  assert!(session.subscribe(Subscription::FastAssetCtxs).unwrap());
  session.handle_connected(1_000);
  assert!(matches!(session.poll_event(), Some(WsEvent::Connected)));

  let sub1 = session.poll_transmit(1_000).unwrap();
  assert_eq!(sub1.kind(), WsOutboundKind::Subscribe);
  assert_eq!(
    sub1.as_str(),
    encode_subscribe(&Subscription::bbo(btc.clone())).unwrap()
  );
  let sub2 = session.poll_transmit(1_000).unwrap();
  assert_eq!(sub2.kind(), WsOutboundKind::Subscribe);
  assert!(sub2.as_str().contains("fastAssetCtxs"));

  session
    .handle_text(
      1_010,
      r#"{"channel":"subscriptionResponse","data":{"method":"subscribe","subscription":{"type":"bbo","coin":"BTC"}}}"#,
    )
    .unwrap();
  assert!(matches!(
    session.poll_event(),
    Some(WsEvent::Subscribed(Subscription::Bbo(_)))
  ));

  let post_id = session.post_operation(1_020, &AllMids).unwrap();
  let post_tx = session.poll_transmit(1_020).unwrap();
  assert_eq!(post_tx.kind(), WsOutboundKind::Post(post_id));

  session
    .handle_text(
      1_050,
      r#"{"channel":"post","data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":{"BTC":"46039.5","@107":"62.096"}}}}}"#,
    )
    .unwrap();
  let event = session.poll_event().unwrap();
  let WsEvent::PostResponse(resp) = event else {
    panic!("expected PostResponse, got {event:?}");
  };
  let mids = decode_post_operation(&AllMids, &resp).unwrap();
  assert_eq!(mids.len(), 2);

  // Also ensure DefaultJsonCodec (`SonicJson` when `sonic-rs` is enabled) decodes `WsMessage<Value, Value>`.
  let bbo_msg: WsMessage<Value, Value> = decode_ws_message(
    r#"{"channel":"bbo","data":{"coin":"BTC","time":1796566881978,"bbo":[{"px":"46039.0","sz":"19.1","n":76},{"px":"46040.0","sz":"1.0","n":1}]}}"#,
  )
  .unwrap();
  assert!(bbo_msg.is_bbo());

  // Verify L2BookState works via umbrella re-exports.
  let snap_msg: WsRawMessage = decode_raw_ws_message(
    r#"{"channel":"l2","data":{"s":{"coin":"BTC","time":1796567054599,"levels":[[{"px":"45981.0","sz":"0.002","n":1}],[{"px":"45982.0","sz":"15.97699","n":58}]]}}}"#,
  )
  .unwrap();
  let book = L2BookState::from_snapshot(snap_msg.unwrap_l2().unwrap_snapshot_ref());
  assert_eq!(book.bids().len(), 1);
  assert_eq!(book.asks().len(), 1);
}

/// When `HYPERCURL_WS_CAPTURE_DIR` is set, strictly parses and round-trips every captured
/// live mainnet WebSocket frame (including raw-DEFLATE feeds `fastAssetCtxs`, `l2`, `pac`, `sac`)
/// under the active serde configuration (`strict-serde` when enabled).
#[test]
fn verify_live_mainnet_ws_capture_corpus_if_present() {
  let Ok(dir) = std::env::var("HYPERCURL_WS_CAPTURE_DIR") else {
    return;
  };
  let root = std::path::Path::new(&dir);
  assert!(root.is_dir(), "capture dir does not exist: {dir}");

  let mut json_files = Vec::new();
  collect_capture_json_files(root, &mut json_files);
  json_files.sort();
  assert!(
    !json_files.is_empty(),
    "no capture JSON files found in {dir}"
  );

  let mut total_frames = 0usize;
  #[cfg(feature = "deflate")]
  let mut total_compressed = 0usize;

  for path in json_files {
    let raw = std::fs::read_to_string(&path).unwrap();
    let value: Value = serde_json::from_str(&raw).unwrap();
    let frames: Vec<Value> = match value {
      Value::Array(items) => items,
      obj @ Value::Object(_) => vec![obj],
      other => panic!("unexpected JSON root in {}: {other}", path.display()),
    };

    #[cfg(feature = "deflate")]
    let mut l2_book: Option<L2BookState> = None;

    for (idx, frame) in frames.iter().enumerate() {
      let text = serde_json::to_string(frame).unwrap();
      let msg = decode_raw_ws_message(&text).unwrap_or_else(|err| {
        panic!(
          "strict decode failed for {} frame #{idx}:\nerror: {err}\npreview: {}",
          path.display(),
          &text[..text.len().min(600)]
        )
      });

      // Round-trip re-serialization + re-decode.
      let reencoded = serde_json::to_string(&msg).unwrap();
      let _redecoded = decode_raw_ws_message(&reencoded).unwrap_or_else(|err| {
        panic!(
          "round-trip re-decode failed for {} frame #{idx}: {err}",
          path.display()
        )
      });

      #[cfg(feature = "deflate")]
      match &msg {
        WsMessage::FastAssetCtxs(encoded) => {
          let decoded = hypercurl::proto::ws::decode_fast_asset_ctxs(encoded).unwrap_or_else(|e| {
            panic!(
              "fastAssetCtxs decode failed in {} #{idx}: {e}",
              path.display()
            )
          });
          assert!(!decoded.is_empty());
          total_compressed += 1;
        }
        WsMessage::Pac(encoded) => {
          let decoded = hypercurl::proto::ws::decode_pac(encoded)
            .unwrap_or_else(|e| panic!("pac decode failed in {} #{idx}: {e}", path.display()));
          assert!(!decoded.is_empty());
          total_compressed += 1;
        }
        WsMessage::Sac(encoded) => {
          let decoded = hypercurl::proto::ws::decode_sac(encoded)
            .unwrap_or_else(|e| panic!("sac decode failed in {} #{idx}: {e}", path.display()));
          assert!(!decoded.is_empty());
          total_compressed += 1;
        }
        WsMessage::L2(payload) => {
          let decoded = hypercurl::proto::ws::decode_l2(payload.clone())
            .unwrap_or_else(|e| panic!("l2 decode failed in {} #{idx}: {e}", path.display()));
          match decoded {
            hypercurl::proto::ws::DecodedWsL2::Snapshot(snap) => {
              l2_book = Some(L2BookState::from_snapshot(&snap));
            }
            hypercurl::proto::ws::DecodedWsL2::Diff(diff) => {
              total_compressed += 1;
              if let Some(book) = l2_book.as_mut() {
                book.apply_diff(&diff).unwrap_or_else(|e| {
                  panic!(
                    "L2BookState::apply_diff failed in {} #{idx}: {e}",
                    path.display()
                  )
                });
              }
            }
            _ => {}
          }
        }
        _ => {}
      }

      total_frames += 1;
    }
  }

  assert!(
    total_frames >= 30,
    "expected at least 30 captured frames, got {total_frames}"
  );
  #[cfg(feature = "deflate")]
  {
    assert!(
      total_compressed >= 5,
      "expected compressed frames to be verified, got {total_compressed}"
    );
    eprintln!(
      "Verified {total_frames} live mainnet WS frames ({total_compressed} compressed payloads) cleanly!"
    );
  }
  #[cfg(not(feature = "deflate"))]
  eprintln!("Verified {total_frames} live mainnet WS frames cleanly!");
}

fn collect_capture_json_files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
  for entry in std::fs::read_dir(dir).unwrap() {
    let entry = entry.unwrap();
    let path = entry.path();
    if path.is_dir() {
      collect_capture_json_files(&path, out);
    } else if path.extension().is_some_and(|e| e == "json")
      && path.file_name().is_none_or(|n| n != "summary.json")
    {
      out.push(path);
    }
  }
}
