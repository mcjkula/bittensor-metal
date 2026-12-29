//! RFC-0078 proofs generated and verified against pinned and foreign producer vectors.

use bittensor_crypto::hash::{self, sha2};
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::extrinsic::ExtensionOrder;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::generate::{Generator, TransactionParts};
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::value::{self, ProofValueCursor};
use bittensor_metadata::proof::verify::{self, VerifiedView};
use bittensor_metadata::proof::wire::{self, DigestFields};
use bittensor_metadata::proof::{GenerateError, ProofError, merkle};
use bittensor_metadata::registry::reference::TypeRef;
use bittensor_metadata::registry::{TypeDef, TypeId};
use bittensor_metadata::value::walk;
use bittensor_scale::compact;
use vectors::table::{Cell, Row};
use vectors::{metadata_proof, polkadot};

/// Byte every untouched output and scratch byte keeps.
const UNTOUCHED: u8 = 0xA5;

/// Decimals of TAO.
const TAO_DECIMALS: u8 = 9;

/// Decimals of DOT.
const DOT_DECIMALS: u8 = 10;

/// Tag of a reference to a type of the proof.
const PER_ID: u8 = 22;

/// Type id of the enum of [`enumeration_proof`].
const ENUM_TYPE: u32 = 7;

/// A generated proof.
struct Generated {
    /// The proof bytes.
    proof: Vec<u8>,
    /// The metadata digest.
    digest: [u8; 32],
}

/// A transaction's call and extension values, owned.
struct Parts {
    /// The call.
    call: Vec<u8>,
    /// The explicit extension values.
    extension: Vec<u8>,
    /// The implicit extension values.
    implicit: Vec<u8>,
}

impl Parts {
    /// Returns the parts borrowed.
    fn borrowed(&self) -> TransactionParts<'_> {
        TransactionParts { call: &self.call, extension: &self.extension, implicit: &self.implicit }
    }
}

/// Which way [`enumeration_proof`] breaks RFC-0078 order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Enumeration {
    /// Not at all.
    Valid,
    /// The last variant repeats the first name.
    DuplicateName,
    /// The second variant repeats the first index.
    DuplicateIndex,
    /// The last leaf is a sequence, not a variant.
    Mixed,
    /// The last index is 256.
    InvalidIndex,
    /// The variants are in descending index order.
    Reversed,
}

/// Returns the bytes of a hex cell.
fn bytes(cell: Cell) -> Vec<u8> {
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// Returns the bytes of lowercase hex `text`.
fn hex(text: &str) -> Vec<u8> {
    let (pairs, _) = text.as_bytes().as_chunks::<2>();
    pairs
        .iter()
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// Returns the 32 bytes of lowercase hex `text`.
fn hex_array(text: &str) -> [u8; 32] {
    <[u8; 32]>::try_from(hex(text)).unwrap()
}

/// Returns the hex cell `field` of `row`.
fn field(row: &Row, field: &str) -> Vec<u8> {
    bytes(row.get(field).unwrap())
}

/// Returns the unsigned cell `field` of `row`.
fn unsigned(row: &Row, field: &str) -> u128 {
    row.get(field).unwrap().parse_unsigned().unwrap()
}

/// Returns the 32-byte cell `field` of `row`.
fn node(row: &Row, field: &str) -> [u8; 32] {
    row.get(field).unwrap().parse_bytes().unwrap()
}

/// Returns the call, extension and implicit cells of `row`.
fn parts_of(row: &Row) -> Parts {
    Parts {
        call: field(row, "call"),
        extension: field(row, "extension"),
        implicit: field(row, "implicit"),
    }
}

/// Returns the bytes of `inner` from the start of `outer`.
fn offset_in(outer: &[u8], inner: *const u8) -> usize {
    inner.addr().checked_sub(outer.as_ptr().addr()).unwrap()
}

/// Returns `info` with this spec name and token symbol.
fn facts_with<'bytes>(
    info: &DigestFields<'bytes>,
    spec_name: &'bytes [u8],
    token_symbol: &'bytes [u8],
) -> DigestFields<'bytes> {
    DigestFields {
        spec_version: info.spec_version,
        spec_name,
        base58_prefix: info.base58_prefix,
        decimals: info.decimals,
        token_symbol,
    }
}

