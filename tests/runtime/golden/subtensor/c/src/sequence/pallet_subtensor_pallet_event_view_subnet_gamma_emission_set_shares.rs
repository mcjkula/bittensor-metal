//! The C cursor of the sequence `System.Events`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::sequence::pallet_subtensor_pallet_event_view_subnet_gamma_emission_set_shares::{PalletSubtensorPalletEventViewSubnetGammaEmissionSetShares, PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesFields};

use crate::sequence::{self, Cursor};
use crate::status;

/// The fixed C representation of the field `value` of an item of the sequence `System.Events`
/// with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesFieldsRecord {
    /// The C field `field_0` of this record.
    pub field_0: NetUid,
    /// The initialized bytes of this C layout gap.
    pub padding_before_field_1: [u8; 6],
    /// The C field `field_1` of this record.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesFieldsRecord>() == 16
        && align_of::<PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesFieldsRecord>()
            == 8,
    "every output byte is initialized"
);

impl From<PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesFields>
    for PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesFieldsRecord
{
    fn from(value: PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesFields) -> Self {
        Self { field_0: value.field_0, padding_before_field_1: [0; 6], field_1: value.field_1 }
    }
}

/// The fixed C representation of an item of the sequence `System.Events` with initialized
/// padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesRecord {
    /// The C field `value` of this record.
    pub value: PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesFieldsRecord,
}

const _: () = assert!(
    size_of::<PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesRecord>() == 16
        && align_of::<PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesRecord>() == 8,
    "every output byte is initialized"
);

impl From<PalletSubtensorPalletEventViewSubnetGammaEmissionSetShares>
    for PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesRecord
{
    fn from(value: PalletSubtensorPalletEventViewSubnetGammaEmissionSetShares) -> Self {
        Self {
            value: PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesFieldsRecord::from(
                value.value,
            ),
        }
    }
}

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 68;

/// Advances the sequence cursor
/// `BittensorMetalNodeSubtensorPalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesCursor`
/// by one item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_pallet_subtensor_pallet_event_view_subnet_gamma_emission_set_shares_cursor_next(
    cursor: Option<NonNull<Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesRecord>>,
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
    output_item: Option<NonNull<PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesRecord>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, |input| {
            PalletSubtensorPalletEventViewSubnetGammaEmissionSetShares::decode(input).map(
                |(item, rest)| {
                    (
                        PalletSubtensorPalletEventViewSubnetGammaEmissionSetSharesRecord::from(
                            item,
                        ),
                        rest,
                    )
                },
            )
        })
    }
}
