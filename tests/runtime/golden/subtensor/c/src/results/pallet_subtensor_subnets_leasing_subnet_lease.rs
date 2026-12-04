//! The C layout `BittensorMetalNodeSubtensorPalletSubtensorSubnetsLeasingSubnetLease`.

use runtime_interface::registry::pallet_subtensor::subnets::leasing::subnet_lease;
use runtime_interface::registry::sp_arithmetic::per_things::percent::Percent;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::decode::option_u32::OptionalU32;

/// The frozen C layout `BittensorMetalNodeSubtensorPalletSubtensorSubnetsLeasingSubnetLease`.
#[repr(C)]
pub struct SubnetLease {
    /// The decoded `beneficiary` field.
    pub beneficiary: AccountId32,
    /// The decoded `coldkey` field.
    pub coldkey: AccountId32,
    /// The decoded `hotkey` field.
    pub hotkey: AccountId32,
    /// The decoded `emissions_share` field.
    pub emissions_share: Percent,
    /// The initialized gap before `end_block`.
    pub padding_before_end_block: [u8; 3],
    /// The decoded `end_block` field.
    pub end_block: OptionalU32,
    /// The decoded `netuid` field.
    pub netuid: NetUid,
    /// The initialized gap before `cost`.
    pub padding_before_cost: [u8; 2],
    /// The decoded `cost` field.
    pub cost: TaoBalance,
}

const _: () = {
    assert!(
        size_of::<SubnetLease>() == 120 && align_of::<SubnetLease>() == 8,
        "the frozen C size and alignment"
    );
    assert!(core::mem::offset_of!(SubnetLease, beneficiary) == 0, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetLease, coldkey) == 32, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetLease, hotkey) == 64, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetLease, emissions_share) == 96, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetLease, end_block) == 100, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetLease, netuid) == 108, "the frozen C offset");
    assert!(core::mem::offset_of!(SubnetLease, cost) == 112, "the frozen C offset");
};

impl From<subnet_lease::SubnetLease> for SubnetLease {
    fn from(value: subnet_lease::SubnetLease) -> Self {
        Self {
            beneficiary: value.beneficiary,
            coldkey: value.coldkey,
            hotkey: value.hotkey,
            emissions_share: value.emissions_share,
            padding_before_end_block: [0; 3],
            end_block: OptionalU32::from(value.end_block),
            netuid: value.netuid,
            padding_before_cost: [0; 2],
            cost: value.cost,
        }
    }
}
