//! The Substrate request exports: each writes one JSON-RPC request to the start of `out` and its
//! length to `out_written`; on a short `out` only `out_written` changes, to the length.

use core::ptr::NonNull;

use rpc::request::{self, KeysPaged, Request, StateCall};

use crate::admission;
use crate::crypto::ecdsa::H256;
use crate::metadata::query::MetadataRuntimeApiMethod;
use crate::range::Extent;
use crate::slice::{self, MutSlice, Slice, SliceSlice};
use crate::status::Status;

/// A request of one byte string and an id.
type BytesRequest = for<'input> fn(&'input [u8], u64) -> Request<'input>;

/// A request of an optional block hash and an id.
type HashRequest =
    for<'input> fn(Option<&'input [u8; request::HASH_BYTES]>, u64) -> Request<'input>;

/// A request of storage keys, an optional block hash and an id.
type KeysRequest = for<'input> fn(
    &'input dyn request::StorageKeys<'input>,
    Option<&'input [u8; request::HASH_BYTES]>,
    u64,
) -> Request<'input>;

/// The arguments of `state_getKeysPaged` as the caller lends them.
#[derive(Debug, Clone, Copy)]
struct Page {
    /// The key prefix.
    prefix: Slice,
    /// The most keys to return.
    count: u32,
    /// The key after which the page starts, when not null.
    start_key: Option<NonNull<Slice>>,
    /// The block, when not null.
    at: Option<NonNull<H256>>,
}

/// `state_call` of `method` with the SCALE-encoded `encoded_params` at the block `at`, or at the
/// best block when `at` is null.
///
/// # Safety
///
/// `method`, when not null and aligned, is readable and so are its names; `encoded_params`
/// describes readable caller memory; `at`, when not null, is valid for a read; `out` describes
/// writable caller memory; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_state_call_request_encode(
    method: Option<NonNull<MetadataRuntimeApiMethod>>,
    encoded_params: Slice,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { state_call(method, encoded_params, at, id, output, out_written) })
}

/// `state_getStorage` of `key` at the block `at`, or at the best block when `at` is null.
///
/// # Safety
///
/// `key` describes readable caller memory; `at`, when not null, is valid for a read; `out`
/// describes writable caller memory; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_state_get_storage_request_encode(
    key: Slice,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        bytes_at(request::state_get_storage, key, at, id, output, out_written)
    })
}

/// `state_getRuntimeVersion` at the block `at`, or at the best block when `at` is null.
///
/// # Safety
///
/// `at`, when not null, is valid for a read; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_state_get_runtime_version_request_encode(
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        hash(request::state_get_runtime_version, at, id, output, out_written)
    })
}

/// `author_submitExtrinsic` of `signed_extrinsic`.
///
/// # Safety
///
/// `signed_extrinsic` describes readable caller memory; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_author_submit_extrinsic_request_encode(
    signed_extrinsic: Slice,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        bytes(request::author_submit_extrinsic, signed_extrinsic, id, output, out_written)
    })
}

/// `author_submitAndWatchExtrinsic` of `signed_extrinsic`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_author_submit_extrinsic_request_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_author_submit_and_watch_extrinsic_request_encode(
    signed_extrinsic: Slice,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        bytes(request::author_submit_and_watch_extrinsic, signed_extrinsic, id, output, out_written)
    })
}

/// `author_unwatchExtrinsic` of the subscription id `subscription`.
///
/// # Safety
///
/// `subscription` describes readable caller memory; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_author_unwatch_extrinsic_request_encode(
    subscription: Slice,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        bytes(request::author_unwatch_extrinsic, subscription, id, output, out_written)
    })
}

/// `system_accountNextIndex` of the SS58 `address`.
///
/// # Safety
///
/// `address` describes readable caller memory; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_system_account_next_index_request_encode(
    address: Slice,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        bytes(request::system_account_next_index, address, id, output, out_written)
    })
}

/// `chain_getBlockHash` of `*block_number`, or of the best block when `block_number` is null.
///
/// # Safety
///
/// `block_number`, when not null, is valid for a read; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_chain_get_block_hash_request_encode(
    block_number: Option<NonNull<u64>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { block_hash(block_number, id, output, out_written) })
}

/// `chain_getFinalizedHead`.
///
/// # Safety
///
/// `out` describes writable caller memory; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_chain_get_finalized_head_request_encode(
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        plain(&request::chain_get_finalized_head(id), output, out_written)
    })
}

/// `chain_getHeader` of the block `at`, or of the best block when `at` is null.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_state_get_runtime_version_request_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_chain_get_header_request_encode(
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { hash(request::chain_get_header, at, id, output, out_written) })
}

/// `chain_getBlock` of the block `at`, or of the best block when `at` is null.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_state_get_runtime_version_request_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_chain_get_block_request_encode(
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { hash(request::chain_get_block, at, id, output, out_written) })
}

