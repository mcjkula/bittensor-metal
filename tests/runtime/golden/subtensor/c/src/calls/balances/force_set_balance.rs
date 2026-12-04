//! The C export of the call `Balances::force_set_balance`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::balances::force_set_balance;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::input::{self, Mirror};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::status;

/// The C layout of the input of the arguments of the call `Balances::force_set_balance`
/// (`BittensorMetalNodeSubtensorBalancesForceSetBalanceArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `who`, of type `sp_runtime::multiaddress::MultiAddress`.
    who: MultiAddress,
    /// The field `new_free`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    new_free: TaoBalance,
}

const _: () = assert!(
    size_of::<Arguments>() == 48,
    "`BittensorMetalNodeSubtensorBalancesForceSetBalanceArguments` is 48 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorBalancesForceSetBalanceArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = force_set_balance::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let who = unsafe { self.who.native(lent) }?;
        let new_free = self.new_free;
        Ok(force_set_balance::Arguments { who, new_free })
    }
}

/// Writes the encoded call `Balances::force_set_balance` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_balances_force_set_balance_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
