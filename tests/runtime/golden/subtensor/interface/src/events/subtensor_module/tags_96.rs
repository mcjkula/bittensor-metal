//! The readers for tags 96 through 111.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_12::{
    AlphaBurned, AlphaRecycled, CommitRevealEnabled, CommitRevealPeriodsSet, Crv3WeightsRevealed,
    EvmKeyAssociated, FirstEmissionBlockNumberSet, HotkeySwappedOnSubnet,
};
use crate::events::subtensor_module::payloads_13::{
    AutoStakeAdded, CommitRevealVersionSet, IncentiveAlphaEmittedToMiners, SubnetLeaseCreated,
    SubnetLeaseTerminated, SymbolUpdated, TimelockedWeightsCommitted, TimelockedWeightsRevealed,
};
use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::{h160, h256};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;
use crate::registry::variants::pallet_subtensor_pallet_event_view_subnet_lease_created_end_block;
use crate::sequence::{
    pallet_subtensor_pallet_event_view_incentive_alpha_emitted_to_miners_emissions,
    system_extrinsic_data,
};

/// Reads the payload of a tag from 96 through 111.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        96 => read_96(rest),
        97 => read_97(rest),
        98 => read_98(rest),
        99 => read_99(rest),
        100 => read_100(rest),
        101 => read_101(rest),
        102 => read_102(rest),
        103 => read_103(rest),
        104 => read_104(rest),
        105 => read_105(rest),
        106 => read_106(rest),
        107 => read_107(rest),
        108 => read_108(rest),
        109 => read_109(rest),
        110 => read_110(rest),
        111 => read_111(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `FirstEmissionBlockNumberSet`.
fn read_96(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::FirstEmissionBlockNumberSet(FirstEmissionBlockNumberSet { field_0, field_1 }), rest))
}

/// Reads the fields of `AlphaRecycled`.
fn read_97(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    let (field_2, rest) = AlphaBalance::decode(rest)?;
    let (field_3, rest) = NetUid::decode(rest)?;
    Ok((Event::AlphaRecycled(AlphaRecycled { field_0, field_1, field_2, field_3 }), rest))
}

/// Reads the fields of `AlphaBurned`.
fn read_98(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    let (field_2, rest) = AlphaBalance::decode(rest)?;
    let (field_3, rest) = NetUid::decode(rest)?;
    Ok((Event::AlphaBurned(AlphaBurned { field_0, field_1, field_2, field_3 }), rest))
}

/// Reads the fields of `EvmKeyAssociated`.
fn read_99(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (evm_key, rest) = h160::H160::decode(rest)?;
    let (block_associated, rest) = fixed::scalar::<u64>(rest)?;
    Ok((
        Event::EvmKeyAssociated(EvmKeyAssociated { netuid, hotkey, evm_key, block_associated }),
        rest,
    ))
}

/// Reads the fields of `CRV3WeightsRevealed`.
fn read_100(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    Ok((Event::Crv3WeightsRevealed(Crv3WeightsRevealed { field_0, field_1 }), rest))
}

/// Reads the fields of `CommitRevealPeriodsSet`.
fn read_101(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::CommitRevealPeriodsSet(CommitRevealPeriodsSet { field_0, field_1 }), rest))
}

/// Reads the fields of `CommitRevealEnabled`.
fn read_102(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::boolean(rest)?;
    Ok((Event::CommitRevealEnabled(CommitRevealEnabled { field_0, field_1 }), rest))
}

/// Reads the fields of `HotkeySwappedOnSubnet`.
fn read_103(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (old_hotkey, rest) = AccountId32::decode(rest)?;
    let (new_hotkey, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    Ok((
        Event::HotkeySwappedOnSubnet(HotkeySwappedOnSubnet {
            coldkey,
            old_hotkey,
            new_hotkey,
            netuid,
        }),
        rest,
    ))
}

/// Reads the fields of `SubnetLeaseCreated`.
fn read_104(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (beneficiary, rest) = AccountId32::decode(rest)?;
    let (lease_id, rest) = fixed::scalar::<u32>(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    let (end_block, rest) =
        pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::read(rest)?;
    Ok((
        Event::SubnetLeaseCreated(SubnetLeaseCreated { beneficiary, lease_id, netuid, end_block }),
        rest,
    ))
}

/// Reads the fields of `SubnetLeaseTerminated`.
fn read_105(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (beneficiary, rest) = AccountId32::decode(rest)?;
    let (netuid, rest) = NetUid::decode(rest)?;
    Ok((Event::SubnetLeaseTerminated(SubnetLeaseTerminated { beneficiary, netuid }), rest))
}

/// Reads the fields of `SymbolUpdated`.
fn read_106(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (symbol, rest) = system_extrinsic_data::Cursor::read_event(rest)?;
    Ok((Event::SymbolUpdated(SymbolUpdated { netuid, symbol }), rest))
}

/// Reads the fields of `CommitRevealVersionSet`.
fn read_107(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (value, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::CommitRevealVersionSet(CommitRevealVersionSet { value }), rest))
}

/// Reads the fields of `TimelockedWeightsCommitted`.
fn read_108(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = AccountId32::decode(rest)?;
    let (field_1, rest) = NetUidStorageIndex::decode(rest)?;
    let (field_2, rest) = h256::H256::decode(rest)?;
    let (field_3, rest) = fixed::scalar::<u64>(rest)?;
    Ok((
        Event::TimelockedWeightsCommitted(TimelockedWeightsCommitted {
            field_0,
            field_1,
            field_2,
            field_3,
        }),
        rest,
    ))
}

/// Reads the fields of `TimelockedWeightsRevealed`.
fn read_109(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUidStorageIndex::decode(rest)?;
    let (field_1, rest) = AccountId32::decode(rest)?;
    Ok((Event::TimelockedWeightsRevealed(TimelockedWeightsRevealed { field_0, field_1 }), rest))
}

/// Reads the fields of `AutoStakeAdded`.
fn read_110(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (destination, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (owner, rest) = AccountId32::decode(rest)?;
    let (incentive, rest) = AlphaBalance::decode(rest)?;
    Ok((
        Event::AutoStakeAdded(AutoStakeAdded { netuid, destination, hotkey, owner, incentive }),
        rest,
    ))
}

/// Reads the fields of `IncentiveAlphaEmittedToMiners`.
fn read_111(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUidStorageIndex::decode(rest)?;
    let (emissions, rest) = pallet_subtensor_pallet_event_view_incentive_alpha_emitted_to_miners_emissions::Cursor::read_event(rest)?;
    Ok((
        Event::IncentiveAlphaEmittedToMiners(IncentiveAlphaEmittedToMiners { netuid, emissions }),
        rest,
    ))
}
