use alloy_primitives::Address;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use vitrina::View;

use super::{DexName, PerpsMarketIdentifier, sub_deployer::SubDeployerPermission};
use crate::{Decimal, ImmutableSlice, info::DeployerFeeScale};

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
#[derive(Debug, Clone, PartialEq, Eq, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct Dex {
  /// The short identifier of the perpetual DEX.
  #[view(get(name = name_ref, type = &str, fn = DexName::as_str, attrs(inline)))]
  name: DexName,
  /// The full name of the perpetual DEX.
  #[view(get(by = ref))]
  full_name: SmolStr,
  /// The deployer of the perpetual DEX.
  #[view(get(by = ref))]
  deployer: Address,
  /// The oracle updater of the perpetual DEX.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  oracle_updater: Option<Address>,
  /// The fee recipient of the perpetual DEX.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  fee_recipient: Option<Address>,
  /// The asset to streaming OI cap mapping of the perpetual DEX.
  #[view(get(by = ref), get(name = asset_to_streaming_oi_cap_ref, attrs(inline)))]
  asset_to_streaming_oi_cap: ImmutableSlice<StreamingOiCap>,
  /// The sub-deployer permissions of the perpetual DEX.
  #[view(
    rename = sub_deployer_permissions,
    get(by = ref),
    get(name = sub_deployer_permissions_ref, attrs(inline)),
  )]
  sub_deployers: ImmutableSlice<SubDeployerPermission>,
  /// The deployer fee scale of the perpetual DEX.
  #[cfg_attr(
    feature = "serde",
    serde(skip_serializing_if = "Option::is_none", default)
  )]
  deployer_fee_scale: Option<DeployerFeeScale>,
  /// The asset to funding multiplier mapping of the perpetual DEX.
  #[view(get(by = ref), get(name = asset_to_funding_multiplier_ref, attrs(inline)))]
  asset_to_funding_multiplier: ImmutableSlice<FundingMultiplier>,
  /// The asset to funding interest rate mapping of the perpetual DEX.
  #[view(
    get(by = ref),
    get(name = asset_to_funding_interest_rate_ref, attrs(inline)),
  )]
  asset_to_funding_interest_rate: ImmutableSlice<FundingInterestRate>,
  /// The asset to funding clamp mapping of the perpetual DEX.
  #[view(get(by = ref), get(name = asset_to_funding_clamp_ref, attrs(inline)))]
  asset_to_funding_clamp: ImmutableSlice<FundingClamp>,
}
