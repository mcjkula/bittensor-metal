//! The bit-sequence fixtures, with the proofs generated from each bit-sequence metadata patch
//! set, and the proof-occurrence fixtures.

use metadata::decode::census;
use metadata::decode::open::Metadata;
use metadata::proof::generate::{Generator, TransactionParts};
use metadata::proof::merkle;
use metadata::registry::TypeId;
use vectors::table::Row;
use vectors::{bit_sequence, metadata_proof};

use crate::emit::{self, Emitter};
use crate::error::FixtureError;
use crate::fixtures;

/// Decimals of TAO.
const TAO_DECIMALS: u8 = 9;

/// The token symbol of TAO.
const TAO: &[u8] = b"TAO";

/// Bits of the bit sequence that each metadata patch set's transaction carries.
const TRANSACTION_BIT_LEN: u32 = 9;

/// Bytes of the alternate call: its pallet and call index, then zeros.
const ALTERNATE_CALL_BYTES: usize = 10;

/// Bytes of a call's pallet and call index.
const CALL_PREFIX_BYTES: usize = 2;

/// The metadata version of the V15 patch sets.
const METADATA_V15: u8 = 15;

/// The metadata version of the V16 patch sets.
const METADATA_V16: u8 = 16;

/// Bytes of the `CheckMetadataHash` digest at the end of the implicit values.
const DIGEST_BYTES: usize = 32;

/// The proof and value arrays of each metadata patch set, in the order of `BitMetadataFixture`.
const METADATA_ARRAYS: [&str; 5] =
    ["value_proof", "incomplete_proof", "transaction_proof", "extension", "implicit"];

/// The C declarations of the bit-sequence vector table.
const SEQUENCE_TYPE: &str = "typedef struct BitSequenceFixture {\nconst char *id;\nBittensorMetalBitSequenceFormat format;\nuint32_t bit_len;\nBittensorMetalSlice encoded, storage, bits;\n} BitSequenceFixture;\n";

/// The C declarations of the bit-sequence metadata table and its copy function.
const METADATA_TYPE: &str = "typedef struct BitMetadataFixture {\nuint8_t version;\nBittensorMetalBitSequenceFormat format;\nuint32_t type_id, call_type_id;\nsize_t extension_index, vector_index;\nuint8_t call_prefix[2];\nconst BittensorMetalSlice *metadata_parts;\nsize_t metadata_part_count, metadata_len;\nBittensorMetalSlice value_proof, incomplete_proof, transaction_proof, extension, implicit;\nuint8_t digest[32];\n} BitMetadataFixture;\nvoid bit_metadata_copy(const BitMetadataFixture *fixture, uint8_t *out);\n";

/// The C function that joins the parts of a patched metadata.
const METADATA_COPY: &str = "void bit_metadata_copy(const BitMetadataFixture *fixture, uint8_t *out) {\nsize_t offset = 0;\nfor (size_t i = 0; i < fixture->metadata_part_count; ++i) {\nconst BittensorMetalSlice part = fixture->metadata_parts[i];\nmemcpy(out + offset, part.ptr, part.len);\noffset += part.len;\n}\n}\n";

/// The C declarations of the proof-occurrence table.
const OCCURRENCE_TYPE: &str = "typedef struct ProofOccurrenceFixture { uint8_t version; const char *pallet, *name; BittensorMetalSlice call; size_t proof_bytes; uint8_t proof_sha256[32]; } ProofOccurrenceFixture;\n";

/// One patch of a metadata patch set: where it starts in the base, how many bytes it replaces,
/// and what replaces them.
struct Patch {
    /// Where the replaced bytes start.
    offset: usize,
    /// Where the replaced bytes end.
    end: usize,
    /// The bytes that replace them.
    replacement: Vec<u8>,
}

/// One run of bytes of a patched metadata: a range of its base or a replacement.
struct Part<'bytes> {
    /// The array the run lies in.
    name: String,
    /// Where the run starts in that array.
    offset: usize,
    /// The bytes of the run.
    bytes: &'bytes [u8],
}

