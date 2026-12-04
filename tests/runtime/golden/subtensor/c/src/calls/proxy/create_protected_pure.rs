//! The C export of the call `Proxy::create_protected_pure`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::proxy::create_protected_pure;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror};
use crate::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;
use crate::status;

/// The C layout of the input of the arguments of the call `Proxy::create_protected_pure`
/// (`BittensorMetalNodeSubtensorProxyCreateProtectedPureArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `proxy_type`, of type `subtensor_runtime_common::proxy::ProxyType`.
    proxy_type: ProxyType,
    /// The field `delay`, of type `u32`.
    delay: u32,
    /// The field `index`, of type `u16`.
    index: u16,
}

const _: () = assert!(
    size_of::<Arguments>() == 12,
    "`BittensorMetalNodeSubtensorProxyCreateProtectedPureArguments` is 12 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorProxyCreateProtectedPureArguments` is aligned to 4"
);

impl Mirror for Arguments {
    type Native<'call> = create_protected_pure::Arguments;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let proxy_type = unsafe { self.proxy_type.native(lent) }?;
        let delay = self.delay;
        let index = self.index;
        Ok(create_protected_pure::Arguments { proxy_type, delay, index })
    }
}

/// Writes the encoded call `Proxy::create_protected_pure` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_proxy_create_protected_pure_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
