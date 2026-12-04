//! The call `SubtensorModule::swap_basket`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::swap_basket` in its pallet.
pub const CALL_INDEX: u8 = 150;

/// The layout of the arguments of the call `SubtensorModule::swap_basket`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `origin_netuid`, of type `subtensor_runtime_common::NetUid`.
    pub origin_netuid: NetUid,
    /// The field `destination_netuid`, of type `subtensor_runtime_common::NetUid`.
    pub destination_netuid: NetUid,
    /// The field `amount`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub amount: AlphaBalance,
    /// The field `min_amount_out`, of type `u64`.
    pub min_amount_out: u64,
}

const _: () = assert!(
    size_of::<Arguments>() == 56,
    "`BittensorMetalNodeSubtensorSubtensorModuleSwapBasketArguments` is 56 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleSwapBasketArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 54;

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
        rest = self.hotkey.encode_into(rest)?;
        rest = self.origin_netuid.encode_into(rest)?;
        rest = self.destination_netuid.encode_into(rest)?;
        rest = self.amount.encode_into(rest)?;
        let (min_amount_out_wire, after_min_amount_out) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *min_amount_out_wire = self.min_amount_out.to_wire();
        rest = after_min_amount_out;
        Ok(rest)
    }
}
