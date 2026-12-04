//! The C export of the call `SubtensorModule::register`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::register;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call `SubtensorModule::register`
/// (`BittensorMetalNodeSubtensorSubtensorModuleRegisterArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `block_number`, of type `u64`.
    block_number: u64,
    /// The field `nonce`, of type `u64`.
    nonce: u64,
    /// The field `work`, of type `Vec<u8>`.
    work: Sequence<u8>,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `coldkey`, of type `sp_core::crypto::AccountId32`.
    coldkey: AccountId32,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 104 } else { 96 },
    "`BittensorMetalNodeSubtensorSubtensorModuleRegisterArguments` is 104 bytes where a pointer is 8, and 96 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleRegisterArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = register::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        let block_number = self.block_number;
        let nonce = self.nonce;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let work = unsafe { self.work.view(lent) }?;
        let hotkey = self.hotkey;
        let coldkey = self.coldkey;
        Ok(register::Arguments { netuid, block_number, nonce, work, hotkey, coldkey })
    }
}

/// Writes the encoded call `SubtensorModule::register` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_register_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
