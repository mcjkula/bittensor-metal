//! The type `pallet_subtensor.subnets.subnet.NetworkRegistrationInfo`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity::{self, OptionKind};

/// The decoded fields of `pallet_subtensor.subnets.subnet.NetworkRegistrationInfo`.
#[derive(Debug, Clone, Copy)]
pub struct NetworkRegistration<'input> {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `mechid` field of this event.
    pub mechid: u16,
    /// The `identity` field of this event.
    pub identity: OptionKind<'input>,
    /// The `lock_amount` field of this event.
    pub lock_amount: TaoBalance,
    /// The `median_subnet_alpha_price` field of this event.
    pub median_subnet_alpha_price: FixedU128,
    /// The `registration_block` field of this event.
    pub registration_block: u64,
    /// The `lock_id` field of this event.
    pub lock_id: u32,
}

impl<'input> NetworkRegistration<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (coldkey, rest) = AccountId32::decode(rest)?;
        let (hotkey, rest) = AccountId32::decode(rest)?;
        let (mechid, rest) = fixed::scalar::<u16>(rest)?;
        let (identity, rest) =
            pallet_subtensor_pallet_event_view_network_registration_queued_identity::read(rest)?;
        let (lock_amount, rest) = TaoBalance::decode(rest)?;
        let (median_subnet_alpha_price, rest) = FixedU128::decode(rest)?;
        let (registration_block, rest) = fixed::scalar::<u64>(rest)?;
        let (lock_id, rest) = fixed::scalar::<u32>(rest)?;
        Ok((
            Self {
                coldkey,
                hotkey,
                mechid,
                identity,
                lock_amount,
                median_subnet_alpha_price,
                registration_block,
                lock_id,
            },
            rest,
        ))
    }
}
