#![cfg(all(not(miri), any(feature = "reqwest", feature = "ureq")))]

use std::{
  io::{Read, Write},
  net::TcpListener,
  thread,
};

use http::{HeaderName, HeaderValue, StatusCode, Uri};
use hypercurl::{
  http::Request,
  proto::{DecodeError, http::info as info_ops},
};

struct CapturedRequest {
  request_line: String,
  headers: Vec<(String, String)>,
  body: Vec<u8>,
}

fn spawn_single_response_server(
  status_line: &'static str,
  response_body: &'static [u8],
) -> (String, thread::JoinHandle<CapturedRequest>) {
  let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
  let addr = listener.local_addr().expect("listener addr");
  let url = format!("http://{addr}/info");

  let handle = thread::spawn(move || {
    let (mut stream, _) = listener.accept().expect("accept loopback client");
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];

    let header_end = loop {
      let n = stream.read(&mut buf).expect("read request headers");
      assert!(n > 0, "unexpected EOF while reading headers");
      raw.extend_from_slice(&buf[..n]);
      if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
        break pos + 4;
      }
    };

    let head = String::from_utf8(raw[..header_end - 4].to_vec()).expect("UTF-8 headers");
    let mut lines = head.split("\r\n");
    let request_line = lines.next().expect("request line").to_owned();
    let mut headers = Vec::new();
    let mut content_length = 0usize;
    for line in lines {
      if let Some((name, value)) = line.split_once(':') {
        let name_lower = name.trim().to_ascii_lowercase();
        let value_trimmed = value.trim().to_owned();
        if name_lower == "content-length" {
          content_length = value_trimmed.parse().expect("valid content-length");
        }
        headers.push((name_lower, value_trimmed));
      }
    }

    while raw.len() < header_end + content_length {
      let n = stream.read(&mut buf).expect("read request body");
      assert!(n > 0, "unexpected EOF while reading body");
      raw.extend_from_slice(&buf[..n]);
    }
    let body = raw[header_end..header_end + content_length].to_vec();

    let response_head = format!(
      "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
      response_body.len()
    );
    stream
      .write_all(response_head.as_bytes())
      .expect("write response headers");
    stream
      .write_all(response_body)
      .expect("write response body");
    stream.flush().expect("flush response");

    CapturedRequest {
      request_line,
      headers,
      body,
    }
  });

  (url, handle)
}

fn assert_header(captured: &CapturedRequest, name: &str, expected: &str) {
  let found = captured
    .headers
    .iter()
    .find(|(k, _)| k == name)
    .map(|(_, v)| v.as_str());
  assert_eq!(found, Some(expected), "header {name} mismatch");
}

#[cfg(feature = "ureq")]
mod sync_client_tests {
  use super::*;
  use hypercurl::{
    http::{ClientError, Response, SyncClient},
    proto::http::RawExchangeOp,
  };

