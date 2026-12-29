//! JSON-RPC requests to Subtensor nodes, encoded in two passes: [`Request::measure`] validates
//! the parameters and counts the bytes, and [`Plan::write`] writes them.
//!
//! The method names are the node's transport protocol names, not runtime metadata.

use core::error::Error;
use core::{fmt, str};

use bittensor_crypto::ss58;

use crate::json::reader;
use crate::sink::Sink;

/// Bytes of a block hash.
pub const HASH_BYTES: usize = 32;

/// Bytes of an Ethereum address.
pub const ADDRESS_BYTES: usize = 20;

/// Bytes of a 256-bit quantity.
pub const QUANTITY_BYTES: usize = 32;

/// The runtime API that serves metadata.
const METADATA_API: &[u8] = b"Metadata";

/// The method of [`METADATA_API`] that returns metadata at a version.
const METADATA_AT_VERSION: &[u8] = b"metadata_at_version";

/// The byte a `\b` escape stands for.
const BACKSPACE: u8 = 0x08;

/// The byte a `\f` escape stands for.
const FORM_FEED: u8 = 0x0C;

/// The start of the escape of a control byte, before its two hex digits.
const CONTROL_ESCAPE: &[u8] = b"\\u00";

/// Reasons a request is not encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestError {
    /// The account address is not SS58 text.
    InvalidAddress(ss58::DecodeError),
    /// A storage key names bytes that cannot be read.
    InvalidKey,
    /// The request is longer than `usize` counts.
    LengthOverflow,
    /// A name or a subscription is not UTF-8.
    MalformedText,
    /// The output buffer is shorter than the encoded request.
    OutputTooSmall {
        /// Exact bytes the encoded request needs.
        required: usize,
    },
}

impl From<ss58::DecodeError> for RequestError {
    // laws: unverified -- wraps foreign error type from bittensor_crypto
    fn from(source: ss58::DecodeError) -> Self {
        Self::InvalidAddress(source)
    }
}

impl fmt::Display for RequestError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidAddress(_) => f.write_str("SS58 account address is invalid"),
            Self::InvalidKey => f.write_str("storage key cannot be read"),
            Self::LengthOverflow => f.write_str("JSON-RPC request length overflows usize"),
            Self::MalformedText => f.write_str("JSON-RPC text parameter is not valid UTF-8"),
            Self::OutputTooSmall { required } => {
                write!(f, "output buffer is smaller than the {required} required bytes")
            }
        }
    }
}

impl Error for RequestError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidAddress(source) => Some(source),
            Self::InvalidKey
            | Self::LengthOverflow
            | Self::MalformedText
            | Self::OutputTooSmall { required: _ } => None,
        }
    }
}

/// One Frontier block selector: a number, a hash, or a named block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockNumberOrHash {
    /// The block at this height.
    Number(u64),
    /// The block with this hash.
    Hash {
        /// The block hash.
        hash: [u8; HASH_BYTES],
        /// Whether the node requires the block to be canonical.
        require_canonical: bool,
    },
    /// The latest block.
    Latest,
    /// The genesis block.
    Earliest,
    /// The pending block.
    Pending,
    /// The latest safe block.
    Safe,
    /// The latest finalized block.
    Finalized,
}

/// The binary fields of one `eth_call` or `eth_estimateGas` request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EvmCall<'input> {
    /// The caller, when given.
    pub from: Option<[u8; ADDRESS_BYTES]>,
    /// The callee, when given.
    pub to: Option<[u8; ADDRESS_BYTES]>,
    /// The value, little-endian, when given.
    pub value_le: Option<[u8; QUANTITY_BYTES]>,
    /// The call data.
    pub data: &'input [u8],
}

/// The parameters of `state_call`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateCall<'input> {
    /// The runtime API, as UTF-8.
    pub api_name: &'input [u8],
    /// The method of the API, as UTF-8.
    pub method_name: &'input [u8],
    /// The SCALE-encoded arguments.
    pub encoded_params: &'input [u8],
    /// The block, or `None` for the best block.
    pub at: Option<&'input [u8; HASH_BYTES]>,
}

/// The parameters of `state_getKeysPaged`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeysPaged<'input> {
    /// The key prefix.
    pub prefix: &'input [u8],
    /// The most keys to return.
    pub count: u32,
    /// The key after which the page starts, when given.
    pub start_key: Option<&'input [u8]>,
    /// The block, or `None` for the best block.
    pub at: Option<&'input [u8; HASH_BYTES]>,
}

/// Storage keys a request lists, each of which may name unreadable bytes.
pub trait StorageKeys<'keys> {
    /// Number of keys.
    fn count(&self) -> usize;

    /// The bytes of the key at `index`, or `None` when they cannot be read.
    fn key(&self, index: usize) -> Option<&'keys [u8]>;
}

impl<'keys> StorageKeys<'keys> for &'keys [&'keys [u8]] {
    fn count(&self) -> usize {
        self.len()
    }

    fn key(&self, index: usize) -> Option<&'keys [u8]> {
        self.get(index).copied()
    }
}

