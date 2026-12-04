//! The C storage interface of `TransactionPayment::StorageVersion`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::registry::pallet_transaction_payment::releases;
use runtime_interface::storage::transaction_payment::storage_version;

use crate::{decode, status, storage};

/// The header's `BittensorMetalNodeSubtensorPalletTransactionPaymentReleases`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Releases {
    /// The SCALE index of the decoded variant.
    pub kind: releases::Releases,
}

const _: () = assert!(size_of::<Releases>() == 1 && align_of::<Releases>() == 1, "one C tag byte");

/// Decodes the entire SCALE encoding of the `TransactionPayment::StorageVersion` stored value.
///
/// # Safety
///
/// The non-null, nonempty input is readable and remains stable. A non-null destination holds
/// one writable value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_transaction_payment_storage_version_decode(
    encoded: Slice,
    output_value: Option<NonNull<Releases>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable destination.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the variant.
///
/// # Safety
///
/// The caller lends the input and writable destination.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<Releases>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable destination.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            storage_version::decode(input).map(|kind| Releases { kind })
        })
    }
}
/// Writes the storage key of `TransactionPayment::StorageVersion` and reports its length.
///
/// # Safety
///
/// When `output.len` is nonzero and its pointer is non-null, the referenced bytes are writable.
/// A non-null `output_written` is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_transaction_payment_storage_version_encode(
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees both destinations for this call.
    status::from_result(unsafe {
        storage::write_key(
            storage_version::encode_into,
            storage_version::KEY.len(),
            output,
            output_written,
        )
    })
}
