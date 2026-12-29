//! Proofs whose values hold zero-sized elements: sequences and arrays of units, zero arrays in
//! the `CheckMetadataHash` binding, and calls beside huge zero-sized siblings.

use bittensor_metadata::cursor::{Shape, ValueCursor};
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::encoder::cursor::EncoderCursor;
use bittensor_metadata::proof::generate::TransactionParts;
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::proof::verify::{self, VerifiedView};
use bittensor_metadata::proof::{ProofError, wire};
use bittensor_metadata::registry::reference::{self, TypeRef};
use bittensor_metadata::registry::{TypeDef, TypeId};
use bittensor_metadata::value::Resolver as _;
use bittensor_scale::compact;
use vectors::{call_preimage, metadata_proof};

use crate::{builder, proof_support};

/// Tuple tag of a portable type definition.
const TUPLE: u8 = 4;

/// Sequence lengths and array lengths the zero-sized elements repeat.
const COUNTS: [u32; 8] = [0, 1, 2, 63, 64, 16_383, 16_384, u32::MAX];

/// The call `System.remark` with an empty remark, in the pinned metadata.
const REMARK: [u8; 3] = [0, 4, 0];

/// Byte the workspace of a refused open keeps.
const UNTOUCHED: u8 = 0x5A;

/// One shape of the repeated-element value: what the element is, and how it repeats.
#[derive(Clone, Copy)]
struct Repetition {
    /// Offset of the element type among the added types.
    element: usize,
    /// The array length, or `None` for a sequence.
    array: Option<u32>,
}

/// What [`check_repetition`] observed of one value.
struct Walked {
    /// Workspace the value proof needs.
    workspace: usize,
    /// Nodes the automatic walk visits.
    nodes: usize,
}

/// Returns the added types of a [`Repetition`]: units, empty composites and enums, zero arrays,
/// tuples of them, and the repetition between two `u8`s at index 9.
fn repetition_definitions(shape: Repetition) -> Vec<Vec<u8>> {
    let repeated = match shape.array {
        Some(len) => proof_support::array(len, proof_support::added(shape.element)),
        None => proof_support::definition(&[2], &[proof_support::added(shape.element)]),
    };
    let mut composite = vec![0_u8, 4, 0];
    composite.extend(builder::compact_of(proof_support::added(4)));
    composite.extend([0, 0]);
    vec![
        vec![TUPLE, 0],
        vec![0, 0],
        vec![1, 0],
        proof_support::array(0, proof_support::added(2)),
        proof_support::definition(
            &[TUPLE, 12],
            &[proof_support::added(0), proof_support::added(1), proof_support::added(3)],
        ),
        composite,
        proof_support::array(u32::MAX, proof_support::added(5)),
        vec![5, 3],
        repeated,
        proof_support::definition(
            &[TUPLE, 12],
            &[proof_support::added(7), proof_support::added(8), proof_support::added(7)],
        ),
    ]
}

/// Generates and verifies the value of `root` with `length` repeated elements, walks it with
/// repeated children skipped, and checks that a trailing or a missing byte is refused.
fn check_repetition(
    metadata: &Metadata<'_>,
    root: TypeId,
    shape: Repetition,
    length: u32,
) -> Walked {
    let mut input = vec![0xA5_u8];
    if shape.array.is_none() {
        input.extend(builder::compact_of(length));
    }
    input.push(0x5A);
    let mut output = [0_u8; 7];
    let mut encoder = EncoderCursor::init_type(metadata, root, output.len());
    assert_eq!(encoder.push_encoded(&input, &mut output), Ok(input.len()));
    assert_eq!(encoder.done(), Ok(true));
    assert_eq!(&output[..input.len()], input.as_slice());
    let generated = proof_support::value_proof(metadata, root, &input);
    let mut proof_work = proof_support::value_workspace(&generated.proof);
    let value = ProofValueCursor::open(&generated.proof, &input, &mut proof_work).unwrap();
    let nodes = walk_repetition(&value, shape, length);
    let mut trailing = input.clone();
    trailing.push(0);
    let workspace_len = proof_work.len();
    let mut rejected = vec![0_u8; workspace_len];
    let longer = ProofValueCursor::open(&generated.proof, &trailing, &mut rejected).unwrap_err();
    assert_eq!(longer, ProofError::Malformed);
    let truncated = &input[..proof_support::difference(input.len(), 1)];
    let shorter = ProofValueCursor::open(&generated.proof, truncated, &mut rejected).unwrap_err();
    assert_eq!(shorter, ProofError::Malformed);
    let extreme = length == 0 || length == u32::MAX;
    if shape.element == 0 && shape.array.is_none() && extreme {
        check_extension_root(metadata, &input, &generated.digest);
    }
    Walked { workspace: workspace_len, nodes }
}

