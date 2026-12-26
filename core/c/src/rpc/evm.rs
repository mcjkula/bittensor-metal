//! The Frontier exports: Ethereum JSON-RPC requests of an account, a call or a raw transaction at
//! a selected block, and their quantity, data and hash results.

use core::fmt;
use core::ptr::NonNull;

use rpc::request::{self, Request};
use rpc::response::results;

use crate::admission;
use crate::crypto::ecdsa::H256;
use crate::evm::{H160, OptionalH160};
use crate::range::{Extent, Separated};
use crate::scale::U256;
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

/// `kind` of a block selected by number.
pub const BLOCK_NUMBER: u8 = 0;
/// `kind` of a block selected by hash.
pub const BLOCK_HASH: u8 = 1;
/// `kind` of the latest block.
pub const BLOCK_LATEST: u8 = 2;
/// `kind` of the genesis block.
pub const BLOCK_EARLIEST: u8 = 3;
/// `kind` of the pending block.
pub const BLOCK_PENDING: u8 = 4;
/// `kind` of the latest safe block.
pub const BLOCK_SAFE: u8 = 5;
/// `kind` of the latest finalized block.
pub const BLOCK_FINALIZED: u8 = 6;

/// The binary fields of one `eth_call` or `eth_estimateGas` (`BittensorMetalRpcEvmCall`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct EvmCall {
    /// The caller.
    pub from: OptionalH160,
    /// The callee; absent means contract creation.
    pub to: OptionalH160,
    /// The value, little-endian, read when `value_present` is one.
    pub value_le: U256,
    /// The call data.
    pub data: Slice,
    /// One when the value is present, zero when it is not.
    pub value_present: u8,
}

/// A block hash and whether the node must find it canonical.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct HashSelector {
    /// The block hash.
    pub hash: H256,
    /// One when the block must be canonical, zero when it need not.
    pub require_canonical: u8,
}

/// The number or the hash of a block selector.
#[derive(Clone, Copy)]
#[repr(C)]
pub union BlockSelector {
    /// The block number, read when `kind` is [`BLOCK_NUMBER`].
    pub number: u64,
    /// The block hash, read when `kind` is [`BLOCK_HASH`].
    pub hash: HashSelector,
}

/// One Frontier block selector (`BittensorMetalRpcBlockNumberOrHash`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct BlockNumberOrHash {
    /// Which block: one of the `BLOCK_` constants.
    pub kind: u8,
    /// The number or the hash `kind` selects.
    pub value: BlockSelector,
}

/// A Frontier call request at a block.
type CallRequest = for<'input> fn(
    &'input request::EvmCall<'input>,
    &'input request::BlockNumberOrHash,
    u64,
) -> Request<'input>;

const _: () = assert!(
    size_of::<HashSelector>() == request::HASH_BYTES + 1
        && size_of::<BlockSelector>()
            == (request::HASH_BYTES + 1).next_multiple_of(align_of::<u64>())
        && size_of::<EvmCall>() == if size_of::<usize>() == 8 { 104 } else { 88 }
        && align_of::<EvmCall>() == align_of::<usize>()
        && size_of::<BlockNumberOrHash>() == align_of::<u64>() + size_of::<BlockSelector>()
        && align_of::<BlockNumberOrHash>() == align_of::<u64>(),
    "the Frontier carriers keep the header's layout",
);

impl fmt::Debug for BlockSelector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BlockSelector").finish_non_exhaustive()
    }
}

/// `eth_getTransactionCount` of `address` at `block`.
///
/// # Safety
///
/// `address` and `block`, when not null, are valid for a read; `out` describes writable caller
/// memory; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_eth_get_transaction_count_request_encode(
    address: Option<NonNull<H160>>,
    block: Option<NonNull<BlockNumberOrHash>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { transaction_count(address, block, id, output, out_written) })
}

/// `eth_gasPrice`.
///
/// # Safety
///
/// `out` describes writable caller memory; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_eth_gas_price_request_encode(
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        crate::rpc::request::plain(&request::eth_gas_price(id), output, out_written)
    })
}

/// `eth_estimateGas` of `call` at `block`.
///
/// # Safety
///
/// `call`, when not null, is readable and so is its data; `block`, when not null, is valid for a
/// read; `out` describes writable caller memory; `out_written`, when not null, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_eth_estimate_gas_request_encode(
    call: Option<NonNull<EvmCall>>,
    block: Option<NonNull<BlockNumberOrHash>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        call_request(request::eth_estimate_gas, call, block, id, output, out_written)
    })
}

