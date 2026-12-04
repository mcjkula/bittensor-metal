//! The type `pallet_crowdloan.CrowdloanInfo`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::{self, AccountId32};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::variants::pallet_crowdloan_crowdloan_call::{self, OptionKind};

/// The decoded fields of `pallet_crowdloan.CrowdloanInfo`.
#[derive(Debug, Clone, Copy)]
pub struct Crowdloan<'input> {
    /// The `creator` field of this event.
    pub creator: AccountId32,
    /// The `deposit` field of this event.
    pub deposit: TaoBalance,
    /// The `min_contribution` field of this event.
    pub min_contribution: TaoBalance,
    /// The `end` field of this event.
    pub end: u32,
    /// The `cap` field of this event.
    pub cap: TaoBalance,
    /// The `funds_account` field of this event.
    pub funds_account: AccountId32,
    /// The `raised` field of this event.
    pub raised: TaoBalance,
    /// The `target_address` field of this event.
    pub target_address: Option<AccountId32>,
    /// The `call` field of this event.
    pub call: OptionKind<'input>,
    /// The `finalized` field of this event.
    pub finalized: u8,
    /// The `contributors_count` field of this event.
    pub contributors_count: u32,
}

impl<'input> Crowdloan<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (creator, rest) = AccountId32::decode(rest)?;
        let (deposit, rest) = TaoBalance::decode(rest)?;
        let (min_contribution, rest) = TaoBalance::decode(rest)?;
        let (end, rest) = fixed::scalar::<u32>(rest)?;
        let (cap, rest) = TaoBalance::decode(rest)?;
        let (funds_account, rest) = AccountId32::decode(rest)?;
        let (raised, rest) = TaoBalance::decode(rest)?;
        let (target_address, rest) = account_id32::read_optional(rest)?;
        let (call, rest) = pallet_crowdloan_crowdloan_call::read(rest)?;
        let (finalized, rest) = fixed::boolean(rest)?;
        let (contributors_count, rest) = fixed::scalar::<u32>(rest)?;
        Ok((
            Self {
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
            },
            rest,
        ))
    }
}