/// `chain_subscribeFinalizedHeads`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_chain_get_finalized_head_request_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_chain_subscribe_finalized_heads_request_encode(
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        plain(&request::chain_subscribe_finalized_heads(id), output, out_written)
    })
}

/// `chain_unsubscribeFinalizedHeads` of the subscription id `subscription`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_author_unwatch_extrinsic_request_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_chain_unsubscribe_finalized_heads_request_encode(
    subscription: Slice,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        bytes(request::chain_unsubscribe_finalized_heads, subscription, id, output, out_written)
    })
}

/// `system_properties`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_chain_get_finalized_head_request_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_system_properties_request_encode(
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { plain(&request::system_properties(id), output, out_written) })
}

/// `state_getKeysPaged` of at most `count` keys under `prefix`, after `*start_key` when it is not
/// null, at the block `at`, or at the best block when `at` is null.
///
/// # Safety
///
/// `prefix` describes readable caller memory; `start_key`, when not null, is a readable slice of
/// readable memory; `at`, when not null, is valid for a read; `out` describes writable caller
/// memory; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_state_get_keys_paged_request_encode(
    prefix: Slice,
    count: u32,
    start_key: Option<NonNull<Slice>>,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        keys_paged(&Page { prefix, count, start_key, at }, id, output, output_written)
    })
}

/// `state_queryStorageAt` of `keys` at the block `at`, or at the best block when `at` is null.
///
/// # Safety
///
/// `keys` describes readable slices of readable memory; `at`, when not null, is valid for a
/// read; `out` describes writable caller memory; `out_written`, when not null, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_state_query_storage_at_request_encode(
    keys: SliceSlice,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        keys_at(request::state_query_storage_at, keys, at, id, output, out_written)
    })
}

/// `state_getReadProof` of `keys` at the block `at`, or at the best block when `at` is null.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_state_query_storage_at_request_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_state_get_read_proof_request_encode(
    keys: SliceSlice,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        keys_at(request::state_get_read_proof, keys, at, id, output, out_written)
    })
}

/// `state_call` of `Metadata_metadata_at_version` for `version` at the block `at`, or at the
/// best block when `at` is null.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_state_get_runtime_version_request_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_metadata_at_version_request_encode(
    version: u32,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { metadata_at_version(version, at, id, output, out_written) })
}

/// `payment_queryInfo` of `extrinsic` at the block `at`, or at the best block when `at` is null.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_state_get_storage_request_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_payment_query_info_request_encode(
    extrinsic: Slice,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        bytes_at(request::payment_query_info, extrinsic, at, id, output, out_written)
    })
}

/// A request that borrows nothing.
///
/// # Safety
///
/// `out` describes writable caller memory; `out_written`, when not null, is valid for a write.
pub(crate) unsafe fn plain(
    built: &Request<'_>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let separated = admission::separate([output.extent(), Extent::pointee(out_written)], [])?;
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { crate::rpc::finish(built, &mut output) }
}

/// A request of one byte string.
///
/// # Safety
///
/// `value` describes readable caller memory; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
pub(crate) unsafe fn bytes(
    build: BytesRequest,
    value: Slice,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let separated =
        admission::separate([output.extent(), Extent::pointee(out_written)], [value.extent()])?;
    // SAFETY: the caller lends `value` for the call.
    let lent = unsafe { admission::input(value) }?;
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { crate::rpc::finish(&build(lent, id), &mut output) }
}

/// A request of an optional block hash.
///
/// # Safety
///
/// `at`, when not null, is valid for a read; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
unsafe fn hash(
    build: HashRequest,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let separated = admission::separate(
        [output.extent(), Extent::pointee(out_written)],
        [Extent::pointee(at)],
    )?;
    // SAFETY: the caller guarantees `at`, when not null, is readable.
    let block = unsafe { crate::rpc::optional_hash(at) };
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { crate::rpc::finish(&build(block, id), &mut output) }
}

/// A request of one byte string and an optional block hash.
///
/// # Safety
///
/// `value` describes readable caller memory; `at`, when not null, is valid for a read; `out`
/// describes writable caller memory; `out_written`, when not null, is valid for a write.
unsafe fn bytes_at(
    build: for<'input> fn(
        &'input [u8],
        Option<&'input [u8; request::HASH_BYTES]>,
        u64,
    ) -> Request<'input>,
    value: Slice,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let writable = [output.extent(), Extent::pointee(out_written)];
    let separated = admission::separate(writable, [value.extent(), Extent::pointee(at)])?;
    // SAFETY: the caller guarantees `at`, when not null, is readable.
    let block = unsafe { crate::rpc::optional_hash(at) };
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the caller lends `value` for the call.
    let lent = unsafe { admission::input(value) }?;
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { crate::rpc::finish(&build(lent, block, id), &mut output) }
}

