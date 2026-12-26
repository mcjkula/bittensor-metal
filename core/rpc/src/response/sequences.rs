//! The results that carry sequences of hex byte strings: headers and blocks with their digest
//! logs and extrinsics, storage key pages, storage changes and read proofs.
//!
//! Each decoder measures the sequences first, and writes them only when every output holds what
//! it needs; the measure is returned either way.

use crate::json::reader::{ParseError, Reader, Token};
use crate::response::results;
use crate::response::token::{self, HexEncoding};

/// The count of byte strings in a sequence and their bytes together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteSequenceExtent {
    /// Number of byte strings.
    pub count: usize,
    /// Bytes of all of them together.
    pub byte_count: usize,
}

/// A Substrate header and the extent of its digest logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    /// The parent block hash.
    pub parent_hash: [u8; results::HASH_BYTES],
    /// The block number.
    pub number: u64,
    /// The state root.
    pub state_root: [u8; results::HASH_BYTES],
    /// The extrinsics root.
    pub extrinsics_root: [u8; results::HASH_BYTES],
    /// The digest logs.
    pub digest: ByteSequenceExtent,
}

/// A Substrate block: its header and the extent of its extrinsics.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Block {
    /// The header.
    pub header: Header,
    /// The extrinsics.
    pub extrinsics: ByteSequenceExtent,
}

/// One storage change of a `state_queryStorageAt` result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageChange {
    /// Index of the change set's block.
    pub block_index: usize,
    /// Bytes of the key.
    pub key_size: usize,
    /// Bytes of the value; zero when there is none.
    pub value_size: usize,
    /// Whether the change sets a value rather than removing it.
    pub value_present: bool,
}

/// The extent of a `state_queryStorageAt` result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageChangeExtent {
    /// Number of change sets, one per block.
    pub block_count: usize,
    /// Number of changes in all of them.
    pub change_count: usize,
    /// Bytes of every key and value together.
    pub byte_count: usize,
}

/// A `state_getReadProof` result: its block and the extent of its proof nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadProof {
    /// The block the proof is of.
    pub at: [u8; results::HASH_BYTES],
    /// The proof nodes.
    pub proof: ByteSequenceExtent,
}

/// Slots a decoder writes storage changes into.
pub trait StorageChanges {
    /// Number of slots.
    fn len(&self) -> usize;

    /// Whether there is no slot.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Writes `change` into the slot at `index`, which is below [`StorageChanges::len`].
    fn set(&mut self, index: usize, change: &StorageChange);
}

impl StorageChanges for [StorageChange] {
    fn len(&self) -> usize {
        <[StorageChange]>::len(self)
    }

    fn set(&mut self, index: usize, change: &StorageChange) {
        if let Some(slot) = self.get_mut(index) {
            *slot = *change;
        }
    }
}

/// The outputs a `state_queryStorageAt` result is written into, each holding what it needs.
struct ChangeOutputs<'output, C: StorageChanges + ?Sized> {
    /// The block hashes.
    blocks: &'output mut [[u8; results::HASH_BYTES]],
    /// The changes.
    changes: &'output mut C,
    /// The keys and values, packed.
    bytes: &'output mut [u8],
    /// Whether any hex string in the validated first pass held JSON escapes.
    encoding: HexEncoding,
}

/// The JSON of a validated hex array and whether any element held JSON escapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SequenceJson<'input> {
    /// The JSON array slice.
    json: &'input [u8],
    /// Whether any element held JSON escapes during pass 1.
    encoding: HexEncoding,
}

/// The JSON of a block's digest logs and of its extrinsics.
struct BlockJson<'input> {
    /// The `logs` array.
    logs: SequenceJson<'input>,
    /// The `extrinsics` array.
    extrinsics: SequenceJson<'input>,
}

/// The extent of no byte string.
const EMPTY_EXTENT: ByteSequenceExtent = ByteSequenceExtent { count: 0, byte_count: 0 };

/// The header a decoder reads into.
const EMPTY_HEADER: Header = Header {
    parent_hash: [0; results::HASH_BYTES],
    number: 0,
    state_root: [0; results::HASH_BYTES],
    extrinsics_root: [0; results::HASH_BYTES],
    digest: EMPTY_EXTENT,
};

