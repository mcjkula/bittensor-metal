//! Proof selection over zero-sized and static type graphs: which types a value reaches, and the
//! digests and bytes of proofs that select through such graphs.

use bittensor_crypto::hash::{self, sha2};
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::depth::Depth;
use bittensor_metadata::proof::generate::TransactionParts;
use bittensor_metadata::proof::merkle::LeafCursor;
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::value::WalkError;
use bittensor_metadata::value::walk::{self, Target};
use vectors::metadata_proof;

use crate::{builder, proof_support};

/// Tuple tag of a portable type definition.
const TUPLE: u8 = 4;

/// Sequence tag of a portable type definition.
const SEQUENCE: u8 = 2;

/// The primitive `u8` definition.
const U8: [u8; 2] = [5, 3];

/// The primitive `u16` definition.
const U16: [u8; 2] = [5, 4];

/// Scratch, output size, SHA-256 and digest of the transaction proofs whose address type is a
/// zero-sized ladder of 4, 6 and 8 levels, a tuple and an array ladder each.
const ADDRESS_LADDERS: [AddressProof; 6] = [
    AddressProof {
        scratch: 83_430,
        size: 5351,
        sha: "c298cfed2f0b7243f46a1f0ce2c7cfa2c5f36b2102e64b6b50b0ba0e5d6f9c9e",
        digest: "b87f65ab6228acb7c82acbed3123a8970e90167473f0e1856f0bc879c90b463e",
    },
    AddressProof {
        scratch: 83_430,
        size: 5353,
        sha: "b95d1c65825184f63201d1375219f320b0b656370354251f15bb7f300c82ce63",
        digest: "aa4f12906638f1a4dae00d0b64a03ad81037efe9751b90b8cd7a7c813c195120",
    },
    AddressProof {
        scratch: 83_558,
        size: 5435,
        sha: "43e1c360ae6878896c897130113906b50a9873664d7fede708c41e1e3baef550",
        digest: "dffa191aac035eef1f2b92a3abd76eeca983a31e5a1239886306acc25599bc61",
    },
    AddressProof {
        scratch: 83_558,
        size: 5437,
        sha: "a21c68b91c059438527f84318c7979ab9c0c8ae099084b22ac78a4ed7531a54f",
        digest: "b6c546cc419663ea26f1cbcbcddde829ff0d90903f56ddc3e0276097cb5baaa0",
    },
    AddressProof {
        scratch: 83_686,
        size: 5551,
        sha: "dc308b12fc00f057dc2c011b9ad8896b52fc69f844f5a46e119c45c84f7af5d3",
        digest: "7eb3e9d117114d16ee6c3dbe78acd3cc4e8e4bd0d29eeb15c4c3390e5b8ce9cc",
    },
    AddressProof {
        scratch: 83_686,
        size: 5553,
        sha: "6bcf3ada71ee1157b1c8ac9fe02fd5aa1e9dfc9b4866d5b16de7048d50fd9beb",
        digest: "f0d9b6a22da2b4ec5cf337dd9e648fb181e106363e275edad017ffa0c5fc6a79",
    },
];

/// The scratch, size, SHA-256 and digest of a generated transaction proof.
#[derive(Clone, Copy)]
struct AddressProof {
    /// Scratch bytes the generation needs.
    scratch: usize,
    /// Bytes of the proof.
    size: usize,
    /// SHA-256 of the proof, in hex.
    sha: &'static str,
    /// Metadata digest, in hex.
    digest: &'static str,
}

/// Metadata whose extrinsic address type was replaced.
struct Addressed {
    /// The metadata.
    bytes: Vec<u8>,
    /// Its extrinsic signature type.
    signature: TypeId,
}

/// How a rung of a zero-sized ladder holds the next rung.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rung {
    /// A tuple of the next rung twice.
    Doubling,
    /// An array of two of the next rung.
    Array,
}

