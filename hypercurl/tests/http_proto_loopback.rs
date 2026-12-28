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
  spawn_single_response_server_with_headers(
    status_line,
    &[("Content-Type", "application/json")],
    response_body,
  )
}

fn spawn_single_response_server_with_headers(
  status_line: &'static str,
  extra_headers: &'static [(&'static str, &'static str)],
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

    let mut header_lines = String::new();
    for (name, value) in extra_headers {
      header_lines.push_str(name);
      header_lines.push_str(": ");
      header_lines.push_str(value);
      header_lines.push_str("\r\n");
    }
    let response_head = format!(
      "HTTP/1.1 {status_line}\r\n{header_lines}Content-Length: {}\r\nConnection: close\r\n\r\n",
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

fn spawn_base_server(
  responses: Vec<(&'static str, &'static [u8])>,
) -> (String, thread::JoinHandle<Vec<CapturedRequest>>) {
  let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
  let addr = listener.local_addr().expect("listener addr");
  let base_url = format!("http://{addr}");

  let handle = thread::spawn(move || {
    let mut captured = Vec::with_capacity(responses.len());
    for (status_line, response_body) in responses {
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

      captured.push(CapturedRequest {
        request_line,
        headers,
        body,
      });
    }
    captured
  });

  (base_url, handle)
}

fn assert_header(captured: &CapturedRequest, name: &str, expected: &str) {
  let found = captured
    .headers
    .iter()
    .find(|(k, _)| k == name)
    .map(|(_, v)| v.as_str());
  assert_eq!(found, Some(expected), "header {name} mismatch");
}

struct ExchangeFixture {
  fail_encode: bool,
}

impl hypercurl::http::HttpOperation for ExchangeFixture {
  const ENDPOINT: hypercurl::http::EndpointKind = hypercurl::http::EndpointKind::Exchange;
  const WEIGHT: u32 = 1;
  type Output = hypercurl::exchange::ExchangeResponse;

  fn encode_body(&self) -> Result<hypercurl::http::EncodedBody, hypercurl::proto::EncodeError> {
    if self.fail_encode {
      Err(hypercurl::proto::EncodeError::InvalidInput(
        "invalid fixture",
      ))
    } else {
      Ok(hypercurl::http::EncodedBody::from_static_str(
        r#"{"action":"fixture"}"#,
      ))
    }
  }

  fn decode_response(&self, status: u16, body: &[u8]) -> Result<Self::Output, DecodeError> {
    hypercurl::http::decode_exchange_response(status, body)
  }
}

fn assert_malformed_exchange<T>(err: &hypercurl::http::Error<T>, body: &[u8]) {
  use hypercurl::http::RequestDisposition;

  assert_eq!(err.disposition(), RequestDisposition::Unknown);
  assert_eq!(err.status(), Some(200));
  let failed = err.as_decode().unwrap();
  assert!(failed.error().is_json());
  assert_eq!(failed.response().version(), http::Version::HTTP_11);
  assert_eq!(failed.response().body(), body);
  assert_eq!(
    failed
      .response()
      .header_str(&HeaderName::from_static("x-answer")),
    Some("observed")
  );
}

fn assert_exchange_batch(response: hypercurl::exchange::ExchangeResponse) {
  let data = response.unwrap_ok().unwrap_order();
  let statuses = data.statuses();
  assert_eq!(statuses.len(), 3);
  assert_eq!(statuses[0].unwrap_resting_ref().oid().value(), 42);
  assert_eq!(statuses[1].unwrap_error_ref(), "insufficient margin");
  assert_eq!(statuses[2].unwrap_filled_ref().oid().value(), 73);
}

const MALFORMED_EXCHANGE: &[u8] =
  br#"{"status":"ok","response":{"type":"trailingStop","data":{}}}"#;
const REJECTED_EXCHANGE: &[u8] = br#"{"status":"err","response":"invalid order"}"#;
const MIXED_EXCHANGE: &[u8] = br#"{"status":"ok","response":{"type":"order","data":{"statuses":[{"resting":{"oid":42}},{"error":"insufficient margin"},{"filled":{"totalSz":"1","avgPx":"100","oid":73}}]}}}"#;

fn spawn_dropped_response_server() -> (String, thread::JoinHandle<()>) {
  let listener = TcpListener::bind("127.0.0.1:0").unwrap();
  let url = format!("http://{}/exchange", listener.local_addr().unwrap());
  let server = thread::spawn(move || {
    let (mut stream, _) = listener.accept().unwrap();
    let mut buf = [0u8; 1024];
    assert!(stream.read(&mut buf).unwrap() > 0);
  });
  (url, server)
}

#[cfg(feature = "ureq")]
mod client_tests {
  use super::*;
  use hypercurl::{
    http::{Client, ClientError, Response},
    proto::http::RawExchangeOp,
  };

  #[test]
  fn exchange_failures_and_answers_keep_their_outcomes() {
    use hypercurl::http::RequestDisposition;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let client = Client::with_url(format!(
      "http://{}/exchange",
      listener.local_addr().unwrap()
    ));
    let err = client
      .execute_op(ExchangeFixture { fail_encode: true })
      .unwrap_err();
    assert_eq!(err.disposition(), RequestDisposition::NotSent);
    assert!(err.as_encode().is_some());
    assert_eq!(
      listener.accept().unwrap_err().kind(),
      std::io::ErrorKind::WouldBlock
    );

    let err = Client::with_url("not a valid url")
      .execute_op(ExchangeFixture { fail_encode: false })
      .unwrap_err();
    assert_eq!(err.disposition(), RequestDisposition::NotSent);
    assert!(err.as_transport().is_some());

    let (url, server) = spawn_single_response_server_with_headers(
      "200 OK",
      &[("X-Answer", "observed")],
      MALFORMED_EXCHANGE,
    );
    let err = Client::with_url(url)
      .execute_op(ExchangeFixture { fail_encode: false })
      .unwrap_err();
    assert_malformed_exchange(&err, MALFORMED_EXCHANGE);
    let _ = server.join().unwrap();

    let (url, server) = spawn_dropped_response_server();
    let err = Client::with_url(url)
      .execute_op(ExchangeFixture { fail_encode: false })
      .unwrap_err();
    assert_eq!(err.disposition(), RequestDisposition::Unknown);
    assert!(err.as_transport().is_some());
    server.join().unwrap();

    let (url, server) = spawn_single_response_server("200 OK", REJECTED_EXCHANGE);
    let answer = Client::with_url(url)
      .execute_op(ExchangeFixture { fail_encode: false })
      .unwrap()
      .into_data()
      .into_inner();
    assert_eq!(answer.unwrap_err_ref(), "invalid order");
    let _ = server.join().unwrap();

    let (url, server) = spawn_single_response_server("200 OK", MIXED_EXCHANGE);
    let answer = Client::with_url(url)
      .execute_op(ExchangeFixture { fail_encode: false })
      .unwrap()
      .into_data()
      .into_inner();
    assert_exchange_batch(answer);
    let _ = server.join().unwrap();
  }

  #[test]
  fn client_executes_typed_and_quirky_info_ops() {
    // 1. perpDexs leading-null wire format + static JSON fast path.
    let (url, server) = spawn_single_response_server("200 OK", b"[null]");
    let client = Client::with_url(url).info();
    let resp: Response<Vec<hypercurl::info::perps::Dex>> = client.perp_dexs().unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.into_data().into_inner().is_empty());
    let captured = server.join().unwrap();
    assert!(captured.request_line.starts_with("POST /info "));
    assert_header(&captured, "content-type", "application/json");
    assert_eq!(captured.body, br#"{"type":"perpDexs"}"#);

    // 2. allMids default DEX via execute_op.
    let (url, server) = spawn_single_response_server("200 OK", br#"{"BTC":"100000.5"}"#);
    let client = Client::with_url(url).info();
    let mids = client.all_mids_default().unwrap().into_data().into_inner();
    assert_eq!(mids.len(), 1);
    assert_eq!(mids[0].name().to_string(), "BTC");
    assert_eq!(mids[0].value().to_string(), "100000.5");
    assert_eq!(server.join().unwrap().body, br#"{"type":"allMids"}"#);

    // 3. metaAndAssetCtxs unknown HIP-3 DEX returns HTTP 500 with body `null` -> Ok(None).
    let (url, server) = spawn_single_response_server("500 Internal Server Error", b"null");
    let client = Client::with_url(url).info();
    let resp = client.meta_and_asset_ctxs_with_dex("unknown").unwrap();
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(resp.into_data().into_inner().is_none());
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"metaAndAssetCtxs","dex":"unknown"}"#
    );

    // 4. Non-2xx error returns ClientError::Decode(FailedResponse<DecodeError>).
    let (url, server) = spawn_single_response_server("429 Too Many Requests", b"rate limited");
    let client = Client::with_url(url);
    let err = client.execute_op(info_ops::AllMids).unwrap_err();
    assert!(err.is_decode());
    assert_eq!(err.status(), Some(429));
    assert!(matches!(
      &err,
      ClientError::Decode(failed)
        if matches!(failed.error(), DecodeError::HttpStatus(status_err) if status_err.status() == 429)
    ));
    assert_eq!(
      err
        .unwrap_decode_ref()
        .error()
        .unwrap_http_status_ref()
        .status(),
      429
    );
    assert_eq!(
      err.as_decode().unwrap().error().body_text(),
      Some("rate limited")
    );
    assert_eq!(err.as_decode().unwrap().response().body(), b"rate limited");
    let _ = server.join().unwrap();

    // 5. Custom header + URI override via send_op + RawExchangeOp.
    let (url, server) = spawn_single_response_server("200 OK", br#"{"status":"ok"}"#);
    let override_uri: Uri = url.replace("/info", "/exchange").parse().unwrap();
    let client = Client::with_url("http://127.0.0.1:1/unused");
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
    let client = Client::with_url(url).info();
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
    let client = Client::with_url(url).info();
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
    let client = Client::with_url(url).info();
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
    let client = Client::with_url(url).info();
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
    let client = Client::with_url(url).info();
    let err = client
      .user_dex_abstraction(alloy_primitives::Address::ZERO)
      .unwrap_err();
    assert_eq!(err.status(), Some(422));
    assert_eq!(
      err.as_decode().unwrap().error().body_text(),
      Some("Failed to deserialize the JSON body into the target type")
    );
    let _ = server.join().unwrap();

    // 8. Explorer RPC endpoints: blockDetails (Value & ActionTag), txDetails, userDetails, error, null.
    let block_payload = br#"{"type":"blockDetails","blockDetails":{"height":300000000,"blockTime":1726386357810,"hash":"0xbc8ca29934aec997faad38f467279faa782c518b70f7937f8f70b06fbaeb7679","proposer":"0x5ac99df645f3414876c816caa18b2d234024b487","numTxs":1,"txs":[{"time":1726386357810,"user":"0x8bf3ac5c417624b3bde7901de3c4ad7659599060","action":{"type":"cancel","cancels":[{"a":14,"o":37936165424}]},"block":300000000,"hash":"0xd922352fa7994f92f5e60411e1a3000000779f001a040bc0e0698f45b5e8955c","error":null}]}}"#;
    let (url, server) = spawn_single_response_server("200 OK", block_payload);
    let explorer = Client::with_url(url).explorer();
    let block = explorer
      .block_details(300_000_000_u64)
      .unwrap()
      .into_data()
      .into_inner()
      .unwrap();
    assert_eq!(
      block.height(),
      hypercurl::explorer::BlockHeight::new(300_000_000)
    );
    assert_eq!(block.txs_ref()[0].action()["type"], "cancel");
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"blockDetails","height":300000000}"#
    );

    let (url, server) = spawn_single_response_server("200 OK", block_payload);
    let explorer = Client::with_url(url).explorer();
    let tag_block = explorer
      .block_details_as::<hypercurl::explorer::ActionTag>(300_000_000_u64)
      .unwrap()
      .into_data()
      .into_inner()
      .unwrap();
    assert_eq!(tag_block.txs_ref()[0].action().kind_ref(), "cancel");
    let _ = server.join().unwrap();

    let (url, server) = spawn_single_response_server(
      "200 OK",
      br#"{"type":"error","message":"invalid block height: 999999999999999"}"#,
    );
    let explorer = Client::with_url(url).explorer();
    let err = explorer.block_details(999_999_999_999_999_u64).unwrap_err();
    assert_eq!(err.status(), Some(200));
    assert!(err.unwrap_decode_ref().error().is_explorer());
    assert_eq!(
      err
        .unwrap_decode_ref()
        .error()
        .unwrap_explorer_ref()
        .message_ref(),
      "invalid block height: 999999999999999"
    );
    let _ = server.join().unwrap();

    let (url, server) = spawn_single_response_server("200 OK", b"null");
    let explorer = Client::with_url(url).explorer();
    assert!(
      explorer
        .user_details(alloy_primitives::Address::ZERO)
        .unwrap()
        .into_data()
        .into_inner()
        .is_none()
    );
    let _ = server.join().unwrap();
  }

  #[test]
  fn client_routes_private_hypercore_node_options_and_headers() {
    use core::time::Duration;
    use hypercurl::http::{ClientOptions, Network};

    let (node_base, node_server) = spawn_base_server(vec![
      ("200 OK", br#"{"BTC":"100000.0"}"#),
      ("200 OK", br#"{"type":"userDetails","txs":[]}"#),
    ]);
    let (exchange_base, exchange_server) =
      spawn_base_server(vec![("200 OK", br#"{"status":"ok"}"#)]);
    let exchange_url = format!("{exchange_base}/exchange");

    let opts = ClientOptions::private_node(Network::Mainnet, &node_base)
      .with_exchange_url(&exchange_url)
      .try_with_bearer_token("private-token")
      .unwrap()
      .try_with_header("x-tenant", "desk-a")
      .unwrap()
      .with_timeout(Duration::from_secs(5))
      .with_connect_timeout(Duration::from_secs(2))
      .with_user_agent("hypercurl-private/1.0");

    let client = Client::from_options(opts).unwrap();
    assert_eq!(
      client.endpoints().unwrap().info_url().as_str(),
      format!("{node_base}/info")
    );
    assert_eq!(
      client.endpoints().unwrap().explorer_url().as_str(),
      format!("{node_base}/explorer")
    );
    assert_eq!(
      client.endpoints().unwrap().exchange_url().as_str(),
      exchange_url
    );

    // 1. /info routes to private HyperCore node with default auth headers & user-agent.
    let mids = client
      .clone()
      .info()
      .all_mids_default()
      .unwrap()
      .into_data()
      .into_inner();
    assert_eq!(mids.len(), 1);
    assert_eq!(mids[0].name().to_string(), "BTC");

    // 2. /explorer routes to private HyperCore node /explorer path.
    let user = client
      .clone()
      .explorer()
      .user_details_as::<hypercurl::explorer::ActionTag>(alloy_primitives::Address::ZERO)
      .unwrap()
      .into_data()
      .into_inner()
      .unwrap();
    assert!(user.is_empty());

    // 3. /exchange routes to the split override URL, and per-request header overrides x-tenant only.
    let ex_req = Request::post(RawExchangeOp::new(r#"{"action":{"type":"noop"}}"#)).with_header(
      HeaderName::from_static("x-tenant"),
      HeaderValue::from_static("desk-override"),
    );
    let raw = client.send_op(ex_req).unwrap().into_data().into_inner();
    assert_eq!(raw, br#"{"status":"ok"}"#);

    let node_reqs = node_server.join().unwrap();
    assert!(node_reqs[0].request_line.starts_with("POST /info "));
    assert_header(&node_reqs[0], "authorization", "Bearer private-token");
    assert_header(&node_reqs[0], "x-tenant", "desk-a");
    assert_header(&node_reqs[0], "user-agent", "hypercurl-private/1.0");

    assert!(node_reqs[1].request_line.starts_with("POST /explorer "));
    assert_header(&node_reqs[1], "authorization", "Bearer private-token");
    assert_header(&node_reqs[1], "x-tenant", "desk-a");

    let ex_reqs = exchange_server.join().unwrap();
    assert!(ex_reqs[0].request_line.starts_with("POST /exchange "));
    assert_header(&ex_reqs[0], "authorization", "Bearer private-token");
    assert_header(&ex_reqs[0], "x-tenant", "desk-override");
    assert_eq!(
      ex_reqs[0]
        .headers
        .iter()
        .filter(|(k, _)| k == "x-tenant")
        .count(),
      1
    );
  }

  #[cfg(feature = "signing")]
  #[test]
  fn client_exchange_signs_routes_and_decodes_over_loopback() {
    use alloy_primitives::address;
    use hypercurl::{
      Decimal,
      exchange::{
        ExchangeAction, ExchangeRequest, ExchangeResponseData, HyperliquidChain, OrderAction,
        OrderType, OrderWire, SignatureChainId, Tif, UsdSendAction,
      },
      http::{ClientOptions, Network},
      signing::{LocalSigner, SignableAction, recover_address},
    };

    let signer = LocalSigner::from_hex_str(
      "0x0123456789012345678901234567890123456789012345678901234567890123",
    )
    .unwrap();
    let vault = address!("0x1111111111111111111111111111111111111111");
    let dest = address!("0x2222222222222222222222222222222222222222");

    let (base, server) = spawn_base_server(vec![
      (
        "200 OK",
        br#"{"status":"ok","response":{"type":"order","data":{"statuses":[{"resting":{"oid":987654}}]}}}"#,
      ),
      ("200 OK", br#"{"status":"ok","response":{"type":"default"}}"#),
      (
        "200 OK",
        br#"{"status":"err","response":"Order has invalid price."}"#,
      ),
    ]);

    let exchange = Client::from_options(ClientOptions::private_node(Network::Testnet, &base))
      .unwrap()
      .exchange();
    assert_eq!(exchange.network(), Network::Testnet);

    // 1. L1 signed order with vaultAddress and expiresAfter.
    let order = OrderWire::new(
      0,
      true,
      "95000.50".parse::<Decimal>().unwrap(),
      "0.010".parse::<Decimal>().unwrap(),
      false,
      OrderType::limit(Tif::Gtc),
    );
    let resp = exchange
      .place_orders(
        &signer,
        OrderAction::new(vec![order]),
        1_700_000_000_000,
        Some(vault),
        Some(1_700_000_060_000),
      )
      .unwrap()
      .into_data()
      .into_inner();
    let order_data = resp.unwrap_ok().unwrap_order();
    assert_eq!(
      order_data.statuses()[0].unwrap_resting_ref().oid().value(),
      987_654
    );

    // 2. User-signed usdSend action.
    let usd_send = UsdSendAction::new(
      HyperliquidChain::Testnet,
      SignatureChainId::ARBITRUM_SEPOLIA,
      dest,
      "25.50".parse::<Decimal>().unwrap(),
      1_700_000_000_001,
    );
    let resp2 = exchange
      .usd_send(&signer, usd_send)
      .unwrap()
      .into_data()
      .into_inner();
    assert_eq!(resp2.unwrap_ok(), ExchangeResponseData::Default);

    // 3. Exchange-level error response (`status: "err"`).
    let resp3 = exchange
      .update_leverage(
        &signer,
        hypercurl::exchange::UpdateLeverageAction::new(0, true, 10),
        1_700_000_000_002,
        None,
        None,
      )
      .unwrap()
      .into_data()
      .into_inner();
    assert_eq!(resp3.unwrap_err_ref(), "Order has invalid price.");

    let reqs = server.join().unwrap();
    assert_eq!(reqs.len(), 3);
    for (idx, captured) in reqs.iter().enumerate() {
      assert!(
        captured.request_line.starts_with("POST /exchange "),
        "req {idx} targeted wrong path: {}",
        captured.request_line
      );
      let wire: ExchangeRequest<ExchangeAction> =
        serde_json::from_slice(&captured.body).expect("wire exchange request must deserialize");
      let digest = wire
        .action()
        .signing_hash(
          Network::Testnet,
          wire.nonce(),
          wire.vault_address(),
          wire.expires_after(),
        )
        .unwrap();
      let recovered = recover_address(digest, wire.signature()).unwrap();
      assert_eq!(recovered, signer.address(), "req {idx} signature mismatch");
    }
    let req0: ExchangeRequest<ExchangeAction> = serde_json::from_slice(&reqs[0].body).unwrap();
    assert_eq!(req0.vault_address(), Some(vault));
    assert_eq!(req0.expires_after(), Some(1_700_000_060_000));
  }

  #[test]
  fn client_preserves_whole_response_on_failure_and_success() {
    use core::time::Duration;
    use http::header::CONTENT_TYPE;

    // 1. 429 with Retry-After + Hyperliquid error body: status, delay, and error come from one value.
    const BODY_429: &[u8] = br#"{"status":"err","response":"Rate limit exceeded"}"#;
    let (url, server) = spawn_single_response_server_with_headers(
      "429 Too Many Requests",
      &[
        ("Content-Type", "application/json"),
        ("Retry-After", "45"),
        ("X-RateLimit-Remaining", "0"),
      ],
      BODY_429,
    );
    let client = Client::with_url(url);
    let err = client.execute_op(info_ops::AllMids).unwrap_err();
    assert_eq!(err.status(), Some(429));
    let failed = err.as_decode().expect("expected Error::Decode");
    assert_eq!(failed.response().status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(failed.response().status_code(), 429);
    assert_eq!(
      failed.response().retry_after(),
      Some(Duration::from_secs(45))
    );
    assert_eq!(failed.response().retry_after_secs(), Some(45));
    assert_eq!(
      failed
        .response()
        .header_str(&HeaderName::from_static("x-ratelimit-remaining")),
      Some("0")
    );
    assert_eq!(failed.response().body(), BODY_429);
    assert_eq!(failed.error().status(), Some(429));
    let hl_err: hypercurl::exchange::ExchangeResponse =
      serde_json::from_slice(failed.response().body()).unwrap();
    assert_eq!(hl_err.unwrap_err_ref(), "Rate limit exceeded");
    let _ = server.join().unwrap();

    // 2. 202 with an HTML firewall challenge page: status, headers, and HTML body are preserved.
    const HTML_202: &[u8] = b"<!doctype html><html><body>JavaScript challenge</body></html>";
    let (url, server) = spawn_single_response_server_with_headers(
      "202 Accepted",
      &[
        ("Content-Type", "text/html; charset=utf-8"),
        ("X-Amzn-Waf-Action", "challenge"),
      ],
      HTML_202,
    );
    let client = Client::with_url(url);
    let err = client.execute_op(info_ops::AllMids).unwrap_err();
    assert_eq!(err.status(), Some(202));
    let failed = err.as_decode().expect("expected Error::Decode");
    assert!(failed.error().is_json());
    assert_eq!(failed.error().status(), None);
    assert_eq!(failed.response().status(), StatusCode::ACCEPTED);
    assert_eq!(
      failed.response().header_str(&CONTENT_TYPE),
      Some("text/html; charset=utf-8")
    );
    assert_eq!(
      failed
        .response()
        .header_str(&HeaderName::from_static("x-amzn-waf-action")),
      Some("challenge")
    );
    assert_eq!(failed.response().body(), HTML_202);
    assert!(err.to_string().contains("(HTTP 202)"));
    let _ = server.join().unwrap();

    // 3. 200 with an HTML page: status, headers, and HTML body are preserved; Debug stays redacted.
    const HTML_200: &[u8] =
      b"<html><head><title>Verification</title></head><body>Please verify</body></html>";
    let (url, server) = spawn_single_response_server_with_headers(
      "200 OK",
      &[
        ("Content-Type", "text/html"),
        ("X-Firewall-Rule", "bot-check"),
        ("Set-Cookie", "session=super-secret-cookie"),
      ],
      HTML_200,
    );
    let client = Client::with_url(url);
    let err = client.execute_op(info_ops::AllMids).unwrap_err();
    assert_eq!(err.status(), Some(200));
    let failed = err.as_decode().expect("expected Error::Decode");
    assert!(failed.error().is_json());
    assert_eq!(failed.response().status(), StatusCode::OK);
    assert_eq!(
      failed.response().header_str(&CONTENT_TYPE),
      Some("text/html")
    );
    assert_eq!(
      failed
        .response()
        .header_str(&HeaderName::from_static("x-firewall-rule")),
      Some("bot-check")
    );
    assert_eq!(failed.response().body(), HTML_200);
    let resp_dbg = format!("{:?}", failed.response());
    assert!(!resp_dbg.contains("Please verify"));
    assert!(!resp_dbg.contains("super-secret-cookie"));
    let err_dbg = format!("{err:?}");
    assert!(!err_dbg.contains("super-secret-cookie"));
    let _ = server.join().unwrap();

    // 4. 403 with an HTML page: status, headers, and HTML body are preserved.
    const HTML_403: &[u8] =
      b"<html><head><title>403 Forbidden</title></head><body>Access denied</body></html>";
    let (url, server) = spawn_single_response_server_with_headers(
      "403 Forbidden",
      &[
        ("Content-Type", "text/html"),
        ("Cf-Ray", "8a1b2c3d4e5f6a7b-NRT"),
      ],
      HTML_403,
    );
    let client = Client::with_url(url);
    let err = client.execute_op(info_ops::AllMids).unwrap_err();
    assert_eq!(err.status(), Some(403));
    let failed = err.as_decode().expect("expected Error::Decode");
    assert!(failed.error().is_http_status());
    assert_eq!(failed.error().status(), Some(403));
    assert_eq!(failed.response().status(), StatusCode::FORBIDDEN);
    assert_eq!(
      failed.response().header_str(&CONTENT_TYPE),
      Some("text/html")
    );
    assert_eq!(
      failed
        .response()
        .header_str(&HeaderName::from_static("cf-ray")),
      Some("8a1b2c3d4e5f6a7b-NRT")
    );
    assert_eq!(failed.response().body(), HTML_403);
    let _ = server.join().unwrap();

    // 5. Success with response headers: decoded value and response headers are preserved together.
    let (url, server) = spawn_single_response_server_with_headers(
      "200 OK",
      &[
        ("Content-Type", "application/json"),
        ("X-Hyperliquid-Request-Id", "hl-req-99"),
        ("Cf-Ray", "9988776655443322-SJC"),
      ],
      br#"{"BTC":"101234.5","ETH":"3456.25"}"#,
    );
    let client = Client::with_url(url);
    let resp = client.execute_op(info_ops::AllMids).unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
      resp.headers().get("x-hyperliquid-request-id").unwrap(),
      "hl-req-99"
    );
    assert_eq!(
      resp.headers().get("cf-ray").unwrap(),
      "9988776655443322-SJC"
    );
    let mids = resp.into_data().into_inner();
    assert_eq!(mids.len(), 2);
    assert!(
      mids
        .iter()
        .any(|m| m.name().to_string() == "BTC" && m.value().to_string() == "101234.5")
    );
    assert!(
      mids
        .iter()
        .any(|m| m.name().to_string() == "ETH" && m.value().to_string() == "3456.25")
    );
    let _ = server.join().unwrap();
  }
}

#[cfg(feature = "reqwest")]
mod async_client_tests {
  use super::*;
  use hypercurl::{
    http::{AsyncClient, AsyncClientError},
    proto::http::RawInfoOp,
  };

  #[tokio::test]
  async fn open_orders_rejects_rate_limited_empty_list() {
    use alloy_primitives::Address;

    let (url, server) = spawn_single_response_server("200 OK", b"[]");
    let response = AsyncClient::with_url(url)
      .info()
      .open_orders(Address::ZERO)
      .await
      .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.into_data().into_inner().is_empty());
    let _ = server.join().unwrap();

    let (url, server) = spawn_single_response_server_with_headers(
      "429 Too Many Requests",
      &[("Retry-After", "7")],
      b"[]",
    );
    let result = AsyncClient::with_url(url)
      .info()
      .open_orders(Address::ZERO)
      .await;
    let _ = server.join().unwrap();
    assert!(result.is_err(), "a rate-limited reply must not be accepted");
  }

  #[tokio::test]
  async fn exchange_failures_and_answers_keep_their_outcomes() {
    use hypercurl::http::RequestDisposition;

    struct InvalidJson;
    impl serde::Serialize for InvalidJson {
      fn serialize<S>(&self, _: S) -> Result<S::Ok, S::Error>
      where
        S: serde::Serializer,
      {
        Err(serde::ser::Error::custom("cannot encode"))
      }
    }

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let client = AsyncClient::with_url(format!(
      "http://{}/exchange",
      listener.local_addr().unwrap()
    ));
    let err = client
      .execute_op(ExchangeFixture { fail_encode: true })
      .await
      .unwrap_err();
    assert_eq!(err.disposition(), RequestDisposition::NotSent);
    assert!(err.as_encode().is_some());
    assert_eq!(
      listener.accept().unwrap_err().kind(),
      std::io::ErrorKind::WouldBlock
    );

    let err = AsyncClient::with_url(format!(
      "http://{}/exchange",
      listener.local_addr().unwrap()
    ))
    .send_json::<_, serde_json::Value>(Request::json(InvalidJson))
    .await
    .unwrap_err();
    assert_eq!(err.disposition(), RequestDisposition::NotSent);
    assert!(err.as_transport().is_some());
    assert_eq!(
      listener.accept().unwrap_err().kind(),
      std::io::ErrorKind::WouldBlock
    );

    let err = AsyncClient::with_url("not a valid url")
      .execute_op(ExchangeFixture { fail_encode: false })
      .await
      .unwrap_err();
    assert_eq!(err.disposition(), RequestDisposition::NotSent);
    assert!(err.as_transport().is_some());

    let (url, server) = spawn_single_response_server_with_headers(
      "200 OK",
      &[("X-Answer", "observed")],
      MALFORMED_EXCHANGE,
    );
    let err = AsyncClient::with_url(url)
      .execute_op(ExchangeFixture { fail_encode: false })
      .await
      .unwrap_err();
    assert_malformed_exchange(&err, MALFORMED_EXCHANGE);
    let _ = server.join().unwrap();

    let (url, server) = spawn_dropped_response_server();
    let err = AsyncClient::with_url(url)
      .execute_op(ExchangeFixture { fail_encode: false })
      .await
      .unwrap_err();
    assert_eq!(err.disposition(), RequestDisposition::Unknown);
    assert!(err.as_transport().is_some());
    server.join().unwrap();

    let (url, server) = spawn_single_response_server("200 OK", REJECTED_EXCHANGE);
    let answer = AsyncClient::with_url(url)
      .execute_op(ExchangeFixture { fail_encode: false })
      .await
      .unwrap()
      .into_data()
      .into_inner();
    assert_eq!(answer.unwrap_err_ref(), "invalid order");
    let _ = server.join().unwrap();

    let (url, server) = spawn_single_response_server("200 OK", MIXED_EXCHANGE);
    let answer = AsyncClient::with_url(url)
      .execute_op(ExchangeFixture { fail_encode: false })
      .await
      .unwrap()
      .into_data()
      .into_inner();
    assert_exchange_batch(answer);
    let _ = server.join().unwrap();
  }

  #[tokio::test]
  async fn convenience_read_and_custom_requests_preserve_failed_responses() {
    use alloy_primitives::Address;
    use std::time::Duration;

    for body in [b"<html>rate limited</html>".as_slice(), b"[]".as_slice()] {
      let (url, server) = spawn_single_response_server_with_headers(
        "429 Too Many Requests",
        &[("Retry-After", "7")],
        body,
      );
      let err = AsyncClient::with_url(url)
        .info()
        .open_orders(Address::ZERO)
        .await
        .unwrap_err();
      let failed = err.as_decode().unwrap();
      assert_eq!(err.status(), Some(429));
      assert_eq!(failed.response().version(), http::Version::HTTP_11);
      assert_eq!(
        failed.response().retry_after(),
        Some(Duration::from_secs(7))
      );
      assert_eq!(failed.response().body(), body);
      let _ = server.join().unwrap();
    }

    let (url, server) = spawn_single_response_server_with_headers(
      "429 Too Many Requests",
      &[("Retry-After", "7")],
      b"[]",
    );
    let err = AsyncClient::with_url(url)
      .send::<_, Vec<hypercurl::info::BasicOpenOrder>>(Request::json(serde_json::json!({
        "custom": true
      })))
      .await
      .unwrap_err();
    assert_eq!(err.status(), Some(429));
    assert_eq!(err.as_decode().unwrap().response().body(), b"[]");
    assert_eq!(
      err.as_decode().unwrap().response().retry_after_secs(),
      Some(7)
    );
    assert_eq!(server.join().unwrap().body, br#"{"custom":true}"#);

    let (url, server) = spawn_single_response_server_with_headers(
      "429 Too Many Requests",
      &[("Retry-After", "7")],
      b"<html>limited</html>",
    );
    let err = AsyncClient::with_url(url)
      .send_json::<_, serde_json::Value>(Request::raw(reqwest::Body::from("custom body")))
      .await
      .unwrap_err();
    assert_eq!(err.status(), Some(429));
    assert_eq!(
      err.as_decode().unwrap().response().body(),
      b"<html>limited</html>"
    );
    assert_eq!(
      err.as_decode().unwrap().response().retry_after_secs(),
      Some(7)
    );
    assert_eq!(server.join().unwrap().body, b"custom body");

    let (url, server) = spawn_single_response_server("200 OK", b"[]");
    let response = AsyncClient::with_url(url)
      .send::<_, Vec<hypercurl::info::BasicOpenOrder>>(Request::raw("{}"))
      .await
      .unwrap();
    assert!(response.into_data().into_inner().is_empty());
    let _ = server.join().unwrap();

    let (url, server) = spawn_single_response_server("200 OK", br#"{"custom":true}"#);
    let response = AsyncClient::with_url(url)
      .send_json::<_, serde_json::Value>(Request::raw(reqwest::Body::from("{}")))
      .await
      .unwrap()
      .into_data()
      .into_inner();
    assert_eq!(response["custom"], true);
    let _ = server.join().unwrap();

    let (url, server) = spawn_single_response_server_with_headers(
      "200 OK",
      &[("X-Answer", "observed")],
      br#"{"type":"error","message":"unknown block"}"#,
    );
    let err = AsyncClient::with_url(url)
      .explorer()
      .block_details(1u64)
      .await
      .unwrap_err();
    assert_eq!(err.status(), Some(200));
    let failed = err.as_decode().unwrap();
    assert!(failed.error().is_explorer());
    assert_eq!(
      failed.response().body(),
      br#"{"type":"error","message":"unknown block"}"#
    );
    assert_eq!(
      failed
        .response()
        .header_str(&HeaderName::from_static("x-answer")),
      Some("observed")
    );
    let _ = server.join().unwrap();
  }

  #[tokio::test]
  async fn convenience_reads_keep_arguments_and_typed_null_responses() {
    use alloy_primitives::Address;

    let (url, server) = spawn_single_response_server("200 OK", b"[]");
    let result = AsyncClient::with_url(url)
      .info()
      .open_orders_with_dex(Address::ZERO, "alpha")
      .await
      .unwrap();
    assert!(result.into_data().into_inner().is_empty());
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"openOrders","user":"0x0000000000000000000000000000000000000000","dex":"alpha"}"#
    );

    let (url, server) = spawn_single_response_server("500 Internal Server Error", b"null");
    let result = AsyncClient::with_url(url)
      .info()
      .meta_and_asset_ctxs_with_dex("unknown")
      .await
      .unwrap();
    assert_eq!(result.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert!(result.into_data().into_inner().is_none());
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"metaAndAssetCtxs","dex":"unknown"}"#
    );

    let (url, server) = spawn_single_response_server("200 OK", br#"{"status":"unknownOid"}"#);
    let status = AsyncClient::with_url(url)
      .info()
      .order_status(Address::ZERO, 42u64)
      .await
      .unwrap()
      .into_data()
      .into_inner();
    assert!(status.is_unknown_oid());
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"orderStatus","user":"0x0000000000000000000000000000000000000000","oid":42}"#
    );
  }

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

    // 3. Non-2xx error returns AsyncClientError::Decode(FailedResponse<DecodeError>).
    let (url, server) = spawn_single_response_server("429 Too Many Requests", b"rate limited");
    let client = AsyncClient::with_url(url);
    let err = client.execute_op(info_ops::AllMids).await.unwrap_err();
    assert!(err.is_decode());
    assert_eq!(err.status(), Some(429));
    assert!(matches!(
      &err,
      AsyncClientError::Decode(failed)
        if matches!(failed.error(), DecodeError::HttpStatus(status_err) if status_err.status() == 429)
    ));
    assert_eq!(
      err
        .unwrap_decode_ref()
        .error()
        .unwrap_http_status_ref()
        .status(),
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

    // 5. Async Explorer RPC endpoints: txDetails, userDetails, and error envelope.
    let tx_payload = br#"{"type":"txDetails","tx":{"time":1733776136428,"user":"0xe86b057f5eb764c9738d6b0d38170befd0723664","action":{"type":"cancelByCloid","cancels":[{"asset":15,"cloid":"0x0000000000000000003f21b00010004b"}]},"block":416632723,"hash":"0xd1cd453424b3eb295e660418d54f930101005f5a5d0ce924c088dbda99877da2","error":null}}"#;
    let hash =
      alloy_primitives::b256!("0xd1cd453424b3eb295e660418d54f930101005f5a5d0ce924c088dbda99877da2");
    let (url, server) = spawn_single_response_server("200 OK", tx_payload);
    let explorer = AsyncClient::with_url(url).explorer();
    let tx = explorer
      .tx_details(hash)
      .await
      .unwrap()
      .into_data()
      .into_inner()
      .unwrap();
    assert_eq!(tx.hash(), &hash);
    assert_eq!(tx.action()["type"], "cancelByCloid");
    assert_eq!(
      server.join().unwrap().body,
      br#"{"type":"txDetails","hash":"0xd1cd453424b3eb295e660418d54f930101005f5a5d0ce924c088dbda99877da2"}"#
    );

    let (url, server) =
      spawn_single_response_server("200 OK", br#"{"type":"userDetails","txs":[]}"#);
    let explorer = AsyncClient::with_url(url).explorer();
    let user_details = explorer
      .user_details_as::<hypercurl::explorer::ActionTag>(alloy_primitives::Address::ZERO)
      .await
      .unwrap()
      .into_data()
      .into_inner()
      .unwrap();
    assert!(user_details.is_empty());
    let _ = server.join().unwrap();
  }

  #[tokio::test]
  async fn async_client_routes_private_hypercore_node_options_and_headers() {
    use core::time::Duration;
    use hypercurl::{
      http::{ClientOptions, Network},
      proto::http::RawExchangeOp,
    };

    let (node_base, node_server) = spawn_base_server(vec![
      ("200 OK", br#"{"BTC":"100000.0"}"#),
      ("200 OK", br#"{"type":"userDetails","txs":[]}"#),
    ]);
    let (exchange_base, exchange_server) =
      spawn_base_server(vec![("200 OK", br#"{"status":"ok"}"#)]);
    let exchange_url = format!("{exchange_base}/exchange");

    let opts = ClientOptions::private_node(Network::Mainnet, &node_base)
      .with_exchange_url(&exchange_url)
      .try_with_bearer_token("private-token")
      .unwrap()
      .try_with_header("x-tenant", "desk-a")
      .unwrap()
      .with_timeout(Duration::from_secs(5))
      .with_connect_timeout(Duration::from_secs(2))
      .with_user_agent("hypercurl-private/1.0");

    let client = AsyncClient::from_options(opts).unwrap();

    // 1. AsyncClient<Info>::all_mids routes via AsyncClient::execute to private /info with default headers.
    let mids = client
      .clone()
      .info()
      .all_mids("")
      .await
      .unwrap()
      .into_data()
      .into_inner()
      .unwrap();
    assert_eq!(mids.len(), 1);
    assert_eq!(mids[0].name().to_string(), "BTC");

    // 2. AsyncClient<Explorer>::user_details routes via send_op to private /explorer.
    let user = client
      .clone()
      .explorer()
      .user_details_as::<hypercurl::explorer::ActionTag>(alloy_primitives::Address::ZERO)
      .await
      .unwrap()
      .into_data()
      .into_inner()
      .unwrap();
    assert!(user.is_empty());

    // 3. Split /exchange override + per-request header override precedence.
    let ex_req = Request::post(RawExchangeOp::new(r#"{"action":{"type":"noop"}}"#)).with_header(
      HeaderName::from_static("x-tenant"),
      HeaderValue::from_static("desk-override"),
    );
    let raw = client
      .send_op(ex_req)
      .await
      .unwrap()
      .into_data()
      .into_inner();
    assert_eq!(raw, br#"{"status":"ok"}"#);

    let node_reqs = node_server.join().unwrap();
    assert!(node_reqs[0].request_line.starts_with("POST /info "));
    assert_header(&node_reqs[0], "authorization", "Bearer private-token");
    assert_header(&node_reqs[0], "x-tenant", "desk-a");
    assert_header(&node_reqs[0], "user-agent", "hypercurl-private/1.0");

    assert!(node_reqs[1].request_line.starts_with("POST /explorer "));
    assert_header(&node_reqs[1], "authorization", "Bearer private-token");
    assert_header(&node_reqs[1], "x-tenant", "desk-a");

    let ex_reqs = exchange_server.join().unwrap();
    assert!(ex_reqs[0].request_line.starts_with("POST /exchange "));
    assert_header(&ex_reqs[0], "authorization", "Bearer private-token");
    assert_header(&ex_reqs[0], "x-tenant", "desk-override");
    assert_eq!(
      ex_reqs[0]
        .headers
        .iter()
        .filter(|(k, _)| k == "x-tenant")
        .count(),
      1
    );
  }

  #[cfg(feature = "signing")]
  #[tokio::test]
  async fn async_client_exchange_signs_routes_and_decodes_over_loopback() {
    use alloy_primitives::address;
    use hypercurl::{
      exchange::{
        ApproveBuilderFeeAction, CancelWire, ExchangeAction, ExchangeRequest, ExchangeResponseData,
        HyperliquidChain, SignatureChainId,
      },
      http::{ClientOptions, Network},
      signing::{LocalSigner, SignableAction, recover_address},
    };

    let signer = LocalSigner::from_hex_str(
      "0x0123456789012345678901234567890123456789012345678901234567890123",
    )
    .unwrap();
    let builder = address!("0x3333333333333333333333333333333333333333");

    let (base, server) = spawn_base_server(vec![
      (
        "200 OK",
        br#"{"status":"ok","response":{"type":"cancel","data":{"statuses":["success"]}}}"#,
      ),
      (
        "200 OK",
        br#"{"status":"ok","response":{"type":"default"}}"#,
      ),
    ]);

    let exchange = AsyncClient::from_options(ClientOptions::private_node(Network::Mainnet, &base))
      .unwrap()
      .exchange();
    assert_eq!(exchange.network(), Network::Mainnet);

    let cancel_resp = exchange
      .cancel_orders(
        &signer,
        vec![CancelWire::new(0, 42)],
        1_700_000_000_100,
        None,
        None,
      )
      .await
      .unwrap()
      .into_data()
      .into_inner();
    assert!(cancel_resp.unwrap_ok().unwrap_cancel().statuses()[0].is_success());

    let approve = ApproveBuilderFeeAction::new(
      HyperliquidChain::Mainnet,
      SignatureChainId::ARBITRUM_MAINNET,
      builder,
      "0.01%",
      1_700_000_000_101,
    );
    let approve_resp = exchange
      .approve_builder_fee(&signer, approve)
      .await
      .unwrap()
      .into_data()
      .into_inner();
    assert_eq!(approve_resp.unwrap_ok(), ExchangeResponseData::Default);

    let reqs = server.join().unwrap();
    assert_eq!(reqs.len(), 2);
    for (idx, captured) in reqs.iter().enumerate() {
      assert!(captured.request_line.starts_with("POST /exchange "));
      let wire: ExchangeRequest<ExchangeAction> = serde_json::from_slice(&captured.body).unwrap();
      let digest = wire
        .action()
        .signing_hash(
          Network::Mainnet,
          wire.nonce(),
          wire.vault_address(),
          wire.expires_after(),
        )
        .unwrap();
      assert_eq!(
        recover_address(digest, wire.signature()).unwrap(),
        signer.address(),
        "async req {idx} signature mismatch"
      );
    }
  }

  #[tokio::test]
  async fn async_client_preserves_whole_response_on_failure_and_success() {
    use core::time::Duration;
    use http::header::CONTENT_TYPE;

    // 1. 429 with Retry-After + Hyperliquid error body: status, delay, and error come from one value.
    const BODY_429: &[u8] = br#"{"status":"err","response":"Rate limit exceeded"}"#;
    let (url, server) = spawn_single_response_server_with_headers(
      "429 Too Many Requests",
      &[
        ("Content-Type", "application/json"),
        ("Retry-After", "45"),
        ("X-RateLimit-Remaining", "0"),
      ],
      BODY_429,
    );
    let client = AsyncClient::with_url(url);
    let err = client.execute_op(info_ops::AllMids).await.unwrap_err();
    assert_eq!(err.status(), Some(429));
    let failed = err.as_decode().expect("expected Error::Decode");
    assert_eq!(failed.response().status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(failed.response().status_code(), 429);
    assert_eq!(
      failed.response().retry_after(),
      Some(Duration::from_secs(45))
    );
    assert_eq!(failed.response().retry_after_secs(), Some(45));
    assert_eq!(
      failed
        .response()
        .header_str(&HeaderName::from_static("x-ratelimit-remaining")),
      Some("0")
    );
    assert_eq!(failed.response().body(), BODY_429);
    assert_eq!(failed.error().status(), Some(429));
    let hl_err: hypercurl::exchange::ExchangeResponse =
      serde_json::from_slice(failed.response().body()).unwrap();
    assert_eq!(hl_err.unwrap_err_ref(), "Rate limit exceeded");
    let _ = server.join().unwrap();

    // 2. 202 with an HTML firewall challenge page: status, headers, and HTML body are preserved.
    const HTML_202: &[u8] = b"<!doctype html><html><body>JavaScript challenge</body></html>";
    let (url, server) = spawn_single_response_server_with_headers(
      "202 Accepted",
      &[
        ("Content-Type", "text/html; charset=utf-8"),
        ("X-Amzn-Waf-Action", "challenge"),
      ],
      HTML_202,
    );
    let client = AsyncClient::with_url(url);
    let err = client.execute_op(info_ops::AllMids).await.unwrap_err();
    assert_eq!(err.status(), Some(202));
    let failed = err.as_decode().expect("expected Error::Decode");
    assert!(failed.error().is_json());
    assert_eq!(failed.error().status(), None);
    assert_eq!(failed.response().status(), StatusCode::ACCEPTED);
    assert_eq!(
      failed.response().header_str(&CONTENT_TYPE),
      Some("text/html; charset=utf-8")
    );
    assert_eq!(
      failed
        .response()
        .header_str(&HeaderName::from_static("x-amzn-waf-action")),
      Some("challenge")
    );
    assert_eq!(failed.response().body(), HTML_202);
    assert!(err.to_string().contains("(HTTP 202)"));
    let _ = server.join().unwrap();

    // 3. 200 with an HTML page: status, headers, and HTML body are preserved; Debug stays redacted.
    const HTML_200: &[u8] =
      b"<html><head><title>Verification</title></head><body>Please verify</body></html>";
    let (url, server) = spawn_single_response_server_with_headers(
      "200 OK",
      &[
        ("Content-Type", "text/html"),
        ("X-Firewall-Rule", "bot-check"),
        ("Set-Cookie", "session=super-secret-cookie"),
      ],
      HTML_200,
    );
    let client = AsyncClient::with_url(url);
    let err = client.execute_op(info_ops::AllMids).await.unwrap_err();
    assert_eq!(err.status(), Some(200));
    let failed = err.as_decode().expect("expected Error::Decode");
    assert!(failed.error().is_json());
    assert_eq!(failed.response().status(), StatusCode::OK);
    assert_eq!(
      failed.response().header_str(&CONTENT_TYPE),
      Some("text/html")
    );
    assert_eq!(
      failed
        .response()
        .header_str(&HeaderName::from_static("x-firewall-rule")),
      Some("bot-check")
    );
    assert_eq!(failed.response().body(), HTML_200);
    let resp_dbg = format!("{:?}", failed.response());
    assert!(!resp_dbg.contains("Please verify"));
    assert!(!resp_dbg.contains("super-secret-cookie"));
    let err_dbg = format!("{err:?}");
    assert!(!err_dbg.contains("super-secret-cookie"));
    let _ = server.join().unwrap();

    // 4. 403 with an HTML page: status, headers, and HTML body are preserved.
    const HTML_403: &[u8] =
      b"<html><head><title>403 Forbidden</title></head><body>Access denied</body></html>";
    let (url, server) = spawn_single_response_server_with_headers(
      "403 Forbidden",
      &[
        ("Content-Type", "text/html"),
        ("Cf-Ray", "8a1b2c3d4e5f6a7b-NRT"),
      ],
      HTML_403,
    );
    let client = AsyncClient::with_url(url);
    let err = client.execute_op(info_ops::AllMids).await.unwrap_err();
    assert_eq!(err.status(), Some(403));
    let failed = err.as_decode().expect("expected Error::Decode");
    assert!(failed.error().is_http_status());
    assert_eq!(failed.error().status(), Some(403));
    assert_eq!(failed.response().status(), StatusCode::FORBIDDEN);
    assert_eq!(
      failed.response().header_str(&CONTENT_TYPE),
      Some("text/html")
    );
    assert_eq!(
      failed
        .response()
        .header_str(&HeaderName::from_static("cf-ray")),
      Some("8a1b2c3d4e5f6a7b-NRT")
    );
    assert_eq!(failed.response().body(), HTML_403);
    let _ = server.join().unwrap();

    // 5. Success with response headers: decoded value and response headers are preserved together.
    let (url, server) = spawn_single_response_server_with_headers(
      "200 OK",
      &[
        ("Content-Type", "application/json"),
        ("X-Hyperliquid-Request-Id", "hl-req-99"),
        ("Cf-Ray", "9988776655443322-SJC"),
      ],
      br#"{"BTC":"101234.5","ETH":"3456.25"}"#,
    );
    let client = AsyncClient::with_url(url);
    let resp = client.execute_op(info_ops::AllMids).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(resp.remote_addr().is_some());
    assert_eq!(
      resp.headers().get("x-hyperliquid-request-id").unwrap(),
      "hl-req-99"
    );
    assert_eq!(
      resp.headers().get("cf-ray").unwrap(),
      "9988776655443322-SJC"
    );
    let mids = resp.into_data().into_inner();
    assert_eq!(mids.len(), 2);
    assert!(
      mids
        .iter()
        .any(|m| m.name().to_string() == "BTC" && m.value().to_string() == "101234.5")
    );
    assert!(
      mids
        .iter()
        .any(|m| m.name().to_string() == "ETH" && m.value().to_string() == "3456.25")
    );
    let _ = server.join().unwrap();
  }
}