/// Where a change array starts in the outputs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChangeStart {
    /// Index of the change set's block.
    block_index: usize,
    /// Changes written before the array.
    change_count: usize,
    /// Bytes written before the array.
    byte_count: usize,
}

/// The `chain_getHeader` result, or `None` for `null`; the digest logs are written into
/// `digest_bytes` and their lengths into `digest_lengths` when both hold what they need.
pub fn decode_chain_get_header_result(
    input: &[u8],
    digest_bytes: Option<&mut [u8]>,
    digest_lengths: Option<&mut [usize]>,
) -> Result<Option<Header>, ParseError> {
    let mut reader = Reader::new(input);
    let first = reader.read_required()?;
    if first == Token::Null {
        results::end(&mut reader)?;
        return Ok(None);
    }
    let mut header = EMPTY_HEADER;
    let logs_json = parse_header(&mut reader, &first, &mut header)?;
    results::end(&mut reader)?;
    if let (Some(bytes), Some(lengths)) = (digest_bytes, digest_lengths) {
        write_sequence(&logs_json, header.digest, bytes, lengths)?;
    }
    Ok(Some(header))
}

/// The `chain_getBlock` result, or `None` for `null`; the digest logs and the extrinsics are
/// written, with their lengths, when all four outputs hold what they need.
pub fn decode_chain_get_block_result(
    input: &[u8],
    digest_bytes: Option<&mut [u8]>,
    digest_lengths: Option<&mut [usize]>,
    extrinsic_bytes: Option<&mut [u8]>,
    extrinsic_lengths: Option<&mut [usize]>,
) -> Result<Option<Block>, ParseError> {
    let mut block = Block { header: EMPTY_HEADER, extrinsics: EMPTY_EXTENT };
    let Some(parsed) = parse_block_result(input, &mut block)? else { return Ok(None) };
    let (Some(digest_out), Some(digest_len_out)) = (digest_bytes, digest_lengths) else {
        return Ok(Some(block));
    };
    let (Some(extrinsic_out), Some(extrinsic_len_out)) = (extrinsic_bytes, extrinsic_lengths)
    else {
        return Ok(Some(block));
    };
    let digest = exact(block.header.digest, digest_out, digest_len_out);
    let extrinsics = exact(block.extrinsics, extrinsic_out, extrinsic_len_out);
    if let (Some((digest_bytes_exact, digest_lengths_exact)), Some((bytes_exact, lengths_exact))) =
        (digest, extrinsics)
    {
        write_hex_sequence(&parsed.logs, digest_bytes_exact, digest_lengths_exact)?;
        write_hex_sequence(&parsed.extrinsics, bytes_exact, lengths_exact)?;
    }
    Ok(Some(block))
}

/// The keys of a `state_getKeysPaged` result; they are written into `output` and their lengths
/// into `lengths` when both hold what they need.
pub fn decode_state_get_keys_paged_result(
    input: &[u8],
    output: Option<&mut [u8]>,
    lengths: Option<&mut [usize]>,
) -> Result<ByteSequenceExtent, ParseError> {
    let mut reader = Reader::new(input);
    let first = reader.read_required()?;
    let (required, keys_json) = measure_hex_sequence(&mut reader, &first)?;
    results::end(&mut reader)?;
    if let (Some(bytes), Some(sizes)) = (output, lengths) {
        write_sequence(&keys_json, required, bytes, sizes)?;
    }
    Ok(required)
}

/// The extent of a `state_queryStorageAt` result; the block hashes, the changes and the packed
/// keys and values are written when all three outputs hold what they need.
pub fn decode_state_query_storage_at_result<C: StorageChanges + ?Sized>(
    input: &[u8],
    blocks: Option<&mut [[u8; results::HASH_BYTES]]>,
    changes: Option<&mut C>,
    output: Option<&mut [u8]>,
) -> Result<StorageChangeExtent, ParseError> {
    let (required, encoding) = storage_change_extent::<C>(input, None)?;
    let (Some(blocks), Some(changes), Some(bytes)) = (blocks, changes, output) else {
        return Ok(required);
    };
    let Some(blocks) = blocks.get_mut(..required.block_count) else { return Ok(required) };
    if changes.len() < required.change_count {
        return Ok(required);
    }
    let Some(bytes) = bytes.get_mut(..required.byte_count) else { return Ok(required) };
    let (written, _) = storage_change_extent(
        input,
        Some(&mut ChangeOutputs { blocks, changes, bytes, encoding }),
    )?;
    Ok(written)
}

