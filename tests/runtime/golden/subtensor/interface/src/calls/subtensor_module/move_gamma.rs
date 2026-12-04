//! The call `SubtensorModule::move_gamma`.

use scale::output::EncodeError;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::move_gamma` in its pallet.
pub const CALL_INDEX: u8 = 160;

/// The layout of the arguments of the call `SubtensorModule::move_gamma`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `origin_hotkey`, of type `sp_core::crypto::AccountId32`.
    pub origin_hotkey: AccountId32,
    /// The field `destination_hotkey`, of type `sp_core::crypto::AccountId32`.
    pub destination_hotkey: AccountId32,
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `amount`, of type `subtensor_runtime_common::currency::GammaBalance`.
    pub amount: GammaBalance,
}

const _: () = assert!(
    size_of::<Arguments>() == 80,
    "`BittensorMetalNodeSubtensorSubtensorModuleMoveGammaArguments` is 80 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleMoveGammaArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 76;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        rest = self.origin_hotkey.encode_into(rest)?;
        rest = self.destination_hotkey.encode_into(rest)?;
        rest = self.netuid.encode_into(rest)?;
        rest = self.amount.encode_into(rest)?;
        Ok(rest)
    }
}
