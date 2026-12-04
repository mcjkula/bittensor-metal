//! The C storage interface of `Ethereum::Pending`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::storage::ethereum::pending::{self, Key, Pending};

use crate::registry::ethereum::receipt::receipt_v4::ReceiptV4Record;
use crate::registry::ethereum::transaction::transaction_v3::TransactionV3Record;
use crate::registry::fp_rpc::transaction_status::TransactionStatusRecord;
use crate::{decode, status, storage};

/// The fixed C fields of the `PendingRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct PendingRecord {
    /// The `field_0` field of this event.
    pub field_0: TransactionV3Record,
    /// The `field_1` field of this event.
    pub field_1: TransactionStatusRecord,
    /// The `field_2` field of this event.
    pub field_2: ReceiptV4Record,
}

const _: () = assert!(
    size_of::<PendingRecord>() == if size_of::<usize>() == 4 { 1032 } else { 1136 }
        && align_of::<PendingRecord>() == 8,
    "the initialized payload"
);

impl From<Pending<'_>> for PendingRecord {
    fn from(decoded: Pending<'_>) -> Self {
        let Pending { field_0, field_1, field_2 } = decoded;
        Self {
            field_0: TransactionV3Record::from(field_0),
            field_1: TransactionStatusRecord::from(field_1),
            field_2: ReceiptV4Record::from(field_2),
        }
    }
}
/// Decodes the SCALE result of `Ethereum::Pending`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_ethereum_pending_decode(
    encoded: Slice,
    output_value: Option<NonNull<PendingRecord>>,
) -> Status {
    // SAFETY: the caller lends the bytes and the writable result.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the result.
///
/// # Safety
///
/// The caller lends the bytes and writable result.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<PendingRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            pending::decode(input).map(PendingRecord::from)
        })
    }
}
/// Writes the storage key of `Ethereum::Pending` and reports its length.
///
/// # Safety
///
/// A non-null `key` has readable storage for one `Key`. When `output.len` is nonzero and its
/// pointer is non-null, the bytes are writable. A non-null `output_written` is valid for one
/// `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_storage_ethereum_pending_encode(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller lends the key and the two destinations.
    status::from_result(unsafe { encode_key(key, output, output_written) })
}

/// Admits the key and outputs, then writes the encoded storage key.
///
/// # Safety
///
/// The caller lends the key and both destinations.
unsafe fn encode_key(
    key: Option<NonNull<Key>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the key and the two destinations.
    unsafe {
        storage::write_map_key(
            key,
            |key, target| pending::encode_into(*key, target),
            pending::KEY_BYTES,
            output,
            output_written,
        )
    }
}
