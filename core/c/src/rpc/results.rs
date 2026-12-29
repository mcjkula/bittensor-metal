//! The result exports of the requests whose answer is one value: hex data, a hash, a
//! subscription, a flag, a nonce, or one object of fixed fields.

use core::ptr::NonNull;

use bittensor_rpc::json::reader::ParseError;
use bittensor_rpc::response::results::{self, BytesDecodeError, DispatchClass};

use crate::admission;
use crate::crypto::ecdsa::H256;
use crate::range::{Extent, Separated};
use crate::scale::U128;
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

/// `class_` of a normal dispatch.
pub const DISPATCH_CLASS_NORMAL: u8 = 0;
/// `class_` of an operational dispatch.
pub const DISPATCH_CLASS_OPERATIONAL: u8 = 1;
/// `class_` of a mandatory dispatch.
pub const DISPATCH_CLASS_MANDATORY: u8 = 2;

/// The extent of an optional storage value (`BtRpcOptionalStorageValueExtent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct OptionalStorageValueExtent {
    /// Bytes of the value; zero when there is none.
    pub byte_count: usize,
    /// One when the storage holds a value, zero when it does not.
    pub present: u8,
}

/// A hash and whether it is present (`BtOptionalH256`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct OptionalH256 {
    /// The hash; zero when absent.
    pub value: H256,
    /// One when the hash is present, zero when it is not.
    pub present: u8,
}

/// The `system_properties` result (`BtRpcSystemProperties`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SystemProperties {
    /// The token symbol, still escaped, without its quotes.
    pub token_symbol_escaped: Slice,
    /// The token decimals.
    pub token_decimals: u32,
    /// The SS58 format; zero when absent.
    pub ss58_format: u16,
    /// One when the node names an SS58 format, zero when it does not.
    pub ss58_format_present: u8,
}

/// The `payment_queryInfo` result (`BtRpcRuntimeDispatch`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct RuntimeDispatch {
    /// The reference time of the weight.
    pub ref_time: u64,
    /// The proof size of the weight.
    pub proof_size: u64,
    /// One of the `DISPATCH_CLASS_` constants.
    pub class: u8,
    /// The partial fee.
    pub partial_fee: U128,
}

/// The `state_getRuntimeVersion` result (`BtRpcRuntimeVersion`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RuntimeVersion {
    /// The spec name, still escaped, without its quotes.
    pub spec_name_escaped: Slice,
    /// The implementation name, still escaped, without its quotes.
    pub impl_name_escaped: Slice,
    /// The `apis` array, as JSON.
    pub apis_json: Slice,
    /// Number of runtime APIs.
    pub api_count: usize,
    /// The authoring version.
    pub authoring_version: u32,
    /// The spec version.
    pub spec_version: u32,
    /// The implementation version.
    pub impl_version: u32,
    /// The transaction version.
    pub transaction_version: u32,
    /// The system version.
    pub system_version: u8,
}

const _: () = assert!(
    size_of::<OptionalStorageValueExtent>() == 2 * size_of::<usize>()
        && size_of::<OptionalH256>() == results::HASH_BYTES + 1
        && size_of::<SystemProperties>() == if size_of::<usize>() == 8 { 24 } else { 16 }
        && size_of::<RuntimeDispatch>() == 33_usize.next_multiple_of(align_of::<u64>())
        && size_of::<RuntimeVersion>() == if size_of::<usize>() == 8 { 80 } else { 48 },
    "the result carriers keep the header's layout",
);

/// A decoder of hex data into an output that holds it.
pub(crate) type VariableHex = fn(&[u8], &mut [u8]) -> Result<usize, BytesDecodeError>;

/// A decoder of one hash.
pub(crate) type FixedHash = fn(&[u8]) -> Result<[u8; results::HASH_BYTES], ParseError>;

/// Decodes the hex `state_call` result `json` to the start of `out` and writes its length to
/// `out_written`; on a short `out` only `out_written` changes, to the length.
///
/// # Safety
///
/// `json` describes readable caller memory; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_state_call_result_decode(
    json: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        variable_hex(results::decode_state_call_result, json, output, out_written)
    })
}

/// Decodes the hex metadata of a `Metadata_metadata_at_version` result `json` to the start of
/// `out` and writes its length to `out_written`; on a short `out` only `out_written` changes, to
/// the length.
///
/// # Safety
///
/// As [`bt_rpc_state_call_result_decode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_metadata_at_version_result_decode(
    json: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        variable_hex(results::decode_metadata_at_version_result, json, output, out_written)
    })
}

