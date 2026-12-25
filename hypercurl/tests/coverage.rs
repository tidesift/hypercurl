mod core_coverage {
  use core::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    ops::{Deref, DerefMut},
    time::Duration,
  };

  use http::{HeaderMap, HeaderName, HeaderValue, StatusCode, Uri, Version};
  use hypercurl::{
    http::{
      ClientOptions, ClientOptionsError, EndpointOptions, Error as HttpError, FailedResponse,
      HttpClientOptions, Json, Network, RawHttpResponse, RawJson, Request, RequestData, Response,
      ResponseData,
    },
    proto::{DecodeError, EncodeError},
    ws::{ReconnectPolicy, WsConnectOptions, WsError, WsOptions, WsOptionsError},
  };

  #[test]
  fn http_request_response_error_and_options() {
    // Request<B> trait impls and builders
    let raw_http = ::http::Request::new(RequestData::new(10u32));
    let mut req = Request::from(raw_http);
    req.deref_mut().headers_mut().insert(
      HeaderName::from_static("x-test"),
      HeaderValue::from_static("1"),
    );
    assert_eq!(
      <Request<u32> as AsRef<::http::Request<RequestData<u32>>>>::as_ref(&req)
        .headers()
        .get("x-test")
        .unwrap(),
      "1"
    );
    <Request<u32> as AsMut<::http::Request<RequestData<u32>>>>::as_mut(&mut req)
      .headers_mut()
      .insert(
        HeaderName::from_static("x-test2"),
        HeaderValue::from_static("2"),
      );
    assert_eq!(*<Request<u32> as AsRef<u32>>::as_ref(&req), 10);
    *<Request<u32> as AsMut<u32>>::as_mut(&mut req) = 20;
    assert_eq!(req.into_data().into_inner(), 20);

    let req2 = Request::from_http(::http::Request::new(RequestData::new(5u32)))
      .with_uri(Uri::from_static("http://127.0.0.1/info"))
      .with_header(
        HeaderName::from_static("x-k"),
        HeaderValue::from_static("v"),
      )
      .map_data(|v| v + 1);
    assert_eq!(req2.into_inner(), 6);
    assert_eq!(Request::json(7u32).into_inner(), Json(7u32));
    assert_eq!(Request::raw("{}").into_inner(), RawJson("{}"));

    // Response<D> trait impls
    let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080);
    let mut resp =
      Response::new(::http::Response::new(ResponseData::new(100u32))).with_remote_addr(Some(addr));
    assert_eq!(resp.remote_addr(), Some(addr));
    assert_eq!(resp.deref().status().as_u16(), 200);
    resp.deref_mut().headers_mut().insert(
      HeaderName::from_static("x-r"),
      HeaderValue::from_static("ok"),
    );
    assert!(
      <Response<u32> as AsRef<::http::Response<ResponseData<u32>>>>::as_ref(&resp)
        .headers()
        .contains_key("x-r")
    );
    <Response<u32> as AsMut<::http::Response<ResponseData<u32>>>>::as_mut(&mut resp)
      .headers_mut()
      .insert(
        HeaderName::from_static("x-r2"),
        HeaderValue::from_static("ok2"),
      );
    assert_eq!(*<Response<u32> as AsRef<u32>>::as_ref(&resp), 100);
    *<Response<u32> as AsMut<u32>>::as_mut(&mut resp) = 200;
    let raw_resp: ::http::Response<ResponseData<u32>> = resp.clone().into();
    assert_eq!(raw_resp.body().as_inner(), &200);
    assert_eq!(resp.into_data().into_inner(), 200);

    // http::Error accessors
    let enc_err: HttpError<&'static str> = HttpError::Encode(EncodeError::InvalidInput("bad"));
    assert!(enc_err.as_encode().is_some());
    assert!(enc_err.as_transport().is_none());
    assert!(enc_err.as_decode().is_none());
    assert_eq!(enc_err.status(), None);

    let trans_err: HttpError<&'static str> = HttpError::Transport("io");
    assert!(trans_err.as_encode().is_none());
    assert_eq!(trans_err.as_transport(), Some(&"io"));
    assert!(trans_err.as_decode().is_none());
    assert_eq!(trans_err.status(), None);

    let mut rate_headers = HeaderMap::new();
    rate_headers.insert(::http::header::RETRY_AFTER, HeaderValue::from_static("12"));
    let failed_429 = RawHttpResponse::new(
      StatusCode::TOO_MANY_REQUESTS,
      Version::HTTP_11,
      rate_headers,
      b"slow down".to_vec(),
    )
    .decode_with::<(), DecodeError>(|resp| {
      Err(DecodeError::http_status(resp.status_code(), resp.body()))
    })
    .unwrap_err();
    let dec_err: HttpError<std::io::Error> = HttpError::from(failed_429);
    let failed_ref: &FailedResponse<DecodeError> = dec_err.as_decode().unwrap();
    assert_eq!(failed_ref.error().status(), Some(429));
    assert_eq!(
      failed_ref.response().retry_after(),
      Some(Duration::from_secs(12))
    );
    assert_eq!(dec_err.status(), Some(429));
    assert!(dec_err.to_string().contains("(HTTP 429)"));
    assert!(std::error::Error::source(&dec_err).is_some());

    let mut html_headers = HeaderMap::new();
    html_headers.insert(
      ::http::header::SET_COOKIE,
      HeaderValue::from_static("session=secret-token"),
    );
    let failed_200 = RawHttpResponse::new(
      StatusCode::OK,
      Version::HTTP_11,
      html_headers,
      b"<html>challenge-body</html>".to_vec(),
    )
    .decode_with::<(), DecodeError>(|_| Err(DecodeError::UnexpectedResponse("html")))
    .unwrap_err();
    let dec_err_200: HttpError<&'static str> = HttpError::from(failed_200);
    assert_eq!(dec_err_200.status(), Some(200));
    assert!(
      dec_err_200
        .as_decode()
        .unwrap()
        .error()
        .is_unexpected_response()
    );
    assert!(dec_err_200.to_string().contains("(HTTP 200)"));
    let dbg_200 = format!("{dec_err_200:?}");
    assert!(!dbg_200.contains("challenge-body"));
    assert!(!dbg_200.contains("secret-token"));

    #[cfg(feature = "signing")]
    {
      let sign_err: HttpError<&'static str> =
        HttpError::Signing(hypercurl::signing::SigningError::InvalidPrivateKey);
      assert!(sign_err.as_signing().is_some());
      assert!(enc_err.as_signing().is_none());
    }

    // ClientOptions & ClientOptionsError
    let mut opts = ClientOptions::default();
    assert_eq!(opts.network(), Network::Mainnet);
    opts.endpoints_mut().set_network(Network::Testnet);
    assert_eq!(opts.endpoints().network(), Network::Testnet);
    opts.http_mut().default_headers_mut().insert(
      HeaderName::from_static("x-a"),
      HeaderValue::from_static("1"),
    );
    assert!(opts.http().default_headers().contains_key("x-a"));
    opts.default_headers_mut().insert(
      HeaderName::from_static("x-b"),
      HeaderValue::from_static("2"),
    );
    assert!(opts.default_headers().contains_key("x-b"));

    let mut extra_headers = HeaderMap::new();
    extra_headers.insert(
      HeaderName::from_static("x-c"),
      HeaderValue::from_static("3"),
    );
    let opts = ClientOptions::testnet()
      .with_endpoints(EndpointOptions::for_network(Network::Mainnet))
      .with_http(HttpClientOptions::new())
      .with_ws_url("wss://example.com/ws")
      .with_timeout(Duration::from_secs(5))
      .with_connect_timeout(Duration::from_secs(2))
      .with_user_agent("hypercurl-test")
      .with_header(
        HeaderName::from_static("x-d"),
        HeaderValue::from_static("4"),
      )
      .with_headers(extra_headers);
    assert_eq!(opts.timeout(), Some(Duration::from_secs(5)));
    assert_eq!(opts.connect_timeout(), Some(Duration::from_secs(2)));
    assert_eq!(opts.user_agent(), Some("hypercurl-test"));
    let cleared = opts
      .clear_timeout()
      .clear_connect_timeout()
      .clear_user_agent();
    assert_eq!(cleared.timeout(), None);
    assert_eq!(cleared.connect_timeout(), None);
    assert_eq!(cleared.user_agent(), None);
    assert_eq!(
      ClientOptions::for_network(Network::Testnet).network(),
      Network::Testnet
    );
    assert_eq!(ClientOptions::mainnet().network(), Network::Mainnet);

    let bad_name = HeaderName::from_bytes(b"bad header").unwrap_err();
    let bad_val = HeaderValue::from_str("\n").unwrap_err();
    assert!(ClientOptionsError::from(bad_name).is_transport());
    assert!(ClientOptionsError::from(bad_val).is_transport());
  }

  #[test]
  fn ws_options_and_ws_error_coverage() {
    let mut opts = WsOptions::default();
    assert_eq!(opts.network(), Network::Mainnet);
    opts.endpoints_mut().set_network(Network::Testnet);
    assert_eq!(opts.endpoints().network(), Network::Testnet);
    opts.connect_options_mut().default_headers_mut().insert(
      HeaderName::from_static("x-w"),
      HeaderValue::from_static("1"),
    );
    assert!(opts.connect_options().default_headers().contains_key("x-w"));
    opts.default_headers_mut().insert(
      HeaderName::from_static("x-w2"),
      HeaderValue::from_static("2"),
    );
    assert!(opts.default_headers().contains_key("x-w2"));

    let policy = ReconnectPolicy::exponential(
      Duration::from_millis(10),
      Duration::from_millis(50),
      Some(2),
    )
    .unwrap();
    let built = WsOptions::for_network(Network::Testnet)
      .with_connect_options(WsConnectOptions::new("wss://example.com/ws"))
      .with_ws_url("wss://example.com/ws")
      .with_header("x-h", "val")
      .unwrap()
      .with_bearer_token("tok")
      .unwrap()
      .with_connect_timeout(Duration::from_secs(3))
      .without_connect_timeout()
      .with_connect_timeout(Duration::from_secs(4))
      .with_read_timeout(Duration::from_secs(2))
      .without_read_timeout()
      .with_read_timeout(Duration::from_secs(1))
      .with_user_agent("ws-test")
      .without_user_agent()
      .with_user_agent("ws-test2")
      .with_reconnect_policy(policy)
      .with_event_buffer(64);
    assert_eq!(built.connect_timeout(), Some(Duration::from_secs(4)));
    assert_eq!(built.read_timeout(), Some(Duration::from_secs(1)));
    assert_eq!(built.user_agent(), Some("ws-test2"));
    assert_eq!(built.reconnect_policy(), policy);
    assert_eq!(built.event_buffer(), 64);

    #[cfg(feature = "serde")]
    let built = {
      let scfg = hypercurl::ws::WsSessionConfig::public_default().with_ping_interval_ms(5_000);
      let b = built.with_session_config(scfg);
      assert_eq!(b.session_config(), scfg);
      b
    };

    let resolved = built.resolve().unwrap();
    assert_eq!(resolved.endpoints().network(), Network::Testnet);
    assert_eq!(resolved.network(), Network::Testnet);
    assert_eq!(resolved.ws_url().as_str(), "wss://example.com/ws");
    assert!(resolved.default_headers().contains_key("x-h"));
    assert_eq!(resolved.connect_timeout(), Some(Duration::from_secs(4)));
    assert_eq!(resolved.read_timeout(), Some(Duration::from_secs(1)));
    assert_eq!(resolved.user_agent(), Some("ws-test2"));
    assert_eq!(resolved.reconnect_policy(), policy);
    assert_eq!(resolved.event_buffer(), 64);
    assert!(
      resolved
        .build_handshake_headers()
        .contains_key("user-agent")
    );
    assert_eq!(WsOptions::mainnet().network(), Network::Mainnet);
    assert_eq!(WsOptions::testnet().network(), Network::Testnet);
    assert_eq!(
      WsOptions::private_node(Network::Mainnet, "http://127.0.0.1:3001").network(),
      Network::Mainnet
    );

    let bad_name = HeaderName::from_bytes(b"bad header").unwrap_err();
    let bad_val = HeaderValue::from_str("\n").unwrap_err();
    assert!(WsOptionsError::from(bad_name).is_connect());
    assert!(WsOptionsError::from(bad_val).is_connect());

    // WsError accessors & map_transport across every compiled variant
    let opt_err: WsError<u32> = WsError::from(hypercurl::ws::WsConnectOptionsError::EmptyUserAgent);
    assert!(opt_err.as_options().is_some());
    assert!(opt_err.as_transport().is_none());
    assert!(opt_err.map_transport(|n| n + 1).is_options());

    let hs_raw = ::http::Request::builder()
      .header("bad header", "v")
      .body(())
      .unwrap_err();
    let hs_err: WsError<u32> = WsError::InvalidHandshakeRequest(hs_raw);
    assert!(hs_err.as_options().is_none());
    assert!(
      hs_err
        .map_transport(|n| n + 1)
        .is_invalid_handshake_request()
    );

    let t_err: WsError<u32> = WsError::Transport(41);
    assert_eq!(t_err.as_transport(), Some(&41));
    assert_eq!(t_err.map_transport(|n| n + 1).as_transport(), Some(&42));

    let closed_err: WsError<u32> = WsError::Closed;
    assert!(closed_err.map_transport(|n| n + 1).is_closed());

    #[cfg(feature = "serde")]
    {
      use hypercurl::ws::{PostFailure, WsPostDecodeError, WsPostFailure, WsSessionError};
      let s_err: WsError<u32> = WsError::Session(WsSessionError::NotConnected);
      assert!(s_err.as_session().is_some());
      assert!(s_err.as_post_decode().is_none());
      assert!(s_err.as_post_failed().is_none());
      assert!(s_err.map_transport(|n| n + 1).is_session());

      let pd_err: WsError<u32> = WsError::PostDecode(WsPostDecodeError::ServerError(
        hypercurl::Utf8Bytes::from_static("e"),
      ));
      assert!(pd_err.as_post_decode().is_some());
      assert!(pd_err.as_session().is_none());
      assert!(pd_err.map_transport(|n| n + 1).is_post_decode());

      let pf_err: WsError<u32> = WsError::PostFailed(WsPostFailure::new(1, PostFailure::TimedOut));
      assert!(pf_err.as_post_failed().is_some());
      assert!(pf_err.map_transport(|n| n + 1).is_post_failed());
    }

    #[cfg(feature = "deflate")]
    {
      let d_err: WsError<u32> =
        WsError::Decompress(hypercurl::ws::WsDecompressError::OutputLimitExceeded(1));
      assert!(d_err.as_decompress().is_some());
      assert!(WsError::<u32>::Closed.as_decompress().is_none());
      assert!(d_err.map_transport(|n| n + 1).is_decompress());
    }

    #[cfg(feature = "signing")]
    {
      let sg_err: WsError<u32> =
        WsError::Signing(hypercurl::signing::SigningError::InvalidPrivateKey);
      assert!(sg_err.as_signing().is_some());
      assert!(WsError::<u32>::Closed.as_signing().is_none());
      assert!(sg_err.map_transport(|n| n + 1).is_signing());
    }
  }
}

