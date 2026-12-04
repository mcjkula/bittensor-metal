//! The C export of the call `SubtensorModule::register_network_with_identity`.

use core::ptr::NonNull;

use c::slice::MutSlice;
use c::status::Status;
use runtime_interface::calls::subtensor_module::register_network_with_identity;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::input::{self, Mirror, Optional};
use crate::registry::pallet_subtensor::pallet::subnet_identity_v3::SubnetIdentityV3;
use crate::status;

/// The C layout of the input of the arguments of the call
/// `SubtensorModule::register_network_with_identity`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleRegisterNetworkWithIdentityArguments`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Arguments {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    hotkey: AccountId32,
    /// The field `identity`, of type `Option`.
    identity: Optional<SubnetIdentityV3>,
}

const _: () = assert!(
    size_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 168 } else { 100 },
    "`BittensorMetalNodeSubtensorSubtensorModuleRegisterNetworkWithIdentityArguments` is 168 bytes where a pointer is 8, and 100 where it is 4"
);
const _: () = assert!(
    align_of::<Arguments>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleRegisterNetworkWithIdentityArguments` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Arguments {
    type Native<'call> = register_network_with_identity::Arguments<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let hotkey = self.hotkey;
        // SAFETY: the caller of the export initializes the value of each `Some`.
        let identity = match unsafe { self.identity.get() }? {
            None => None,
            Some(inner) => {
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                Some(unsafe { inner.native(lent) }?)
            }
        };
        Ok(register_network_with_identity::Arguments { hotkey, identity })
    }
}

/// Writes the encoded call `SubtensorModule::register_network_with_identity` to `output`, and
/// the length of the encoding to `output_written`.
///
/// # Safety
///
/// `arguments`, when not null, is valid for a read of one [`Arguments`], and each sequence it
/// lends is valid for reads of its items; `output` is valid for writes of its length;
/// `output_written`, when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_call_subtensor_module_register_network_with_identity_encode(
    arguments: Option<NonNull<Arguments>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(arguments, output, output_written) })
}
