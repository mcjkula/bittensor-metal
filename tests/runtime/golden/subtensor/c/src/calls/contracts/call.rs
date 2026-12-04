//! The C export of the call `Contracts::call`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::contracts::call;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::input::{self, Mirror, Optional, Sequence};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::registry::sp_weights::weight_v2::weight::Weight;
use crate::status;

/// The C layout of the input of the arguments of the call `Contracts::call`
/// (`BittensorMetalNodeSubtensorContractsCallArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `dest`, of type `sp_runtime::multiaddress::MultiAddress`.
    destination: MultiAddress,
    /// The field `value`, of type `Compact<subtensor_runtime_common::currency::TaoBalance>`.
    value: TaoBalance,
    /// The field `gas_limit`, of type `sp_weights::weight_v2::Weight`.
    gas_limit: Weight,
    /// The field `storage_deposit_limit`, of type `Option`.
    storage_deposit_limit: Optional<TaoBalance>,
    /// The field `data`, of type `Vec<u8>`.
    data: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 96 } else { 88 },
    "`BittensorMetalNodeSubtensorContractsCallArguments` is 96 bytes where a pointer is 8, and 88 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorContractsCallArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = call::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let destination = unsafe { self.destination.native(lent) }?;
        let value = self.value;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let gas_limit = unsafe { self.gas_limit.native(lent) }?;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let storage_deposit_limit = unsafe { self.storage_deposit_limit.get() }?.copied();
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let data = unsafe { self.data.view(lent) }?;
        Ok(call::Arguments { destination, value, gas_limit, storage_deposit_limit, data })
    }
}

/// Writes the encoded call `Contracts::call` to `output`, and the length of the encoding to
/// `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_contracts_call_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
