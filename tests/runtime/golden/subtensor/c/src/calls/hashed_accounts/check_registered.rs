//! The C export of the call `HashedAccounts::check_registered`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::hashed_accounts::check_registered;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror};
use crate::registry::subtensor_hashed::registration_descriptor::RegistrationDescriptor;
use crate::status;

/// The C layout of the input of the arguments of the call `HashedAccounts::check_registered`
/// (`BittensorMetalNodeSubtensorHashedAccountsCheckRegisteredArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `descriptor`, of type `subtensor_hashed::RegistrationDescriptor`.
    descriptor: RegistrationDescriptor,
}

const _: () = assert!(
    size_of::<Arguments>() == 67,
    "`BittensorMetalNodeSubtensorHashedAccountsCheckRegisteredArguments` is 67 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorHashedAccountsCheckRegisteredArguments` is aligned to 1"
);

impl Mirror for Arguments {
    type Native<'call> = check_registered::Arguments;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let descriptor = unsafe { self.descriptor.native(lent) }?;
        Ok(check_registered::Arguments { descriptor })
    }
}

/// Writes the encoded call `HashedAccounts::check_registered` to `output`, and the length of
/// the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_hashed_accounts_check_registered_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
