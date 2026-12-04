//! The C export of the call `Proxy::kill_safe_pure`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::proxy::kill_safe_pure;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::registry::subtensor_runtime_common::proxy::proxy_type::ProxyType;
use crate::status;

/// The C layout of the input of the arguments of the call `Proxy::kill_safe_pure`
/// (`BittensorMetalNodeSubtensorProxyKillSafePureArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `spawner`, of type `sp_runtime::multiaddress::MultiAddress`.
    spawner: MultiAddress,
    /// The field `proxy_type`, of type `subtensor_runtime_common::proxy::ProxyType`.
    proxy_type: ProxyType,
    /// The field `index`, of type `u16`.
    index: u16,
    /// The field `height`, of type `Compact<u32>`.
    height: u32,
    /// The field `ext_index`, of type `Compact<u32>`.
    ext_index: u32,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 56 } else { 48 },
    "`BittensorMetalNodeSubtensorProxyKillSafePureArguments` is 56 bytes where a pointer is 8, and 48 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorProxyKillSafePureArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = kill_safe_pure::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let spawner = unsafe { self.spawner.native(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let proxy_type = unsafe { self.proxy_type.native(lent) }?;
        let index = self.index;
        let height = self.height;
        let ext_index = self.ext_index;
        Ok(kill_safe_pure::Arguments { spawner, proxy_type, index, height, ext_index })
    }
}

/// Writes the encoded call `Proxy::kill_safe_pure` to `output`, and the length of the encoding
/// to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_proxy_kill_safe_pure_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
