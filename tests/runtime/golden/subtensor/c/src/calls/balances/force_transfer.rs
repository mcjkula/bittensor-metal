//! The C export of the call `Balances::force_transfer`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::balances::force_transfer;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::input::{self, Mirror};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::status;

/// The C layout of the input of the arguments of the call `Balances::force_transfer`
/// (`BittensorMetalNodeSubtensorBalancesForceTransferArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `source`, of type `sp_runtime::multiaddress::MultiAddress`.
    source: MultiAddress,
    /// The field `dest`, of type `sp_runtime::multiaddress::MultiAddress`.
    destination: MultiAddress,
    /// The field `value`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    value: TaoBalance,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 88 } else { 80 },
    "`BittensorMetalNodeSubtensorBalancesForceTransferArguments` is 88 bytes where a pointer is 8, and 80 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorBalancesForceTransferArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = force_transfer::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let source = unsafe { self.source.native(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let destination = unsafe { self.destination.native(lent) }?;
        let value = self.value;
        Ok(force_transfer::Arguments { source, destination, value })
    }
}

/// Writes the encoded call `Balances::force_transfer` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_balances_force_transfer_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
