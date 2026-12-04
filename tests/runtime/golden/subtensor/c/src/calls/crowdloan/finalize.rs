//! The C export of the call `Crowdloan::finalize`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::crowdloan::finalize;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror};
use crate::status;

/// The C layout of the input of the arguments of the call `Crowdloan::finalize`
/// (`BittensorMetalNodeSubtensorCrowdloanFinalizeArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `crowdloan_id`, of type `Compact<u32>`.
    crowdloan_id: u32,
}

const _: () = assert!(
    size_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorCrowdloanFinalizeArguments` is 4 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorCrowdloanFinalizeArguments` is aligned to 4"
);

impl Mirror for Arguments {
    type Native<'call> = finalize::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let crowdloan_id = self.crowdloan_id;
        Ok(finalize::Arguments { crowdloan_id })
    }
}

/// Writes the encoded call `Crowdloan::finalize` to `output`, and the length of the encoding to
/// `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_crowdloan_finalize_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