/// `eth_call` of `call` at `block`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_eth_estimate_gas_request_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_eth_call_request_encode(
    call: Option<NonNull<EvmCall>>,
    block: Option<NonNull<BlockNumberOrHash>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        call_request(request::eth_call, call, block, id, output, out_written)
    })
}

/// `eth_sendRawTransaction` of `signed_transaction`.
///
/// # Safety
///
/// `signed_transaction` describes readable caller memory; `out` describes writable caller
/// memory; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_eth_send_raw_transaction_request_encode(
    signed_transaction: Slice,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        crate::rpc::request::bytes(
            request::eth_send_raw_transaction,
            signed_transaction,
            id,
            output,
            out_written,
        )
    })
}

/// Decodes the `eth_getTransactionCount` result `json` into `out_quantity_le`.
///
/// # Safety
///
/// `json` describes readable caller memory; `out_quantity_le`, when not null, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_eth_get_transaction_count_result_decode(
    json: Slice,
    out_quantity_le: Option<NonNull<U256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { quantity(json, out_quantity_le) })
}

/// Decodes the `eth_gasPrice` result `json` into `out_quantity_le`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_eth_get_transaction_count_result_decode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_eth_gas_price_result_decode(
    json: Slice,
    out_quantity_le: Option<NonNull<U256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { quantity(json, out_quantity_le) })
}

/// Decodes the `eth_estimateGas` result `json` into `out_quantity_le`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_eth_get_transaction_count_result_decode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_eth_estimate_gas_result_decode(
    json: Slice,
    out_quantity_le: Option<NonNull<U256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { quantity(json, out_quantity_le) })
}

/// Decodes the hex `eth_call` result `json` to the start of `out` and writes its length to
/// `out_written`; on a short `out` only `out_written` changes, to the length.
///
/// # Safety
///
/// `json` describes readable caller memory; `out` describes writable caller memory;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_eth_call_result_decode(
    json: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        crate::rpc::results::variable_hex(
            results::decode_eth_call_result,
            json,
            output,
            out_written,
        )
    })
}

/// Decodes the transaction hash `eth_sendRawTransaction` returns into `out_hash`.
///
/// # Safety
///
/// `json` describes readable caller memory; `out_hash`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_rpc_eth_send_raw_transaction_result_decode(
    json: Slice,
    out_hash: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        crate::rpc::results::fixed_hash(
            results::decode_eth_send_raw_transaction_result,
            json,
            out_hash,
        )
    })
}

/// The block `selector` selects: an unknown kind or a flag other than zero or one is an invalid
/// argument.
///
/// # Safety
///
/// The member `kind` names is initialized.
unsafe fn block(selector: &BlockNumberOrHash) -> Result<request::BlockNumberOrHash, Status> {
    match selector.kind {
        BLOCK_NUMBER => {
            // SAFETY: `kind` names the number, which the caller initialized.
            Ok(request::BlockNumberOrHash::Number(unsafe { selector.value.number }))
        }
        BLOCK_HASH => {
            // SAFETY: `kind` names the hash, which the caller initialized.
            let hash = unsafe { selector.value.hash };
            let require_canonical = flag(hash.require_canonical)?;
            Ok(request::BlockNumberOrHash::Hash { hash: hash.hash.bytes, require_canonical })
        }
        BLOCK_LATEST => Ok(request::BlockNumberOrHash::Latest),
        BLOCK_EARLIEST => Ok(request::BlockNumberOrHash::Earliest),
        BLOCK_PENDING => Ok(request::BlockNumberOrHash::Pending),
        BLOCK_SAFE => Ok(request::BlockNumberOrHash::Safe),
        BLOCK_FINALIZED => Ok(request::BlockNumberOrHash::Finalized),
        _ => Err(Status::InvalidArgument),
    }
}

/// Decodes a C boolean byte: anything other than zero or one is an invalid argument.
const fn flag(value: u8) -> Result<bool, Status> {
    match value {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(Status::InvalidArgument),
    }
}

/// The address `value` holds, when present.
const fn address(value: &OptionalH160) -> Result<Option<[u8; request::ADDRESS_BYTES]>, Status> {
    match flag(value.present) {
        Ok(true) => Ok(Some(value.value.bytes)),
        Ok(false) => Ok(None),
        Err(failure) => Err(failure),
    }
}

