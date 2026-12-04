//! The C export of the call `EVM::deposit`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::evm::deposit;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::primitive_types::h160;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::input::{self, Mirror, Optional};
use crate::status;

/// The C layout of the input of the arguments of the call `EVM::deposit`
/// (`BittensorMetalNodeSubtensorEvmDepositArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `address`, of type `primitive_types::H160`.
    address: h160::H160,
    /// The field `value`, of type `Option`.
    value: Optional<TaoBalance>,
}

const _: () = assert!(
    size_of::<Arguments>() == 40,
    "`BittensorMetalNodeSubtensorEvmDepositArguments` is 40 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorEvmDepositArguments` is aligned to 8"
);

impl Mirror for Arguments {
    type Native<'call> = deposit::Arguments;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let address = self.address;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let value = unsafe { self.value.get() }?.copied();
        Ok(deposit::Arguments { address, value })
    }
}

/// Writes the encoded call `EVM::deposit` to `output`, and the length of the encoding to
/// `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_evm_deposit_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
