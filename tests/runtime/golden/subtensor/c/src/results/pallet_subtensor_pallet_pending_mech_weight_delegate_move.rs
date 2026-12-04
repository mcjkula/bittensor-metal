//! The C layout
//! `BittensorMetalNodeSubtensorPalletSubtensorPalletPendingMechWeightDelegateMove`.

use runtime_interface::registry::pallet_subtensor::pallet::pending_mech_weight_delegate_move;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::registry::sp_core::crypto::account_id32::OptionalAccountId32;

/// The frozen C layout
/// `BittensorMetalNodeSubtensorPalletSubtensorPalletPendingMechWeightDelegateMove`.
#[repr(C)]
pub struct PendingMechWeightDelegateMove {
    /// The decoded `uid` field.
    pub uid: u16,
    /// The decoded `destination` field.
    pub destination: AccountId32,
    /// The decoded `delegate` field.
    pub delegate: OptionalAccountId32,
    /// The initialized alignment bytes at the end of the record.
    pub tail_padding: [u8; 1],
}

const _: () = {
    assert!(
        size_of::<PendingMechWeightDelegateMove>() == 68
            && align_of::<PendingMechWeightDelegateMove>() == 2,
        "the frozen C size and alignment"
    );
    assert!(core::mem::offset_of!(PendingMechWeightDelegateMove, uid) == 0, "the frozen C offset");
    assert!(
        core::mem::offset_of!(PendingMechWeightDelegateMove, destination) == 2,
        "the frozen C offset"
    );
    assert!(
        core::mem::offset_of!(PendingMechWeightDelegateMove, delegate) == 34,
        "the frozen C offset"
    );
};

impl From<pending_mech_weight_delegate_move::PendingMechWeightDelegateMove>
    for PendingMechWeightDelegateMove
{
    fn from(value: pending_mech_weight_delegate_move::PendingMechWeightDelegateMove) -> Self {
        Self {
            uid: value.uid,
            destination: value.destination,
            delegate: OptionalAccountId32::from(value.delegate),
            tail_padding: [0; 1],
        }
    }
}
