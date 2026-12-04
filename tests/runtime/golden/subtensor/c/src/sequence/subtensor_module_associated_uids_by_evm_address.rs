//! The C cursor of the sequence `SubtensorModule.AssociatedUidsByEvmAddress`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::sequence::subtensor_module_associated_uids_by_evm_address::{
    SubtensorModuleAssociatedUidsByEvmAddress, SubtensorModuleAssociatedUidsByEvmAddressFields,
};

use crate::sequence::{self, Cursor};
use crate::status;

/// The fixed C representation of the field `value` of an item of the sequence
/// `SubtensorModule.AssociatedUidsByEvmAddress` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubtensorModuleAssociatedUidsByEvmAddressFieldsRecord {
    /// The C field `field_0` of this record.
    pub field_0: u16,
    /// The initialized bytes of this C layout gap.
    pub padding_before_field_1: [u8; 6],
    /// The C field `field_1` of this record.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<SubtensorModuleAssociatedUidsByEvmAddressFieldsRecord>() == 16
        && align_of::<SubtensorModuleAssociatedUidsByEvmAddressFieldsRecord>() == 8,
    "every output byte is initialized"
);

impl From<SubtensorModuleAssociatedUidsByEvmAddressFields>
    for SubtensorModuleAssociatedUidsByEvmAddressFieldsRecord
{
    fn from(value: SubtensorModuleAssociatedUidsByEvmAddressFields) -> Self {
        Self { field_0: value.field_0, padding_before_field_1: [0; 6], field_1: value.field_1 }
    }
}

/// The fixed C representation of an item of the sequence
/// `SubtensorModule.AssociatedUidsByEvmAddress` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubtensorModuleAssociatedUidsByEvmAddressRecord {
    /// The C field `value` of this record.
    pub value: SubtensorModuleAssociatedUidsByEvmAddressFieldsRecord,
}

const _: () = assert!(
    size_of::<SubtensorModuleAssociatedUidsByEvmAddressRecord>() == 16
        && align_of::<SubtensorModuleAssociatedUidsByEvmAddressRecord>() == 8,
    "every output byte is initialized"
);

impl From<SubtensorModuleAssociatedUidsByEvmAddress>
    for SubtensorModuleAssociatedUidsByEvmAddressRecord
{
    fn from(value: SubtensorModuleAssociatedUidsByEvmAddress) -> Self {
        Self { value: SubtensorModuleAssociatedUidsByEvmAddressFieldsRecord::from(value.value) }
    }
}

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 509;

/// Advances the sequence cursor
/// `BittensorMetalNodeSubtensorSubtensorModuleAssociatedUidsByEvmAddressCursor` by one item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_subtensor_module_associated_uids_by_evm_address_cursor_next(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<SubtensorModuleAssociatedUidsByEvmAddressRecord>>,
    output_has_item: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    status::from_result(unsafe { advance_cursor(cursor, output_item, output_has_item) })
}

/// Admits the cursor and outputs, then decodes one item.
///
/// # Safety
///
/// The caller guarantees the cursor and outputs as required by the C export.
unsafe fn advance_cursor(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<SubtensorModuleAssociatedUidsByEvmAddressRecord>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, |input| {
            SubtensorModuleAssociatedUidsByEvmAddress::decode(input).map(|(item, rest)| {
                (SubtensorModuleAssociatedUidsByEvmAddressRecord::from(item), rest)
            })
        })
    }
}
