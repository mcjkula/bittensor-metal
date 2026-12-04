//! The C export of the call `Balances::force_adjust_total_issuance`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::balances::force_adjust_total_issuance;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::input::{self, Mirror};
use crate::registry::pallet_balances::adjustment_direction::AdjustmentDirection;
use crate::status;

/// The C layout of the input of the arguments of the call
/// `Balances::force_adjust_total_issuance`.
///
/// C type: `BittensorMetalNodeSubtensorBalancesForceAdjustTotalIssuanceArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `direction`, of type `pallet_balances::types::AdjustmentDirection`.
    direction: AdjustmentDirection,
    /// The field `delta`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    delta: TaoBalance,
}

const _: () = assert!(
    size_of::<Arguments>() == 16,
    "`BittensorMetalNodeSubtensorBalancesForceAdjustTotalIssuanceArguments` is 16 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorBalancesForceAdjustTotalIssuanceArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = force_adjust_total_issuance::Arguments;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let direction = unsafe { self.direction.native(lent) }?;
        let delta = self.delta;
        Ok(force_adjust_total_issuance::Arguments { direction, delta })
    }
}

/// Writes the encoded call `Balances::force_adjust_total_issuance` to `output`, and the length
/// of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_balances_force_adjust_total_issuance_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
