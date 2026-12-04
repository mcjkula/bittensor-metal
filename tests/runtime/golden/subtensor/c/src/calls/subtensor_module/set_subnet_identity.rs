//! The C export of the call `SubtensorModule::set_subnet_identity`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::set_subnet_identity;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::set_subnet_identity`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleSetSubnetIdentityArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    netuid: NetUid,
    /// The field `subnet_name`, of type `Vec<u8>`.
    subnet_name: Sequence<u8>,
    /// The field `github_repo`, of type `Vec<u8>`.
    github_repo: Sequence<u8>,
    /// The field `subnet_contact`, of type `Vec<u8>`.
    subnet_contact: Sequence<u8>,
    /// The field `subnet_url`, of type `Vec<u8>`.
    subnet_url: Sequence<u8>,
    /// The field `discord`, of type `Vec<u8>`.
    discord: Sequence<u8>,
    /// The field `description`, of type `Vec<u8>`.
    description: Sequence<u8>,
    /// The field `logo_url`, of type `Vec<u8>`.
    logo_url: Sequence<u8>,
    /// The field `additional`, of type `Vec<u8>`.
    additional: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 136 } else { 68 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSetSubnetIdentityArguments` is 136 bytes where a pointer is 8, and 68 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSetSubnetIdentityArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = set_subnet_identity::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let netuid = self.netuid;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let subnet_name = unsafe { self.subnet_name.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let github_repo = unsafe { self.github_repo.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let subnet_contact = unsafe { self.subnet_contact.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let subnet_url = unsafe { self.subnet_url.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let discord = unsafe { self.discord.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let description = unsafe { self.description.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let logo_url = unsafe { self.logo_url.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let additional = unsafe { self.additional.view(lent) }?;
        Ok(set_subnet_identity::Arguments {
            netuid,
            subnet_name,
            github_repo,
            subnet_contact,
            subnet_url,
            discord,
            description,
            logo_url,
            additional,
        })
    }
}

/// Writes the encoded call `SubtensorModule::set_subnet_identity` to `output`, and the length
/// of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_set_subnet_identity_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
