//! The runtime API method `BabeApi::submit_report_equivocation_unsigned_extrinsic`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::runtime_apis::babe_api::submit_report_equivocation_unsigned_extrinsic;

use crate::input::{self, Mirror};
use crate::registry::sp_consensus_babe::opaque_key_ownership_proof::OpaqueKeyOwnershipProof;
use crate::registry::sp_consensus_slots::equivocation_proof::EquivocationProof;
use crate::{decode, status};

/// The C layout of the input of `BabeApi::submit_report_equivocation_unsigned_extrinsic`.
///
/// C type: `BittensorMetalNodeSubtensorBabeApiSubmitReportEquivocationUnsignedExtrinsicInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `equivocation_proof`, of type `sp_consensus_slots::EquivocationProof`.
    equivocation_proof: EquivocationProof,
    /// The field `key_owner_proof`, of type `sp_consensus_babe::OpaqueKeyOwnershipProof`.
    key_owner_proof: OpaqueKeyOwnershipProof,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 296 } else { 264 },
    "`BittensorMetalNodeSubtensorBabeApiSubmitReportEquivocationUnsignedExtrinsicInput` is 296 bytes where a pointer is 8, and 264 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == 8,
    "`BittensorMetalNodeSubtensorBabeApiSubmitReportEquivocationUnsignedExtrinsicInput` is aligned to 8"
);

impl Mirror for Input {
    type Native<'call> = submit_report_equivocation_unsigned_extrinsic::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let equivocation_proof = unsafe { self.equivocation_proof.native(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let key_owner_proof = unsafe { self.key_owner_proof.native(lent) }?;
        Ok(submit_report_equivocation_unsigned_extrinsic::Input {
            equivocation_proof,
            key_owner_proof,
        })
    }
}

/// Writes the encoded inputs of `BabeApi::submit_report_equivocation_unsigned_extrinsic` to
/// `output`, and the length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_babe_api_submit_report_equivocation_unsigned_extrinsic_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the result of `BabeApi::submit_report_equivocation_unsigned_extrinsic`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_babe_api_submit_report_equivocation_unsigned_extrinsic_decode(
    encoded: Slice,
    output_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the value.
///
/// # Safety
///
/// The caller guarantees the encoded bytes and destination.
unsafe fn decode_output(encoded: Slice, output_value: Option<NonNull<u8>>) -> Result<(), Status> {
    // SAFETY: the caller guarantees the encoded bytes and destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            submit_report_equivocation_unsigned_extrinsic::decode(input)
                .map(|value| u8::from(value.is_some()))
        })
    }
}