/// Returns the workspace `bytes` opens in.
fn workspace(bytes: &[u8]) -> Vec<u8> {
    vec![0_u8; census::workspace_len(bytes).unwrap()]
}

/// Opens `bytes` in `work`.
fn open<'metadata>(bytes: &'metadata [u8], work: &'metadata mut [u8]) -> Metadata<'metadata> {
    let mut required = 0_usize;
    Metadata::open(bytes, work, &mut required).unwrap().unwrap()
}

/// Returns the SHA-256 of `bytes`.
fn sha256(bytes: &[u8]) -> [u8; sha2::SHA256_DIGEST_BYTES] {
    let mut output = [0_u8; sha2::SHA256_DIGEST_BYTES];
    hash::sha2_256(bytes, &mut output);
    output
}

/// Writes the proof `generator` measured.
fn write(generator: &Generator<'_, '_>) -> Generated {
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let mut proof = vec![0_u8; generator.output_len().unwrap()];
    let written = generator.write(&mut scratch, &mut proof).unwrap();
    assert_eq!(written.len, proof.len());
    Generated { proof, digest: written.digest }
}

/// Generates the proof of a transaction's parts.
fn generate(
    metadata: &Metadata<'_>,
    parts: &TransactionParts<'_>,
    info: &DigestFields<'_>,
) -> Generated {
    write(&Generator::transaction(metadata, parts, None, info).unwrap())
}

/// Verifies `proof` with the exact scratch it measures.
fn verified<'bytes>(proof: &'bytes [u8], scratch: &'bytes mut Vec<u8>) -> VerifiedView<'bytes> {
    scratch.resize(verify::measure(proof).unwrap().scratch_size, 0);
    verify::proof_bytes(proof, scratch).unwrap()
}

/// Verifies `proof` and returns its digest or its failure.
fn digest_of(proof: &[u8]) -> Result<[u8; 32], ProofError> {
    let mut scratch = vec![0_u8; verify::measure(proof)?.scratch_size];
    Ok(*verify::proof_bytes(proof, &mut scratch)?.digest())
}

/// Returns the last segment of the path of `id`.
fn last_segment<'bytes>(view: &VerifiedView<'bytes>, id: TypeId) -> &'bytes [u8] {
    let resolved = view.resolve(id).unwrap();
    assert_eq!(resolved.type_id, id);
    resolved.path.iter().map(Result::unwrap).last().unwrap()
}

/// Opens the transaction of `proof` and walks every value it covers.
fn walk_transaction(proof: &[u8], parts: &TransactionParts<'_>) -> [u8; 32] {
    let mut work = vec![0_u8; Transaction::workspace_len(proof).unwrap()];
    let transaction =
        Transaction::open(proof, parts.call, parts.extension, parts.implicit, &mut work).unwrap();
    let mut consumed = 0_usize;
    let mut cursor = transaction.call_value_cursor();
    while let Some(node) = cursor.next_node().unwrap() {
        consumed = consumed.checked_add(node.encoded.len()).unwrap();
        for segment in &transaction.path(node.type_id).unwrap() {
            let _: &str = str::from_utf8(segment.unwrap()).unwrap();
        }
    }
    assert_eq!(consumed, parts.call.len());
    for index in 0..transaction.extension_count() {
        let mut explicit = transaction.extension_value_cursor(index).unwrap();
        while explicit.next_node().unwrap().is_some() {}
        let mut implicit = transaction.implicit_value_cursor(index).unwrap();
        while implicit.next_node().unwrap().is_some() {}
    }
    *transaction.parts().view().digest()
}

/// Encodes a SCALE byte string.
fn text(value: &[u8], output: &mut Vec<u8>) {
    output.extend_from_slice(&compact_bytes(value.len()));
    output.extend_from_slice(value);
}

