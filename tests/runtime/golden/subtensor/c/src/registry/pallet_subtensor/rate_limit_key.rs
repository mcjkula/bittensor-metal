//! The type `pallet_subtensor.RateLimitKey`.

use core::fmt;

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_subtensor::rate_limit_key;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::Mirror;
use crate::registry::pallet_subtensor::rate_limiting::hyperparameter::Hyperparameter;

/// The C layout of the input of `pallet_subtensor.RateLimitKey`
/// (`BittensorMetalNodeSubtensorPalletSubtensorRateLimitKey`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RateLimitKey {
    /// The index of the variant.
    kind: u8,
    /// The fields of the variant.
    value: RateLimitKeyVariants,
}

const _: () = assert!(
    size_of::<RateLimitKey>() == 34,
    "`BittensorMetalNodeSubtensorPalletSubtensorRateLimitKey` is 34 bytes"
);
const _: () = assert!(
    align_of::<RateLimitKey>() == 2,
    "`BittensorMetalNodeSubtensorPalletSubtensorRateLimitKey` is aligned to 2"
);

/// The fields of each variant of [`RateLimitKey`] that carries data.
#[derive(Clone, Copy)]
#[repr(C)]
union RateLimitKeyVariants {
    /// The fields of the variant `SetSNOwnerHotkey`.
    set_sn_owner_hotkey: NetUid,
    /// The fields of the variant `OwnerHyperparamUpdate`.
    owner_hyperparam_update: RateLimitKeyOwnerHyperparamUpdate,
    /// The fields of the variant `LastTxBlock`.
    last_tx_block: AccountId32,
    /// The fields of the variant `LastTxBlockChildKeyTake`.
    last_tx_block_child_key_take: AccountId32,
    /// The fields of the variant `LastTxBlockDelegateTake`.
    last_tx_block_delegate_take: AccountId32,
    /// The fields of the variant `AddStakeBurn`.
    add_stake_burn: NetUid,
}

impl fmt::Debug for RateLimitKeyVariants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RateLimitKeyVariants")
    }
}

const _: () = assert!(
    size_of::<RateLimitKeyVariants>() == 32,
    "The union of `BittensorMetalNodeSubtensorPalletSubtensorRateLimitKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<RateLimitKeyVariants>() == 2,
    "The union of `BittensorMetalNodeSubtensorPalletSubtensorRateLimitKey` is aligned to 2"
);

/// The fields of the variant `OwnerHyperparamUpdate` of [`RateLimitKey`].
#[derive(Debug, Clone, Copy)]
#[repr(C)]
struct RateLimitKeyOwnerHyperparamUpdate {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    field_0: NetUid,
    /// The field `field_1`, of type `pallet_subtensor::utils::rate_limiting::Hyperparameter`.
    field_1: Hyperparameter,
}

const _: () = assert!(
    size_of::<RateLimitKeyOwnerHyperparamUpdate>() == 4,
    "The fields of `OwnerHyperparamUpdate` in `BittensorMetalNodeSubtensorPalletSubtensorRateLimitKey` is 4 bytes"
);
const _: () = assert!(
    align_of::<RateLimitKeyOwnerHyperparamUpdate>() == 2,
    "The fields of `OwnerHyperparamUpdate` in `BittensorMetalNodeSubtensorPalletSubtensorRateLimitKey` is aligned to 2"
);

impl Mirror for RateLimitKey {
    type Native<'call> = rate_limit_key::RateLimitKey;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => {
                // SAFETY: the kind selects the variant `SetSNOwnerHotkey`, whose fields the union holds.
                let payload = unsafe { &self.value.set_sn_owner_hotkey };
                let value = *payload;
                Ok(rate_limit_key::RateLimitKey::SetSnOwnerHotkey { value })
            }
            1 => {
                // SAFETY: the kind selects the variant `OwnerHyperparamUpdate`, whose fields the union holds.
                let payload = unsafe { &self.value.owner_hyperparam_update };
                let field_0 = payload.field_0;
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let field_1 = unsafe { payload.field_1.native(lent) }?;
                Ok(rate_limit_key::RateLimitKey::OwnerHyperparamUpdate { field_0, field_1 })
            }
            2 => Ok(rate_limit_key::RateLimitKey::NetworkLastRegistered),
            3 => {
                // SAFETY: the kind selects the variant `LastTxBlock`, whose fields the union holds.
                let payload = unsafe { &self.value.last_tx_block };
                let value = *payload;
                Ok(rate_limit_key::RateLimitKey::LastTxBlock { value })
            }
            4 => {
                // SAFETY: the kind selects the variant `LastTxBlockChildKeyTake`, whose fields the union holds.
                let payload = unsafe { &self.value.last_tx_block_child_key_take };
                let value = *payload;
                Ok(rate_limit_key::RateLimitKey::LastTxBlockChildKeyTake { value })
            }
            5 => {
                // SAFETY: the kind selects the variant `LastTxBlockDelegateTake`, whose fields the union holds.
                let payload = unsafe { &self.value.last_tx_block_delegate_take };
                let value = *payload;
                Ok(rate_limit_key::RateLimitKey::LastTxBlockDelegateTake { value })
            }
            6 => {
                // SAFETY: the kind selects the variant `AddStakeBurn`, whose fields the union holds.
                let payload = unsafe { &self.value.add_stake_burn };
                let value = *payload;
                Ok(rate_limit_key::RateLimitKey::AddStakeBurn { value })
            }
            _ => Err(EncodeError::InvalidValue),
        }
    }
}