/// What the table row of one metadata patch set needs beyond its vector row.
struct Generated {
    /// Index of the nine-bit vector of the set's store and order.
    vector_index: usize,
    /// Bytes of the patched metadata.
    metadata_len: usize,
    /// The metadata digest.
    digest: [u8; DIGEST_BYTES],
}

/// Defines the bit-sequence vectors and the metadata patch sets with their proofs.
pub(crate) fn bit_sequences(output: &mut Emitter) -> Result<(), FixtureError> {
    output.header_text(SEQUENCE_TYPE);
    let count = bit_sequence::VECTORS.rows().count();
    output.header(format_args!(
        "extern const BitSequenceFixture bit_sequence_fixtures[{count}];\n"
    ))?;
    for (index, vector) in bit_sequence::VECTORS.rows().enumerate() {
        output.field_fmt(format_args!("bit_encoded_{index}"), &vector, "encoded")?;
        let storage = emit::cell(&vector, "storage")?;
        if !storage.as_str().is_empty() {
            output.hex_fmt(format_args!("bit_storage_{index}"), storage)?;
        }
        let bits = emit::cell(&vector, "bits")?.as_str();
        if !bits.is_empty() {
            output.bytes_fmt(format_args!("bit_bits_{index}"), bits.as_bytes())?;
        }
    }
    output.source_text("const BitSequenceFixture bit_sequence_fixtures[] = {\n");
    for (index, vector) in bit_sequence::VECTORS.rows().enumerate() {
        let id = emit::cell(&vector, "id")?.as_str();
        let store: u8 = emit::unsigned(&vector, "store")?;
        let order: u8 = emit::unsigned(&vector, "order")?;
        let bit_len: u32 = emit::unsigned(&vector, "bit_len")?;
        output.source(format_args!("{{\"{id}\", {{{store}, {order}}}, {bit_len}, {{bit_encoded_{index}, sizeof(bit_encoded_{index})}}, "))?;
        if emit::cell(&vector, "storage")?.as_str().is_empty() {
            output.source_text("{NULL, 0}, ");
        } else {
            output
                .source(format_args!("{{bit_storage_{index}, sizeof(bit_storage_{index})}}, "))?;
        }
        if emit::cell(&vector, "bits")?.as_str().is_empty() {
            output.source_text("{NULL, 0}},\n");
        } else {
            output.source(format_args!("{{bit_bits_{index}, sizeof(bit_bits_{index})}}}},\n"))?;
        }
    }
    output.source_text("};\n");
    output.header_text(METADATA_TYPE);
    let sets = bit_sequence::METADATA.rows().count();
    output
        .header(format_args!("extern const BitMetadataFixture bit_metadata_fixtures[{sets}];\n"))?;
    output.bytes("bit_metadata_v15", vectors::metadata::SUBTENSOR_SPEC452_V15)?;
    output.bytes("bit_metadata_v16", vectors::metadata::SUBTENSOR_SPEC452_V16)?;
    if metadata_proof::EXPECTATION_METADATA.rows().count() != sets {
        return Err(FixtureError::Mismatch);
    }
    let mut generated = Vec::new();
    // reason: the two tables list the same sets, and the count and every id are compared.
    for (index, (set, expectation)) in
        bit_sequence::METADATA.rows().zip(metadata_proof::EXPECTATION_METADATA.rows()).enumerate()
    {
        if emit::cell(&set, "id")?.as_str() != emit::cell(&expectation, "id")?.as_str() {
            return Err(FixtureError::Mismatch);
        }
        let digest = emit::cell(&expectation, "digest")?
            .parse_bytes::<DIGEST_BYTES>()
            .map_err(FixtureError::Hex)?;
        generated.push(metadata_set(index, &set, &digest, output)?);
    }
    output.source_text("const BitMetadataFixture bit_metadata_fixtures[] = {\n");
    // reason: `generated` holds one entry for each set, pushed in the order of the rows.
    for (index, (set, entry)) in bit_sequence::METADATA.rows().zip(&generated).enumerate() {
        table_row(index, &set, entry, output)?;
    }
    output.source_text("};\n");
    output.source_text(METADATA_COPY);
    Ok(())
}

