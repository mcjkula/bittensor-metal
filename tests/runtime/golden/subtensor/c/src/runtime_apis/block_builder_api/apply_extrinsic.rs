//! The runtime API method `BlockBuilder::apply_extrinsic`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::runtime_apis::block_builder_api::apply_extrinsic;

use crate::input::{self, Mirror};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::registry::variants::block_builder_apply_extrinsic::ResultKindRecord;
use crate::{decode, status};

/// The C layout of the input of `BlockBuilder::apply_extrinsic`
/// (`BittensorMetalNodeSubtensorBlockBuilderApplyExtrinsicInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `extrinsic`, of type
    /// `fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic`.
    extrinsic: UncheckedExtrinsic,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 16 } else { 8 },
    "`BittensorMetalNodeSubtensorBlockBuilderApplyExtrinsicInput` is 16 bytes where a pointer is 8, and 8 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorBlockBuilderApplyExtrinsicInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = apply_extrinsic::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let extrinsic = unsafe { self.extrinsic.native(lent) }?;
        Ok(apply_extrinsic::Input { extrinsic })
    }
}

/// Writes the encoded inputs of `BlockBuilder::apply_extrinsic` to `output`, and the length of
/// the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_block_builder_apply_extrinsic_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `BlockBuilder::apply_extrinsic`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_block_builder_apply_extrinsic_decode(
    encoded: Slice,
    output_value: Option<NonNull<ResultKindRecord>>,
) -> Status {
    // SAFETY: the caller lends the bytes and the writable result.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the result.
///
/// # Safety
///
/// The caller lends the bytes and writable result.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<ResultKindRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            apply_extrinsic::decode(input).map(ResultKindRecord::from)
        })
    }
}
