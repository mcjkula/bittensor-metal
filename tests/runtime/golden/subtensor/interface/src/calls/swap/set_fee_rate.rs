//! The call `Swap::set_fee_rate`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `Swap` in the runtime.
pub const PALLET_INDEX: u8 = 28;

/// The index of the call `Swap::set_fee_rate` in its pallet.
pub const CALL_INDEX: u8 = 0;

/// The layout of the arguments of the call `Swap::set_fee_rate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `rate`, of type `u16`.
    pub rate: u16,
}

const _: () = assert!(
    size_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorSwapSetFeeRateArguments` is 4 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorSwapSetFeeRateArguments` is aligned to 2"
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
        rest = self.netuid.encode_into(rest)?;
        let (rate_wire, after_rate) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *rate_wire = self.rate.to_wire();
        rest = after_rate;
        Ok(rest)
    }
}
