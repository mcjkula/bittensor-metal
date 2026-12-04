//! The C storage interface of `AdminUtils::PrecompileEnable`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::storage::admin_utils::precompile_enable;

use crate::input::{self, Mirror};
use crate::registry::pallet_admin_utils::pallet::precompile_enum::PrecompileEnum;
use crate::{decode, status};

/// The C layout of the input of the key of the storage entry `AdminUtils::PrecompileEnable`
/// (`BittensorMetalNodeSubtensorAdminUtilsPrecompileEnableKey`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `pallet_admin_utils::pallet::PrecompileEnum`.
    field_0: PrecompileEnum,
}

const _: () = assert!(
    size_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsPrecompileEnableKey` is 1 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsPrecompileEnableKey` is aligned to 1"
);

impl Mirror for Key {
    type Native<'call> = precompile_enable::Key;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let field_0 = unsafe { self.field_0.native(lent) }?;
        Ok(precompile_enable::Key { field_0 })
    }
}

/// Writes the storage key of `AdminUtils::PrecompileEnable` to `output`, and the length of the
/// encoding to `output_written`.
///
/// # Safety
///
/// `key`, when not null, is valid for a read of one [`Key`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_admin_utils_precompile_enable_encode(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(key, output, output_written) })
}
/// Decodes the stored value of `AdminUtils::PrecompileEnable`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_admin_utils_precompile_enable_decode(
    encoded: Slice,
    output_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_scalar(encoded, output_value, precompile_enable::decode)
    })
}