#[cfg(all(not(miri), any(feature = "ureq", feature = "reqwest")))]
mod mock_http {
  use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{
      Arc,
      atomic::{AtomicBool, Ordering},
    },
    thread,
  };

  pub struct MockRouterServer {
    base_url: String,
    addr: SocketAddr,
    shutdown: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
  }

  impl MockRouterServer {
    pub fn spawn() -> Self {
      let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback router");
      let addr = listener.local_addr().expect("local addr");
      let base_url = format!("http://{addr}");
      let shutdown = Arc::new(AtomicBool::new(false));
      let flag = Arc::clone(&shutdown);

      let handle = thread::spawn(move || {
        while !flag.load(Ordering::SeqCst) {
          let Ok((mut stream, _)) = listener.accept() else {
            break;
          };
          if flag.load(Ordering::SeqCst) {
            break;
          }
          handle_conn(&mut stream);
        }
      });

      Self {
        base_url,
        addr,
        shutdown,
        handle: Some(handle),
      }
    }

    pub fn base_url(&self) -> &str {
      &self.base_url
    }
  }

  impl Drop for MockRouterServer {
    fn drop(&mut self) {
      self.shutdown.store(true, Ordering::SeqCst);
      let _ = TcpStream::connect(self.addr);
      if let Some(handle) = self.handle.take() {
        let _ = handle.join();
      }
    }
  }

  fn handle_conn(stream: &mut TcpStream) {
    let mut raw = Vec::new();
    let mut buf = [0u8; 4096];

    let header_end = loop {
      match stream.read(&mut buf) {
        Ok(0) | Err(_) => return,
        Ok(n) => {
          raw.extend_from_slice(&buf[..n]);
          if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos + 4;
          }
        }
      }
    };

    let head = String::from_utf8_lossy(&raw[..header_end - 4]);
    let mut lines = head.split("\r\n");
    let request_line = lines.next().unwrap_or_default().to_owned();
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("POST");
    let path = parts.next().unwrap_or("/info");

    let mut content_length = 0usize;
    for line in lines {
      if let Some((name, value)) = line.split_once(':')
        && name.trim().eq_ignore_ascii_case("content-length")
      {
        content_length = value.trim().parse().unwrap_or(0);
      }
    }

    while raw.len() < header_end + content_length {
      match stream.read(&mut buf) {
        Ok(0) | Err(_) => break,
        Ok(n) => raw.extend_from_slice(&buf[..n]),
      }
    }
    let body = &raw[header_end..raw.len().min(header_end + content_length)];
    let (content_type, resp_body) = route_response(path, body);

    let head_resp = if method.eq_ignore_ascii_case("HEAD") {
      format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
      )
    } else {
      format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        resp_body.len()
      )
    };
    let _ = stream.write_all(head_resp.as_bytes());
    if !method.eq_ignore_ascii_case("HEAD") {
      let _ = stream.write_all(resp_body);
    }
    let _ = stream.flush();
  }

  fn route_response(path: &str, body: &[u8]) -> (&'static str, &'static [u8]) {
    if body == b"RAW_NON_JSON" {
      return ("text/plain", b"plain-text-response");
    }

    if path.ends_with("/exchange") {
      return (
        "application/json",
        br#"{"status":"ok","response":{"type":"default"}}"#,
      );
    }

    let req_type = serde_json::from_slice::<serde_json::Value>(body)
      .ok()
      .and_then(|v| v.get("type").and_then(|t| t.as_str()).map(str::to_owned))
      .unwrap_or_default();

    if path.ends_with("/explorer") {
      let resp: &'static [u8] = match req_type.as_str() {
        "blockDetails" => br#"{"type":"blockDetails","blockDetails":{"height":100,"blockTime":1700000000000,"hash":"0xd922352fa7994f92f5e60411e1a3000000779f001a040bc0e0698f45b5e8955c","proposer":"0x1111111111111111111111111111111111111111","numTxs":1,"txs":[{"time":1700000000000,"user":"0x1111111111111111111111111111111111111111","action":{"type":"cancel"},"block":100,"hash":"0xd922352fa7994f92f5e60411e1a3000000779f001a040bc0e0698f45b5e8955c","error":null}]}}"#,
        "txDetails" => br#"{"type":"txDetails","tx":{"time":1700000000000,"user":"0x1111111111111111111111111111111111111111","action":{"type":"cancel"},"block":100,"hash":"0xd922352fa7994f92f5e60411e1a3000000779f001a040bc0e0698f45b5e8955c","error":null}}"#,
        "userDetails" => br#"{"type":"userDetails","txs":[{"time":1700000000000,"user":"0x1111111111111111111111111111111111111111","action":{"type":"cancel"},"block":100,"hash":"0xd922352fa7994f92f5e60411e1a3000000779f001a040bc0e0698f45b5e8955c","error":null}]}"#,
        _ => b"null",
      };
      return ("application/json", resp);
    }

    let resp: &'static [u8] = match req_type.as_str() {
      "meta" => br#"{"universe":[],"marginTables":[],"collateralToken":0}"#,
      "allPerpMetas" => br#"[{"universe":[],"marginTables":[],"collateralToken":0}]"#,
      "metaAndAssetCtxs" => br#"[{"universe":[],"marginTables":[],"collateralToken":0},[]]"#,
      "perpDexs" => b"[null]",
      "perpDexStatus" | "perpDexLimits" | "perpAnnotation" | "settledOutcome"
      | "outcomeDeployerLimits" | "tokenDetails" | "l2Book" | "userStarState" | "subAccounts"
      | "vaultDetails" => b"null",
      "perpCategories"
      | "perpConciseAnnotations"
      | "fundingHistory"
      | "predictedFundings"
      | "userFunding"
      | "userNonFundingLedgerUpdates"
      | "perpsAtOpenInterestCap"
      | "outcomeTemplates"
      | "candleSnapshot"
      | "openOrders"
      | "frontendOpenOrders"
      | "historicalOrders"
      | "userFills"
      | "userFillsByTime"
      | "userTwapSliceFills"
      | "approvedBuilders"
      | "portfolio"
      | "userVaultEquities"
      | "delegations"
      | "delegatorHistory"
      | "delegatorRewards"
      | "allBorrowLendReserveStates" => b"[]",
      "clearinghouseState" => br#"{"marginSummary":{"accountValue":"100.0","totalNtlPos":"0.0","totalRawUsd":"100.0","totalMarginUsed":"0.0"},"crossMarginSummary":{"accountValue":"100.0","totalNtlPos":"0.0","totalRawUsd":"100.0","totalMarginUsed":"0.0"},"crossMaintenanceMarginUsed":"0.0","withdrawable":"100.0","assetPositions":[],"time":1700000000000}"#,
      "spotMeta" => br#"{"universe":[],"tokens":[]}"#,
      "spotMetaAndAssetCtxs" => br#"[{"universe":[],"tokens":[]},[]]"#,
      "perpDeployAuctionStatus" | "spotPairDeployAuctionStatus" => {
        br#"{"startTimeSeconds":1700000000,"durationSeconds":3600,"startGas":"10.0"}"#
      }
      "spotDeployState" => {
        br#"{"states":[],"gasAuction":{"startTimeSeconds":1700000000,"durationSeconds":3600,"startGas":"10.0"}}"#
      }
      "spotClearinghouseState" => br#"{"balances":[]}"#,
      "outcomeMeta" => br#"{"outcomes":[],"questions":[],"deployers":[],"feeScale":"0.0"}"#,
      "isVip" => b"false",
      "allMids" => b"{}",
      "orderStatus" => br#"{"status":"unknownOid"}"#,
      "activeAssetData" => br#"{"user":"0x1111111111111111111111111111111111111111","coin":"BTC","leverage":{"type":"cross","value":20},"maxTradeSzs":["1.0","1.0"],"availableToTrade":["100.0","100.0"],"markPx":"95000.0"}"#,
      "userRateLimit" => {
        br#"{"cumVlm":"0.0","nRequestsUsed":1,"nRequestsCap":10000,"nRequestsSurplus":0}"#
      }
      "userRole" => br#"{"role":"user"}"#,
      "userFees" => br#"{"dailyUserVlm":[],"feeSchedule":{"cross":"0.00045","add":"0.00015","spotCross":"0.0007","spotAdd":"0.0004","tiers":{"vip":[],"mm":[]},"referralDiscount":"0.04","stakingDiscountTiers":[]},"userCrossRate":"0.00045","userAddRate":"0.00015","userSpotCrossRate":"0.0007","userSpotAddRate":"0.0004","activeReferralDiscount":"0.0","feeTrialEscrow":"0.0","activeStakingDiscount":{"bpsOfMaxSupply":"0.0","discount":"0.0"}}"#,
      "userAbstraction" => br#""default""#,
      "userDexAbstraction" => b"true",
      "maxBuilderFee" => b"10",
      "referral" => br#"{"cumVlm":"0.0","unclaimedRewards":"0.0","claimedRewards":"0.0","builderRewards":"0.0","referrerState":{"stage":"disabled"},"rewardHistory":[]}"#,
      "delegatorSummary" => br#"{"delegated":"0.0","undelegated":"0.0","totalPendingWithdrawal":"0.0","nPendingWithdrawals":0}"#,
      "borrowLendUserState" => br#"{"tokenToState":[],"health":"healthy"}"#,
      "borrowLendReserveState" => br#"{"borrowYearlyRate":"0.05","supplyYearlyRate":"0.02","balance":"100.0","utilization":"0.5","oraclePx":"1.0","ltv":"0.8","totalSupplied":"200.0","totalBorrowed":"100.0"}"#,
      _ => b"{}",
    };
    ("application/json", resp)
  }
}

