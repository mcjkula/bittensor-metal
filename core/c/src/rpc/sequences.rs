//! The result exports that carry sequences of byte strings: headers and blocks, storage key
//! pages, storage changes and read proofs.
//!
//! Each measures what it needs first and writes the sequences only when every output holds it;
//! on a short output the extents still reach the caller and the status is
//! `BT_STATUS_OUTPUT_TOO_SMALL`.

use core::marker::PhantomData;
use core::mem::offset_of;
use core::ptr::NonNull;

use bittensor_rpc::response::results;
use bittensor_rpc::response::sequences::{
    self, BlockDecodeError, SequenceDecodeError, StorageChangeDecodeError, StorageChanges,
};

use crate::admission;
use crate::crypto::ecdsa::H256;
use crate::range::{Extent, Separated};
use crate::slice::{self, ByteSequenceExtent, MutSlice, SizeMutSlice, Slice};
use crate::status::Status;

/// A Substrate header (`BtRpcHeader`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Header {
    /// The parent block hash.
    pub parent_hash: H256,
    /// The block number.
    pub number: u64,
    /// The state root.
    pub state_root: H256,
    /// The extrinsics root.
    pub extrinsics_root: H256,
    /// The digest logs.
    pub digest: ByteSequenceExtent,
}

/// A Substrate block (`BtRpcBlock`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Block {
    /// The header.
    pub header: Header,
    /// The extrinsics.
    pub extrinsics: ByteSequenceExtent,
}

/// A header and whether it is present (`BtRpcOptionalHeader`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct OptionalHeader {
    /// The header; zero when absent.
    pub value: Header,
    /// One when the node returned a header, zero for `null`.
    pub present: u8,
}

/// A block and whether it is present (`BtRpcOptionalBlock`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct OptionalBlock {
    /// The block; zero when absent.
    pub value: Block,
    /// One when the node returned a block, zero for `null`.
    pub present: u8,
}

/// Writable hashes (`BtH256MutSlice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct H256MutSlice {
    /// The first hash.
    pub ptr: *mut H256,
    /// Number of hashes.
    pub len: usize,
}

/// One storage change (`BtRpcStorageChange`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct StorageChange {
    /// Index of the change set's block.
    pub block_index: usize,
    /// Bytes of the key.
    pub key_size: usize,
    /// Bytes of the value; zero when there is none.
    pub value_size: usize,
    /// One when the change sets a value, zero when it removes it.
    pub value_present: u8,
}

/// Writable storage changes (`BtRpcStorageChangeMutSlice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct StorageChangeMutSlice {
    /// The first change.
    pub ptr: *mut StorageChange,
    /// Number of changes.
    pub len: usize,
}

/// The extent of a `state_queryStorageAt` result (`BtRpcStorageChangeExtent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct StorageChangeExtent {
    /// Number of change sets, one per block.
    pub block_count: usize,
    /// Number of changes in all of them.
    pub change_count: usize,
    /// Bytes of every key and value together.
    pub byte_count: usize,
}

/// A `state_getReadProof` result (`BtRpcReadProof`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ReadProof {
    /// The block the proof is of.
    pub at: H256,
    /// The proof nodes.
    pub proof: ByteSequenceExtent,
}

/// The byte and length outputs of a block's digest logs and extrinsics.
#[derive(Debug, Clone, Copy)]
struct BlockOutputs {
    /// The digest logs.
    digest_bytes: MutSlice,
    /// Their lengths.
    digest_lengths: SizeMutSlice,
    /// The extrinsics.
    extrinsic_bytes: MutSlice,
    /// Their lengths.
    extrinsic_lengths: SizeMutSlice,
}

/// Storage change slots a caller lends, written directly through a raw pointer so uninitialized
/// caller arrays are never viewed as `&mut [StorageChange]`.
struct LentChanges<'call> {
    /// The first slot.
    start: *mut StorageChange,
    /// Number of slots.
    len: usize,
    /// Lifetime of the caller's exclusive lend.
    call: PhantomData<&'call mut [StorageChange]>,
}

