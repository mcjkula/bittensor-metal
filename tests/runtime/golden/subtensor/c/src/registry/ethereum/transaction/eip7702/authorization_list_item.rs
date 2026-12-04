//! The type `ethereum::transaction::eip7702::AuthorizationListItem`.

use runtime_interface::registry::ethereum::transaction::eip2930::malleable_transaction_signature::MalleableTransactionSignature;
use runtime_interface::registry::ethereum::transaction::eip7702::authorization_list_item::AuthorizationListItem;
use runtime_interface::registry::primitive_types::{h160, u256};

/// The fixed C representation of `ethereum::transaction::eip7702::AuthorizationListItem` with
/// initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AuthorizationListItemRecord {
    /// The C field `chain_id` of this record.
    pub chain_id: u64,
    /// The C field `address` of this record.
    pub address: h160::H160,
    /// The initialized bytes of this C layout gap.
    pub padding_before_nonce: [u8; 4],
    /// The C field `nonce` of this record.
    pub nonce: u256::U256,
    /// The C field `signature` of this record.
    pub signature: MalleableTransactionSignature,
    /// The initialized bytes of this C layout gap.
    pub tail_padding: [u8; 7],
}

const _: () = assert!(
    size_of::<AuthorizationListItemRecord>() == 136
        && align_of::<AuthorizationListItemRecord>() == 8,
    "every output byte is initialized"
);

impl From<AuthorizationListItem> for AuthorizationListItemRecord {
    fn from(value: AuthorizationListItem) -> Self {
        Self {
            chain_id: value.chain_id,
            address: value.address,
            padding_before_nonce: [0; 4],
            nonce: value.nonce,
            signature: value.signature,
            tail_padding: [0; 7],
        }
    }
}