/// The rungs of the join ladders: what the tuple's second child is, or an array.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Join {
    /// Both children are the next rung.
    Next,
    /// The second child skips a rung.
    Skip,
    /// An array of two of the next rung.
    Array,
}

/// The rungs of the membership ladders.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    /// Each rung a tuple of the next twice.
    Doubling,
    /// Each rung an array of two of the next.
    Array,
    /// The first rungs join out of order.
    Indexed,
    /// The first rung an empty array, the last a `u8`.
    Bounded,
}

/// Returns whether the whole of `bytes`, one value of `ty`, holds `target`.
fn holds(metadata: &Metadata<'_>, ty: TypeId, bytes: &[u8], target: Target) -> bool {
    walk::contains(metadata, ty, bytes, target).unwrap()
}

/// Returns a target matching the type `ty` itself.
const fn whole(ty: TypeId) -> Target {
    Target { ty, variant_index: None }
}

/// Returns the definition of a rung that holds `next`.
fn rung(next: u32, form: Rung) -> Vec<u8> {
    match form {
        Rung::Doubling => proof_support::definition(&[TUPLE, 8], &[next, next]),
        Rung::Array => proof_support::array(2, next),
    }
}

/// Returns the definition of rung `index` of a join ladder of `levels` rungs.
fn join_rung(index: usize, levels: usize, join: Join) -> Vec<u8> {
    let next = proof_support::added(proof_support::sum(index, 1));
    match join {
        Join::Next => proof_support::definition(&[TUPLE, 8], &[next, next]),
        Join::Skip => proof_support::definition(
            &[TUPLE, 8],
            &[next, proof_support::added(levels.min(proof_support::sum(index, 2)))],
        ),
        Join::Array => proof_support::array(2, next),
    }
}

/// Returns the definition of rung `index` of a membership ladder.
fn form_rung(index: usize, form: Form) -> Vec<u8> {
    let next = proof_support::added(proof_support::sum(index, 1));
    match form {
        Form::Array => proof_support::array(2, next),
        Form::Bounded if index == 0 => proof_support::array(0, next),
        Form::Doubling | Form::Bounded => proof_support::definition(&[TUPLE, 8], &[next, next]),
        Form::Indexed => {
            let first = match index {
                0 => proof_support::added(1),
                1 | 2 => proof_support::added(3),
                _ => next,
            };
            let second = if index == 0 { proof_support::added(2) } else { first };
            proof_support::definition(&[TUPLE, 8], &[first, second])
        }
    }
}

/// Returns the depth at `value`.
fn level(value: u8) -> Depth {
    Depth::try_from_level(value).unwrap()
}

/// Returns the SHA-256 of `bytes`.
fn sha256(bytes: &[u8]) -> [u8; sha2::SHA256_DIGEST_BYTES] {
    let mut output = [0_u8; sha2::SHA256_DIGEST_BYTES];
    hash::sha2_256(bytes, &mut output);
    output
}

#[test]
fn zero_sized_proof_selection_preserves_distinct_joins_and_counted_children() {
    for levels in [4_usize, 8, 12] {
        for join in [Join::Next, Join::Skip, Join::Array] {
            check_joins(levels, join);
        }
    }
}

/// Checks that opening `bytes` in all but the last byte of `work` reports the length of `work`.
fn check_short_workspace(bytes: &[u8], work: &mut [u8]) {
    let required = work.len();
    let mut reported = 0_usize;
    let short =
        Metadata::open(bytes, &mut work[..proof_support::difference(required, 1)], &mut reported);
    assert!(matches!(short, Ok(None)));
    assert_eq!(reported, required);
}