const _: () = assert!(
    size_of::<Header>()
        == 3 * results::HASH_BYTES + size_of::<u64>() + size_of::<ByteSequenceExtent>()
        && size_of::<Block>() == size_of::<Header>() + size_of::<ByteSequenceExtent>()
        && size_of::<OptionalHeader>() == size_of::<Header>() + align_of::<u64>()
        && size_of::<OptionalBlock>() == size_of::<Block>() + align_of::<u64>()
        && size_of::<H256MutSlice>() == 2 * size_of::<usize>()
        && size_of::<StorageChangeMutSlice>() == 2 * size_of::<usize>()
        && size_of::<StorageChange>() == 4 * size_of::<usize>()
        && size_of::<StorageChangeExtent>() == 3 * size_of::<usize>()
        && size_of::<ReadProof>() == results::HASH_BYTES + 2 * size_of::<usize>(),
    "the sequence results keep the header's layout",
);

impl H256MutSlice {
    /// The extent of the hashes.
    fn extent(self) -> Extent {
        Extent::elements(self.ptr.cast_const(), self.len)
    }
}

impl StorageChangeMutSlice {
    /// The extent of the changes.
    fn extent(self) -> Extent {
        Extent::elements(self.ptr.cast_const(), self.len)
    }
}

impl StorageChanges for LentChanges<'_> {
    fn len(&self) -> usize {
        self.len
    }

    fn set(&mut self, index: usize, change: &sequences::StorageChange) {
        if index < self.len {
            // SAFETY: `index < self.len`, and `admitted_elements` admitted `self.len` aligned
            // slots exclusively lent for `'call`.
            let slot = unsafe { self.start.add(index) };
            // SAFETY: `slot` points to one aligned, exclusively lent element within the allocation.
            unsafe {
                slot.write(StorageChange {
                    block_index: change.block_index,
                    key_size: change.key_size,
                    value_size: change.value_size,
                    value_present: u8::from(change.value_present),
                });
            }
        }
    }
}

impl From<sequences::ByteSequenceExtent> for ByteSequenceExtent {
    fn from(extent: sequences::ByteSequenceExtent) -> Self {
        Self { count: extent.count, byte_count: extent.byte_count }
    }
}

impl From<sequences::Header> for Header {
    fn from(header: sequences::Header) -> Self {
        Self {
            parent_hash: H256 { bytes: header.parent_hash },
            number: header.number,
            state_root: H256 { bytes: header.state_root },
            extrinsics_root: H256 { bytes: header.extrinsics_root },
            digest: ByteSequenceExtent::from(header.digest),
        }
    }
}

/// Decodes the `chain_getHeader` result `json` into `out_result`, its digest logs to the start
/// of `out_digest_bytes` and their lengths into `out_digest_lengths`.
///
/// A short output leaves the outputs but the digest extent of `out_result`; `null` writes an
/// absent, zero header.
///
/// # Safety
///
/// `json` describes readable caller memory; `out_digest_bytes` and `out_digest_lengths`
/// describe writable caller memory; `out_result`, when not null and aligned, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_chain_get_header_result_decode(
    json: Slice,
    out_digest_bytes: MutSlice,
    out_digest_lengths: SizeMutSlice,
    out_result: Option<NonNull<OptionalHeader>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { header(json, out_digest_bytes, out_digest_lengths, out_result) })
}

/// Decodes the `chain_getBlock` result `json` into `out_result`.
///
/// The digest logs and extrinsics go to the starts of `out_digest_bytes` and
/// `out_extrinsic_bytes`, and their lengths into `out_digest_lengths` and
/// `out_extrinsic_lengths`. A short output leaves the outputs but the two extents of `out_result`; `null` writes an
/// absent, zero block.
///
/// # Safety
///
/// `json` describes readable caller memory; the byte and length outputs describe writable caller
/// memory; `out_result`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_chain_get_block_result_decode(
    json: Slice,
    output_digest_bytes: MutSlice,
    output_digest_lengths: SizeMutSlice,
    output_extrinsic_bytes: MutSlice,
    output_extrinsic_lengths: SizeMutSlice,
    output_result: Option<NonNull<OptionalBlock>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        block(
            json,
            &BlockOutputs {
                digest_bytes: output_digest_bytes,
                digest_lengths: output_digest_lengths,
                extrinsic_bytes: output_extrinsic_bytes,
                extrinsic_lengths: output_extrinsic_lengths,
            },
            output_result,
        )
    })
}

