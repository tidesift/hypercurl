use core::marker::PhantomData;

use alloy_primitives::{Address, B128};
use reqwest::{Body, Client as HttpClient, IntoUrl};

use super::*;

type Result<T> = core::result::Result<T, reqwest::Error>;

/// A generic HTTP client for interacting with different endpoints.
#[derive(Debug, Clone)]
pub struct AsyncClient<E = (), Url = &'static str> {
  client: HttpClient,
  url: Url,
  _m: PhantomData<E>,
}

impl Default for AsyncClient {
  #[inline(always)]
  fn default() -> Self {
    Self::mainnet()
  }
}

impl AsyncClient {
  /// Returns a new instance of the HTTP client.
  #[inline(always)]
  pub fn mainnet() -> Self {
    Self {
      client: HttpClient::new(),
      url: OFFICIAL_INFORMATION_ENDPOINT,
      _m: PhantomData,
    }
  }

  /// Returns a new instance of the HTTP client.
  #[inline(always)]
  pub fn testnet() -> Self {
    Self {
      client: HttpClient::new(),
      url: OFFICIAL_INFORMATION_TESTNET_ENDPOINT,
      _m: PhantomData,
    }
  }

  /// Creates a new `AsyncClient` instance with the specified `HttpClient`.
  #[inline(always)]
  pub const fn with_client(client: HttpClient) -> Self {
    Self {
      client,
      url: OFFICIAL_INFORMATION_ENDPOINT,
      _m: PhantomData,
    }
  }
}

impl<Url> AsyncClient<(), Url> {
  /// Creates a new `AsyncClient` instance with the specified URL.
  #[inline(always)]
  pub fn with_url(url: Url) -> Self {
    Self {
      client: HttpClient::new(),
      url,
      _m: PhantomData,
    }
  }
}

impl<E, Url> AsyncClient<E, Url> {
  /// Creates a new `AsyncClient` instance with the specified `HttpClient` and URL.
  #[inline(always)]
  pub const fn with_client_and_url(client: HttpClient, url: Url) -> Self {
    Self {
      client,
      url,
      _m: PhantomData,
    }
  }

  /// Sets the URL for the client instance.
  #[inline(always)]
  pub fn set_url(&mut self, url: Url) -> &mut Self {
    self.url = url;
    self
  }

  /// Sets the HTTP client for the client instance.
  #[inline(always)]
  pub fn set_client(&mut self, client: HttpClient) -> &mut Self {
    self.client = client;
    self
  }

  /// Returns the Url of the client instance.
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
      client: self.client,
      url: self.url,
      _m: PhantomData,
    }
  }

  /// Returns a new client instance configured for the `Exchange` endpoint.
  pub fn exchange(self) -> AsyncClient<Exchange, Url> {
    AsyncClient {
      client: self.client,
      url: self.url,
      _m: PhantomData,
    }
  }
}

