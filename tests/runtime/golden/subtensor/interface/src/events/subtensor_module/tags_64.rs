//! The readers for tags 64 through 79.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_8::{
    ColdkeySwapAnnounced, ColdkeySwapReset, HotkeySwapped, MaxDelegateTakeSet, MinDelegateTakeSet,
    NetworkLockCostReductionIntervalSet, TakeDecreased, TakeIncreased,
};
use crate::events::subtensor_module::payloads_9::{
    AllBalanceUnstakedAndTransferredToNewColdkey, ArbitrationPeriodExtended, ChainIdentitySet,
    ColdkeySwapDisputed, ColdkeySwapped, SetChildren, SetChildrenScheduled, SubnetIdentitySet,
};
use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::pallet_subtensor_pallet_event_view_set_children_scheduled_field3::Cursor;

/// Reads the payload of a tag from 64 through 79.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        64 => read_64(rest),
        65 => read_65(rest),
        66 => read_66(rest),
        67 => read_67(rest),
        68 => read_68(rest),
        69 => read_69(rest),
        70 => read_70(rest),
        71 => read_71(rest),
        72 => read_72(rest),
        73 => read_73(rest),
        74 => read_74(rest),
        75 => read_75(rest),
        76 => read_76(rest),
        77 => read_77(rest),
        78 => read_78(rest),
        79 => read_79(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `NetworkLockCostReductionIntervalSet`.
fn read_64(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u64>(rest)?;
    Ok((
        Event::NetworkLockCostReductionIntervalSet(NetworkLockCostReductionIntervalSet { value }),
        rest,
    ))
}

/// Reads the fields of `TakeDecreased`.
fn read_65(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    let (field_2, rest) = PerU16::decode(rest)?;
    Ok((Event::TakeDecreased(TakeDecreased { field_0, field_1, field_2 }), rest))
}

/// Reads the fields of `TakeIncreased`.
fn read_66(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    let (field_2, rest) = PerU16::decode(rest)?;
    Ok((Event::TakeIncreased(TakeIncreased { field_0, field_1, field_2 }), rest))
}

/// Reads the fields of `HotkeySwapped`.
fn read_67(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (old_hotkey, rest) = AccountId32::decode(rest)?;
    let (new_hotkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::HotkeySwapped(HotkeySwapped { coldkey, old_hotkey, new_hotkey }), rest))
}

/// Reads the fields of `MaxDelegateTakeSet`.
fn read_68(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = PerU16::decode(rest)?;
    Ok((Event::MaxDelegateTakeSet(MaxDelegateTakeSet { value }), rest))
}

/// Reads the fields of `MinDelegateTakeSet`.
fn read_69(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = PerU16::decode(rest)?;
    Ok((Event::MinDelegateTakeSet(MinDelegateTakeSet { value }), rest))
}

/// Reads the fields of `ColdkeySwapAnnounced`.
fn read_70(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (new_coldkey_hash, rest) = h256::H256::decode(rest)?;
    Ok((Event::ColdkeySwapAnnounced(ColdkeySwapAnnounced { who, new_coldkey_hash }), rest))
}

/// Reads the fields of `ColdkeySwapReset`.
fn read_71(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    Ok((Event::ColdkeySwapReset(ColdkeySwapReset { who }), rest))
}

/// Reads the fields of `ColdkeySwapped`.
fn read_72(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (old_coldkey, rest) = AccountId32::decode(rest)?;
    let (new_coldkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::ColdkeySwapped(ColdkeySwapped { old_coldkey, new_coldkey }), rest))
}

/// Reads the fields of `ColdkeySwapDisputed`.
fn read_73(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::ColdkeySwapDisputed(ColdkeySwapDisputed { coldkey }), rest))
}

/// Reads the fields of `AllBalanceUnstakedAndTransferredToNewColdkey`.
fn read_74(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (current_coldkey, rest) = AccountId32::decode(rest)?;
    let (new_coldkey, rest) = AccountId32::decode(rest)?;
    let (total_balance, rest) = TaoBalance::decode(rest)?;
    Ok((
        Event::AllBalanceUnstakedAndTransferredToNewColdkey(
            AllBalanceUnstakedAndTransferredToNewColdkey {
                current_coldkey,
                new_coldkey,
                total_balance,
            },
        ),
        rest,
    ))
}

/// Reads the fields of `ArbitrationPeriodExtended`.
fn read_75(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::ArbitrationPeriodExtended(ArbitrationPeriodExtended { coldkey }), rest))
}

/// Reads the fields of `SetChildrenScheduled`.
fn read_76(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = NetUid::decode(rest)?;
    let (field_2, rest) = fixed::scalar::<u64>(rest)?;
    let (field_3, rest) = Cursor::read_event(rest)?;
    Ok((
        Event::SetChildrenScheduled(SetChildrenScheduled { field_0, field_1, field_2, field_3 }),
        rest,
    ))
}

/// Reads the fields of `SetChildren`.
fn read_77(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = NetUid::decode(rest)?;
    let (field_2, rest) = Cursor::read_event(rest)?;
    Ok((Event::SetChildren(SetChildren { field_0, field_1, field_2 }), rest))
}

/// Reads the fields of `ChainIdentitySet`.
fn read_78(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = AccountId32::decode(rest)?;
    Ok((Event::ChainIdentitySet(ChainIdentitySet { value }), rest))
}

/// Reads the fields of `SubnetIdentitySet`.
fn read_79(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = NetUid::decode(rest)?;
    Ok((Event::SubnetIdentitySet(SubnetIdentitySet { value }), rest))
}
