//! The C storage interface of `SubtensorModule::LastRateLimitedBlock`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::storage::subtensor_module::last_rate_limited_block;

use crate::input::{self, Mirror};
use crate::registry::pallet_subtensor::rate_limit_key::RateLimitKey;
use crate::{decode, status};

/// The C layout of the input of the key of the storage entry
/// `SubtensorModule::LastRateLimitedBlock`.
///
/// C type: `BittensorMetalNodeSubtensorSubtensorModuleLastRateLimitedBlockKey`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `pallet_subtensor::RateLimitKey`.
    field_0: RateLimitKey,
}

const _: () = assert!(
    size_of::<Key>() == 34,
    "`BittensorMetalNodeSubtensorSubtensorModuleLastRateLimitedBlockKey` is 34 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleLastRateLimitedBlockKey` is aligned to 2"
);

impl Mirror for Key {
    type Native<'call> = last_rate_limited_block::Key;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let field_0 = unsafe { self.field_0.native(lent) }?;
        Ok(last_rate_limited_block::Key { field_0 })
    }
}

/// Writes the storage key of `SubtensorModule::LastRateLimitedBlock` to `output`, and the
/// length of the encoding to `output_written`.
///
/// # Safety
///
/// `key`, when not null, is valid for a read of one [`Key`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_last_rate_limited_block_encode(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(key, output, output_written) })
}
/// Decodes the stored value of `SubtensorModule::LastRateLimitedBlock`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_last_rate_limited_block_decode(
    encoded: Slice,
    output_value: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe {
        decode::read_scalar(encoded, output_value, last_rate_limited_block::decode)
    })
}
