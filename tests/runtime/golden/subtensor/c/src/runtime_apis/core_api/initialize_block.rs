//! The runtime API method `Core::initialize_block`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_runtime::extrinsic_inclusion_mode;
use runtime_interface::runtime_apis::core_api::initialize_block;

use crate::input::{self, Mirror};
use crate::registry::sp_runtime::generic::header::Header;
use crate::{decode, status};

/// The C layout of the input of `Core::initialize_block`
/// (`BittensorMetalNodeSubtensorCoreInitializeBlockInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `header`, of type `sp_runtime::generic::header::Header`.
    header: Header,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 120 } else { 108 },
    "`BittensorMetalNodeSubtensorCoreInitializeBlockInput` is 120 bytes where a pointer is 8, and 108 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorCoreInitializeBlockInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = initialize_block::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let header = unsafe { self.header.native(lent) }?;
        Ok(initialize_block::Input { header })
    }
}

/// Writes the encoded inputs of `Core::initialize_block` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_core_initialize_block_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// The header's `BittensorMetalNodeSubtensorSpRuntimeExtrinsicInclusionMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ExtrinsicInclusionMode {
    /// The SCALE index of the decoded variant.
    pub kind: extrinsic_inclusion_mode::ExtrinsicInclusionMode,
}

const _: () = assert!(
    size_of::<ExtrinsicInclusionMode>() == 1 && align_of::<ExtrinsicInclusionMode>() == 1,
    "one C tag byte"
);

/// Decodes the entire SCALE encoding of the `Core::initialize_block` result.
///
/// # Safety
///
/// The non-null, nonempty input is readable and remains stable. A non-null destination holds
/// one writable value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_core_initialize_block_decode(
    encoded: Slice,
    output_value: Option<NonNull<ExtrinsicInclusionMode>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the variant.
///
/// # Safety
///
/// The caller lends the input and writable destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<ExtrinsicInclusionMode>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            initialize_block::decode(input).map(|kind| ExtrinsicInclusionMode { kind })
        })
    }
}
