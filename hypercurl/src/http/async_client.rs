use core::marker::PhantomData;
use std::sync::Arc;

use alloy_primitives::{Address, B128, B256};
use hypercurl_proto::http::{exchange as exchange_ops, explorer as explorer_ops};
#[cfg(feature = "signing")]
use hypercurl_proto::signing::{SignableAction, Signer};
use reqwest::{Body, Client as HttpClient, IntoUrl, RequestBuilder};
use serde::{Serialize, de::DeserializeOwned};

use crate::{
  exchange, explorer,
  info::{self, InfoRequest, perps, prediction, spot},
};

use super::*;

type Result<T> = core::result::Result<T, reqwest::Error>;

/// Error returned by [`AsyncClient::execute_op`] and [`AsyncClient::send_op`].
pub type AsyncClientError = Error<reqwest::Error>;

mod body_sealed {
  use super::*;

  /// Internal adapter that applies a typed or raw request payload to a `reqwest::RequestBuilder`.
  pub trait ReqwestBody {
    const HAS_JSON_CONTENT_TYPE: bool = true;

    fn apply(self, builder: RequestBuilder) -> RequestBuilder;
  }

  impl ReqwestBody for InfoRequest<'_> {
    fn apply(self, builder: RequestBuilder) -> RequestBuilder {
      if let Some(raw) = self.as_static_json() {
        builder.body(raw)
      } else {
        builder.json(&self)
      }
    }
  }

  impl ReqwestBody for explorer::ExplorerRequest {
    fn apply(self, builder: RequestBuilder) -> RequestBuilder {
      builder.json(&self)
    }
  }

  impl<A: Serialize> ReqwestBody for exchange::ExchangeRequest<A> {
    fn apply(self, builder: RequestBuilder) -> RequestBuilder {
      builder.json(&self)
    }
  }

  impl<T: Serialize> ReqwestBody for Json<T> {
    fn apply(self, builder: RequestBuilder) -> RequestBuilder {
      builder.json(&self.0)
    }
  }

  impl<B: Into<Body>> ReqwestBody for RawJson<B> {
    fn apply(self, builder: RequestBuilder) -> RequestBuilder {
      builder.body(self.0)
    }
  }

  impl ReqwestBody for EncodedBody {
    fn apply(self, builder: RequestBuilder) -> RequestBuilder {
      match self {
        EncodedBody::Static(bytes) => builder.body(bytes),
        EncodedBody::Owned(bytes) => builder.body(bytes),
      }
    }
  }

  impl ReqwestBody for () {
    const HAS_JSON_CONTENT_TYPE: bool = false;

    fn apply(self, builder: RequestBuilder) -> RequestBuilder {
      builder
    }
  }
}

/// Marker trait for payloads accepted by [`AsyncClient::send`] and [`AsyncClient::send_json`].
///
/// Implemented for [`InfoRequest`], [`Json<T>`] (any `T: Serialize`), [`RawJson<B>`]
/// (pre-encoded raw JSON such as `&'static str`, `String`, or `Vec<u8>`),
/// [`EncodedBody`], and `()`.
pub trait IntoReqwestBody: body_sealed::ReqwestBody {}

impl<T: body_sealed::ReqwestBody> IntoReqwestBody for T {}

/// A generic asynchronous HTTP client for interacting with Hyperliquid Core endpoints.
#[derive(Debug, Clone)]
pub struct AsyncClient<E = (), Url = &'static str> {
  transport: ReqwestTransport,
  url: Url,
  endpoints: Option<Arc<Endpoints>>,
  active_endpoint: Option<EndpointKind>,
  _m: PhantomData<E>,
}

fn transport_with_headers(client: HttpClient, headers: ::http::HeaderMap) -> ReqwestTransport {
  if headers.is_empty() {
    return ReqwestTransport::with_client(client);
  }
  let resolved = HttpClientOptions::new()
    .with_headers(headers)
    .resolve()
    .expect("header-only HttpClientOptions resolution is infallible");
  ReqwestTransport::from_resolved_with_client(client, &resolved)
}

impl Default for AsyncClient {
  #[inline(always)]
  fn default() -> Self {
    Self::mainnet()
  }
}

impl AsyncClient {
  /// Returns a new instance targeting the official mainnet endpoints (defaulting to `/info`).
  #[inline(always)]
  pub fn mainnet() -> Self {
    Self {
      transport: ReqwestTransport::new(),
      url: OFFICIAL_INFORMATION_ENDPOINT,
      endpoints: Some(mainnet_endpoints()),
      active_endpoint: None,
      _m: PhantomData,
    }
  }

  /// Returns a new instance targeting the official testnet endpoints (defaulting to `/info`).
  #[inline(always)]
  pub fn testnet() -> Self {
    Self {
      transport: ReqwestTransport::new(),
      url: OFFICIAL_INFORMATION_TESTNET_ENDPOINT,
      endpoints: Some(testnet_endpoints()),
      active_endpoint: None,
      _m: PhantomData,
    }
  }