impl<Url> AsyncClient<Info, Url>
where
  Url: IntoUrl + Clone,
{
  /// Sends a meta request to retrieve the spot metadata.
  pub async fn meta(&self) -> Result<Response<derivatives::Meta>> {
    self.call(META_REQUEST_BODY).await
  }

  /// Sends a request to retrieve the meta and asset contexts.
  pub async fn meta_and_asset_ctxs(&self) -> Result<Response<derivatives::MetaAndAssetContexts>> {
    self.call(META_AND_ASSET_CTXS_REQUEST_BODY).await
  }

  /// Sends a request to retrieve the meta and asset contexts.
  pub async fn meta_and_asset_ctxs_with_dex<D>(
    &self,
    dex: D,
  ) -> Result<Response<Option<derivatives::MetaAndAssetContexts>>>
  where
    D: AsRef<str>,
  {
    self
      .call(format!(
        "{{\"type\":\"metaAndAssetCtxs\",\"dex\":\"{}\"}}",
        dex.as_ref()
      ))
      .await
  }

  /// Sends a request to retrieve the perpetual DEXs.
  pub async fn perp_dexs(&self) -> Result<Response<Vec<derivatives::Dex>>> {
    self.call(PERP_DEXS_REQUEST_BODY).await
  }

  /// Sends a request to retrieve the spot metadata.
  pub async fn spot_meta(&self) -> Result<Response<spot::Meta>> {
    self.call(SPOT_META_REQUEST_BODY).await
  }

  /// Sends a request to retrieve the spot metadata and asset contexts.
  pub async fn spot_meta_and_asset_ctxs(&self) -> Result<Response<spot::MetaAndAssetContexts>> {
    self.call(SPOT_META_AND_ASSET_CTXS_REQUEST_BODY).await
  }

  /// Sends a request to retrieve the perps pair deploy auction status.
  pub async fn perps_pair_deploy_auction_status(
    &self,
  ) -> Result<Response<derivatives::PairDeployAuctionStatus>> {
    self
      .call(PERPS_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY)
      .await
  }

  /// Sends a request to retrieve the spot pair deploy auction status.
  pub async fn spot_pair_deploy_auction_status(
    &self,
  ) -> Result<Response<spot::PairDeployAuctionStatus>> {
    self
      .call(SPOT_PAIR_DEPLOY_AUCTION_STATUS_REQUEST_BODY)
      .await
  }

  /// Sends a request to retrieve the spot deploy state for a specific user.
  pub async fn spot_deploy_state(&self, user: Address) -> Result<Response<spot::DeployState>> {
    self
      .call(format!(
        "{{\"type\":\"spotDeployState\",\"user\":\"{}\"}}",
        user
      ))
      .await
  }

  /// Sends a request to retrieve the spot clearing house state.
  pub async fn spot_clearinghouse_state(
    &self,
    user: Address,
  ) -> Result<Response<spot::ClearinghouseState>> {
    self
      .call(format!(
        "{{\"type\":\"spotClearinghouseState\",\"user\":\"{}\"}}",
        user
      ))
      .await
  }

  /// Sends a request to retrieve the settled outcome for a specific outcome ID.
  pub async fn settled_outcome(
    &self,
    outcome: spot::OutcomeId,
  ) -> Result<Response<Option<spot::SettledOutcome>>> {
    self
      .call(format!(
        "{{\"type\":\"settledOutcome\",\"outcome\":{}}}",
        outcome.value()
      ))
      .await
  }

  /// Sends a request to retrieve the outcome deployer limits for a specific venue.
  pub async fn outcome_deployer_limits<V>(
    &self,
    venue: &V,
  ) -> Result<Response<Option<spot::OutcomeDeployerLimits>>>
  where
    V: AsRef<str>,
  {
    self
      .call(format!(
        "{{\"type\":\"outcomeDeployerLimits\",\"venue\":\"{}\"}}",
        venue.as_ref()
      ))
      .await
  }

  /// Sends a request to retrieve the details of a specific token.
  pub async fn token_details(
    &self,
    token_id: B128,
  ) -> Result<Response<Option<spot::TokenDetails>>> {
    self
      .call(format!(
        "{{\"type\":\"tokenDetails\",\"tokenId\":\"{}\"}}",
        token_id
      ))
      .await
  }

  /// Sends a request to retrieve the outcome templates.
  pub async fn outcome_templates(&self) -> Result<Response<Vec<spot::OutcomeTemplate>>> {
    self.call(OUTCOME_TEMPLATES_REQUEST_BODY).await
  }

  /// Sends a request to retrieve the outcome meta.
  pub async fn outcome_meta(&self) -> Result<Response<spot::OutcomeMeta>> {
    self.call(OUTCOME_META_REQUEST_BODY).await
  }

  /// Sends a request to check if the current user is a VIP.
  pub async fn is_vip(&self, user: Address) -> Result<Response<bool>> {
    self
      .call(format!("{{\"type\":\"isVip\",\"user\":\"{}\"}}", user))
      .await
  }

  /// Sends a request to retrieve all mid prices for a specific DEX.
  pub async fn all_mids(
    &self,
    dex: impl AsRef<str>,
  ) -> Result<Response<Option<Vec<info::MidPrice>>>> {
    self
      .call(format!(
        "{{\"type\":\"allMids\",\"dex\":\"{}\"}}",
        dex.as_ref()
      ))
      .await
  }
}

impl<E, Url> AsyncClient<E, Url> {
  #[inline(always)]
  async fn call<O>(&self, body: impl Into<Body>) -> Result<Response<O>>
  where
    ResponseData<O>: for<'de> serde::Deserialize<'de>,
    Url: IntoUrl + Clone,
  {
    use core::mem::take;

    let mut resp = self
      .client
      .post(self.url.clone())
      .header("content-type", "application/json")
      .body(body)
      .send()
      .await?;

    let headers = take(resp.headers_mut());
    let extensions = take(resp.extensions_mut());
    let version = resp.version();
    let status = resp.status();
    let remote_addr = resp.remote_addr();

    let data = resp.json::<ResponseData<O>>().await?;

    let mut ret = http::Response::new(data);
    *ret.headers_mut() = headers;
    *ret.version_mut() = version;
    *ret.status_mut() = status;
    *ret.extensions_mut() = extensions;

    Ok(Response::new(ret).with_remote_addr(remote_addr))
  }
}