/// Returns the compact encoding of `value`.
fn compact_bytes(value: usize) -> Vec<u8> {
    let value = u128::try_from(value).unwrap();
    let mut output = vec![0_u8; compact::byte_len(value)];
    assert_eq!(compact::encode_into(value, &mut output), Ok(output.len()));
    output
}

/// Returns a proof of one enum of 256 variants, broken as `case` says.
fn enumeration_proof(case: Enumeration) -> Vec<u8> {
    let mut encoded = compact_bytes(256);
    for ordinal in 0..=255_u32 {
        let index = if case == Enumeration::Reversed {
            255_u32.checked_sub(ordinal).unwrap()
        } else {
            ordinal
        };
        encoded.extend_from_slice(&compact_bytes(1));
        text(b"Enum", &mut encoded);
        if case == Enumeration::Mixed && index == 255 {
            encoded.extend_from_slice(&[4, 0]);
        } else {
            encoded.push(1);
            let name = if case == Enumeration::DuplicateName && index == 255 {
                String::from("v000")
            } else {
                format!("v{index:03}")
            };
            text(name.as_bytes(), &mut encoded);
            encoded.push(0);
            let wire_index = match (case, index) {
                (Enumeration::DuplicateIndex, 1) => 0,
                (Enumeration::InvalidIndex, 255) => 256,
                _ => index,
            };
            encoded.extend_from_slice(&compact_bytes(usize::try_from(wire_index).unwrap()));
        }
        encoded.push(28);
    }
    encoded.extend_from_slice(&compact_bytes(256));
    for index in 255..511_u32 {
        encoded.extend_from_slice(&index.to_le_bytes());
    }
    encoded.push(0);
    encoded.extend_from_slice(&[4, 21, PER_ID, 28, 21, 0]);
    encoded.extend_from_slice(&0_u32.to_le_bytes());
    text(b"test", &mut encoded);
    encoded.extend_from_slice(&42_u16.to_le_bytes());
    encoded.push(9);
    text(b"T", &mut encoded);
    encoded
}

#[test]
fn the_pinned_transaction_proof_matches_its_size_hash_and_digest() {
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = open(subtensor_metadata::METADATA, &mut work);
    let owned = parts_of(&row);
    let parts = owned.borrowed();
    let decimals = u8::try_from(unsigned(&row, "decimals")).unwrap();
    let symbol = row.get("token_symbol").unwrap().as_str().as_bytes();
    let generated = generate(&metadata, &parts, &merkle::digest_info(&metadata, decimals, symbol));
    assert_eq!(generated.proof.len(), usize::try_from(unsigned(&row, "proof_bytes")).unwrap());
    assert_eq!(sha256(&generated.proof), row.get("proof_sha256").unwrap().parse_bytes().unwrap());
    assert_eq!(generated.digest, node(&row, "digest"));
    assert_eq!(walk_transaction(&generated.proof, &parts), generated.digest);
}

#[test]
fn proof_generation_rejects_invalid_facts_and_inputs() {
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = open(subtensor_metadata::METADATA, &mut work);
    let owned = parts_of(&row);
    let parts = owned.borrowed();
    let info = merkle::digest_info(&metadata, TAO_DECIMALS, b"TAO");
    let call = &owned.call;
    let spec_name = facts_with(&info, &[0xFF], info.token_symbol);
    let token = facts_with(&info, info.spec_name, &[0xFF]);
    let bad_name = Generator::transaction(&metadata, &parts, None, &spec_name).unwrap_err();
    assert_eq!(bad_name, GenerateError::InvalidSpecName);
    let bad_symbol = Generator::transaction(&metadata, &parts, None, &token).unwrap_err();
    assert_eq!(bad_symbol, GenerateError::InvalidTokenSymbol);
    let mut trailing_call = call.clone();
    trailing_call.push(0);
    let mut trailing_implicit = owned.implicit.clone();
    trailing_implicit.push(0);
    let long_call = TransactionParts {
        call: &trailing_call,
        extension: parts.extension,
        implicit: parts.implicit,
    };
    let call_refused = Generator::transaction(&metadata, &long_call, None, &info).unwrap_err();
    assert_eq!(call_refused, GenerateError::Malformed);
    let long_implicit = TransactionParts {
        call: parts.call,
        extension: parts.extension,
        implicit: &trailing_implicit,
    };
    let implicit_refused =
        Generator::transaction(&metadata, &long_implicit, None, &info).unwrap_err();
    assert_eq!(implicit_refused, GenerateError::Malformed);
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    let unknown = Generator::value(&metadata, TypeId::new(u32::MAX), call, &info).unwrap_err();
    assert_eq!(unknown, GenerateError::UnknownType);
    let value_refused = Generator::value(&metadata, call_ty, &trailing_call, &info).unwrap_err();
    assert_eq!(value_refused, GenerateError::Malformed);
}