/// The `state_getReadProof` result; the proof nodes are written into `output` and their lengths
/// into `lengths` when both hold what they need.
pub fn decode_state_get_read_proof_result(
    input: &[u8],
    output: Option<&mut [u8]>,
    lengths: Option<&mut [usize]>,
) -> Result<ReadProof, ParseError> {
    let mut reader = Reader::new(input);
    if reader.read_required()? != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut at = None;
    let mut proof = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"at")? {
            if at.is_some() {
                return Err(ParseError::Malformed);
            }
            at = Some(token::fixed_hex::<{ results::HASH_BYTES }>(token::string(&value)?)?);
        } else if token::eq(key, b"proof")? {
            if proof.is_some() {
                return Err(ParseError::Malformed);
            }
            proof = Some(measure_hex_sequence(&mut reader, &value)?);
        } else {
            reader.skip_value(&value)?;
        }
    }
    results::end(&mut reader)?;
    let at = at.ok_or(ParseError::Malformed)?;
    let (extent, proof_json) = proof.ok_or(ParseError::Malformed)?;
    if let (Some(bytes), Some(sizes)) = (output, lengths) {
        write_sequence(&proof_json, extent, bytes, sizes)?;
    }
    Ok(ReadProof { at, proof: extent })
}

/// The outputs cut to `extent`, when both hold what it needs.
fn exact<'output>(
    extent: ByteSequenceExtent,
    bytes: &'output mut [u8],
    lengths: &'output mut [usize],
) -> Option<(&'output mut [u8], &'output mut [usize])> {
    Some((bytes.get_mut(..extent.byte_count)?, lengths.get_mut(..extent.count)?))
}

/// Writes the sequence `sequence` of `extent` when both outputs hold what it needs.
fn write_sequence(
    sequence: &SequenceJson<'_>,
    extent: ByteSequenceExtent,
    bytes: &mut [u8],
    lengths: &mut [usize],
) -> Result<(), ParseError> {
    match exact(extent, bytes, lengths) {
        Some((bytes, lengths)) => write_hex_sequence(sequence, bytes, lengths),
        None => Ok(()),
    }
}

/// Reads a header object, whose first token `first` was just read, into `header`, and returns
/// the JSON of its digest logs; on failure `header` holds what was read.
fn parse_header<'input>(
    reader: &mut Reader<'input>,
    first: &Token<'input>,
    header: &mut Header,
) -> Result<SequenceJson<'input>, ParseError> {
    if *first != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut has_parent_hash = false;
    let mut has_number = false;
    let mut has_state_root = false;
    let mut has_extrinsics_root = false;
    let mut logs_json = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"parentHash")? {
            once_hash(&value, &mut has_parent_hash, &mut header.parent_hash)?;
        } else if token::eq(key, b"number")? {
            if has_number {
                return Err(ParseError::Malformed);
            }
            header.number = token::hex_u64(token::string(&value)?)?;
            has_number = true;
        } else if token::eq(key, b"stateRoot")? {
            once_hash(&value, &mut has_state_root, &mut header.state_root)?;
        } else if token::eq(key, b"extrinsicsRoot")? {
            once_hash(&value, &mut has_extrinsics_root, &mut header.extrinsics_root)?;
        } else if token::eq(key, b"digest")? {
            if logs_json.is_some() {
                return Err(ParseError::Malformed);
            }
            let (extent, logs) = parse_digest(reader, &value)?;
            header.digest = extent;
            logs_json = Some(logs);
        } else {
            reader.skip_value(&value)?;
        }
    }
    let has_hashes = has_parent_hash && has_state_root && has_extrinsics_root;
    match logs_json {
        Some(logs) if has_hashes && has_number => Ok(logs),
        _ => Err(ParseError::Malformed),
    }
}

/// Decodes into `hash` the hash a member holds, when the member was not read before.
fn once_hash(
    value: &Token<'_>,
    seen: &mut bool,
    hash: &mut [u8; results::HASH_BYTES],
) -> Result<(), ParseError> {
    if *seen {
        return Err(ParseError::Malformed);
    }
    token::decode_hex(token::string(value)?, hash)?;
    *seen = true;
    Ok(())
}

