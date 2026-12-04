//! The call `SubtensorModule::swap_coldkey`.

use scale::output::EncodeError;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::swap_coldkey` in its pallet.
pub const CALL_INDEX: u8 = 71;

/// The layout of the arguments of the call `SubtensorModule::swap_coldkey`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `old_coldkey`, of type `sp_core::crypto::AccountId32`.
    pub old_coldkey: AccountId32,
    /// The field `new_coldkey`, of type `sp_core::crypto::AccountId32`.
    pub new_coldkey: AccountId32,
    /// The field `swap_cost`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub swap_cost: TaoBalance,
}

const _: () = assert!(
    size_of::<Arguments>() == 72,
    "`BittensorMetalNodeSubtensorSubtensorModuleSwapColdkeyArguments` is 72 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleSwapColdkeyArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 74;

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
        rest = self.old_coldkey.encode_into(rest)?;
        rest = self.new_coldkey.encode_into(rest)?;
        rest = self.swap_cost.encode_into(rest)?;
        Ok(rest)
    }
}