// laws: unverified -- holds dynamic StorageKeys trait object reference
/// The positional parameters of a request.
#[derive(Clone, Copy)]
enum Params<'input> {
    /// No parameter.
    None,
    /// One hex string.
    Hex(&'input [u8]),
    /// One SS58 address.
    Ss58(&'input [u8]),
    /// A runtime API method, its arguments and a block.
    StateCall(StateCall<'input>),
    /// `Metadata_metadata_at_version` at a version and a block.
    MetadataAtVersion {
        /// The metadata version.
        version: u32,
        /// The block, or `None` for the best block.
        at: Option<&'input [u8; HASH_BYTES]>,
    },
    /// One hex string and a block.
    HexAt {
        /// The bytes written in hex.
        hex: &'input [u8],
        /// The block, or `None` for the best block.
        at: Option<&'input [u8; HASH_BYTES]>,
    },
    /// A block number, or `null`.
    OptionalBlockNumber(Option<u64>),
    /// A block hash, or `null`.
    OptionalHash(Option<&'input [u8; HASH_BYTES]>),
    /// An array of storage keys and a block.
    KeysAt {
        /// The keys.
        keys: &'input dyn StorageKeys<'input>,
        /// The block, or `None` for the best block.
        at: Option<&'input [u8; HASH_BYTES]>,
    },
    /// The parameters of `state_getKeysPaged`.
    KeysPaged(KeysPaged<'input>),
    /// An Ethereum address and a block selector.
    EvmAccount {
        /// The address.
        address: &'input [u8; ADDRESS_BYTES],
        /// The block.
        block: &'input BlockNumberOrHash,
    },
    /// An Ethereum call and a block selector.
    EvmCall {
        /// The call.
        call: &'input EvmCall<'input>,
        /// The block.
        block: &'input BlockNumberOrHash,
    },
    /// One JSON string, escaped as it is written.
    Quoted(&'input [u8]),
}

impl fmt::Debug for Params<'_> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Params")
    }
}

// laws: unverified -- holds Params containing dynamic StorageKeys trait object
/// One JSON-RPC request: a method, its parameters and an id.
#[derive(Debug, Clone, Copy)]
pub struct Request<'input> {
    /// The method name.
    method: &'static [u8],
    /// The parameters.
    params: Params<'input>,
    /// The request id.
    id: u64,
}

// laws: unverified -- holds Request containing dynamic StorageKeys trait object
/// A validated request and the exact length of its encoding.
#[derive(Debug, Clone, Copy)]
pub struct Plan<'request, 'input> {
    /// The request.
    request: &'request Request<'input>,
    /// Bytes of the encoding.
    len: usize,
}

impl<'input> Request<'input> {
    // laws: unverified -- validates Request containing dynamic StorageKeys trait object
    /// Validates the parameters and counts the bytes of the encoding.
    pub fn measure(&self) -> Result<Plan<'_, 'input>, RequestError> {
        match self.params {
            Params::None
            | Params::Hex(_)
            | Params::MetadataAtVersion { version: _, at: _ }
            | Params::HexAt { hex: _, at: _ }
            | Params::OptionalBlockNumber(_)
            | Params::OptionalHash(_)
            | Params::KeysPaged(_)
            | Params::EvmAccount { address: _, block: _ }
            | Params::EvmCall { call: _, block: _ } => {}
            Params::Quoted(text) => {
                let _: &str = utf8(text)?;
            }
            Params::Ss58(address) => {
                let _: ss58::Decoded = ss58::decode(address)?;
            }
            Params::KeysAt { keys, at: _ } => {
                for index in 0..keys.count() {
                    let _: &[u8] = keys.key(index).ok_or(RequestError::InvalidKey)?;
                }
            }
            Params::StateCall(call) => {
                let _: &str = utf8(call.api_name)?;
                let _: &str = utf8(call.method_name)?;
            }
        }
        let mut measure = Sink::measure();
        self.write_to(&mut measure);
        let len = measure.total().ok_or(RequestError::LengthOverflow)?;
        Ok(Plan { request: self, len })
    }

    // laws: unverified -- validates Request containing dynamic StorageKeys and writes slice
    /// Validates the parameters and writes the encoding at the front of `output`, returning its
    /// length.
    ///
    /// Nothing is written when validation fails or `output` is shorter than the encoded request.
    pub fn encode_into(&self, output: &mut [u8]) -> Result<usize, RequestError> {
        let plan = self.measure()?;
        let required = plan.len();
        plan.write(output).ok_or(RequestError::OutputTooSmall { required })
    }

    /// Writes the request.
    fn write_to(&self, sink: &mut Sink<'_>) {
        sink.bytes(br#"{"jsonrpc":"2.0","id":"#);
        sink.decimal(self.id);
        sink.bytes(br#","method":""#);
        sink.bytes(self.method);
        sink.bytes(br#"","params":["#);
        self.params.write_to(sink);
        sink.bytes(b"]}");
    }
}

impl Plan<'_, '_> {
    // laws: unverified -- holds Request containing dynamic StorageKeys trait object
    /// Bytes of the encoding.
    #[must_use]
    pub const fn len(self) -> usize {
        self.len
    }

    // laws: unverified -- holds Request containing dynamic StorageKeys trait object
    /// Whether the encoding is empty, which it never is.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    // laws: unverified -- slices output buffer and writes Request with StorageKeys
    /// Writes the encoding at the front of `output` and returns its length, or returns `None`
    /// without writing when `output` is shorter than [`Plan::len`].
    pub fn write(self, output: &mut [u8]) -> Option<usize> {
        let exact = output.get_mut(..self.len)?;
        self.request.write_to(&mut Sink::write(exact));
        Some(self.len)
    }
}

impl Params<'_> {
    /// Writes the parameters between the brackets of `params`.
    fn write_to(&self, sink: &mut Sink<'_>) {
        match *self {
            Params::None => {}
            Params::Hex(value) => hex_string(value, sink),
            Params::Ss58(address) => {
                sink.byte(b'"');
                sink.bytes(address);
                sink.byte(b'"');
            }
            Params::StateCall(call) => {
                runtime_api_method(call.api_name, call.method_name, sink);
                sink.byte(b',');
                hex_string(call.encoded_params, sink);
                sink.byte(b',');
                optional_hash(call.at, sink);
            }
            Params::MetadataAtVersion { version, at } => {
                runtime_api_method(METADATA_API, METADATA_AT_VERSION, sink);
                sink.byte(b',');
                hex_string(&version.to_le_bytes(), sink);
                sink.byte(b',');
                optional_hash(at, sink);
            }
            Params::HexAt { hex, at } => {
                hex_string(hex, sink);
                sink.byte(b',');
                optional_hash(at, sink);
            }
            Params::OptionalBlockNumber(Some(number)) => sink.decimal(number),
            Params::OptionalBlockNumber(None) => sink.bytes(reader::NULL),
            Params::OptionalHash(at) => optional_hash(at, sink),
            Params::KeysAt { keys, at } => {
                sink.byte(b'[');
                for index in 0..keys.count() {
                    if index != 0 {
                        sink.byte(b',');
                    }
                    hex_string(keys.key(index).unwrap_or(&[]), sink);
                }
                sink.byte(b']');
                sink.byte(b',');
                optional_hash(at, sink);
            }
            Params::KeysPaged(paged) => {
                hex_string(paged.prefix, sink);
                sink.byte(b',');
                sink.decimal(u64::from(paged.count));
                sink.byte(b',');
                match paged.start_key {
                    Some(start_key) => hex_string(start_key, sink),
                    None => sink.bytes(reader::NULL),
                }
                sink.byte(b',');
                optional_hash(paged.at, sink);
            }
            Params::EvmAccount { address, block } => {
                hex_string(address, sink);
                sink.byte(b',');
                block_number_or_hash(block, sink);
            }
            Params::EvmCall { call, block } => {
                evm_call(call, sink);
                sink.byte(b',');
                block_number_or_hash(block, sink);
            }
            Params::Quoted(text) => {
                sink.byte(b'"');
                escaped(text, sink);
                sink.byte(b'"');
            }
        }
    }
}

/// `state_call` of a runtime API method.
#[must_use]
pub const fn state_call<'input>(call: &StateCall<'input>, id: u64) -> Request<'input> {
    Request { method: b"state_call", params: Params::StateCall(*call), id }
}

/// `state_getStorage` of `key` at the block `at`.
#[must_use]
pub const fn state_get_storage<'input>(
    key: &'input [u8],
    at: Option<&'input [u8; HASH_BYTES]>,
    id: u64,
) -> Request<'input> {
    Request { method: b"state_getStorage", params: Params::HexAt { hex: key, at }, id }
}

