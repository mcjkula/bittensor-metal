//! The C storage interface of `SubtensorModule::AssociatedEvmAddress`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::primitive_types::h160;
use runtime_interface::storage::subtensor_module::associated_evm_address::{
    self, Key, SubtensorModuleAssociatedEvmAddress, SubtensorModuleAssociatedEvmAddressFields,
};

use crate::{decode, status, storage};

/// Writes the storage key of `SubtensorModule::AssociatedEvmAddress` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_associated_evm_address_encode(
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
            |key, target| associated_evm_address::encode_into(*key, target),
            associated_evm_address::KEY_BYTES,
            output,
            output_written,
        )
    }
}
/// The fixed C representation of the field `value` of the value of the storage entry
/// `SubtensorModule.AssociatedEvmAddress` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubtensorModuleAssociatedEvmAddressFieldsRecord {
    /// The C field `field_0` of this record.
    pub field_0: h160::H160,
    /// The initialized bytes of this C layout gap.
    pub padding_before_field_1: [u8; 4],
    /// The C field `field_1` of this record.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<SubtensorModuleAssociatedEvmAddressFieldsRecord>() == 32
        && align_of::<SubtensorModuleAssociatedEvmAddressFieldsRecord>() == 8,
    "every output byte is initialized"
);

impl From<SubtensorModuleAssociatedEvmAddressFields>
    for SubtensorModuleAssociatedEvmAddressFieldsRecord
{
    fn from(value: SubtensorModuleAssociatedEvmAddressFields) -> Self {
        Self { field_0: value.field_0, padding_before_field_1: [0; 4], field_1: value.field_1 }
    }
}

/// The fixed C representation of the value of the storage entry
/// `SubtensorModule.AssociatedEvmAddress` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubtensorModuleAssociatedEvmAddressRecord {
    /// The C field `value` of this record.
    pub value: SubtensorModuleAssociatedEvmAddressFieldsRecord,
}

const _: () = assert!(
    size_of::<SubtensorModuleAssociatedEvmAddressRecord>() == 32
        && align_of::<SubtensorModuleAssociatedEvmAddressRecord>() == 8,
    "every output byte is initialized"
);

impl From<SubtensorModuleAssociatedEvmAddress> for SubtensorModuleAssociatedEvmAddressRecord {
    fn from(value: SubtensorModuleAssociatedEvmAddress) -> Self {
        Self { value: SubtensorModuleAssociatedEvmAddressFieldsRecord::from(value.value) }
    }
}

/// Decodes the stored value of `SubtensorModule::AssociatedEvmAddress`.
///
/// # Safety
///
/// When `encoded.len` is nonzero and its pointer is non-null, the referenced bytes are readable
/// and remain unwritten throughout the call. A non-null `output_value` is valid for a write of
/// one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_subtensor_module_associated_evm_address_decode(
    encoded: Slice,
    output_value: Option<NonNull<SubtensorModuleAssociatedEvmAddressRecord>>,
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
    output_value: Option<NonNull<SubtensorModuleAssociatedEvmAddressRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the encoded bytes and destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            associated_evm_address::decode(input)
                .map(SubtensorModuleAssociatedEvmAddressRecord::from)
        })
    }
}
