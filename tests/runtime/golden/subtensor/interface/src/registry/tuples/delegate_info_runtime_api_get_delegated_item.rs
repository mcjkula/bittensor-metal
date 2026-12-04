//! The type `DelegateInfoRuntimeApi.get_delegated`.

use crate::fixed::DecodeError;
use crate::registry::pallet_subtensor::rpc_info::delegate_info::delegate::Delegate;
use crate::registry::tuples::delegate_info_runtime_api_get_delegated_item_field1::DelegateInfoRuntimeApiGetDelegatedItemField1;

/// The decoded fields of `DelegateInfoRuntimeApi.get_delegated`.
#[derive(Debug, Clone, Copy)]
pub struct DelegateInfoRuntimeApiGetDelegatedItem<'input> {
    /// The `field_0` field of this event.
    pub field_0: Delegate<'input>,
    /// The `field_1` field of this event.
    pub field_1: DelegateInfoRuntimeApiGetDelegatedItemField1,
}

impl<'input> DelegateInfoRuntimeApiGetDelegatedItem<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = Delegate::read(rest)?;
        let (field_1, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1::read(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