#[test]
fn proof_generation_checks_scratch_before_output_and_writes_nothing_short() {
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = open(subtensor_metadata::METADATA, &mut work);
    let owned = parts_of(&row);
    let parts = owned.borrowed();
    let info = merkle::digest_info(&metadata, TAO_DECIMALS, b"TAO");
    let call = &owned.call;
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    for generator in [
        Generator::transaction(&metadata, &parts, None, &info).unwrap(),
        Generator::value(&metadata, call_ty, call, &info).unwrap(),
    ] {
        let scratch_len = generator.scratch_len();
        let output_len = generator.output_len().unwrap();
        let mut scratch = vec![UNTOUCHED; scratch_len];
        let mut output = vec![UNTOUCHED; output_len];
        let short_scratch = generator.write(&mut scratch[1..], &mut output).unwrap_err();
        assert_eq!(short_scratch, GenerateError::ScratchTooSmall);
        assert!(scratch.iter().chain(&output).all(|&byte| byte == UNTOUCHED));
        let short_output = generator.write(&mut scratch, &mut output[1..]).unwrap_err();
        assert_eq!(short_output, GenerateError::OutputTooSmall);
        assert!(scratch.iter().chain(&output).all(|&byte| byte == UNTOUCHED));
        let written = generator.write(&mut scratch, &mut output).unwrap();
        assert_eq!(written.len, output_len);
    }
}

#[test]
fn a_value_proof_envelope_names_its_root_and_verifies() {
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = open(subtensor_metadata::METADATA, &mut work);
    let call = field(&row, "call");
    let info = merkle::digest_info(&metadata, TAO_DECIMALS, b"TAO");
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    let generated = write(&Generator::value(&metadata, call_ty, &call, &info).unwrap());
    assert_eq!(generated.proof.first(), Some(&1));
    assert_eq!(generated.proof.get(1), Some(&PER_ID));
    let envelope = value::decode_envelope(&generated.proof).unwrap();
    let mut scratch = vec![0_u8; verify::measure(envelope.proof).unwrap().scratch_size];
    let view = verify::proof_bytes(envelope.proof, &mut scratch).unwrap();
    assert_eq!(*view.digest(), generated.digest);
    let root = view.type_id(TypeRef::PerId(envelope.root_per_id)).unwrap();
    assert_eq!(last_segment(&view, root), b"RuntimeCall");
    let mut value_scratch = vec![0_u8; ProofValueCursor::scratch_len(&generated.proof).unwrap()];
    let authenticated =
        ProofValueCursor::open(&generated.proof, &call, &mut value_scratch).unwrap();
    assert_eq!(authenticated.root_type_id(), root);
}

#[test]
fn the_external_proof_reconstructs_its_digest_and_resolves_the_call() {
    let row = metadata_proof::EXTERNAL.rows().next().unwrap();
    let (proof, call) = (field(&row, "proof"), field(&row, "call"));
    let mut scratch = Vec::new();
    let view = verified(&proof, &mut scratch);
    assert_eq!(*view.digest(), node(&row, "digest"));
    walk::validate(&view, view.call_ty(), &call).unwrap();
    assert_eq!(last_segment(&view, view.call_ty()), b"RuntimeCall");
    let range = proof.as_ptr_range();
    assert!(range.contains(&view.info().spec_name.as_ptr()));
}