/// Decodes the `state_getKeysPaged` result `json`: the keys to the start of `out`, their lengths
/// into `out_lengths`, and how many and how long they are into `out_extent`.
///
/// # Safety
///
/// `json` describes readable caller memory; `out` and `out_lengths` describe writable caller
/// memory; `out_extent`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_state_get_keys_paged_result_decode(
    json: Slice,
    output: MutSlice,
    out_lengths: SizeMutSlice,
    out_extent: Option<NonNull<ByteSequenceExtent>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { keys_paged(json, output, out_lengths, out_extent) })
}

/// Decodes the `state_queryStorageAt` result `json`: the block hashes into `out_blocks`, the
/// changes into `out_changes`, their keys and values packed to the start of `out`, and the
/// counts into `out_extent`.
///
/// # Safety
///
/// `json` describes readable caller memory; `out_blocks`, `out_changes` and `out` describe
/// writable caller memory; `out_extent`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_state_query_storage_at_result_decode(
    json: Slice,
    out_blocks: H256MutSlice,
    out_changes: StorageChangeMutSlice,
    output: MutSlice,
    out_extent: Option<NonNull<StorageChangeExtent>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        query_storage_at(json, out_blocks, out_changes, output, out_extent)
    })
}

/// Decodes the `state_getReadProof` result `json` into `out_proof`, the proof nodes to the start
/// of `out` and their lengths into `out_lengths`.
///
/// A short output leaves the outputs but the proof extent of `out_proof`.
///
/// # Safety
///
/// `json` describes readable caller memory; `out` and `out_lengths` describe writable caller
/// memory; `out_proof`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_state_get_read_proof_result_decode(
    json: Slice,
    output: MutSlice,
    out_lengths: SizeMutSlice,
    out_proof: Option<NonNull<ReadProof>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { read_proof(json, output, out_lengths, out_proof) })
}

/// Whether `bytes` and `lengths` hold what `extent` needs.
const fn holds(extent: sequences::ByteSequenceExtent, bytes: usize, lengths: usize) -> bool {
    bytes >= extent.byte_count && lengths >= extent.count
}

/// Maps [`SequenceDecodeError`] to its C status.
const fn sequence_status(failure: &SequenceDecodeError) -> Status {
    match *failure {
        SequenceDecodeError::MalformedJson(parse) => crate::rpc::result_status(parse),
        SequenceDecodeError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
    }
}

/// Maps [`BlockDecodeError`] to its C status.
const fn block_status(failure: &BlockDecodeError) -> Status {
    match *failure {
        BlockDecodeError::MalformedJson(parse) => crate::rpc::result_status(parse),
        BlockDecodeError::OutputTooSmall { digest: _, extrinsics: _ } => Status::OutputTooSmall,
    }
}

/// Maps [`StorageChangeDecodeError`] to its C status.
const fn storage_change_status(failure: &StorageChangeDecodeError) -> Status {
    match *failure {
        StorageChangeDecodeError::MalformedJson(parse) => crate::rpc::result_status(parse),
        StorageChangeDecodeError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
    }
}

/// [`bt_rpc_chain_get_header_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_chain_get_header_result_decode`].
unsafe fn header(
    json: Slice,
    out_digest_bytes: MutSlice,
    out_digest_lengths: SizeMutSlice,
    out_result: Option<NonNull<OptionalHeader>>,
) -> Result<(), Status> {
    let writable =
        [out_digest_bytes.extent(), out_digest_lengths.extent(), Extent::pointee(out_result)];
    let separated = admission::separate(writable, [json.extent()])?;
    let result = slice::aligned(out_result).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    admission::admitted_elements(out_digest_lengths.ptr.cast_const(), out_digest_lengths.len)?;
    let value = match sequences::decode_chain_get_header_result(text, &mut [], &mut []) {
        Ok(None) => {
            // Zero the full struct representation, including padding bytes.
            // SAFETY: the out-parameter is admitted and separated from the other buffers.
            unsafe { result.as_ptr().write_bytes(0, 1) };
            return Ok(());
        }
        Ok(Some(value)) => value,
        Err(SequenceDecodeError::OutputTooSmall { required }) => {
            if !holds(required, out_digest_bytes.len, out_digest_lengths.len) {
                let offset = offset_of!(OptionalHeader, value.digest);
                // SAFETY: the digest extent lies inside the admitted out-parameter, which is
                // separated from the other buffers.
                let field = unsafe { member(result, offset) };
                // SAFETY: as above.
                unsafe { admission::put(field, ByteSequenceExtent::from(required)) };
                return Err(Status::OutputTooSmall);
            }
            // SAFETY: the caller lends the outputs exclusively, separated from the input, and
            // both fit the measured extent.
            let digests = unsafe {
                admission::output_zeroed(out_digest_bytes, required.byte_count, separated)
            }?;
            // SAFETY: as above; zero is a valid `usize`.
            let lengths = unsafe {
                admission::zeroed_mut_slice(
                    out_digest_lengths.ptr,
                    out_digest_lengths.len,
                    required.count,
                    separated,
                )
            }?;
            let Some(value) = sequences::decode_chain_get_header_result(text, digests, lengths)
                .map_err(|failure| sequence_status(&failure))?
            else {
                return Err(Status::RpcResultMalformed);
            };
            value
        }
        Err(SequenceDecodeError::MalformedJson(parse)) => {
            return Err(crate::rpc::result_status(parse));
        }
    };
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe {
        admission::put(
            result,
            OptionalHeader { value: Header::from(value), present: u8::from(true) },
        )
    };
    Ok(())
}

