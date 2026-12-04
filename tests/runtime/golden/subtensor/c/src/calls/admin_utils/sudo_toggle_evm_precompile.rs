//! The C export of the call `AdminUtils::sudo_toggle_evm_precompile`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::admin_utils::sudo_toggle_evm_precompile;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::Mirror;
use crate::registry::pallet_admin_utils::pallet::precompile_enum::PrecompileEnum;
use crate::status;

/// The C layout of the input of the arguments of the call
/// `AdminUtils::sudo_toggle_evm_precompile`.
///
/// C type: `BittensorMetalNodeSubtensorAdminUtilsSudoToggleEvmPrecompileArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `precompile_id`, of type `pallet_admin_utils::pallet::PrecompileEnum`.
    precompile_id: PrecompileEnum,
    /// The field `enabled`, of type `bool`.
    enabled: u8,
}

const _: () = assert!(
    size_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoToggleEvmPrecompileArguments` is 2 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoToggleEvmPrecompileArguments` is aligned to 1"
);

impl Mirror for Arguments {
    type Native<'call> = sudo_toggle_evm_precompile::Arguments;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let precompile_id = unsafe { self.precompile_id.native(lent) }?;
        let enabled = self.enabled;
        let _: bool = runtime_interface::input::check_bool(enabled)?;
        Ok(sudo_toggle_evm_precompile::Arguments { precompile_id, enabled })
    }
}

/// Writes the encoded call `AdminUtils::sudo_toggle_evm_precompile` to `output`, and the length
/// of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_admin_utils_sudo_toggle_evm_precompile_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { crate::input::encode(arguments, output, output_written) })
}