/// Reads a digest object, whose first token `first` was just read, and returns the extent and
/// the JSON of its `logs`.
fn parse_digest<'input>(
    reader: &mut Reader<'input>,
    first: &Token<'input>,
) -> Result<(ByteSequenceExtent, SequenceJson<'input>), ParseError> {
    if *first != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut logs = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"logs")? {
            if logs.is_some() {
                return Err(ParseError::Malformed);
            }
            logs = Some(measure_hex_sequence(reader, &value)?);
        } else {
            reader.skip_value(&value)?;
        }
    }
    logs.ok_or(ParseError::Malformed)
}

/// Reads a `chain_getBlock` result into `block` and returns the JSON of its logs and of its
/// extrinsics, or `None` for `null`; on failure `block` holds what was read.
fn parse_block_result<'input>(
    input: &'input [u8],
    block: &mut Block,
) -> Result<Option<BlockJson<'input>>, ParseError> {
    let mut reader = Reader::new(input);
    let first = reader.read_required()?;
    if first == Token::Null {
        results::end(&mut reader)?;
        return Ok(None);
    }
    if first != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut json = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"block")? {
            if json.is_some() {
                return Err(ParseError::Malformed);
            }
            json = Some(parse_block(&mut reader, &value, block)?);
        } else {
            reader.skip_value(&value)?;
        }
    }
    results::end(&mut reader)?;
    json.map(Some).ok_or(ParseError::Malformed)
}

/// Reads a block object, whose first token `first` was just read, into `block`.
fn parse_block<'input>(
    reader: &mut Reader<'input>,
    first: &Token<'input>,
    block: &mut Block,
) -> Result<BlockJson<'input>, ParseError> {
    if *first != Token::BeginObject {
        return Err(ParseError::Malformed);
    }
    let mut logs_json = None;
    let mut extrinsics_json = None;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"header")? {
            if logs_json.is_some() {
                return Err(ParseError::Malformed);
            }
            logs_json = Some(parse_header(reader, &value, &mut block.header)?);
        } else if token::eq(key, b"extrinsics")? {
            if extrinsics_json.is_some() {
                return Err(ParseError::Malformed);
            }
            let (extent, json) = measure_hex_sequence(reader, &value)?;
            block.extrinsics = extent;
            extrinsics_json = Some(json);
        } else {
            reader.skip_value(&value)?;
        }
    }
    let (Some(logs), Some(extrinsics)) = (logs_json, extrinsics_json) else {
        return Err(ParseError::Malformed);
    };
    Ok(BlockJson { logs, extrinsics })
}

/// Reads a `state_queryStorageAt` result and returns its extent and hex escaping form, writing it
/// into `outputs` when they are given.
fn storage_change_extent<C: StorageChanges + ?Sized>(
    input: &[u8],
    mut outputs: Option<&mut ChangeOutputs<'_, C>>,
) -> Result<(StorageChangeExtent, HexEncoding), ParseError> {
    let mut reader = Reader::new(input);
    if reader.read_required()? != Token::BeginArray {
        return Err(ParseError::Malformed);
    }
    let mut extent = StorageChangeExtent { block_count: 0, change_count: 0, byte_count: 0 };
    let mut encoding = HexEncoding::Plain;
    // Bound: every pass reads one change set, consuming input, until the array closes.
    loop {
        let item = reader.read_required()?;
        if item == Token::EndArray {
            break;
        }
        if item != Token::BeginObject {
            return Err(ParseError::Malformed);
        }
        let block = change_set(&mut reader, &mut extent, &mut encoding, outputs.as_deref_mut())?;
        if let Some(slot) =
            outputs.as_deref_mut().and_then(|output| output.blocks.get_mut(extent.block_count))
        {
            *slot = block;
        }
        extent.block_count = extent.block_count.checked_add(1).ok_or(ParseError::Malformed)?;
    }
    results::end(&mut reader)?;
    Ok((extent, encoding))
}