/// Walks `value` with repeated children skipped, checks its nodes, and returns how many there
/// were.
fn walk_repetition(value: &ProofValueCursor<'_>, shape: Repetition, length: u32) -> usize {
    let mut automatic = value.value_cursor();
    let mut nodes = 0_usize;
    let mut consumed = 0_usize;
    let mut repeated = false;
    while let Some(node) = automatic.next_node().unwrap() {
        nodes = proof_support::sum(nodes, 1);
        assert!(nodes <= 32);
        consumed = proof_support::sum(consumed, node.encoded.len());
        if node.depth == 1 && matches!(node.value, Shape::Sequence | Shape::Array) {
            repeated = true;
            assert_eq!(node.child_count, usize::try_from(length).unwrap());
        }
        if shape.element == 0 && node.depth == 2 {
            assert_eq!(value.path(node.type_id).unwrap().len(), 0);
        }
        automatic.skip_repeated_children(&node).unwrap();
        if nodes == 2 {
            assert_eq!(node.encoded, &[0xA5]);
        }
    }
    // reason: a zero-sized array normalizes to an authenticated unit, which has no repeated node.
    assert!(repeated || shape.array.is_some());
    assert_eq!(consumed, value.encoded().len());
    assert_eq!(automatic.position(), value.encoded().len());
    nodes
}

/// Generates and opens a transaction proof whose first extension value is `input`.
fn check_extension_root(metadata: &Metadata<'_>, input: &[u8], digest: &[u8; 32]) {
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let mut extension = Vec::from(input);
    extension.extend(proof_support::field(&row, "extension"));
    let implicit = proof_support::with_digest(&proof_support::field(&row, "implicit"), digest);
    let parts = TransactionParts { call: &REMARK, extension: &extension, implicit: &implicit };
    let generated = proof_support::transaction_proof(metadata, &parts);
    let mut work = vec![0_u8; Transaction::workspace_len(&generated.proof).unwrap()];
    let opened = Transaction::open(&generated.proof, &REMARK, &extension, &implicit, &mut work);
    assert_eq!(opened.map(|transaction| transaction.call()), Ok(&REMARK[..]));
}

/// Returns every repetition case covered: each element as a sequence, and as an array of each
/// count except the uninhabited enum, which only repeats zero times.
fn repetitions() -> Vec<Repetition> {
    let mut shapes = Vec::new();
    for element in 0..7_usize {
        shapes.push(Repetition { element, array: None });
        if element == 2 {
            shapes.push(Repetition { element, array: Some(0) });
            continue;
        }
        for count in COUNTS {
            shapes.push(Repetition { element, array: Some(count) });
        }
    }
    shapes
}

/// Returns the lengths of `shape` walked by the repetition test.
fn lengths(shape: Repetition) -> Vec<u32> {
    match shape.array {
        Some(count) => vec![count],
        None if shape.element == 2 => vec![0],
        None => Vec::from(COUNTS),
    }
}

#[test]
fn proof_occurrence_automatic_zero_repetitions_preserve_counts_and_siblings() {
    for shape in repetitions() {
        let bytes = proof_support::with_named_types(&repetition_definitions(shape), Some(9));
        let mut work = proof_support::workspace(&bytes);
        let metadata = proof_support::open(&bytes, &mut work);
        let root = proof_support::added_id(9);
        let mut first = None;
        for length in lengths(shape) {
            let walked = check_repetition(&metadata, root, shape, length);
            if length != 0 {
                same_as_first(&mut first, walked);
            }
        }
    }
}

