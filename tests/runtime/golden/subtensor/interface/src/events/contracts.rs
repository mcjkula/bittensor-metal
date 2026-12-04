//! The events of the `Contracts` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_contracts::origin::{self, Origin};
use crate::registry::primitive_types::h256;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::sequence::system_extrinsic_data::Cursor;

/// The events of the `Contracts` pallet.
#[derive(Debug, Clone, Copy)]
pub enum Event<'input> {
    /// The upstream `Instantiated` variant.
    Instantiated {
        /// The `deployer` field of this event.
        deployer: AccountId32,
        /// The `contract` field of this event.
        contract: AccountId32,
    },
    /// The upstream `Terminated` variant.
    Terminated {
        /// The `contract` field of this event.
        contract: AccountId32,
        /// The `beneficiary` field of this event.
        beneficiary: AccountId32,
    },
    /// The upstream `CodeStored` variant.
    CodeStored {
        /// The `code_hash` field of this event.
        code_hash: h256::H256,
        /// The `deposit_held` field of this event.
        deposit_held: TaoBalance,
        /// The `uploader` field of this event.
        uploader: AccountId32,
    },
    /// The upstream `ContractEmitted` variant.
    ContractEmitted {
        /// The `contract` field of this event.
        contract: AccountId32,
        /// The `data` field of this event.
        data: Cursor<'input>,
    },
    /// The upstream `CodeRemoved` variant.
    CodeRemoved {
        /// The `code_hash` field of this event.
        code_hash: h256::H256,
        /// The `deposit_released` field of this event.
        deposit_released: TaoBalance,
        /// The `remover` field of this event.
        remover: AccountId32,
    },
    /// The upstream `ContractCodeUpdated` variant.
    ContractCodeUpdated {
        /// The `contract` field of this event.
        contract: AccountId32,
        /// The `new_code_hash` field of this event.
        new_code_hash: h256::H256,
        /// The `old_code_hash` field of this event.
        old_code_hash: h256::H256,
    },
    /// The upstream `Called` variant.
    Called {
        /// The `caller` field of this event.
        caller: Origin,
        /// The `contract` field of this event.
        contract: AccountId32,
    },
    /// The upstream `DelegateCalled` variant.
    DelegateCalled {
        /// The `contract` field of this event.
        contract: AccountId32,
        /// The `code_hash` field of this event.
        code_hash: h256::H256,
    },
    /// The upstream `StorageDepositTransferredAndHeld` variant.
    StorageDepositTransferredAndHeld {
        /// The `from` field of this event.
        from: AccountId32,
        /// The `to` field of this event.
        to: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `StorageDepositTransferredAndReleased` variant.
    StorageDepositTransferredAndReleased {
        /// The `from` field of this event.
        from: AccountId32,
        /// The `to` field of this event.
        to: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event<'_>, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => read_0(rest),
        1 => read_1(rest),
        2 => read_2(rest),
        3 => read_3(rest),
        4 => read_4(rest),
        5 => read_5(rest),
        6 => read_6(rest),
        7 => read_7(rest),
        8 => read_8(rest),
        9 => read_9(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Instantiated`.
fn read_0(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (deployer, rest) = AccountId32::decode(rest)?;
    let (contract, rest) = AccountId32::decode(rest)?;
    Ok((Event::Instantiated { deployer, contract }, rest))
}

/// Reads the fields of `Terminated`.
fn read_1(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (contract, rest) = AccountId32::decode(rest)?;
    let (beneficiary, rest) = AccountId32::decode(rest)?;
    Ok((Event::Terminated { contract, beneficiary }, rest))
}

/// Reads the fields of `CodeStored`.
fn read_2(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (code_hash, rest) = h256::H256::decode(rest)?;
    let (deposit_held, rest) = TaoBalance::decode(rest)?;
    let (uploader, rest) = AccountId32::decode(rest)?;
    Ok((Event::CodeStored { code_hash, deposit_held, uploader }, rest))
}

/// Reads the fields of `ContractEmitted`.
fn read_3(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (contract, rest) = AccountId32::decode(rest)?;
    let (data, rest) = Cursor::read_event(rest)?;
    Ok((Event::ContractEmitted { contract, data }, rest))
}

/// Reads the fields of `CodeRemoved`.
fn read_4(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (code_hash, rest) = h256::H256::decode(rest)?;
    let (deposit_released, rest) = TaoBalance::decode(rest)?;
    let (remover, rest) = AccountId32::decode(rest)?;
    Ok((Event::CodeRemoved { code_hash, deposit_released, remover }, rest))
}

/// Reads the fields of `ContractCodeUpdated`.
fn read_5(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (contract, rest) = AccountId32::decode(rest)?;
    let (new_code_hash, rest) = h256::H256::decode(rest)?;
    let (old_code_hash, rest) = h256::H256::decode(rest)?;
    Ok((Event::ContractCodeUpdated { contract, new_code_hash, old_code_hash }, rest))
}

/// Reads the fields of `Called`.
fn read_6(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (caller, rest) = origin::read(rest)?;
    let (contract, rest) = AccountId32::decode(rest)?;
    Ok((Event::Called { caller, contract }, rest))
}

/// Reads the fields of `DelegateCalled`.
fn read_7(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (contract, rest) = AccountId32::decode(rest)?;
    let (code_hash, rest) = h256::H256::decode(rest)?;
    Ok((Event::DelegateCalled { contract, code_hash }, rest))
}

/// Reads the fields of `StorageDepositTransferredAndHeld`.
fn read_8(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (from, rest) = AccountId32::decode(rest)?;
    let (to, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::StorageDepositTransferredAndHeld { from, to, amount }, rest))
}

/// Reads the fields of `StorageDepositTransferredAndReleased`.
fn read_9(rest: &[u8]) -> Result<(Event<'_>, &[u8]), DecodeError> {
    let (from, rest) = AccountId32::decode(rest)?;
    let (to, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::StorageDepositTransferredAndReleased { from, to, amount }, rest))
}