/// Reads the members of one change set, whose `{` was just read, into `extent`, writing its
/// changes into `outputs` when they are given, and returns its block hash.
fn change_set<C: StorageChanges + ?Sized>(
    reader: &mut Reader<'_>,
    extent: &mut StorageChangeExtent,
    encoding: &mut HexEncoding,
    mut outputs: Option<&mut ChangeOutputs<'_, C>>,
) -> Result<[u8; results::HASH_BYTES], ParseError> {
    let mut block = [0; results::HASH_BYTES];
    let mut has_block = false;
    let mut saw_changes = false;
    // Bound: every pass reads a member, consuming input, until the object closes.
    while let Some(key) = reader.read_required()?.key_or_end()? {
        let value = reader.read_required()?;
        if token::eq(key, b"block")? {
            once_hash(&value, &mut has_block, &mut block)?;
        } else if token::eq(key, b"changes")? {
            if saw_changes {
                return Err(ParseError::Malformed);
            }
            saw_changes = true;
            let start = ChangeStart {
                block_index: extent.block_count,
                change_count: extent.change_count,
                byte_count: extent.byte_count,
            };
            let parsed = change_array(reader, &value, &start, encoding, outputs.as_deref_mut())?;
            extent.change_count =
                extent.change_count.checked_add(parsed.count).ok_or(ParseError::Malformed)?;
            extent.byte_count =
                extent.byte_count.checked_add(parsed.byte_count).ok_or(ParseError::Malformed)?;
        } else {
            reader.skip_value(&value)?;
        }
    }
    if !saw_changes || !has_block {
        return Err(ParseError::Malformed);
    }
    Ok(block)
}

/// Reads one `changes` array, whose first token `first` was just read, and returns its extent,
/// writing it into `outputs` from `start` when they are given.
fn change_array<C: StorageChanges + ?Sized>(
    reader: &mut Reader<'_>,
    first: &Token<'_>,
    start: &ChangeStart,
    encoding: &mut HexEncoding,
    mut outputs: Option<&mut ChangeOutputs<'_, C>>,
) -> Result<ByteSequenceExtent, ParseError> {
    if *first != Token::BeginArray {
        return Err(ParseError::Malformed);
    }
    let mut count: usize = 0;
    let mut byte_count: usize = 0;
    // Bound: every pass reads one change, consuming input, until the array closes.
    loop {
        let item = reader.read_required()?;
        if item == Token::EndArray {
            break;
        }
        if item != Token::BeginArray {
            return Err(ParseError::Malformed);
        }
        let key_raw = token::string(&reader.read_required()?)?;
        let value_raw = match reader.read_required()? {
            Token::Null => None,
            Token::String(raw) => Some(raw),
            Token::BeginObject
            | Token::EndObject
            | Token::BeginArray
            | Token::EndArray
            | Token::Key(_)
            | Token::Number(_)
            | Token::Boolean(_) => return Err(ParseError::Malformed),
        };
        if reader.read_required()? != Token::EndArray {
            return Err(ParseError::Malformed);
        }
        let (key_size, value_size) = if let Some(output) = outputs.as_deref_mut() {
            let offset = start.byte_count.saturating_add(byte_count);
            let key_len = decode_validated_into(offset, key_raw, output.encoding, output.bytes)?;
            let value_len = match value_raw {
                Some(raw) => decode_validated_into(
                    offset.saturating_add(key_len),
                    raw,
                    output.encoding,
                    output.bytes,
                )?,
                None => 0,
            };
            let change = StorageChange {
                block_index: start.block_index,
                key_size: key_len,
                value_size: value_len,
                value_present: value_raw.is_some(),
            };
            output.changes.set(start.change_count.saturating_add(count), &change);
            (key_len, value_len)
        } else {
            let key_len = measure_hex(key_raw, encoding)?;
            let value_len = match value_raw {
                Some(raw) => measure_hex(raw, encoding)?,
                None => 0,
            };
            (key_len, value_len)
        };
        byte_count = byte_count.checked_add(key_size).ok_or(ParseError::Malformed)?;
        byte_count = byte_count.checked_add(value_size).ok_or(ParseError::Malformed)?;
        count = count.checked_add(1).ok_or(ParseError::Malformed)?;
    }
    Ok(ByteSequenceExtent { count, byte_count })
}

/// Measures the hex string `raw` and records into `encoding` whether it used JSON escapes.
fn measure_hex(raw: &[u8], encoding: &mut HexEncoding) -> Result<usize, ParseError> {
    let (len, item_encoding) = token::decoded_len_with_encoding(raw)?;
    if item_encoding == HexEncoding::Escaped {
        *encoding = HexEncoding::Escaped;
    }
    Ok(len)
}