  /// Returns a new instance pre-configured for the official mainnet `/info` endpoint.
  #[inline(always)]
  pub fn mainnet_info() -> AsyncClient<Info, &'static str> {
    Self::mainnet().info()
  }

  /// Returns a new instance pre-configured for the official testnet `/info` endpoint.
  #[inline(always)]
  pub fn testnet_info() -> AsyncClient<Info, &'static str> {
    Self::testnet().info()
  }

  /// Returns a new instance pre-configured for the official mainnet `/exchange` endpoint.
  #[inline(always)]
  pub fn mainnet_exchange() -> AsyncClient<Exchange, &'static str> {
    AsyncClient {
      transport: ReqwestTransport::new(),
      url: OFFICIAL_EXCHANGE_ENDPOINT,
      endpoints: Some(mainnet_endpoints()),
      active_endpoint: Some(EndpointKind::Exchange),
      _m: PhantomData,
    }
  }

  /// Returns a new instance pre-configured for the official testnet `/exchange` endpoint.
  #[inline(always)]
  pub fn testnet_exchange() -> AsyncClient<Exchange, &'static str> {
    AsyncClient {
      transport: ReqwestTransport::new(),
      url: OFFICIAL_EXCHANGE_TESTNET_ENDPOINT,
      endpoints: Some(testnet_endpoints()),
      active_endpoint: Some(EndpointKind::Exchange),
      _m: PhantomData,
    }
  }

  /// Returns a new instance pre-configured for the official mainnet `/explorer` RPC endpoint.
  #[inline(always)]
  pub fn mainnet_explorer() -> AsyncClient<Explorer, &'static str> {
    AsyncClient {
      transport: ReqwestTransport::new(),
      url: OFFICIAL_EXPLORER_ENDPOINT,
      endpoints: Some(mainnet_endpoints()),
      active_endpoint: Some(EndpointKind::Explorer),
      _m: PhantomData,
    }
  }

  /// Returns a new instance pre-configured for the official testnet `/explorer` RPC endpoint.
  #[inline(always)]
  pub fn testnet_explorer() -> AsyncClient<Explorer, &'static str> {
    AsyncClient {
      transport: ReqwestTransport::new(),
      url: OFFICIAL_EXPLORER_TESTNET_ENDPOINT,
      endpoints: Some(testnet_endpoints()),
      active_endpoint: Some(EndpointKind::Explorer),
      _m: PhantomData,
    }
  }

  /// Builds an [`AsyncClient`] from [`ClientOptions`] (supporting privately deployed
  /// HyperCore nodes, split per-endpoint URLs, default auth headers, and timeouts).
  pub fn from_options(
    options: ClientOptions,
  ) -> core::result::Result<AsyncClient<(), url::Url>, ClientOptionsError> {
    let resolved = options.resolve()?;
    Self::from_resolved_options(resolved)
  }

  /// Builds an [`AsyncClient`] from already validated [`ResolvedClientOptions`].
  pub fn from_resolved_options(
    resolved: ResolvedClientOptions,
  ) -> core::result::Result<AsyncClient<(), url::Url>, ClientOptionsError> {
    let transport = ReqwestTransport::from_resolved(resolved.http())?;
    Ok(Self::from_resolved_with_transport(transport, resolved))
  }

  /// Builds an [`AsyncClient`] from [`ClientOptions`] reusing a caller-supplied [`reqwest::Client`]
  /// (e.g., with custom TLS root certificates or proxy pools for private HyperCore nodes).
  pub fn from_options_with_client(
    client: HttpClient,
    options: ClientOptions,
  ) -> core::result::Result<AsyncClient<(), url::Url>, ClientOptionsError> {
    let resolved = options.resolve()?;
    let transport = ReqwestTransport::from_resolved_with_client(client, resolved.http());
    Ok(Self::from_resolved_with_transport(transport, resolved))
  }

  fn from_resolved_with_transport(
    transport: ReqwestTransport,
    resolved: ResolvedClientOptions,
  ) -> AsyncClient<(), url::Url> {
    let url = resolved.endpoints().info_url().clone();
    AsyncClient {
      transport,
      url,
      endpoints: Some(Arc::new(resolved.endpoints().clone())),
      active_endpoint: None,
      _m: PhantomData,
    }
  }

  /// Creates a new `AsyncClient` instance with the specified `HttpClient`.
  #[inline(always)]
  pub const fn with_client(client: HttpClient) -> Self {
    Self {
      transport: ReqwestTransport::with_client(client),
      url: OFFICIAL_INFORMATION_ENDPOINT,
      endpoints: None,
      active_endpoint: None,
      _m: PhantomData,
    }
  }

  /// Creates a new `AsyncClient` instance backed by a pre-configured [`ReqwestTransport`].
  #[inline(always)]
  pub const fn with_transport(transport: ReqwestTransport) -> Self {
    Self {
      transport,
      url: OFFICIAL_INFORMATION_ENDPOINT,
      endpoints: None,
      active_endpoint: None,
      _m: PhantomData,
    }
  }
}

impl<Url> AsyncClient<(), Url> {
  /// Creates a new `AsyncClient` instance with the specified URL.
  #[inline(always)]
  pub fn with_url(url: Url) -> Self {
    Self {
      transport: ReqwestTransport::new(),
      url,
      endpoints: None,
      active_endpoint: None,
      _m: PhantomData,
    }
  }
}

impl<E, Url> AsyncClient<E, Url> {
  /// Creates a new `AsyncClient` instance with the specified `HttpClient` and URL.
  #[inline(always)]
  pub const fn with_client_and_url(client: HttpClient, url: Url) -> Self {
    Self {
      transport: ReqwestTransport::with_client(client),
      url,
      endpoints: None,
      active_endpoint: None,
      _m: PhantomData,
    }
  }

  /// Sets the URL for the client instance, clearing any multi-endpoint map so the explicit
  /// URL takes precedence.
  #[inline(always)]
  pub fn set_url(&mut self, url: Url) -> &mut Self {
    self.url = url;
    self.endpoints = None;
    self
  }

  /// Sets the underlying `reqwest::Client` for the client instance.
  #[inline]
  pub fn set_client(&mut self, client: HttpClient) -> &mut Self {
    let headers = self
      .transport
      .default_headers()
      .cloned()
      .unwrap_or_default();
    self.transport = transport_with_headers(client, headers);
    self
  }

  /// Returns the resolved multi-endpoint configuration, if configured.
  #[inline(always)]
  pub fn endpoints(&self) -> Option<&Endpoints> {
    self.endpoints.as_deref()
  }

  /// Returns the target [`Network`] derived from the configured endpoints (defaults to
  /// [`Network::Mainnet`]).
  #[inline(always)]
  pub fn network(&self) -> Network {
    self
      .endpoints
      .as_deref()
      .map_or(Network::Mainnet, Endpoints::network)
  }

  /// Sets the resolved multi-endpoint configuration in place.
  #[inline]
  pub fn set_endpoints(&mut self, endpoints: Endpoints) -> &mut Self {
    self.endpoints = Some(Arc::new(endpoints));
    self
  }

  /// Returns the default HTTP headers attached to every request, if configured.
  #[inline(always)]
  pub const fn default_headers(&self) -> Option<&::http::HeaderMap> {
    self.transport.default_headers()
  }

  /// Sets default HTTP headers attached to every request unless overridden per request.
  #[inline]
  pub fn set_default_headers(&mut self, headers: ::http::HeaderMap) -> &mut Self {
    self.transport = transport_with_headers(self.transport.client().clone(), headers);
    self
  }

  /// Returns a reference to the underlying [`ReqwestTransport`].
  #[inline(always)]
  pub const fn transport(&self) -> &ReqwestTransport {
    &self.transport
  }

  /// Returns the underlying `reqwest::Client`.
  #[inline(always)]
  pub const fn client(&self) -> &HttpClient {
    self.transport.client()
  }

  /// Returns the URL of the client instance.
  #[inline(always)]
  pub const fn url(&self) -> &Url {
    &self.url
  }

