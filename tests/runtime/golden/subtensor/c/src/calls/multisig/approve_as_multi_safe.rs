//! The C export of the call `Multisig::approve_as_multi_safe`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::multisig::approve_as_multi_safe;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_multisig::timepoint::Timepoint;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::input::{self, Mirror, Optional, Sequence};
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::status;

/// The C layout of the input of the arguments of the call `Multisig::approve_as_multi_safe`
/// (`BittensorMetalNodeSubtensorMultisigApproveAsMultiSafeArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `threshold`, of type `u16`.
    threshold: u16,
    /// The field `other_signatories`, of type `Vec<sp_core::crypto::AccountId32>`.
    other_signatories: Sequence<AccountId32>,
    /// The field `maybe_timepoint`, of type `Option`.
    maybe_timepoint: Optional<Timepoint>,
    /// The field `call_hash`, of type `[u8; 32]`.
    call_hash: [u8; 32],
    /// The field `max_weight`, of type `sp_weights::weight_v2::Weight`.
    max_weight: Weight,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 88 } else { 72 },
    "`BittensorMetalNodeSubtensorMultisigApproveAsMultiSafeArguments` is 88 bytes where a pointer is 8, and 72 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorMultisigApproveAsMultiSafeArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = approve_as_multi_safe::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let threshold = self.threshold;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let other_signatories = unsafe { self.other_signatories.view(lent) }?;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let maybe_timepoint = unsafe { self.maybe_timepoint.get() }?.copied();
        let call_hash = self.call_hash;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let max_weight = unsafe { self.max_weight.native(lent) }?;
        Ok(approve_as_multi_safe::Arguments {
            threshold,
            other_signatories,
            maybe_timepoint,
            call_hash,
            max_weight,
        })
    }
}

/// Writes the encoded call `Multisig::approve_as_multi_safe` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_multisig_approve_as_multi_safe_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
