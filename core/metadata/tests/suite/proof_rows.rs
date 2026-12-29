//! Value and transaction proofs of synthetic zero-sized graphs and of pinned calls.

use bittensor_crypto::hash::{self, sha2};
use bittensor_metadata::cursor::{self, CursorError, ValueCursor};
use bittensor_metadata::decode::FixedSizeError;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::depth::Depth;
use bittensor_metadata::proof::generate::{Generator, TransactionParts};
use bittensor_metadata::proof::merkle::{self, LeafCursor};
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::proof::verify::VerifiedView;
use bittensor_metadata::proof::{self, GenerateError, ProofError, wire};
use bittensor_metadata::registry::reference::TypeRef;
use bittensor_metadata::registry::{TypeDef, TypeId};
use bittensor_metadata::value::{Resolver, WalkError, walk};
use vectors::metadata_proof;

use crate::builder;
use crate::proof_support::{self, Generated};

/// Byte every untouched output and scratch byte keeps.
const UNTOUCHED: u8 = 0xA5;

/// Tuple tag of a portable type definition.
const TUPLE: u8 = 4;

/// Synthetic offset of the unit among a proof's synthetic types.
const VOID_OFFSET: u32 = 21;

/// Size, SHA-256 and digest of the envelopes of the zero-sized ladders of 4, 6 and 8 levels, a
/// tuple and an array ladder each.
const LADDER_ENVELOPES: [Envelope; 6] = [
    Envelope {
        size: 772,
        sha: "8e0c12957db86e218a2e496c39628a537d2ffee3dccc2d0d673a57582d53adf9",
        digest: "aca9b64b5b83492986095932b3813f7155ca3ef10b37c1de91e78276b76180c8",
    },
    Envelope {
        size: 774,
        sha: "a79e547550c4a4758f7e9cacb4793b895e4da58821d857f2c588c91b13b2be03",
        digest: "2b9bcbbaae79b20c1bdf80bbb8b1874074719ec553d1bcbdca470bd89a5a45cb",
    },
    Envelope {
        size: 856,
        sha: "b9a52b07ba2129f38dd434f23aff16e256bbaae5f41468d770976f8649ea0057",
        digest: "3d1160a08a98e5dbdae2567e160c2e0449276570e3a786ff17472f454df324cd",
    },
    Envelope {
        size: 858,
        sha: "436c2bbdbb704992609e3a383c7b9efbcec78b837c686b136406b6d71b558965",
        digest: "7cbaf9f0d92baf36bae62a209457cea726341a5140212b1d83c28421bb017f2c",
    },
    Envelope {
        size: 908,
        sha: "95f83920f7be17ba83710a5acbb656b06a2dd951eeebb84748670d7d7ce15694",
        digest: "ea1a821f4f3ea5278d7d04ca71b0e53229448371c144e2a372dba56fa89a4a09",
    },
    Envelope {
        size: 910,
        sha: "f92b301863437bac37021e40f19e134af324c3f033bb1f5e42ca456d1ed3dc9d",
        digest: "041363261a512f9ceb0ce0bc4ee974f18199a78b6f548a31cea344630402f737",
    },
];

/// The size, SHA-256 and digest of a generated envelope.
#[derive(Clone, Copy)]
struct Envelope {
    /// Bytes of the envelope.
    size: usize,
    /// SHA-256 of the envelope, in hex.
    sha: &'static str,
    /// Metadata digest, in hex.
    digest: &'static str,
}

/// How the rungs of a ladder hold the next rung.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rungs {
    /// A tuple of the next rung.
    Tuple,
    /// A tuple of the next rung twice.
    Doubling,
    /// An array of the next rung.
    Array,
}

/// Where a transaction extension's implicit type id is encoded.
struct Slot {
    /// Offset of the compact type id.
    offset: usize,
    /// The type id there.
    current: u32,
}

/// A ladder of zero-sized types, each holding the next.
#[derive(Clone, Copy)]
struct Ladder {
    /// Number of rungs above the unit.
    levels: usize,
    /// How each rung holds the next.
    rungs: Rungs,
    /// Elements per array rung.
    len: u32,
}

impl Ladder {
    /// Returns the children of each rung.
    const fn arity(self) -> u32 {
        match self.rungs {
            Rungs::Tuple => 1,
            Rungs::Doubling => 2,
            Rungs::Array => self.len,
        }
    }
}

