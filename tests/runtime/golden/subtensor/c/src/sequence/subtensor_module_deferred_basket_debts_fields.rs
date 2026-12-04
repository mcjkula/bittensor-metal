//! The C cursor of the sequence `SubtensorModule.DeferredBasketDebts`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::registry::pallet_subtensor::staking::deferred_dividends::deferred_basket_debt::DeferredBasketDebt;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::sequence::subtensor_module_deferred_basket_debts_fields::{SubtensorModuleDeferredBasketDebtsFields, SubtensorModuleDeferredBasketDebtsFieldsFields};

use crate::sequence::{self, Cursor};
use crate::status;

/// The fixed C representation of the field `value` of an item of the sequence
/// `SubtensorModule.DeferredBasketDebts` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubtensorModuleDeferredBasketDebtsFieldsFieldsRecord {
    /// The C field `field_0` of this record.
    pub field_0: NetUid,
    /// The initialized bytes of this C layout gap.
    pub padding_before_field_1: [u8; 6],
    /// The C field `field_1` of this record.
    pub field_1: DeferredBasketDebt,
}

const _: () = assert!(
    size_of::<SubtensorModuleDeferredBasketDebtsFieldsFieldsRecord>() == 32
        && align_of::<SubtensorModuleDeferredBasketDebtsFieldsFieldsRecord>() == 8,
    "every output byte is initialized"
);

impl From<SubtensorModuleDeferredBasketDebtsFieldsFields>
    for SubtensorModuleDeferredBasketDebtsFieldsFieldsRecord
{
    fn from(value: SubtensorModuleDeferredBasketDebtsFieldsFields) -> Self {
        Self { field_0: value.field_0, padding_before_field_1: [0; 6], field_1: value.field_1 }
    }
}

/// The fixed C representation of an item of the sequence `SubtensorModule.DeferredBasketDebts`
/// with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubtensorModuleDeferredBasketDebtsFieldsRecord {
    /// The C field `value` of this record.
    pub value: SubtensorModuleDeferredBasketDebtsFieldsFieldsRecord,
}

const _: () = assert!(
    size_of::<SubtensorModuleDeferredBasketDebtsFieldsRecord>() == 32
        && align_of::<SubtensorModuleDeferredBasketDebtsFieldsRecord>() == 8,
    "every output byte is initialized"
);

impl From<SubtensorModuleDeferredBasketDebtsFields>
    for SubtensorModuleDeferredBasketDebtsFieldsRecord
{
    fn from(value: SubtensorModuleDeferredBasketDebtsFields) -> Self {
        Self { value: SubtensorModuleDeferredBasketDebtsFieldsFieldsRecord::from(value.value) }
    }
}

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 457;

/// Advances the sequence cursor
/// `BittensorMetalNodeSubtensorSubtensorModuleDeferredBasketDebtsFieldsCursor` by one item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_subtensor_module_deferred_basket_debts_fields_cursor_next(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<SubtensorModuleDeferredBasketDebtsFieldsRecord>>,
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
    output_item: Option<NonNull<SubtensorModuleDeferredBasketDebtsFieldsRecord>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, |input| {
            SubtensorModuleDeferredBasketDebtsFields::decode(input).map(|(item, rest)| {
                (SubtensorModuleDeferredBasketDebtsFieldsRecord::from(item), rest)
            })
        })
    }
}
