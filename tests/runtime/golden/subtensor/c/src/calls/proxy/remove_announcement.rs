//! The C export of the call `Proxy::remove_announcement`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::proxy::remove_announcement;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::primitive_types::h256;

use crate::input::{self, Mirror};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::status;

/// The C layout of the input of the arguments of the call `Proxy::remove_announcement`
/// (`BittensorMetalNodeSubtensorProxyRemoveAnnouncementArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `real`, of type `sp_runtime::multiaddress::MultiAddress`.
    real: MultiAddress,
    /// The field `call_hash`, of type `primitive_types::H256`.
    call_hash: h256::H256,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 72 } else { 68 },
    "`BittensorMetalNodeSubtensorProxyRemoveAnnouncementArguments` is 72 bytes where a pointer is 8, and 68 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorProxyRemoveAnnouncementArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = remove_announcement::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let real = unsafe { self.real.native(lent) }?;
        let call_hash = self.call_hash;
        Ok(remove_announcement::Arguments { real, call_hash })
    }
}

/// Writes the encoded call `Proxy::remove_announcement` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_proxy_remove_announcement_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
