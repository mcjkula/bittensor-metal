//! The call `AdminUtils::sudo_set_tao_flow_cutoff`.

use scale::output::EncodeError;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_tao_flow_cutoff` in its pallet.
pub const CALL_INDEX: u8 = 81;

/// The layout of the field `flow_cutoff` of the arguments of the call
/// `AdminUtils::sudo_set_tao_flow_cutoff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ArgumentsFlowCutoff {
    /// The field `bits`, of type `i128`.
    pub bits: [u8; Self::BITS_BYTES],
}

const _: () = assert!(
    size_of::<ArgumentsFlowCutoff>() == 16,
    "the C struct of the field `flow_cutoff` of the arguments of the call `AdminUtils::sudo_set_tao_flow_cutoff` is 16 bytes"
);
const _: () = assert!(
    align_of::<ArgumentsFlowCutoff>() == 1,
    "the C struct of the field `flow_cutoff` of the arguments of the call `AdminUtils::sudo_set_tao_flow_cutoff` is aligned to 1"
);

impl ArgumentsFlowCutoff {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// The elements of the field `bits`.
    pub const BITS_BYTES: usize = 16;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (bits_wire, after_bits) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *bits_wire = self.bits;
        rest = after_bits;
        Ok(rest)
    }
}

/// The layout of the arguments of the call `AdminUtils::sudo_set_tao_flow_cutoff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `flow_cutoff`, of type `substrate_fixed::FixedI128`.
    pub flow_cutoff: ArgumentsFlowCutoff,
}

const _: () = assert!(
    size_of::<Arguments>() == 16,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetTaoFlowCutoffArguments` is 16 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetTaoFlowCutoffArguments` is aligned to 1"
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
        rest = self.flow_cutoff.encode_into(rest)?;
        Ok(rest)
    }
}
