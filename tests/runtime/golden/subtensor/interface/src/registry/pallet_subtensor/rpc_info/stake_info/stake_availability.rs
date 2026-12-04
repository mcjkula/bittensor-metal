//! The type `pallet_subtensor.rpc_info.stake_info.StakeAvailability`.

use crate::fixed::DecodeError;
use crate::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;

/// The decoded fields of `pallet_subtensor.rpc_info.stake_info.StakeAvailability`.
#[derive(Debug, Clone, Copy)]
pub struct StakeAvailability {
    /// The `total` field of this event.
    pub total: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `locked` field of this event.
    pub locked: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
    /// The `available` field of this event.
    pub available: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
}

impl StakeAvailability {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (total, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (locked, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        let (available, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        Ok((Self { total, locked, available }, rest))
    }
}