  /// Returns a mutable reference to the URL of the client instance.
  #[inline(always)]
  pub const fn url_mut(&mut self) -> &mut Url {
    &mut self.url
  }
}

impl<E, Url> AsyncClient<E, Url>
where
  E: sealed::Endpoint,
{
  /// Returns a new client instance configured for the `Info` endpoint.
  pub fn info(self) -> AsyncClient<Info, Url> {
    AsyncClient {
      transport: self.transport,
      url: self.url,
      endpoints: self.endpoints,
      active_endpoint: Some(EndpointKind::Info),
      _m: PhantomData,
    }
  }

  /// Returns a new client instance configured for the `Exchange` endpoint.
  pub fn exchange(self) -> AsyncClient<Exchange, Url> {
    AsyncClient {
      transport: self.transport,
      url: self.url,
      endpoints: self.endpoints,
      active_endpoint: Some(EndpointKind::Exchange),
      _m: PhantomData,
    }
  }

  /// Returns a new client instance configured for the `Explorer` RPC endpoint.
  pub fn explorer(self) -> AsyncClient<Explorer, Url> {
    AsyncClient {
      transport: self.transport,
      url: self.url,
      endpoints: self.endpoints,
      active_endpoint: Some(EndpointKind::Explorer),
      _m: PhantomData,
    }
  }
}

impl<Url> AsyncClient<Explorer, Url>
where
  Url: IntoUrl + Clone,
{
  /// Retrieves block metadata and execution-ordered transactions for `height` with dynamic JSON actions.
  pub async fn block_details(
    &self,
    height: impl Into<explorer::BlockHeight>,
  ) -> core::result::Result<
    Response<Option<explorer::BlockDetails<serde_json::Value>>>,
    AsyncClientError,
  > {
    self.block_details_as(height).await
  }

  /// Retrieves block metadata and transactions for `height`, decoding each transaction's `action` into `A`.
  pub async fn block_details_as<A>(
    &self,
    height: impl Into<explorer::BlockHeight>,
  ) -> core::result::Result<Response<Option<explorer::BlockDetails<A>>>, AsyncClientError>
  where
    A: DeserializeOwned,
  {
    self
      .execute_op(explorer_ops::BlockDetails::<A>::new(height))
      .await
  }

  /// Retrieves a single L1 transaction by `hash` with a dynamic JSON action payload.
  pub async fn tx_details(
    &self,
    hash: B256,
  ) -> core::result::Result<
    Response<Option<explorer::TxDetails<serde_json::Value>>>,
    AsyncClientError,
  > {
    self.tx_details_as(hash).await
  }

  /// Retrieves a single L1 transaction by `hash`, decoding its `action` payload into `A`.
  pub async fn tx_details_as<A>(
    &self,
    hash: B256,
  ) -> core::result::Result<Response<Option<explorer::TxDetails<A>>>, AsyncClientError>
  where
    A: DeserializeOwned,
  {
    self
      .execute_op(explorer_ops::TxDetails::<A>::new(hash))
      .await
  }

  /// Retrieves recent L1 transactions for `user` with dynamic JSON action payloads.
  pub async fn user_details(
    &self,
    user: Address,
  ) -> core::result::Result<
    Response<Option<explorer::UserDetails<serde_json::Value>>>,
    AsyncClientError,
  > {
    self.user_details_as(user).await
  }

  /// Retrieves recent L1 transactions for `user`, decoding each transaction's `action` into `A`.
  pub async fn user_details_as<A>(
    &self,
    user: Address,
  ) -> core::result::Result<Response<Option<explorer::UserDetails<A>>>, AsyncClientError>
  where
    A: DeserializeOwned,
  {
    self
      .execute_op(explorer_ops::UserDetails::<A>::new(user))
      .await
  }
}