/// Keeps `walked` as the first walk, or checks that it took what the first took.
fn same_as_first(first: &mut Option<Walked>, walked: Walked) {
    match first {
        Some(kept) => {
            assert_eq!(walked.workspace, kept.workspace);
            assert_eq!(walked.nodes, kept.nodes);
        }
        None => *first = Some(walked),
    }
}

/// Returns a named field of type `ty`.
fn named_field(name: &[u8], ty: u32) -> Vec<u8> {
    let mut output = vec![1_u8];
    builder::push_bytes(name, &mut output);
    output.extend(builder::compact_of(ty));
    output.extend([0, 0]);
    output
}

/// Returns an unnamed field of type `ty`.
fn unnamed_field(ty: u32) -> Vec<u8> {
    let mut output = vec![0_u8];
    output.extend(builder::compact_of(ty));
    output.extend([0, 0]);
    output
}

#[test]
fn proof_occurrence_zero_arrays_in_explicit_and_implicit_metadata_binding() {
    let mut source_work = proof_support::workspace(subtensor_metadata::METADATA);
    let source = proof_support::open(subtensor_metadata::METADATA, &mut source_work);
    let mut extensions = source.transaction_extension_cursor().unwrap();
    let binding = loop {
        let extension = extensions.next(&source).unwrap().unwrap();
        if extension.identifier == b"CheckMetadataHash" {
            break extension;
        }
    };
    let TypeDef::Composite(mode_fields) = source.resolve_definition(binding.ty).unwrap() else {
        panic!("the CheckMetadataHash value is a composite");
    };
    let mode = mode_fields.iter().next().unwrap().unwrap().ty;
    let TypeDef::Variant(options) = source.resolve_definition(binding.implicit).unwrap() else {
        panic!("the CheckMetadataHash implicit value is an option");
    };
    let some = options.by_index(1).unwrap().unwrap();
    let hash = some.fields.iter().next().unwrap().unwrap().ty;
    let zero = proof_support::added(1);
    let mut explicit = vec![0_u8, 12];
    explicit.extend(named_field(b"before", zero));
    explicit.extend(named_field(b"mode", mode.get()));
    explicit.extend(named_field(b"after", zero));
    let mut implicit_type = vec![1_u8, 8];
    builder::push_bytes(b"None", &mut implicit_type);
    implicit_type.extend([0, 0, 0]);
    builder::push_bytes(b"Some", &mut implicit_type);
    implicit_type.push(12);
    for ty in [zero, hash.get(), zero] {
        implicit_type.extend(unnamed_field(ty));
    }
    implicit_type.extend([1, 0]);
    let definitions = [
        vec![TUPLE, 0],
        proof_support::array(u32::MAX, proof_support::added(0)),
        explicit,
        implicit_type,
    ];
    let mut bytes = proof_support::with_named_types(&definitions, None);
    let identifier_end = proof_support::sum(
        builder::offset_of(subtensor_metadata::METADATA, binding.identifier),
        binding.identifier.len(),
    );
    let at = proof_support::difference(
        proof_support::sum(identifier_end, bytes.len()),
        subtensor_metadata::METADATA.len(),
    );
    builder::replace_compact_at(binding.ty.get(), proof_support::added(2), at, &mut bytes);
    let implicit_at = proof_support::sum(at, builder::compact_of(binding.ty.get()).len());
    builder::replace_compact_at(
        binding.implicit.get(),
        proof_support::added(3),
        implicit_at,
        &mut bytes,
    );
    check_binding_proof(&bytes);
}