/// Decodes the `state_getStorage` result `json` to the start of `out` and writes its extent to
/// `out_result`; on a short `out` only `out_result` changes.
///
/// # Safety
///
/// `json` describes readable caller memory; `out` describes writable caller memory;
/// `out_result`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_state_get_storage_result_decode(
    json: Slice,
    output: MutSlice,
    out_result: Option<NonNull<OptionalStorageValueExtent>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { storage(json, output, out_result) })
}

/// Decodes the extrinsic hash `author_submitExtrinsic` returns into `out_hash`.
///
/// # Safety
///
/// `json` describes readable caller memory; `out_hash`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_author_submit_extrinsic_result_decode(
    json: Slice,
    out_hash: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        fixed_hash(results::decode_author_submit_extrinsic_result, json, out_hash)
    })
}

/// Decodes the block hash `chain_getFinalizedHead` returns into `out_hash`.
///
/// # Safety
///
/// As [`bt_rpc_author_submit_extrinsic_result_decode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_chain_get_finalized_head_result_decode(
    json: Slice,
    out_hash: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        fixed_hash(results::decode_chain_get_finalized_head_result, json, out_hash)
    })
}

/// Lends the subscription id `author_submitAndWatchExtrinsic` returns in `out_subscription`.
///
/// # Safety
///
/// `json` describes readable caller memory that stays unchanged while the id is used;
/// `out_subscription`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_author_submit_and_watch_extrinsic_result_decode(
    json: Slice,
    out_subscription: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { subscription(json, out_subscription) })
}

/// Lends the subscription id `chain_subscribeFinalizedHeads` returns in `out_subscription`.
///
/// # Safety
///
/// As [`bt_rpc_author_submit_and_watch_extrinsic_result_decode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_chain_subscribe_finalized_heads_result_decode(
    json: Slice,
    out_subscription: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { subscription(json, out_subscription) })
}

/// Decodes whether `author_unwatchExtrinsic` removed the subscription into `out_removed`.
///
/// # Safety
///
/// `json` describes readable caller memory; `out_removed`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_author_unwatch_extrinsic_result_decode(
    json: Slice,
    out_removed: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { boolean(json, out_removed) })
}

/// Decodes whether `chain_unsubscribeFinalizedHeads` removed the subscription into
/// `out_removed`.
///
/// # Safety
///
/// As [`bt_rpc_author_unwatch_extrinsic_result_decode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_chain_unsubscribe_finalized_heads_result_decode(
    json: Slice,
    out_removed: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { boolean(json, out_removed) })
}

/// Decodes the account nonce `system_accountNextIndex` returns into `out_index`.
///
/// # Safety
///
/// `json` describes readable caller memory; `out_index`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_system_account_next_index_result_decode(
    json: Slice,
    out_index: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { next_index(json, out_index) })
}

/// Decodes the block hash `chain_getBlockHash` returns, or its absence, into `out_result`.
///
/// # Safety
///
/// `json` describes readable caller memory; `out_result`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_chain_get_block_hash_result_decode(
    json: Slice,
    out_result: Option<NonNull<OptionalH256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { block_hash(json, out_result) })
}

/// Decodes the `payment_queryInfo` result `json` into `out_info`.
///
/// # Safety
///
/// `json` describes readable caller memory; `out_info`, when not null and aligned, is valid for
/// a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_payment_query_info_result_decode(
    json: Slice,
    out_info: Option<NonNull<RuntimeDispatch>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { payment_query_info(json, out_info) })
}

/// Decodes the `state_getRuntimeVersion` result `json` into `out_version`, which lends its names
/// and its APIs.
///
/// # Safety
///
/// `json` describes readable caller memory that stays unchanged while the lent parts are used;
/// `out_version`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_state_get_runtime_version_result_decode(
    json: Slice,
    out_version: Option<NonNull<RuntimeVersion>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { runtime_version(json, out_version) })
}

/// Decodes the `system_properties` result `json` into `out_properties`, which lends the token
/// symbol.
///
/// # Safety
///
/// `json` describes readable caller memory that stays unchanged while the symbol is used;
/// `out_properties`, when not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_rpc_system_properties_result_decode(
    json: Slice,
    out_properties: Option<NonNull<SystemProperties>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { system_properties(json, out_properties) })
}

