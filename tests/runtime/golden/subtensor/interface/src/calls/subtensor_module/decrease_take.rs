//! The call `SubtensorModule::decrease_take`.

use scale::output::EncodeError;

use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::decrease_take` in its pallet.
pub const CALL_INDEX: u8 = 65;

/// The layout of the arguments of the call `SubtensorModule::decrease_take`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `take`, of type `sp_arithmetic::per_things::PerU16`.
    pub take: PerU16,
}

const _: () = assert!(
    size_of::<Arguments>() == 34,
    "`BittensorMetalNodeSubtensorSubtensorModuleDecreaseTakeArguments` is 34 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleDecreaseTakeArguments` is aligned to 2"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 36;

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
        rest = self.take.encode_into(rest)?;
        Ok(rest)
    }
}
