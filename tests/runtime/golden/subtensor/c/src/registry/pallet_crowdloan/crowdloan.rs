//! The type `pallet_crowdloan.CrowdloanInfo`.

use runtime_interface::registry::pallet_crowdloan::crowdloan::Crowdloan;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::registry::sp_core::crypto::account_id32::OptionalAccountId32;
use crate::registry::variants::pallet_crowdloan_crowdloan_call::OptionKindRecord;

/// The fixed C fields of the `CrowdloanRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CrowdloanRecord {
    /// The `creator` field of this event.
    pub creator: AccountId32,
    /// The `deposit` field of this event.
    pub deposit: TaoBalance,
    /// The `min_contribution` field of this event.
    pub min_contribution: TaoBalance,
    /// The `end` field of this event.
    pub end: u32,
    /// The initialized bytes before `cap`.
    pub padding_cap: [u8; 4],
    /// The `cap` field of this event.
    pub cap: TaoBalance,
    /// The `funds_account` field of this event.
    pub funds_account: AccountId32,
    /// The `raised` field of this event.
    pub raised: TaoBalance,
    /// The `target_address` field of this event.
    pub target_address: OptionalAccountId32,
    /// The initialized bytes before `call`.
    pub padding_call: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
    /// The `call` field of this event.
    pub call: OptionKindRecord,
    /// The `finalized` field of this event.
    pub finalized: u8,
    /// The initialized bytes before `contributors_count`.
    pub padding_contributors_count: [u8; 3],
    /// The `contributors_count` field of this event.
    pub contributors_count: u32,
}

const _: () = assert!(
    size_of::<CrowdloanRecord>() == if size_of::<usize>() == 4 { 192 } else { 208 }
        && align_of::<CrowdloanRecord>() == 8,
    "the initialized payload"
);

impl From<Crowdloan<'_>> for CrowdloanRecord {
    fn from(decoded: Crowdloan<'_>) -> Self {
        let Crowdloan {
            creator,
            deposit,
            min_contribution,
            end,
            cap,
            funds_account,
            raised,
            target_address,
            call,
            finalized,
            contributors_count,
        } = decoded;
        Self {
            creator,
            deposit,
            min_contribution,
            end,
            padding_cap: [0; 4],
            cap,
            funds_account,
            raised,
            target_address: OptionalAccountId32::from(target_address),
            padding_call: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
            call: OptionKindRecord::from(call),
            finalized,
            padding_contributors_count: [0; 3],
            contributors_count,
        }
    }
}