/// [`bittensor_metal_rpc_eth_get_transaction_count_request_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_eth_get_transaction_count_request_encode`].
unsafe fn transaction_count(
    address: Option<NonNull<H160>>,
    selector: Option<NonNull<BlockNumberOrHash>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let writable = [output.extent(), Extent::pointee(out_written)];
    let separated =
        admission::separate(writable, [Extent::pointee(address), Extent::pointee(selector)])?;
    let account = admission::admitted(address)?;
    let selector = slice::aligned(selector).map_err(Status::pointer)?;
    // SAFETY: the selector is admitted and aligned, and the caller guarantees it is readable.
    let value = unsafe { selector.as_ref() };
    // SAFETY: the caller initialized the member the selector's kind names.
    let selected = unsafe { block(value) }?;
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: the address is admitted and readable; `H160` has alignment 1.
    let account = &unsafe { account.as_ref() }.bytes;
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe {
        crate::rpc::finish(&request::eth_get_transaction_count(account, &selected, id), &mut output)
    }
}

/// The two eth call exports with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_eth_estimate_gas_request_encode`].
unsafe fn call_request(
    build: CallRequest,
    call: Option<NonNull<EvmCall>>,
    selector: Option<NonNull<BlockNumberOrHash>>,
    id: u64,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let call = slice::aligned(call).map_err(Status::pointer)?;
    let writable = [output.extent(), Extent::pointee(out_written)];
    let separated = admission::validate_writable(&writable)?;
    let separated =
        admission::check_one_borrowed(&writable, Extent::pointee(Some(call)), separated)?;
    // SAFETY: the call is admitted aligned, separated from writable buffers, and readable.
    let fields = unsafe { call.as_ref() };
    let separated = admission::check_borrowed_slices(
        &writable,
        &[fields.data.extent(), Extent::pointee(selector)],
        separated,
    )?;
    let selector = slice::aligned(selector).map_err(Status::pointer)?;
    // SAFETY: the selector is admitted and aligned, and the caller guarantees it is readable.
    let selector_ref = unsafe { selector.as_ref() };
    match selector_ref.kind {
        BLOCK_NUMBER | BLOCK_LATEST | BLOCK_EARLIEST | BLOCK_PENDING | BLOCK_SAFE
        | BLOCK_FINALIZED => {}
        BLOCK_HASH => {
            // SAFETY: `kind` names the hash, which the caller initialized.
            let _: bool = flag(unsafe { selector_ref.value.hash }.require_canonical)?;
        }
        _ => return Err(Status::InvalidArgument),
    }
    let _: bool = flag(fields.from.present)?;
    let _: bool = flag(fields.to.present)?;
    let _: bool = flag(fields.value_present)?;
    // SAFETY: the caller lends the call data for the call.
    let data = unsafe { admission::input(fields.data) }?;
    let mut output = crate::rpc::request_output(output, out_written, separated)?;
    // SAFETY: `call`, `selector` and `data` are validated and readable, and `output` is separated.
    unsafe { finish_call_request(build, fields, selector_ref, data, id, &mut output) }
}

/// Builds the Frontier `EvmCall`, `BlockNumberOrHash` and `Request` and writes the response out
/// of line so admission and flag/selector rejections stay within the 352-byte stack budget.
///
/// # Safety
///
/// `fields`, `selector` and `data` are validated and readable; `output` is separated.
// reason: keeps 280+ bytes of `EvmCall`, `BlockNumberOrHash` and `Request` off early-rejection
// calls of `bittensor_metal_rpc_eth_call_request_encode` on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn finish_call_request(
    build: CallRequest,
    fields: &EvmCall,
    selector: &BlockNumberOrHash,
    data: &[u8],
    id: u64,
    output: &mut crate::rpc::RequestOutput,
) -> Result<(), Status> {
    // SAFETY: the caller initialized the member the selector's kind names.
    let selected = unsafe { block(selector) }?;
    let params = request::EvmCall {
        from: address(&fields.from)?,
        to: address(&fields.to)?,
        value_le: if flag(fields.value_present)? { Some(fields.value_le.bytes) } else { None },
        data,
    };
    // SAFETY: the out-parameter is admitted and separated from the other buffers.
    unsafe { crate::rpc::finish(&build(&params, &selected, id), output) }
}

/// The Ethereum quantity result exports with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_rpc_eth_get_transaction_count_result_decode`].
unsafe fn quantity(json: Slice, out_quantity_le: Option<NonNull<U256>>) -> Result<(), Status> {
    let _: Separated = admission::separate([Extent::pointee(out_quantity_le)], [json.extent()])?;
    let output = admission::admitted(out_quantity_le)?;
    // SAFETY: the caller lends `json` for the call.
    let text = unsafe { admission::input(json) }?;
    let value = results::decode_eth_quantity_result(text).map_err(crate::rpc::result_status)?;
    // SAFETY: the out-parameter is admitted and separated from `json`.
    unsafe { admission::put(output, U256 { bytes: value }) };
    Ok(())
}
