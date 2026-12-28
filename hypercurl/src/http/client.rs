use core::marker::PhantomData;
use std::sync::Arc;

use alloy_primitives::{Address, B128, B256};
use hypercurl_proto::http::{exchange as exchange_ops, explorer as explorer_ops, info as info_ops};
#[cfg(feature = "signing")]
use hypercurl_proto::signing::{SignableAction, Signer};
use serde::{Serialize, de::DeserializeOwned};
use ureq::Agent;

use crate::{
  exchange, explorer,
  info::{self, perps, prediction, spot},
};

use super::*;

/// Error returned by [`Client`] operations.
pub type ClientError = Error<ureq::Error>;

type Result<T> = core::result::Result<T, ClientError>;

/// A synchronous HTTP client backed by [`UreqTransport`] (`ureq::Agent`) and driven by
/// [`hypercurl_proto::HttpOperation`].
#[derive(Debug, Clone)]
pub struct Client<E = (), Url = &'static str> {
  transport: UreqTransport,
  url: Url,
  endpoints: Option<Arc<Endpoints>>,
  _m: PhantomData<E>,
}

fn transport_with_headers(agent: Agent, headers: ::http::HeaderMap) -> UreqTransport {
  if headers.is_empty() {
    return UreqTransport::with_agent(agent);
  }
  let resolved = HttpClientOptions::new()
    .with_headers(headers)
    .resolve()
    .expect("header-only HttpClientOptions resolution is infallible");
  UreqTransport::from_resolved_with_agent(agent, &resolved)
}

impl Default for Client {
  #[inline(always)]
  fn default() -> Self {
    Self::mainnet()
  }
}

impl Client {
  /// Returns a new synchronous client targeting the official mainnet endpoints (defaulting to `/info`).
  #[inline(always)]
  pub fn mainnet() -> Self {
    Self {
      transport: UreqTransport::new(),
      url: OFFICIAL_INFORMATION_ENDPOINT,
      endpoints: Some(mainnet_endpoints()),
      _m: PhantomData,
    }
  }

  /// Returns a new synchronous client targeting the official testnet endpoints (defaulting to `/info`).
  #[inline(always)]
  pub fn testnet() -> Self {
    Self {
      transport: UreqTransport::new(),
      url: OFFICIAL_INFORMATION_TESTNET_ENDPOINT,
      endpoints: Some(testnet_endpoints()),
      _m: PhantomData,
    }
  }

  /// Returns a new synchronous client pre-configured for the official mainnet `/info` endpoint.
  #[inline(always)]
  pub fn mainnet_info() -> Client<Info, &'static str> {
    Self::mainnet().info()
  }

  /// Returns a new synchronous client pre-configured for the official testnet `/info` endpoint.
  #[inline(always)]
  pub fn testnet_info() -> Client<Info, &'static str> {
    Self::testnet().info()
  }

  /// Returns a new synchronous client pre-configured for the official mainnet `/exchange` endpoint.
  #[inline(always)]
  pub fn mainnet_exchange() -> Client<Exchange, &'static str> {
    Client {
      transport: UreqTransport::new(),
      url: OFFICIAL_EXCHANGE_ENDPOINT,
      endpoints: Some(mainnet_endpoints()),
      _m: PhantomData,
    }
  }

  /// Returns a new synchronous client pre-configured for the official testnet `/exchange` endpoint.
  #[inline(always)]
  pub fn testnet_exchange() -> Client<Exchange, &'static str> {
    Client {
      transport: UreqTransport::new(),
      url: OFFICIAL_EXCHANGE_TESTNET_ENDPOINT,
      endpoints: Some(testnet_endpoints()),
      _m: PhantomData,
    }
  }

  /// Returns a new synchronous client pre-configured for the official mainnet `/explorer` RPC endpoint.
  #[inline(always)]
  pub fn mainnet_explorer() -> Client<Explorer, &'static str> {
    Client {
      transport: UreqTransport::new(),
      url: OFFICIAL_EXPLORER_ENDPOINT,
      endpoints: Some(mainnet_endpoints()),
      _m: PhantomData,
    }
  }

  /// Returns a new synchronous client pre-configured for the official testnet `/explorer` RPC endpoint.
  #[inline(always)]
  pub fn testnet_explorer() -> Client<Explorer, &'static str> {
    Client {
      transport: UreqTransport::new(),
      url: OFFICIAL_EXPLORER_TESTNET_ENDPOINT,
      endpoints: Some(testnet_endpoints()),
      _m: PhantomData,
    }
  }

  /// Builds a [`Client`] from [`ClientOptions`] (supporting privately deployed
  /// HyperCore nodes, split per-endpoint URLs, default auth headers, and timeouts).
  pub fn from_options(
    options: ClientOptions,
  ) -> core::result::Result<Client<(), url::Url>, ClientOptionsError> {
    let resolved = options.resolve()?;
    Ok(Self::from_resolved_options(resolved))
  }

  /// Builds a [`Client`] from already validated [`ResolvedClientOptions`].
  pub fn from_resolved_options(resolved: ResolvedClientOptions) -> Client<(), url::Url> {
    let transport = UreqTransport::from_resolved(resolved.http());
    Self::from_resolved_with_transport(transport, resolved)
  }

  /// Builds a [`Client`] from [`ClientOptions`] reusing a caller-supplied [`ureq::Agent`]
  /// (e.g., with custom TLS configuration or proxy settings for private HyperCore nodes).
  pub fn from_options_with_agent(
    agent: Agent,
    options: ClientOptions,
  ) -> core::result::Result<Client<(), url::Url>, ClientOptionsError> {
    let resolved = options.resolve()?;
    let transport = UreqTransport::from_resolved_with_agent(agent, resolved.http());
    Ok(Self::from_resolved_with_transport(transport, resolved))
  }

  fn from_resolved_with_transport(
    transport: UreqTransport,
    resolved: ResolvedClientOptions,
  ) -> Client<(), url::Url> {
    let url = resolved.endpoints().info_url().clone();
    Client {
      transport,
      url,
      endpoints: Some(Arc::new(resolved.endpoints().clone())),
      _m: PhantomData,
    }
  }

  /// Creates a new `Client` instance with the specified [`ureq::Agent`].
  #[inline(always)]
  pub const fn with_agent(agent: Agent) -> Self {
    Self {
      transport: UreqTransport::with_agent(agent),
      url: OFFICIAL_INFORMATION_ENDPOINT,
      endpoints: None,
      _m: PhantomData,
    }
  }

  /// Creates a new `Client` instance backed by a pre-configured [`UreqTransport`].
  #[inline(always)]
  pub const fn with_transport(transport: UreqTransport) -> Self {
    Self {
      transport,
      url: OFFICIAL_INFORMATION_ENDPOINT,
      endpoints: None,
      _m: PhantomData,
    }
  }
}

