//! The C export of the call `Contracts::migrate`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::contracts::migrate;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror};
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::status;

/// The C layout of the input of the arguments of the call `Contracts::migrate`
/// (`BittensorMetalNodeSubtensorContractsMigrateArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `weight_limit`, of type `sp_weights::weight_v2::Weight`.
    weight_limit: Weight,
}

const _: () = assert!(
    size_of::<Arguments>() == 16,
    "`BittensorMetalNodeSubtensorContractsMigrateArguments` is 16 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorContractsMigrateArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = migrate::Arguments;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let weight_limit = unsafe { self.weight_limit.native(lent) }?;
        Ok(migrate::Arguments { weight_limit })
    }
}

/// Writes the encoded call `Contracts::migrate` to `output`, and the length of the encoding to
/// `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_contracts_migrate_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
