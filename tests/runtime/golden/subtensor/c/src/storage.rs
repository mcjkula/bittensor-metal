//! Storage entries by pallet.

pub mod admin_utils;
pub mod alpha_assets;
pub mod aura;
pub mod balances;
pub mod base_fee;
pub mod commitments;
pub mod contracts;
pub mod crowdloan;
pub mod drand;
pub mod ethereum;
pub mod evm;
pub mod evm_chain_id;
pub mod grandpa;
pub mod hashed_accounts;
pub mod limit_orders;
pub mod mev_shield;
pub mod multisig;
pub mod preimage;
pub mod proxy;
pub mod randomness_collective_flip;
pub mod safe_mode;
pub mod scheduler;
pub mod subtensor_module;
pub mod sudo;
pub mod swap;
pub mod system;
pub mod timestamp;
pub mod transaction_payment;

use core::ptr::NonNull;

use c::range::{self, Extent, Separated};
use c::slice::{self, MutSlice};
use c::status::Status;
use scale::output::EncodeError;

/// Admits the output and the length destination against each other and all key inputs.
fn admit_key_outputs<const BORROWED: usize>(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
    borrowed: [Extent; BORROWED],
) -> Result<(NonNull<usize>, Separated), Status> {
    let slot = slice::unaligned(output_written).map_err(Status::pointer)?;
    let separated = range::admit([output.extent(), Extent::pointee(Some(slot))], borrowed)
        .map_err(Status::ranges)?;
    Ok((slot, separated))
}

/// Writes a generated storage key and publishes its required length.
///
/// # Safety
///
/// The slot and the output are writable and were admitted together with everything
/// the encoder reads.
unsafe fn write_admitted_key<F: FnOnce(&mut [u8]) -> Result<usize, EncodeError>>(
    encode: F,
    required: usize,
    output: MutSlice,
    slot: NonNull<usize>,
    separated: Separated,
) -> Result<(), Status> {
    if output.len < required {
        // SAFETY: the length destination is admitted, separate from the output, and writable.
        unsafe { slot.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the destinations are disjoint, and the caller lends at least `required` bytes.
    let target = unsafe { output.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
    let result = match encode(target) {
        Ok(_) => Ok(()),
        Err(EncodeError::OutputTooSmall) => Err(Status::OutputTooSmall),
    };
    // SAFETY: the length destination is admitted, separate from the output, and writable.
    unsafe { slot.write_unaligned(required) };
    result
}

/// Writes a storage key without input and publishes its required length.
///
/// # Safety
///
/// A non-null length destination is writable. The non-null output is writable for the
/// full extent it lends.
pub(crate) unsafe fn write_key<F: FnOnce(&mut [u8]) -> Result<usize, EncodeError>>(
    encode: F,
    required: usize,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let (slot, separated) = admit_key_outputs(output, output_written, [])?;
    // SAFETY: the destinations are admitted and the caller lends them for writing.
    unsafe { write_admitted_key(encode, required, output, slot, separated) }
}

/// Admits a fixed map key and writes its complete storage encoding.
///
/// # Safety
///
/// A non-null `key` has readable storage for one initialized `K`. A non-null length destination is
/// writable. The non-null output is writable for the full extent it lends.
pub(crate) unsafe fn write_map_key<K, F: FnOnce(&K, &mut [u8]) -> Result<usize, EncodeError>>(
    key: Option<NonNull<K>>,
    encode: F,
    required: usize,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let admitted = slice::aligned(key).map_err(|_failure| Status::InvalidArgument)?;
    let borrowed = [Extent::pointee(Some(admitted))];
    let (slot, separated) = admit_key_outputs(output, output_written, borrowed)?;
    // SAFETY: the key is aligned and disjoint from the outputs, and the caller lends its fields.
    let value = unsafe { admitted.as_ref() };
    // SAFETY: the caller lends both destinations and their ranges are admitted.
    unsafe { write_admitted_key(|target| encode(value, target), required, output, slot, separated) }
}
