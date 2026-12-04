//! The C export of the call `SubtensorModule::set_identity`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::set_identity;
use runtime_interface::input::{EncodeError, Lend};

use crate::input::{self, Mirror, Sequence};
use crate::status;

/// The C layout of the input of the arguments of the call `SubtensorModule::set_identity`
/// (`BittensorMetalNodeSubtensorSubtensorModuleSetIdentityArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `name`, of type `Vec<u8>`.
    name: Sequence<u8>,
    /// The field `url`, of type `Vec<u8>`.
    url: Sequence<u8>,
    /// The field `github_repo`, of type `Vec<u8>`.
    github_repo: Sequence<u8>,
    /// The field `image`, of type `Vec<u8>`.
    image: Sequence<u8>,
    /// The field `discord`, of type `Vec<u8>`.
    discord: Sequence<u8>,
    /// The field `description`, of type `Vec<u8>`.
    description: Sequence<u8>,
    /// The field `additional`, of type `Vec<u8>`.
    additional: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 112 } else { 56 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSetIdentityArguments` is 112 bytes where a pointer is 8, and 56 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleSetIdentityArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = set_identity::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let name = unsafe { self.name.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let url = unsafe { self.url.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let github_repo = unsafe { self.github_repo.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let image = unsafe { self.image.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let discord = unsafe { self.discord.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let description = unsafe { self.description.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let additional = unsafe { self.additional.view(lent) }?;
        Ok(set_identity::Arguments {
            name,
            url,
            github_repo,
            image,
            discord,
            description,
            additional,
        })
    }
}

/// Writes the encoded call `SubtensorModule::set_identity` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_set_identity_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
