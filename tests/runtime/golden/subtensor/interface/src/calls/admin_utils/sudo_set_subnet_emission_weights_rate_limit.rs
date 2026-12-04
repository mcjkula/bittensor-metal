//! The call `AdminUtils::sudo_set_subnet_emission_weights_rate_limit`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_subnet_emission_weights_rate_limit` in its
/// pallet.
pub const CALL_INDEX: u8 = 131;

/// The layout of the arguments of the call
/// `AdminUtils::sudo_set_subnet_emission_weights_rate_limit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `rate_limit`, of type `u64`.
    pub rate_limit: u64,
}

const _: () = assert!(
    size_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsRateLimitArguments` is 8 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetSubnetEmissionWeightsRateLimitArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 10;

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
        let (rate_limit_wire, after_rate_limit) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *rate_limit_wire = self.rate_limit.to_wire();
        rest = after_rate_limit;
        Ok(rest)
    }
}
