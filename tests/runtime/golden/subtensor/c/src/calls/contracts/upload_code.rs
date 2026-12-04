//! The C export of the call `Contracts::upload_code`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::contracts::upload_code;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::input::{self, Mirror, Optional, Sequence};
use crate::registry::pallet_contracts::wasm::determinism::Determinism;
use crate::status;

/// The C layout of the input of the arguments of the call `Contracts::upload_code`
/// (`BittensorMetalNodeSubtensorContractsUploadCodeArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `code`, of type `Vec<u8>`.
    code: Sequence<u8>,
    /// The field `storage_deposit_limit`, of type `Option`.
    storage_deposit_limit: Optional<TaoBalance>,
    /// The field `determinism`, of type `pallet_contracts::wasm::Determinism`.
    determinism: Determinism,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 40 } else { 32 },
    "`BittensorMetalNodeSubtensorContractsUploadCodeArguments` is 40 bytes where a pointer is 8, and 32 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorContractsUploadCodeArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = upload_code::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let code = unsafe { self.code.view(lent) }?;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let storage_deposit_limit = unsafe { self.storage_deposit_limit.get() }?.copied();
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let determinism = unsafe { self.determinism.native(lent) }?;
        Ok(upload_code::Arguments { code, storage_deposit_limit, determinism })
    }
}

/// Writes the encoded call `Contracts::upload_code` to `output`, and the length of the encoding
/// to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_contracts_upload_code_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