/// Returns the SHA-256 of `bytes`.
fn sha256(bytes: &[u8]) -> [u8; sha2::SHA256_DIGEST_BYTES] {
    let mut output = [0_u8; sha2::SHA256_DIGEST_BYTES];
    hash::sha2_256(bytes, &mut output);
    output
}

/// Returns the number of leaves of the proof inside `envelope`.
fn leaf_count(envelope: &[u8]) -> u32 {
    let decoded = proof::value::decode_envelope(envelope).unwrap();
    wire::decode(decoded.proof).unwrap().leaves.len()
}

/// Returns the definitions of `ladder`: each rung holds the next, the last holds the unit.
fn ladder_definitions(ladder: Ladder) -> Vec<Vec<u8>> {
    let mut definitions: Vec<Vec<u8>> =
        (1..=ladder.levels).map(|next| rung(ladder, proof_support::added(next))).collect();
    definitions.push(vec![TUPLE, 0]);
    definitions
}

/// Returns the definition of a rung of `ladder` that holds `next`.
fn rung(ladder: Ladder, next: u32) -> Vec<u8> {
    match ladder.rungs {
        Rungs::Tuple => proof_support::definition(&[TUPLE, 4], &[next]),
        Rungs::Doubling => proof_support::definition(&[TUPLE, 8], &[next, next]),
        Rungs::Array => proof_support::array(ladder.len, next),
    }
}

/// Returns the proof type id `view` gives the registry type `ty` of `metadata`.
fn proof_type(metadata: &Metadata<'_>, view: &VerifiedView<'_>, ty: TypeId) -> TypeId {
    match metadata.extrinsic_type_dense(ty).unwrap() {
        Some(id) => view.type_id(TypeRef::PerId(id)).unwrap(),
        None => view.type_id(TypeRef::Void).unwrap(),
    }
}

/// Checks that `observed` is the proof's form of the registry node `expected`.
fn same_node(
    metadata: &Metadata<'_>,
    view: &VerifiedView<'_>,
    expected: &cursor::Node<'_>,
    observed: &cursor::Node<'_>,
) {
    assert_eq!(proof_type(metadata, view, expected.type_id), observed.type_id);
    assert_eq!(expected.depth, observed.depth);
    assert_eq!(expected.child_count, observed.child_count);
    assert_eq!(expected.encoded, observed.encoded);
}

#[test]
fn pinned_v15_metadata_produces_a_retained_transaction_proof_without_conversion() {
    let mut work = proof_support::workspace(vectors::metadata::SUBTENSOR_SPEC419_V15);
    let metadata = proof_support::open(vectors::metadata::SUBTENSOR_SPEC419_V15, &mut work);
    assert_eq!(metadata.bytes().as_ptr(), vectors::metadata::SUBTENSOR_SPEC419_V15.as_ptr());
    assert_eq!(metadata.spec_name(), b"node-subtensor");
    assert_eq!(metadata.ss58_prefix(), 42);
    let extrinsic = metadata.extrinsic().unwrap();
    assert_eq!(extrinsic.header.supported_versions, &[4]);
    let mut extensions = metadata.transaction_extension_cursor().unwrap();
    let mut count = 0_u32;
    while extensions.next(&metadata).unwrap().is_some() {
        count = count.checked_add(1).unwrap();
    }
    assert_eq!(count, 13);
    assert_eq!(extrinsic.extension_count(), Some(count));
    let storage =
        metadata.storage_entry_by_name(b"System", b"LastRuntimeUpgrade").unwrap().unwrap();
    assert_eq!(storage.prefix, b"System");
    assert_eq!(storage.entry.name, b"LastRuntimeUpgrade");
    let row = metadata_proof::TRANSACTION.rows().next().unwrap();
    let call = proof_support::field(&row, "call");
    let extension = proof_support::field(&row, "extension");
    let implicit = proof_support::field(&row, "implicit");
    let expected = proof_support::field(&row, "digest");
    let parts = TransactionParts { call: &call, extension: &extension, implicit: &implicit };
    let info = merkle::digest_info(&metadata, proof_support::TAO_DECIMALS, proof_support::TAO);
    let generator = Generator::transaction(&metadata, &parts, None, &info).unwrap();
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let mut proof = vec![0_u8; generator.output_len().unwrap()];
    let written = generator.write(&mut scratch, &mut proof).unwrap();
    assert_eq!(written.len, proof.len());
    assert_eq!(written.digest.as_slice(), expected.as_slice());
    let mut proof_work = vec![0_u8; Transaction::workspace_len(&proof).unwrap()];
    let retained =
        Transaction::open(&proof, &call, &extension, &implicit, &mut proof_work).unwrap();
    assert_eq!(retained.parts().view().digest().as_slice(), expected.as_slice());
    assert_eq!(retained.call(), call.as_slice());
}

