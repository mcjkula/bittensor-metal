//! The call `LimitOrders::prune_linked_output`.

use scale::output::EncodeError;

use crate::registry::primitive_types::h256;

/// The index of the pallet `LimitOrders` in the runtime.
pub const PALLET_INDEX: u8 = 32;

/// The index of the call `LimitOrders::prune_linked_output` in its pallet.
pub const CALL_INDEX: u8 = 4;

/// The layout of the arguments of the call `LimitOrders::prune_linked_output`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `order_id`, of type `primitive_types::H256`.
    pub order_id: h256::H256,
}

const _: () = assert!(
    size_of::<Arguments>() == 32,
    "`BittensorMetalNodeSubtensorLimitOrdersPruneLinkedOutputArguments` is 32 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorLimitOrdersPruneLinkedOutputArguments` is aligned to 1"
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
        rest = self.order_id.encode_into(rest)?;
        Ok(rest)
    }
}
