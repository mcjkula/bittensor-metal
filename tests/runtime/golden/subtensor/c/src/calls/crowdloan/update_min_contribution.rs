//! The C export of the call `Crowdloan::update_min_contribution`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::crowdloan::update_min_contribution;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::input::{self, Mirror};
use crate::status;

/// The C layout of the input of the arguments of the call `Crowdloan::update_min_contribution`.
///
/// C type: `BittensorMetalNodeSubtensorCrowdloanUpdateMinContributionArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `crowdloan_id`, of type `Compact<u32>`.
    crowdloan_id: u32,
    /// The field `new_min_contribution`, of type
    /// `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    new_min_contribution: TaoBalance,
}

const _: () = assert!(
    size_of::<Arguments>() == 16,
    "`BittensorMetalNodeSubtensorCrowdloanUpdateMinContributionArguments` is 16 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorCrowdloanUpdateMinContributionArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = update_min_contribution::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let crowdloan_id = self.crowdloan_id;
        let new_min_contribution = self.new_min_contribution;
        Ok(update_min_contribution::Arguments { crowdloan_id, new_min_contribution })
    }
}

/// Writes the encoded call `Crowdloan::update_min_contribution` to `output`, and the length of
/// the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_crowdloan_update_min_contribution_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
