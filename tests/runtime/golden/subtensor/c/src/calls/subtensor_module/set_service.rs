//! The C export of the call `SubtensorModule::set_service`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::set_service;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call `SubtensorModule::set_service`
/// (`BittensorMetalNodeSubtensorSubtensorModuleSetServiceArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `url`, of type `bounded_collections::bounded_vec::BoundedVec`.
    url: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 56 } else { 44 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSetServiceArguments` is 56 bytes where a pointer is 8, and 44 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSetServiceArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = set_service::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        let hotkey = self.hotkey;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let url = unsafe { self.url.view(lent) }?;
        Ok(set_service::Arguments { netuid, hotkey, url })
    }
}

/// Writes the encoded call `SubtensorModule::set_service` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_set_service_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
