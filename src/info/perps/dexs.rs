use alloy_primitives::Address;
use smol_str::SmolStr;
use triomphe::Arc;

use super::{DexName, PerpsMarketIdentifier, sub_deployer::SubDeployerPermission};

#[cfg(feature = "serde")]
use crate::utils::serde::arc_array;
use crate::{Decimal, info::DeployerFeeScale};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

crate::utils::array_key_value_newtype!(
  (
    /// Per-asset streaming open interest cap entry (`[asset, oiCap]`).
    StreamingOiCap {
      asset: PerpsMarketIdentifier => "perpetual market identifier",
      oi_cap: Decimal => "streaming open interest cap",
    }
  ),
  (
    /// Per-asset funding rate multiplier entry (`[asset, multiplier]`).
    FundingMultiplier {
      asset: PerpsMarketIdentifier => "perpetual market identifier",
      multiplier: Decimal => "funding rate multiplier",
    }
  ),
  (
    /// Per-asset funding interest rate entry (`[asset, rate]`).
    FundingInterestRate {
      asset: PerpsMarketIdentifier => "perpetual market identifier",
      rate: Decimal => "funding interest rate",
    }
  ),
  (
    /// Per-asset funding rate clamp entry (`[asset, clamp]`).
    FundingClamp {
      asset: PerpsMarketIdentifier => "perpetual market identifier",
      clamp: Decimal => "funding rate clamp",
    }
  ),
);

/// The data structure representing a perpetual DEX in the Hyperliquid Core API.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Dex {
  name: DexName,
  full_name: SmolStr,
  deployer: Address,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  oracle_updater: Option<Address>,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  fee_recipient: Option<Address>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  asset_to_streaming_oi_cap: Arc<[StreamingOiCap]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  sub_deployers: Arc<[SubDeployerPermission]>,
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  deployer_fee_scale: Option<DeployerFeeScale>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  asset_to_funding_multiplier: Arc<[FundingMultiplier]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  asset_to_funding_interest_rate: Arc<[FundingInterestRate]>,
  #[cfg_attr(feature = "serde", serde(with = "arc_array"))]
  asset_to_funding_clamp: Arc<[FundingClamp]>,
}

impl Dex {
  /// Returns a reference to the short identifier of the perpetual DEX.
  #[inline(always)]
  pub const fn name(&self) -> &DexName {
    &self.name
  }

  /// Returns the short identifier of the perpetual DEX as a string slice.
  #[inline(always)]
  pub fn name_ref(&self) -> &str {
    self.name.as_str()
  }

  /// Returns a reference to the full name of the perpetual DEX.
  #[inline(always)]
  pub const fn full_name(&self) -> &SmolStr {
    &self.full_name
  }

  /// Returns a reference to the deployer of the perpetual DEX.
  #[inline(always)]
  pub const fn deployer(&self) -> &Address {
    &self.deployer
  }

  /// Returns a reference to the oracle updater of the perpetual DEX.
  #[inline(always)]
  pub const fn oracle_updater(&self) -> Option<&Address> {
    self.oracle_updater.as_ref()
  }

  /// Returns a reference to the fee recipient of the perpetual DEX.
  #[inline(always)]
  pub const fn fee_recipient(&self) -> Option<&Address> {
    self.fee_recipient.as_ref()
  }

  /// Returns a reference to the deployer fee scale of the perpetual DEX.
  #[inline(always)]
  pub const fn deployer_fee_scale(&self) -> Option<&DeployerFeeScale> {
    self.deployer_fee_scale.as_ref()
  }

  /// Returns a reference to the asset to streaming OI cap mapping of the perpetual DEX.
  #[inline(always)]
  pub const fn asset_to_streaming_oi_cap(&self) -> &Arc<[StreamingOiCap]> {
    &self.asset_to_streaming_oi_cap
  }

  /// Returns the sub-deployer permissions of the perpetual DEX.
  #[inline(always)]
  pub const fn sub_deployer_permissions(&self) -> &Arc<[SubDeployerPermission]> {
    &self.sub_deployers
  }

  /// Returns a reference to the asset to funding multiplier mapping of the perpetual DEX.
  #[inline(always)]
  pub const fn asset_to_funding_multiplier(&self) -> &Arc<[FundingMultiplier]> {
    &self.asset_to_funding_multiplier
  }

  /// Returns a reference to the asset to funding interest rate mapping of the perpetual DEX.
  #[inline(always)]
  pub const fn asset_to_funding_interest_rate(&self) -> &Arc<[FundingInterestRate]> {
    &self.asset_to_funding_interest_rate
  }

  /// Returns a reference to the asset to funding clamp mapping of the perpetual DEX.
  #[inline(always)]
  pub const fn asset_to_funding_clamp(&self) -> &Arc<[FundingClamp]> {
    &self.asset_to_funding_clamp
  }

  /// Returns a reference to the asset to streaming OI cap mapping of the perpetual DEX.
  #[inline(always)]
  pub fn asset_to_streaming_oi_cap_ref(&self) -> &[StreamingOiCap] {
    self.asset_to_streaming_oi_cap.as_ref()
  }

  /// Returns the sub-deployer permissions of the perpetual DEX.
  #[inline(always)]
  pub fn sub_deployer_permissions_ref(&self) -> &[SubDeployerPermission] {
    self.sub_deployers.as_ref()
  }

  /// Returns a reference to the asset to funding multiplier mapping of the perpetual DEX.
  #[inline(always)]
  pub fn asset_to_funding_multiplier_ref(&self) -> &[FundingMultiplier] {
    self.asset_to_funding_multiplier.as_ref()
  }

  /// Returns a reference to the asset to funding interest rate mapping of the perpetual DEX.
  #[inline(always)]
  pub fn asset_to_funding_interest_rate_ref(&self) -> &[FundingInterestRate] {
    self.asset_to_funding_interest_rate.as_ref()
  }

  /// Returns a reference to the asset to funding clamp mapping of the perpetual DEX.
  #[inline(always)]
  pub fn asset_to_funding_clamp_ref(&self) -> &[FundingClamp] {
    self.asset_to_funding_clamp.as_ref()
  }
}