/// Decodes the already-validated hex string `raw` into `bytes` starting at `offset` and returns
/// its byte length.
fn decode_validated_into(
    offset: usize,
    raw: &[u8],
    encoding: HexEncoding,
    bytes: &mut [u8],
) -> Result<usize, ParseError> {
    let tail = bytes.get_mut(offset..).ok_or(ParseError::Malformed)?;
    token::decode_validated_hex(raw, encoding, tail)
}

/// Reads an array of hex strings, whose `[` `first` was just read, and returns its extent and
/// its JSON.
fn measure_hex_sequence<'input>(
    reader: &mut Reader<'input>,
    first: &Token<'input>,
) -> Result<(ByteSequenceExtent, SequenceJson<'input>), ParseError> {
    if *first != Token::BeginArray {
        return Err(ParseError::Malformed);
    }
    let start = reader.value_start();
    let mut count: usize = 0;
    let mut byte_count: usize = 0;
    let mut encoding = HexEncoding::Plain;
    // Bound: every pass reads one string, consuming input, until the array closes.
    loop {
        let item = reader.read_required()?;
        if item == Token::EndArray {
            break;
        }
        let len = measure_hex(token::string(&item)?, &mut encoding)?;
        byte_count = byte_count.checked_add(len).ok_or(ParseError::Malformed)?;
        count = count.checked_add(1).ok_or(ParseError::Malformed)?;
    }
    Ok((
        ByteSequenceExtent { count, byte_count },
        SequenceJson { json: reader.span(start), encoding },
    ))
}

