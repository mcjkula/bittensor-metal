//! The type `pallet_subtensor.subnets.subnet.NetworkRegistrationInfo`.

use runtime_interface::registry::pallet_subtensor::subnets::subnet::network_registration::NetworkRegistration;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity::OptionKindRecord;

/// The fixed C fields of the `NetworkRegistrationRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct NetworkRegistrationRecord {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `mechid` field of this event.
    pub mechid: u16,
    /// The initialized bytes before `identity`.
    pub padding_identity: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `identity` field of this event.
    pub identity: OptionKindRecord,
    /// The `lock_amount` field of this event.
    pub lock_amount: TaoBalance,
    /// The `median_subnet_alpha_price` field of this event.
    pub median_subnet_alpha_price: FixedU128,
    /// The `registration_block` field of this event.
    pub registration_block: u64,
    /// The `lock_id` field of this event.
    pub lock_id: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 4],
}

const _: () = assert!(
    size_of::<NetworkRegistrationRecord>() == if size_of::<usize>() == 4 { 272 } else { 440 }
        && align_of::<NetworkRegistrationRecord>() == 8,
    "the initialized payload"
);

impl From<NetworkRegistration<'_>> for NetworkRegistrationRecord {
    fn from(decoded: NetworkRegistration<'_>) -> Self {
        let NetworkRegistration {
            coldkey,
            hotkey,
            mechid,
            identity,
            lock_amount,
            median_subnet_alpha_price,
            registration_block,
            lock_id,
        } = decoded;
        Self {
            coldkey,
            hotkey,
            mechid,
            padding_identity: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
            identity: OptionKindRecord::from(identity),
            lock_amount,
            median_subnet_alpha_price,
            registration_block,
            lock_id,
            padding: [0; 4],
        }
    }
}