#[cfg(all(not(miri), feature = "ureq"))]
mod ureq_coverage {
  use alloy_primitives::{Address, B128, B256};
  use http::{HeaderMap, HeaderName, HeaderValue, Method};
  use hypercurl::{
    exchange::{ExchangeAction, ExchangeRequest, ExchangeResponseData, NoopAction, Signature},
    explorer::ActionTag,
    http::{Client, ClientOptions, Endpoints, Network, Request, UreqTransport},
    info::{
      CandleInterval, L2BookRequest, OrderId, TimeRange, UserFillsByTimeRequest, UserFillsRequest,
      prediction::OutcomeId, spot::TokenIndex,
    },
    proto::http::RawInfoOp,
  };
  use jiff::Timestamp;

  use super::mock_http::MockRouterServer;

  #[test]
  fn sync_client_constructors_methods_and_endpoints() {
    // Offline constructors & accessors
    let c_def = Client::default();
    assert_eq!(c_def.network(), Network::Mainnet);
    assert_eq!(Client::mainnet().network(), Network::Mainnet);
    assert_eq!(Client::testnet().network(), Network::Testnet);
    assert_eq!(Client::mainnet_info().network(), Network::Mainnet);
    assert_eq!(Client::testnet_info().network(), Network::Testnet);
    assert_eq!(Client::mainnet_exchange().network(), Network::Mainnet);
    assert_eq!(Client::testnet_exchange().network(), Network::Testnet);
    assert_eq!(Client::mainnet_explorer().network(), Network::Mainnet);
    assert_eq!(Client::testnet_explorer().network(), Network::Testnet);

    let mut c_custom = Client::with_agent(ureq::Agent::new_with_defaults());
    let _ = c_custom.transport();
    let _ = c_custom.agent();
    assert!(!c_custom.url().is_empty());
    *c_custom.url_mut() = "http://127.0.0.1:1/info";
    c_custom.set_url("http://127.0.0.1:2/info");
    c_custom.set_agent(ureq::Agent::new_with_defaults());
    c_custom.set_endpoints(Endpoints::testnet());
    assert_eq!(c_custom.network(), Network::Testnet);
    let mut hm = HeaderMap::new();
    hm.insert(
      HeaderName::from_static("x-k"),
      HeaderValue::from_static("v"),
    );
    c_custom.set_default_headers(hm);
    assert!(c_custom.default_headers().is_some());
    c_custom.set_default_headers(HeaderMap::new());
    assert!(c_custom.default_headers().is_none());

    let _ = Client::with_transport(UreqTransport::new());
    let _: Client<(), &str> =
      Client::with_agent_and_url(ureq::Agent::new_with_defaults(), "http://127.0.0.1:1/info");

    let server = MockRouterServer::spawn();
    let opts = ClientOptions::private_node(Network::Mainnet, server.base_url());
    let c_agent =
      Client::from_options_with_agent(ureq::Agent::new_with_defaults(), opts.clone()).unwrap();
    assert!(c_agent.endpoints().is_some());

    // Exercise http_method_from_http across all HTTP method branches via send_op
    let base_client = Client::from_options(opts).unwrap();
    for method in [
      Method::GET,
      Method::POST,
      Method::PUT,
      Method::DELETE,
      Method::PATCH,
      Method::HEAD,
      Method::OPTIONS,
      Method::TRACE,
    ] {
      let mut req = Request::post(RawInfoOp::new("{}"));
      *req.method_mut() = method;
      let _ = base_client.send_op(req);
    }

    // All Client<Info> methods
    let addr = Address::repeat_byte(0x11);
    let addr2 = Address::repeat_byte(0x22);
    let t0 = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
    let t1 = Timestamp::from_millisecond(1_700_000_060_000).unwrap();
    let range = TimeRange::between(t0, t1);

    let info = base_client.clone().info();
    info.meta().unwrap();
    info.meta_with_dex("xyz").unwrap();
    info.all_perp_metas().unwrap();
    info.meta_and_asset_ctxs().unwrap();
    info.meta_and_asset_ctxs_with_dex("xyz").unwrap();
    info.perp_dexs().unwrap();
    info.perp_dex_status("xyz").unwrap();
    info.perp_dex_limits("xyz").unwrap();
    info.perp_annotation("BTC").unwrap();
    info.perp_categories().unwrap();
    info.perp_concise_annotations().unwrap();
    info.funding_history("BTC", range).unwrap();
    info.predicted_fundings().unwrap();
    info.user_funding(addr, range).unwrap();
    info.user_non_funding_ledger_updates(addr, range).unwrap();
    info.perps_at_open_interest_cap().unwrap();
    info.perps_at_open_interest_cap_with_dex("xyz").unwrap();
    info.clearinghouse_state(addr).unwrap();
    info.clearinghouse_state_with_dex(addr, "xyz").unwrap();
    info.spot_meta().unwrap();
    info.spot_meta_and_asset_ctxs().unwrap();
    info.perp_deploy_auction_status().unwrap();
    info.spot_pair_deploy_auction_status().unwrap();
    info.spot_deploy_state(addr).unwrap();
    info.spot_clearinghouse_state(addr).unwrap();
    info.settled_outcome(OutcomeId::new(1)).unwrap();
    info.outcome_deployer_limits(&"fox").unwrap();
    info.token_details(B128::ZERO).unwrap();
    info.outcome_templates().unwrap();
    info.outcome_meta().unwrap();
    info.is_vip(addr).unwrap();
    info.all_mids_default().unwrap();
    info.all_mids("xyz").unwrap();
    info.l2_book("BTC").unwrap();
    info
      .l2_book_with_options(L2BookRequest::new("BTC"))
      .unwrap();
    info
      .candle_snapshot("BTC", CandleInterval::OneHour, range)
      .unwrap();
    info.open_orders(addr).unwrap();
    info.open_orders_with_dex(addr, "xyz").unwrap();
    info.frontend_open_orders(addr).unwrap();
    info.frontend_open_orders_with_dex(addr, "xyz").unwrap();
    info.historical_orders(addr).unwrap();
    info.order_status(addr, OrderId::new(1)).unwrap();
    info.user_fills(addr).unwrap();
    info
      .user_fills_with_options(UserFillsRequest::new(addr))
      .unwrap();
    info.user_fills_by_time(addr, range).unwrap();
    info
      .user_fills_by_time_with_options(UserFillsByTimeRequest::new(addr, range))
      .unwrap();
    info.user_twap_slice_fills(addr).unwrap();
    info.active_asset_data(addr, "BTC").unwrap();
    info.user_rate_limit(addr).unwrap();
    info.user_role(addr).unwrap();
    info.user_fees(addr).unwrap();
    info.user_abstraction(addr).unwrap();
    info.user_dex_abstraction(addr).unwrap();
    info.user_star_state(addr).unwrap();
    info.max_builder_fee(addr, addr2).unwrap();
    info.approved_builders(addr).unwrap();
    info.sub_accounts(addr).unwrap();
    info.referral(addr).unwrap();
    info.portfolio(addr).unwrap();
    info.user_vault_equities(addr).unwrap();
    info.vault_details(addr).unwrap();
    info.vault_details_for_user(addr, addr2).unwrap();
    info.delegations(addr).unwrap();
    info.delegator_summary(addr).unwrap();
    info.delegator_history(addr).unwrap();
    info.delegator_rewards(addr).unwrap();
    info.borrow_lend_user_state(addr).unwrap();
    info.borrow_lend_reserve_state(TokenIndex::new(0)).unwrap();
    info.all_borrow_lend_reserve_states().unwrap();

    // All Client<Explorer> methods
    let explorer = base_client.clone().explorer();
    let hash = B256::repeat_byte(0xaa);
    assert!(
      explorer
        .block_details(100u64)
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );
    assert!(
      explorer
        .block_details_as::<ActionTag>(100u64)
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );
    assert!(
      explorer
        .tx_details(hash)
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );
    assert!(
      explorer
        .tx_details_as::<ActionTag>(hash)
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );
    assert!(
      explorer
        .user_details(addr)
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );
    assert!(
      explorer
        .user_details_as::<ActionTag>(addr)
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );

    // Client<Exchange> unsigned/pre-signed methods
    let exchange = base_client.exchange();
    let sig = Signature::from_bytes(&[0u8; 65]);
    exchange
      .send_signed::<NoopAction, ExchangeResponseData>(ExchangeRequest::new(
        NoopAction, 1, sig, None, None,
      ))
      .unwrap();
    exchange
      .send_signed_action(ExchangeRequest::new(
        ExchangeAction::Noop(NoopAction),
        2,
        sig,
        None,
        None,
      ))
      .unwrap();

    #[cfg(feature = "signing")]
    {
      use hypercurl::{
        Decimal,
        exchange::{
          ApproveAgentAction, ApproveBuilderFeeAction, CancelByCloidWire, CancelWire,
          HyperliquidChain, ModifyAction, ModifyWire, OrderAction, OrderType, OrderWire,
          SendAssetAction, SignatureChainId, SpotSendAction, Tif, TokenDelegateAction, TwapWire,
          UpdateIsolatedMarginAction, UpdateLeverageAction, UsdClassTransferAction, UsdSendAction,
          UserSetAbstractionAction, Withdraw3Action,
        },
        signing::LocalSigner,
      };
      let signer = LocalSigner::from_bytes(&[0x22u8; 32]).unwrap();
      let nonce = 1_700_000_000_000u64;
      let wire = OrderWire::new(
        0,
        true,
        Decimal::ONE,
        Decimal::ONE,
        false,
        OrderType::limit(Tif::Gtc),
      );
      let chain = HyperliquidChain::Mainnet;
      let cid = SignatureChainId::ARBITRUM_SEPOLIA;

      exchange
        .execute_action_as::<_, ExchangeAction, ExchangeResponseData>(
          &signer,
          ExchangeAction::Noop(NoopAction),
          nonce,
          None,
          None,
        )
        .unwrap();
      exchange
        .place_orders(&signer, OrderAction::new(vec![wire]), nonce, None, None)
        .unwrap();
      exchange
        .cancel_orders(&signer, vec![CancelWire::new(0, 1)], nonce, None, None)
        .unwrap();
      exchange
        .cancel_by_cloid(
          &signer,
          vec![CancelByCloidWire::new(0, B128::ZERO)],
          nonce,
          None,
          None,
        )
        .unwrap();
      exchange
        .modify_order(&signer, ModifyAction::new(1u64, wire), nonce, None, None)
        .unwrap();
      exchange
        .batch_modify(
          &signer,
          vec![ModifyWire::new(1u64, wire)],
          nonce,
          None,
          None,
        )
        .unwrap();
      exchange
        .schedule_cancel(&signer, Some(nonce + 5_000), nonce, None, None)
        .unwrap();
      exchange
        .schedule_cancel(&signer, None, nonce, None, None)
        .unwrap();
      exchange
        .twap_order(
          &signer,
          TwapWire::new(0, true, Decimal::ONE, false, 10, false),
          nonce,
          None,
          None,
        )
        .unwrap();
      exchange
        .twap_cancel(&signer, 0, 1, nonce, None, None)
        .unwrap();
      exchange
        .update_leverage(
          &signer,
          UpdateLeverageAction::new(0, true, 10),
          nonce,
          None,
          None,
        )
        .unwrap();
      exchange
        .update_isolated_margin(
          &signer,
          UpdateIsolatedMarginAction::new(0, true, 1_000_000),
          nonce,
          None,
          None,
        )
        .unwrap();
      exchange.noop(&signer, nonce, None, None).unwrap();
      exchange
        .usd_send(
          &signer,
          UsdSendAction::new(chain, cid, addr, Decimal::ONE, nonce),
        )
        .unwrap();
      exchange
        .spot_send(
          &signer,
          SpotSendAction::new(chain, cid, addr, "USDC:0x0", Decimal::ONE, nonce),
        )
        .unwrap();
      exchange
        .withdraw(
          &signer,
          Withdraw3Action::new(chain, cid, addr, Decimal::ONE, nonce),
        )
        .unwrap();
      exchange
        .usd_class_transfer(
          &signer,
          UsdClassTransferAction::new(chain, cid, "1.0", true, nonce),
        )
        .unwrap();
      exchange
        .send_asset(
          &signer,
          SendAssetAction::new(
            chain,
            cid,
            addr,
            "",
            "spot",
            "USDC",
            Decimal::ONE,
            "",
            nonce,
          ),
        )
        .unwrap();
      exchange
        .approve_agent(
          &signer,
          ApproveAgentAction::new(chain, cid, addr, None, nonce),
        )
        .unwrap();
      exchange
        .approve_builder_fee(
          &signer,
          ApproveBuilderFeeAction::new(chain, cid, addr, "0.01%", nonce),
        )
        .unwrap();
      exchange
        .vault_transfer(&signer, addr, true, 1_000_000, nonce)
        .unwrap();
      exchange
        .token_delegate(
          &signer,
          TokenDelegateAction::new(chain, cid, addr, 1_000, false, nonce),
        )
        .unwrap();
      exchange
        .user_set_abstraction(
          &signer,
          UserSetAbstractionAction::new(chain, cid, addr, "default", nonce),
        )
        .unwrap();
      exchange.agent_set_abstraction(&signer, "u", nonce).unwrap();
      exchange.set_referrer(&signer, "CODE", nonce).unwrap();
    }
  }
}

