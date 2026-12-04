//! The C export of the call `Proxy::remove_proxy`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::proxy::remove_proxy;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;
use crate::status;

/// The C layout of the input of the arguments of the call `Proxy::remove_proxy`
/// (`BittensorMetalNodeSubtensorProxyRemoveProxyArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `delegate`, of type `sp_runtime::multiaddress::MultiAddress`.
    delegate: MultiAddress,
    /// The field `proxy_type`, of type `subtensor_runtime_common::proxy::ProxyType`.
    proxy_type: ProxyType,
    /// The field `delay`, of type `u32`.
    delay: u32,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 48 } else { 44 },
    "`BittensorMetalNodeSubtensorProxyRemoveProxyArguments` is 48 bytes where a pointer is 8, and 44 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorProxyRemoveProxyArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = remove_proxy::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let delegate = unsafe { self.delegate.native(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let proxy_type = unsafe { self.proxy_type.native(lent) }?;
        let delay = self.delay;
        Ok(remove_proxy::Arguments { delegate, proxy_type, delay })
    }
}

/// Writes the encoded call `Proxy::remove_proxy` to `output`, and the length of the encoding to
/// `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_proxy_remove_proxy_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
