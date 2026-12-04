//! The C export of the call `Proxy::reject_announcement`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::proxy::reject_announcement;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::primitive_types::h256;

use crate::input::{self, Mirror};
use crate::registry::sp_runtime::multiaddress::multi_address::MultiAddress;
use crate::status;

/// The C layout of the input of the arguments of the call `Proxy::reject_announcement`
/// (`BittensorMetalNodeSubtensorProxyRejectAnnouncementArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `delegate`, of type `sp_runtime::multiaddress::MultiAddress`.
    delegate: MultiAddress,
    /// The field `call_hash`, of type `primitive_types::H256`.
    call_hash: h256::H256,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 72 } else { 68 },
    "`BittensorMetalNodeSubtensorProxyRejectAnnouncementArguments` is 72 bytes where a pointer is 8, and 68 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorProxyRejectAnnouncementArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = reject_announcement::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let delegate = unsafe { self.delegate.native(lent) }?;
        let call_hash = self.call_hash;
        Ok(reject_announcement::Arguments { delegate, call_hash })
    }
}

/// Writes the encoded call `Proxy::reject_announcement` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_proxy_reject_announcement_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
