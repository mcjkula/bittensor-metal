//! The runtime API method `TaggedTransactionQueue::validate_transaction`.

use core::ptr::NonNull;

use c::slice::{MutSlice, Slice};
use c::status::Status;
use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::runtime_apis::tagged_transaction_queue_api::validate_transaction;

use crate::input::{self, Mirror};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::registry::sp_runtime::transaction_validity::transaction_source::TransactionSource;
use crate::registry::variants::tagged_transaction_queue_validate_transaction::ResultKindRecord;
use crate::{decode, status};

/// The C layout of the input of `TaggedTransactionQueue::validate_transaction`
/// (`BittensorMetalNodeSubtensorTaggedTransactionQueueValidateTransactionInput`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Input {
    /// The field `source`, of type `sp_runtime::transaction_validity::TransactionSource`.
    source: TransactionSource,
    /// The field `tx`, of type `fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic`.
    tx: UncheckedExtrinsic,
    /// The field `block_hash`, of type `primitive_types::H256`.
    block_hash: h256::H256,
}

const _: () = assert!(
    size_of::<Input>() == if cfg!(target_pointer_width = "64") { 56 } else { 44 },
    "`BittensorMetalNodeSubtensorTaggedTransactionQueueValidateTransactionInput` is 56 bytes where a pointer is 8, and 44 where it is 4"
);
const _: () = assert!(
    align_of::<Input>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorTaggedTransactionQueueValidateTransactionInput` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Input {
    type Native<'call> = validate_transaction::Input<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let source = unsafe { self.source.native(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let tx = unsafe { self.tx.native(lent) }?;
        let block_hash = self.block_hash;
        Ok(validate_transaction::Input { source, tx, block_hash })
    }
}

/// Writes the encoded inputs of `TaggedTransactionQueue::validate_transaction` to `output`, and
/// the length of the encoding to `output_written`.
///
/// # Safety
///
/// `inputs`, when not null, is valid for a read of one [`Input`], and each sequence it lends is
/// valid for reads of its items; `output` is valid for writes of its length; `output_written`,
/// when not null, is valid for a write of one `usize`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_tagged_transaction_queue_validate_transaction_encode(
    inputs: Option<NonNull<Input>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller guarantees what `encode` requires of each pointer.
    status::from_result(unsafe { input::encode(inputs, output, output_written) })
}
/// Decodes the SCALE result of `TaggedTransactionQueue::validate_transaction`.
///
/// # Safety
///
/// The non-null, nonempty input is readable and stable. The non-null destination is writable
/// for one result. The input remains readable and unwritten through every use of the result.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_runtime_api_tagged_transaction_queue_validate_transaction_decode(
    encoded: Slice,
    output_value: Option<NonNull<ResultKindRecord>>,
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
    output_value: Option<NonNull<ResultKindRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the bytes and the writable result.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            validate_transaction::decode(input).map(ResultKindRecord::from)
        })
    }
}
