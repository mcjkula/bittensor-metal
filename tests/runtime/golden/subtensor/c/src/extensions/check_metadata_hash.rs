//! The transaction extension `CheckMetadataHash`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::extensions::check_metadata_hash;
use runtime_interface::input::{EncodeError, Exclusive};

use crate::extensions::{self, EncodeExtension};
use crate::input::{Mirror as _, Optional};
use crate::registry::frame_metadata_hash_extension::check_metadata_hash::CheckMetadataHash;
use crate::status;

/// The C layout of the input of `CheckMetadataHash`
/// (`BittensorMetalNodeSubtensorExtrinsicCheckMetadataHashInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `value`, of type `frame_metadata_hash_extension::CheckMetadataHash`.
    value: CheckMetadataHash,
    /// The field `implicit`, of type `Option`.
    implicit: Optional<[u8; 32]>,
}

const _: () = assert!(
    size_of::<Input>() == 34,
    "`BittensorMetalNodeSubtensorExtrinsicCheckMetadataHashInput` is 34 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 1,
    "`BittensorMetalNodeSubtensorExtrinsicCheckMetadataHashInput` is aligned to 1"
);

impl EncodeExtension<1, 33> for Input {
    unsafe fn encode(
        &self,
        value_output: &mut [u8; 1],
        implicit_output: &mut [u8; 33],
    ) -> Result<[usize; 2], EncodeError> {
        let lent = &mut Exclusive;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let value = unsafe { self.value.native(lent) }?;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let implicit = unsafe { self.implicit.get() }?.copied();
        let input = check_metadata_hash::Input { value, implicit };
        input.encode(value_output, implicit_output)
    }
}

impl Input {
    /// Encodes only the explicit value.
    ///
    /// # Safety
    /// The caller initializes the explicit value and lends every object it references.
    pub(crate) unsafe fn encode_value(
        input: *const Self,
        output: &mut [u8; 1],
    ) -> Result<usize, EncodeError> {
        let lent = &mut Exclusive;
        // SAFETY: the caller initializes and lends the selected value.
        let field = unsafe { &raw const (*input).value };
        // SAFETY: the selected C field is initialized and may be unaligned.
        let raw = unsafe { field.read_unaligned() };
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let value = unsafe { raw.native(lent) }?;
        check_metadata_hash::Input::encode_value(value, output)
    }
    /// Encodes only the implicit value.
    ///
    /// # Safety
    /// The caller initializes the implicit value and lends every object it references.
    pub(crate) unsafe fn encode_implicit(
        input: *const Self,
        output: &mut [u8; 33],
    ) -> Result<usize, EncodeError> {
        // SAFETY: the caller initializes and lends the selected value.
        let field = unsafe { &raw const (*input).implicit };
        // SAFETY: the selected C field is initialized and may be unaligned.
        let raw = unsafe { field.read_unaligned() };
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let implicit = unsafe { raw.get() }?.copied();
        check_metadata_hash::Input::encode_implicit(implicit.as_ref(), output)
    }
}

/// Encodes the values of `CheckMetadataHash` and reports both lengths. Returns the lengths on
/// insufficient capacity.
///
/// # Safety
///
/// The input, when non-null, is readable as one `Input` with its selected fields initialized.
/// Each non-null output is writable for its length, each non-null length pointer is writable
/// for one `usize`, and no other access takes place during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extension_check_metadata_hash_encode(
    inputs: Option<NonNull<Input>>,
    output_value: MutSlice,
    output_value_written: Option<NonNull<usize>>,
    output_implicit: MutSlice,
    output_implicit_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller lends all five buffers under the function contract.
    status::from_result(unsafe {
        extensions::encode_typed::<1, 33, _>(
            inputs,
            &[output_value, output_implicit],
            [output_value_written, output_implicit_written],
        )
    })
}