  #[test]
  fn sync_client_executes_typed_and_quirky_info_ops() {
    // 1. perpDexs leading-null wire format + static JSON fast path.
    let (url, server) = spawn_single_response_server("200 OK", b"[null]");
    let client = SyncClient::with_url(url).info();
    let resp: Response<Vec<hypercurl::info::perps::Dex>> = client.perp_dexs().unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.into_data().into_inner().is_empty());
    let captured = server.join().unwrap();
    assert!(captured.request_line.starts_with("POST /info "));
    assert_header(&captured, "content-type", "application/json");
    assert_eq!(captured.body, br#"{"type":"perpDexs"}"#);

    // 2. allMids default DEX via execute_op.
    let (url, server) = spawn_single_response_server("200 OK", br#"{"BTC":"100000.5"}"#);
    let client = SyncClient::with_url(url).info();
    let mids = client.all_mids_default().unwrap().into_data().into_inner();
    assert_eq!(mids.len(), 1);
    assert_eq!(mids[0].name().to_string(), "BTC");
    assert_eq!(mids[0].value().to_string(), "100000.5");
    assert_eq!(server.join().unwrap().body, br#"{"type":"allMids"}"#);

    // 3. metaAndAssetCtxs unknown HIP-3 DEX returns HTTP 500 with body `null` -> Ok(None).
    let (url, server) = spawn_single_response_server("500 Internal Server Error", b"null");
    let client = SyncClient::with_url(url).info();
    let resp = client.meta_and_asset_ctxs_with_dex("unknown").unwrap();
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(resp.into_data().into_inner().is_none());
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"metaAndAssetCtxs","dex":"unknown"}"#
    );

    // 4. Non-2xx error returns ClientError::Decode(DecodeError::HttpStatus).
    let (url, server) = spawn_single_response_server("429 Too Many Requests", b"rate limited");
    let client = SyncClient::with_url(url);
    let err = client.execute_op(info_ops::AllMids).unwrap_err();
    assert!(err.is_decode());
    assert_eq!(err.status(), Some(429));
    assert!(matches!(
      &err,
      ClientError::Decode(DecodeError::HttpStatus(status_err)) if status_err.status() == 429
    ));
    assert_eq!(
      err.unwrap_decode_ref().unwrap_http_status_ref().status(),
      429
    );
    assert_eq!(err.as_decode().unwrap().body_text(), Some("rate limited"));
    let _ = server.join().unwrap();

    // 5. Custom header + URI override via send_op + RawExchangeOp.
    let (url, server) = spawn_single_response_server("200 OK", br#"{"status":"ok"}"#);
    let override_uri: Uri = url.replace("/info", "/exchange").parse().unwrap();
    let client = SyncClient::with_url("http://127.0.0.1:1/unused");
    let req = Request::post(RawExchangeOp::new(r#"{"action":{"type":"noop"}}"#))
      .with_uri(override_uri)
      .with_header(
        HeaderName::from_static("x-api-key"),
        HeaderValue::from_static("secret-token"),
      );
    let raw_resp = client.send_op(req).unwrap().into_data().into_inner();
    assert_eq!(raw_resp, br#"{"status":"ok"}"#);
    let captured = server.join().unwrap();
    assert!(captured.request_line.starts_with("POST /exchange "));
    assert_header(&captured, "x-api-key", "secret-token");
    assert_eq!(captured.body, br#"{"action":{"type":"noop"}}"#);

    // 6. Batch 1B-1 typed endpoints: l2Book, orderStatus, activeAssetData.
    let (url, server) = spawn_single_response_server(
      "200 OK",
      br#"{"coin":"BTC","time":1700000000000,"levels":[[{"px":"95000.0","sz":"1.5","n":3}],[{"px":"95001.0","sz":"2.0","n":4}]],"spread":"1.0"}"#,
    );
    let client = SyncClient::with_url(url).info();
    let book = client
      .l2_book_with_options(
        hypercurl::info::L2BookRequest::new("BTC")
          .with_n_sig_figs(5)
          .with_mantissa(2),
      )
      .unwrap()
      .into_data()
      .into_inner()
      .unwrap();
    assert_eq!(book.best_bid().unwrap().px().to_string(), "95000.0");
    assert_eq!(book.best_ask().unwrap().px().to_string(), "95001.0");
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"l2Book","coin":"BTC","nSigFigs":5,"mantissa":2}"#
    );

    let (url, server) = spawn_single_response_server("200 OK", br#"{"status":"unknownOid"}"#);
    let client = SyncClient::with_url(url).info();
    let status = client
      .order_status(alloy_primitives::Address::ZERO, 42u64)
      .unwrap()
      .into_data()
      .into_inner();
    assert!(status.is_unknown_oid());
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"orderStatus","user":"0x0000000000000000000000000000000000000000","oid":42}"#
    );

    // 7. Batch 1B-2 typed endpoints: userRole, allBorrowLendReserveStates, userDexAbstraction 422.
    let (url, server) = spawn_single_response_server("200 OK", br#"{"role":"user"}"#);
    let client = SyncClient::with_url(url).info();
    let role = client
      .user_role(alloy_primitives::Address::ZERO)
      .unwrap()
      .into_data()
      .into_inner();
    assert_eq!(role, hypercurl::info::UserRole::User);
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"userRole","user":"0x0000000000000000000000000000000000000000"}"#
    );

    let (url, server) = spawn_single_response_server("200 OK", b"[]");
    let client = SyncClient::with_url(url).info();
    let reserves = client
      .all_borrow_lend_reserve_states()
      .unwrap()
      .into_data()
      .into_inner();
    assert!(reserves.is_empty());
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"allBorrowLendReserveStates"}"#
    );