/// Writes the table row of the metadata patch set `set`, the `index`th.
fn table_row(
    index: usize,
    set: &Row,
    entry: &Generated,
    output: &mut Emitter,
) -> Result<(), FixtureError> {
    let version: u8 = emit::unsigned(set, "version")?;
    let store: u8 = emit::unsigned(set, "store")?;
    let order: u8 = emit::unsigned(set, "order")?;
    let type_id: u32 = emit::unsigned(set, "type_id")?;
    let call_type_id: u32 = emit::unsigned(set, "call_type_id")?;
    let extension_index: usize = emit::unsigned(set, "extension_index")?;
    let [first_prefix, second_prefix] = emit::cell(set, "call_prefix")?
        .parse_bytes::<CALL_PREFIX_BYTES>()
        .map_err(FixtureError::Hex)?;
    let vector_index = entry.vector_index;
    output.source(format_args!("{{{version}, {{{store}, {order}}}, {type_id}, {call_type_id}, {extension_index}, {vector_index}, {{{first_prefix}, {second_prefix}}},\n"))?;
    let metadata_len = entry.metadata_len;
    output.source(format_args!("bit_metadata_parts_{index}, sizeof(bit_metadata_parts_{index}) / sizeof(bit_metadata_parts_{index}[0]), {metadata_len},\n"))?;
    for name in METADATA_ARRAYS {
        output.source(format_args!("{{bit_{name}_{index}, sizeof(bit_{name}_{index})}},\n"))?;
    }
    output.initializer(&entry.digest)?;
    output.source_text("},\n");
    Ok(())
}

/// Returns the patches of the set `index` to `base`, each checked against the bytes it replaces.
fn patches(base: &[u8], index: usize) -> Result<Vec<Patch>, FixtureError> {
    let mut output = Vec::new();
    for patch in bit_sequence::METADATA_PATCHES.rows() {
        if emit::unsigned::<usize>(&patch, "row")? != index {
            continue;
        }
        let offset: usize = emit::unsigned(&patch, "offset")?;
        let expected = emit::decode(emit::cell(&patch, "expected")?)?;
        let end = offset.checked_add(expected.len()).ok_or(FixtureError::Overflow)?;
        if base.get(offset..end) != Some(expected.as_slice()) {
            return Err(FixtureError::Mismatch);
        }
        output.push(Patch {
            offset,
            end,
            replacement: emit::decode(emit::cell(&patch, "replacement")?)?,
        });
    }
    Ok(output)
}