/// Checks which types the zero-sized join ladder of `levels` rungs reaches.
fn check_joins(levels: usize, join: Join) {
    let mut definitions = Vec::new();
    for index in 0..levels {
        definitions.push(join_rung(index, levels, join));
    }
    definitions.push(vec![TUPLE, 0]);
    definitions.push(proof_support::definition(&[TUPLE, 4], &[proof_support::added(levels)]));
    definitions.push(proof_support::definition(&[SEQUENCE], &[proof_support::added(0)]));
    definitions.push(proof_support::array(0, proof_support::added(0)));
    let bytes = builder::with_added_types(&definitions, None);
    let mut work = proof_support::workspace(&bytes);
    check_short_workspace(&bytes, &mut work);
    let metadata = proof_support::open(&bytes, &mut work);
    let root = proof_support::added_id(0);
    let present = proof_support::added_id(levels);
    let absent = proof_support::added_id(proof_support::sum(levels, 1));
    let sequence = proof_support::added_id(proof_support::sum(levels, 2));
    let zero_array = proof_support::added_id(proof_support::sum(levels, 3));
    assert!(holds(&metadata, root, &[], whole(root)));
    assert!(holds(&metadata, root, &[], whole(present)));
    assert!(!holds(&metadata, root, &[], whole(absent)));
    assert!(!holds(&metadata, root, &[], whole(TypeId::new(u32::MAX))));
    let variant = Target { ty: present, variant_index: Some(0) };
    assert!(!holds(&metadata, root, &[], variant));
    assert!(!holds(&metadata, sequence, &[0], whole(present)));
    assert!(holds(&metadata, sequence, &[12], whole(present)));
    assert!(!holds(&metadata, sequence, &[12], whole(absent)));
    assert!(!holds(&metadata, zero_array, &[], whole(present)));
    assert!(holds(&metadata, zero_array, &[], whole(zero_array)));
    let trailing = walk::contains(&metadata, root, &[0xA5], whole(present));
    assert_eq!(trailing, Err(WalkError::Malformed));
}

#[test]
fn zero_sized_proof_selection_keeps_compact_own_and_inner_identities_absent() {
    let definitions = [
        proof_support::definition(&[TUPLE, 8], &[proof_support::added(1), proof_support::added(1)]),
        proof_support::definition(&[TUPLE, 8], &[proof_support::added(2), proof_support::added(2)]),
        proof_support::definition(&[6], &[proof_support::added(3)]),
        vec![TUPLE, 0],
    ];
    let bytes = builder::with_added_types(&definitions, None);
    let mut work = proof_support::workspace(&bytes);
    let metadata = proof_support::open(&bytes, &mut work);
    let root = proof_support::added_id(0);
    let indexed = proof_support::added_id(1);
    let own = proof_support::added_id(2);
    let inner = proof_support::added_id(3);
    assert_eq!(metadata.zero_sized_at_depth(root, Depth::ROOT), Ok(true));
    assert_eq!(metadata.zero_contains(indexed, own), Ok(Some(false)));
    assert_eq!(metadata.zero_contains(indexed, inner), Ok(Some(false)));
    assert!(holds(&metadata, root, &[], whole(indexed)));
    assert!(!holds(&metadata, root, &[], whole(own)));
    assert!(!holds(&metadata, root, &[], whole(inner)));
}

#[test]
fn targeted_proof_selection_preserves_primitive_failure_order_at_depth_limit() {
    let mut base_work = proof_support::workspace(subtensor_metadata::METADATA);
    let base = proof_support::open(subtensor_metadata::METADATA, &mut base_work);
    let byte_id = (0..base.type_count())
        .map(TypeId::new)
        .find(|&id| base.resolve_definition(id) == Ok(TypeDef::Primitive(Primitive::U8)))
        .unwrap();
    let definitions = [
        proof_support::array(1, byte_id.get()),
        proof_support::definition(&[SEQUENCE], &[byte_id.get()]),
    ];
    let bytes = builder::with_added_types(&definitions, None);
    let mut work = proof_support::workspace(&bytes);
    let metadata = proof_support::open(&bytes, &mut work);
    let limit = Depth::try_from_level(64).unwrap();
    let (array_type, sequence_type) = (proof_support::added_id(0), proof_support::added_id(1));
    let targeted = Some(whole(byte_id));
    let array_input: &[u8] = &[];
    let sequence_input: &[u8] = &[4];
    let observed = [
        walk::contains_at_depth(&metadata, array_type, array_input, None, limit),
        walk::contains_at_depth(&metadata, array_type, array_input, targeted, limit),
        walk::contains_at_depth(&metadata, sequence_type, sequence_input, None, limit),
        walk::contains_at_depth(&metadata, sequence_type, sequence_input, targeted, limit),
    ];
    let expected = [
        Err(WalkError::NestingTooDeep),
        Err(WalkError::NestingTooDeep),
        Err(WalkError::NestingTooDeep),
        Err(WalkError::NestingTooDeep),
    ];
    assert_eq!(observed, expected);
}

