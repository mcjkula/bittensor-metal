//! The C storage interface of `SubtensorModule::BasketRowsOpenedAt`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::subtensor_module::basket_rows_opened_at::{
    self, Key, SubtensorModuleBasketRowsOpenedAt, SubtensorModuleBasketRowsOpenedAtFields,
};

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::BasketRowsOpenedAt` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_basket_rows_opened_at_encode(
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
            basket_rows_opened_at::encode_into,
            basket_rows_opened_at::KEY_BYTES,
            output,
            output_written,
        )
    }
}
/// The fixed C representation of the field `value` of the value of the storage entry
/// `SubtensorModule.BasketRowsOpenedAt` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubtensorModuleBasketRowsOpenedAtFieldsRecord {
    /// The C field `field_0` of this record.
    pub field_0: u64,
    /// The C field `field_1` of this record.
    pub field_1: u32,
    /// The initialized bytes of this C layout gap.
    pub tail_padding: [u8; 4],
}

const _: () = assert!(
    size_of::<SubtensorModuleBasketRowsOpenedAtFieldsRecord>() == 16
        && align_of::<SubtensorModuleBasketRowsOpenedAtFieldsRecord>() == 8,
    "every output byte is initialized"
);

impl From<SubtensorModuleBasketRowsOpenedAtFields>
    for SubtensorModuleBasketRowsOpenedAtFieldsRecord
{
    fn from(value: SubtensorModuleBasketRowsOpenedAtFields) -> Self {
        Self { field_0: value.field_0, field_1: value.field_1, tail_padding: [0; 4] }
    }
}

/// The fixed C representation of the value of the storage entry
/// `SubtensorModule.BasketRowsOpenedAt` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubtensorModuleBasketRowsOpenedAtRecord {
    /// The C field `value` of this record.
    pub value: SubtensorModuleBasketRowsOpenedAtFieldsRecord,
}

const _: () = assert!(
    size_of::<SubtensorModuleBasketRowsOpenedAtRecord>() == 16
        && align_of::<SubtensorModuleBasketRowsOpenedAtRecord>() == 8,
    "every output byte is initialized"
);

impl From<SubtensorModuleBasketRowsOpenedAt> for SubtensorModuleBasketRowsOpenedAtRecord {
    fn from(value: SubtensorModuleBasketRowsOpenedAt) -> Self {
        Self { value: SubtensorModuleBasketRowsOpenedAtFieldsRecord::from(value.value) }
    }
}

/// Decodes the stored value of `SubtensorModule::BasketRowsOpenedAt`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_basket_rows_opened_at_decode(
    encoded: Slice,
    output_value: Option<NonNull<SubtensorModuleBasketRowsOpenedAtRecord>>,
) -> Status {
    // SAFETY: the caller guarantees the encoded bytes and each destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the value.
///
/// # Safety
///
/// The caller guarantees the encoded bytes and destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<SubtensorModuleBasketRowsOpenedAtRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the encoded bytes and destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            basket_rows_opened_at::decode(input).map(SubtensorModuleBasketRowsOpenedAtRecord::from)
        })
    }
}
