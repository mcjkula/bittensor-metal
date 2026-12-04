//! The call `AdminUtils::sudo_set_emission_bar_rank`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_emission_bar_rank` in its pallet.
pub const CALL_INDEX: u8 = 102;

/// The layout of the arguments of the call `AdminUtils::sudo_set_emission_bar_rank`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `rank`, of type `u16`.
    pub rank: u16,
}

const _: () = assert!(
    size_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetEmissionBarRankArguments` is 2 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetEmissionBarRankArguments` is aligned to 2"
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
        let (rank_wire, after_rank) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *rank_wire = self.rank.to_wire();
        rest = after_rank;
        Ok(rest)
    }
}