#[test]
fn the_external_proof_scratch_bound_is_exact() {
    let row = metadata_proof::EXTERNAL.rows().next().unwrap();
    let proof = field(&row, "proof");
    let measured = verify::measure(&proof).unwrap();
    let leaves = usize::try_from(measured.proof.leaves.len()).unwrap();
    assert_eq!(measured.scratch_size, verify::scratch_size_for(leaves).unwrap());
    let mut short = vec![UNTOUCHED; measured.scratch_size - 1];
    let refused = verify::proof_bytes(&proof, &mut short).unwrap_err();
    assert_eq!(refused, ProofError::ScratchTooSmall);
    assert!(short.iter().all(|&byte| byte == UNTOUCHED));
    let mut allocation = vec![0_u8; measured.scratch_size + 8];
    for start in 0..8 {
        let scratch = &mut allocation[start..start + measured.scratch_size];
        let view = verify::proof_bytes(&proof, scratch).unwrap();
        assert_eq!(*view.digest(), node(&row, "digest"));
        assert_eq!(last_segment(&view, view.call_ty()), b"RuntimeCall");
    }
}

#[test]
fn the_external_proof_rejects_trailing_bytes_and_impossible_indexes_and_changes_its_digest() {
    let row = metadata_proof::EXTERNAL.rows().next().unwrap();
    let proof = field(&row, "proof");
    let mut trailing = proof.clone();
    trailing.push(0);
    assert_eq!(digest_of(&trailing), Err(ProofError::ProofMalformed));
    let parsed = wire::decode(&proof).unwrap();
    let segment = parsed
        .leaves
        .iter()
        .map(Result::unwrap)
        .filter_map(|entry| entry.path.iter().next().map(Result::unwrap))
        .next()
        .unwrap();
    let segment_offset = offset_in(&proof, segment.as_ptr());
    let index_offset = offset_in(&proof, parsed.leaf_indices.as_ptr().cast());
    let mut tampered = proof.clone();
    tampered[segment_offset] ^= 1;
    assert_ne!(digest_of(&tampered).unwrap(), node(&row, "digest"));
    let mut impossible = proof.clone();
    impossible[index_offset..index_offset + 4].fill(0xFF);
    assert_eq!(digest_of(&impossible), Err(ProofError::ProofGeometryMismatch));
}

#[test]
fn the_external_proof_rejects_every_truncation() {
    let proof = field(&metadata_proof::EXTERNAL.rows().next().unwrap(), "proof");
    assert_eq!(verify::measure(&proof).map(|measured| !measured.proof.leaves.is_empty()), Ok(true));
    for length in 0..proof.len() {
        assert_eq!(verify::measure(&proof[..length]).unwrap_err(), ProofError::ProofMalformed);
    }
}

#[test]
fn malformed_proofs_are_rejected() {
    let cell =
        metadata_proof::MALFORMED_PROOFS.rows().next().unwrap().get("malformed_proofs").unwrap();
    let mut count = 0_usize;
    for item in cell.items() {
        let proof = bytes(item);
        assert!(digest_of(&proof).is_err(), "{}", item.as_str());
        count += 1;
    }
    assert!(count > 0);
}