/// `state_getRuntimeVersion` at the block `at`.
#[must_use]
pub const fn state_get_runtime_version(at: Option<&[u8; HASH_BYTES]>, id: u64) -> Request<'_> {
    Request { method: b"state_getRuntimeVersion", params: Params::OptionalHash(at), id }
}

/// `author_submitExtrinsic` of a signed extrinsic.
#[must_use]
pub const fn author_submit_extrinsic(signed_extrinsic: &[u8], id: u64) -> Request<'_> {
    Request { method: b"author_submitExtrinsic", params: Params::Hex(signed_extrinsic), id }
}

/// `system_accountNextIndex` of an SS58 address.
#[must_use]
pub const fn system_account_next_index(address: &[u8], id: u64) -> Request<'_> {
    Request { method: b"system_accountNextIndex", params: Params::Ss58(address), id }
}

/// `chain_getBlockHash` of a block number, or of the best block.
#[must_use]
pub const fn chain_get_block_hash(block_number: Option<u64>, id: u64) -> Request<'static> {
    Request { method: b"chain_getBlockHash", params: Params::OptionalBlockNumber(block_number), id }
}

/// `chain_getFinalizedHead`.
#[must_use]
pub const fn chain_get_finalized_head(id: u64) -> Request<'static> {
    Request { method: b"chain_getFinalizedHead", params: Params::None, id }
}

/// `chain_getHeader` of the block `at`.
#[must_use]
pub const fn chain_get_header(at: Option<&[u8; HASH_BYTES]>, id: u64) -> Request<'_> {
    Request { method: b"chain_getHeader", params: Params::OptionalHash(at), id }
}