/// The member `offset` bytes into the out-parameter `base`.
///
/// # Safety
///
/// A `F` at `offset` lies inside the pointee of `base`.
const unsafe fn member<T, F>(base: NonNull<T>, offset: usize) -> NonNull<F> {
    // SAFETY: the caller guarantees the member lies inside the same pointee.
    unsafe { base.byte_add(offset) }.cast()
}

/// [`bt_rpc_chain_get_block_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_chain_get_block_result_decode`].
unsafe fn block(
    json: Slice,
    outputs: &BlockOutputs,
    out_result: Option<NonNull<OptionalBlock>>,
) -> Result<(), Status> {
    let BlockOutputs {
        digest_bytes: out_digest_bytes,
        digest_lengths: out_digest_lengths,
        extrinsic_bytes: out_extrinsic_bytes,
        extrinsic_lengths: out_extrinsic_lengths,
    } = *outputs;
    let writable = [
        out_digest_bytes.extent(),
        out_digest_lengths.extent(),
        out_extrinsic_bytes.extent(),
        out_extrinsic_lengths.extent(),
        Extent::pointee(out_result),
    ];
    let separated = admission::separate(writable, [json.extent()])?;
    let result = slice::aligned(out_result).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    admission::admitted_elements(out_digest_lengths.ptr.cast_const(), out_digest_lengths.len)?;
    admission::admitted_elements(
        out_extrinsic_lengths.ptr.cast_const(),
        out_extrinsic_lengths.len,
    )?;
    let value =
        match sequences::decode_chain_get_block_result(text, &mut [], &mut [], &mut [], &mut []) {
            Ok(None) => {
                // Zero the full struct representation, including padding bytes.
                // SAFETY: the out-parameter is admitted and separated from the other buffers.
                unsafe { result.as_ptr().write_bytes(0, 1) };
                return Ok(());
            }
            Ok(Some(value)) => value,
            Err(BlockDecodeError::OutputTooSmall { digest, extrinsics }) => {
                if !holds(digest, out_digest_bytes.len, out_digest_lengths.len)
                    || !holds(extrinsics, out_extrinsic_bytes.len, out_extrinsic_lengths.len)
                {
                    let digest_offset = offset_of!(OptionalBlock, value.header.digest);
                    let extrinsics_offset = offset_of!(OptionalBlock, value.extrinsics);
                    // SAFETY: both extents lie inside the admitted out-parameter, which is separated
                    // from the other buffers.
                    let digest_field = unsafe { member(result, digest_offset) };
                    // SAFETY: as above.
                    let extrinsics_field = unsafe { member(result, extrinsics_offset) };
                    // SAFETY: as above.
                    unsafe { admission::put(digest_field, ByteSequenceExtent::from(digest)) };
                    // SAFETY: as above.
                    unsafe {
                        admission::put(extrinsics_field, ByteSequenceExtent::from(extrinsics))
                    };
                    return Err(Status::OutputTooSmall);
                }
                // SAFETY: the caller lends the outputs exclusively, separated from every other buffer.
                unsafe { write_block(text, digest, extrinsics, outputs, separated) }?
            }
            Err(BlockDecodeError::MalformedJson(parse)) => {
                return Err(crate::rpc::result_status(parse));
            }
        };
    let complete = Block {
        header: Header::from(value.header),
        extrinsics: ByteSequenceExtent::from(value.extrinsics),
    };
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { admission::put(result, OptionalBlock { value: complete, present: u8::from(true) }) };
    Ok(())
}