impl<Url> Client<(), Url> {
  /// Creates a new `Client` instance with the specified URL.
  #[inline(always)]
  pub fn with_url(url: Url) -> Self {
    Self {
      transport: UreqTransport::new(),
      url,
      endpoints: None,
      _m: PhantomData,
    }
  }
}

impl<E, Url> Client<E, Url> {
  /// Creates a new `Client` instance with the specified [`ureq::Agent`] and URL.
  #[inline(always)]
  pub const fn with_agent_and_url(agent: Agent, url: Url) -> Self {
    Self {
      transport: UreqTransport::with_agent(agent),
      url,
      endpoints: None,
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

  /// Sets the underlying [`ureq::Agent`] for the client instance.
  #[inline]
  pub fn set_agent(&mut self, agent: Agent) -> &mut Self {
    let headers = self
      .transport
      .default_headers()
      .cloned()
      .unwrap_or_default();
    self.transport = transport_with_headers(agent, headers);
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
    self.transport = transport_with_headers(self.transport.agent().clone(), headers);
    self
  }

  /// Returns a reference to the underlying [`UreqTransport`].
  #[inline(always)]
  pub const fn transport(&self) -> &UreqTransport {
    &self.transport
  }

  /// Returns a reference to the underlying [`ureq::Agent`].
  #[inline(always)]
  pub const fn agent(&self) -> &Agent {
    self.transport.agent()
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

impl<E, Url> Client<E, Url>
where
  E: sealed::Endpoint,
{
  /// Returns a new client instance configured for the `Info` endpoint.
  pub fn info(self) -> Client<Info, Url> {
    Client {
      transport: self.transport,
      url: self.url,
      endpoints: self.endpoints,
      _m: PhantomData,
    }
  }

  /// Returns a new client instance configured for the `Exchange` endpoint.
  pub fn exchange(self) -> Client<Exchange, Url> {
    Client {
      transport: self.transport,
      url: self.url,
      endpoints: self.endpoints,
      _m: PhantomData,
    }
  }

  /// Returns a new client instance configured for the `Explorer` RPC endpoint.
  pub fn explorer(self) -> Client<Explorer, Url> {
    Client {
      transport: self.transport,
      url: self.url,
      endpoints: self.endpoints,
      _m: PhantomData,
    }
  }
}

impl<Url> Client<Explorer, Url>
where
  Url: AsRef<str>,
{
  /// Retrieves block metadata and execution-ordered transactions for `height` with dynamic JSON actions.
  pub fn block_details(
    &self,
    height: impl Into<explorer::BlockHeight>,
  ) -> Result<Response<Option<explorer::BlockDetails<serde_json::Value>>>> {
    self.block_details_as(height)
  }

  /// Retrieves block metadata and transactions for `height`, decoding each transaction's `action` into `A`.
  pub fn block_details_as<A>(
    &self,
    height: impl Into<explorer::BlockHeight>,
  ) -> Result<Response<Option<explorer::BlockDetails<A>>>>
  where
    A: DeserializeOwned,
  {
    self.execute_op(explorer_ops::BlockDetails::<A>::new(height))
  }

  /// Retrieves a single L1 transaction by `hash` with a dynamic JSON action payload.
  pub fn tx_details(
    &self,
    hash: B256,
  ) -> Result<Response<Option<explorer::TxDetails<serde_json::Value>>>> {
    self.tx_details_as(hash)
  }

  /// Retrieves a single L1 transaction by `hash`, decoding its `action` payload into `A`.
  pub fn tx_details_as<A>(&self, hash: B256) -> Result<Response<Option<explorer::TxDetails<A>>>>
  where
    A: DeserializeOwned,
  {
    self.execute_op(explorer_ops::TxDetails::<A>::new(hash))
  }

  /// Retrieves recent L1 transactions for `user` with dynamic JSON action payloads.
  pub fn user_details(
    &self,
    user: Address,
  ) -> Result<Response<Option<explorer::UserDetails<serde_json::Value>>>> {
    self.user_details_as(user)
  }

  /// Retrieves recent L1 transactions for `user`, decoding each transaction's `action` into `A`.
  pub fn user_details_as<A>(
    &self,
    user: Address,
  ) -> Result<Response<Option<explorer::UserDetails<A>>>>
  where
    A: DeserializeOwned,
  {
    self.execute_op(explorer_ops::UserDetails::<A>::new(user))
  }
}

impl<Url> Client<Exchange, Url>
where
  Url: AsRef<str>,
{
  /// Submits a pre-signed [`exchange::ExchangeRequest`] and decodes the response payload into `D`.
  pub fn send_signed<A, D>(
    &self,
    request: exchange::ExchangeRequest<A>,
  ) -> Result<Response<exchange::ExchangeResponse<D>>>
  where
    A: Serialize,
    D: DeserializeOwned,
  {
    self.execute_op(exchange_ops::ExchangeOp::<A, D>::new(request))
  }

  /// Submits a pre-signed [`exchange::ExchangeAction`] request, automatically computing the
  /// Hyperliquid batch rate-limit weight (`1 + batch_len / 40`).
  pub fn send_signed_action(
    &self,
    request: exchange::ExchangeRequest<exchange::ExchangeAction>,
  ) -> Result<Response<exchange::ExchangeResponse>> {
    self.execute_op(exchange_ops::ExchangeOp::for_action(request))
  }

  /// Signs and submits any [`exchange::ExchangeAction`] using this client's target [`Network`].
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn execute_action<S>(
    &self,
    signer: &S,
    action: exchange::ExchangeAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action_on(
      signer,
      self.network(),
      action,
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits any [`exchange::ExchangeAction`] on an explicit [`Network`].
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn execute_action_on<S>(
    &self,
    signer: &S,
    network: Network,
    action: exchange::ExchangeAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let signed = signer.sign_action(action, network, nonce, vault_address, expires_after)?;
    self.send_signed_action(signed)
  }

  /// Signs and submits any [`SignableAction`] and decodes the response payload into `D`.
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn execute_action_as<S, A, D>(
    &self,
    signer: &S,
    action: A,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse<D>>>
  where
    S: Signer + ?Sized,
    A: SignableAction + Serialize,
    D: DeserializeOwned,
  {
    let signed = signer.sign_action(action, self.network(), nonce, vault_address, expires_after)?;
    self.send_signed(signed)
  }

  /// Signs and submits a batch of limit/trigger orders (`"type": "order"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn place_orders<S>(
    &self,
    signer: &S,
    action: exchange::OrderAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::Order(action),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits a batch of order cancellations by numeric OID (`"type": "cancel"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn cancel_orders<S>(
    &self,
    signer: &S,
    cancels: Vec<exchange::CancelWire>,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::Cancel(exchange::CancelAction::new(cancels)),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits a batch of order cancellations by client order ID (`"type": "cancelByCloid"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn cancel_by_cloid<S>(
    &self,
    signer: &S,
    cancels: Vec<exchange::CancelByCloidWire>,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::CancelByCloid(exchange::CancelByCloidAction::new(cancels)),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits a single-order modification (`"type": "modify"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn modify_order<S>(
    &self,
    signer: &S,
    action: exchange::ModifyAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::Modify(action),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits a batch of order modifications (`"type": "batchModify"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn batch_modify<S>(
    &self,
    signer: &S,
    modifies: Vec<exchange::ModifyWire>,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::BatchModify(exchange::BatchModifyAction::new(modifies)),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits a dead-man's-switch scheduled cancel (`"type": "scheduleCancel"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn schedule_cancel<S>(
    &self,
    signer: &S,
    time_ms: Option<u64>,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let action = match time_ms {
      Some(ms) => exchange::ScheduleCancelAction::at(ms),
      None => exchange::ScheduleCancelAction::clear(),
    };
    self.execute_action(
      signer,
      exchange::ExchangeAction::ScheduleCancel(action),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits a TWAP order (`"type": "twapOrder"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn twap_order<S>(
    &self,
    signer: &S,
    twap: exchange::TwapWire,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::TwapOrder(exchange::TwapOrderAction::new(twap)),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits a TWAP cancellation (`"type": "twapCancel"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn twap_cancel<S>(
    &self,
    signer: &S,
    asset: u32,
    twap_id: u64,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::TwapCancel(exchange::TwapCancelAction::new(asset, twap_id)),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits a leverage update (`"type": "updateLeverage"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn update_leverage<S>(
    &self,
    signer: &S,
    action: exchange::UpdateLeverageAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::UpdateLeverage(action),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits an isolated margin adjustment (`"type": "updateIsolatedMargin"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn update_isolated_margin<S>(
    &self,
    signer: &S,
    action: exchange::UpdateIsolatedMarginAction,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::UpdateIsolatedMargin(action),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits an L1 no-op action (`"type": "noop"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn noop<S>(
    &self,
    signer: &S,
    nonce: u64,
    vault_address: Option<Address>,
    expires_after: Option<u64>,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::Noop(exchange::NoopAction),
      nonce,
      vault_address,
      expires_after,
    )
  }

  /// Signs and submits a user-signed USDC transfer (`"type": "usdSend"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn usd_send<S>(
    &self,
    signer: &S,
    action: exchange::UsdSendAction,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.time();
    self.execute_action(
      signer,
      exchange::ExchangeAction::UsdSend(action),
      nonce,
      None,
      None,
    )
  }

  /// Signs and submits a user-signed spot token transfer (`"type": "spotSend"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn spot_send<S>(
    &self,
    signer: &S,
    action: exchange::SpotSendAction,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.time();
    self.execute_action(
      signer,
      exchange::ExchangeAction::SpotSend(action),
      nonce,
      None,
      None,
    )
  }

  /// Signs and submits a user-signed bridge withdrawal (`"type": "withdraw3"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn withdraw<S>(
    &self,
    signer: &S,
    action: exchange::Withdraw3Action,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.time();
    self.execute_action(
      signer,
      exchange::ExchangeAction::Withdraw3(action),
      nonce,
      None,
      None,
    )
  }

  /// Signs and submits a user-signed spot/perp USDC transfer (`"type": "usdClassTransfer"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn usd_class_transfer<S>(
    &self,
    signer: &S,
    action: exchange::UsdClassTransferAction,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self.execute_action(
      signer,
      exchange::ExchangeAction::UsdClassTransfer(action),
      nonce,
      None,
      None,
    )
  }

  /// Signs and submits a user-signed cross-DEX asset transfer (`"type": "sendAsset"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn send_asset<S>(
    &self,
    signer: &S,
    action: exchange::SendAssetAction,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self.execute_action(
      signer,
      exchange::ExchangeAction::SendAsset(action),
      nonce,
      None,
      None,
    )
  }

  /// Signs and submits a user-signed agent approval (`"type": "approveAgent"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn approve_agent<S>(
    &self,
    signer: &S,
    action: exchange::ApproveAgentAction,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self.execute_action(
      signer,
      exchange::ExchangeAction::ApproveAgent(action),
      nonce,
      None,
      None,
    )
  }

  /// Signs and submits a user-signed builder fee approval (`"type": "approveBuilderFee"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn approve_builder_fee<S>(
    &self,
    signer: &S,
    action: exchange::ApproveBuilderFeeAction,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self.execute_action(
      signer,
      exchange::ExchangeAction::ApproveBuilderFee(action),
      nonce,
      None,
      None,
    )
  }

  /// Signs and submits an L1 vault deposit or withdrawal (`"type": "vaultTransfer"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn vault_transfer<S>(
    &self,
    signer: &S,
    vault_address: Address,
    is_deposit: bool,
    usd: u64,
    nonce: u64,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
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
  }

  /// Signs and submits a user-signed staking token delegation (`"type": "tokenDelegate"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn token_delegate<S>(
    &self,
    signer: &S,
    action: exchange::TokenDelegateAction,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self.execute_action(
      signer,
      exchange::ExchangeAction::TokenDelegate(action),
      nonce,
      None,
      None,
    )
  }

  /// Signs and submits a user-signed account abstraction mode update (`"type": "userSetAbstraction"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn user_set_abstraction<S>(
    &self,
    signer: &S,
    action: exchange::UserSetAbstractionAction,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    let nonce = action.nonce();
    self.execute_action(
      signer,
      exchange::ExchangeAction::UserSetAbstraction(action),
      nonce,
      None,
      None,
    )
  }

  /// Signs and submits an agent-signed account abstraction update (`"type": "agentSetAbstraction"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn agent_set_abstraction<S>(
    &self,
    signer: &S,
    abstraction: impl Into<crate::Utf8Bytes>,
    nonce: u64,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::AgentSetAbstraction(exchange::AgentSetAbstractionAction::new(
        abstraction,
      )),
      nonce,
      None,
      None,
    )
  }

  /// Signs and submits a referral code binding (`"type": "setReferrer"`).
  #[cfg(feature = "signing")]
  #[cfg_attr(docsrs, doc(cfg(feature = "signing")))]
  pub fn set_referrer<S>(
    &self,
    signer: &S,
    code: impl Into<crate::Utf8Bytes>,
    nonce: u64,
  ) -> Result<Response<exchange::ExchangeResponse>>
  where
    S: Signer + ?Sized,
  {
    self.execute_action(
      signer,
      exchange::ExchangeAction::SetReferrer(exchange::SetReferrerAction::new(code)),
      nonce,
      None,
      None,
    )
  }
}

impl<E, Url> Client<E, Url>
where
  Url: AsRef<str>,
{
  /// Executes any transport-blind [`HttpOperation`] synchronously against this client's URL.
  pub fn execute_op<Op>(&self, op: Op) -> Result<Response<Op::Output>>
  where
    Op: HttpOperation,
  {
    self.send_op(Request::post(op))
  }

  /// Sends a customizable [`Request`] carrying any [`HttpOperation`] synchronously,
  /// preserving custom URI, headers, and HTTP extensions set by the caller.
  pub fn send_op<Op>(&self, req: Request<Op>) -> Result<Response<Op::Output>>
  where
    Op: HttpOperation,
  {
    let (mut parts, op) = ::http::Request::from(req).into_parts();
    let op = op.into_inner();
    let encoded = op.encode_request()?;

    let target_url = if parts.uri.scheme().is_some() {
      parts.uri.to_string()
    } else if let Some(endpoints) = &self.endpoints {
      encoded.url_for(endpoints).as_str().to_owned()
    } else {
      self.url.as_ref().to_owned()
    };
    let uri: ::http::Uri = target_url
      .parse()
      .map_err(|err: ::http::uri::InvalidUri| Error::Request(ureq::Error::Http(err.into())))?;
    if !matches!(uri.scheme_str(), Some("http" | "https")) || uri.authority().is_none() {
      return Err(Error::Request(ureq::Error::BadUri(format!(
        "invalid HTTP URI: {uri}"
      ))));
    }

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

    let raw_resp =
      SyncHttpTransport::send(&self.transport, raw_req).map_err(ClientError::Transport)?;
    let remote_addr = raw_resp.remote_addr();
    let ret = raw_resp
      .decode_with(|resp| op.decode_response(resp.status_code(), resp.body()))?
      .map(ResponseData::new);
    Ok(Response::new(ret).with_remote_addr(remote_addr))
  }
}

impl<Url> Client<Info, Url>
where
  Url: AsRef<str>,
{
  /// Retrieves native perpetuals metadata.
  pub fn meta(&self) -> Result<Response<perps::Meta>> {
    self.execute_op(info_ops::Meta)
  }

  /// Retrieves perpetuals metadata scoped to a specific HIP-3 DEX.
  pub fn meta_with_dex<D: AsRef<str>>(&self, dex: D) -> Result<Response<perps::Meta>> {
    self.execute_op(info_ops::MetaWithDex::new(dex.as_ref()))
  }

  /// Retrieves perpetuals metadata across the native DEX and all HIP-3 DEXs.
  pub fn all_perp_metas(&self) -> Result<Response<Vec<perps::Meta>>> {
    self.execute_op(info_ops::AllPerpMetas)
  }

  /// Retrieves native perpetuals metadata and asset contexts.
  pub fn meta_and_asset_ctxs(&self) -> Result<Response<perps::MetaAndAssetContexts>> {
    self.execute_op(info_ops::MetaAndAssetCtxs)
  }

  /// Retrieves perpetuals metadata and asset contexts for a specific HIP-3 DEX.
  pub fn meta_and_asset_ctxs_with_dex<D: AsRef<str>>(
    &self,
    dex: D,
  ) -> Result<Response<Option<perps::MetaAndAssetContexts>>> {
    self.execute_op(info_ops::MetaAndAssetCtxsWithDex::new(dex.as_ref()))
  }

  /// Retrieves all builder-deployed perpetual DEXs.
  pub fn perp_dexs(&self) -> Result<Response<Vec<perps::Dex>>> {
    self.execute_op(info_ops::PerpDexs)
  }

  /// Retrieves the status of a builder-deployed perpetual DEX.
  pub fn perp_dex_status<D: AsRef<str>>(
    &self,
    dex: D,
  ) -> Result<Response<Option<perps::DexStatus>>> {
    self.execute_op(info_ops::PerpDexStatus::new(dex.as_ref()))
  }

  /// Retrieves open interest and transfer limits for a builder-deployed perpetual DEX.
  pub fn perp_dex_limits<D: AsRef<str>>(
    &self,
    dex: D,
  ) -> Result<Response<Option<perps::DexLimits>>> {
    self.execute_op(info_ops::PerpDexLimits::new(dex.as_ref()))
  }

  /// Retrieves detailed annotation metadata for a perpetual coin.
  pub fn perp_annotation<C: AsRef<str>>(
    &self,
    coin: C,
  ) -> Result<Response<Option<perps::Annotation>>> {
    self.execute_op(info_ops::PerpAnnotation::new(coin.as_ref()))
  }

  /// Retrieves category labels for all annotated perpetual coins.
  pub fn perp_categories(&self) -> Result<Response<Vec<perps::CoinCategory>>> {
    self.execute_op(info_ops::PerpCategories)
  }

  /// Retrieves concise annotation metadata for all annotated perpetual coins.
  pub fn perp_concise_annotations(&self) -> Result<Response<Vec<perps::CoinConciseAnnotation>>> {
    self.execute_op(info_ops::PerpConciseAnnotations)
  }

  /// Retrieves historical funding rates for a perpetual market.
  pub fn funding_history<C: AsRef<str>>(
    &self,
    coin: C,
    range: impl Into<info::TimeRange>,
  ) -> Result<Response<Vec<perps::FundingHistory>>> {
    self.execute_op(info_ops::FundingHistory::new(coin.as_ref(), range))
  }

  /// Retrieves predicted funding rates across venues.
  pub fn predicted_fundings(&self) -> Result<Response<Vec<perps::CoinPredictedFundings>>> {
    self.execute_op(info_ops::PredictedFundings)
  }

  /// Retrieves a user's historical perpetual funding payments.
  pub fn user_funding(
    &self,
    user: Address,
    range: impl Into<info::TimeRange>,
  ) -> Result<Response<Vec<perps::UserFundingUpdate>>> {
    self.execute_op(info_ops::UserFunding::new(user, range))
  }

  /// Retrieves a user's non-funding ledger updates.
  pub fn user_non_funding_ledger_updates(
    &self,
    user: Address,
    range: impl Into<info::TimeRange>,
  ) -> Result<Response<Vec<info::UserNonFundingLedgerUpdate>>> {
    self.execute_op(info_ops::UserNonFundingLedgerUpdates::new(user, range))
  }

  /// Retrieves native perpetual coins currently at their open interest caps.
  pub fn perps_at_open_interest_cap(&self) -> Result<Response<Vec<perps::PerpsMarketIdentifier>>> {
    self.execute_op(info_ops::PerpsAtOpenInterestCap)
  }

  /// Retrieves perpetual coins currently at their open interest caps for a specific HIP-3 DEX.
  pub fn perps_at_open_interest_cap_with_dex<D: AsRef<str>>(
    &self,
    dex: D,
  ) -> Result<Response<Vec<perps::PerpsMarketIdentifier>>> {
    self.execute_op(info_ops::PerpsAtOpenInterestCapWithDex::new(dex.as_ref()))
  }

  /// Retrieves a user's perpetual clearinghouse state on the native DEX.
  pub fn clearinghouse_state(&self, user: Address) -> Result<Response<perps::ClearinghouseState>> {
    self.execute_op(info_ops::ClearinghouseState::new(user))
  }

  /// Retrieves a user's perpetual clearinghouse state for a specific HIP-3 DEX.
  pub fn clearinghouse_state_with_dex<D: AsRef<str>>(
    &self,
    user: Address,
    dex: D,
  ) -> Result<Response<perps::ClearinghouseState>> {
    self.execute_op(info_ops::ClearinghouseState::with_dex(user, dex.as_ref()))
  }

  /// Retrieves spot metadata.
  pub fn spot_meta(&self) -> Result<Response<spot::Meta>> {
    self.execute_op(info_ops::SpotMeta)
  }

  /// Retrieves spot metadata and asset contexts.
  pub fn spot_meta_and_asset_ctxs(&self) -> Result<Response<spot::MetaAndAssetContexts>> {
    self.execute_op(info_ops::SpotMetaAndAssetCtxs)
  }

  /// Retrieves perpetual deploy auction status.
  pub fn perp_deploy_auction_status(&self) -> Result<Response<perps::PairDeployAuctionStatus>> {
    self.execute_op(info_ops::PerpDeployAuctionStatus)
  }

  /// Retrieves spot pair deploy auction status.
  pub fn spot_pair_deploy_auction_status(&self) -> Result<Response<spot::PairDeployAuctionStatus>> {
    self.execute_op(info_ops::SpotPairDeployAuctionStatus)
  }

  /// Retrieves the spot deploy state for a specific user.
  pub fn spot_deploy_state(&self, user: Address) -> Result<Response<spot::DeployState>> {
    self.execute_op(info_ops::SpotDeployState::new(user))
  }

  /// Retrieves a user's spot clearinghouse state.
  pub fn spot_clearinghouse_state(
    &self,
    user: Address,
  ) -> Result<Response<spot::ClearinghouseState>> {
    self.execute_op(info_ops::SpotClearinghouseState::new(user))
  }

  /// Retrieves the settled outcome for a specific HIP-4 outcome ID.
  pub fn settled_outcome(
    &self,
    outcome: prediction::OutcomeId,
  ) -> Result<Response<Option<prediction::SettledOutcome>>> {
    self.execute_op(info_ops::SettledOutcome::new(outcome))
  }

  /// Retrieves outcome deployer limits for a specific venue.
  pub fn outcome_deployer_limits<V: AsRef<str>>(
    &self,
    venue: &V,
  ) -> Result<Response<Option<prediction::OutcomeDeployerLimits>>> {
    self.execute_op(info_ops::OutcomeDeployerLimits::new(venue.as_ref()))
  }

  /// Retrieves the details of a specific spot token.
  pub fn token_details(&self, token_id: B128) -> Result<Response<Option<spot::TokenDetails>>> {
    self.execute_op(info_ops::TokenDetails::new(token_id))
  }

  /// Retrieves all HIP-4 outcome templates.
  pub fn outcome_templates(&self) -> Result<Response<Vec<prediction::OutcomeTemplate>>> {
    self.execute_op(info_ops::OutcomeTemplates)
  }

  /// Retrieves HIP-4 outcome metadata.
  pub fn outcome_meta(&self) -> Result<Response<prediction::OutcomeMeta>> {
    self.execute_op(info_ops::OutcomeMeta)
  }

  /// Checks whether a user address has VIP status.
  pub fn is_vip(&self, user: Address) -> Result<Response<bool>> {
    self.execute_op(info_ops::IsVip::new(user))
  }

  /// Retrieves all mid prices on the native DEX.
  pub fn all_mids_default(&self) -> Result<Response<info::AllMids>> {
    self.execute_op(info_ops::AllMids)
  }

  /// Retrieves all mid prices for a specific DEX.
  pub fn all_mids(&self, dex: impl AsRef<str>) -> Result<Response<Option<info::AllMids>>> {
    self.execute_op(info_ops::AllMidsWithDex::new(dex.as_ref()))
  }

  /// Retrieves an aggregated L2 order book snapshot for a coin at full precision.
  pub fn l2_book<C: AsRef<str>>(&self, coin: C) -> Result<Response<Option<info::L2Book>>> {
    self.execute_op(info_ops::L2Book::new(coin.as_ref()))
  }

  /// Retrieves an aggregated L2 order book snapshot with custom aggregation options.
  pub fn l2_book_with_options(
    &self,
    req: info::L2BookRequest<'_>,
  ) -> Result<Response<Option<info::L2Book>>> {
    self.execute_op(info_ops::L2Book::from_request(req))
  }

  /// Retrieves OHLCV candlestick bars for a coin and interval over `range`.
  pub fn candle_snapshot<C: AsRef<str>>(
    &self,
    coin: C,
    interval: info::CandleInterval,
    range: impl Into<info::TimeRange>,
  ) -> Result<Response<Vec<info::Candle>>> {
    self.execute_op(info_ops::CandleSnapshot::new(
      coin.as_ref(),
      interval,
      range,
    ))
  }

  /// Retrieves a user's resting open orders on the default DEX (including spot).
  pub fn open_orders(&self, user: Address) -> Result<Response<Vec<info::BasicOpenOrder>>> {
    self.execute_op(info_ops::OpenOrders::new(user))
  }

  /// Retrieves a user's resting open orders for a specific HIP-3 DEX.
  pub fn open_orders_with_dex<D: AsRef<str>>(
    &self,
    user: Address,
    dex: D,
  ) -> Result<Response<Vec<info::BasicOpenOrder>>> {
    self.execute_op(info_ops::OpenOrders::with_dex(user, dex.as_ref()))
  }

  /// Retrieves a user's resting open orders with extended frontend metadata on the default DEX.
  pub fn frontend_open_orders(
    &self,
    user: Address,
  ) -> Result<Response<Vec<info::FrontendOpenOrder>>> {
    self.execute_op(info_ops::FrontendOpenOrders::new(user))
  }

  /// Retrieves a user's resting open orders with extended frontend metadata for a specific HIP-3 DEX.
  pub fn frontend_open_orders_with_dex<D: AsRef<str>>(
    &self,
    user: Address,
    dex: D,
  ) -> Result<Response<Vec<info::FrontendOpenOrder>>> {
    self.execute_op(info_ops::FrontendOpenOrders::with_dex(user, dex.as_ref()))
  }

  /// Retrieves a user's historical orders.
  pub fn historical_orders(&self, user: Address) -> Result<Response<Vec<info::HistoricalOrder>>> {
    self.execute_op(info_ops::HistoricalOrders::new(user))
  }

  /// Queries the status of an individual order by `oid` or `cloid`.
  pub fn order_status(
    &self,
    user: Address,
    oid: impl Into<info::OrderLookupId>,
  ) -> Result<Response<info::OrderStatusResponse>> {
    self.execute_op(info_ops::OrderStatus::new(user, oid))
  }

  /// Retrieves a user's recent trade fills.
  pub fn user_fills(&self, user: Address) -> Result<Response<Vec<info::UserFill>>> {
    self.execute_op(info_ops::UserFills::new(user))
  }

  /// Retrieves a user's recent trade fills with explicit options.
  pub fn user_fills_with_options(
    &self,
    req: info::UserFillsRequest,
  ) -> Result<Response<Vec<info::UserFill>>> {
    self.execute_op(info_ops::UserFills::from_request(req))
  }

  /// Retrieves a user's trade fills within `range`.
  pub fn user_fills_by_time(
    &self,
    user: Address,
    range: impl Into<info::TimeRange>,
  ) -> Result<Response<Vec<info::UserFill>>> {
    self.execute_op(info_ops::UserFillsByTime::new(user, range))
  }

  /// Retrieves a user's trade fills within a time window with explicit options.
  pub fn user_fills_by_time_with_options(
    &self,
    req: info::UserFillsByTimeRequest,
  ) -> Result<Response<Vec<info::UserFill>>> {
    self.execute_op(info_ops::UserFillsByTime::from_request(req))
  }

  /// Retrieves a user's individual TWAP slice fills.
  pub fn user_twap_slice_fills(&self, user: Address) -> Result<Response<Vec<info::TwapSliceFill>>> {
    self.execute_op(info_ops::UserTwapSliceFills::new(user))
  }

  /// Retrieves a user's active trading parameters for a perpetual market.
  pub fn active_asset_data<C: AsRef<str>>(
    &self,
    user: Address,
    coin: C,
  ) -> Result<Response<perps::ActiveAssetData>> {
    self.execute_op(info_ops::ActiveAssetData::new(user, coin.as_ref()))
  }

  /// Queries a user's API rate-limit budget and usage.
  pub fn user_rate_limit(&self, user: Address) -> Result<Response<info::UserRateLimit>> {
    self.execute_op(info_ops::UserRateLimit::new(user))
  }

  /// Queries the account role classification for an address.
  pub fn user_role(&self, user: Address) -> Result<Response<info::UserRole>> {
    self.execute_op(info_ops::UserRole::new(user))
  }

  /// Queries a user's fee rates, volume history, schedule, and discounts.
  pub fn user_fees(&self, user: Address) -> Result<Response<info::UserFees>> {
    self.execute_op(info_ops::UserFees::new(user))
  }

  /// Queries a user's account abstraction mode.
  pub fn user_abstraction(&self, user: Address) -> Result<Response<info::UserAbstraction>> {
    self.execute_op(info_ops::UserAbstraction::new(user))
  }

  /// Queries a user's legacy HIP-3 DEX abstraction state.
  pub fn user_dex_abstraction(&self, user: Address) -> Result<Response<Option<bool>>> {
    self.execute_op(info_ops::UserDexAbstraction::new(user))
  }

  /// Queries a user's approval states across HIP-3* venues.
  ///
  /// Returns `Ok(Response(None))` when the API responds with `null` (for
  /// example, when the user is restricted to non-HIP-3* assets).
  pub fn user_star_state(&self, user: Address) -> Result<Response<Option<info::UserStarState>>> {
    self.execute_op(info_ops::UserStarState::new(user))
  }

  /// Queries the maximum builder fee approved by `user` for `builder`.
  pub fn max_builder_fee(
    &self,
    user: Address,
    builder: Address,
  ) -> Result<Response<info::BuilderFeeRate>> {
    self.execute_op(info_ops::MaxBuilderFee::new(user, builder))
  }

  /// Queries the list of builder addresses approved by `user`.
  pub fn approved_builders(&self, user: Address) -> Result<Response<Vec<Address>>> {
    self.execute_op(info_ops::ApprovedBuilders::new(user))
  }

  /// Retrieves a user's trading sub-accounts.
  pub fn sub_accounts(&self, user: Address) -> Result<Response<Option<Vec<info::SubAccount>>>> {
    self.execute_op(info_ops::SubAccounts::new(user))
  }

  /// Queries a user's referral information and builder rewards.
  pub fn referral(&self, user: Address) -> Result<Response<info::ReferralInfo>> {
    self.execute_op(info_ops::Referral::new(user))
  }

  /// Queries a user's historical portfolio account values, PnL, and volume.
  pub fn portfolio(&self, user: Address) -> Result<Response<Vec<info::PortfolioPeriodEntry>>> {
    self.execute_op(info_ops::Portfolio::new(user))
  }

  /// Retrieves a user's active equity deposits across vaults.
  pub fn user_vault_equities(&self, user: Address) -> Result<Response<Vec<info::VaultEquity>>> {
    self.execute_op(info_ops::UserVaultEquities::new(user))
  }

  /// Retrieves detailed metadata, performance history, and followers for a vault.
  pub fn vault_details(
    &self,
    vault_address: Address,
  ) -> Result<Response<Option<info::VaultDetails>>> {
    self.execute_op(info_ops::VaultDetails::new(vault_address))
  }

  /// Retrieves detailed metadata for a vault including `user`'s follower state.
  pub fn vault_details_for_user(
    &self,
    vault_address: Address,
    user: Address,
  ) -> Result<Response<Option<info::VaultDetails>>> {
    self.execute_op(info_ops::VaultDetails::with_user(vault_address, user))
  }

  /// Queries a user's active staking delegations.
  pub fn delegations(&self, user: Address) -> Result<Response<Vec<info::Delegation>>> {
    self.execute_op(info_ops::Delegations::new(user))
  }

  /// Queries a user's staking balance summary.
  pub fn delegator_summary(&self, user: Address) -> Result<Response<info::DelegatorSummary>> {
    self.execute_op(info_ops::DelegatorSummary::new(user))
  }

  /// Queries a user's staking delegation, deposit, and withdrawal history.
  pub fn delegator_history(
    &self,
    user: Address,
  ) -> Result<Response<Vec<info::DelegatorHistoryUpdate>>> {
    self.execute_op(info_ops::DelegatorHistory::new(user))
  }

  /// Queries a user's historical staking rewards.
  pub fn delegator_rewards(&self, user: Address) -> Result<Response<Vec<info::DelegatorReward>>> {
    self.execute_op(info_ops::DelegatorRewards::new(user))
  }

  /// Queries a user's borrow/lend positions and margin health.
  pub fn borrow_lend_user_state(
    &self,
    user: Address,
  ) -> Result<Response<info::BorrowLendUserState>> {
    self.execute_op(info_ops::BorrowLendUserState::new(user))
  }

  /// Queries the reserve state for a specific borrow/lend token.
  pub fn borrow_lend_reserve_state(
    &self,
    token: spot::TokenIndex,
  ) -> Result<Response<info::BorrowLendReserveState>> {
    self.execute_op(info_ops::BorrowLendReserveState::new(token))
  }

  /// Queries reserve states for all borrow/lend tokens.
  pub fn all_borrow_lend_reserve_states(
    &self,
  ) -> Result<Response<Vec<info::BorrowLendReserveStateEntry>>> {
    self.execute_op(info_ops::AllBorrowLendReserveStates)
  }
}
