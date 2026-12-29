//! The shared upstream bit-sequence vectors through full metadata and through value and
//! transaction proofs of the bit-sequence metadata patch sets.

use bittensor_crypto::hash::{self, sha2};
use bittensor_metadata::cursor::{CursorError, Node, Shape, ValueCursor};
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::encoder::EncodeError;
use bittensor_metadata::encoder::cursor::EncoderCursor;
use bittensor_metadata::proof::generate::TransactionParts;
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::registry::bits::BitOrder;
use bittensor_metadata::registry::{TypeDef, TypeId};
use bittensor_metadata::value::{BitSequenceInput, Resolver};
use vectors::table::Row;
use vectors::{bit_sequence, metadata_proof};

use crate::proof_support::{self, Generated};

/// Bits per byte.
const BYTE_BITS: usize = 8;

/// Byte an untouched output keeps.
const UNTOUCHED: u8 = 0xA5;

/// Encodings of a bit sequence that every format rejects: lengths without their stores.
const INVALID_ENCODINGS: [&[u8]; 5] =
    [&[1, 0], &[2, 0, 0, 0], &[3, 0, 0, 0, 0], &[2, 0, 0, 0x80], &[3, 0xFF, 0xFF, 0xFF, 0xFF]];

/// One bit-sequence vector: its bits and their encoding in one store and order.
struct Vector {
    /// The number of bits.
    bit_len: u32,
    /// The bits, `0` and `1` characters in sequence order.
    bits: &'static str,
    /// The SCALE encoding.
    encoded: Vec<u8>,
    /// The stores the encoding ends with.
    storage: Vec<u8>,
    /// The store and order.
    format: Format,
}

/// Bits per store and the order of the bits within it.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Format {
    /// Bits per store.
    store: usize,
    /// The order of the bits.
    order: BitOrder,
}

/// One bit-sequence metadata patch set.
struct Fixture {
    /// The patched metadata.
    source: Vec<u8>,
    /// Its identifier.
    id: &'static str,
    /// The bit-sequence type.
    type_id: TypeId,
    /// The call type that holds the bit sequence.
    call_type_id: TypeId,
    /// The call's pallet and call index.
    prefix: Vec<u8>,
    /// The extension whose explicit and implicit values hold the bit sequence.
    extension_index: usize,
    /// The store and order.
    format: Format,
}

/// What the vectors exercise across every fixture.
struct Counts {
    /// Vectors checked.
    cases: usize,
    /// Truncated encodings rejected.
    truncations: usize,
    /// Encodings with a set padding bit rejected.
    padding_failures: usize,
}

/// Returns the unsigned cell `name` of `row`.
fn unsigned(row: &Row, name: &str) -> usize {
    usize::try_from(row.get(name).unwrap().parse_unsigned().unwrap()).unwrap()
}

/// Returns the type id in the cell `name` of `row`.
fn type_id(row: &Row, name: &str) -> TypeId {
    TypeId::new(u32::try_from(unsigned(row, name)).unwrap())
}

/// Returns the store and order of `row`.
fn format(row: &Row) -> Format {
    let order = if unsigned(row, "order") == 0 { BitOrder::Lsb0 } else { BitOrder::Msb0 };
    Format { store: unsigned(row, "store"), order }
}

/// Returns the SHA-256 of `bytes`.
fn sha256(bytes: &[u8]) -> [u8; sha2::SHA256_DIGEST_BYTES] {
    let mut output = [0_u8; sha2::SHA256_DIGEST_BYTES];
    hash::sha2_256(bytes, &mut output);
    output
}

/// Applies the patches of set `index` to `base`, each replacing the bytes it expects.
fn patched(base: &[u8], index: usize) -> Vec<u8> {
    let mut output = Vec::new();
    let mut cursor = 0_usize;
    for patch in
        bit_sequence::METADATA_PATCHES.rows().filter(|patch| unsigned(patch, "row") == index)
    {
        let expected = proof_support::field(&patch, "expected");
        let offset = unsigned(&patch, "offset");
        let end = proof_support::sum(offset, expected.len());
        assert!(offset >= cursor);
        assert_eq!(&base[offset..end], expected.as_slice());
        output.extend_from_slice(&base[cursor..offset]);
        output.extend(proof_support::field(&patch, "replacement"));
        cursor = end;
    }
    output.extend_from_slice(&base[cursor..]);
    output
}