/// The header's value of `class`.
const fn class_value(class: DispatchClass) -> u8 {
    match class {
        DispatchClass::Normal => DISPATCH_CLASS_NORMAL,
        DispatchClass::Operational => DISPATCH_CLASS_OPERATIONAL,
        DispatchClass::Mandatory => DISPATCH_CLASS_MANDATORY,
    }
}

/// The status of a variable-length hex result that does not decode.
const fn bytes_status(failure: BytesDecodeError) -> Status {
    match failure {
        BytesDecodeError::MalformedJson(parse) => crate::rpc::result_status(parse),
        BytesDecodeError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
    }
}

/// Decodes a variable-length hex result into `out` and writes its length.
///
/// # Safety
///
/// As [`bt_rpc_state_call_result_decode`].
pub(crate) unsafe fn variable_hex(
    decoder: VariableHex,
    json: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let writable = [output.extent(), Extent::pointee(out_written)];
    let separated = admission::separate(writable, [json.extent()])?;
    let written = admission::admitted(out_written)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let needed = match decoder(text, &mut []) {
        Ok(len) => len,
        Err(BytesDecodeError::OutputTooSmall { required }) => required,
        Err(BytesDecodeError::MalformedJson(parse)) => {
            return Err(crate::rpc::result_status(parse));
        }
    };
    if needed > output.len {
        // SAFETY: the out-parameter is admitted and separated from the other buffers.
        unsafe { admission::put(written, needed) };
        return Err(Status::OutputTooSmall);
    }
    if needed != 0 {
        // SAFETY: the caller lends `out` exclusively, separated from the input, and it holds
        // `needed` bytes.
        let bytes = unsafe { admission::output_zeroed(output, needed, separated) }?;
        let _: usize = decoder(text, bytes).map_err(bytes_status)?;
    }
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { admission::put(written, needed) };
    Ok(())
}

/// Decodes a fixed-size hash result into `out_hash`.
///
/// # Safety
///
/// As [`bt_rpc_author_submit_extrinsic_result_decode`].
pub(crate) unsafe fn fixed_hash(
    decoder: FixedHash,
    json: Slice,
    out_hash: Option<NonNull<H256>>,
) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_hash)], [json.extent()])?;
    let output = admission::admitted(out_hash)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let hash = decoder(text).map_err(crate::rpc::result_status)?;
    // SAFETY: the out-parameter is admitted and separated from `json`.
    unsafe { admission::put(output, H256 { bytes: hash }) };
    Ok(())
}

/// [`bt_rpc_state_get_storage_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_state_get_storage_result_decode`].
unsafe fn storage(
    json: Slice,
    output: MutSlice,
    out_result: Option<NonNull<OptionalStorageValueExtent>>,
) -> Result<(), Status> {
    let separated =
        admission::separate([output.extent(), Extent::pointee(out_result)], [json.extent()])?;
    let result = slice::aligned(out_result).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let extent = match results::decode_state_get_storage_result(text, &mut []) {
        Ok(Some(needed)) => {
            OptionalStorageValueExtent { byte_count: needed, present: u8::from(true) }
        }
        Ok(None) => OptionalStorageValueExtent { byte_count: 0, present: u8::from(false) },
        Err(BytesDecodeError::OutputTooSmall { required }) => {
            OptionalStorageValueExtent { byte_count: required, present: u8::from(true) }
        }
        Err(BytesDecodeError::MalformedJson(parse)) => {
            return Err(crate::rpc::result_status(parse));
        }
    };
    if extent.byte_count > output.len {
        // SAFETY: the out-parameter is admitted and separated from the other buffers.
        unsafe { admission::put(result, extent) };
        return Err(Status::OutputTooSmall);
    }
    if extent.byte_count != 0 {
        // SAFETY: the caller lends `out` exclusively, separated from the input, and it holds
        // `extent.byte_count` bytes.
        let bytes = unsafe { admission::output_zeroed(output, extent.byte_count, separated) }?;
        let _: Option<usize> =
            results::decode_state_get_storage_result(text, bytes).map_err(bytes_status)?;
    }
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { admission::put(result, extent) };
    Ok(())
}

/// Decodes a subscription id result.
///
/// # Safety
///
/// As [`bt_rpc_author_submit_and_watch_extrinsic_result_decode`].
unsafe fn subscription(
    json: Slice,
    out_subscription: Option<NonNull<Slice>>,
) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_subscription)], [json.extent()])?;
    let output = slice::aligned(out_subscription).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let id = results::decode_subscription_result(text).map_err(crate::rpc::result_status)?;
    // SAFETY: the out-parameter is admitted and separated from `json`.
    unsafe { admission::put(output, crate::rpc::lent(id)) };
    Ok(())
}

