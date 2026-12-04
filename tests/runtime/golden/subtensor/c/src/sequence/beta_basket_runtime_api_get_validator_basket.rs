//! The C cursor of the sequence `BetaBasketRuntimeApi.get_validator_basket`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::sequence::beta_basket_runtime_api_get_validator_basket::{
    BetaBasketRuntimeApiGetValidatorBasket, BetaBasketRuntimeApiGetValidatorBasketFields,
};

use crate::sequence::{self, Cursor};
use crate::status;

/// The fixed C representation of the field `value` of an item of the sequence
/// `BetaBasketRuntimeApi.get_validator_basket` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BetaBasketRuntimeApiGetValidatorBasketFieldsRecord {
    /// The C field `field_0` of this record.
    pub field_0: NetUid,
    /// The initialized bytes of this C layout gap.
    pub padding_before_field_1: [u8; 6],
    /// The C field `field_1` of this record.
    pub field_1: AlphaBalance,
    /// The C field `field_2` of this record.
    pub field_2: TaoBalance,
}

const _: () = assert!(
    size_of::<BetaBasketRuntimeApiGetValidatorBasketFieldsRecord>() == 24
        && align_of::<BetaBasketRuntimeApiGetValidatorBasketFieldsRecord>() == 8,
    "every output byte is initialized"
);

impl From<BetaBasketRuntimeApiGetValidatorBasketFields>
    for BetaBasketRuntimeApiGetValidatorBasketFieldsRecord
{
    fn from(value: BetaBasketRuntimeApiGetValidatorBasketFields) -> Self {
        Self {
            field_0: value.field_0,
            padding_before_field_1: [0; 6],
            field_1: value.field_1,
            field_2: value.field_2,
        }
    }
}

/// The fixed C representation of an item of the sequence
/// `BetaBasketRuntimeApi.get_validator_basket` with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BetaBasketRuntimeApiGetValidatorBasketRecord {
    /// The C field `value` of this record.
    pub value: BetaBasketRuntimeApiGetValidatorBasketFieldsRecord,
}

const _: () = assert!(
    size_of::<BetaBasketRuntimeApiGetValidatorBasketRecord>() == 24
        && align_of::<BetaBasketRuntimeApiGetValidatorBasketRecord>() == 8,
    "every output byte is initialized"
);

impl From<BetaBasketRuntimeApiGetValidatorBasket> for BetaBasketRuntimeApiGetValidatorBasketRecord {
    fn from(value: BetaBasketRuntimeApiGetValidatorBasket) -> Self {
        Self { value: BetaBasketRuntimeApiGetValidatorBasketFieldsRecord::from(value.value) }
    }
}

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 793;

/// Advances the sequence cursor
/// `BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetValidatorBasketCursor` by one item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_beta_basket_runtime_api_get_validator_basket_cursor_next(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<BetaBasketRuntimeApiGetValidatorBasketRecord>>,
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
    output_item: Option<NonNull<BetaBasketRuntimeApiGetValidatorBasketRecord>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, |input| {
            BetaBasketRuntimeApiGetValidatorBasket::decode(input).map(|(item, rest)| {
                (BetaBasketRuntimeApiGetValidatorBasketRecord::from(item), rest)
            })
        })
    }
}