/// Returns the bit-sequence metadata patch set of `row`, the `index`th.
fn fixture(index: usize, row: &Row) -> Fixture {
    let base = if unsigned(row, "version") == 15 {
        vectors::metadata::SUBTENSOR_SPEC452_V15
    } else {
        vectors::metadata::SUBTENSOR_SPEC452_V16
    };
    assert_eq!(Vec::from(sha256(base)), proof_support::field(row, "base_sha256"));
    Fixture {
        source: patched(base, index),
        id: row.get("id").unwrap().as_str(),
        type_id: type_id(row, "type_id"),
        call_type_id: type_id(row, "call_type_id"),
        prefix: proof_support::field(row, "call_prefix"),
        extension_index: unsigned(row, "extension_index"),
        format: format(row),
    }
}

/// Returns every bit-sequence metadata patch set.
fn fixtures() -> Vec<Fixture> {
    let mut output = Vec::new();
    for (index, row) in bit_sequence::METADATA.rows().enumerate() {
        output.push(fixture(index, &row));
    }
    output
}

/// Returns the bit-sequence vector of `row`.
fn vector(row: &Row) -> Vector {
    Vector {
        bit_len: u32::try_from(unsigned(row, "bit_len")).unwrap(),
        bits: row.get("bits").unwrap().as_str(),
        encoded: proof_support::field(row, "encoded"),
        storage: proof_support::field(row, "storage"),
        format: format(row),
    }
}

/// Returns every bit-sequence vector.
fn vectors() -> Vec<Vector> {
    bit_sequence::VECTORS.rows().map(|row| vector(&row)).collect()
}

/// Checks that `node` is the bit sequence of `vector`, encoded as `encoded`.
fn check_node(vector: &Vector, node: &Node<'_>, encoded: &[u8]) {
    let Shape::BitSequence(bits) = node.value else {
        panic!("the node is not a bit sequence: {:?}", node.value);
    };
    assert_eq!(node.child_count, 0);
    let width = vector.format.store;
    assert_eq!(usize::try_from(bits.format.store.bit_len()).unwrap(), width);
    assert_eq!(bits.format.order, vector.format.order);
    assert_eq!(bits.bit_len, vector.bit_len);
    assert_eq!(node.encoded, encoded);
    assert_eq!(bits.bytes, vector.storage.as_slice());
    if !bits.bytes.is_empty() {
        let stores_at = proof_support::difference(encoded.len(), vector.storage.len());
        assert_eq!(bits.bytes.as_ptr(), encoded[stores_at..].as_ptr());
    }
    assert_eq!(usize::try_from(vector.bit_len).unwrap(), vector.bits.len());
    for (index, expected) in vector.bits.bytes().enumerate() {
        let position = index.checked_rem(width).unwrap();
        let numeric = match vector.format.order {
            BitOrder::Lsb0 => position,
            BitOrder::Msb0 => {
                proof_support::difference(proof_support::difference(width, 1), position)
            }
        };
        let store_at = index.checked_div(width).unwrap().checked_mul(width / BYTE_BITS).unwrap();
        let byte = bits.bytes[proof_support::sum(store_at, numeric / BYTE_BITS)];
        let shift = u32::try_from(numeric % BYTE_BITS).unwrap();
        let bit = byte.checked_shr(shift).unwrap() & 1;
        assert_eq!(expected, if bit == 1 { b'1' } else { b'0' });
    }
}

/// Checks that `cursor` delivers the bit sequence of `vector` exactly once, node by node and in
/// batches of four.
fn check_cursor<'bytes, R: Resolver<'bytes> + ?Sized>(
    cursor: ValueCursor<'bytes, R>,
    vector: &Vector,
    encoded: &[u8],
) {
    let mut single = cursor;
    let mut found_single = 0_usize;
    while let Some(node) = single.next_node().unwrap() {
        if matches!(node.value, Shape::BitSequence(_)) {
            check_node(vector, &node, encoded);
            found_single = proof_support::sum(found_single, 1);
        }
    }
    assert_eq!(found_single, 1);
    let mut batched = cursor;
    let mut found_batched = 0_usize;
    loop {
        let mut nodes = [None; 4];
        let batch = batched.next_nodes(|node, slot| *slot = Some(node), &mut nodes).unwrap();
        for node in nodes.iter().take(batch.written).flatten() {
            if matches!(node.value, Shape::BitSequence(_)) {
                check_node(vector, node, encoded);
                found_batched = proof_support::sum(found_batched, 1);
            }
        }
        if batch.done {
            break;
        }
    }
    assert_eq!(found_batched, 1);
}