#[test]
fn proof_geometry_agrees_with_pinned_independent_tree_roots() {
    let rows: [(&str, &str); 5] = [
        (
            "0400020300040000000000041516001500000000000000000000",
            "e0d642334954f561b596b4e0eab0c7044b1ec16a2da5f7070703edc5428a66af",
        ),
        (
            "080002030800020300080400000002000000043247072a0888dc4942493e633565dc2214214c6b432b47421b1e68c78de66501041516001500000000000000000000",
            "02533132552ca9aab7584ba85304345c9b7da2b6ec486723235fcf635d5e660c",
        ),
        (
            "0c0002030c00020310000203000c07000000080000000400000004ed752a90f4870a7ca14db751d13bee3b7f59d48d4ebf2777ad90b4af63d40c9c041516001500000000000000000000",
            "57818fcc442658bb60b03bf05fc0e8273372609a1272a403908980b00f172bca",
        ),
        (
            "100002031000020314000203000002030410090000000a00000005000000060000000493dbd010e30353a7f9f773b426336c82aab201383d632367e4471a01a4bd7fe4041516001500000000000000000000",
            "0e43de56e280003efee1cce3baa03108f0818bdfbd33f8583861753fd1c2a686",
        ),
        (
            "100002031c000203200002030000020308100f00000010000000080000000a000000083247072a0888dc4942493e633565dc2214214c6b432b47421b1e68c78de66501e760098a44e4ca76fe2ae6971ee6ef5e0ae3941999aeb0b7375692e0f3e5beb3041516001500000000000000000000",
            "6237beffb31a4020055159826d7828fb61380448ce14a204ee67facc540cf492",
        ),
    ];
    for (proof, digest) in rows {
        assert_eq!(digest_of(&hex(proof)), Ok(hex_array(digest)));
    }
}

#[test]
fn proof_geometry_consumes_every_index_leaf_and_sibling() {
    let invalid = [
        "0c0002030c00020310000203000c07000000070000000400000004ed752a90f4870a7ca14db751d13bee3b7f59d48d4ebf2777ad90b4af63d40c9c041516001500000000000000000000",
        "0c0002030c00020310000203000c07000000080000000400000008ed752a90f4870a7ca14db751d13bee3b7f59d48d4ebf2777ad90b4af63d40c9c0000000000000000000000000000000000000000000000000000000000000000041516001500000000000000000000",
        "100002030c000203100002030000020300100700000008000000040000000400000004ed752a90f4870a7ca14db751d13bee3b7f59d48d4ebf2777ad90b4af63d40c9c041516001500000000000000000000",
    ];
    for proof in invalid {
        assert_eq!(digest_of(&hex(proof)), Err(ProofError::ProofGeometryMismatch));
    }
    let anchor: [u8; 32] =
        hex_array("57818fcc442658bb60b03bf05fc0e8273372609a1272a403908980b00f172bca");
    let changed = [
        "0c0002030c00020310000203000c07000000080000000400000004ec742b91f5860b7da04cb650d03aef3a7e58d58c4fbe2676ac91b5ae62d50d9d041516001500000000000000000000",
        "040002030c040000000000041516001500000000000000000000",
    ];
    for proof in changed {
        assert_ne!(digest_of(&hex(proof)).unwrap(), anchor);
    }
}

#[test]
fn proof_enumeration_admits_all_256_canonical_indexes_in_index_order() {
    let proof = enumeration_proof(Enumeration::Valid);
    let mut scratch = Vec::new();
    let view = verified(&proof, &mut scratch);
    let resolved = view.resolve(TypeId::new(ENUM_TYPE)).unwrap();
    let TypeDef::Variant(variants) = resolved.type_def else {
        panic!("the enum resolves to a {:?}", resolved.type_def);
    };
    assert_eq!(variants.len(), 256);
    let indexes: Vec<u8> = variants.iter().map(|variant| variant.unwrap().index).collect();
    assert_eq!(indexes, (0..=255).collect::<Vec<u8>>());
}

#[test]
fn proof_enumeration_rejects_variants_outside_rfc_0078_order() {
    let cases = [
        (Enumeration::InvalidIndex, ProofError::ProofMalformed),
        (Enumeration::Reversed, ProofError::ProofMalformed),
        (Enumeration::DuplicateName, ProofError::DuplicateLeaf),
        (Enumeration::DuplicateIndex, ProofError::DuplicateLeaf),
        (Enumeration::Mixed, ProofError::DuplicateLeaf),
    ];
    for (case, failure) in cases {
        assert_eq!(digest_of(&enumeration_proof(case)).unwrap_err(), failure);
    }
}

#[test]
fn the_transaction_proof_of_the_foreign_producer_opens_with_its_parts() {
    let row = metadata_proof::TRANSACTION.rows().next().unwrap();
    let owned = parts_of(&row);
    let parts = owned.borrowed();
    assert_eq!(walk_transaction(&field(&row, "proof"), &parts), node(&row, "digest"));
}

