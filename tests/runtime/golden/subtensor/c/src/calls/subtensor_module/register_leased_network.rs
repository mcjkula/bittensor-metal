//! The C export of the call `SubtensorModule::register_leased_network`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::register_leased_network;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_arithmetic::per_things::percent::Percent;

use crate::input::{self, Mirror, Optional};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::register_leased_network`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleRegisterLeasedNetworkArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `emissions_share`, of type `sp_arithmetic::per_things::Percent`.
    emissions_share: Percent,
    /// The field `end_block`, of type `Option`.
    end_block: Optional<u32>,
}

const _: () = assert!(
    size_of::<Arguments>() == 12,
    "`BittensorMetalNodeSubtensorSubtensorModuleRegisterLeasedNetworkArguments` is 12 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleRegisterLeasedNetworkArguments` is aligned to 4"
);

impl Mirror for Arguments {
    type Native<'call> = register_leased_network::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let emissions_share = self.emissions_share;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let end_block = unsafe { self.end_block.get() }?.copied();
        Ok(register_leased_network::Arguments { emissions_share, end_block })
    }
}

/// Writes the encoded call `SubtensorModule::register_leased_network` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_register_leased_network_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