/// Checks that a cursor over `encoded` of `ty` fails with [`CursorError::Malformed`] and stays
/// where it was, node by node and in a batch.
fn expect_malformed(metadata: &Metadata<'_>, ty: TypeId, encoded: &[u8]) {
    let mut cursor = ValueCursor::new(metadata, ty, encoded);
    assert_eq!(cursor.next_node(), Err(CursorError::Malformed));
    assert_eq!(cursor.position(), 0);
    let mut nodes = [None; 1];
    let batch = cursor.next_nodes(|node, slot| *slot = Some(node), &mut nodes);
    assert_eq!(batch, Err(CursorError::Malformed));
    assert_eq!(cursor.position(), 0);
}

/// Checks that encoding the bits of `vector` as `fixture`'s type gives its encoding, and that a
/// finished encoder and one expecting the store type refuse them without writing.
fn check_encoder(metadata: &Metadata<'_>, fixture: &Fixture, vector: &Vector) {
    let input = BitSequenceInput { bit_len: vector.bit_len, bytes: &vector.storage };
    let mut output = [UNTOUCHED; 32];
    let mut encoder = EncoderCursor::init_type(metadata, fixture.type_id, output.len());
    assert_eq!(encoder.push_bit_sequence(&input, &mut output), Ok(vector.encoded.len()));
    assert_eq!(encoder.finalize(&mut output), Ok(vector.encoded.len()));
    assert_eq!(&output[..vector.encoded.len()], vector.encoded.as_slice());
    let TypeDef::BitSequence(definition) = metadata.resolve_definition(fixture.type_id).unwrap()
    else {
        panic!("{} declares no bit sequence", fixture.id);
    };
    let wrong_kind = EncoderCursor::init_type(metadata, definition.store_type, output.len());
    for invalid in [wrong_kind, encoder] {
        let mut refused = invalid;
        let before = output;
        assert_eq!(refused.push_bit_sequence(&input, &mut output), Err(EncodeError::InvalidValue));
        assert_eq!(refused, invalid);
        assert_eq!(output, before);
    }
}

/// Checks `vector` through the full metadata of `fixture` and through the value proof
/// `envelope` of its call, and counts what it rejected.
fn check_vector(
    metadata: &Metadata<'_>,
    fixture: &Fixture,
    envelope: &Generated,
    vector: &Vector,
    counts: &mut Counts,
) {
    check_cursor(
        ValueCursor::new(metadata, fixture.type_id, &vector.encoded),
        vector,
        &vector.encoded,
    );
    check_encoder(metadata, fixture, vector);
    let call = [fixture.prefix.as_slice(), &vector.encoded].concat();
    let mut proof_work = proof_support::value_workspace(&envelope.proof);
    let value = ProofValueCursor::open(&envelope.proof, &call, &mut proof_work).unwrap();
    assert_eq!(*value.view().digest(), envelope.digest);
    check_cursor(value.value_cursor(), vector, &call[fixture.prefix.len()..]);
    for length in 0..vector.encoded.len() {
        expect_malformed(metadata, fixture.type_id, &vector.encoded[..length]);
        counts.truncations = proof_support::sum(counts.truncations, 1);
    }
    let width = vector.format.store;
    let used = usize::try_from(vector.bit_len).unwrap().checked_rem(width).unwrap();
    if used != 0 {
        let mut invalid = vector.encoded.clone();
        let first_final_byte = proof_support::difference(invalid.len(), width / BYTE_BITS);
        let numeric = if vector.format.order == BitOrder::Lsb0 { used } else { 0 };
        let shift = u32::try_from(numeric % BYTE_BITS).unwrap();
        invalid[proof_support::sum(first_final_byte, numeric / BYTE_BITS)] |=
            1_u8.checked_shl(shift).unwrap();
        expect_malformed(metadata, fixture.type_id, &invalid);
        counts.padding_failures = proof_support::sum(counts.padding_failures, 1);
    }
    counts.cases = proof_support::sum(counts.cases, 1);
}