    let (url, server) = spawn_single_response_server(
      "422 Unprocessable Entity",
      b"Failed to deserialize the JSON body into the target type",
    );
    let client = SyncClient::with_url(url).info();
    let err = client
      .user_dex_abstraction(alloy_primitives::Address::ZERO)
      .unwrap_err();
    assert_eq!(err.status(), Some(422));
    assert_eq!(
      err.as_decode().unwrap().body_text(),
      Some("Failed to deserialize the JSON body into the target type")
    );
    let _ = server.join().unwrap();
  }
}

#[cfg(feature = "reqwest")]
mod async_client_tests {
  use super::*;
  use hypercurl::{
    http::{AsyncClient, ClientError},
    proto::http::RawInfoOp,
  };

  #[tokio::test]
  async fn async_client_executes_typed_and_quirky_info_ops() {
    // 1. perpDexs leading-null wire format + static JSON fast path.
    let (url, server) = spawn_single_response_server("200 OK", b"[null]");
    let client = AsyncClient::with_url(url);
    let resp = client.execute_op(info_ops::PerpDexs).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.into_data().into_inner().is_empty());
    let captured = server.join().unwrap();
    assert!(captured.request_line.starts_with("POST /info "));
    assert_header(&captured, "content-type", "application/json");
    assert_eq!(captured.body, br#"{"type":"perpDexs"}"#);

    // 2. metaAndAssetCtxs unknown HIP-3 DEX returns HTTP 500 with body `null` -> Ok(None).
    let (url, server) = spawn_single_response_server("500 Internal Server Error", b"null");
    let client = AsyncClient::with_url(url);
    let resp = client
      .execute_op(info_ops::MetaAndAssetCtxsWithDex::new("unknown"))
      .await
      .unwrap();
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(resp.into_data().into_inner().is_none());
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"metaAndAssetCtxs","dex":"unknown"}"#
    );

    // 3. Non-2xx error returns ClientError::Decode(DecodeError::HttpStatus).
    let (url, server) = spawn_single_response_server("429 Too Many Requests", b"rate limited");
    let client = AsyncClient::with_url(url);
    let err = client.execute_op(info_ops::AllMids).await.unwrap_err();
    assert!(err.is_decode());
    assert_eq!(err.status(), Some(429));
    assert!(matches!(
      &err,
      ClientError::Decode(DecodeError::HttpStatus(status_err)) if status_err.status() == 429
    ));
    assert_eq!(
      err.unwrap_decode_ref().unwrap_http_status_ref().status(),
      429
    );
    let _ = server.join().unwrap();

    // 4. Custom header + URI override via send_op + RawInfoOp.
    let (url, server) = spawn_single_response_server("200 OK", br#"{"ok":true}"#);
    let override_uri: Uri = url.parse().unwrap();
    let client = AsyncClient::with_url("http://127.0.0.1:1/unused");
    let req = Request::post(RawInfoOp::new(r#"{"type":"custom"}"#))
      .with_uri(override_uri)
      .with_header(
        HeaderName::from_static("x-node-token"),
        HeaderValue::from_static("node-123"),
      );
    let raw = client.send_op(req).await.unwrap().into_data().into_inner();
    assert_eq!(raw, br#"{"ok":true}"#);
    let captured = server.join().unwrap();
    assert_header(&captured, "x-node-token", "node-123");
    assert_eq!(captured.body, br#"{"type":"custom"}"#);
  }
}