/// Writes the digest and extrinsic byte sequences of a decoded block into admitted output buffers.
///
/// # Safety
///
/// `outputs` are exclusively lent and separated from `text` and from each other, as witnessed by
/// `separated`.
unsafe fn write_block(
    text: &[u8],
    digest: sequences::ByteSequenceExtent,
    extrinsics_extent: sequences::ByteSequenceExtent,
    outputs: &BlockOutputs,
    separated: Separated,
) -> Result<sequences::Block, Status> {
    // SAFETY: the caller lends the outputs exclusively, separated from every other buffer.
    let digests =
        unsafe { admission::output_zeroed(outputs.digest_bytes, digest.byte_count, separated) }?;
    // SAFETY: as above; zero is a valid `usize`.
    let digest_lengths = unsafe {
        admission::zeroed_mut_slice(
            outputs.digest_lengths.ptr,
            outputs.digest_lengths.len,
            digest.count,
            separated,
        )
    }?;
    // SAFETY: as above.
    let extrinsics = unsafe {
        admission::output_zeroed(outputs.extrinsic_bytes, extrinsics_extent.byte_count, separated)
    }?;
    // SAFETY: as above; zero is a valid `usize`.
    let extrinsic_lengths = unsafe {
        admission::zeroed_mut_slice(
            outputs.extrinsic_lengths.ptr,
            outputs.extrinsic_lengths.len,
            extrinsics_extent.count,
            separated,
        )
    }?;
    let Some(decoded) = sequences::decode_chain_get_block_result(
        text,
        digests,
        digest_lengths,
        extrinsics,
        extrinsic_lengths,
    )
    .map_err(|failure| block_status(&failure))?
    else {
        return Err(Status::RpcResultMalformed);
    };
    Ok(decoded)
}

/// [`bt_rpc_state_get_keys_paged_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_state_get_keys_paged_result_decode`].
unsafe fn keys_paged(
    json: Slice,
    output: MutSlice,
    out_lengths: SizeMutSlice,
    out_extent: Option<NonNull<ByteSequenceExtent>>,
) -> Result<(), Status> {
    let writable = [output.extent(), out_lengths.extent(), Extent::pointee(out_extent)];
    let separated = admission::separate(writable, [json.extent()])?;
    let extent = slice::aligned(out_extent).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    admission::admitted_elements(out_lengths.ptr.cast_const(), out_lengths.len)?;
    let keys = match sequences::decode_state_get_keys_paged_result(text, &mut [], &mut []) {
        Ok(keys) => keys,
        Err(SequenceDecodeError::OutputTooSmall { required }) => {
            if !holds(required, output.len, out_lengths.len) {
                // SAFETY: the out-parameter is admitted and separated from the other buffers.
                unsafe { admission::put(extent, ByteSequenceExtent::from(required)) };
                return Err(Status::OutputTooSmall);
            }
            // SAFETY: the caller lends the outputs exclusively, separated from the input.
            let bytes =
                unsafe { admission::output_zeroed(output, required.byte_count, separated) }?;
            // SAFETY: as above; zero is a valid `usize`.
            let lengths = unsafe {
                admission::zeroed_mut_slice(
                    out_lengths.ptr,
                    out_lengths.len,
                    required.count,
                    separated,
                )
            }?;
            sequences::decode_state_get_keys_paged_result(text, bytes, lengths)
                .map_err(|failure| sequence_status(&failure))?
        }
        Err(SequenceDecodeError::MalformedJson(parse)) => {
            return Err(crate::rpc::result_status(parse));
        }
    };
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { admission::put(extent, ByteSequenceExtent::from(keys)) };
    Ok(())
}