/// Defines the parts and the proofs of the metadata patch set `set`, the `index`th.
fn metadata_set(
    index: usize,
    set: &Row,
    digest: &[u8; DIGEST_BYTES],
    output: &mut Emitter,
) -> Result<Generated, FixtureError> {
    let version: u8 = emit::unsigned(set, "version")?;
    let (base, base_name) = match version {
        METADATA_V15 => (vectors::metadata::SUBTENSOR_SPEC452_V15, "bit_metadata_v15"),
        METADATA_V16 => (vectors::metadata::SUBTENSOR_SPEC452_V16, "bit_metadata_v16"),
        _ => return Err(FixtureError::MissingItem),
    };
    let patches = patches(base, index)?;
    let mut parts: Vec<Part<'_>> = Vec::new();
    let mut cursor: usize = 0;
    for (patch_index, patch) in patches.iter().enumerate() {
        if patch.offset != cursor {
            let run = base.get(cursor..patch.offset).ok_or(FixtureError::Mismatch)?;
            parts.push(Part { name: String::from(base_name), offset: cursor, bytes: run });
        }
        if !patch.replacement.is_empty() {
            let name = format!("bit_metadata_replacement_{index}_{patch_index}");
            output.bytes(&name, &patch.replacement)?;
            parts.push(Part { name, offset: 0, bytes: &patch.replacement });
        }
        cursor = patch.end;
    }
    if cursor != base.len() {
        let run = base.get(cursor..).ok_or(FixtureError::Mismatch)?;
        parts.push(Part { name: String::from(base_name), offset: cursor, bytes: run });
    }
    output.source(format_args!("const BittensorMetalSlice bit_metadata_parts_{index}[] = {{\n"))?;
    let mut encoded = Vec::new();
    for part in &parts {
        let (name, offset, len) = (&part.name, part.offset, part.bytes.len());
        output.source(format_args!("{{{name} + {offset}, {len}}},\n"))?;
        encoded.extend_from_slice(part.bytes);
    }
    output.source_text("};\n");
    let mut workspace = vec![0_u8; census::workspace_len(&encoded).map_err(FixtureError::Size)?];
    let source = Metadata::init(&encoded, &mut workspace).map_err(FixtureError::Open)?;
    let info = merkle::digest_info(&source, TAO_DECIMALS, TAO);
    let call_type = TypeId::new(emit::unsigned(set, "call_type_id")?);
    let prefix = emit::decode(emit::cell(set, "call_prefix")?)?;
    let empty_call = [prefix.as_slice(), &[0]].concat();
    let value =
        Generator::value(&source, call_type, &empty_call, &info).map_err(FixtureError::Generate)?;
    output.bytes_fmt(format_args!("bit_value_proof_{index}"), &written(&value)?)?;
    let alternate = source
        .call_encoding(b"System", b"set_heap_pages")
        .map_err(FixtureError::Query)?
        .ok_or(FixtureError::MissingItem)?;
    let mut alternate_call = [0_u8; ALTERNATE_CALL_BYTES];
    let (call_prefix, _) = alternate_call
        .split_first_chunk_mut::<CALL_PREFIX_BYTES>()
        .ok_or(FixtureError::Overflow)?;
    *call_prefix = [alternate.pallet_index, alternate.call_index];
    let incomplete = Generator::value(&source, call_type, &alternate_call, &info)
        .map_err(FixtureError::Generate)?;
    output.bytes_fmt(format_args!("bit_incomplete_proof_{index}"), &written(&incomplete)?)?;
    let vector_index = nine_bit_vector(set)?;
    let vector = bit_sequence::VECTORS.rows().nth(vector_index).ok_or(FixtureError::MissingRow)?;
    let bits = emit::decode(emit::cell(&vector, "encoded")?)?;
    let call = [prefix.as_slice(), &bits].concat();
    let current = fixtures::first(metadata_proof::CURRENT)?;
    let extension = [emit::decode(emit::cell(&current, "extension")?)?, bits.clone()].concat();
    let implicit =
        with_digest(&emit::decode(emit::cell(&current, "implicit")?)?, &source, digest, &bits)?;
    let tx_parts = TransactionParts { call: &call, extension: &extension, implicit: &implicit };
    let transaction =
        Generator::transaction(&source, &tx_parts, None, &info).map_err(FixtureError::Generate)?;
    output.bytes_fmt(format_args!("bit_transaction_proof_{index}"), &written(&transaction)?)?;
    output.bytes_fmt(format_args!("bit_extension_{index}"), &extension)?;
    output.bytes_fmt(format_args!("bit_implicit_{index}"), &implicit)?;
    Ok(Generated { vector_index, metadata_len: encoded.len(), digest: *digest })
}

/// Returns the index of the first nine-bit vector of the store and order of `set`.
fn nine_bit_vector(set: &Row) -> Result<usize, FixtureError> {
    let store: u8 = emit::unsigned(set, "store")?;
    let order: u8 = emit::unsigned(set, "order")?;
    for (index, vector) in bit_sequence::VECTORS.rows().enumerate() {
        if emit::unsigned::<u8>(&vector, "store")? == store
            && emit::unsigned::<u8>(&vector, "order")? == order
            && emit::unsigned::<u32>(&vector, "bit_len")? == TRANSACTION_BIT_LEN
        {
            return Ok(index);
        }
    }
    Err(FixtureError::MissingItem)
}