#[cfg(all(not(miri), feature = "reqwest"))]
mod reqwest_coverage {
  use alloy_primitives::{Address, B128, B256};
  use http::{HeaderMap, HeaderName, HeaderValue, Uri};
  use hypercurl::{
    exchange::{ExchangeAction, ExchangeRequest, ExchangeResponseData, NoopAction, Signature},
    explorer::{ActionTag, ExplorerRequest},
    http::{
      AsyncClient, ClientOptions, ClientOptionsError, EncodedBody, Endpoints, Network, Request,
      ReqwestTransport,
    },
    info::{
      AllMids, CandleInterval, InfoRequest, L2BookRequest, OrderId, TimeRange,
      UserFillsByTimeRequest, UserFillsRequest, prediction::OutcomeId, spot::TokenIndex,
    },
  };
  use jiff::Timestamp;

  use super::mock_http::MockRouterServer;

  #[tokio::test]
  async fn async_client_constructors_bodies_and_all_endpoints() {
    // ClientOptionsError::from(reqwest::Error)
    let reqwest_err = reqwest::Client::builder()
      .user_agent("\n")
      .build()
      .unwrap_err();
    assert!(ClientOptionsError::from(reqwest_err).is_transport());

    // Offline constructors & accessors
    let c_def = AsyncClient::default();
    assert_eq!(c_def.network(), Network::Mainnet);
    assert_eq!(AsyncClient::mainnet().network(), Network::Mainnet);
    assert_eq!(AsyncClient::testnet().network(), Network::Testnet);
    assert_eq!(AsyncClient::mainnet_info().network(), Network::Mainnet);
    assert_eq!(AsyncClient::testnet_info().network(), Network::Testnet);
    assert_eq!(AsyncClient::mainnet_exchange().network(), Network::Mainnet);
    assert_eq!(AsyncClient::testnet_exchange().network(), Network::Testnet);
    assert_eq!(AsyncClient::mainnet_explorer().network(), Network::Mainnet);
    assert_eq!(AsyncClient::testnet_explorer().network(), Network::Testnet);

    let mut c_custom = AsyncClient::with_client(reqwest::Client::new());
    let _ = c_custom.transport();
    let _ = c_custom.client();
    assert!(!c_custom.url().is_empty());
    *c_custom.url_mut() = "http://127.0.0.1:1/info";
    c_custom.set_url("http://127.0.0.1:2/info");
    c_custom.set_client(reqwest::Client::new());
    c_custom.set_endpoints(Endpoints::testnet());
    assert_eq!(c_custom.network(), Network::Testnet);
    let mut hm = HeaderMap::new();
    hm.insert(
      HeaderName::from_static("x-k"),
      HeaderValue::from_static("v"),
    );
    c_custom.set_default_headers(hm);
    assert!(c_custom.default_headers().is_some());
    c_custom.set_default_headers(HeaderMap::new());
    assert!(c_custom.default_headers().is_none());

    let _ = AsyncClient::with_transport(ReqwestTransport::new());
    let _: AsyncClient<(), &str> =
      AsyncClient::with_client_and_url(reqwest::Client::new(), "http://127.0.0.1:1/info");

    let server = MockRouterServer::spawn();
    let opts = ClientOptions::private_node(Network::Mainnet, server.base_url()).with_header(
      HeaderName::from_static("x-def"),
      HeaderValue::from_static("1"),
    );
    let c_with_client =
      AsyncClient::from_options_with_client(reqwest::Client::new(), opts.clone()).unwrap();
    assert!(c_with_client.endpoints().is_some());

    let resolved = opts.resolve().unwrap();
    let base_client = AsyncClient::from_resolved_options(resolved).unwrap();

    // Exercise all IntoReqwestBody impls via send & send_json
    let info_uri: Uri = format!("{}/info", server.base_url()).parse().unwrap();
    let _: hypercurl::http::Response<AllMids> = base_client
      .send(Request::post(InfoRequest::AllMids(None)).with_uri(info_uri))
      .await
      .unwrap();
    let _: hypercurl::http::Response<Option<AllMids>> = base_client
      .send(Request::post(InfoRequest::AllMids(Some("xyz"))))
      .await
      .unwrap();
    let _: hypercurl::http::Response<serde_json::Value> = base_client
      .send_json(Request::post(ExplorerRequest::user_details(Address::ZERO)))
      .await
      .unwrap();
    let sig = Signature::from_bytes(&[0u8; 65]);
    let _: hypercurl::http::Response<serde_json::Value> = base_client
      .send_json(
        Request::post(ExchangeRequest::new(NoopAction, 1, sig, None, None))
          .with_uri(format!("{}/exchange", server.base_url()).parse().unwrap()),
      )
      .await
      .unwrap();
    let _: hypercurl::http::Response<serde_json::Value> = base_client
      .send_json(Request::json(serde_json::json!({"type": "allMids"})))
      .await
      .unwrap();
    let _: hypercurl::http::Response<serde_json::Value> = base_client
      .send_json(Request::raw(r#"{"type":"allMids"}"#))
      .await
      .unwrap();
    let _: hypercurl::http::Response<serde_json::Value> = base_client
      .send_json(Request::post(EncodedBody::from_static_str(
        r#"{"type":"allMids"}"#,
      )))
      .await
      .unwrap();
    let _: hypercurl::http::Response<serde_json::Value> = base_client
      .send_json(Request::post(EncodedBody::from_vec(
        br#"{"type":"allMids"}"#.to_vec(),
      )))
      .await
      .unwrap();
    let _: hypercurl::http::Response<serde_json::Value> =
      base_client.send_json(Request::post(())).await.unwrap();

    // All AsyncClient<Info> methods
    let addr = Address::repeat_byte(0x11);
    let addr2 = Address::repeat_byte(0x22);
    let t0 = Timestamp::from_millisecond(1_700_000_000_000).unwrap();
    let t1 = Timestamp::from_millisecond(1_700_000_060_000).unwrap();
    let range = TimeRange::between(t0, t1);

    let info = base_client.clone().info();
    info.meta().await.unwrap();
    info.meta_with_dex("xyz").await.unwrap();
    info.all_perp_metas().await.unwrap();
    info.meta_and_asset_ctxs().await.unwrap();
    info.meta_and_asset_ctxs_with_dex("xyz").await.unwrap();
    info.perp_dexs().await.unwrap();
    info.perp_dex_status("xyz").await.unwrap();
    info.perp_dex_limits("xyz").await.unwrap();
    info.perp_annotation("BTC").await.unwrap();
    info.perp_categories().await.unwrap();
    info.perp_concise_annotations().await.unwrap();
    info.funding_history("BTC", range).await.unwrap();
    info.predicted_fundings().await.unwrap();
    info.user_funding(addr, range).await.unwrap();
    info
      .user_non_funding_ledger_updates(addr, range)
      .await
      .unwrap();
    info.perps_at_open_interest_cap().await.unwrap();
    info
      .perps_at_open_interest_cap_with_dex("xyz")
      .await
      .unwrap();
    info.clearinghouse_state(addr).await.unwrap();
    info
      .clearinghouse_state_with_dex(addr, "xyz")
      .await
      .unwrap();
    info.spot_meta().await.unwrap();
    info.spot_meta_and_asset_ctxs().await.unwrap();
    info.perp_deploy_auction_status().await.unwrap();
    info.spot_pair_deploy_auction_status().await.unwrap();
    info.spot_deploy_state(addr).await.unwrap();
    info.spot_clearinghouse_state(addr).await.unwrap();
    info.settled_outcome(OutcomeId::new(1)).await.unwrap();
    info.outcome_deployer_limits(&"fox").await.unwrap();
    info.token_details(B128::ZERO).await.unwrap();
    info.outcome_templates().await.unwrap();
    info.outcome_meta().await.unwrap();
    info.is_vip(addr).await.unwrap();
    info.all_mids("xyz").await.unwrap();
    info.l2_book("BTC").await.unwrap();
    info
      .l2_book_with_options(L2BookRequest::new("BTC"))
      .await
      .unwrap();
    info
      .candle_snapshot("BTC", CandleInterval::OneHour, range)
      .await
      .unwrap();
    info.open_orders(addr).await.unwrap();
    info.open_orders_with_dex(addr, "xyz").await.unwrap();
    info.frontend_open_orders(addr).await.unwrap();
    info
      .frontend_open_orders_with_dex(addr, "xyz")
      .await
      .unwrap();
    info.historical_orders(addr).await.unwrap();
    info.order_status(addr, OrderId::new(1)).await.unwrap();
    info.user_fills(addr).await.unwrap();
    info
      .user_fills_with_options(UserFillsRequest::new(addr))
      .await
      .unwrap();
    info.user_fills_by_time(addr, range).await.unwrap();
    info
      .user_fills_by_time_with_options(UserFillsByTimeRequest::new(addr, range))
      .await
      .unwrap();
    info.user_twap_slice_fills(addr).await.unwrap();
    info.active_asset_data(addr, "BTC").await.unwrap();
    info.user_rate_limit(addr).await.unwrap();
    info.user_role(addr).await.unwrap();
    info.user_fees(addr).await.unwrap();
    info.user_abstraction(addr).await.unwrap();
    info.user_dex_abstraction(addr).await.unwrap();
    info.user_star_state(addr).await.unwrap();
    info.max_builder_fee(addr, addr2).await.unwrap();
    info.approved_builders(addr).await.unwrap();
    info.sub_accounts(addr).await.unwrap();
    info.referral(addr).await.unwrap();
    info.portfolio(addr).await.unwrap();
    info.user_vault_equities(addr).await.unwrap();
    info.vault_details(addr).await.unwrap();
    info.vault_details_for_user(addr, addr2).await.unwrap();
    info.delegations(addr).await.unwrap();
    info.delegator_summary(addr).await.unwrap();
    info.delegator_history(addr).await.unwrap();
    info.delegator_rewards(addr).await.unwrap();
    info.borrow_lend_user_state(addr).await.unwrap();
    info
      .borrow_lend_reserve_state(TokenIndex::new(0))
      .await
      .unwrap();
    info.all_borrow_lend_reserve_states().await.unwrap();

    // All AsyncClient<Explorer> methods
    let explorer = base_client.clone().explorer();
    let hash = B256::repeat_byte(0xaa);
    assert!(
      explorer
        .block_details(100u64)
        .await
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );
    assert!(
      explorer
        .block_details_as::<ActionTag>(100u64)
        .await
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );
    assert!(
      explorer
        .tx_details(hash)
        .await
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );
    assert!(
      explorer
        .tx_details_as::<ActionTag>(hash)
        .await
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );
    assert!(
      explorer
        .user_details(addr)
        .await
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );
    assert!(
      explorer
        .user_details_as::<ActionTag>(addr)
        .await
        .unwrap()
        .into_data()
        .into_inner()
        .is_some()
    );

    // AsyncClient<Exchange> methods
    let exchange = base_client.exchange();
    exchange
      .send_signed::<NoopAction, ExchangeResponseData>(ExchangeRequest::new(
        NoopAction, 1, sig, None, None,
      ))
      .await
      .unwrap();
    exchange
      .send_signed_action(ExchangeRequest::new(
        ExchangeAction::Noop(NoopAction),
        2,
        sig,
        None,
        None,
      ))
      .await
      .unwrap();

    #[cfg(feature = "signing")]
    {
      use hypercurl::{
        Decimal,
        exchange::{
          ApproveAgentAction, ApproveBuilderFeeAction, CancelByCloidWire, CancelWire,
          HyperliquidChain, ModifyAction, ModifyWire, OrderAction, OrderType, OrderWire,
          SendAssetAction, SignatureChainId, SpotSendAction, Tif, TokenDelegateAction, TwapWire,
          UpdateIsolatedMarginAction, UpdateLeverageAction, UsdClassTransferAction, UsdSendAction,
          UserSetAbstractionAction, Withdraw3Action,
        },
        signing::LocalSigner,
      };
      let signer = LocalSigner::from_bytes(&[0x22u8; 32]).unwrap();
      let nonce = 1_700_000_000_000u64;
      let wire = OrderWire::new(
        0,
        true,
        Decimal::ONE,
        Decimal::ONE,
        false,
        OrderType::limit(Tif::Gtc),
      );
      let chain = HyperliquidChain::Mainnet;
      let cid = SignatureChainId::ARBITRUM_SEPOLIA;

      exchange
        .execute_action_as::<_, ExchangeAction, ExchangeResponseData>(
          &signer,
          ExchangeAction::Noop(NoopAction),
          nonce,
          None,
          None,
        )
        .await
        .unwrap();
      exchange
        .place_orders(&signer, OrderAction::new(vec![wire]), nonce, None, None)
        .await
        .unwrap();
      exchange
        .cancel_orders(&signer, vec![CancelWire::new(0, 1)], nonce, None, None)
        .await
        .unwrap();
      exchange
        .cancel_by_cloid(
          &signer,
          vec![CancelByCloidWire::new(0, B128::ZERO)],
          nonce,
          None,
          None,
        )
        .await
        .unwrap();
      exchange
        .modify_order(&signer, ModifyAction::new(1u64, wire), nonce, None, None)
        .await
        .unwrap();
      exchange
        .batch_modify(
          &signer,
          vec![ModifyWire::new(1u64, wire)],
          nonce,
          None,
          None,
        )
        .await
        .unwrap();
      exchange
        .schedule_cancel(&signer, Some(nonce + 5_000), nonce, None, None)
        .await
        .unwrap();
      exchange
        .schedule_cancel(&signer, None, nonce, None, None)
        .await
        .unwrap();
      exchange
        .twap_order(
          &signer,
          TwapWire::new(0, true, Decimal::ONE, false, 10, false),
          nonce,
          None,
          None,
        )
        .await
        .unwrap();
      exchange
        .twap_cancel(&signer, 0, 1, nonce, None, None)
        .await
        .unwrap();
      exchange
        .update_leverage(
          &signer,
          UpdateLeverageAction::new(0, true, 10),
          nonce,
          None,
          None,
        )
        .await
        .unwrap();
      exchange
        .update_isolated_margin(
          &signer,
          UpdateIsolatedMarginAction::new(0, true, 1_000_000),
          nonce,
          None,
          None,
        )
        .await
        .unwrap();
      exchange.noop(&signer, nonce, None, None).await.unwrap();
      exchange
        .usd_send(
          &signer,
          UsdSendAction::new(chain, cid, addr, Decimal::ONE, nonce),
        )
        .await
        .unwrap();
      exchange
        .spot_send(
          &signer,
          SpotSendAction::new(chain, cid, addr, "USDC:0x0", Decimal::ONE, nonce),
        )
        .await
        .unwrap();
      exchange
        .withdraw(
          &signer,
          Withdraw3Action::new(chain, cid, addr, Decimal::ONE, nonce),
        )
        .await
        .unwrap();
      exchange
        .usd_class_transfer(
          &signer,
          UsdClassTransferAction::new(chain, cid, "1.0", true, nonce),
        )
        .await
        .unwrap();
      exchange
        .send_asset(
          &signer,
          SendAssetAction::new(
            chain,
            cid,
            addr,
            "",
            "spot",
            "USDC",
            Decimal::ONE,
            "",
            nonce,
          ),
        )
        .await
        .unwrap();
      exchange
        .approve_agent(
          &signer,
          ApproveAgentAction::new(chain, cid, addr, None, nonce),
        )
        .await
        .unwrap();
      exchange
        .approve_builder_fee(
          &signer,
          ApproveBuilderFeeAction::new(chain, cid, addr, "0.01%", nonce),
        )
        .await
        .unwrap();
      exchange
        .vault_transfer(&signer, addr, true, 1_000_000, nonce)
        .await
        .unwrap();
      exchange
        .token_delegate(
          &signer,
          TokenDelegateAction::new(chain, cid, addr, 1_000, false, nonce),
        )
        .await
        .unwrap();
      exchange
        .user_set_abstraction(
          &signer,
          UserSetAbstractionAction::new(chain, cid, addr, "default", nonce),
        )
        .await
        .unwrap();
      exchange
        .agent_set_abstraction(&signer, "u", nonce)
        .await
        .unwrap();
      exchange.set_referrer(&signer, "CODE", nonce).await.unwrap();
    }
  }
}

#[cfg(all(not(miri), feature = "cli"))]
mod cli_coverage {
  use core::time::Duration;
  use std::{
    fs,
    sync::atomic::{AtomicU64, Ordering},
  };

  use clap::Parser;
  use hypercurl::{
    cli::{
      Cli, CliEnvOptions, CliError, CliFileOptions, CliOptions, ENV_BASE_URL, ENV_BEARER_TOKEN,
      ENV_CONFIG, ENV_CONNECT_TIMEOUT, ENV_EXCHANGE_URL, ENV_EXPIRES_IN, ENV_EXPLORER_URL,
      ENV_INFO_URL, ENV_NETWORK, ENV_OUTPUT, ENV_PRIVATE_KEY, ENV_TIMEOUT, ENV_USER_AGENT,
      ENV_VAULT_ADDRESS, ENV_WS_URL, FriendlyDuration, NetworkArg, OutputFormat, SigningOptions,
      args::{GroupingArg, OrderLookupArg, TifArg, TpslArg},
      execute, execute_with_layers, run_from,
    },
    exchange::{OrderGrouping, Tif, Tpsl},
    http::Network,
  };

  use super::mock_http::MockRouterServer;

  const TEST_KEY: &str = "0x1111111111111111111111111111111111111111111111111111111111111111";
  const TEST_ADDR: &str = "0x1111111111111111111111111111111111111111";
  const TEST_HASH: &str = "0xd922352fa7994f92f5e60411e1a3000000779f001a040bc0e0698f45b5e8955c";
  const TEST_CLOID: &str = "0x00000000000000000000000000000001";

  fn temp_path(tag: &str) -> std::path::PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
      "hypercurl-cov-{tag}-{}-{id}.tmp",
      std::process::id()
    ))
  }

  fn run_cli(args: &[&str]) -> Result<String, CliError> {
    let cli = Cli::try_parse_from(args).unwrap();
    let mut out = Vec::new();
    execute_with_layers(&cli, None, None, 1_700_000_000_000, &mut out)?;
    Ok(String::from_utf8(out).unwrap())
  }

  #[test]
  fn cli_options_args_and_error_paths() {
    // FriendlyDuration & OutputFormat
    let fd = FriendlyDuration::from(Duration::from_secs(3));
    assert_eq!(Duration::from(fd), Duration::from_secs(3));
    assert!("".parse::<FriendlyDuration>().is_err());
    assert!("not-a-duration".parse::<FriendlyDuration>().is_err());
    assert_eq!(
      "pretty".parse::<OutputFormat>().unwrap(),
      OutputFormat::Pretty
    );
    assert_eq!(
      "COMPACT".parse::<OutputFormat>().unwrap(),
      OutputFormat::Compact
    );
    assert!("yaml".parse::<OutputFormat>().is_err());

    // Arg enum conversions
    assert_eq!(Network::from(NetworkArg::Mainnet), Network::Mainnet);
    assert_eq!(Network::from(NetworkArg::Testnet), Network::Testnet);
    assert_eq!(Tif::from(TifArg::Gtc), Tif::Gtc);
    assert_eq!(Tif::from(TifArg::Ioc), Tif::Ioc);
    assert_eq!(Tif::from(TifArg::Alo), Tif::Alo);
    assert_eq!(Tif::from(TifArg::FrontendMarket), Tif::FrontendMarket);
    assert_eq!(Tpsl::from(TpslArg::Tp), Tpsl::Tp);
    assert_eq!(Tpsl::from(TpslArg::Sl), Tpsl::Sl);
    assert_eq!(OrderGrouping::from(GroupingArg::Na), OrderGrouping::Na);
    assert_eq!(
      OrderGrouping::from(GroupingArg::NormalTpsl),
      OrderGrouping::NormalTpsl
    );
    assert_eq!(
      OrderGrouping::from(GroupingArg::PositionTpsl),
      OrderGrouping::PositionTpsl
    );
    assert!("0xnothex".parse::<OrderLookupArg>().is_err());
    assert!("notanum".parse::<OrderLookupArg>().is_err());

    // CliEnvOptions error paths & Debug redaction
    assert_eq!(CliEnvOptions::new(), CliEnvOptions::default());
    let full_env = CliEnvOptions::from_lookup(|k| match k {
      ENV_CONFIG => Some("/tmp/cfg.json".to_owned()),
      ENV_NETWORK => Some("testnet".to_owned()),
      ENV_BASE_URL => Some("http://127.0.0.1:3001".to_owned()),
      ENV_INFO_URL => Some("http://127.0.0.1:3001/info".to_owned()),
      ENV_EXCHANGE_URL => Some("http://127.0.0.1:3001/exchange".to_owned()),
      ENV_EXPLORER_URL => Some("http://127.0.0.1:3001/explorer".to_owned()),
      ENV_WS_URL => Some("ws://127.0.0.1:3001/ws".to_owned()),
      ENV_BEARER_TOKEN => Some("secret-token".to_owned()),
      ENV_TIMEOUT => Some("5s".to_owned()),
      ENV_CONNECT_TIMEOUT => Some("1s".to_owned()),
      ENV_USER_AGENT => Some("ua".to_owned()),
      ENV_OUTPUT => Some("compact".to_owned()),
      ENV_PRIVATE_KEY => Some(TEST_KEY.to_owned()),
      ENV_VAULT_ADDRESS => Some(TEST_ADDR.to_owned()),
      ENV_EXPIRES_IN => Some("30s".to_owned()),
      _ => None,
    })
    .unwrap();
    let env_dbg = format!("{full_env:?}");
    assert!(!env_dbg.contains("secret-token"));
    assert!(!env_dbg.contains(TEST_KEY));

    for (bad_key, bad_val) in [
      (ENV_NETWORK, "devnet"),
      (ENV_TIMEOUT, "bogus"),
      (ENV_CONNECT_TIMEOUT, "bogus"),
      (ENV_OUTPUT, "xml"),
      (ENV_VAULT_ADDRESS, "0xbad"),
      (ENV_EXPIRES_IN, "bogus"),
    ] {
      assert!(CliEnvOptions::from_lookup(|k| (k == bad_key).then(|| bad_val.to_owned())).is_err());
    }

    // CliOptions & SigningOptions merging, case-insensitive headers, Debug redaction, errors
    assert_eq!(CliFileOptions::new(), CliFileOptions::default());
    let s_both = SigningOptions::new()
      .with_private_key(TEST_KEY)
      .with_expires_after(100)
      .with_expires_in(Duration::from_secs(5));
    assert!(s_both.has_private_key());
    assert!(!format!("{s_both:?}").contains(TEST_KEY));
    let merged_s = SigningOptions::new()
      .with_expires_in(Duration::from_secs(10))
      .merge(SigningOptions::new().with_expires_after(500));
    assert_eq!(merged_s.expires_after(), Some(500));
    assert_eq!(merged_s.expires_in(), None);
    let merged_s2 = SigningOptions::new()
      .with_expires_after(500)
      .merge(SigningOptions::new().with_expires_in(Duration::from_secs(10)));
    assert_eq!(merged_s2.expires_after(), None);
    assert_eq!(merged_s2.expires_in(), Some(Duration::from_secs(10)));

    let c1 = CliOptions::new()
      .with_bearer_token("secret-bearer")
      .with_header("X-Custom", "1")
      .with_header("x-custom", "2")
      .with_info_url("http://127.0.0.1:3001/info")
      .with_exchange_url("http://127.0.0.1:3001/exchange")
      .with_explorer_url("http://127.0.0.1:3001/explorer")
      .with_ws_url("ws://127.0.0.1:3001/ws")
      .with_timeout(Duration::from_secs(5))
      .with_connect_timeout(Duration::from_secs(2))
      .with_user_agent("ua")
      .with_signing(s_both);
    assert!(!format!("{c1:?}").contains("secret-bearer"));
    assert!(matches!(c1.resolve(), Err(CliError::ConflictingExpiration)));

    let c_zero =
      CliOptions::new().with_signing(SigningOptions::new().with_expires_in(Duration::ZERO));
    assert!(matches!(c_zero.resolve(), Err(CliError::ZeroExpiresIn)));

    let c_merge = CliOptions::new()
      .with_header("X-Dup", "old")
      .merge(CliOptions::new().with_header("x-dup", "new"));
    let resolved_no_key = c_merge.resolve().unwrap();
    assert!(matches!(
      resolved_no_key.resolve_signer(),
      Err(CliError::MissingPrivateKey)
    ));

    let res_after = CliOptions::new()
      .with_signing(
        SigningOptions::new()
          .with_private_key(TEST_KEY)
          .with_expires_after(1234),
      )
      .resolve()
      .unwrap();
    assert_eq!(
      res_after.resolve_signing(1000).unwrap().expires_after(),
      Some(1234)
    );

    // Cli GlobalArgs & SigningArgs Debug redaction + URL flags
    let parsed_cli = Cli::try_parse_from([
      "hypercurl",
      "--info-url",
      "http://127.0.0.1:3001/info",
      "--exchange-url",
      "http://127.0.0.1:3001/exchange",
      "--explorer-url",
      "http://127.0.0.1:3001/explorer",
      "--ws-url",
      "ws://127.0.0.1:3001/ws",
      "--bearer-token",
      "tok123",
      "-H",
      "X-Test: val",
      "--timeout",
      "5s",
      "--connect-timeout",
      "1s",
      "--user-agent",
      "ua",
      "--compact",
      "exchange",
      "--private-key",
      TEST_KEY,
      "--expires-after",
      "1700000010000",
      "noop",
    ])
    .unwrap();
    let cli_dbg = format!("{parsed_cli:?}");
    assert!(!cli_dbg.contains("tok123"));
    assert!(!cli_dbg.contains(TEST_KEY));
    assert!(parsed_cli.to_cli_options().is_ok());

    // run_from parse error
    let mut err_out = Vec::new();
    assert!(run_from(["hypercurl", "--nonexistent-flag"], &mut err_out).is_err());

    // execute with --config temp file & missing file
    let cfg_path = temp_path("cfg");
    fs::write(&cfg_path, r#"{"network":"testnet","output":"compact"}"#).unwrap();
    let cfg_str = cfg_path.to_string_lossy().into_owned();
    let mut out = Vec::new();
    run_from(["hypercurl", "--config", &cfg_str, "endpoints"], &mut out).unwrap();
    assert!(String::from_utf8(out).unwrap().contains("testnet"));
    let loaded = CliFileOptions::from_json_file(&cfg_path).unwrap();
    assert_eq!(loaded.network(), Some(Network::Testnet));
    let _ = fs::remove_file(&cfg_path);

    let missing = temp_path("missing");
    assert!(CliFileOptions::from_json_file(&missing).is_err());
    let cli_ep = Cli::try_parse_from(["hypercurl", "endpoints"]).unwrap();
    let mut out2 = Vec::new();
    execute(&cli_ep, &mut out2).unwrap();
    assert!(String::from_utf8(out2).unwrap().contains("infoUrl"));
  }

  #[test]
  fn cli_exec_all_info_explorer_and_exchange_subcommands() {
    let server = MockRouterServer::spawn();
    let base = server.base_url();

    // All Info subcommands
    for args in [
      vec!["hypercurl", "--base-url", base, "info", "meta"],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "meta",
        "--dex",
        "xyz",
      ],
      vec!["hypercurl", "--base-url", base, "info", "all-perp-metas"],
      vec!["hypercurl", "--base-url", base, "info", "all-mids"],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "all-mids",
        "--dex",
        "xyz",
      ],
      vec!["hypercurl", "--base-url", base, "info", "spot-meta"],
      vec!["hypercurl", "--base-url", base, "info", "perp-dexs"],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "l2-book",
        "BTC",
        "--n-sig-figs",
        "5",
        "--mantissa",
        "2",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "open-orders",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "open-orders",
        TEST_ADDR,
        "--dex",
        "xyz",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "frontend-open-orders",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "frontend-open-orders",
        TEST_ADDR,
        "--dex",
        "xyz",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "order-status",
        TEST_ADDR,
        "42",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "order-status",
        TEST_ADDR,
        TEST_CLOID,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "clearinghouse-state",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "clearinghouse-state",
        TEST_ADDR,
        "--dex",
        "xyz",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "spot-clearinghouse-state",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "user-fills",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "user-fills",
        TEST_ADDR,
        "--aggregate-by-time",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "user-role",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "user-fees",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "user-rate-limit",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "sub-accounts",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "portfolio",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "info",
        "raw",
        r#"{"type":"allMids"}"#,
      ],
    ] {
      let out = run_cli(&args).unwrap();
      assert!(out.ends_with('\n'));
    }

    // Raw info from @file returning non-JSON text
    let raw_file = temp_path("raw_info");
    fs::write(&raw_file, "RAW_NON_JSON").unwrap();
    let at_arg = format!("@{}", raw_file.display());
    let raw_out = run_cli(&["hypercurl", "--base-url", base, "info", "raw", &at_arg]).unwrap();
    assert_eq!(raw_out, "plain-text-response\n");
    let _ = fs::remove_file(&raw_file);

    // All Explorer subcommands (with and without --action-tag)
    for args in [
      vec!["hypercurl", "--base-url", base, "explorer", "block", "100"],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "explorer",
        "block",
        "100",
        "--action-tag",
      ],
      vec!["hypercurl", "--base-url", base, "explorer", "tx", TEST_HASH],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "explorer",
        "tx",
        TEST_HASH,
        "--action-tag",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "explorer",
        "user",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "explorer",
        "user",
        TEST_ADDR,
        "--action-tag",
      ],
    ] {
      let out = run_cli(&args).unwrap();
      assert!(out.ends_with('\n'));
    }

    // All Exchange subcommands (live loopback + dry-run)
    for args in [
      vec![
        "hypercurl",
        "exchange",
        "--private-key",
        TEST_KEY,
        "address",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "--dry-run",
        "order",
        "--asset",
        "0",
        "--side",
        "buy",
        "--price",
        "100.0",
        "--size",
        "1.0",
        "--tif",
        "gtc",
        "--cloid",
        TEST_CLOID,
        "--grouping",
        "normal-tpsl",
        "--builder",
        TEST_ADDR,
        "--builder-fee",
        "10",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "order",
        "--asset",
        "0",
        "--side",
        "sell",
        "--price",
        "99.0",
        "--size",
        "1.0",
        "--trigger-px",
        "98.0",
        "--tpsl",
        "sl",
        "--is-market",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "cancel",
        "--asset",
        "0",
        "--oid",
        "1",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "cancel-by-cloid",
        "--asset",
        "0",
        "--cloid",
        TEST_CLOID,
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "schedule-cancel",
        "--time",
        "1700000010000",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "schedule-cancel",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "update-leverage",
        "--asset",
        "0",
        "--leverage",
        "10",
        "--isolated",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "update-isolated-margin",
        "--asset",
        "0",
        "--side",
        "sell",
        "--ntli",
        "-500000",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "noop",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "usd-send",
        "--destination",
        TEST_ADDR,
        "--amount",
        "10.0",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "spot-send",
        "--destination",
        TEST_ADDR,
        "--token",
        "USDC:0x0",
        "--amount",
        "5.0",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "withdraw",
        "--destination",
        TEST_ADDR,
        "--amount",
        "5.0",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "usd-class-transfer",
        "--amount",
        "5.0",
        "--to-perp",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "approve-agent",
        "--agent-address",
        TEST_ADDR,
        "--agent-name",
        "bot",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "approve-builder-fee",
        "--builder",
        TEST_ADDR,
        "--max-fee-rate",
        "0.01%",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "vault-transfer",
        "--vault",
        TEST_ADDR,
        "--withdraw",
        "--usd",
        "1000000",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "set-referrer",
        "--code",
        "CODE",
      ],
      vec![
        "hypercurl",
        "--base-url",
        base,
        "exchange",
        "--private-key",
        TEST_KEY,
        "raw",
        r#"{"type":"noop"}"#,
      ],
    ] {
      let out = run_cli(&args).unwrap();
      assert!(out.ends_with('\n'));
    }

    // Order validation error paths
    for bad in [
      vec![
        "hypercurl",
        "exchange",
        "--private-key",
        TEST_KEY,
        "--dry-run",
        "order",
        "--asset",
        "0",
        "--side",
        "buy",
        "--price",
        "100",
        "--size",
        "1",
        "--trigger-px",
        "99",
      ],
      vec![
        "hypercurl",
        "exchange",
        "--private-key",
        TEST_KEY,
        "--dry-run",
        "order",
        "--asset",
        "0",
        "--side",
        "buy",
        "--price",
        "100",
        "--size",
        "1",
        "--tpsl",
        "tp",
      ],
      vec![
        "hypercurl",
        "exchange",
        "--private-key",
        TEST_KEY,
        "--dry-run",
        "order",
        "--asset",
        "0",
        "--side",
        "buy",
        "--price",
        "100",
        "--size",
        "1",
        "--builder",
        TEST_ADDR,
      ],
      vec![
        "hypercurl",
        "exchange",
        "--private-key",
        TEST_KEY,
        "--dry-run",
        "order",
        "--asset",
        "0",
        "--side",
        "buy",
        "--price",
        "100",
        "--size",
        "1",
        "--builder-fee",
        "10",
      ],
    ] {
      assert!(matches!(run_cli(&bad), Err(CliError::InvalidArgument(_))));
    }
  }
}