#[test]
fn shared_upstream_bit_vectors_agree_through_full_metadata_and_authenticated_proof_values() {
    let all = vectors();
    assert_eq!(all.len(), 144);
    let fixtures = fixtures();
    assert_eq!(fixtures.len(), 16);
    assert_eq!(metadata_proof::EXPECTATION_METADATA.rows().count(), fixtures.len());
    let mut counts = Counts { cases: 0, truncations: 0, padding_failures: 0 };
    // reason: both tables list the 16 bit-sequence metadata sets, and the ids are compared.
    for (fixture, expectation) in fixtures.iter().zip(metadata_proof::EXPECTATION_METADATA.rows()) {
        assert_eq!(fixture.id, expectation.get("id").unwrap().as_str());
        let expected_digest = proof_support::field(&expectation, "digest");
        let mut work = proof_support::workspace(&fixture.source);
        let metadata = proof_support::open(&fixture.source, &mut work);
        assert_eq!(Vec::from(proof_support::metadata_hash(&metadata)), expected_digest);
        assert_eq!(fixture.prefix.len(), 2);
        let empty_call = [fixture.prefix.as_slice(), &[0]].concat();
        let envelope = proof_support::value_proof(&metadata, fixture.call_type_id, &empty_call);
        assert_eq!(Vec::from(envelope.digest), expected_digest);
        let before = counts.cases;
        for vector in all.iter().filter(|vector| vector.format == fixture.format) {
            check_vector(&metadata, fixture, &envelope, vector, &mut counts);
        }
        assert_eq!(proof_support::difference(counts.cases, before), 18);
        for invalid in INVALID_ENCODINGS {
            expect_malformed(&metadata, fixture.type_id, invalid);
        }
    }
    assert_eq!(counts.cases, 288);
    assert_eq!(counts.truncations, 2500);
    assert_eq!(counts.padding_failures, 200);
}

/// Returns whether the transaction proofs select `vector` for `fixture`: its format, with no
/// bits or nine.
fn selected(fixture: &Fixture, vector: &Vector) -> bool {
    let short = vector.bit_len == 0 || vector.bit_len == 9;
    vector.format == fixture.format && short
}

/// Generates and opens the pinned transaction with the bits of `vector` appended to its call,
/// explicit and implicit extension values, and checks each value cursor.
fn check_transaction(
    metadata: &Metadata<'_>,
    fixture: &Fixture,
    vector: &Vector,
    digest: &[u8; 32],
) {
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let base_extension = proof_support::field(&row, "extension");
    let mut bound = proof_support::with_digest(&proof_support::field(&row, "implicit"), digest);
    *bound.first_chunk_mut::<4>().unwrap() = metadata.spec_version().to_le_bytes();
    *bound[4..].first_chunk_mut::<4>().unwrap() = metadata.transaction_version().to_le_bytes();
    let call = [fixture.prefix.as_slice(), &vector.encoded].concat();
    let extension = [base_extension.as_slice(), &vector.encoded].concat();
    let implicit = [bound.as_slice(), &vector.encoded].concat();
    let parts = TransactionParts { call: &call, extension: &extension, implicit: &implicit };
    let generated = proof_support::transaction_proof(metadata, &parts);
    assert_eq!(&generated.digest, digest);
    let mut proof_work = vec![0_u8; Transaction::workspace_len(&generated.proof).unwrap()];
    let transaction =
        Transaction::open(&generated.proof, &call, &extension, &implicit, &mut proof_work).unwrap();
    check_cursor(transaction.call_value_cursor(), vector, &call[fixture.prefix.len()..]);
    let explicit = transaction.extension_value_cursor(fixture.extension_index).unwrap();
    check_cursor(explicit, vector, &extension[base_extension.len()..]);
    let implicit_cursor = transaction.implicit_value_cursor(fixture.extension_index).unwrap();
    check_cursor(implicit_cursor, vector, &implicit[bound.len()..]);
}

#[test]
fn selected_transaction_proofs_include_bit_sequences_in_calls_extensions_and_implicit_data() {
    let all = vectors();
    let mut cases = 0_usize;
    for fixture in fixtures() {
        let mut work = proof_support::workspace(&fixture.source);
        let metadata = proof_support::open(&fixture.source, &mut work);
        let digest = proof_support::metadata_hash(&metadata);
        for vector in all.iter().filter(|vector| selected(&fixture, vector)) {
            check_transaction(&metadata, &fixture, vector, &digest);
            cases = proof_support::sum(cases, 1);
        }
    }
    assert_eq!(cases, 32);
}