/// Returns `implicit` with `source`'s versions and `digest` in its tail, followed by `bits`.
fn with_digest(
    implicit: &[u8],
    source: &Metadata<'_>,
    digest: &[u8; DIGEST_BYTES],
    bits: &[u8],
) -> Result<Vec<u8>, FixtureError> {
    let start = implicit.len().checked_sub(DIGEST_BYTES).ok_or(FixtureError::Overflow)?;
    let kept = implicit.get(..start).ok_or(FixtureError::Overflow)?;
    let mut output = [kept, digest, bits].concat();
    let (spec, rest) = output.split_first_chunk_mut::<4>().ok_or(FixtureError::Overflow)?;
    *spec = source.spec_version().to_le_bytes();
    let (tx, _) = rest.split_first_chunk_mut::<4>().ok_or(FixtureError::Overflow)?;
    *tx = source.transaction_version().to_le_bytes();
    Ok(output)
}

/// Returns the proof `generator` measured, written with exactly the scratch it reports.
fn written(generator: &Generator<'_, '_>) -> Result<Vec<u8>, FixtureError> {
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let mut proof = vec![0_u8; generator.output_len().map_err(FixtureError::Generate)?];
    let written = generator.write(&mut scratch, &mut proof).map_err(FixtureError::Generate)?;
    proof.truncate(written.len);
    Ok(proof)
}

/// Defines the proof-occurrence fixtures: the closure proofs, the proof over zero-sized types,
/// and the call of each census row with its proof's size and SHA-256.
pub(crate) fn proof_occurrences(output: &mut Emitter) -> Result<(), FixtureError> {
    output.bytes("occurrence_metadata_v15", vectors::metadata::SUBTENSOR_SPEC419_V15)?;
    for (index, closure) in metadata_proof::OCCURRENCE_CLOSURE.rows().enumerate() {
        for field in ["extension", "implicit", "proof", "digest"] {
            output.field_fmt(format_args!("occurrence_{field}_{index}"), &closure, field)?;
        }
    }
    let zero = fixtures::first(metadata_proof::OCCURRENCE_ZERO_SIZED)?;
    for field in ["proof", "call", "extension", "implicit", "header"] {
        output.field_fmt(format_args!("occurrence_zero_{field}"), &zero, field)?;
    }
    output.header_text(OCCURRENCE_TYPE);
    let count = metadata_proof::OCCURRENCE_CENSUS.rows().count();
    output.header(format_args!(
        "extern const ProofOccurrenceFixture proof_occurrence_fixtures[{count}];\n"
    ))?;
    for (index, census_row) in metadata_proof::OCCURRENCE_CENSUS.rows().enumerate() {
        output.field_fmt(format_args!("occurrence_call_{index}"), &census_row, "call")?;
    }
    output.source_text("const ProofOccurrenceFixture proof_occurrence_fixtures[] = {\n");
    for (index, census_row) in metadata_proof::OCCURRENCE_CENSUS.rows().enumerate() {
        let version: u8 = emit::unsigned(&census_row, "version")?;
        let pallet = emit::cell(&census_row, "pallet")?.as_str();
        let name = emit::cell(&census_row, "name")?.as_str();
        let size: usize = emit::unsigned(&census_row, "proof_size")?;
        output.source(format_args!("{{{version}, \"{pallet}\", \"{name}\", {{occurrence_call_{index}, sizeof(occurrence_call_{index})}}, {size}, {{"))?;
        let hash = emit::cell(&census_row, "proof_sha256")?.parse_bytes::<DIGEST_BYTES>();
        for byte in hash.map_err(FixtureError::Hex)? {
            output.source(format_args!("{byte},"))?;
        }
        output.source_text("}},\n");
    }
    output.source_text("};\n");
    Ok(())
}
