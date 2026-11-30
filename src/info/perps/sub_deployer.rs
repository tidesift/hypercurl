use core::mem::replace;

use alloy_primitives::Address;
use derive_more::{Display, From, IsVariant, TryUnwrap, Unwrap};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use triomphe::Arc;

/// Delegated HIP-3* sub-deployer grant operation.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum SubDeployerGrantOperation {
  /// Grants the ability to modify approvals for the sub-deployer.
  ModifyApproval,
  /// Grants the ability to modify backstop liquidator approvals for the sub-deployer.
  ModifyBackstopLiquidatorApproval,
  /// Grants the ability to set the reduce-only flag for the sub-deployer.
  SetReduceOnly,
  /// Grants the ability to cancel orders for the sub-deployer.
  Cancel,
  /// Grants the ability to cancel all orders for the sub-deployer.
  CancelAll,
  /// Grants the ability to place orders for the sub-deployer.
  Order,
  /// Grants the ability to send assets for the sub-deployer.
  SendAsset,
  /// Grants the ability to set the oracle for the sub-deployer.
  SetOracle,
  /// A HIP-3* grant operation name not recognized by this version of the crate.
  Other(SmolStr),
}

impl SubDeployerGrantOperation {
  /// Returns the wire-format name of the grant operation.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::ModifyApproval => "modifyApproval",
      Self::ModifyBackstopLiquidatorApproval => "modifyBackstopLiquidatorApproval",
      Self::SetReduceOnly => "setReduceOnly",
      Self::Cancel => "cancel",
      Self::CancelAll => "cancelAll",
      Self::Order => "order",
      Self::SendAsset => "sendAsset",
      Self::SetOracle => "setOracle",
      Self::Other(other) => other.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "modifyApproval" => Self::ModifyApproval,
      "modifyBackstopLiquidatorApproval" => Self::ModifyBackstopLiquidatorApproval,
      "setReduceOnly" => Self::SetReduceOnly,
      "cancel" => Self::Cancel,
      "cancelAll" => Self::CancelAll,
      "order" => Self::Order,
      "sendAsset" => Self::SendAsset,
      "setOracle" => Self::SetOracle,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(
  SubDeployerGrantOperation,
  "a HIP-3* sub-deployer grant operation name string"
);

/// Delegated HIP-3 `PerpDeployAction` function name.
#[derive(Debug, Clone, PartialEq, Eq, Hash, IsVariant, Display)]
#[display("{}", self.as_str())]
#[non_exhaustive]
pub enum SubDeployerFunction {
  /// Register a perpetual asset (`registerAsset`).
  RegisterAsset,
  /// Register a perpetual asset with explicit margin mode (`registerAsset2`).
  RegisterAsset2,
  /// Update oracle price feeds (`setOracle`).
  SetOracle,
  /// Configure per-asset funding rate multipliers (`setFundingMultipliers`).
  SetFundingMultipliers,
  /// Configure per-asset funding interest rates (`setFundingInterestRates`).
  SetFundingInterestRates,
  /// Configure per-asset funding rate clamps (`setFundingClamps`).
  SetFundingClamps,
  /// Halt or resume trading (`haltTrading`).
  HaltTrading,
  /// Insert a new margin table (`insertMarginTable`).
  InsertMarginTable,
  /// Assign margin table IDs to assets (`setMarginTableIds`).
  SetMarginTableIds,
  /// Update the deployer fee recipient (`setFeeRecipient`).
  SetFeeRecipient,
  /// Configure per-asset open interest caps (`setOpenInterestCaps`).
  SetOpenInterestCaps,
  /// Configure per-asset margin modes (`setMarginModes`).
  SetMarginModes,
  /// Configure deployer fee parameters (`setDeployerFees`).
  SetDeployerFees,
  /// Update perpetual market annotations (`setPerpAnnotation`).
  SetPerpAnnotation,
  /// Disable the perpetual DEX (`disableDex`).
  DisableDex,
  /// A function name not recognized by this version of the crate.
  Other(SmolStr),
}

impl SubDeployerFunction {
  /// Returns the wire-format name of the delegated function.
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    match self {
      Self::RegisterAsset => "registerAsset",
      Self::RegisterAsset2 => "registerAsset2",
      Self::SetOracle => "setOracle",
      Self::SetFundingMultipliers => "setFundingMultipliers",
      Self::SetFundingInterestRates => "setFundingInterestRates",
      Self::SetFundingClamps => "setFundingClamps",
      Self::HaltTrading => "haltTrading",
      Self::InsertMarginTable => "insertMarginTable",
      Self::SetMarginTableIds => "setMarginTableIds",
      Self::SetFeeRecipient => "setFeeRecipient",
      Self::SetOpenInterestCaps => "setOpenInterestCaps",
      Self::SetMarginModes => "setMarginModes",
      Self::SetDeployerFees => "setDeployerFees",
      Self::SetPerpAnnotation => "setPerpAnnotation",
      Self::DisableDex => "disableDex",
      Self::Other(other) => other.as_str(),
    }
  }