#[test]
fn proof_metadata_cursors_resolve_composite_tuple_and_variant_children() {
    let count = proof_support::type_count();
    let unit = proof_support::added(1);
    let mut composite = vec![0_u8, 8, 0];
    composite.extend(builder::compact_of(unit));
    composite.extend([0, 0, 0]);
    composite.extend(builder::compact_of(unit));
    composite.extend([0, 0]);
    let mut variant = vec![1_u8, 4, 16];
    variant.extend(b"Only");
    variant.extend([4, 0]);
    variant.extend(builder::compact_of(unit));
    variant.extend([0, 0, 7, 0]);
    let cases: [(Vec<u8>, &[u8]); 3] = [
        (composite, &[]),
        (proof_support::definition(&[TUPLE, 8], &[unit, unit]), &[]),
        (variant, &[7]),
    ];
    for (root_definition, encoded) in cases {
        let changed = proof_support::with_named_types(&[root_definition, vec![TUPLE, 0]], Some(0));
        let mut work = proof_support::workspace(&changed);
        let metadata = proof_support::open(&changed, &mut work);
        let generated = proof_support::value_proof(&metadata, TypeId::new(count), encoded);
        let mut proof_work = proof_support::value_workspace(&generated.proof);
        let value = ProofValueCursor::open(&generated.proof, encoded, &mut proof_work).unwrap();
        assert_eq!(*value.view().digest(), generated.digest);
        let void =
            TypeId::new(value.view().synthetic_start().unwrap().checked_add(VOID_OFFSET).unwrap());
        match value.view().resolve(value.root_type_id()).unwrap().type_def {
            TypeDef::Composite(fields) => {
                let types: Vec<TypeId> = fields.iter().map(|item| item.unwrap().ty).collect();
                assert_eq!(types, [void, void]);
            }
            TypeDef::Tuple(items) => {
                let types: Vec<TypeId> = items.iter().map(Result::unwrap).collect();
                assert_eq!(types, [void, void]);
            }
            TypeDef::Variant(variants) => {
                let mut iter = variants.iter();
                let only = iter.next().unwrap().unwrap();
                assert_eq!((only.index, only.name), (7, &b"Only"[..]));
                assert!(iter.next().is_none());
            }
            other @ (TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::Sequence(_)
            | TypeDef::Array { len: _, ty: _ }
            | TypeDef::BitSequence(_)) => panic!("the root resolves to {other:?}"),
        }
    }
}

#[test]
fn proof_occurrence_authenticated_value_retains_a_shared_zero_graph() {
    let cases = [
        Ladder { levels: 8, rungs: Rungs::Doubling, len: 0 },
        Ladder { levels: 8, rungs: Rungs::Array, len: 2 },
        Ladder { levels: 63, rungs: Rungs::Tuple, len: 0 },
        Ladder { levels: 63, rungs: Rungs::Array, len: u32::MAX },
        Ladder { levels: 64, rungs: Rungs::Tuple, len: 0 },
        Ladder { levels: 64, rungs: Rungs::Array, len: u32::MAX },
        Ladder { levels: 65, rungs: Rungs::Tuple, len: 0 },
        Ladder { levels: 65, rungs: Rungs::Array, len: u32::MAX },
    ];
    for ladder in cases {
        let root_index = if ladder.levels == 65 { None } else { Some(0) };
        let changed = proof_support::with_named_types(&ladder_definitions(ladder), root_index);
        let mut work = proof_support::workspace(&changed);
        let metadata = proof_support::open(&changed, &mut work);
        let root = proof_support::added_id(0);
        if ladder.levels == 65 {
            let info =
                merkle::digest_info(&metadata, proof_support::TAO_DECIMALS, proof_support::TAO);
            let refused = Generator::value(&metadata, root, &[], &info).unwrap_err();
            assert_eq!(refused, GenerateError::NestingTooDeep);
            continue;
        }
        let generated = proof_support::value_proof(&metadata, root, &[]);
        let mut proof_work = proof_support::value_workspace(&generated.proof);
        let value = ProofValueCursor::open(&generated.proof, &[], &mut proof_work).unwrap();
        assert_eq!(*value.view().digest(), generated.digest);
        assert_eq!(leaf_count(&generated.proof), u32::try_from(ladder.levels).unwrap());
        check_ladder_walks(&value, ladder);
        check_zero_facts(value.view(), value.root_type_id(), ladder.levels);
        if ladder.rungs == Rungs::Doubling {
            same_walk(&metadata, &value, root);
        }
    }
}

