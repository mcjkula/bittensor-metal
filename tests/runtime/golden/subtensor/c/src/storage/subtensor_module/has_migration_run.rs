//! The C storage interface of `SubtensorModule::HasMigrationRun`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::storage::subtensor_module::has_migration_run;

use crate::input::{self, Mirror, Sequence};
use crate::{decode, status};

/// The C layout of the input of the key of the storage entry `SubtensorModule::HasMigrationRun`
/// (`BittensorMetalNodeSubtensorSubtensorModuleHasMigrationRunKey`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `Vec<u8>`.
    field_0: Sequence<u8>,
}

const _: () = assert!(
    size_of::<Key>() == if cfg!(target_pointer_width = "64") { 16 } else { 8 },
    "`BittensorMetalNodeSubtensorSubtensorModuleHasMigrationRunKey` is 16 bytes where a pointer is 8, and 8 where it is 4"
);
const _: () = assert!(
    align_of::<Key>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSubtensorModuleHasMigrationRunKey` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Key {
    type Native<'call> = has_migration_run::Key<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let field_0 = unsafe { self.field_0.view(lent) }?;
        Ok(has_migration_run::Key { field_0 })
    }
}

/// Writes the storage key of `SubtensorModule::HasMigrationRun` to `output`, and the length of
/// the encoding to `output_written`.
///
/// # Safety
///
/// `key`, when not null, is valid for a read of one [`Key`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_has_migration_run_encode(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(key, output, output_written) })
}
/// Decodes the stored value of `SubtensorModule::HasMigrationRun`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_has_migration_run_decode(
    encoded: Slice,
    output_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_scalar(encoded, output_value, has_migration_run::decode)
    })
}
