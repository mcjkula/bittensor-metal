//! The C export of the call `Multisig::poke_deposit_safe`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::multisig::poke_deposit_safe;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call `Multisig::poke_deposit_safe`
/// (`BittensorMetalNodeSubtensorMultisigPokeDepositSafeArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `threshold`, of type `u16`.
    threshold: u16,
    /// The field `other_signatories`, of type `Vec<sp_core::crypto::AccountId32>`.
    other_signatories: Sequence<AccountId32>,
    /// The field `call_hash`, of type `[u8; 32]`.
    call_hash: [u8; 32],
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 56 } else { 44 },
    "`BittensorMetalNodeSubtensorMultisigPokeDepositSafeArguments` is 56 bytes where a pointer is 8, and 44 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorMultisigPokeDepositSafeArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = poke_deposit_safe::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let threshold = self.threshold;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let other_signatories = unsafe { self.other_signatories.view(lent) }?;
        let call_hash = self.call_hash;
        Ok(poke_deposit_safe::Arguments { threshold, other_signatories, call_hash })
    }
}

/// Writes the encoded call `Multisig::poke_deposit_safe` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_multisig_poke_deposit_safe_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
