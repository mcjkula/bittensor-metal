//! The C export of the call `Proxy::set_real_pays_fee`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::proxy::set_real_pays_fee;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::Mirror;
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::status;

/// The C layout of the input of the arguments of the call `Proxy::set_real_pays_fee`
/// (`BittensorMetalNodeSubtensorProxySetRealPaysFeeArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `delegate`, of type `sp_runtime::multiaddress::MultiAddress`.
    delegate: MultiAddress,
    /// The field `pays_fee`, of type `bool`.
    pays_fee: u8,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 48 } else { 40 },
    "`BittensorMetalNodeSubtensorProxySetRealPaysFeeArguments` is 48 bytes where a pointer is 8, and 40 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorProxySetRealPaysFeeArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = set_real_pays_fee::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let delegate = unsafe { self.delegate.native(lent) }?;
        let pays_fee = self.pays_fee;
        let _: bool = runtime_interface::input::check_bool(pays_fee)?;
        Ok(set_real_pays_fee::Arguments { delegate, pays_fee })
    }
}

/// Writes the encoded call `Proxy::set_real_pays_fee` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_proxy_set_real_pays_fee_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { crate::input::encode(arguments, output, output_written) })
}
