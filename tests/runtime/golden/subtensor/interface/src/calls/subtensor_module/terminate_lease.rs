//! The call `SubtensorModule::terminate_lease`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::terminate_lease` in its pallet.
pub const CALL_INDEX: u8 = 111;

/// The layout of the arguments of the call `SubtensorModule::terminate_lease`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `lease_id`, of type `u32`.
    pub lease_id: u32,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
}

const _: () = assert!(
    size_of::<Arguments>() == 36,
    "`BittensorMetalNodeSubtensorSubtensorModuleTerminateLeaseArguments` is 36 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleTerminateLeaseArguments` is aligned to 4"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 38;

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
        let (lease_id_wire, after_lease_id) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *lease_id_wire = self.lease_id.to_wire();
        rest = after_lease_id;
        rest = self.hotkey.encode_into(rest)?;
        Ok(rest)
    }
}
