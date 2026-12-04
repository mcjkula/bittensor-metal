//! The C export of the call `Contracts::instantiate_with_code_old_weight`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::contracts::instantiate_with_code_old_weight;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::input::{self, Mirror, Optional, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `Contracts::instantiate_with_code_old_weight`.
///
/// C type: `BittensorMetalNodeSubtensorContractsInstantiateWithCodeOldWeightArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `value`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    value: TaoBalance,
    /// The field `gas_limit`, of type `Compact<u64>`.
    gas_limit: u64,
    /// The field `storage_deposit_limit`, of type `Option`.
    storage_deposit_limit: Optional<TaoBalance>,
    /// The field `code`, of type `Vec<u8>`.
    code: Sequence<u8>,
    /// The field `data`, of type `Vec<u8>`.
    data: Sequence<u8>,
    /// The field `salt`, of type `Vec<u8>`.
    salt: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 80 } else { 56 },
    "`BittensorMetalNodeSubtensorContractsInstantiateWithCodeOldWeightArguments` is 80 bytes where a pointer is 8, and 56 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorContractsInstantiateWithCodeOldWeightArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = instantiate_with_code_old_weight::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let value = self.value;
        let gas_limit = self.gas_limit;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let storage_deposit_limit = unsafe { self.storage_deposit_limit.get() }?.copied();
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let code = unsafe { self.code.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let data = unsafe { self.data.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let salt = unsafe { self.salt.view(lent) }?;
        Ok(instantiate_with_code_old_weight::Arguments {
            value,
            gas_limit,
            storage_deposit_limit,
            code,
            data,
            salt,
        })
    }
}

/// Writes the encoded call `Contracts::instantiate_with_code_old_weight` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_contracts_instantiate_with_code_old_weight_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
