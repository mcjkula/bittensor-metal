//! The call `AdminUtils::sudo_set_subnet_moving_alpha`.

use scale::output::EncodeError;

use crate::registry::substrate_fixed::fixed_i128::FixedI128;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_subnet_moving_alpha` in its pallet.
pub const CALL_INDEX: u8 = 63;

/// The layout of the arguments of the call `AdminUtils::sudo_set_subnet_moving_alpha`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `alpha`, of type `substrate_fixed::FixedI128`.
    pub alpha: FixedI128,
}

const _: () = assert!(
    size_of::<Arguments>() == 16,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetMovingAlphaArguments` is 16 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetMovingAlphaArguments` is aligned to 1"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 18;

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
        rest = self.alpha.encode_into(rest)?;
        Ok(rest)
    }
}