impl<Url> AsyncClient<Exchange, Url>
where
  Url: IntoUrl + Clone,
{
  /// Submits a pre-signed [`exchange::ExchangeRequest`] and decodes the response payload into `D`.
  pub async fn send_signed<A, D>(
    &self,
    request: exchange::ExchangeRequest<A>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse<D>>, AsyncClientError>
  where
    A: Serialize,
    D: DeserializeOwned,
  {
    self
      .execute_op(exchange_ops::ExchangeOp::<A, D>::new(request))
      .await
  }

  /// Submits a pre-signed [`exchange::ExchangeAction`] request, automatically computing the
  /// Hyperliquid batch rate-limit weight (`1 + batch_len / 40`).
  pub async fn send_signed_action(
    &self,
    request: exchange::ExchangeRequest<exchange::ExchangeAction>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError> {
    self
      .execute_op(exchange_ops::ExchangeOp::for_action(request))
      .await
  }

  /// Signs and submits any [`exchange::ExchangeAction`] using this client's target [`Network`].
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn execute_action<S>(
    &self,
    signer: &S,
    action: exchange::ExchangeAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action_on(
        signer,
        self.network(),
        action,
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits any [`exchange::ExchangeAction`] on an explicit [`Network`].
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn execute_action_on<S>(
    &self,
    signer: &S,
    network: Network,
    action: exchange::ExchangeAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let signed = signer.sign_action(action, network, nonce, vault_address, expires_after)?;
    self.send_signed_action(signed).await
  }

  /// Signs and submits any [`SignableAction`] and decodes the response payload into `D`.
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn execute_action_as<S, A, D>(
    &self,
    signer: &S,
    action: A,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse<D>>, AsyncClientError>
  where
    S: Signer + ?Sized,
    A: SignableAction + Serialize,
    D: DeserializeOwned,
  {
    let signed = signer.sign_action(action, self.network(), nonce, vault_address, expires_after)?;
    self.send_signed(signed).await
  }

  /// Signs and submits a batch of limit/trigger orders (`"type": "order"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn place_orders<S>(
    &self,
    signer: &S,
    action: exchange::OrderAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::Order(action),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits a batch of order cancellations by numeric OID (`"type": "cancel"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn cancel_orders<S>(
    &self,
    signer: &S,
    cancels: Vec<exchange::CancelWire>,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::Cancel(exchange::CancelAction::new(cancels)),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits a batch of order cancellations by client order ID (`"type": "cancelByCloid"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn cancel_by_cloid<S>(
    &self,
    signer: &S,
    cancels: Vec<exchange::CancelByCloidWire>,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::CancelByCloid(exchange::CancelByCloidAction::new(cancels)),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits a single-order modification (`"type": "modify"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn modify_order<S>(
    &self,
    signer: &S,
    action: exchange::ModifyAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::Modify(action),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits a batch of order modifications (`"type": "batchModify"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn batch_modify<S>(
    &self,
    signer: &S,
    modifies: Vec<exchange::ModifyWire>,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::BatchModify(exchange::BatchModifyAction::new(modifies)),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits a dead-man's-switch scheduled cancel (`"type": "scheduleCancel"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn schedule_cancel<S>(
    &self,
    signer: &S,
    time_ms: Option<u64>,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let action = match time_ms {
      Some(ms) => exchange::ScheduleCancelAction::at(ms),
      None => exchange::ScheduleCancelAction::clear(),
    };
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::ScheduleCancel(action),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits a TWAP order (`"type": "twapOrder"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn twap_order<S>(
    &self,
    signer: &S,
    twap: exchange::TwapWire,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::TwapOrder(exchange::TwapOrderAction::new(twap)),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits a TWAP cancellation (`"type": "twapCancel"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn twap_cancel<S>(
    &self,
    signer: &S,
    asset: u32,
    twap_id: u64,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::TwapCancel(exchange::TwapCancelAction::new(asset, twap_id)),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits a leverage update (`"type": "updateLeverage"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn update_leverage<S>(
    &self,
    signer: &S,
    action: exchange::UpdateLeverageAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::UpdateLeverage(action),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits an isolated margin adjustment (`"type": "updateIsolatedMargin"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn update_isolated_margin<S>(
    &self,
    signer: &S,
    action: exchange::UpdateIsolatedMarginAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::UpdateIsolatedMargin(action),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits an L1 no-op action (`"type": "noop"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn noop<S>(
    &self,
    signer: &S,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::Noop(exchange::NoopAction),
        nonce,
        vault_address,
        expires_after,
      )
      .await
  }

  /// Signs and submits a user-signed USDC transfer (`"type": "usdSend"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn usd_send<S>(
    &self,
    signer: &S,
    action: exchange::UsdSendAction,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.time();
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::UsdSend(action),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits a user-signed spot token transfer (`"type": "spotSend"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn spot_send<S>(
    &self,
    signer: &S,
    action: exchange::SpotSendAction,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.time();
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::SpotSend(action),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits a user-signed bridge withdrawal (`"type": "withdraw3"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn withdraw<S>(
    &self,
    signer: &S,
    action: exchange::Withdraw3Action,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.time();
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::Withdraw3(action),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits a user-signed spot/perp USDC transfer (`"type": "usdClassTransfer"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn usd_class_transfer<S>(
    &self,
    signer: &S,
    action: exchange::UsdClassTransferAction,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::UsdClassTransfer(action),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits a user-signed cross-DEX asset transfer (`"type": "sendAsset"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn send_asset<S>(
    &self,
    signer: &S,
    action: exchange::SendAssetAction,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::SendAsset(action),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits a user-signed agent approval (`"type": "approveAgent"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn approve_agent<S>(
    &self,
    signer: &S,
    action: exchange::ApproveAgentAction,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::ApproveAgent(action),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits a user-signed builder fee approval (`"type": "approveBuilderFee"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn approve_builder_fee<S>(
    &self,
    signer: &S,
    action: exchange::ApproveBuilderFeeAction,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::ApproveBuilderFee(action),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits an L1 vault deposit or withdrawal (`"type": "vaultTransfer"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn vault_transfer<S>(
    &self,
    signer: &S,
    vault_address: Address,
    is_deposit: bool,
    usd: u64,
    nonce: u64,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::VaultTransfer(exchange::VaultTransferAction::new(
          vault_address,
          is_deposit,
          usd,
        )),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits a user-signed staking token delegation (`"type": "tokenDelegate"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn token_delegate<S>(
    &self,
    signer: &S,
    action: exchange::TokenDelegateAction,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::TokenDelegate(action),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits a user-signed account abstraction mode update (`"type": "userSetAbstraction"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn user_set_abstraction<S>(
    &self,
    signer: &S,
    action: exchange::UserSetAbstractionAction,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::UserSetAbstraction(action),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits an agent-signed account abstraction update (`"type": "agentSetAbstraction"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn agent_set_abstraction<S>(
    &self,
    signer: &S,
    abstraction: impl Into<crate::Utf8Bytes>,
    nonce: u64,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::AgentSetAbstraction(exchange::AgentSetAbstractionAction::new(
          abstraction,
        )),
        nonce,
        None,
        None,
      )
      .await
  }

  /// Signs and submits a referral code binding (`"type": "setReferrer"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub async fn set_referrer<S>(
    &self,
    signer: &S,
    code: impl Into<crate::Utf8Bytes>,
    nonce: u64,
  ) -> core::result::Result<Response<exchange::ExchangeResponse>, AsyncClientError>
  where
    S: Signer + ?Sized,
  {
    self
      .execute_action(
        signer,
        exchange::ExchangeAction::SetReferrer(exchange::SetReferrerAction::new(code)),
        nonce,
        None,
        None,
      )
      .await
  }
}

impl<Url> AsyncClient<Info, Url>
where
  Url: IntoUrl + Clone,
{
  /// Sends a meta request to retrieve perpetuals metadata.
  pub async fn meta(&self) -> Result<Response<perps::Meta>> {
    self.send(Request::post(InfoRequest::Meta(None))).await
  }

  /// Sends a request to retrieve perpetuals metadata scoped to a specific HIP-3 DEX.
  pub async fn meta_with_dex<D>(&self, dex: D) -> Result<Response<perps::Meta>>
  where
    D: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::Meta(Some(dex.as_ref()))))
      .await
  }

  /// Sends a request to retrieve perpetuals metadata across the native DEX and all HIP-3 DEXs.
  pub async fn all_perp_metas(&self) -> Result<Response<Vec<perps::Meta>>> {
    self.send(Request::post(InfoRequest::AllPerpMetas)).await
  }

  /// Sends a request to retrieve the meta and asset contexts.
  pub async fn meta_and_asset_ctxs(&self) -> Result<Response<perps::MetaAndAssetContexts>> {
    self
      .send(Request::post(InfoRequest::MetaAndAssetCtxs(None)))
      .await
  }

  /// Sends a request to retrieve the meta and asset contexts for a specific HIP-3 DEX.
  pub async fn meta_and_asset_ctxs_with_dex<D>(
    &self,
    dex: D,
  ) -> Result<Response<Option<perps::MetaAndAssetContexts>>>
  where
    D: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::MetaAndAssetCtxs(Some(
        dex.as_ref(),
      ))))
      .await
  }

  /// Sends a request to retrieve the perpetual DEXs.
  pub async fn perp_dexs(&self) -> Result<Response<Vec<perps::Dex>>> {
    self.send(Request::post(InfoRequest::PerpDexs)).await
  }

  /// Sends a request to retrieve the status of a perpetual DEX.
  pub async fn perp_dex_status<D>(&self, dex: D) -> Result<Response<Option<perps::DexStatus>>>
  where
    D: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::PerpDexStatus(dex.as_ref())))
      .await
  }

  /// Sends a request to retrieve open interest and transfer limits for a builder-deployed perpetual DEX.
  pub async fn perp_dex_limits<D>(&self, dex: D) -> Result<Response<Option<perps::DexLimits>>>
  where
    D: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::PerpDexLimits(dex.as_ref())))
      .await
  }

  /// Sends a request to retrieve detailed annotation metadata for a perpetual coin.
  pub async fn perp_annotation<C>(&self, coin: C) -> Result<Response<Option<perps::Annotation>>>
  where
    C: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::PerpAnnotation(coin.as_ref())))
      .await
  }

  /// Sends a request to retrieve category labels for all annotated perpetual coins.
  pub async fn perp_categories(&self) -> Result<Response<Vec<perps::CoinCategory>>> {
    self.send(Request::post(InfoRequest::PerpCategories)).await
  }

  /// Sends a request to retrieve concise annotation metadata for all annotated perpetual coins.
  pub async fn perp_concise_annotations(
    &self,
  ) -> Result<Response<Vec<perps::CoinConciseAnnotation>>> {
    self
      .send(Request::post(InfoRequest::PerpConciseAnnotations))
      .await
  }

  /// Sends a request to retrieve historical funding rates for a perpetual market.
  pub async fn funding_history<C>(
    &self,
    coin: C,
    range: impl Into<info::TimeRange>,
  ) -> Result<Response<Vec<perps::FundingHistory>>>
  where
    C: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::FundingHistory(
        info::FundingHistoryRequest::new(coin.as_ref(), range),
      )))
      .await
  }

  /// Sends a request to retrieve predicted funding rates across venues.
  pub async fn predicted_fundings(&self) -> Result<Response<Vec<perps::CoinPredictedFundings>>> {
    self
      .send(Request::post(InfoRequest::PredictedFundings))
      .await
  }

  /// Sends a request to retrieve a user's historical perpetual funding payments.
  pub async fn user_funding(
    &self,
    user: Address,
    range: impl Into<info::TimeRange>,
  ) -> Result<Response<Vec<perps::UserFundingUpdate>>> {
    self
      .send(Request::post(InfoRequest::UserFunding(
        info::UserFundingRequest::new(user, range),
      )))
      .await
  }

  /// Sends a request to retrieve a user's non-funding ledger updates (deposits, withdrawals,
  /// transfers, liquidations, vault operations, staking, borrow/lend, etc.).
  pub async fn user_non_funding_ledger_updates(
    &self,
    user: Address,
    range: impl Into<info::TimeRange>,
  ) -> Result<Response<Vec<info::UserNonFundingLedgerUpdate>>> {
    self
      .send(Request::post(InfoRequest::UserNonFundingLedgerUpdates(
        info::UserNonFundingLedgerUpdatesRequest::new(user, range),
      )))
      .await
  }

  /// Sends a request to retrieve perpetual coins currently at their open interest caps on the native DEX.
  pub async fn perps_at_open_interest_cap(
    &self,
  ) -> Result<Response<Vec<perps::PerpsMarketIdentifier>>> {
    self
      .send(Request::post(InfoRequest::PerpsAtOpenInterestCap(None)))
      .await
  }

  /// Sends a request to retrieve perpetual coins currently at their open interest caps for a specific HIP-3 DEX.
  pub async fn perps_at_open_interest_cap_with_dex<D>(
    &self,
    dex: D,
  ) -> Result<Response<Vec<perps::PerpsMarketIdentifier>>>
  where
    D: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::PerpsAtOpenInterestCap(Some(
        dex.as_ref(),
      ))))
      .await
  }

  /// Sends a request to retrieve a user's perpetual clearinghouse state on the native DEX.
  pub async fn clearinghouse_state(
    &self,
    user: Address,
  ) -> Result<Response<perps::ClearinghouseState>> {
    self
      .send(Request::post(InfoRequest::ClearinghouseState(
        info::ClearinghouseStateRequest::new(user),
      )))
      .await
  }

  /// Sends a request to retrieve a user's perpetual clearinghouse state for a specific HIP-3 DEX.
  pub async fn clearinghouse_state_with_dex<D>(
    &self,
    user: Address,
    dex: D,
  ) -> Result<Response<perps::ClearinghouseState>>
  where
    D: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::ClearinghouseState(
        info::ClearinghouseStateRequest::with_dex(user, dex.as_ref()),
      )))
      .await
  }

  /// Sends a request to retrieve the spot metadata.
  pub async fn spot_meta(&self) -> Result<Response<spot::Meta>> {
    self.send(Request::post(InfoRequest::SpotMeta)).await
  }

  /// Sends a request to retrieve the spot metadata and asset contexts.
  pub async fn spot_meta_and_asset_ctxs(&self) -> Result<Response<spot::MetaAndAssetContexts>> {
    self
      .send(Request::post(InfoRequest::SpotMetaAndAssetCtxs))
      .await
  }

  /// Sends a request to retrieve the perps pair deploy auction status.
  pub async fn perp_deploy_auction_status(
    &self,
  ) -> Result<Response<perps::PairDeployAuctionStatus>> {
    self
      .send(Request::post(InfoRequest::PerpDeployAuctionStatus))
      .await
  }

  /// Sends a request to retrieve the spot pair deploy auction status.
  pub async fn spot_pair_deploy_auction_status(
    &self,
  ) -> Result<Response<spot::PairDeployAuctionStatus>> {
    self
      .send(Request::post(InfoRequest::SpotPairDeployAuctionStatus))
      .await
  }

  /// Sends a request to retrieve the spot deploy state for a specific user.
  pub async fn spot_deploy_state(&self, user: Address) -> Result<Response<spot::DeployState>> {
    self
      .send(Request::post(InfoRequest::SpotDeployState(user)))
      .await
  }

  /// Sends a request to retrieve the spot clearing house state.
  pub async fn spot_clearinghouse_state(
    &self,
    user: Address,
  ) -> Result<Response<spot::ClearinghouseState>> {
    self
      .send(Request::post(InfoRequest::SpotClearinghouseState(user)))
      .await
  }

  /// Sends a request to retrieve the settled outcome for a specific outcome ID.
  pub async fn settled_outcome(
    &self,
    outcome: prediction::OutcomeId,
  ) -> Result<Response<Option<prediction::SettledOutcome>>> {
    self
      .send(Request::post(InfoRequest::SettledOutcome(outcome)))
      .await
  }

  /// Sends a request to retrieve the outcome deployer limits for a specific venue.
  pub async fn outcome_deployer_limits<V>(
    &self,
    venue: &V,
  ) -> Result<Response<Option<prediction::OutcomeDeployerLimits>>>
  where
    V: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::OutcomeDeployerLimits(
        venue.as_ref(),
      )))
      .await
  }

  /// Sends a request to retrieve the details of a specific token.
  pub async fn token_details(
    &self,
    token_id: B128,
  ) -> Result<Response<Option<spot::TokenDetails>>> {
    self
      .send(Request::post(InfoRequest::TokenDetails(token_id)))
      .await
  }

  /// Sends a request to retrieve the outcome templates.
  pub async fn outcome_templates(&self) -> Result<Response<Vec<prediction::OutcomeTemplate>>> {
    self
      .send(Request::post(InfoRequest::OutcomeTemplates))
      .await
  }

  /// Sends a request to retrieve the outcome meta.
  pub async fn outcome_meta(&self) -> Result<Response<prediction::OutcomeMeta>> {
    self.send(Request::post(InfoRequest::OutcomeMeta)).await
  }

  /// Sends a request to check if the current user is a VIP.
  pub async fn is_vip(&self, user: Address) -> Result<Response<bool>> {
    self.send(Request::post(InfoRequest::IsVip(user))).await
  }

  /// Sends a request to retrieve all mid prices for a specific DEX.
  pub async fn all_mids(&self, dex: impl AsRef<str>) -> Result<Response<Option<info::AllMids>>> {
    self
      .send(Request::post(InfoRequest::AllMids(Some(dex.as_ref()))))
      .await
  }

  /// Sends a request to retrieve an aggregated L2 order book snapshot for a coin at full precision.
  pub async fn l2_book<C>(&self, coin: C) -> Result<Response<Option<info::L2Book>>>
  where
    C: AsRef<str>,
  {
    self
      .l2_book_with_options(info::L2BookRequest::new(coin.as_ref()))
      .await
  }

  /// Sends a request to retrieve an L2 order book snapshot with custom aggregation options.
  pub async fn l2_book_with_options(
    &self,
    req: info::L2BookRequest<'_>,
  ) -> Result<Response<Option<info::L2Book>>> {
    self.send(Request::post(InfoRequest::L2Book(req))).await
  }

  /// Sends a request to retrieve OHLCV candlestick bars for a coin and interval over `range`.
  pub async fn candle_snapshot<C>(
    &self,
    coin: C,
    interval: info::CandleInterval,
    range: impl Into<info::TimeRange>,
  ) -> Result<Response<Vec<info::Candle>>>
  where
    C: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::CandleSnapshot(
        info::CandleSnapshotRequest::new(coin.as_ref(), interval, range),
      )))
      .await
  }

  /// Sends a request to retrieve a user's resting open orders on the default DEX (including spot).
  pub async fn open_orders(&self, user: Address) -> Result<Response<Vec<info::BasicOpenOrder>>> {
    self
      .send(Request::post(InfoRequest::OpenOrders(
        info::OpenOrdersRequest::new(user),
      )))
      .await
  }

  /// Sends a request to retrieve a user's resting open orders for a specific HIP-3 DEX.
  pub async fn open_orders_with_dex<D>(
    &self,
    user: Address,
    dex: D,
  ) -> Result<Response<Vec<info::BasicOpenOrder>>>
  where
    D: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::OpenOrders(
        info::OpenOrdersRequest::with_dex(user, dex.as_ref()),
      )))
      .await
  }

  /// Sends a request to retrieve a user's open orders with frontend metadata on the default DEX.
  pub async fn frontend_open_orders(
    &self,
    user: Address,
  ) -> Result<Response<Vec<info::FrontendOpenOrder>>> {
    self
      .send(Request::post(InfoRequest::FrontendOpenOrders(
        info::FrontendOpenOrdersRequest::new(user),
      )))
      .await
  }

  /// Sends a request to retrieve a user's open orders with frontend metadata for a specific HIP-3 DEX.
  pub async fn frontend_open_orders_with_dex<D>(
    &self,
    user: Address,
    dex: D,
  ) -> Result<Response<Vec<info::FrontendOpenOrder>>>
  where
    D: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::FrontendOpenOrders(
        info::FrontendOpenOrdersRequest::with_dex(user, dex.as_ref()),
      )))
      .await
  }

  /// Sends a request to retrieve a user's historical orders.
  pub async fn historical_orders(
    &self,
    user: Address,
  ) -> Result<Response<Vec<info::HistoricalOrder>>> {
    self
      .send(Request::post(InfoRequest::HistoricalOrders(user)))
      .await
  }

  /// Sends a request to query the status of an individual order by `oid` or `cloid`.
  pub async fn order_status(
    &self,
    user: Address,
    oid: impl Into<info::OrderLookupId>,
  ) -> Result<Response<info::OrderStatusResponse>> {
    self
      .send(Request::post(InfoRequest::OrderStatus(
        info::OrderStatusRequest::new(user, oid),
      )))
      .await
  }

  /// Sends a request to retrieve a user's recent trade fills.
  pub async fn user_fills(&self, user: Address) -> Result<Response<Vec<info::UserFill>>> {
    self
      .user_fills_with_options(info::UserFillsRequest::new(user))
      .await
  }

  /// Sends a request to retrieve a user's recent trade fills with explicit options.
  pub async fn user_fills_with_options(
    &self,
    req: info::UserFillsRequest,
  ) -> Result<Response<Vec<info::UserFill>>> {
    self.send(Request::post(InfoRequest::UserFills(req))).await
  }

  /// Sends a request to retrieve a user's trade fills within `range`.
  pub async fn user_fills_by_time(
    &self,
    user: Address,
    range: impl Into<info::TimeRange>,
  ) -> Result<Response<Vec<info::UserFill>>> {
    self
      .user_fills_by_time_with_options(info::UserFillsByTimeRequest::new(user, range))
      .await
  }

  /// Sends a request to retrieve a user's trade fills within a time window with explicit options.
  pub async fn user_fills_by_time_with_options(
    &self,
    req: info::UserFillsByTimeRequest,
  ) -> Result<Response<Vec<info::UserFill>>> {
    self
      .send(Request::post(InfoRequest::UserFillsByTime(req)))
      .await
  }

  /// Sends a request to retrieve a user's individual TWAP slice fills.
  pub async fn user_twap_slice_fills(
    &self,
    user: Address,
  ) -> Result<Response<Vec<info::TwapSliceFill>>> {
    self
      .send(Request::post(InfoRequest::UserTwapSliceFills(user)))
      .await
  }

  /// Sends a request to retrieve a user's active trading parameters for a perpetual market.
  pub async fn active_asset_data<C>(
    &self,
    user: Address,
    coin: C,
  ) -> Result<Response<perps::ActiveAssetData>>
  where
    C: AsRef<str>,
  {
    self
      .send(Request::post(InfoRequest::ActiveAssetData(
        info::ActiveAssetDataRequest::new(user, coin.as_ref()),
      )))
      .await
  }

  /// Sends a request to query a user's API rate-limit budget and usage.
  pub async fn user_rate_limit(&self, user: Address) -> Result<Response<info::UserRateLimit>> {
    self
      .send(Request::post(InfoRequest::UserRateLimit(user)))
      .await
  }

  /// Sends a request to query the account role classification for an address.
  pub async fn user_role(&self, user: Address) -> Result<Response<info::UserRole>> {
    self.send(Request::post(InfoRequest::UserRole(user))).await
  }

  /// Sends a request to query a user's fee rates, volume history, schedule, and discounts.
  pub async fn user_fees(&self, user: Address) -> Result<Response<info::UserFees>> {
    self.send(Request::post(InfoRequest::UserFees(user))).await
  }

  /// Sends a request to query a user's account abstraction mode.
  pub async fn user_abstraction(&self, user: Address) -> Result<Response<info::UserAbstraction>> {
    self
      .send(Request::post(InfoRequest::UserAbstraction(user)))
      .await
  }

  /// Sends a request to query a user's legacy HIP-3 DEX abstraction state.
  pub async fn user_dex_abstraction(&self, user: Address) -> Result<Response<Option<bool>>> {
    self
      .send(Request::post(InfoRequest::UserDexAbstraction(user)))
      .await
  }

  /// Sends a request to query a user's approval states across HIP-3* venues.
  ///
  /// Returns `Ok(Response(None))` when the API responds with `null` (for
  /// example, when the user is restricted to non-HIP-3* assets).
  pub async fn user_star_state(
    &self,
    user: Address,
  ) -> Result<Response<Option<info::UserStarState>>> {
    self
      .send(Request::post(InfoRequest::UserStarState(user)))
      .await
  }

  /// Sends a request to query the maximum builder fee approved by `user` for `builder`.
  pub async fn max_builder_fee(
    &self,
    user: Address,
    builder: Address,
  ) -> Result<Response<info::BuilderFeeRate>> {
    self
      .send(Request::post(InfoRequest::MaxBuilderFee(
        info::MaxBuilderFeeRequest::new(user, builder),
      )))
      .await
  }

  /// Sends a request to query the list of builder addresses approved by `user`.
  pub async fn approved_builders(&self, user: Address) -> Result<Response<Vec<Address>>> {
    self
      .send(Request::post(InfoRequest::ApprovedBuilders(user)))
      .await
  }

  /// Sends a request to retrieve a user's trading sub-accounts.
  pub async fn sub_accounts(
    &self,
    user: Address,
  ) -> Result<Response<Option<Vec<info::SubAccount>>>> {
    self
      .send(Request::post(InfoRequest::SubAccounts(user)))
      .await
  }

  /// Sends a request to query a user's referral information and builder rewards.
  pub async fn referral(&self, user: Address) -> Result<Response<info::ReferralInfo>> {
    self.send(Request::post(InfoRequest::Referral(user))).await
  }

  /// Sends a request to query a user's historical portfolio account values, PnL, and volume.
  pub async fn portfolio(
    &self,
    user: Address,
  ) -> Result<Response<Vec<info::PortfolioPeriodEntry>>> {
    self.send(Request::post(InfoRequest::Portfolio(user))).await
  }

  /// Sends a request to retrieve a user's active equity deposits across vaults.
  pub async fn user_vault_equities(
    &self,
    user: Address,
  ) -> Result<Response<Vec<info::VaultEquity>>> {
    self
      .send(Request::post(InfoRequest::UserVaultEquities(user)))
      .await
  }

  /// Sends a request to retrieve detailed metadata, performance history, and followers for a vault.
  pub async fn vault_details(
    &self,
    vault_address: Address,
  ) -> Result<Response<Option<info::VaultDetails>>> {
    self
      .send(Request::post(InfoRequest::VaultDetails(
        info::VaultDetailsRequest::new(vault_address),
      )))
      .await
  }

  /// Sends a request to retrieve vault details including `user`'s follower state.
  pub async fn vault_details_for_user(
    &self,
    vault_address: Address,
    user: Address,
  ) -> Result<Response<Option<info::VaultDetails>>> {
    self
      .send(Request::post(InfoRequest::VaultDetails(
        info::VaultDetailsRequest::with_user(vault_address, user),
      )))
      .await
  }

  /// Sends a request to query a user's active staking delegations.
  pub async fn delegations(&self, user: Address) -> Result<Response<Vec<info::Delegation>>> {
    self
      .send(Request::post(InfoRequest::Delegations(user)))
      .await
  }

  /// Sends a request to query a user's staking balance summary.
  pub async fn delegator_summary(&self, user: Address) -> Result<Response<info::DelegatorSummary>> {
    self
      .send(Request::post(InfoRequest::DelegatorSummary(user)))
      .await
  }

  /// Sends a request to query a user's staking delegation, deposit, and withdrawal history.
  pub async fn delegator_history(
    &self,
    user: Address,
  ) -> Result<Response<Vec<info::DelegatorHistoryUpdate>>> {
    self
      .send(Request::post(InfoRequest::DelegatorHistory(user)))
      .await
  }

  /// Sends a request to query a user's historical staking rewards.
  pub async fn delegator_rewards(
    &self,
    user: Address,
  ) -> Result<Response<Vec<info::DelegatorReward>>> {
    self
      .send(Request::post(InfoRequest::DelegatorRewards(user)))
      .await
  }

  /// Sends a request to query a user's borrow/lend positions and margin health.
  pub async fn borrow_lend_user_state(
    &self,
    user: Address,
  ) -> Result<Response<info::BorrowLendUserState>> {
    self
      .send(Request::post(InfoRequest::BorrowLendUserState(user)))
      .await
  }

  /// Sends a request to query the reserve state for a specific borrow/lend token.
  pub async fn borrow_lend_reserve_state(
    &self,
    token: spot::TokenIndex,
  ) -> Result<Response<info::BorrowLendReserveState>> {
    self
      .send(Request::post(InfoRequest::BorrowLendReserveState(token)))
      .await
  }

  /// Sends a request to query reserve states for all borrow/lend tokens.
  pub async fn all_borrow_lend_reserve_states(
    &self,
  ) -> Result<Response<Vec<info::BorrowLendReserveStateEntry>>> {
    self
      .send(Request::post(InfoRequest::AllBorrowLendReserveStates))
      .await
  }
}

