//! JSON-RPC parsing and FINNEY storage state-proof verification benchmarks.

use metadata::trie::verify;
use rpc::request;
use rpc::response::{self, Response, results};
use vectors::state_proof;

use crate::cases::crypto;
use crate::error::BenchError;
use crate::{measure, vector};

/// Short successful JSON-RPC response benchmarked by `rpc.response.envelope`.
const SHORT_RPC_RESPONSE: &[u8] = br#"{"jsonrpc":"2.0","id":1,"result":"0x0102"}"#;

/// Number of hex characters in the `rpc.response.hex_2k` payload (4 KiB of hex).
const HEX_PAYLOAD_CHARS: usize = 4_096;

/// Number of astral surrogate escape pairs in `rpc.response.unicode_256`.
const UNICODE_ESCAPE_COUNT: usize = 256;

/// Buffer size for encoding a `state_getStorage` JSON-RPC request.
const REQUEST_BUFFER_BYTES: usize = 256;

/// Byte length of the decoded `System.Number` value in the FINNEY state proof.
const SYSTEM_NUMBER_BYTES: usize = 4;

/// Prepared JSON-RPC payloads and FINNEY storage proof nodes.
pub(crate) struct RpcFixture {
    /// Four FINNEY trie proof nodes for `System.Number`.
    proof_nodes: Vec<Vec<u8>>,
    /// FINNEY state root.
    state_root: [u8; 32],
    /// FINNEY `System.Number` storage key.
    storage_key: [u8; 32],
    /// JSON-RPC response embedding `expected_value`.
    storage_response: Vec<u8>,
    /// 4 KiB unescaped hex JSON-RPC response.
    rpc_hex_response: Vec<u8>,
    /// 256 escaped astral codepoints JSON-RPC response.
    rpc_unicode_response: Vec<u8>,
}