#[cfg(all(not(miri), feature = "serde"))]
mod ws_sync_coverage {
  use core::time::Duration;
  use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
  };

  use hypercurl::{
    proto::http::info as info_ops,
    ws::{
      Client, ReconnectPolicy, ResolvedWsConnectOptions, Subscription, SyncWsConnector,
      SyncWsTransport, WsError, WsEvent, WsFrame, WsOptions, WsSessionConfig,
    },
  };

  struct MockSyncTransport {
    reads: VecDeque<Result<Option<WsFrame>, &'static str>>,
    send_results: VecDeque<Result<(), &'static str>>,
    sent: Arc<Mutex<Vec<WsFrame>>>,
  }

  impl MockSyncTransport {
    fn new(
      reads: Vec<Result<Option<WsFrame>, &'static str>>,
      send_results: Vec<Result<(), &'static str>>,
      sent: Arc<Mutex<Vec<WsFrame>>>,
    ) -> Self {
      Self {
        reads: reads.into(),
        send_results: send_results.into(),
        sent,
      }
    }
  }

  impl SyncWsTransport for MockSyncTransport {
    type Error = &'static str;

    fn send_frame(&mut self, frame: WsFrame) -> Result<(), Self::Error> {
      self.sent.lock().unwrap().push(frame);
      self.send_results.pop_front().unwrap_or(Ok(()))
    }

    fn read_frame(&mut self, timeout: Option<Duration>) -> Result<Option<WsFrame>, Self::Error> {
      let item = self.reads.pop_front().unwrap_or(Ok(Some(WsFrame::Close)));
      if matches!(item, Ok(None)) {
        let wait = timeout
          .unwrap_or(Duration::from_millis(5))
          .max(Duration::from_millis(5));
        std::thread::sleep(wait);
      }
      item
    }

    fn close(&mut self) -> Result<(), Self::Error> {
      Ok(())
    }
  }

  struct MockSyncConnector {
    connections: Mutex<VecDeque<Result<MockSyncTransport, &'static str>>>,
  }

  impl MockSyncConnector {
    fn new(connections: Vec<Result<MockSyncTransport, &'static str>>) -> Self {
      Self {
        connections: Mutex::new(connections.into()),
      }
    }
  }

  impl SyncWsConnector for MockSyncConnector {
    type Transport = MockSyncTransport;

    fn connect(
      &self,
      _options: &ResolvedWsConnectOptions,
    ) -> Result<Self::Transport, &'static str> {
      self
        .connections
        .lock()
        .unwrap()
        .pop_front()
        .unwrap_or(Err("no more mock connections"))
    }
  }

  #[test]
  fn sync_ws_client_control_frames_posts_timeouts_and_reconnect() {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let post_resp = r#"{"channel":"post","data":{"id":1,"response":{"type":"info","payload":{"type":"allMids","data":{}}}}}"#;
    let stream_msg = r#"{"channel":"notification","data":{"notification":"hello"}}"#;

    // 1. Happy path: options, session, subscribe/unsubscribe, send_ping, execute_op with deferred
    //    interleaved event, Ping/Pong/Binary frames, try_next_event, close, and post-close Closed err.
    let t1 = MockSyncTransport::new(
      vec![
        Ok(Some(WsFrame::Ping(b"p".to_vec()))),
        Ok(Some(WsFrame::Pong(b"p".to_vec()))),
        Ok(Some(WsFrame::Binary(vec![1, 2]))),
        Ok(Some(WsFrame::Text(stream_msg.to_owned()))),
        Ok(Some(WsFrame::Text(post_resp.to_owned()))),
        Ok(Some(WsFrame::Text(r#"{"channel":"pong"}"#.to_owned()))),
      ],
      vec![],
      Arc::clone(&sent),
    );
    let opts = WsOptions::mainnet()
      .with_read_timeout(Duration::from_millis(50))
      .with_session_config(
        WsSessionConfig::public_default()
          .with_ping_interval_ms(10_000)
          .with_pong_timeout_ms(5_000),
      );
    let mut client =
      Client::connect_with_connector(&opts, MockSyncConnector::new(vec![Ok(t1)])).unwrap();
    assert_eq!(
      client.options().network(),
      hypercurl::http::Network::Mainnet
    );
    assert!(client.session().is_connected());
    assert!(client.subscribe(Subscription::Pac).unwrap());
    assert!(!client.subscribe(Subscription::Pac).unwrap());
    assert!(client.unsubscribe(&Subscription::Pac).unwrap());
    assert!(!client.unsubscribe(&Subscription::Pac).unwrap());
    assert!(client.send_ping().unwrap());
    assert!(!client.send_ping().unwrap());

    let mids = client.execute_op(&info_ops::AllMids).unwrap();
    assert!(mids.is_empty());
    // Deferred Connected + streaming event delivered via try_next_event
    assert!(matches!(client.try_next_event(), Some(WsEvent::Connected)));
    assert!(matches!(client.try_next_event(), Some(WsEvent::Message(_))));
    assert!(client.try_next_event().is_none());
    assert!(matches!(client.next_event().unwrap(), WsEvent::Pong(_)));

    client.close().unwrap();
    assert!(matches!(
      client.next_event().unwrap(),
      WsEvent::Disconnected(None)
    ));
    assert!(matches!(client.next_event(), Err(WsError::Closed)));

    // 2. execute_op with PostFailed on disconnect (reconnect disabled)
    let t_fail_post =
      MockSyncTransport::new(vec![Ok(Some(WsFrame::Close))], vec![], Arc::clone(&sent));
    let mut c_fail = Client::connect_with_connector(
      &WsOptions::mainnet()
        .with_session_config(WsSessionConfig::public_default().with_ping_interval_ms(0)),
      MockSyncConnector::new(vec![Ok(t_fail_post)]),
    )
    .unwrap();
    assert!(matches!(
      c_fail.execute_op(&info_ops::AllMids),
      Err(WsError::PostFailed(_))
    ));

    // 3. Read timeout -> HeartbeatTimeout, Ping pong-send error, flush_outbound error, reconnect & exhaustion
    let policy =
      ReconnectPolicy::exponential(Duration::from_millis(1), Duration::from_millis(5), Some(2))
        .unwrap();
    // Connection 1: Ping frame where Pong send fails -> triggers reconnect
    let t_ping_err = MockSyncTransport::new(
      vec![Ok(Some(WsFrame::Ping(vec![1])))],
      vec![Err("pong write failed")],
      Arc::clone(&sent),
    );
    // Connection 2: Flush outbound succeeds, read returns Ok(None) x2 to trigger ping + HeartbeatTimeout, then read Err
    let t_hb = MockSyncTransport::new(
      vec![Ok(None), Ok(None), Err("socket reset")],
      vec![],
      Arc::clone(&sent),
    );
    // Connection 3: Succeeds, then Close -> reconnect attempts fail and exhaust!
    let t_close = MockSyncTransport::new(vec![Ok(Some(WsFrame::Close))], vec![], Arc::clone(&sent));
    let reconn_opts = WsOptions::mainnet()
      .with_reconnect_policy(policy)
      .with_session_config(
        WsSessionConfig::public_default()
          .with_ping_interval_ms(1)
          .with_pong_timeout_ms(1),
      );
    let mut c_rec = Client::connect_with_connector(
      &reconn_opts,
      MockSyncConnector::new(vec![
        Ok(t_ping_err),
        Ok(t_hb),
        Ok(t_close),
        Err("dial fail 1"),
        Err("dial fail 2"),
      ]),
    )
    .unwrap();
    assert!(matches!(c_rec.next_event().unwrap(), WsEvent::Connected));
    std::thread::sleep(Duration::from_millis(5));
    // Ping pong-fail -> Disconnected -> reconnects to t_hb -> Connected -> HeartbeatTimeout -> Disconnected -> t_close -> Close -> exhausts reconnect!
    assert!(matches!(
      c_rec.next_event().unwrap(),
      WsEvent::Disconnected(Some(ref r)) if r == "pong write failed"
    ));
    assert!(matches!(c_rec.next_event().unwrap(), WsEvent::Connected));
    let ev = c_rec.next_event().unwrap();
    assert!(matches!(ev, WsEvent::HeartbeatTimeout));
    assert!(matches!(
      c_rec.next_event().unwrap(),
      WsEvent::Disconnected(Some(ref r)) if r == "no pong for 1 ms"
    ));
    assert!(matches!(c_rec.next_event().unwrap(), WsEvent::Connected));
    assert!(matches!(
      c_rec.next_event().unwrap(),
      WsEvent::Disconnected(Some(ref r)) if r == "closed by the server"
    ));
    // Next call exhausts reconnect -> Err(Transport("dial fail 2"))
    let err = c_rec.next_event().unwrap_err();
    assert!(matches!(err, WsError::Transport("dial fail 2")));
    assert!(matches!(c_rec.next_event(), Err(WsError::Closed)));

    // 4. compute_read_timeout (None, Some) and (None, None) branches + flush_outbound transport error + read error with reconnect disabled
    let t_none_some = MockSyncTransport::new(vec![Err("read boom")], vec![], Arc::clone(&sent));
    let mut c_ns = Client::connect_with_connector(
      &WsOptions::mainnet()
        .with_read_timeout(Duration::from_millis(5))
        .with_session_config(WsSessionConfig::public_default().with_ping_interval_ms(0)),
      MockSyncConnector::new(vec![Ok(t_none_some)]),
    )
    .unwrap();
    assert!(matches!(c_ns.next_event().unwrap(), WsEvent::Connected));
    assert!(matches!(
      c_ns.next_event().unwrap(),
      WsEvent::Disconnected(Some(ref r)) if r == "read boom"
    ));
    assert!(matches!(
      c_ns.next_event(),
      Err(WsError::Transport("read boom"))
    ));
    assert!(matches!(c_ns.next_event(), Err(WsError::Closed)));

    // (None, None) branch + flush_outbound transport error inside pump_next_session_event
    let t_none_none =
      MockSyncTransport::new(vec![Ok(Some(WsFrame::Close))], vec![], Arc::clone(&sent));
    let mut c_nn = Client::connect_with_connector(
      &WsOptions::mainnet()
        .with_session_config(WsSessionConfig::public_default().with_ping_interval_ms(0)),
      MockSyncConnector::new(vec![Ok(t_none_none)]),
    )
    .unwrap();
    assert!(matches!(c_nn.next_event().unwrap(), WsEvent::Connected));
    assert!(matches!(
      c_nn.next_event().unwrap(),
      WsEvent::Disconnected(Some(ref r)) if r == "closed by the server"
    ));
    assert!(matches!(c_nn.next_event(), Err(WsError::Closed)));

    let t_flush_err =
      MockSyncTransport::new(vec![Ok(None)], vec![Err("flush boom")], Arc::clone(&sent));
    let mut c_fe = Client::connect_with_connector(
      &WsOptions::mainnet()
        .with_reconnect_policy(policy)
        .with_session_config(
          WsSessionConfig::public_default()
            .with_ping_interval_ms(1)
            .with_pong_timeout_ms(10_000),
        ),
      MockSyncConnector::new(vec![
        Ok(t_flush_err),
        Ok(MockSyncTransport::new(
          vec![Ok(Some(WsFrame::Text(stream_msg.to_owned())))],
          vec![],
          Arc::clone(&sent),
        )),
      ]),
    )
    .unwrap();
    assert!(matches!(c_fe.next_event().unwrap(), WsEvent::Connected));
    assert!(matches!(
      c_fe.next_event().unwrap(),
      WsEvent::Disconnected(Some(ref r)) if r == "flush boom"
    ));
    assert!(matches!(c_fe.next_event().unwrap(), WsEvent::Connected));
    assert!(matches!(c_fe.next_event().unwrap(), WsEvent::Message(_)));
    assert!(!sent.lock().unwrap().is_empty());

    #[cfg(feature = "signing")]
    {
      use hypercurl::{
        exchange::{ExchangeAction, NoopAction},
        signing::LocalSigner,
      };
      let signer = LocalSigner::from_bytes(&[0x33u8; 32]).unwrap();
      let action_resp = r#"{"channel":"post","data":{"id":1,"response":{"type":"action","payload":{"status":"ok","response":{"type":"default"}}}}}"#;
      let t_sign = MockSyncTransport::new(
        vec![Ok(Some(WsFrame::Text(action_resp.to_owned())))],
        vec![],
        Arc::clone(&sent),
      );
      let mut c_sign = Client::connect_with_connector(
        &WsOptions::mainnet(),
        MockSyncConnector::new(vec![Ok(t_sign)]),
      )
      .unwrap();
      let resp = c_sign
        .execute_signed_action(
          &signer,
          ExchangeAction::Noop(NoopAction),
          1_700_000_000_000,
          None,
          None,
        )
        .unwrap();
      assert!(resp.is_ok());
    }
  }
}

#[cfg(all(not(miri), feature = "tokio-tungstenite"))]
mod ws_async_coverage {
  use core::time::Duration;
  use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
  };

  use hypercurl::{
    proto::http::{RawExchangeOp, RawExplorerOp, info as info_ops},
    ws::{
      AsyncClient, AsyncWsConnector, AsyncWsTransport, BoxWsFuture, ReconnectPolicy,
      ResolvedWsConnectOptions, Subscription, WsError, WsEvent, WsFrame, WsOptions,
      WsSessionConfig,
    },
  };
  use tokio::sync::mpsc;

  type InboundFrame = Result<Option<WsFrame>, &'static str>;
  type MockAsyncParts = (
    mpsc::UnboundedSender<InboundFrame>,
    mpsc::UnboundedReceiver<WsFrame>,
    MockAsyncTransport,
  );

  struct MockAsyncTransport {
    rx: mpsc::UnboundedReceiver<InboundFrame>,
    sent_tx: mpsc::UnboundedSender<WsFrame>,
    send_results: Arc<Mutex<VecDeque<Result<(), &'static str>>>>,
  }

  impl AsyncWsTransport for MockAsyncTransport {
    type Error = &'static str;

    fn send_frame(&mut self, frame: WsFrame) -> BoxWsFuture<'_, Result<(), Self::Error>> {
      let _ = self.sent_tx.send(frame);
      let res = self
        .send_results
        .lock()
        .unwrap()
        .pop_front()
        .unwrap_or(Ok(()));
      Box::pin(async move { res })
    }

    fn read_frame(&mut self) -> BoxWsFuture<'_, Result<Option<WsFrame>, Self::Error>> {
      Box::pin(async move { self.rx.recv().await.unwrap_or(Ok(None)) })
    }

    fn close(&mut self) -> BoxWsFuture<'_, Result<(), Self::Error>> {
      Box::pin(async move { Ok(()) })
    }
  }

  struct MockAsyncConnector {
    connections: Mutex<VecDeque<Result<MockAsyncTransport, &'static str>>>,
  }

  impl MockAsyncConnector {
    fn new(connections: Vec<Result<MockAsyncTransport, &'static str>>) -> Self {
      Self {
        connections: Mutex::new(connections.into()),
      }
    }
  }

  impl AsyncWsConnector for MockAsyncConnector {
    type Transport = MockAsyncTransport;

    fn connect<'a>(
      &'a self,
      _options: &'a ResolvedWsConnectOptions,
    ) -> BoxWsFuture<'a, Result<Self::Transport, &'static str>> {
      let res = self
        .connections
        .lock()
        .unwrap()
        .pop_front()
        .unwrap_or(Err("mock dial failed"));
      Box::pin(async move { res })
    }
  }

  fn make_transport(send_results: Vec<Result<(), &'static str>>) -> MockAsyncParts {
    let (tx, rx) = mpsc::unbounded_channel();
    let (sent_tx, sent_rx) = mpsc::unbounded_channel();
    (
      tx,
      sent_rx,
      MockAsyncTransport {
        rx,
        sent_tx,
        send_results: Arc::new(Mutex::new(send_results.into())),
      },
    )
  }

  #[tokio::test]
  async fn async_ws_client_full_lifecycle_control_frames_and_reconnect() {
    // 1. Core API: options, handle, subscribe, unsubscribe, send_ping, post_operation (info/exchange/explorer err),
    //    execute_op, unawaited PostResponse & PostFailed, Ping/Pong/Binary, try_next_event, close, post-close Closed
    let (tx1, mut sent1, t1) = make_transport(vec![]);
    let mut client = AsyncClient::connect_with_connector(
      &WsOptions::mainnet(),
      MockAsyncConnector::new(vec![Ok(t1)]),
    )
    .await
    .unwrap();
    assert_eq!(
      client.options().network(),
      hypercurl::http::Network::Mainnet
    );
    let handle = client.handle();
    assert_eq!(
      handle.options().network(),
      hypercurl::http::Network::Mainnet
    );

    assert!(client.subscribe(Subscription::Pac).await.unwrap());
    assert!(client.unsubscribe(&Subscription::Pac).await.unwrap());
    assert!(client.send_ping().await.unwrap());
    assert!(
      client
        .post_operation(&RawExplorerOp::new("{}"))
        .await
        .is_err()
    );

    // Unawaited post_operation (Info + Exchange)
    let id1 = client.post_operation(&info_ops::AllMids).await.unwrap();
    let _id2 = client
      .post_operation(&RawExchangeOp::new(r#"{"action":{"type":"noop"}}"#))
      .await
      .unwrap();

    // Send Ping/Pong/Binary + unawaited PostResponse for id1
    tx1.send(Ok(Some(WsFrame::Ping(b"hi".to_vec())))).unwrap();
    tx1.send(Ok(Some(WsFrame::Pong(b"hi".to_vec())))).unwrap();
    tx1.send(Ok(Some(WsFrame::Binary(vec![0])))).unwrap();
    tx1
      .send(Ok(Some(WsFrame::Text(format!(
        r#"{{"channel":"post","data":{{"id":{id1},"response":{{"type":"info","payload":{{"type":"allMids","data":{{}}}}}}}}}}"#
      )))))
      .unwrap();

    assert!(matches!(
      client.next_event().await,
      Some(WsEvent::Connected)
    ));
    let ev = client.next_event().await.unwrap();
    assert!(matches!(ev, WsEvent::PostResponse(_)));
    assert!(client.try_next_event().is_none());

    // Awaited execute_op synchronized deterministically via sent1
    let exec_handle = client.handle();
    let exec_task = tokio::spawn(async move { exec_handle.execute_op(&info_ops::AllMids).await });
    loop {
      let frame = sent1.recv().await.unwrap();
      if let WsFrame::Text(ref txt) = frame
        && txt.contains(r#""id":3"#)
      {
        break;
      }
    }
    tx1
      .send(Ok(Some(WsFrame::Text(
        r#"{"channel":"post","data":{"id":3,"response":{"type":"info","payload":{"type":"allMids","data":{}}}}}"#.to_owned(),
      ))))
      .unwrap();
    let mids = exec_task.await.unwrap().unwrap();
    assert!(mids.is_empty());

    // Close emits Disconnected(None), then fails unawaited id2 -> WsEvent::PostFailed
    client.close().await;
    assert!(matches!(
      client.next_event().await,
      Some(WsEvent::Disconnected(None))
    ));
    let ev2 = client.next_event().await;
    assert!(matches!(ev2, Some(WsEvent::PostFailed(_))));
    assert!(client.next_event().await.is_none());

    // Post-close handle calls return WsError::Closed
    assert!(matches!(
      handle.subscribe(Subscription::Pac).await,
      Err(WsError::Closed)
    ));
    assert!(matches!(
      handle.unsubscribe(&Subscription::Pac).await,
      Err(WsError::Closed)
    ));
    assert!(matches!(handle.send_ping().await, Err(WsError::Closed)));
    assert!(matches!(
      handle.post_operation(&info_ops::AllMids).await,
      Err(WsError::Closed)
    ));
    assert!(matches!(
      handle.execute_op(&info_ops::AllMids).await,
      Err(WsError::Closed)
    ));

    // 2. Reconnect loop commands during backoff sleep + Ping pong-send failure + HeartbeatTimeout + Close during reconnect
    let policy = ReconnectPolicy::exponential(
      Duration::from_millis(150),
      Duration::from_millis(200),
      Some(2),
    )
    .unwrap();
    let (tx_a, mut sent_a, t_a) = make_transport(vec![Err("pong fail")]);
    let (tx_b, _sent_b, t_b) = make_transport(vec![]);
    let (tx_c, _sent_c, t_c) = make_transport(vec![]);

    let opts = WsOptions::mainnet()
      .with_reconnect_policy(policy)
      .with_session_config(
        WsSessionConfig::public_default()
          .with_ping_interval_ms(20)
          .with_pong_timeout_ms(20),
      );
    let mut rec_client = AsyncClient::connect_with_connector(
      &opts,
      MockAsyncConnector::new(vec![Ok(t_a), Err("retry 1 fail"), Ok(t_b), Ok(t_c)]),
    )
    .await
    .unwrap();

    assert!(matches!(
      rec_client.next_event().await,
      Some(WsEvent::Connected)
    ));

    // Trigger Ping whose Pong fails -> wait for Pong send attempt -> enters reconnect_async sleep
    tx_a.send(Ok(Some(WsFrame::Ping(vec![1])))).unwrap();
    assert!(matches!(sent_a.recv().await, Some(WsFrame::Pong(_))));
    assert!(matches!(
      rec_client.next_event().await,
      Some(WsEvent::Disconnected(Some(ref r))) if r == "pong fail"
    ));
    tokio::time::sleep(Duration::from_millis(15)).await;

    // Exercise ALL DriverCmd branches while reconnect_async is sleeping!
    assert!(rec_client.subscribe(Subscription::Sac).await.unwrap());
    assert!(rec_client.unsubscribe(&Subscription::Sac).await.unwrap());
    assert!(rec_client.send_ping().await.is_err());
    assert!(rec_client.post_operation(&info_ops::AllMids).await.is_err());
    assert!(rec_client.execute_op(&info_ops::AllMids).await.is_err());

    // Wait for reconnect to t_b, then let HeartbeatTimeout fire -> reconnects to t_c
    assert!(matches!(
      rec_client.next_event().await,
      Some(WsEvent::Connected)
    ));
    let hb_ev = rec_client.next_event().await.unwrap();
    assert!(matches!(hb_ev, WsEvent::HeartbeatTimeout));
    assert!(matches!(
      rec_client.next_event().await,
      Some(WsEvent::Disconnected(Some(ref r))) if r == "no pong for 20 ms"
    ));

    // Close during reconnect on t_c
    drop(tx_b);
    tx_c.send(Ok(Some(WsFrame::Close))).unwrap();
    assert!(matches!(
      rec_client.next_event().await,
      Some(WsEvent::Connected)
    ));
    assert!(matches!(
      rec_client.next_event().await,
      Some(WsEvent::Disconnected(Some(ref r))) if r == "closed by the server"
    ));
    tokio::time::sleep(Duration::from_millis(15)).await;
    rec_client.close().await;

    // 3. Reconnect exhaustion + flush_async_outbound error + dropping all handles
    let short_policy =
      ReconnectPolicy::exponential(Duration::from_millis(5), Duration::from_millis(10), Some(1))
        .unwrap();
    let (tx_exh, _sent_exh, t_exh) = make_transport(vec![]);
    let mut c_exh = AsyncClient::connect_with_connector(
      &WsOptions::mainnet().with_reconnect_policy(short_policy),
      MockAsyncConnector::new(vec![Ok(t_exh), Err("exhausted")]),
    )
    .await
    .unwrap();
    assert!(matches!(c_exh.next_event().await, Some(WsEvent::Connected)));
    tx_exh.send(Ok(Some(WsFrame::Close))).unwrap();
    assert!(matches!(
      c_exh.next_event().await,
      Some(WsEvent::Disconnected(Some(ref r))) if r == "closed by the server"
    ));
    assert!(c_exh.next_event().await.is_none());

    let (_tx_flush, _sent_flush, t_flush) = make_transport(vec![Err("flush err")]);
    let (h_flush, mut ev_flush) = AsyncClient::connect_with_connector(
      &WsOptions::mainnet(),
      MockAsyncConnector::new(vec![Ok(t_flush)]),
    )
    .await
    .unwrap()
    .split();
    assert!(matches!(ev_flush.recv().await, Some(WsEvent::Connected)));
    assert!(h_flush.subscribe(Subscription::Pac).await.unwrap());
    assert!(matches!(
      ev_flush.recv().await,
      Some(WsEvent::Disconnected(Some(ref r))) if r == "flush err"
    ));
    assert!(ev_flush.recv().await.is_none());
    drop(h_flush);

    let (_tx_drop, _sent_drop, t_drop) = make_transport(vec![]);
    let (h_drop, mut ev_drop) = AsyncClient::connect_with_connector(
      &WsOptions::mainnet(),
      MockAsyncConnector::new(vec![Ok(t_drop)]),
    )
    .await
    .unwrap()
    .split();
    assert!(matches!(ev_drop.recv().await, Some(WsEvent::Connected)));
    drop(h_drop);
    assert!(matches!(
      ev_drop.recv().await,
      Some(WsEvent::Disconnected(None))
    ));
    assert!(ev_drop.recv().await.is_none());
    assert!(ev_drop.try_recv().is_none());

    #[cfg(feature = "signing")]
    {
      use hypercurl::{
        exchange::{ExchangeAction, NoopAction},
        signing::LocalSigner,
      };
      let signer = LocalSigner::from_bytes(&[0x44u8; 32]).unwrap();
      let (tx_s, mut sent_s, t_s) = make_transport(vec![]);
      let c_s = AsyncClient::connect_with_connector(
        &WsOptions::mainnet(),
        MockAsyncConnector::new(vec![Ok(t_s)]),
      )
      .await
      .unwrap();
      let responder = tokio::spawn(async move {
        let _ = sent_s.recv().await;
        tx_s
          .send(Ok(Some(WsFrame::Text(
            r#"{"channel":"post","data":{"id":1,"response":{"type":"action","payload":{"status":"ok","response":{"type":"default"}}}}}"#
              .to_owned(),
          ))))
          .unwrap();
      });
      let resp = c_s
        .execute_signed_action(
          &signer,
          ExchangeAction::Noop(NoopAction),
          1_700_000_000_000,
          None,
          None,
        )
        .await
        .unwrap();
      assert!(resp.is_ok());
      responder.await.unwrap();
      c_s.close().await;
    }
  }
}