/// Generates and opens the pinned remark's proof against `bytes`, whose binding holds zero
/// arrays, and checks the workspace bound and the digest binding.
fn check_binding_proof(bytes: &[u8]) {
    let mut work = proof_support::workspace(bytes);
    let metadata = proof_support::open(bytes, &mut work);
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let extension = proof_support::field(&row, "extension");
    let digest = proof_support::metadata_hash(&metadata);
    let mut implicit = proof_support::with_digest(&proof_support::field(&row, "implicit"), &digest);
    let parts = TransactionParts { call: &REMARK, extension: &extension, implicit: &implicit };
    let generated = proof_support::transaction_proof(&metadata, &parts);
    assert_eq!(generated.digest, digest);
    let required = Transaction::workspace_len(&generated.proof).unwrap();
    let mut short = vec![UNTOUCHED; proof_support::difference(required, 1)];
    let refused = Transaction::open(&generated.proof, &REMARK, &extension, &implicit, &mut short)
        .unwrap_err();
    assert_eq!(refused, ProofError::ScratchTooSmall);
    assert!(short.iter().all(|&byte| byte == UNTOUCHED));
    let mut proof_work = vec![0_u8; required];
    let transaction =
        Transaction::open(&generated.proof, &REMARK, &extension, &implicit, &mut proof_work)
            .unwrap();
    assert_eq!(*transaction.parts().view().digest(), digest);
    let last = proof_support::difference(implicit.len(), 1);
    implicit[last] ^= 1;
    let mismatched =
        Transaction::open(&generated.proof, &REMARK, &extension, &implicit, &mut proof_work)
            .unwrap_err();
    assert_eq!(mismatched, ProofError::MetadataHashMismatch);
}

#[test]
fn proof_occurrence_nested_calls_survive_huge_zero_siblings() {
    let mut source_work = proof_support::workspace(subtensor_metadata::METADATA);
    let source = proof_support::open(subtensor_metadata::METADATA, &mut source_work);
    let call = source.call_encoding(b"System", b"set_storage").unwrap().unwrap();
    let named = subtensor_metadata::METADATA[call.next_field_offset] == 1;
    let after_flag = &subtensor_metadata::METADATA[proof_support::sum(call.next_field_offset, 1)..];
    let field_at = if named {
        let (len, rest) = compact::decode::<u32>(after_flag).unwrap();
        proof_support::sum(
            builder::offset_of(subtensor_metadata::METADATA, rest),
            usize::try_from(len).unwrap(),
        )
    } else {
        builder::offset_of(subtensor_metadata::METADATA, after_flag)
    };
    let (field_type, _) =
        compact::decode::<u32>(&subtensor_metadata::METADATA[field_at..]).unwrap();
    let runtime_call = source.extrinsic().unwrap().header.call_ty.get();
    let definitions = [
        vec![TUPLE, 0],
        proof_support::definition(&[2], &[proof_support::added(0)]),
        proof_support::definition(
            &[TUPLE, 12],
            &[runtime_call, proof_support::added(1), runtime_call],
        ),
    ];
    let mut bytes = proof_support::with_named_types(&definitions, None);
    builder::replace_compact_at(field_type, proof_support::added(2), field_at, &mut bytes);
    let mut work = proof_support::workspace(&bytes);
    let metadata = proof_support::open(&bytes, &mut work);
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let extension = proof_support::field(&row, "extension");
    let related = proof_support::field(&call_preimage::ROOTS.rows().nth(2).unwrap(), "call");
    let digest = proof_support::metadata_hash(&metadata);
    let implicit = proof_support::with_digest(&proof_support::field(&row, "implicit"), &digest);
    for length in [0_u32, 2, u32::MAX] {
        let mut input = vec![0_u8, 4];
        input.extend(&related);
        input.extend(builder::compact_of(length));
        input.extend(&related);
        let parts = TransactionParts { call: &input, extension: &extension, implicit: &implicit };
        let generated = proof_support::transaction_proof(&metadata, &parts);
        assert_eq!(generated.digest, digest);
        let mut proof_work = vec![0_u8; Transaction::workspace_len(&generated.proof).unwrap()];
        let transaction =
            Transaction::open(&generated.proof, &input, &extension, &implicit, &mut proof_work)
                .unwrap();
        assert_eq!(transaction.call(), input.as_slice());
    }
}