#[test]
fn proof_producer_static_zero_dag_preserves_complete_proof_bytes() {
    let ladders = [4_usize, 6, 8]
        .into_iter()
        .flat_map(|levels| [(levels, Rung::Doubling), (levels, Rung::Array)]);
    // reason: the oracle table lists the six ladders in this order.
    for (oracle, (levels, form)) in ADDRESS_LADDERS.iter().zip(ladders) {
        let mut definitions = Vec::new();
        for index in 0..levels {
            definitions.push(rung(proof_support::added(proof_support::sum(index, 1)), form));
        }
        definitions.push(vec![TUPLE, 0]);
        let added_bytes = proof_support::with_named_types(&definitions, None);
        let root = proof_support::added_id(0);
        let address = with_address(&added_bytes, root);
        let mut work = proof_support::workspace(&address.bytes);
        let metadata = proof_support::open(&address.bytes, &mut work);
        let header = metadata.extrinsic().unwrap().header;
        assert_eq!(header.address_ty, root);
        assert_eq!(header.signature_ty, address.signature);
        assert!(address.signature.get() < proof_support::added(0));
        assert_eq!(metadata.zero_sized_at_depth(root, Depth::ROOT), Ok(true));
        assert_eq!(leaves_of(&metadata, address.signature), 9);
        check_address_proof(&metadata, oracle);
    }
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

/// Generates the pinned transaction's proof against `metadata`, opens it and checks it against
/// `oracle`.
fn check_address_proof(metadata: &Metadata<'_>, oracle: &AddressProof) {
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    let call = proof_support::field(&row, "call");
    let extension = proof_support::field(&row, "extension");
    let implicit = proof_support::field(&row, "implicit");
    let expected_digest = proof_support::metadata_hash(metadata);
    assert_eq!(implicit[proof_support::difference(implicit.len(), 33)], 1);
    let bound = proof_support::with_digest(&implicit, &expected_digest);
    let parts = TransactionParts { call: &call, extension: &extension, implicit: &bound };
    let generated = proof_support::transaction_proof(metadata, &parts);
    assert_eq!(generated.digest, expected_digest);
    let mut proof_work = vec![0_u8; Transaction::workspace_len(&generated.proof).unwrap()];
    let retained =
        Transaction::open(&generated.proof, &call, &extension, &bound, &mut proof_work).unwrap();
    assert_eq!(*retained.parts().view().digest(), generated.digest);
    assert_eq!(retained.call(), call.as_slice());
    assert_eq!(generated.scratch, oracle.scratch);
    assert_eq!(generated.proof.len(), oracle.size);
    assert_eq!(sha256(&generated.proof), proof_support::hex32(oracle.sha));
    assert_eq!(generated.digest, proof_support::hex32(oracle.digest));
}

/// Returns `bytes` with its extrinsic address type replaced by `address`.
fn with_address(bytes: &[u8], address: TypeId) -> Addressed {
    let mut work = proof_support::workspace(bytes);
    let metadata = proof_support::open(bytes, &mut work);
    let header = metadata.extrinsic().unwrap().header;
    let at = proof_support::sum(
        builder::offset_of(bytes, header.supported_versions),
        header.supported_versions.len(),
    );
    let old = builder::compact_of(header.address_ty.get()).len();
    let mut output = Vec::from(&bytes[..at]);
    output.extend(builder::compact_of(address.get()));
    output.extend_from_slice(&bytes[proof_support::sum(at, old)..]);
    Addressed { bytes: output, signature: header.signature_ty }
}

#[test]
fn proof_static_membership_preserves_indexed_joins_and_array_boundaries() {
    for levels in [4_usize, 6, 8] {
        for form in [Form::Doubling, Form::Array, Form::Indexed, Form::Bounded] {
            check_membership(levels, form);
        }
    }
}

/// Checks the static membership of the terminal of a membership ladder of `levels` rungs.
fn check_membership(levels: usize, form: Form) {
    let mut definitions = Vec::new();
    for index in 0..levels {
        definitions.push(form_rung(index, form));
    }
    definitions.push(if form == Form::Bounded { Vec::from(U8) } else { vec![TUPLE, 0] });
    let bytes = proof_support::with_named_types(&definitions, None);
    let mut work = proof_support::workspace(&bytes);
    let metadata = proof_support::open(&bytes, &mut work);
    let root = proof_support::added_id(0);
    let terminal = proof_support::added_id(levels);
    let absent = metadata.extrinsic().unwrap().header.signature_ty;
    assert_eq!(metadata.zero_sized_at_depth(root, Depth::ROOT), Ok(true));
    let skipped = match form {
        Form::Array => {
            assert_eq!(metadata.static_contains(root, terminal, Depth::ROOT), Ok(None));
            return;
        }
        Form::Doubling => 1_usize,
        Form::Indexed => 3,
        Form::Bounded => 0,
    };
    let row = proof_support::added_id(skipped);
    let height = u8::try_from(proof_support::difference(levels, skipped)).unwrap();
    let at = level(64_u8.checked_sub(height).unwrap());
    assert_eq!(metadata.static_contains(row, terminal, at), Ok(Some(true)));
    assert_eq!(metadata.static_contains(row, absent, at), Ok(Some(false)));
    let deeper = level(65_u8.checked_sub(height).unwrap());
    assert_eq!(metadata.static_contains(row, terminal, deeper), Ok(None));
}

#[test]
fn proof_static_membership_preserves_target_cycle_and_depth_order() {
    for deep_first in [false, true] {
        let (first, second) = if deep_first { (2, 3) } else { (3, 2) };
        let definitions = [
            proof_support::array(0, proof_support::added(1)),
            proof_support::definition(
                &[TUPLE, 8],
                &[proof_support::added(first), proof_support::added(second)],
            ),
            proof_support::definition(&[TUPLE, 4], &[proof_support::added(4)]),
            Vec::from(U8),
            Vec::from(U16),
        ];
        let bytes = proof_support::with_named_types(&definitions, None);
        let mut work = proof_support::workspace(&bytes);
        let metadata = proof_support::open(&bytes, &mut work);
        let root = proof_support::added_id(0);
        let target = proof_support::added_id(3);
        let absent = metadata.extrinsic().unwrap().header.signature_ty;
        assert_eq!(metadata.static_contains(root, target, level(61)), Ok(Some(true)));
        assert_eq!(metadata.static_contains(root, target, level(62)), Ok(None));
        assert_eq!(metadata.static_contains(root, absent, level(63)), Ok(None));
        assert_eq!(metadata.static_contains(root, target, level(64)), Ok(None));
    }
    let definitions = [
        proof_support::array(0, proof_support::added(1)),
        proof_support::definition(&[SEQUENCE], &[proof_support::added(0)]),
    ];
    let bytes = proof_support::with_named_types(&definitions, None);
    let mut work = proof_support::workspace(&bytes);
    let metadata = proof_support::open(&bytes, &mut work);
    let absent = metadata.extrinsic().unwrap().header.signature_ty;
    assert_eq!(metadata.static_contains(proof_support::added_id(0), absent, Depth::ROOT), Ok(None));
}