/// Checks the root node of a ladder's value and, for an array ladder, that skipping repeated
/// children visits each rung once.
fn check_ladder_walks(value: &ProofValueCursor<'_>, ladder: Ladder) {
    let mut values = value.value_cursor();
    let node = values.next_node().unwrap().unwrap();
    assert_eq!(node.child_count, usize::try_from(ladder.arity()).unwrap());
    assert_eq!(values.skip(), Ok(true));
    assert_eq!(values.next_node(), Ok(None));
    if ladder.rungs != Rungs::Array {
        return;
    }
    let mut automatic = value.value_cursor();
    let mut visits = 0_usize;
    while let Some(child) = automatic.next_node().unwrap() {
        visits = proof_support::sum(visits, 1);
        automatic.skip_repeated_children(&child).unwrap();
    }
    assert_eq!(visits, proof_support::sum(ladder.levels, 1));
}

/// Checks the zero-size facts of a ladder's root and the primitive validation of `view`.
fn check_zero_facts(view: &VerifiedView<'_>, root: TypeId, levels: usize) {
    assert_eq!(view.zero_sized(root, Depth::ROOT), Ok(true));
    let below = view.zero_sized(root, Depth::ROOT.descend().unwrap());
    let expected = if levels == 64 { Err(FixedSizeError::NestingTooDeep) } else { Ok(true) };
    assert_eq!(below, expected);
    assert_eq!(walk::validate(view, root, &[1]), Err(WalkError::Malformed));
    let boolean = view.type_id(TypeRef::Primitive(0)).unwrap();
    let character = view.type_id(TypeRef::Primitive(1)).unwrap();
    assert_eq!(walk::validate(view, boolean, &[2]), Err(WalkError::Malformed));
    assert_eq!(walk::validate(view, character, &[0, 0xD8, 0, 0]), Err(WalkError::Malformed));
    assert_eq!(walk::validate(view, boolean, &[1]), Ok(()));
    assert_eq!(walk::validate(view, character, &[b'A', 0, 0, 0]), Ok(()));
    let mut rejected = ValueCursor::new(view, boolean, &[2]);
    assert_eq!(rejected.next_node(), Err(CursorError::Malformed));
    assert_eq!(rejected.position(), 0);
    assert_eq!(rejected.next_node(), Err(CursorError::Malformed));
}

/// Checks that the proof's walk of the doubling ladder's value is the registry's, node by node
/// and in batches of three.
fn same_walk(metadata: &Metadata<'_>, value: &ProofValueCursor<'_>, root: TypeId) {
    let view = value.view();
    let mut reference = ValueCursor::new(metadata, root, &[]);
    let mut actual = value.value_cursor();
    let mut delivered = 0_usize;
    while let Some(expected) = reference.next_node().unwrap() {
        let observed = actual.next_node().unwrap().unwrap();
        same_node(metadata, view, &expected, &observed);
        let path = view.resolve(observed.type_id).unwrap().path;
        if expected.child_count == 0 {
            assert_eq!(path.len(), 0);
        } else {
            let name = format!("ZeroGraph{}", expected.depth);
            assert_eq!(path.iter().next().unwrap().unwrap(), name.as_bytes());
        }
        delivered = proof_support::sum(delivered, 1);
    }
    assert_eq!(actual.next_node(), Ok(None));
    assert_eq!(delivered, 511);
    assert_eq!(batched_walk(metadata, value, root), delivered);
}

/// Checks the proof's walk against the registry's in batches of three, and returns the nodes.
fn batched_walk(metadata: &Metadata<'_>, value: &ProofValueCursor<'_>, root: TypeId) -> usize {
    let view = value.view();
    let mut reference = ValueCursor::new(metadata, root, &[]);
    let mut actual = value.value_cursor();
    let mut total = 0_usize;
    loop {
        let mut output = [None; 3];
        let batch = actual.next_nodes(|node, slot| *slot = Some(node), &mut output).unwrap();
        for observed in output.iter().take(batch.written).flatten() {
            let expected = reference.next_node().unwrap().unwrap();
            same_node(metadata, view, &expected, observed);
            total = proof_support::sum(total, 1);
        }
        if batch.done {
            break;
        }
    }
    assert_eq!(reference.next_node(), Ok(None));
    total
}