/// Decodes a boolean flag result.
///
/// # Safety
///
/// As [`bt_rpc_author_unwatch_extrinsic_result_decode`].
unsafe fn boolean(json: Slice, out_value: Option<NonNull<u8>>) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_value)], [json.extent()])?;
    let output = admission::admitted(out_value)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let value = results::decode_boolean_result(text).map_err(crate::rpc::result_status)?;
    // SAFETY: the out-parameter is admitted and separated from `json`.
    unsafe { admission::put(output, u8::from(value)) };
    Ok(())
}

/// [`bt_rpc_system_account_next_index_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_system_account_next_index_result_decode`].
unsafe fn next_index(json: Slice, out_index: Option<NonNull<u64>>) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_index)], [json.extent()])?;
    let output = admission::admitted(out_index)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let index = results::decode_system_account_next_index_result(text)
        .map_err(crate::rpc::result_status)?;
    // SAFETY: the out-parameter is admitted and separated from `json`.
    unsafe { admission::put(output, index) };
    Ok(())
}

/// [`bt_rpc_chain_get_block_hash_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_chain_get_block_hash_result_decode`].
unsafe fn block_hash(json: Slice, out_result: Option<NonNull<OptionalH256>>) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_result)], [json.extent()])?;
    let output = admission::admitted(out_result)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let decoded =
        results::decode_chain_get_block_hash_result(text).map_err(crate::rpc::result_status)?;
    let value = match decoded {
        Some(hash) => OptionalH256 { value: H256 { bytes: hash }, present: u8::from(true) },
        None => OptionalH256 {
            value: H256 { bytes: [0; results::HASH_BYTES] },
            present: u8::from(false),
        },
    };
    // SAFETY: the out-parameter is admitted and separated from `json`.
    unsafe { admission::put(output, value) };
    Ok(())
}

/// [`bt_rpc_payment_query_info_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_payment_query_info_result_decode`].
unsafe fn payment_query_info(
    json: Slice,
    out_info: Option<NonNull<RuntimeDispatch>>,
) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_info)], [json.extent()])?;
    let output = slice::aligned(out_info).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let info =
        results::decode_payment_query_info_result(text).map_err(crate::rpc::result_status)?;
    let value = RuntimeDispatch {
        ref_time: info.ref_time,
        proof_size: info.proof_size,
        class: class_value(info.class),
        partial_fee: U128 { bytes: info.partial_fee },
    };
    // SAFETY: the out-parameter is admitted and separated from `json`.
    unsafe { admission::put(output, value) };
    Ok(())
}

/// [`bt_rpc_state_get_runtime_version_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_state_get_runtime_version_result_decode`].
unsafe fn runtime_version(
    json: Slice,
    out_version: Option<NonNull<RuntimeVersion>>,
) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_version)], [json.extent()])?;
    let output = slice::aligned(out_version).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let version = results::decode_state_get_runtime_version_result(text)
        .map_err(crate::rpc::result_status)?;
    let value = RuntimeVersion {
        spec_name_escaped: crate::rpc::lent(version.spec_name_escaped),
        impl_name_escaped: crate::rpc::lent(version.impl_name_escaped),
        apis_json: crate::rpc::lent(version.apis_json),
        api_count: version.api_count,
        authoring_version: version.authoring_version,
        spec_version: version.spec_version,
        impl_version: version.impl_version,
        transaction_version: version.transaction_version,
        system_version: version.system_version,
    };
    // SAFETY: the out-parameter is admitted and separated from `json`.
    unsafe { admission::put(output, value) };
    Ok(())
}

/// [`bt_rpc_system_properties_result_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_rpc_system_properties_result_decode`].
unsafe fn system_properties(
    json: Slice,
    out_properties: Option<NonNull<SystemProperties>>,
) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_properties)], [json.extent()])?;
    let output = slice::aligned(out_properties).map_err(Status::pointer)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let properties =
        results::decode_system_properties_result(text).map_err(crate::rpc::result_status)?;
    let value = SystemProperties {
        token_symbol_escaped: crate::rpc::lent(properties.token_symbol_escaped),
        token_decimals: properties.token_decimals,
        ss58_format: properties.ss58_format.unwrap_or(0),
        ss58_format_present: u8::from(properties.ss58_format.is_some()),
    };
    // SAFETY: the out-parameter is admitted and separated from `json`.
    unsafe { admission::put(output, value) };
    Ok(())
}