impl<E, Url> AsyncClient<E, Url>
where
  Url: IntoUrl + Clone,
{
  /// Executes any transport-blind [`HttpOperation`] against this client's configured URL.
  ///
  /// Uses `op`'s [`HttpOperation::encode_request`] and [`HttpOperation::decode_response`]
  /// directly (including zero-allocation static JSON bodies and protocol status quirks).
  pub async fn execute_op<Op>(
    &self,
    op: Op,
  ) -> core::result::Result<Response<Op::Output>, AsyncClientError>
  where
    Op: HttpOperation,
  {
    self.send_op(Request::post(op)).await
  }

  /// Sends a customizable [`Request`] carrying any [`HttpOperation`], preserving custom
  /// URI, headers, and HTTP extensions set by the caller.
  pub async fn send_op<Op>(
    &self,
    req: Request<Op>,
  ) -> core::result::Result<Response<Op::Output>, AsyncClientError>
  where
    Op: HttpOperation,
  {
    let (mut parts, op) = ::http::Request::from(req).into_parts();
    let op = op.into_inner();
    let encoded = op.encode_request()?;

    let target_url: String = if parts.uri.scheme().is_some() {
      parts.uri.to_string()
    } else if let Some(endpoints) = &self.endpoints {
      encoded.url_for(endpoints).as_str().to_owned()
    } else {
      self
        .url
        .clone()
        .into_url()
        .map_err(Error::Transport)?
        .as_str()
        .to_owned()
    };

    if !parts.headers.contains_key(::http::header::CONTENT_TYPE) {
      parts.headers.insert(
        ::http::header::CONTENT_TYPE,
        ::http::HeaderValue::from_static(encoded.content_type()),
      );
    }

    let method = http_method_from_http(&parts.method);
    let body = match encoded.into_body() {
      EncodedBody::Static(bytes) => tidecurl_utils::EncodedBody::Json(bytes.to_vec()),
      EncodedBody::Owned(bytes) => tidecurl_utils::EncodedBody::Json(bytes),
    };
    let mut raw_req = RawHttpRequest::new(method, target_url).with_body(body);
    *raw_req.headers_mut() = parts.headers;

    let raw_resp = AsyncHttpTransport::send(&self.transport, raw_req)
      .await
      .map_err(Error::Transport)?;
    let status = raw_resp.status();
    let version = raw_resp.version();
    let headers = raw_resp.headers().clone();
    let remote_addr = raw_resp.remote_addr();
    let bytes = raw_resp.into_body();
    let output = op.decode_response(status.as_u16(), &bytes)?;

    let mut ret = ::http::Response::new(ResponseData::new(output));
    *ret.headers_mut() = headers;
    *ret.version_mut() = version;
    *ret.status_mut() = status;

    Ok(Response::new(ret).with_remote_addr(remote_addr))
  }

  /// Sends a customizable [`Request`] and deserializes the response via [`ResponseData<O>`].
  ///
  /// Use this for all built-in Hyperliquid response types (including `Vec<perps::Dex>` and
  /// [`Option<info::AllMids>`]), or wrap a custom response type in [`Json<T>`] / call
  /// [`send_json`](Self::send_json).
  pub async fn send<B, O>(&self, req: Request<B>) -> Result<Response<O>>
  where
    B: IntoReqwestBody,
    ResponseData<O>: DeserializeOwned,
  {
    self
      .execute(req, |resp| resp.json::<ResponseData<O>>())
      .await
  }

  /// Sends a customizable [`Request`] and deserializes the response body directly as JSON into `O`.
  ///
  /// Intended for self-hosted nodes, proxies, or custom/experimental endpoints whose
  /// response type does not have a specialized [`ResponseData`] implementation.
  pub async fn send_json<B, O>(&self, req: Request<B>) -> Result<Response<O>>
  where
    B: IntoReqwestBody,
    O: DeserializeOwned,
  {
    self
      .execute(req, |resp| async move {
        resp.json::<O>().await.map(ResponseData::new)
      })
      .await
  }

  async fn execute<B, O, F, Fut>(&self, req: Request<B>, decode: F) -> Result<Response<O>>
  where
    B: IntoReqwestBody,
    F: FnOnce(reqwest::Response) -> Fut,
    Fut: core::future::Future<Output = Result<ResponseData<O>>>,
  {
    use core::mem::take;

    let (mut parts, body) = ::http::Request::from(req).into_parts();
    let body = body.into_inner();

    let mut builder = if parts.uri.scheme().is_some() {
      self
        .transport
        .client()
        .request(parts.method, parts.uri.to_string())
    } else if let (Some(endpoints), Some(kind)) = (&self.endpoints, self.active_endpoint) {
      self
        .transport
        .client()
        .request(parts.method, endpoints.http_url(kind).clone())
    } else {
      self
        .transport
        .client()
        .request(parts.method, self.url.clone())
    };

    if let Some(defaults) = self.transport.default_headers() {
      tidecurl_transport::apply_default_headers(defaults, &mut parts.headers);
    }

    if B::HAS_JSON_CONTENT_TYPE && !parts.headers.contains_key(::http::header::CONTENT_TYPE) {
      builder = builder.header(::http::header::CONTENT_TYPE, "application/json");
    }

    if !parts.headers.is_empty() {
      builder = builder.headers(parts.headers);
    }

    builder = body.apply(builder);

    let mut resp = builder.send().await?;

    let headers = take(resp.headers_mut());
    let extensions = take(resp.extensions_mut());
    let version = resp.version();
    let status = resp.status();
    let remote_addr = resp.remote_addr();

    let data = decode(resp).await?;

    let mut ret = ::http::Response::new(data);
    *ret.headers_mut() = headers;
    *ret.version_mut() = version;
    *ret.status_mut() = status;
    *ret.extensions_mut() = extensions;

    Ok(Response::new(ret).with_remote_addr(remote_addr))
  }
}