#[test]
fn a_value_proof_of_a_pinned_call_verifies_with_its_digest() {
    let mut work = proof_support::workspace(subtensor_metadata::METADATA);
    let metadata = proof_support::open(subtensor_metadata::METADATA, &mut work);
    let call = metadata.call_encoding(b"System", b"remark").unwrap().unwrap();
    let encoded = [call.pallet_index, call.call_index, 0];
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    let generated = proof_support::value_proof(&metadata, call_ty, &encoded);
    let mut proof_work = proof_support::value_workspace(&generated.proof);
    let value = ProofValueCursor::open(&generated.proof, &encoded, &mut proof_work).unwrap();
    assert_eq!(*value.view().digest(), generated.digest);
    assert_eq!(metadata.call_encoding(b"System", b"remark").unwrap(), Some(call));
}

#[test]
fn proof_cursors_distinguish_an_absent_variant_from_malformed_wire() {
    let mut work = proof_support::workspace(subtensor_metadata::METADATA);
    let metadata = proof_support::open(subtensor_metadata::METADATA, &mut work);
    let call = metadata.call_encoding(b"System", b"remark").unwrap().unwrap();
    let other = metadata.call_encoding(b"System", b"remark_with_event").unwrap().unwrap();
    assert_eq!(call.pallet_index, other.pallet_index);
    assert_ne!(call.call_index, other.call_index);
    let encoded = [call.pallet_index, call.call_index, 0];
    let absent = [other.pallet_index, other.call_index, 0];
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    let generated = proof_support::value_proof(&metadata, call_ty, &encoded);
    let mut rejected_work =
        vec![UNTOUCHED; ProofValueCursor::scratch_len(&generated.proof).unwrap()];
    let refused =
        ProofValueCursor::open(&generated.proof, &absent, &mut rejected_work).unwrap_err();
    assert_eq!(refused, ProofError::IncompleteProof);
    let mut proof_work = proof_support::value_workspace(&generated.proof);
    let value = ProofValueCursor::open(&generated.proof, &encoded, &mut proof_work).unwrap();
    assert_eq!(*value.view().digest(), generated.digest);
    assert_eq!(walk::validate(&metadata, call_ty, &absent), Ok(()));
    check_absent_variant(value.view(), value.root_type_id(), &absent);
    assert_eq!(node_count(ValueCursor::new(&metadata, call_ty, &absent)), 3);
    assert_eq!(node_count(value.value_cursor()), 3);
}

/// Checks that `view` reports the variant of `absent` as unknown and an empty value as
/// malformed, leaving the cursor where it was.
fn check_absent_variant(view: &VerifiedView<'_>, root: TypeId, absent: &[u8]) {
    assert_eq!(walk::validate(view, root, absent), Err(WalkError::UnknownType));
    let mut missing = ValueCursor::new(view, root, absent);
    assert!(missing.next_node().unwrap().is_some());
    let position = missing.position();
    assert_eq!(missing.next_node(), Err(CursorError::UnknownType));
    assert_eq!(missing.position(), position);
    assert_eq!(missing.next_node(), Err(CursorError::UnknownType));
    let mut truncated = ValueCursor::new(view, root, &[]);
    assert_eq!(truncated.next_node(), Err(CursorError::Malformed));
    assert_eq!(truncated.position(), 0);
}

/// Returns the nodes `cursor` delivers.
fn node_count<'bytes, R: Resolver<'bytes> + ?Sized>(mut cursor: ValueCursor<'bytes, R>) -> usize {
    let mut nodes = 0_usize;
    while cursor.next_node().unwrap().is_some() {
        nodes = proof_support::sum(nodes, 1);
    }
    nodes
}

