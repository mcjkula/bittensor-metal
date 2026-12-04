//! The readers for tags 160 through 175.

use crate::events::subtensor_module::Event;
use crate::events::subtensor_module::payloads_20::{
    GammaDepositClosed, GammaDepositDailySpendCapSet, GammaDepositSpenderSet, GammaMinted,
    GammaMoved, GammaSpendSkipped, GammaSpent, ServiceSet,
};
use crate::events::subtensor_module::payloads_21::{
    GammaDeposited, GammaEmissionMinted, GammaTransferred, GammaWithdrawn,
    MaxTimelockedCommitsPerHotkeySet, MechWeightDelegateSet, ServiceRemoved,
    SubnetGammaEmissionSet,
};
use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::{self, AccountId32};
use crate::registry::sp_runtime::dispatch_error;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::{self, GammaBalance};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::{
    pallet_subtensor_pallet_event_view_subnet_gamma_emission_set_shares, system_extrinsic_data,
};

/// Reads the payload of a tag from 160 through 175.
pub(crate) fn read(tag: u8, rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    match tag {
        160 => read_160(rest),
        161 => read_161(rest),
        162 => read_162(rest),
        163 => read_163(rest),
        164 => read_164(rest),
        165 => read_165(rest),
        166 => read_166(rest),
        167 => read_167(rest),
        168 => read_168(rest),
        169 => read_169(rest),
        170 => read_170(rest),
        171 => read_171(rest),
        172 => read_172(rest),
        173 => read_173(rest),
        174 => read_174(rest),
        175 => read_175(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `GammaMinted`.
fn read_160(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (daily_spend_cap, rest) = gamma_balance::read_optional(rest)?;
    let (tao, rest) = TaoBalance::decode(rest)?;
    let (alpha, rest) = AlphaBalance::decode(rest)?;
    let (value, rest) = TaoBalance::decode(rest)?;
    let (gamma, rest) = GammaBalance::decode(rest)?;
    Ok((
        Event::GammaMinted(GammaMinted {
            netuid,
            coldkey,
            hotkey,
            daily_spend_cap,
            tao,
            alpha,
            value,
            gamma,
        }),
        rest,
    ))
}

/// Reads the fields of `GammaMoved`.
fn read_161(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (origin_hotkey, rest) = AccountId32::decode(rest)?;
    let (destination_hotkey, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = GammaBalance::decode(rest)?;
    Ok((
        Event::GammaMoved(GammaMoved {
            netuid,
            coldkey,
            origin_hotkey,
            destination_hotkey,
            amount,
        }),
        rest,
    ))
}

/// Reads the fields of `GammaDepositClosed`.
fn read_162(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::GammaDepositClosed(GammaDepositClosed { netuid, coldkey, hotkey }), rest))
}

/// Reads the fields of `GammaDepositSpenderSet`.
fn read_163(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (spender, rest) = AccountId32::decode(rest)?;
    Ok((
        Event::GammaDepositSpenderSet(GammaDepositSpenderSet { netuid, coldkey, hotkey, spender }),
        rest,
    ))
}

/// Reads the fields of `GammaDepositDailySpendCapSet`.
fn read_164(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (daily_spend_cap, rest) = gamma_balance::read_optional(rest)?;
    Ok((
        Event::GammaDepositDailySpendCapSet(GammaDepositDailySpendCapSet {
            netuid,
            coldkey,
            hotkey,
            daily_spend_cap,
        }),
        rest,
    ))
}

/// Reads the fields of `GammaSpent`.
fn read_165(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (service, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = GammaBalance::decode(rest)?;
    Ok((Event::GammaSpent(GammaSpent { netuid, hotkey, service, amount }), rest))
}

/// Reads the fields of `GammaSpendSkipped`.
fn read_166(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (spender, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = GammaBalance::decode(rest)?;
    let (reference, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
    let (reason, rest) = dispatch_error::read(rest)?;
    Ok((
        Event::GammaSpendSkipped(GammaSpendSkipped {
            netuid,
            hotkey,
            spender,
            amount,
            reference,
            reason,
        }),
        rest,
    ))
}

/// Reads the fields of `ServiceSet`.
fn read_167(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (url, rest) = system_extrinsic_data::Cursor::read_event(rest)?;
    Ok((Event::ServiceSet(ServiceSet { netuid, hotkey, url }), rest))
}

/// Reads the fields of `ServiceRemoved`.
fn read_168(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    Ok((Event::ServiceRemoved(ServiceRemoved { netuid, hotkey }), rest))
}

/// Reads the fields of `SubnetGammaEmissionSet`.
fn read_169(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (shares, rest) =
        pallet_subtensor_pallet_event_view_subnet_gamma_emission_set_shares::Cursor::read_event(
            rest,
        )?;
    Ok((Event::SubnetGammaEmissionSet(SubnetGammaEmissionSet { netuid, shares }), rest))
}

/// Reads the fields of `GammaEmissionMinted`.
fn read_170(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (target, rest) = NetUid::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (alpha_sold, rest) = AlphaBalance::decode(rest)?;
    let (tao, rest) = TaoBalance::decode(rest)?;
    let (alpha, rest) = AlphaBalance::decode(rest)?;
    let (value, rest) = TaoBalance::decode(rest)?;
    let (gamma, rest) = GammaBalance::decode(rest)?;
    Ok((
        Event::GammaEmissionMinted(GammaEmissionMinted {
            netuid,
            target,
            coldkey,
            hotkey,
            alpha_sold,
            tao,
            alpha,
            value,
            gamma,
        }),
        rest,
    ))
}

/// Reads the fields of `MaxTimelockedCommitsPerHotkeySet`.
fn read_171(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (field_0, rest) = NetUid::decode(rest)?;
    let (field_1, rest) = fixed::scalar::<u8>(rest)?;
    Ok((
        Event::MaxTimelockedCommitsPerHotkeySet(MaxTimelockedCommitsPerHotkeySet {
            field_0,
            field_1,
        }),
        rest,
    ))
}

/// Reads the fields of `MechWeightDelegateSet`.
fn read_172(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (mecid, rest) = MechId::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (delegate, rest) = account_id32::read_optional(rest)?;
    Ok((
        Event::MechWeightDelegateSet(MechWeightDelegateSet { netuid, mecid, hotkey, delegate }),
        rest,
    ))
}

/// Reads the fields of `GammaDeposited`.
fn read_173(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (daily_spend_cap, rest) = gamma_balance::read_optional(rest)?;
    let (amount, rest) = GammaBalance::decode(rest)?;
    Ok((
        Event::GammaDeposited(GammaDeposited { netuid, coldkey, hotkey, daily_spend_cap, amount }),
        rest,
    ))
}

/// Reads the fields of `GammaWithdrawn`.
fn read_174(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (coldkey, rest) = AccountId32::decode(rest)?;
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = GammaBalance::decode(rest)?;
    Ok((Event::GammaWithdrawn(GammaWithdrawn { netuid, coldkey, hotkey, amount }), rest))
}

/// Reads the fields of `GammaTransferred`.
fn read_175(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (origin_coldkey, rest) = AccountId32::decode(rest)?;
    let (destination_coldkey, rest) = AccountId32::decode(rest)?;
    let (origin_hotkey, rest) = account_id32::read_optional(rest)?;
    let (destination_hotkey, rest) = account_id32::read_optional(rest)?;
    let (amount, rest) = GammaBalance::decode(rest)?;
    Ok((
        Event::GammaTransferred(GammaTransferred {
            netuid,
            origin_coldkey,
            destination_coldkey,
            origin_hotkey,
            destination_hotkey,
            amount,
        }),
        rest,
    ))
}
