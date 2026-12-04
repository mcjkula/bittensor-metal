//! The type `NeuronInfoRuntimeApi.get_neurons`.

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::compact::delegate_info_runtime_api_get_delegated_item_field1_field1::DelegateInfoRuntimeApiGetDelegatedItemField1Field1;

/// The decoded fields of `NeuronInfoRuntimeApi.get_neurons`.
#[derive(Debug, Clone, Copy)]
pub struct PalletSubtensorRpcInfoNeuronInfoNeuronStakeItem {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: DelegateInfoRuntimeApiGetDelegatedItemField1Field1,
}

impl PalletSubtensorRpcInfoNeuronInfoNeuronStakeItem {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (field_0, rest) = AccountId32::decode(rest)?;
        let (field_1, rest) = DelegateInfoRuntimeApiGetDelegatedItemField1Field1::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
