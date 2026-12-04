//! The C export of the call `SubtensorModule::serve_axon_tls`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::serve_axon_tls;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call `SubtensorModule::serve_axon_tls`
/// (`BittensorMetalNodeSubtensorSubtensorModuleServeAxonTlsArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `version`, of type `u32`.
    version: u32,
    /// The field `ip`, of type `u128`.
    ip: [u8; 16],
    /// The field `port`, of type `u16`.
    port: u16,
    /// The field `ip_type`, of type `u8`.
    ip_type: u8,
    /// The field `protocol`, of type `u8`.
    protocol: u8,
    /// The field `placeholder1`, of type `u8`.
    placeholder1: u8,
    /// The field `placeholder2`, of type `u8`.
    placeholder2: u8,
    /// The field `certificate`, of type `Vec<u8>`.
    certificate: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 48 } else { 40 },
    "`BittensorMetalNodeSubtensorSubtensorModuleServeAxonTlsArguments` is 48 bytes where a pointer is 8, and 40 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleServeAxonTlsArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = serve_axon_tls::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        let version = self.version;
        let ip = self.ip;
        let port = self.port;
        let ip_type = self.ip_type;
        let protocol = self.protocol;
        let placeholder1 = self.placeholder1;
        let placeholder2 = self.placeholder2;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let certificate = unsafe { self.certificate.view(lent) }?;
        Ok(serve_axon_tls::Arguments {
            netuid,
            version,
            ip,
            port,
            ip_type,
            protocol,
            placeholder1,
            placeholder2,
            certificate,
        })
    }
}

/// Writes the encoded call `SubtensorModule::serve_axon_tls` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_serve_axon_tls_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