/// [`bt_rpc_state_query_storage_at_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_state_query_storage_at_result_decode`].
unsafe fn query_storage_at(
    json: Slice,
    out_blocks: H256MutSlice,
    out_changes: StorageChangeMutSlice,
    output: MutSlice,
    out_extent: Option<NonNull<StorageChangeExtent>>,
) -> Result<(), Status> {
    let writable =
        [out_blocks.extent(), out_changes.extent(), output.extent(), Extent::pointee(out_extent)];
    let separated = admission::separate(writable, [json.extent()])?;
    let extent = slice::aligned(out_extent).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    admission::admitted_elements(out_blocks.ptr.cast_const(), out_blocks.len)?;
    admission::admitted_elements(out_changes.ptr.cast_const(), out_changes.len)?;
    let mut empty_changes =
        LentChanges { start: NonNull::dangling().as_ptr(), len: 0, call: PhantomData };
    let counts = match sequences::decode_state_query_storage_at_result(
        text,
        &mut [],
        &mut empty_changes,
        &mut [],
    ) {
        Ok(counts) => counts,
        Err(StorageChangeDecodeError::OutputTooSmall { required }) => {
            let value = StorageChangeExtent {
                block_count: required.block_count,
                change_count: required.change_count,
                byte_count: required.byte_count,
            };
            let fits = out_blocks.len >= value.block_count
                && out_changes.len >= value.change_count
                && output.len >= value.byte_count;
            if !fits {
                // SAFETY: the out-parameter is admitted and separated from the other buffers.
                unsafe { admission::put(extent, value) };
                return Err(Status::OutputTooSmall);
            }
            // SAFETY: `H256` has alignment 1 and the same layout as `[u8; HASH_BYTES]`; zero is
            // valid.
            let blocks = unsafe {
                admission::zeroed_mut_slice(
                    out_blocks.ptr.cast::<[u8; results::HASH_BYTES]>(),
                    out_blocks.len,
                    value.block_count,
                    separated,
                )
            }?;
            let mut changes =
                LentChanges { start: out_changes.ptr, len: value.change_count, call: PhantomData };
            // SAFETY: the caller lends `out` exclusively, separated from the input.
            let bytes = unsafe { admission::output_zeroed(output, value.byte_count, separated) }?;
            sequences::decode_state_query_storage_at_result(text, blocks, &mut changes, bytes)
                .map_err(|failure| storage_change_status(&failure))?
        }
        Err(StorageChangeDecodeError::MalformedJson(parse)) => {
            return Err(crate::rpc::result_status(parse));
        }
    };
    let value = StorageChangeExtent {
        block_count: counts.block_count,
        change_count: counts.change_count,
        byte_count: counts.byte_count,
    };
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { admission::put(extent, value) };
    Ok(())
}

/// [`bt_rpc_state_get_read_proof_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_state_get_read_proof_result_decode`].
unsafe fn read_proof(
    json: Slice,
    output: MutSlice,
    out_lengths: SizeMutSlice,
    out_proof: Option<NonNull<ReadProof>>,
) -> Result<(), Status> {
    let writable = [output.extent(), out_lengths.extent(), Extent::pointee(out_proof)];
    let separated = admission::separate(writable, [json.extent()])?;
    let proof = slice::aligned(out_proof).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    admission::admitted_elements(out_lengths.ptr.cast_const(), out_lengths.len)?;
    let value = match sequences::decode_state_get_read_proof_result(text, &mut [], &mut []) {
        Ok(value) => value,
        Err(SequenceDecodeError::OutputTooSmall { required }) => {
            if !holds(required, output.len, out_lengths.len) {
                // SAFETY: the proof extent lies inside the admitted out-parameter, which is
                // separated from the other buffers.
                let field = unsafe { member(proof, offset_of!(ReadProof, proof)) };
                // SAFETY: as above.
                unsafe { admission::put(field, ByteSequenceExtent::from(required)) };
                return Err(Status::OutputTooSmall);
            }
            // SAFETY: the caller lends the outputs exclusively, separated from the input.
            let bytes =
                unsafe { admission::output_zeroed(output, required.byte_count, separated) }?;
            // SAFETY: as above; zero is a valid `usize`.
            let lengths = unsafe {
                admission::zeroed_mut_slice(
                    out_lengths.ptr,
                    out_lengths.len,
                    required.count,
                    separated,
                )
            }?;
            sequences::decode_state_get_read_proof_result(text, bytes, lengths)
                .map_err(|failure| sequence_status(&failure))?
        }
        Err(SequenceDecodeError::MalformedJson(parse)) => {
            return Err(crate::rpc::result_status(parse));
        }
    };
    let complete =
        ReadProof { at: H256 { bytes: value.at }, proof: ByteSequenceExtent::from(value.proof) };
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { admission::put(proof, complete) };
    Ok(())
}
