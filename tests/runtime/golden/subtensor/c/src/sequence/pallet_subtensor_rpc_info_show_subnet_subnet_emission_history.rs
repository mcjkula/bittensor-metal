//! The C cursor of the sequence `SubnetInfoRuntimeApi.get_subnet_state`.

use core::ptr::NonNull;

use c::slice;
use c::status::Status;
use runtime_interface::fixed::DecodeError;
use runtime_interface::sequence::pallet_subtensor_rpc_info_metagraph_metagraph_emission;

use crate::{sequence, status};

fn read_item(input: &[u8]) -> Result<(sequence::Cursor<737>, &[u8]), DecodeError> {
    let (value, rest) =
        pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor::read_event(input)?;
    Ok((sequence::Cursor::<737>::start_counted(&value.remaining()), rest))
}

/// The tag of the scale-info sequence type.
const TYPE_TAG: usize = 744;

/// Advances the sequence cursor
/// `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoShowSubnetSubnetEmissionHistoryCursor` by
/// one item.
///
/// # Safety
///
/// A non-null `cursor` is valid for a read and write of one initialized cursor. Its remaining
/// bytes are valid for reads and stay unwritten throughout the call. Non-null output pointers
/// are valid for writes of their pointees.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_pallet_subtensor_rpc_info_show_subnet_subnet_emission_history_cursor_next(
    cursor: Option<NonNull<sequence::Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<sequence::Cursor<737>>>,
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
    cursor: Option<NonNull<sequence::Cursor<TYPE_TAG>>>,
    output_item: Option<NonNull<sequence::Cursor<737>>>,
    output_has_item: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the cursor and outputs for the call.
    unsafe {
        sequence::advance(cursor, output_item, output_has_item, None, slice::aligned, read_item)
    }
}
