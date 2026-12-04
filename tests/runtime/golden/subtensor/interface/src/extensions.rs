//! The encodings of transaction extensions.

pub mod charge_transaction_payment;
pub mod check_genesis;
pub mod check_metadata_hash;
pub mod check_mortality;
pub mod check_non_zero_sender;
pub mod check_nonce;
pub mod check_shielded_tx_validity;
pub mod check_spec_version;
pub mod check_tx_version;
pub mod check_weight;
pub mod drand_priority;
pub mod subtensor_transaction_extension;
pub mod sudo_transaction_extension;

use runtime::extrinsic::era::Era;

use crate::input::{self, EncodeError};

/// Writes an Era and returns the tail of the output.
pub(crate) fn write_era(era: Era, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
    let (wire, len) = era.to_wire();
    let bytes = wire.get(..len).ok_or(EncodeError::OutputTooSmall)?;
    input::write_bytes(bytes, output)
}