  fn from_str_inner<S>(src: S) -> Self
  where
    S: AsRef<str> + Into<SmolStr>,
  {
    match src.as_ref() {
      "registerAsset" => Self::RegisterAsset,
      "registerAsset2" => Self::RegisterAsset2,
      "setOracle" => Self::SetOracle,
      "setFundingMultipliers" => Self::SetFundingMultipliers,
      "setFundingInterestRates" => Self::SetFundingInterestRates,
      "setFundingClamps" => Self::SetFundingClamps,
      "haltTrading" => Self::HaltTrading,
      "insertMarginTable" => Self::InsertMarginTable,
      "setMarginTableIds" => Self::SetMarginTableIds,
      "setFeeRecipient" => Self::SetFeeRecipient,
      "setOpenInterestCaps" => Self::SetOpenInterestCaps,
      "setMarginModes" => Self::SetMarginModes,
      "setDeployerFees" => Self::SetDeployerFees,
      "setPerpAnnotation" => Self::SetPerpAnnotation,
      "disableDex" => Self::DisableDex,
      _ => Self::Other(src.into()),
    }
  }
}

open_str_enum_impls!(
  SubDeployerFunction,
  "a HIP-3 sub-deployer function name string"
);

/// Represents a grant for a sub-deployer, specifying the HIP-3* operation it allows.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SubDeployerGrant {
  hip3_star: SubDeployerGrantOperation,
}

impl SubDeployerGrant {
  /// Returns the HIP-3* operation associated with the grant.
  #[inline(always)]
  pub const fn hip3_star(&self) -> &SubDeployerGrantOperation {
    &self.hip3_star
  }

  /// Returns the HIP-3* operation name as a string slice.
  #[inline(always)]
  pub fn hip3_star_ref(&self) -> &str {
    self.hip3_star.as_str()
  }
}

/// The target of a delegated HIP-3 sub-deployer permission.
#[derive(Debug, Clone, PartialEq, Eq, Hash, From, IsVariant, TryUnwrap, Unwrap)]
#[unwrap(ref, ref_mut)]
#[try_unwrap(ref, ref_mut)]
pub enum SubDeployerTarget {
  /// A delegated `PerpDeployAction` function name.
  Function(SubDeployerFunction),
  /// A delegated HIP-3* operation grant.
  Grant(SubDeployerGrant),
}

/// A delegated sub-deployer permission target and its authorized executor addresses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubDeployerPermission {
  target: SubDeployerTarget,
  executors: Arc<[Address]>,
}

impl SubDeployerPermission {
  /// Returns the delegated permission target.
  #[inline(always)]
  pub const fn target(&self) -> &SubDeployerTarget {
    &self.target
  }

  /// Returns the delegated function if this permission targets a `PerpDeployAction` function.
  #[inline(always)]
  pub const fn function(&self) -> Option<&SubDeployerFunction> {
    match &self.target {
      SubDeployerTarget::Function(function) => Some(function),
      SubDeployerTarget::Grant(_) => None,
    }
  }

  /// Returns the delegated function name if this permission targets a `PerpDeployAction` function.
  #[inline(always)]
  pub fn function_name(&self) -> Option<&str> {
    self.function().map(SubDeployerFunction::as_str)
  }

  /// Returns the delegated grant if this permission targets a HIP-3* grant.
  #[inline(always)]
  pub const fn grant(&self) -> Option<&SubDeployerGrant> {
    match &self.target {
      SubDeployerTarget::Function(_) => None,
      SubDeployerTarget::Grant(grant) => Some(grant),
    }
  }

  /// Returns the authorized executor addresses.
  #[inline(always)]
  pub fn executors(&self) -> &[Address] {
    self.executors.as_ref()
  }

  /// Takes the executors out of the `SubDeployerPermission`, leaving an empty slice in its place.
  #[inline(always)]
  pub fn take_executors(&mut self) -> Arc<[Address]> {
    replace(&mut self.executors, Arc::from_iter([]))
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{Error, MapAccess, Visitor, value::MapAccessDeserializer},
  };

  impl Serialize for SubDeployerTarget {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      match self {
        Self::Function(function) => function.serialize(serializer),
        Self::Grant(grant) => grant.serialize(serializer),
      }
    }
  }

  impl<'de> Deserialize<'de> for SubDeployerTarget {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      struct SubDeployerTargetVisitor;

      impl<'de> Visitor<'de> for SubDeployerTargetVisitor {
        type Value = SubDeployerTarget;

        fn expecting(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
          formatter.write_str("a sub-deployer function name string or grant object")
        }

        fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
        where
          E: Error,
        {
          Ok(SubDeployerTarget::Function(
            SubDeployerFunction::from_str_inner(value),
          ))
        }

        fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
        where
          E: Error,
        {
          Ok(SubDeployerTarget::Function(
            SubDeployerFunction::from_str_inner(value),
          ))
        }

        fn visit_map<A>(self, map: A) -> Result<Self::Value, A::Error>
        where
          A: MapAccess<'de>,
        {
          SubDeployerGrant::deserialize(MapAccessDeserializer::new(map))
            .map(SubDeployerTarget::Grant)
        }
      }

      deserializer.deserialize_any(SubDeployerTargetVisitor)
    }
  }

  impl Serialize for SubDeployerPermission {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
      S: Serializer,
    {
      (&self.target, self.executors()).serialize(serializer)
    }
  }

  impl<'de> Deserialize<'de> for SubDeployerPermission {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
      D: Deserializer<'de>,
    {
      <(SubDeployerTarget, Vec<Address>)>::deserialize(deserializer).map(|(target, executors)| {
        Self {
          target,
          executors: executors.into(),
        }
      })
    }
  }
};
