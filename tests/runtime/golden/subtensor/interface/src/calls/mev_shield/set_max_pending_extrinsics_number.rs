//! The call `MevShield::set_max_pending_extrinsics_number`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `MevShield` in the runtime.
pub const PALLET_INDEX: u8 = 30;

/// The index of the call `MevShield::set_max_pending_extrinsics_number` in its pallet.
pub const CALL_INDEX: u8 = 3;

/// The layout of the arguments of the call `MevShield::set_max_pending_extrinsics_number`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `value`, of type `u32`.
    pub value: u32,
}

const _: () = assert!(
    size_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorMevShieldSetMaxPendingExtrinsicsNumberArguments` is 4 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorMevShieldSetMaxPendingExtrinsicsNumberArguments` is aligned to 4"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 6;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        let (value_wire, after_value) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *value_wire = self.value.to_wire();
        rest = after_value;
        Ok(rest)
    }
}