#[test]
fn producer_zero_dag_preserves_proof_bytes_and_failure_publication() {
    let ladders = [4_usize, 6, 8].into_iter().flat_map(doubling_and_array);
    // reason: the oracle table lists the six ladders in this order.
    for (oracle, ladder) in LADDER_ENVELOPES.iter().zip(ladders) {
        let mut definitions = ladder_definitions(ladder);
        definitions
            .push(proof_support::definition(&[TUPLE, 4], &[proof_support::added(ladder.levels)]));
        let mut changed = proof_support::with_named_types(&definitions, Some(0));
        let replacement = proof_support::added_id(proof_support::sum(ladder.levels, 1));
        let slot = implicit_slot(&changed, replacement);
        builder::replace_compact_at(slot.current, replacement.get(), slot.offset, &mut changed);
        let mut work = proof_support::workspace(&changed);
        let metadata = proof_support::open(&changed, &mut work);
        let root = proof_support::added_id(0);
        assert_eq!(metadata.zero_sized_at_depth(root, Depth::ROOT), Ok(true));
        assert_eq!(metadata.zero_sized_at_depth(replacement, Depth::ROOT), Ok(true));
        assert_eq!(leaves_of(&metadata, replacement), 1);
        let envelope = write_refusing_short_buffers(&metadata, root);
        let mut proof_work = proof_support::value_workspace(&envelope.proof);
        let value = ProofValueCursor::open(&envelope.proof, &[], &mut proof_work).unwrap();
        assert_eq!(*value.view().digest(), envelope.digest);
        assert_eq!(leaf_count(&envelope.proof), u32::try_from(ladder.levels).unwrap());
        assert_eq!(metadata.canonical_fixed_size(replacement), Ok(Some(0)));
        assert_eq!(envelope.proof.len(), oracle.size);
        assert_eq!(sha256(&envelope.proof), proof_support::hex32(oracle.sha));
        assert_eq!(envelope.digest, proof_support::hex32(oracle.digest));
    }
}

/// Returns the doubling ladder and the array ladder of two of `levels` rungs.
fn doubling_and_array(levels: usize) -> [Ladder; 2] {
    [
        Ladder { levels, rungs: Rungs::Doubling, len: 0 },
        Ladder { levels, rungs: Rungs::Array, len: 2 },
    ]
}

/// Returns the leaves of `metadata`'s tree of type `ty`.
fn leaves_of(metadata: &Metadata<'_>, ty: TypeId) -> usize {
    let mut leaves = LeafCursor::new(metadata);
    let mut count = 0_usize;
    while let Some(item) = leaves.next_leaf().unwrap() {
        if item.type_id == ty {
            count = proof_support::sum(count, 1);
        }
    }
    count
}

/// Writes the empty value proof of `root` after checking that a short scratch and a short
/// output are refused without a write.
fn write_refusing_short_buffers(metadata: &Metadata<'_>, root: TypeId) -> Generated {
    let info = merkle::digest_info(metadata, proof_support::TAO_DECIMALS, proof_support::TAO);
    let generator = Generator::value(metadata, root, &[], &info).unwrap();
    let scratch_len = generator.scratch_len();
    let mut scratch = vec![UNTOUCHED; scratch_len];
    let mut envelope = vec![UNTOUCHED; generator.output_len().unwrap()];
    let short_scratch = generator.write(&mut scratch[1..], &mut envelope).unwrap_err();
    assert_eq!(short_scratch, GenerateError::ScratchTooSmall);
    assert!(scratch.iter().chain(&envelope).all(|&byte| byte == UNTOUCHED));
    let short_output = generator.write(&mut scratch, &mut envelope[1..]).unwrap_err();
    assert_eq!(short_output, GenerateError::OutputTooSmall);
    assert!(scratch.iter().chain(&envelope).all(|&byte| byte == UNTOUCHED));
    let written = generator.write(&mut scratch, &mut envelope).unwrap();
    assert_eq!(written.len, envelope.len());
    Generated { proof: envelope, digest: written.digest, scratch: scratch_len }
}

/// Returns where `bytes` encodes the implicit type of the first transaction extension whose
/// implicit type id encodes in as many bytes as `replacement`.
fn implicit_slot(bytes: &[u8], replacement: TypeId) -> Slot {
    let mut work = proof_support::workspace(bytes);
    let metadata = proof_support::open(bytes, &mut work);
    let mut extensions = metadata.transaction_extension_cursor().unwrap();
    let width = builder::compact_of(replacement.get()).len();
    while let Some(entry) = extensions.next(&metadata).unwrap() {
        if builder::compact_of(entry.implicit.get()).len() == width {
            let identifier_end = proof_support::sum(
                builder::offset_of(bytes, entry.identifier),
                entry.identifier.len(),
            );
            let offset =
                proof_support::sum(identifier_end, builder::compact_of(entry.ty.get()).len());
            return Slot { offset, current: entry.implicit.get() };
        }
    }
    panic!("no extension's implicit type id has the replacement's width");
}