impl RpcFixture {
    /// Loads the FINNEY state proof fixture and builds the synthetic JSON-RPC payloads.
    pub(crate) fn prepare() -> Result<Self, BenchError> {
        let row = vector::first_row(state_proof::READ_PROOF)?;
        let state_root = vector::parse_array(vector::cell(&row, "state_root")?)?;
        let storage_key = vector::parse_array(vector::cell(&row, "storage_key")?)?;
        let expected_hex = vector::cell(&row, "expected_value")?.as_str();
        let proof_nodes = vector::parse_hex_list(vector::cell(&row, "proof_nodes")?)?;

        let mut storage_response = Vec::from(br#"{"jsonrpc":"2.0","id":1,"result":"0x"#.as_slice());
        storage_response.extend_from_slice(expected_hex.as_bytes());
        storage_response.extend_from_slice(br#""}"#);

        let prefix = br#"{"jsonrpc":"2.0","id":1,"result":"0x"#;
        let suffix = br#""}"#;
        let mut rpc_hex_response =
            Vec::with_capacity(prefix.len() + HEX_PAYLOAD_CHARS + suffix.len());
        rpc_hex_response.extend_from_slice(prefix);
        rpc_hex_response.resize(prefix.len() + HEX_PAYLOAD_CHARS, b'a');
        rpc_hex_response.extend_from_slice(suffix);

        let unicode_prefix = br#"{"jsonrpc":"2.0","id":1,"result":""#;
        let escape = br"\uD83D\uDE80";
        let mut rpc_unicode_response = Vec::with_capacity(
            unicode_prefix.len() + escape.len() * UNICODE_ESCAPE_COUNT + suffix.len(),
        );
        rpc_unicode_response.extend_from_slice(unicode_prefix);
        for _ in 0..UNICODE_ESCAPE_COUNT {
            rpc_unicode_response.extend_from_slice(escape);
        }
        rpc_unicode_response.extend_from_slice(suffix);

        Ok(Self {
            proof_nodes,
            state_root,
            storage_key,
            storage_response,
            rpc_hex_response,
            rpc_unicode_response,
        })
    }

    /// Runs `rpc.response.envelope`.
    pub(crate) fn rpc_envelope(&self) -> Result<u64, BenchError> {
        let _ = self;
        parse_rpc_batch(SHORT_RPC_RESPONSE)
    }

    /// Runs `rpc.response.hex_2k`.
    pub(crate) fn rpc_hex_2k(&self) -> Result<u64, BenchError> {
        parse_rpc_batch(&self.rpc_hex_response)
    }

    /// Runs `rpc.response.unicode_256`.
    pub(crate) fn rpc_unicode_256(&self) -> Result<u64, BenchError> {
        parse_rpc_batch(&self.rpc_unicode_response)
    }

    /// Runs `metadata.trie.verify_finney`.
    pub(crate) fn trie_verify_finney(&self) -> Result<u64, BenchError> {
        let slices: Vec<&[u8]> = self.proof_nodes.iter().map(Vec::as_slice).collect();
        let mut checksum: u64 = 0;
        for _ in 0..crypto::MICRO_ITERATIONS {
            let found = verify::proof_nodes(
                measure::opaque(&self.state_root),
                measure::opaque(&self.storage_key),
                measure::opaque(slices.as_slice()),
            )
            .map_err(|_failed| BenchError::InvalidOperation)?
            .ok_or(BenchError::OutputMismatch)?;
            let first = found.first().copied().ok_or(BenchError::OutputMismatch)?;
            checksum = checksum.wrapping_add(u64::from(first));
        }
        Ok(checksum)
    }

    /// Runs `workflow.storage.read_and_verify`.
    pub(crate) fn storage_read_and_verify(&self) -> Result<u64, BenchError> {
        let slices: Vec<&[u8]> = self.proof_nodes.iter().map(Vec::as_slice).collect();
        let mut total: u64 = 0;
        for _ in 0..crypto::MICRO_ITERATIONS {
            total = total.wrapping_add(self.storage_once(&slices)?);
        }
        Ok(total)
    }

    /// Encodes a `state_getStorage` request, parses/decodes its response and verifies the proof.
    fn storage_once(&self, slices: &[&[u8]]) -> Result<u64, BenchError> {
        let mut request_buf = [0_u8; REQUEST_BUFFER_BYTES];
        let request = request::state_get_storage(measure::opaque(&self.storage_key), None, 1);
        let request_plan = request.measure().map_err(|_failed| BenchError::InvalidOperation)?;
        let request_len =
            request_plan.write(&mut request_buf).ok_or(BenchError::InvalidOperation)?;
        let result = match response::parse(measure::opaque(&self.storage_response), 1)
            .map_err(|_failed| BenchError::InvalidOperation)?
        {
            Response::Result(bytes) => bytes,
            Response::Error(_) => return Err(BenchError::InvalidOperation),
        };
        let mut decoded = [0_u8; SYSTEM_NUMBER_BYTES];
        let decoded_len = results::decode_state_get_storage_result(result, Some(&mut decoded))
            .map_err(|_failed| BenchError::InvalidOperation)?
            .ok_or(BenchError::OutputMismatch)?;
        let found = verify::proof_nodes(
            measure::opaque(&self.state_root),
            measure::opaque(&self.storage_key),
            slices,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?
        .ok_or(BenchError::OutputMismatch)?;
        let request_slice = request_buf.get(..request_len).ok_or(BenchError::OutputMismatch)?;
        let decoded_slice = decoded.get(..decoded_len).ok_or(BenchError::OutputMismatch)?;
        Ok(measure::observe_bytes(request_slice)
            ^ measure::observe_bytes(decoded_slice)
            ^ measure::observe_bytes(found))
    }
}

/// Parses `payload` `MICRO_ITERATIONS` times and sums the result byte lengths.
fn parse_rpc_batch(payload: &[u8]) -> Result<u64, BenchError> {
    let mut checksum: u64 = 0;
    for _ in 0..crypto::MICRO_ITERATIONS {
        let result = match response::parse(measure::opaque(payload), 1)
            .map_err(|_failed| BenchError::InvalidOperation)?
        {
            Response::Result(bytes) => bytes,
            Response::Error(_) => return Err(BenchError::InvalidOperation),
        };
        checksum = checksum.wrapping_add(u64::try_from(result.len()).unwrap_or(u64::MAX));
    }
    Ok(checksum)
}
