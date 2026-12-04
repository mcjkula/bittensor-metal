//! The call `AdminUtils::sudo_set_tao_flow_smoothing_factor`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_tao_flow_smoothing_factor` in its pallet.
pub const CALL_INDEX: u8 = 83;

/// The layout of the arguments of the call `AdminUtils::sudo_set_tao_flow_smoothing_factor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `smoothing_factor`, of type `u64`.
    pub smoothing_factor: u64,
}

const _: () = assert!(
    size_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetTaoFlowSmoothingFactorArguments` is 8 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetTaoFlowSmoothingFactorArguments` is aligned to 8"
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
        let (smoothing_factor_wire, after_smoothing_factor) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *smoothing_factor_wire = self.smoothing_factor.to_wire();
        rest = after_smoothing_factor;
        Ok(rest)
    }
}