/// [`bittensor_metal_rpc_state_call_request_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_state_call_request_encode`].
unsafe fn state_call(
    method: Option<NonNull<MetadataRuntimeApiMethod>>,
    encoded_params: Slice,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let method = slice::aligned(method).map_err(Status::pointer)?;
    let writable = [output.extent(), Extent::pointee(out_written)];
    let separated = admission::validate_writable(&writable)?;
    let separated =
        admission::check_one_borrowed(&writable, Extent::pointee(Some(method)), separated)?;
    // SAFETY: the method is admitted and aligned, and the caller guarantees it is readable.
    let names = unsafe { method.read() };
    let lent = [
        names.api_name.extent(),
        names.method_name.extent(),
        encoded_params.extent(),
        Extent::pointee(at),
    ];
    let separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    // SAFETY: the caller guarantees `at`, when not null, is readable.
    let block = unsafe { crate::rpc::optional_hash(at) };
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the caller lends the names and the parameters for the call.
    let api_name = unsafe { admission::input(names.api_name) }?;
    // SAFETY: as above.
    let method_name = unsafe { admission::input(names.method_name) }?;
    // SAFETY: as above.
    let params = unsafe { admission::input(encoded_params) }?;
    let call = StateCall { api_name, method_name, encoded_params: params, at: block };
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { crate::rpc::finish(&request::state_call(&call, id), &mut output) }
}

/// [`bittensor_metal_rpc_chain_get_block_hash_request_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_chain_get_block_hash_request_encode`].
unsafe fn block_hash(
    block_number: Option<NonNull<u64>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let writable = [output.extent(), Extent::pointee(out_written)];
    let separated = admission::separate(writable, [Extent::pointee(block_number)])?;
    // SAFETY: the caller guarantees `block_number`, when not null, is readable.
    let selected = block_number.map(|pointer| unsafe { pointer.read_unaligned() });
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { crate::rpc::finish(&request::chain_get_block_hash(selected, id), &mut output) }
}

/// [`bittensor_metal_rpc_state_get_keys_paged_request_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_state_get_keys_paged_request_encode`].
unsafe fn keys_paged(
    page: &Page,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let start_ptr = match page.start_key {
        Some(pointer) => Some(slice::aligned(Some(pointer)).map_err(Status::pointer)?),
        None => None,
    };
    let writable = [output.extent(), Extent::pointee(out_written)];
    let separated = admission::validate_writable(&writable)?;
    let separated = admission::check_borrowed_slices(
        &writable,
        &[page.prefix.extent(), Extent::pointee(start_ptr)],
        separated,
    )?;
    // SAFETY: `start_ptr`, when present, is admitted aligned, separated from writable buffers,
    // and readable.
    let start_slice = start_ptr.map(|pointer| unsafe { pointer.read() });
    let start_extent = match start_slice {
        Some(lent) => lent.extent(),
        None => Extent::pointee::<u8>(None),
    };
    let separated = admission::check_borrowed_slices(
        &writable,
        &[start_extent, Extent::pointee(page.at)],
        separated,
    )?;
    // SAFETY: the caller guarantees `at`, when not null, is readable.
    let block = unsafe { crate::rpc::optional_hash(page.at) };
    let start_key = match start_slice {
        // SAFETY: the caller lends the start key's bytes for the call.
        Some(lent) => Some(unsafe { admission::input(lent) }?),
        None => None,
    };
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the caller lends the prefix for the call.
    let prefix = unsafe { admission::input(page.prefix) }?;
    let paged = KeysPaged { prefix, count: page.count, start_key, at: block };
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { crate::rpc::finish(&request::state_get_keys_paged(&paged, id), &mut output) }
}

/// A request of storage keys and an optional block hash.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_state_query_storage_at_request_encode`].
unsafe fn keys_at(
    build: KeysRequest,
    keys: SliceSlice,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the descriptors and their bytes for the call.
    let lent = unsafe { crate::rpc::lent_keys(keys) }?;
    let writable = [output.extent(), Extent::pointee(out_written)];
    let separated = admission::validate_writable(&writable)?;
    let mut separated = admission::check_one_borrowed(&writable, keys.extent(), separated)?;
    for key in lent.slices {
        separated = admission::check_one_borrowed(&writable, key.extent(), separated)?;
    }
    let separated = admission::check_one_borrowed(&writable, Extent::pointee(at), separated)?;
    // SAFETY: the caller guarantees `at`, when not null, is readable.
    let block = unsafe { crate::rpc::optional_hash(at) };
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { crate::rpc::finish(&build(&lent, block, id), &mut output) }
}

/// [`bittensor_metal_rpc_metadata_at_version_request_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_metadata_at_version_request_encode`].
unsafe fn metadata_at_version(
    version: u32,
    at: Option<NonNull<H256>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let separated = admission::separate(
        [output.extent(), Extent::pointee(out_written)],
        [Extent::pointee(at)],
    )?;
    // SAFETY: the caller guarantees `at`, when not null, is readable.
    let block = unsafe { crate::rpc::optional_hash(at) };
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { crate::rpc::finish(&request::metadata_at_version(version, block, id), &mut output) }
}
