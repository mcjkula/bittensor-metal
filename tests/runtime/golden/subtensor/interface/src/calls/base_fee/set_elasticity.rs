//! The call `BaseFee::set_elasticity`.

use scale::output::EncodeError;

use crate::registry::sp_arithmetic::per_things::permill::Permill;

/// The index of the pallet `BaseFee` in the runtime.
pub const PALLET_INDEX: u8 = 25;

/// The index of the call `BaseFee::set_elasticity` in its pallet.
pub const CALL_INDEX: u8 = 1;

/// The layout of the arguments of the call `BaseFee::set_elasticity`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `elasticity`, of type `sp_arithmetic::per_things::Permill`.
    pub elasticity: Permill,
}

const _: () = assert!(
    size_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorBaseFeeSetElasticityArguments` is 4 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorBaseFeeSetElasticityArguments` is aligned to 4"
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
        rest = self.elasticity.encode_into(rest)?;
        Ok(rest)
    }
}