#[test]
fn occurrence_closure_proofs_are_reproduced_and_verified() {
    let mut cohorts = 0_usize;
    for row in metadata_proof::OCCURRENCE_CLOSURE.rows() {
        let source = if unsigned(&row, "version") == 15 {
            vectors::metadata::SUBTENSOR_SPEC419_V15
        } else {
            vectors::metadata::SUBTENSOR_SPEC452_V16
        };
        let mut work = workspace(source);
        let metadata = open(source, &mut work);
        let owned = parts_of(&row);
        let parts = owned.borrowed();
        let info = merkle::digest_info(&metadata, TAO_DECIMALS, b"TAO");
        let generated = generate(&metadata, &parts, &info);
        assert_eq!(generated.proof, field(&row, "proof"));
        assert_eq!(generated.digest, node(&row, "digest"));
        assert_eq!(walk_transaction(&generated.proof, &parts), generated.digest);
        cohorts += 1;
    }
    assert_eq!(cohorts, 2);
}

#[test]
fn every_occurrence_census_call_has_its_recorded_proof() {
    let closure: Vec<Row> = metadata_proof::OCCURRENCE_CLOSURE.rows().collect();
    let mut checked = 0_usize;
    for version in [15_u128, 16] {
        let cohort = closure.iter().find(|row| unsigned(row, "version") == version).unwrap();
        let source = if version == 15 {
            vectors::metadata::SUBTENSOR_SPEC419_V15
        } else {
            vectors::metadata::SUBTENSOR_SPEC452_V16
        };
        let mut work = workspace(source);
        let metadata = open(source, &mut work);
        let extension = field(cohort, "extension");
        let implicit = field(cohort, "implicit");
        let info = merkle::digest_info(&metadata, TAO_DECIMALS, b"TAO");
        for row in metadata_proof::OCCURRENCE_CENSUS
            .rows()
            .filter(|row| unsigned(row, "version") == version)
        {
            let call = field(&row, "call");
            let parts =
                TransactionParts { call: &call, extension: &extension, implicit: &implicit };
            let generated = generate(&metadata, &parts, &info);
            let name = row.get("name").unwrap().as_str();
            assert_eq!(generated.digest, node(cohort, "digest"), "{name}");
            let size = usize::try_from(unsigned(&row, "proof_size")).unwrap();
            assert_eq!(generated.proof.len(), size, "{name}");
            assert_eq!(sha256(&generated.proof), node(&row, "proof_sha256"), "{name}");
            assert_eq!(walk_transaction(&generated.proof, &parts), generated.digest);
            checked += 1;
        }
    }
    assert_eq!(checked, metadata_proof::OCCURRENCE_CENSUS.rows().count());
}

#[test]
fn captured_rococo_and_asset_hub_proofs_agree_with_generated_proofs() {
    let mut checked = 0_usize;
    for row in polkadot::PROOFS.rows() {
        let source = match row.get("filename").unwrap().as_str() {
            "rococo_v15.scale" => vectors::metadata::ROCOCO_V15,
            "polkadot_asset_hub_v16.scale" => vectors::metadata::POLKADOT_ASSET_HUB_V16,
            other => panic!("no metadata {other}"),
        };
        let mut work = workspace(source);
        let metadata = open(source, &mut work);
        assert_eq!(metadata.spec_name(), row.get("spec_name").unwrap().as_str().as_bytes());
        assert_eq!(u128::from(metadata.spec_version()), unsigned(&row, "spec_version"));
        let owned = parts_of(&row);
        let parts = owned.borrowed();
        let info = merkle::digest_info(&metadata, DOT_DECIMALS, b"DOT");
        let generated = generate(&metadata, &parts, &info);
        let digest = node(&row, "digest");
        assert_eq!(generated.digest, digest);
        let captured = field(&row, "proof");
        assert_eq!(walk_transaction(&captured, &parts), digest);
        assert_eq!(walk_transaction(&generated.proof, &parts), digest);
        for length in 0..captured.len() {
            let refused = Transaction::workspace_len(&captured[..length]).unwrap_err();
            assert_eq!(refused, ProofError::ProofMalformed);
        }
        checked += 1;
    }
    assert_eq!(checked, 2);
}

