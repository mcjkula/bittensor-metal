//! The C export of the call `MevShield::submit_encrypted`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::mev_shield::submit_encrypted;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call `MevShield::submit_encrypted`
/// (`BittensorMetalNodeSubtensorMevShieldSubmitEncryptedArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `ciphertext`, of type `bounded_collections::bounded_vec::BoundedVec`.
    ciphertext: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 16 } else { 8 },
    "`BittensorMetalNodeSubtensorMevShieldSubmitEncryptedArguments` is 16 bytes where a pointer is 8, and 8 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorMevShieldSubmitEncryptedArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = submit_encrypted::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let ciphertext = unsafe { self.ciphertext.view(lent) }?;
        Ok(submit_encrypted::Arguments { ciphertext })
    }
}

/// Writes the encoded call `MevShield::submit_encrypted` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_mev_shield_submit_encrypted_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