/// Writes the strings of the measured array `sequence` into `bytes` and their lengths into
/// `lengths`, one for each slot.
fn write_hex_sequence(
    sequence: &SequenceJson<'_>,
    bytes: &mut [u8],
    lengths: &mut [usize],
) -> Result<(), ParseError> {
    let mut reader = Reader::new(sequence.json);
    let _: Token<'_> = reader.read_required()?;
    let mut byte_count: usize = 0;
    for size in lengths {
        let raw = token::string(&reader.read_required()?)?;
        let written = decode_validated_into(byte_count, raw, sequence.encoding, bytes)?;
        *size = written;
        byte_count = byte_count.saturating_add(written);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &[u8] = br#"{"parentHash":"0x1111111111111111111111111111111111111111111111111111111111111111","number":"0x2a","stateRoot":"0x2222222222222222222222222222222222222222222222222222222222222222","extrinsicsRoot":"0x3333333333333333333333333333333333333333333333333333333333333333","digest":{"logs":["0x0102","0x03"]}}"#;
    const BLOCK: &[u8] = br#"{"block":{"header":{"parentHash":"0x1111111111111111111111111111111111111111111111111111111111111111","number":"0x2a","stateRoot":"0x2222222222222222222222222222222222222222222222222222222222222222","extrinsicsRoot":"0x3333333333333333333333333333333333333333333333333333333333333333","digest":{"logs":["0x0102","0x03"]}},"extrinsics":["0xaabb","0xcc"]},"justifications":null}"#;
    const EMPTY_CHANGE: StorageChange =
        StorageChange { block_index: 9, key_size: 9, value_size: 9, value_present: true };

    #[test]
    fn headers_and_blocks_write_their_sequences() {
        let mut digest_bytes = [0_u8; 3];
        let mut digest_lengths = [0_usize; 2];
        let header = decode_chain_get_header_result(
            HEADER,
            Some(&mut digest_bytes),
            Some(&mut digest_lengths),
        );
        assert_eq!(header.map(|parsed| parsed.map(|value| value.number)), Ok(Some(42)));
        assert_eq!(
            header.map(|parsed| parsed.map(|value| value.parent_hash)),
            Ok(Some([0x11; 32]))
        );
        assert_eq!(digest_bytes, [1, 2, 3]);
        assert_eq!(digest_lengths, [2, 1]);
        let mut extrinsic_bytes = [0_u8; 3];
        let mut extrinsic_lengths = [0_usize; 2];
        let block = decode_chain_get_block_result(
            BLOCK,
            Some(&mut digest_bytes),
            Some(&mut digest_lengths),
            Some(&mut extrinsic_bytes),
            Some(&mut extrinsic_lengths),
        );
        assert_eq!(
            block.map(|parsed| parsed.map(|value| value.extrinsics)),
            Ok(Some(ByteSequenceExtent { count: 2, byte_count: 3 }))
        );
        assert_eq!(extrinsic_bytes, [0xAA, 0xBB, 0xCC]);
        assert_eq!(extrinsic_lengths, [2, 1]);
        assert_eq!(decode_chain_get_header_result(b"null", None, None), Ok(None));
        assert_eq!(decode_chain_get_block_result(b"null", None, None, None, None), Ok(None));
    }

    #[test]
    fn short_outputs_are_left_untouched() {
        let mut digest_bytes = [0xA5_u8; 2];
        let mut digest_lengths = [7_usize; 2];
        let header = decode_chain_get_header_result(
            HEADER,
            Some(&mut digest_bytes),
            Some(&mut digest_lengths),
        );
        assert_eq!(
            header.map(|parsed| parsed.map(|value| value.digest)),
            Ok(Some(ByteSequenceExtent { count: 2, byte_count: 3 }))
        );
        assert_eq!(digest_bytes, [0xA5; 2]);
        assert_eq!(digest_lengths, [7; 2]);
        let mut full_bytes = [0xA5_u8; 3];
        let mut full_lengths = [7_usize; 2];
        let mut extrinsic_bytes = [0xA5_u8; 3];
        let mut extrinsic_lengths = [7_usize; 1];
        let block = decode_chain_get_block_result(
            BLOCK,
            Some(&mut full_bytes),
            Some(&mut full_lengths),
            Some(&mut extrinsic_bytes),
            Some(&mut extrinsic_lengths),
        );
        assert_eq!(block.map(|parsed| parsed.map(|value| value.extrinsics.count)), Ok(Some(2)));
        assert_eq!(full_bytes, [0xA5; 3]);
        assert_eq!(extrinsic_lengths, [7]);
    }

    /// The number of the header whose `number` field holds `number`.
    fn header_number(number: &[u8]) -> Result<Option<u64>, ParseError> {
        let hash: &[u8] = b"0x1111111111111111111111111111111111111111111111111111111111111111";
        let parts: [&[u8]; 9] = [
            br#"{"parentHash":""#,
            hash,
            br#"","number":""#,
            number,
            br#"","stateRoot":""#,
            hash,
            br#"","extrinsicsRoot":""#,
            hash,
            br#"","digest":{"logs":[]}}"#,
        ];
        let mut text = [0_u8; 512];
        let mut length = 0_usize;
        for part in parts {
            // reason: the parts fit the buffer, and a cut one fails the decode.
            for (slot, &byte) in text.iter_mut().skip(length).zip(part) {
                *slot = byte;
            }
            length = length.saturating_add(part.len());
        }
        let header = decode_chain_get_header_result(text.get(..length).unwrap_or(&[]), None, None)?;
        Ok(header.map(|value| value.number))
    }

    #[test]
    fn header_numbers_need_one_hex_digit_after_json_unescaping() {
        assert_eq!(header_number(b"0x"), Err(ParseError::Malformed));
        assert_eq!(header_number(br"\u0030x"), Err(ParseError::Malformed));
        assert_eq!(header_number(br"0x\u0032a"), Ok(Some(42)));
        assert_eq!(header_number(b"0xffffffffffffffff"), Ok(Some(u64::MAX)));
        assert_eq!(header_number(b"0x10000000000000000"), Err(ParseError::Malformed));
    }

    #[test]
    fn keys_changes_and_proofs_are_measured_and_written() {
        let mut bytes = [0_u8; 3];
        let mut lengths = [0_usize; 2];
        assert_eq!(
            decode_state_get_keys_paged_result(
                br#"["0x0102","0x03"]"#,
                Some(&mut bytes),
                Some(&mut lengths)
            ),
            Ok(ByteSequenceExtent { count: 2, byte_count: 3 })
        );
        assert_eq!((bytes, lengths), ([1, 2, 3], [2, 1]));
        let mut blocks = [[0_u8; 32]; 1];
        let mut changes = [EMPTY_CHANGE; 2];
        let mut change_bytes = [0_u8; 4];
        let storage = decode_state_query_storage_at_result(
            br#"[{"block":"0x1111111111111111111111111111111111111111111111111111111111111111","changes":[["0x01","0x0203"],["0x04",null]]}]"#,
            Some(&mut blocks),
            Some(&mut changes[..]),
            Some(&mut change_bytes),
        );
        assert_eq!(
            storage,
            Ok(StorageChangeExtent { block_count: 1, change_count: 2, byte_count: 4 })
        );
        assert_eq!(change_bytes, [1, 2, 3, 4]);
        assert_eq!(blocks, [[0x11; 32]]);
        assert_eq!(
            changes,
            [
                StorageChange { block_index: 0, key_size: 1, value_size: 2, value_present: true },
                StorageChange { block_index: 0, key_size: 1, value_size: 0, value_present: false },
            ]
        );
        let mut proof_bytes = [0_u8; 3];
        let mut proof_lengths = [0_usize; 2];
        let proof = decode_state_get_read_proof_result(
            br#"{"at":"0x2222222222222222222222222222222222222222222222222222222222222222","proof":["0x0102","0x03"]}"#,
            Some(&mut proof_bytes),
            Some(&mut proof_lengths),
        );
        assert_eq!(
            proof,
            Ok(ReadProof { at: [0x22; 32], proof: ByteSequenceExtent { count: 2, byte_count: 3 } })
        );
        assert_eq!((proof_bytes, proof_lengths), ([1, 2, 3], [2, 1]));
    }

    #[test]
    fn storage_changes_reject_incomplete_sets() {
        let rejected: [&[u8]; 4] = [
            br#"[{"block":"0x1111111111111111111111111111111111111111111111111111111111111111"}]"#,
            br#"[{"changes":[]}]"#,
            br#"[{"block":"0x1111111111111111111111111111111111111111111111111111111111111111","changes":[["0x01",1]]}]"#,
            br#"[{"block":"0x1111111111111111111111111111111111111111111111111111111111111111","changes":[],"changes":[]}]"#,
        ];
        for input in rejected {
            assert_eq!(
                decode_state_query_storage_at_result::<[StorageChange]>(input, None, None, None),
                Err(ParseError::Malformed)
            );
        }
    }

    #[test]
    fn nesting_reaches_eight_levels_and_not_nine() {
        assert_eq!(
            decode_state_get_read_proof_result(
                br#"{"at":"0x2222222222222222222222222222222222222222222222222222222222222222","proof":[],"x":[[[[[[[0]]]]]]]}"#,
                None,
                None
            )
            .map(|proof| proof.proof),
            Ok(ByteSequenceExtent { count: 0, byte_count: 0 })
        );
        assert_eq!(
            decode_state_get_read_proof_result(
                br#"{"at":"0x2222222222222222222222222222222222222222222222222222222222222222","proof":[],"x":[[[[[[[[0]]]]]]]]}"#,
                None,
                None
            ),
            Err(ParseError::NestingTooDeep)
        );
    }

    #[test]
    fn escaped_hex_sequences_and_storage_changes_decode_in_pass_two() {
        let mut bytes = [0_u8; 3];
        let mut lengths = [0_usize; 2];
        assert_eq!(
            decode_state_get_keys_paged_result(
                br#"["0x\u0030\u003102","0x03"]"#,
                Some(&mut bytes),
                Some(&mut lengths)
            ),
            Ok(ByteSequenceExtent { count: 2, byte_count: 3 })
        );
        assert_eq!((bytes, lengths), ([1, 2, 3], [2, 1]));

        let mut blocks = [[0_u8; 32]; 1];
        let mut changes = [EMPTY_CHANGE; 2];
        let mut change_bytes = [0_u8; 4];
        let storage = decode_state_query_storage_at_result(
            br#"[{"block":"0x1111111111111111111111111111111111111111111111111111111111111111","changes":[["\u0030x01","0x02\u00303"],["0x04",null]]}]"#,
            Some(&mut blocks),
            Some(&mut changes[..]),
            Some(&mut change_bytes),
        );
        assert_eq!(
            storage,
            Ok(StorageChangeExtent { block_count: 1, change_count: 2, byte_count: 4 })
        );
        assert_eq!(change_bytes, [1, 2, 3, 4]);
    }
}
