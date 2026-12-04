//! The C export of the call `Balances::transfer_all`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::balances::transfer_all;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::Mirror;
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::status;

/// The C layout of the input of the arguments of the call `Balances::transfer_all`
/// (`BittensorMetalNodeSubtensorBalancesTransferAllArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `dest`, of type `sp_runtime::multiaddress::MultiAddress`.
    destination: MultiAddress,
    /// The field `keep_alive`, of type `bool`.
    keep_alive: u8,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 48 } else { 40 },
    "`BittensorMetalNodeSubtensorBalancesTransferAllArguments` is 48 bytes where a pointer is 8, and 40 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorBalancesTransferAllArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = transfer_all::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let destination = unsafe { self.destination.native(lent) }?;
        let keep_alive = self.keep_alive;
        let _: bool = runtime_interface::input::check_bool(keep_alive)?;
        Ok(transfer_all::Arguments { destination, keep_alive })
    }
}

/// Writes the encoded call `Balances::transfer_all` to `output`, and the length of the encoding
/// to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_balances_transfer_all_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { crate::input::encode(arguments, output, output_written) })
}