#[test]
fn a_proof_whose_call_type_is_a_primitive_names_the_synthetic_type() {
    let row = metadata_proof::TRANSACTION.rows().next().unwrap();
    let proof = proof_support::field(&row, "proof");
    let (extension, original_implicit) =
        (proof_support::field(&row, "extension"), proof_support::field(&row, "implicit"));
    let original_digest = proof_support::field(&row, "digest");
    let decoded = wire::decode(&proof).unwrap();
    let extrinsic = decoded.extrinsic_encoded;
    let (_, after_address) = reference::decode(&extrinsic[1..]).unwrap();
    let (call_ref, after_call) = reference::decode(after_address).unwrap();
    assert!(matches!(call_ref, TypeRef::PerId(_)));
    let call_ref_start = builder::offset_of(&proof, after_address);
    let call_ref_end = builder::offset_of(&proof, after_call);
    let digest_at = original_implicit
        .array_windows::<32>()
        .position(|window| window[..] == original_digest[..])
        .unwrap();
    for (primitive, call) in [(3_u8, &[0x07_u8][..]), (0, &[0x01][..])] {
        let mut changed = Vec::from(&proof[..call_ref_start]);
        changed.push(primitive);
        changed.extend_from_slice(&proof[call_ref_end..]);
        let mut scratch = vec![0_u8; verify::measure(&changed).unwrap().scratch_size];
        let view = verify::proof_bytes(&changed, &mut scratch).unwrap();
        let start = view.synthetic_start().unwrap().checked_add(u32::from(primitive)).unwrap();
        assert_eq!(view.type_id(TypeRef::Primitive(primitive)), Ok(TypeId::new(start)));
        let mut implicit = Vec::from(&original_implicit[..digest_at]);
        implicit.extend_from_slice(view.digest());
        implicit.extend_from_slice(&original_implicit[proof_support::sum(digest_at, 32)..]);
        let mut work = vec![0_u8; Transaction::workspace_len(&changed).unwrap()];
        let opened = Transaction::open(&changed, call, &extension, &implicit, &mut work);
        assert_eq!(opened.map(|transaction| transaction.call()), Ok(call));
    }
}

#[test]
fn a_sequence_of_the_largest_lengths_of_units_keeps_one_workspace_and_its_elements() {
    let row = metadata_proof::OCCURRENCE_ZERO_SIZED.rows().next().unwrap();
    let proof = proof_support::field(&row, "proof");
    let (extension, implicit) =
        (proof_support::field(&row, "extension"), proof_support::field(&row, "implicit"));
    let required = Transaction::workspace_len(&proof).unwrap();
    for count in COUNTS {
        let mut call = vec![0_u8, 0];
        call.extend(builder::compact_of(count));
        let mut work = vec![0_u8; required];
        let transaction =
            Transaction::open(&proof, &call, &extension, &implicit, &mut work).unwrap();
        let mut cursor = transaction.call_value_cursor();
        let mut sequence = None;
        for level in 0..3_u8 {
            let node = cursor.next_node().unwrap().unwrap();
            assert_eq!(node.depth, level);
            sequence = Some(node);
        }
        let sequence = sequence.unwrap();
        assert!(matches!(sequence.value, Shape::Sequence));
        assert_eq!(sequence.child_count, usize::try_from(count).unwrap());
        if count <= 2 {
            check_unit_elements(&transaction, cursor, count);
        }
        assert_eq!(cursor.skip(), Ok(count != 0));
        assert_eq!(cursor.next_node(), Ok(None));
    }
}

/// Checks that the `count` elements after `cursor` are units at depth 3 with no path.
fn check_unit_elements<'view>(
    transaction: &Transaction<'_>,
    mut elements: ValueCursor<'view, VerifiedView<'view>>,
    count: u32,
) {
    for _ in 0..count {
        let node = elements.next_node().unwrap().unwrap();
        assert_eq!(node.depth, 3);
        assert_eq!(node.encoded, &[]);
        assert_eq!(node.child_count, 0);
        assert_eq!(transaction.path(node.type_id).unwrap().len(), 0);
    }
    assert_eq!(elements.next_node(), Ok(None));
}
