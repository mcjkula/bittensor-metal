//! The call `SubtensorModule::announce_coldkey_swap`.

use scale::output::EncodeError;

use crate::registry::primitive_types::h256;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::announce_coldkey_swap` in its pallet.
pub const CALL_INDEX: u8 = 125;

/// The layout of the arguments of the call `SubtensorModule::announce_coldkey_swap`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `new_coldkey_hash`, of type `primitive_types::H256`.
    pub new_coldkey_hash: h256::H256,
}

const _: () = assert!(
    size_of::<Arguments>() == 32,
    "`BittensorMetalNodeSubtensorSubtensorModuleAnnounceColdkeySwapArguments` is 32 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorModuleAnnounceColdkeySwapArguments` is aligned to 1"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 34;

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
        rest = self.new_coldkey_hash.encode_into(rest)?;
        Ok(rest)
    }
}
