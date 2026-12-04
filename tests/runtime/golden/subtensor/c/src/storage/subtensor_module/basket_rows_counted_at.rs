//! The C storage interface of `SubtensorModule::BasketRowsCountedAt`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::basket_rows_counted_at::{
    self, BasketRowsCountedAt, Key,
};

use crate::registry::pallet_subtensor::staking::claim_root::root_claim_hotkey_work::OptionalRootClaimHotkeyWork;
use crate::{decode, status, storage};

/// The fixed C fields of the `BasketRowsCountedAtRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BasketRowsCountedAtRecord {
    /// The `field_0` field of this event.
    pub field_0: u64,
    /// The `field_1` field of this event.
    pub field_1: u32,
    /// The `field_2` field of this event.
    pub field_2: OptionalRootClaimHotkeyWork,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 4],
}

const _: () = assert!(
    size_of::<BasketRowsCountedAtRecord>() == 32 && align_of::<BasketRowsCountedAtRecord>() == 8,
    "the initialized payload"
);

impl From<BasketRowsCountedAt> for BasketRowsCountedAtRecord {
    fn from(decoded: BasketRowsCountedAt) -> Self {
        let BasketRowsCountedAt { field_0, field_1, field_2 } = decoded;
        Self {
            field_0,
            field_1,
            field_2: OptionalRootClaimHotkeyWork::from(field_2),
            padding: [0; 4],
        }
    }
}
/// Decodes the SCALE result of `SubtensorModule::BasketRowsCountedAt`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_basket_rows_counted_at_decode(
    encoded: Slice,
    output_value: Option<NonNull<BasketRowsCountedAtRecord>>,
) -> Status {
    // SAFETY: the caller lends the bytes and the writable result.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the result.
///
/// # Safety
///
/// The caller lends the bytes and writable result.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<BasketRowsCountedAtRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            basket_rows_counted_at::decode(input).map(BasketRowsCountedAtRecord::from)
        })
    }
}
/// Writes the storage key of `SubtensorModule::BasketRowsCountedAt` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_basket_rows_counted_at_encode(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller lends the key and the two destinations.
    status::from_result(unsafe { encode_key(key, output, output_written) })
}

/// Admits the key and outputs, then writes the encoded storage key.
///
/// # Safety
///
/// The caller lends the key and both destinations.
unsafe fn encode_key(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the key and the two destinations.
    unsafe {
        storage::write_map_key(
            key,
            basket_rows_counted_at::encode_into,
            basket_rows_counted_at::KEY_BYTES,
            output,
            output_written,
        )
    }
}
