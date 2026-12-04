//! The type `SubnetInfoRuntimeApi.get_selective_metagraph`.

use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::tuples::pallet_subtensor_rpc_info_metagraph_selective_metagraph_commitments_view_some_item::PalletSubtensorRpcInfoMetagraphSelectiveMetagraphCommitmentsViewSomeItem;

use crate::sequence::Cursor;

/// The fixed C fields of the
/// `PalletSubtensorRpcInfoMetagraphSelectiveMetagraphCommitmentsViewSomeItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PalletSubtensorRpcInfoMetagraphSelectiveMetagraphCommitmentsViewSomeItemRecord {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: Cursor<727>,
}

const _: () = assert!(
    size_of::<PalletSubtensorRpcInfoMetagraphSelectiveMetagraphCommitmentsViewSomeItemRecord>()
        == if size_of::<usize>() == 4 { 52 } else { 72 }
        && align_of::<PalletSubtensorRpcInfoMetagraphSelectiveMetagraphCommitmentsViewSomeItemRecord>(
        ) == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<PalletSubtensorRpcInfoMetagraphSelectiveMetagraphCommitmentsViewSomeItem<'_>>
    for PalletSubtensorRpcInfoMetagraphSelectiveMetagraphCommitmentsViewSomeItemRecord
{
    fn from(
        decoded: PalletSubtensorRpcInfoMetagraphSelectiveMetagraphCommitmentsViewSomeItem<'_>,
    ) -> Self {
        let PalletSubtensorRpcInfoMetagraphSelectiveMetagraphCommitmentsViewSomeItem {
            field_0,
            field_1,
        } = decoded;
        Self { field_0, field_1: Cursor::<727>::start_counted(&field_1.remaining()) }
    }
}
