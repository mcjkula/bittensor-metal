//! The call `AdminUtils::sudo_set_subnet_limit`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_subnet_limit` in its pallet.
pub const CALL_INDEX: u8 = 37;

/// The layout of the arguments of the call `AdminUtils::sudo_set_subnet_limit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `max_subnets`, of type `u16`.
    pub max_subnets: u16,
}

const _: () = assert!(
    size_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetLimitArguments` is 2 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetLimitArguments` is aligned to 2"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 4;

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
        let (max_subnets_wire, after_max_subnets) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *max_subnets_wire = self.max_subnets.to_wire();
        rest = after_max_subnets;
        Ok(rest)
    }
}