/// `chain_getBlock` of the block `at`.
#[must_use]
pub const fn chain_get_block(at: Option<&[u8; HASH_BYTES]>, id: u64) -> Request<'_> {
    Request { method: b"chain_getBlock", params: Params::OptionalHash(at), id }
}

/// `state_getKeysPaged`.
#[must_use]
pub const fn state_get_keys_paged<'input>(paged: &KeysPaged<'input>, id: u64) -> Request<'input> {
    Request { method: b"state_getKeysPaged", params: Params::KeysPaged(*paged), id }
}

// laws: unverified -- accepts dynamic StorageKeys trait object reference
/// `state_queryStorageAt` of `keys` at the block `at`.
#[must_use]
pub const fn state_query_storage_at<'input>(
    keys: &'input dyn StorageKeys<'input>,
    at: Option<&'input [u8; HASH_BYTES]>,
    id: u64,
) -> Request<'input> {
    Request { method: b"state_queryStorageAt", params: Params::KeysAt { keys, at }, id }
}

// laws: unverified -- accepts dynamic StorageKeys trait object reference
/// `state_getReadProof` of `keys` at the block `at`.
#[must_use]
pub const fn state_get_read_proof<'input>(
    keys: &'input dyn StorageKeys<'input>,
    at: Option<&'input [u8; HASH_BYTES]>,
    id: u64,
) -> Request<'input> {
    Request { method: b"state_getReadProof", params: Params::KeysAt { keys, at }, id }
}

/// `state_call` of `Metadata_metadata_at_version` at the block `at`, which needs no metadata.
#[must_use]
pub const fn metadata_at_version(
    version: u32,
    at: Option<&[u8; HASH_BYTES]>,
    id: u64,
) -> Request<'_> {
    Request { method: b"state_call", params: Params::MetadataAtVersion { version, at }, id }
}

/// `payment_queryInfo` of an extrinsic at the block `at`.
#[must_use]
pub const fn payment_query_info<'input>(
    extrinsic: &'input [u8],
    at: Option<&'input [u8; HASH_BYTES]>,
    id: u64,
) -> Request<'input> {
    Request { method: b"payment_queryInfo", params: Params::HexAt { hex: extrinsic, at }, id }
}

/// `eth_getTransactionCount` of an address at a block.
#[must_use]
pub const fn eth_get_transaction_count<'input>(
    address: &'input [u8; ADDRESS_BYTES],
    block: &'input BlockNumberOrHash,
    id: u64,
) -> Request<'input> {
    Request {
        method: b"eth_getTransactionCount",
        params: Params::EvmAccount { address, block },
        id,
    }
}

/// `eth_gasPrice`.
#[must_use]
pub const fn eth_gas_price(id: u64) -> Request<'static> {
    Request { method: b"eth_gasPrice", params: Params::None, id }
}

/// `eth_estimateGas` of a call at a block.
#[must_use]
pub const fn eth_estimate_gas<'input>(
    call: &'input EvmCall<'input>,
    block: &'input BlockNumberOrHash,
    id: u64,
) -> Request<'input> {
    Request { method: b"eth_estimateGas", params: Params::EvmCall { call, block }, id }
}

/// `eth_call` of a call at a block.
#[must_use]
pub const fn eth_call<'input>(
    call: &'input EvmCall<'input>,
    block: &'input BlockNumberOrHash,
    id: u64,
) -> Request<'input> {
    Request { method: b"eth_call", params: Params::EvmCall { call, block }, id }
}

/// `eth_sendRawTransaction` of a signed transaction.
#[must_use]
pub const fn eth_send_raw_transaction(signed_transaction: &[u8], id: u64) -> Request<'_> {
    Request { method: b"eth_sendRawTransaction", params: Params::Hex(signed_transaction), id }
}

/// `author_submitAndWatchExtrinsic` of a signed extrinsic.
#[must_use]
pub const fn author_submit_and_watch_extrinsic(signed_extrinsic: &[u8], id: u64) -> Request<'_> {
    Request { method: b"author_submitAndWatchExtrinsic", params: Params::Hex(signed_extrinsic), id }
}

/// `author_unwatchExtrinsic` of a subscription.
#[must_use]
pub const fn author_unwatch_extrinsic(subscription: &[u8], id: u64) -> Request<'_> {
    Request { method: b"author_unwatchExtrinsic", params: Params::Quoted(subscription), id }
}

/// `chain_subscribeFinalizedHeads`.
#[must_use]
pub const fn chain_subscribe_finalized_heads(id: u64) -> Request<'static> {
    Request { method: b"chain_subscribeFinalizedHeads", params: Params::None, id }
}

/// `chain_unsubscribeFinalizedHeads` of a subscription.
#[must_use]
pub const fn chain_unsubscribe_finalized_heads(subscription: &[u8], id: u64) -> Request<'_> {
    Request { method: b"chain_unsubscribeFinalizedHeads", params: Params::Quoted(subscription), id }
}

/// `system_properties`.
#[must_use]
pub const fn system_properties(id: u64) -> Request<'static> {
    Request { method: b"system_properties", params: Params::None, id }
}

