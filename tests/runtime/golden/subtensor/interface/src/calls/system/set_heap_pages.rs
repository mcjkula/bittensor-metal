//! The call `System::set_heap_pages`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `System` in the runtime.
pub const PALLET_INDEX: u8 = 0;

/// The index of the call `System::set_heap_pages` in its pallet.
pub const CALL_INDEX: u8 = 1;

/// The layout of the arguments of the call `System::set_heap_pages`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `pages`, of type `u64`.
    pub pages: u64,
}

const _: () = assert!(
    size_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSystemSetHeapPagesArguments` is 8 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSystemSetHeapPagesArguments` is aligned to 8"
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
        let (pages_wire, after_pages) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *pages_wire = self.pages.to_wire();
        rest = after_pages;
        Ok(rest)
    }
}
