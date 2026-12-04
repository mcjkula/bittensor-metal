//! The C export of the call `HashedAccounts::register`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::hashed_accounts::register;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror};
use crate::registry::subtensor_hashed::registration_descriptor::RegistrationDescriptor;
use crate::status;

/// The C layout of the input of the arguments of the call `HashedAccounts::register`
/// (`BittensorMetalNodeSubtensorHashedAccountsRegisterArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `descriptor`, of type `subtensor_hashed::RegistrationDescriptor`.
    descriptor: RegistrationDescriptor,
}

const _: () = assert!(
    size_of::<Arguments>() == 67,
    "`BittensorMetalNodeSubtensorHashedAccountsRegisterArguments` is 67 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorHashedAccountsRegisterArguments` is aligned to 1"
);

impl Mirror for Arguments {
    type Native<'call> = register::Arguments;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let descriptor = unsafe { self.descriptor.native(lent) }?;
        Ok(register::Arguments { descriptor })
    }
}

/// Writes the encoded call `HashedAccounts::register` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_hashed_accounts_register_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