/// `text` as UTF-8.
fn utf8(text: &[u8]) -> Result<&str, RequestError> {
    str::from_utf8(text).map_err(|_invalid| RequestError::MalformedText)
}

/// Writes the fields of an Ethereum call object.
fn evm_call(call: &EvmCall<'_>, sink: &mut Sink<'_>) {
    sink.byte(b'{');
    let mut has_field = call.from.is_some();
    if let Some(from) = call.from {
        sink.bytes(br#""from":"#);
        hex_string(&from, sink);
    }
    if let Some(to) = call.to {
        if has_field {
            sink.byte(b',');
        }
        sink.bytes(br#""to":"#);
        hex_string(&to, sink);
        has_field = true;
    }
    if let Some(value) = call.value_le {
        if has_field {
            sink.byte(b',');
        }
        sink.bytes(br#""value":"#);
        quantity_le(&value, sink);
        has_field = true;
    }
    if has_field {
        sink.byte(b',');
    }
    sink.bytes(br#""data":"#);
    hex_string(call.data, sink);
    sink.byte(b'}');
}

/// Writes a little-endian 256-bit quantity as a minimal quoted hex quantity.
fn quantity_le(value: &[u8; QUANTITY_BYTES], sink: &mut Sink<'_>) {
    sink.bytes(br#""0x"#);
    let significant = value.iter().rposition(|&byte| byte != 0);
    let Some(last) = significant else {
        sink.bytes(br#"0""#);
        return;
    };
    let Some((below, top)) = value.split_at_checked(last) else { return };
    if let Some(&high) = top.first() {
        sink.hex_digits(u64::from(high));
    }
    for &byte in below.iter().rev() {
        sink.hex_byte(byte);
    }
    sink.byte(b'"');
}

/// Writes a Frontier block selector.
fn block_number_or_hash(block: &BlockNumberOrHash, sink: &mut Sink<'_>) {
    match *block {
        BlockNumberOrHash::Number(number) => {
            sink.bytes(br#""0x"#);
            if number == 0 {
                sink.byte(b'0');
            } else {
                sink.hex_digits(number);
            }
            sink.byte(b'"');
        }
        BlockNumberOrHash::Hash { hash, require_canonical } => {
            sink.bytes(br#"{"blockHash":"#);
            hex_string(&hash, sink);
            sink.bytes(br#","requireCanonical":"#);
            sink.bytes(if require_canonical { reader::TRUE } else { reader::FALSE });
            sink.byte(b'}');
        }
        BlockNumberOrHash::Latest => sink.bytes(br#""latest""#),
        BlockNumberOrHash::Earliest => sink.bytes(br#""earliest""#),
        BlockNumberOrHash::Pending => sink.bytes(br#""pending""#),
        BlockNumberOrHash::Safe => sink.bytes(br#""safe""#),
        BlockNumberOrHash::Finalized => sink.bytes(br#""finalized""#),
    }
}

/// Writes a block hash, or `null`.
fn optional_hash(at: Option<&[u8; HASH_BYTES]>, sink: &mut Sink<'_>) {
    match at {
        Some(hash) => hex_string(hash, sink),
        None => sink.bytes(reader::NULL),
    }
}

/// Writes `"<api>_<method>"`, each name escaped.
fn runtime_api_method(api_name: &[u8], method_name: &[u8], sink: &mut Sink<'_>) {
    sink.byte(b'"');
    escaped(api_name, sink);
    sink.byte(b'_');
    escaped(method_name, sink);
    sink.byte(b'"');
}

/// Writes `text` with the JSON escapes a string needs.
fn escaped(text: &[u8], sink: &mut Sink<'_>) {
    for &byte in text {
        match byte {
            b'"' => sink.bytes(br#"\""#),
            b'\\' => sink.bytes(br"\\"),
            BACKSPACE => sink.bytes(br"\b"),
            FORM_FEED => sink.bytes(br"\f"),
            b'\n' => sink.bytes(br"\n"),
            b'\r' => sink.bytes(br"\r"),
            b'\t' => sink.bytes(br"\t"),
            _ if byte < b' ' => {
                sink.bytes(CONTROL_ESCAPE);
                sink.hex_byte(byte);
            }
            _ => sink.byte(byte),
        }
    }
}

/// Writes `"0x<hex>"`.
fn hex_string(value: &[u8], sink: &mut Sink<'_>) {
    sink.bytes(br#""0x"#);
    sink.hex(value);
    sink.byte(b'"');
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;
    use alloc::string::String;

    use super::*;

    /// Bytes of the test output.
    const OUTPUT_BYTES: usize = 512;

    /// Storage keys whose key at `unreadable` cannot be read.
    struct UnreadableKey {
        /// Index of the unreadable key.
        unreadable: usize,
    }

    impl<'keys> StorageKeys<'keys> for UnreadableKey {
        fn count(&self) -> usize {
            2
        }

        fn key(&self, index: usize) -> Option<&'keys [u8]> {
            if index == self.unreadable { None } else { Some(b"\xAA") }
        }
    }

    /// The encoding of `request`, through a measured plan.
    fn encoded(request: &Request<'_>) -> ([u8; OUTPUT_BYTES], usize) {
        let plan = request.measure().unwrap();
        let mut output = [0_u8; OUTPUT_BYTES];
        assert_eq!(plan.write(&mut output), Some(plan.len()));
        (output, plan.len())
    }

    /// Asserts that `request` encodes to `expected`.
    fn assert_encodes(request: &Request<'_>, expected: &[u8]) {
        let (output, len) = encoded(request);
        assert_eq!(
            &output[..len],
            expected,
            "{}",
            str::from_utf8(&output[..len]).unwrap_or("not UTF-8")
        );
    }

    #[test]
    fn typed_requests_write_the_deterministic_grammar() {
        let call = StateCall {
            api_name: b"SubnetInfoRuntimeApi",
            method_name: b"get_metagraph",
            encoded_params: &[0xFF, 0xFF],
            at: None,
        };
        assert_encodes(
            &state_call(&call, 11),
            br#"{"jsonrpc":"2.0","id":11,"method":"state_call","params":["SubnetInfoRuntimeApi_get_metagraph","0xffff",null]}"#,
        );
        assert_encodes(
            &state_get_storage(&[0xDE, 0xAD], None, 1),
            br#"{"jsonrpc":"2.0","id":1,"method":"state_getStorage","params":["0xdead",null]}"#,
        );
        assert_encodes(
            &state_get_runtime_version(None, 2),
            br#"{"jsonrpc":"2.0","id":2,"method":"state_getRuntimeVersion","params":[null]}"#,
        );
        assert_encodes(
            &author_submit_extrinsic(&[1, 2], 3),
            br#"{"jsonrpc":"2.0","id":3,"method":"author_submitExtrinsic","params":["0x0102"]}"#,
        );
        assert_encodes(
            &system_account_next_index(b"5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY", 4),
            br#"{"jsonrpc":"2.0","id":4,"method":"system_accountNextIndex","params":["5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY"]}"#,
        );
    }

    #[test]
    fn frontier_block_selectors_write_their_exact_grammar() {
        let address = [0x11_u8; ADDRESS_BYTES];
        let hash = [0x22_u8; HASH_BYTES];
        let hash_text = "2222222222222222222222222222222222222222222222222222222222222222";
        let cases = [
            (BlockNumberOrHash::Number(0), String::from(r#""0x0""#)),
            (BlockNumberOrHash::Number(u64::MAX), String::from(r#""0xffffffffffffffff""#)),
            (BlockNumberOrHash::Latest, String::from(r#""latest""#)),
            (BlockNumberOrHash::Earliest, String::from(r#""earliest""#)),
            (BlockNumberOrHash::Pending, String::from(r#""pending""#)),
            (BlockNumberOrHash::Safe, String::from(r#""safe""#)),
            (BlockNumberOrHash::Finalized, String::from(r#""finalized""#)),
            (
                BlockNumberOrHash::Hash { hash, require_canonical: false },
                format!(r#"{{"blockHash":"0x{hash_text}","requireCanonical":false}}"#),
            ),
            (
                BlockNumberOrHash::Hash { hash, require_canonical: true },
                format!(r#"{{"blockHash":"0x{hash_text}","requireCanonical":true}}"#),
            ),
        ];
        for (block, json) in cases {
            let expected = format!(
                r#"{{"jsonrpc":"2.0","id":7,"method":"eth_getTransactionCount","params":["0x1111111111111111111111111111111111111111",{json}]}}"#
            );
            assert_encodes(&eth_get_transaction_count(&address, &block, 7), expected.as_bytes());
        }
    }

    #[test]
    fn metadata_at_version_writes_the_selected_hash_or_null() {
        let hash = [0x33_u8; HASH_BYTES];
        assert_encodes(
            &metadata_at_version(16, None, 8),
            br#"{"jsonrpc":"2.0","id":8,"method":"state_call","params":["Metadata_metadata_at_version","0x10000000",null]}"#,
        );
        assert_encodes(
            &metadata_at_version(16, Some(&hash), 8),
            br#"{"jsonrpc":"2.0","id":8,"method":"state_call","params":["Metadata_metadata_at_version","0x10000000","0x3333333333333333333333333333333333333333333333333333333333333333"]}"#,
        );
    }

    #[test]
    fn typed_requests_write_the_full_id_domain_and_exact_escaping() {
        assert_encodes(
            &state_get_runtime_version(None, u64::MAX),
            br#"{"jsonrpc":"2.0","id":18446744073709551615,"method":"state_getRuntimeVersion","params":[null]}"#,
        );
        let api_name = "\"\\\x01\n\x08\x0C\r\t\u{20ac}";
        let call = StateCall {
            api_name: api_name.as_bytes(),
            method_name: b"call",
            encoded_params: &[],
            at: None,
        };
        let euro = '\u{20ac}';
        let expected = format!(
            r#"{{"jsonrpc":"2.0","id":5,"method":"state_call","params":["\"\\\u0001\n\b\f\r\t{euro}_call","0x",null]}}"#
        );
        assert_encodes(&state_call(&call, 5), expected.as_bytes());
    }

    #[test]
    fn typed_requests_validate_and_measure_before_writing() {
        let expected =
            br#"{"jsonrpc":"2.0","id":1,"method":"state_getRuntimeVersion","params":[null]}"#;
        let request = state_get_runtime_version(None, 1);
        let plan = request.measure().unwrap();
        assert_eq!(plan.len(), expected.len());
        assert!(!plan.is_empty());
        let mut short = [0xA5_u8; 74];
        assert_eq!(short.len(), expected.len() - 1);
        assert_eq!(plan.write(&mut short), None);
        assert_eq!(short, [0xA5; 74]);
        assert_eq!(
            request.encode_into(&mut short),
            Err(RequestError::OutputTooSmall { required: expected.len() })
        );
        assert_eq!(short, [0xA5; 74]);
        let mut exact = [0_u8; 75];
        assert_eq!(request.encode_into(&mut exact), Ok(expected.len()));
        assert_eq!(&exact, expected);
        let bad_api =
            StateCall { api_name: b"\xFF", method_name: b"", encoded_params: &[], at: None };
        assert_eq!(state_call(&bad_api, 1).measure().unwrap_err(), RequestError::MalformedText);
        let bad_method =
            StateCall { api_name: b"", method_name: b"\xFF", encoded_params: &[], at: None };
        assert_eq!(state_call(&bad_method, 1).measure().unwrap_err(), RequestError::MalformedText);
        for unreadable in 0..2 {
            let keys = UnreadableKey { unreadable };
            assert_eq!(
                state_query_storage_at(&keys, None, 1).measure().unwrap_err(),
                RequestError::InvalidKey
            );
            assert_eq!(
                state_get_read_proof(&keys, None, 1).measure().unwrap_err(),
                RequestError::InvalidKey
            );
        }
    }

    #[test]
    fn typed_requests_never_write_below_full_capacity() {
        let call = StateCall {
            api_name: b"\"\\\x01\nmetal",
            method_name: b"call",
            encoded_params: &[0x00, 0xFF, 0x5A],
            at: None,
        };
        let request = state_call(&call, u64::MAX);
        let plan = request.measure().unwrap();
        let mut output = [0xA5_u8; 256];
        assert!(plan.len() < output.len());
        for capacity in 0..plan.len() {
            assert_eq!(plan.write(&mut output[..capacity]), None);
            assert_eq!(output, [0xA5; 256]);
        }
        assert_eq!(plan.write(&mut output[..plan.len()]), Some(plan.len()));
    }

    #[test]
    fn typed_requests_leave_their_input_unchanged() {
        let api_name = *b"test_api";
        let call =
            StateCall { api_name: &api_name, method_name: b"", encoded_params: &[], at: None };
        let _: ([u8; OUTPUT_BYTES], usize) = encoded(&state_call(&call, 1));
        assert_eq!(&api_name, b"test_api");
    }

    #[test]
    fn closed_request_variants_write_positional_parameters() {
        let hash = [0x11_u8; HASH_BYTES];
        let keys: &[&[u8]] = &[&[0xAA, 0xBB], &[0xCC]];
        let hash_text = "0x1111111111111111111111111111111111111111111111111111111111111111";
        assert_encodes(
            &chain_get_block_hash(Some(42), 1),
            br#"{"jsonrpc":"2.0","id":1,"method":"chain_getBlockHash","params":[42]}"#,
        );
        assert_encodes(
            &chain_get_block_hash(None, 1),
            br#"{"jsonrpc":"2.0","id":1,"method":"chain_getBlockHash","params":[null]}"#,
        );
        let header_expected = format!(
            r#"{{"jsonrpc":"2.0","id":2,"method":"chain_getHeader","params":["{hash_text}"]}}"#
        );
        assert_encodes(&chain_get_header(Some(&hash), 2), header_expected.as_bytes());
        assert_encodes(
            &chain_get_block(None, 3),
            br#"{"jsonrpc":"2.0","id":3,"method":"chain_getBlock","params":[null]}"#,
        );
        let proof_expected = format!(
            r#"{{"jsonrpc":"2.0","id":4,"method":"state_getReadProof","params":[["0xaabb","0xcc"],"{hash_text}"]}}"#
        );
        assert_encodes(&state_get_read_proof(&keys, Some(&hash), 4), proof_expected.as_bytes());
        assert_encodes(
            &state_query_storage_at(&keys, None, 4),
            br#"{"jsonrpc":"2.0","id":4,"method":"state_queryStorageAt","params":[["0xaabb","0xcc"],null]}"#,
        );
        let payment_expected = format!(
            r#"{{"jsonrpc":"2.0","id":5,"method":"payment_queryInfo","params":["0x0102","{hash_text}"]}}"#
        );
        assert_encodes(&payment_query_info(&[1, 2], Some(&hash), 5), payment_expected.as_bytes());
        assert_encodes(
            &payment_query_info(&[1, 2], None, 5),
            br#"{"jsonrpc":"2.0","id":5,"method":"payment_queryInfo","params":["0x0102",null]}"#,
        );
        let first_page = KeysPaged { prefix: &[0xAA], count: 2, start_key: None, at: Some(&hash) };
        let paged_expected = format!(
            r#"{{"jsonrpc":"2.0","id":6,"method":"state_getKeysPaged","params":["0xaa",2,null,"{hash_text}"]}}"#
        );
        assert_encodes(&state_get_keys_paged(&first_page, 6), paged_expected.as_bytes());
        let next_page =
            KeysPaged { prefix: &[0xAA], count: u32::MAX, start_key: Some(&[0xBB]), at: None };
        assert_encodes(
            &state_get_keys_paged(&next_page, 6),
            br#"{"jsonrpc":"2.0","id":6,"method":"state_getKeysPaged","params":["0xaa",4294967295,"0xbb",null]}"#,
        );
    }

    #[test]
    fn account_address_requests_accept_only_ss58_text() {
        let invalid: [&[u8]; 3] = [
            b"5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQ\"",
            b"\\GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY",
            b"5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY\n",
        ];
        for text in invalid {
            assert!(matches!(
                system_account_next_index(text, 1).measure(),
                Err(RequestError::InvalidAddress(_))
            ));
        }
    }

    #[test]
    fn storage_key_requests_accept_empty_keys() {
        let keys: &[&[u8]] = &[&[], &[0xAA, 0xBB]];
        assert_encodes(
            &state_query_storage_at(&keys, None, 1),
            br#"{"jsonrpc":"2.0","id":1,"method":"state_queryStorageAt","params":[["0x","0xaabb"],null]}"#,
        );
    }

    #[test]
    fn evm_calls_write_only_the_fields_given() {
        let mut value = [0_u8; QUANTITY_BYTES];
        let block = BlockNumberOrHash::Latest;
        let bare = EvmCall { from: None, to: None, value_le: None, data: &[0x01] };
        assert_encodes(
            &eth_call(&bare, &block, 9),
            br#"{"jsonrpc":"2.0","id":9,"method":"eth_call","params":[{"data":"0x01"},"latest"]}"#,
        );
        let full = EvmCall {
            from: Some([0x0A; 20]),
            to: Some([0x0B; 20]),
            value_le: Some(value),
            data: &[],
        };
        assert_encodes(
            &eth_estimate_gas(&full, &block, 9),
            br#"{"jsonrpc":"2.0","id":9,"method":"eth_estimateGas","params":[{"from":"0x0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a","to":"0x0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b","value":"0x0","data":"0x"},"latest"]}"#,
        );
        value[0] = 0x01;
        value[1] = 0x0F;
        let to_only =
            EvmCall { from: None, to: Some([0x0B; 20]), value_le: Some(value), data: &[] };
        assert_encodes(
            &eth_call(&to_only, &block, 9),
            br#"{"jsonrpc":"2.0","id":9,"method":"eth_call","params":[{"to":"0x0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b","value":"0xf01","data":"0x"},"latest"]}"#,
        );
        value[31] = 0x10;
        let value_only = EvmCall { from: None, to: None, value_le: Some(value), data: &[] };
        let zeros = "0".repeat(58);
        let expected = format!(
            r#"{{"jsonrpc":"2.0","id":9,"method":"eth_call","params":[{{"value":"0x10{zeros}0f01","data":"0x"}},"latest"]}}"#
        );
        assert_encodes(&eth_call(&value_only, &block, 9), expected.as_bytes());
    }

    #[test]
    fn requests_without_parameters_and_subscriptions() {
        assert_encodes(
            &eth_gas_price(0),
            br#"{"jsonrpc":"2.0","id":0,"method":"eth_gasPrice","params":[]}"#,
        );
        assert_encodes(
            &chain_get_finalized_head(0),
            br#"{"jsonrpc":"2.0","id":0,"method":"chain_getFinalizedHead","params":[]}"#,
        );
        assert_encodes(
            &chain_subscribe_finalized_heads(0),
            br#"{"jsonrpc":"2.0","id":0,"method":"chain_subscribeFinalizedHeads","params":[]}"#,
        );
        assert_encodes(
            &system_properties(0),
            br#"{"jsonrpc":"2.0","id":0,"method":"system_properties","params":[]}"#,
        );
        assert_encodes(
            &eth_send_raw_transaction(&[0xF8], 0),
            br#"{"jsonrpc":"2.0","id":0,"method":"eth_sendRawTransaction","params":["0xf8"]}"#,
        );
        assert_encodes(
            &author_submit_and_watch_extrinsic(&[0x00], 0),
            br#"{"jsonrpc":"2.0","id":0,"method":"author_submitAndWatchExtrinsic","params":["0x00"]}"#,
        );
        assert_encodes(
            &author_unwatch_extrinsic(b"a\"b\x1F", 0),
            br#"{"jsonrpc":"2.0","id":0,"method":"author_unwatchExtrinsic","params":["a\"b\u001f"]}"#,
        );
        assert_encodes(
            &chain_unsubscribe_finalized_heads(b"x", 0),
            br#"{"jsonrpc":"2.0","id":0,"method":"chain_unsubscribeFinalizedHeads","params":["x"]}"#,
        );
        assert_eq!(
            author_unwatch_extrinsic(b"\xC0", 0).measure().unwrap_err(),
            RequestError::MalformedText
        );
    }
}