#[test]
fn metadata_hash_validates_token_utf8_before_touching_scratch() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = open(subtensor_metadata::METADATA, &mut work);
    let measured = merkle::measure_tree(&metadata).unwrap();
    let mut scratch = vec![UNTOUCHED; measured.scratch];
    let symbols: [&[u8]; 5] =
        [&[0xFF], &[0xC0, 0xAF], &[0xE2, 0x82], &[0xED, 0xA0, 0x80], &[0xF4, 0x90, 0x80, 0x80]];
    for symbol in symbols {
        let with_scratch = merkle::metadata_hash(&metadata, TAO_DECIMALS, symbol, &mut scratch);
        assert_eq!(with_scratch, Err(GenerateError::InvalidTokenSymbol));
        let without_scratch = merkle::metadata_hash(&metadata, TAO_DECIMALS, symbol, &mut []);
        assert_eq!(without_scratch, Err(GenerateError::InvalidTokenSymbol));
        assert!(scratch.iter().all(|&byte| byte == UNTOUCHED));
    }
}

#[test]
fn metadata_hash_accepts_empty_and_multibyte_token_symbols() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = open(subtensor_metadata::METADATA, &mut work);
    let measured = merkle::measure_tree(&metadata).unwrap();
    let mut scratch = vec![0_u8; measured.scratch];
    let roots = merkle::write_tree(&metadata, &measured, &mut scratch).unwrap().roots;
    let symbols: [&[u8]; 3] = [b"", b"TAO", "\u{20ac}\u{1f680}".as_bytes()];
    for symbol in symbols {
        let info = merkle::digest_info(&metadata, TAO_DECIMALS, symbol);
        let expected = merkle::digest_from_info(&info, &roots).unwrap();
        assert_eq!(
            merkle::metadata_hash(&metadata, TAO_DECIMALS, symbol, &mut scratch),
            Ok(expected)
        );
        scratch.fill(UNTOUCHED);
        let refused = merkle::metadata_hash(&metadata, TAO_DECIMALS, symbol, &mut []);
        assert_eq!(refused, Err(GenerateError::ScratchTooSmall));
        assert!(scratch.iter().all(|&byte| byte == UNTOUCHED));
    }
}

#[test]
fn metadata_hash_validates_token_utf8_before_unsupported_tree_measurement() {
    let mut work = workspace(subtensor_metadata::METADATA);
    let metadata = open(subtensor_metadata::METADATA, &mut work);
    let ExtensionOrder::Indexed(versions) = metadata.extrinsic().unwrap().extension_order else {
        panic!("the pinned metadata is V16");
    };
    let offset = offset_in(subtensor_metadata::METADATA, versions.bytes.as_ptr());
    assert_eq!(subtensor_metadata::METADATA[offset], 0);
    let mut altered = Vec::from(subtensor_metadata::METADATA);
    altered[offset] = 1;
    let mut changed_work = workspace(&altered);
    let changed = open(&altered, &mut changed_work);
    let unmeasured = merkle::measure_tree(&changed).unwrap_err();
    assert_eq!(unmeasured, GenerateError::UnsupportedExtrinsicVersion);
    let mut scratch = [UNTOUCHED; 32];
    let bad_symbol = merkle::metadata_hash(&changed, TAO_DECIMALS, &[0xFF], &mut scratch);
    assert_eq!(bad_symbol, Err(GenerateError::InvalidTokenSymbol));
    let unsupported = merkle::metadata_hash(&changed, TAO_DECIMALS, b"TAO", &mut scratch);
    assert_eq!(unsupported, Err(GenerateError::UnsupportedExtrinsicVersion));
    assert_eq!(scratch, [UNTOUCHED; 32]);
}
