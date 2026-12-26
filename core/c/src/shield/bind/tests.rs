//! Tests of the Shield transaction init export over altered metadata and changed outer values,
//! checking the relationships required of metadata and reported at construction.

extern crate alloc;

mod proof_admission;

use alloc::vec::Vec;
use core::{mem, ops, ptr, slice};

use crypto::hash;
use metadata::decode::census;
use metadata::decode::open::Metadata;
use metadata::proof::wire::{self, ProofTypeDef};
use metadata::proof::{merkle, verify};
use metadata::registry::{TypeDef, TypeId};
use scale::compact;
use vectors::metadata_proof::{OuterCall, ProofInput};
use vectors::{shield, signing};

use super::*;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::H256;
use crate::metadata::tests::{self, Carrier};
use crate::metadata::{handle, open};
use crate::shield::seal::{self, ShieldProofInput};
use crate::shield::view;
use crate::subtensor::signing_transaction::tests::{Era, Header, Signing};

/// A measurement filled with marker bytes to detect unwanted writes.
pub(crate) const UNTOUCHED: ShieldTransactionMeasurement =
    ShieldTransactionMeasurement { workspace: 0xA5, final_extrinsic_max: 0x5A };

/// A word of marker bytes.
const MARKER_WORD: u64 = u64::from_le_bytes([signing_transaction::tests::MARKER; 8]);

/// The block number at which the state proof's key has expired.
const EXPIRED_AT: u32 = 8_973_664;

/// The era period of an inner transaction placed against the key's expiry.
const INNER_PERIOD: u64 = 4;

/// The index of the state proof node that holds the next key.
const KEY_NODE: usize = 6;

/// The ancestors of the key node, from its parent up to the root.
const KEY_ANCESTORS: [usize; 3] = [0, 8, 5];

/// The span of the state root in the header vector's header.
const STATE_ROOT_SPAN: ops::Range<usize> = 36..68;

/// The outer values of a Shield transaction, in buffers the fixture owns.
#[derive(Debug, Clone)]
pub(crate) struct OuterValues {
    /// The outer extension values.
    extension: Vec<u8>,
    /// The outer implicit values.
    implicit: Vec<u8>,
    /// The outer header.
    header: Vec<u8>,
    /// The state proof nodes.
    nodes: Vec<Vec<u8>>,
    /// The nodes, lent.
    slices: Vec<Slice>,
    /// The outer signer.
    account: AccountId32,
}

/// A Shield transaction in a workspace and scratch the fixture owns.
#[derive(Debug)]
pub(crate) struct Shielded {
    /// The workspace, in words for the handle's alignment.
    workspace: Vec<u64>,
    /// The scratch, in words.
    scratch: Vec<u64>,
    /// What init measured.
    measurement: ShieldTransactionMeasurement,
    /// The transaction.
    handle: Option<NonNull<ShieldTransaction>>,
}

/// The bytes of the workspace a refused init is given, more than any transaction here takes.
const ROOM_BYTES: usize = 1 << 16;

/// The proof `assert_init_refused` gives the inner transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProofForm {
    /// The generator's proof.
    Generated,
    /// The generator's proof with the `MevShield` variant's field named `call`.
    NamedField,
}

/// Mutations `expect_initialization` applies to the test vector's Shield transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mutation {
    /// The outer genesis hash.
    GenesisHash,
    /// The outer nonce.
    Nonce,
    /// The outer header placed after the key expires.
    ExpiredKey,
    /// The outer era's period.
    OuterPeriod,
    /// An inner proof that does not cover the outer call.
    OuterClosure,
    /// No state proof.
    MissingState,
    /// An empty state trie.
    AbsentState,
    /// An inner era that starts when the key expires.
    InnerBeforeKey,
    /// An inner era that ends after the key expires.
    InnerAfterKey,
    /// A key one byte short.
    KeyLength,
    /// A key with a coefficient out of range.
    KeyNoncanonical,
    /// An inner era born the block before the key expires.
    InnerKeyAtBirth,
    /// An inner era whose last block is the key's last.
    InnerKeyAtLastBlock,
}

impl OuterValues {
    /// The Shield vector's outer values for `account`, at the header vector's header.
    pub(crate) fn vector(account: &AccountId32) -> Self {
        let row = shield::TRANSACTION.rows().next().unwrap();
        let header_row = signing::TRANSACTION.rows().next().unwrap();
        Self {
            extension: signing_transaction::tests::field(&row, "outer_extension"),
            implicit: signing_transaction::tests::field(&row, "outer_implicit"),
            header: signing_transaction::tests::field(&header_row, "encoded_header"),
            nodes: row
                .get("state_proof_nodes")
                .unwrap()
                .items()
                .map(signing_transaction::tests::bytes_of_cell)
                .collect(),
            slices: Vec::new(),
            account: *account,
        }
    }

    /// The outer extension values.
    pub(crate) fn extension(&self) -> &[u8] {
        &self.extension
    }

    /// The extension and implicit values, as the inner proof covers them.
    pub(crate) fn values(&self) -> [Vec<u8>; 2] {
        [self.extension.clone(), self.implicit.clone()]
    }

    /// The carrier init reads, over the fixture's buffers.
    pub(crate) fn carrier(&mut self) -> ShieldOuterTransactionInput {
        self.slices =
            self.nodes.iter().map(|node| signing_transaction::tests::lent(node)).collect();
        ShieldOuterTransactionInput {
            extension: signing_transaction::tests::lent(&self.extension),
            implicit: signing_transaction::tests::lent(&self.implicit),
            encoded_header: signing_transaction::tests::lent(&self.header),
            state_proof_nodes: SliceSlice { ptr: self.slices.as_ptr(), len: self.slices.len() },
            account: self.account,
        }
    }

    /// Places the outer header at block `number` and puts its hash in the implicit era value.
    fn at_block(&mut self, number: u32) {
        let compact_number = number.checked_mul(4).unwrap() | 2;
        *<&mut [u8; 4]>::try_from(&mut self.header[32..36]).unwrap() = compact_number.to_le_bytes();
        self.rehash();
    }

    /// Puts the outer header's hash in the implicit era value.
    fn rehash(&mut self) {
        let mut block_hash = [0_u8; 32];
        hash::blake2_256(&self.header, &mut block_hash);
        *<&mut [u8; 32]>::try_from(&mut self.implicit[signing_transaction::tests::ERA_SPAN])
            .unwrap() = block_hash;
    }

    /// Replaces the key node with `changed`, rehashes its ancestors, the state root and the
    /// header.
    fn replace_key_node(&mut self, changed: Vec<u8>) {
        let mut previous = self.nodes[KEY_NODE].clone();
        let mut replacement = changed;
        self.nodes[KEY_NODE] = replacement.clone();
        for index in KEY_ANCESTORS {
            let parent = self.nodes[index].clone();
            let mut previous_hash = [0_u8; 32];
            hash::blake2_256(&previous, &mut previous_hash);
            let at = position(&parent, &previous_hash).unwrap();
            assert_eq!(last_position(&parent, &previous_hash), Some(at));
            let mut parent_changed = parent.clone();
            let mut replacement_hash = [0_u8; 32];
            hash::blake2_256(&replacement, &mut replacement_hash);
            let end = at.checked_add(32).unwrap();
            *<&mut [u8; 32]>::try_from(&mut parent_changed[at..end]).unwrap() = replacement_hash;
            self.nodes[index] = parent_changed.clone();
            previous = parent;
            replacement = parent_changed;
        }
        self.root_and_rehash(&replacement);
    }

    /// Puts the hash of `root_node` in the header's state root, and the header's hash in the
    /// implicit era value.
    fn root_and_rehash(&mut self, root_node: &[u8]) {
        let mut root = [0_u8; 32];
        hash::blake2_256(root_node, &mut root);
        *<&mut [u8; 32]>::try_from(&mut self.header[STATE_ROOT_SPAN]).unwrap() = root;
        self.rehash();
    }

    /// The vector's values changed by `mutation`.
    fn mutated(mutation: Mutation) -> Self {
        let mut outer = Self::vector(&signing_transaction::tests::ZERO_ACCOUNT);
        match mutation {
            Mutation::GenesisHash => outer.implicit[8] ^= 1,
            Mutation::Nonce => outer.extension[2] ^= 4,
            Mutation::ExpiredKey => outer.at_block(EXPIRED_AT),
            Mutation::OuterPeriod => {
                outer.extension[0] = 0x83;
                outer.extension[1] = 0;
            }
            Mutation::KeyLength => {
                let original = outer.nodes[KEY_NODE].clone();
                let mut key = Vec::from(&original[2..]);
                key.push(0);
                let mut encoded = alloc::vec![0_u8; original.len().checked_add(1).unwrap()];
                let length = u128::try_from(key.len()).unwrap();
                let prefix = compact::encode_into(length, &mut encoded).unwrap();
                encoded.truncate(prefix);
                encoded.extend_from_slice(&key);
                assert_eq!(encoded.len(), original.len().checked_add(1).unwrap());
                outer.replace_key_node(encoded);
            }
            Mutation::KeyNoncanonical => {
                let mut encoded = outer.nodes[KEY_NODE].clone();
                encoded[2] = 0xFF;
                encoded[3] |= 0x0F;
                outer.replace_key_node(encoded);
            }
            Mutation::MissingState => outer.nodes.clear(),
            Mutation::AbsentState => {
                outer.nodes = alloc::vec![alloc::vec![0]];
                outer.root_and_rehash(&[0]);
            }
            Mutation::OuterClosure
            | Mutation::InnerBeforeKey
            | Mutation::InnerAfterKey
            | Mutation::InnerKeyAtBirth
            | Mutation::InnerKeyAtLastBlock => {}
        }
        outer
    }
}

impl Shielded {
    /// Measures and binds a Shield transaction over `inner` with `outer`, and checks that a
    /// workspace one byte short is refused first.
    pub(crate) fn bound(inner: &Signing, outer: &mut OuterValues) -> Self {
        let carrier = outer.carrier();
        let mut measurement = UNTOUCHED;
        let measured = init(inner, &carrier, NO_SCRATCH, NO_WORKSPACE, &mut measurement, None);
        assert_eq!(measured, Status::InsufficientWorkspace);
        let mut fixture = Self {
            workspace: alloc::vec![MARKER_WORD; measurement.workspace.div_ceil(8)],
            scratch: alloc::vec![MARKER_WORD; crate::shield::SHIELD_SCRATCH_BYTES / 8],
            measurement,
            handle: None,
        };
        let short_len = measurement.workspace.checked_sub(1).unwrap();
        let short = MutSlice { ptr: fixture.workspace.as_mut_ptr().cast(), len: short_len };
        let mut short_measurement = UNTOUCHED;
        let mut short_out = None;
        let scratch = fixture.scratch();
        let refused =
            init(inner, &carrier, scratch, short, &mut short_measurement, Some(&mut short_out));
        assert_eq!(refused, Status::InsufficientWorkspace);
        assert_eq!(short_measurement, measurement);
        assert!(short_out.is_none());
        let room = fixture.room();
        let mut output = None;
        let bound =
            init(inner, &carrier, scratch, room, &mut fixture.measurement, Some(&mut output));
        assert_eq!(bound, Status::Ok);
        assert_eq!(fixture.measurement, measurement);
        assert_eq!(
            output.map(NonNull::addr),
            NonNull::new(fixture.workspace.as_mut_ptr()).map(NonNull::addr)
        );
        fixture.handle = output;
        fixture
    }

    /// The scratch init and encrypt borrow.
    pub(crate) fn scratch(&mut self) -> Scratch {
        Scratch { ptr: self.scratch.as_mut_ptr().cast(), len: crate::shield::SHIELD_SCRATCH_BYTES }
    }

    /// The workspace, the measured length of it.
    pub(crate) fn room(&mut self) -> MutSlice {
        MutSlice { ptr: self.workspace.as_mut_ptr().cast(), len: self.measurement.workspace }
    }

    /// The transaction.
    pub(crate) const fn handle(&self) -> Option<NonNull<ShieldTransaction>> {
        self.handle
    }

    /// What init measured.
    pub(crate) const fn measurement(&self) -> ShieldTransactionMeasurement {
        self.measurement
    }

    /// The workspace.
    pub(crate) fn workspace(&self) -> &[u64] {
        &self.workspace
    }

    /// The scratch words.
    pub(crate) fn scratch_words(&self) -> &[u64] {
        &self.scratch
    }

    /// The scratch words, to fill or lend.
    pub(crate) fn scratch_words_mut(&mut self) -> &mut [u64] {
        &mut self.scratch
    }
}

/// No scratch.
pub(crate) const NO_SCRATCH: Scratch = Scratch { ptr: ptr::null_mut(), len: 0 };

/// No workspace.
pub(crate) const NO_WORKSPACE: MutSlice = MutSlice { ptr: ptr::null_mut(), len: 0 };

/// Calls the init export over `inner` and `outer`, measuring only when `out` is `None`.
pub(crate) fn init(
    inner: &Signing,
    outer: &ShieldOuterTransactionInput,
    scratch: Scratch,
    workspace: MutSlice,
    measurement: &mut ShieldTransactionMeasurement,
    output: Option<&mut Option<NonNull<ShieldTransaction>>>,
) -> Status {
    // SAFETY: every buffer outlives the call.
    unsafe {
        bittensor_metal_shield_transaction_init(
            inner.handle(),
            Some(NonNull::from(outer)),
            scratch,
            workspace,
            Some(NonNull::from(measurement)),
            output.map(NonNull::from),
        )
    }
}

/// The inner fixture of the proof vector's call over `metadata_bytes` inside a Shield
/// transaction with `outer`'s values, bound for `account`.
pub(crate) fn inner_of(
    metadata_bytes: &[u8],
    account: &AccountId32,
    era: Era,
    outer: &OuterValues,
) -> Signing {
    let values = outer.values();
    let prepared = Signing::prepared(
        metadata_bytes,
        &signing_transaction::tests::current_call(),
        &[],
        era,
        Some(&values),
    );
    prepared.bound_to(account).unwrap()
}

/// Whether the signing transaction of `inner` is held by no Shield transaction.
pub(crate) fn signing_available(inner: &Signing) -> bool {
    // SAFETY: the signing transaction's init wrote the handle, and its workspace outlives the
    // call.
    let (signing, _) =
        unsafe { signing_transaction::admit_signing(inner.handle(), [], []) }.unwrap();
    signing.is_available()
}

/// The position of the first occurrence of `needle` in `haystack`.
fn position<const N: usize>(haystack: &[u8], needle: &[u8; N]) -> Option<usize> {
    haystack.array_windows::<N>().position(|window| window == needle)
}

/// The position of the last occurrence of `needle` in `haystack`.
fn last_position<const N: usize>(haystack: &[u8], needle: &[u8; N]) -> Option<usize> {
    haystack.array_windows::<N>().rposition(|window| window == needle)
}

/// The number of occurrences of `needle` in `haystack`.
fn occurrences<const N: usize>(haystack: &[u8], needle: &[u8; N]) -> usize {
    haystack.array_windows::<N>().filter(|window| *window == needle).count()
}

/// A workspace that holds the metadata handle of `bytes`, which outlive it.
fn opened(bytes: &[u8]) -> Vec<u64> {
    let total =
        census::workspace_len(bytes).unwrap().checked_add(handle::METADATA_HANDLE_BYTES).unwrap();
    let mut workspace = signing_transaction::tests::words(total);
    let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: total };
    let (mut required, mut handle) = (0_usize, None);
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        open::bittensor_metal_metadata_init(
            signing_transaction::tests::lent(bytes),
            room,
            Some(NonNull::from(&mut required)),
            Some(NonNull::from(&mut handle)),
        )
    };
    assert_eq!(status, Status::Ok);
    workspace
}

/// The metadata of `bytes`, opened in `work`.
fn metadata_of<'bytes>(bytes: &'bytes [u8], work: &'bytes mut Vec<u8>) -> Metadata<'bytes> {
    *work = alloc::vec![0_u8; census::workspace_len(bytes).unwrap()];
    Metadata::init(bytes, work).unwrap()
}

/// The type of the only field of the variant `name` of the enum `ty`.
fn variant_field(metadata: &Metadata<'_>, ty: TypeId, name: &[u8]) -> TypeId {
    let variant = metadata.variant_by_name(ty, name).unwrap().unwrap();
    variant.fields.iter().next().unwrap().unwrap().ty
}

/// The pinned metadata with `submit_encrypted`'s `BoundedVec` replaced by a direct sequence of
/// its element type.
fn direct_sequence() -> Vec<u8> {
    let mut work = Vec::new();
    let metadata = metadata_of(vectors::metadata::SUBTENSOR_SPEC452_V16, &mut work);
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    let pallet_call = variant_field(&metadata, call_ty, b"MevShield");
    let bounded_ty = variant_field(&metadata, pallet_call, b"submit_encrypted");
    let TypeDef::Composite(bounded) = metadata.resolve(bounded_ty).unwrap().type_def else {
        panic!("BoundedVec is a composite");
    };
    let inner_ty = bounded.iter().next().unwrap().unwrap().ty;
    let TypeDef::Sequence(item) = metadata.resolve(inner_ty).unwrap().type_def else {
        panic!("the BoundedVec holds a sequence");
    };
    let fields_at = bounded
        .bytes()
        .as_ptr()
        .addr()
        .checked_sub(vectors::metadata::SUBTENSOR_SPEC452_V16.as_ptr().addr())
        .unwrap();
    let start = fields_at.checked_sub(2).unwrap();
    let end = fields_at.checked_add(bounded.bytes().len()).unwrap();
    assert_eq!(vectors::metadata::SUBTENSOR_SPEC452_V16[start..fields_at], [0, 4]);
    let mut sequence = alloc::vec![2_u8; 6];
    let written = compact::encode_into(u128::from(item.get()), &mut sequence[1..]).unwrap();
    sequence.truncate(written.checked_add(1).unwrap());
    [
        &vectors::metadata::SUBTENSOR_SPEC452_V16[..start],
        &sequence,
        &vectors::metadata::SUBTENSOR_SPEC452_V16[end..],
    ]
    .concat()
}

/// `proof` with the `MevShield` variant's field named `call`, and the digest it rebuilds.
fn named_field(proof: &[u8]) -> (Vec<u8>, [u8; 32]) {
    let decoded = wire::decode(proof).unwrap();
    let mut offset = None;
    for leaf in decoded.leaves.iter() {
        let leaf = leaf.unwrap();
        let ProofTypeDef::Enumeration(variant) = leaf.type_def else { continue };
        if variant.name != b"MevShield" {
            continue;
        }
        assert_eq!(offset, None);
        offset = Some(variant.fields.bytes().as_ptr().addr().checked_sub(proof.as_ptr().addr()));
    }
    let at = offset.unwrap().unwrap();
    assert_eq!(proof[at], 0);
    let after = at.checked_add(1).unwrap();
    let named = [&proof[..at], &[1, 16, b'c', b'a', b'l', b'l'], &proof[after..]].concat();
    let measurement = verify::measure(&named).unwrap();
    let mut scratch = alloc::vec![0_u8; measurement.scratch_size];
    let digest = *verify::verified_view(&measurement, &mut scratch).unwrap().digest();
    (named, digest)
}

/// Puts `digest` in the last 32 bytes of `implicit`.
fn put_digest(implicit: &mut [u8], digest: &[u8; 32]) {
    let at = implicit.len().checked_sub(32).unwrap();
    *<&mut [u8; 32]>::try_from(&mut implicit[at..]).unwrap() = *digest;
}

/// Checks that the Shield proof export refuses `metadata_bytes` with
/// `RuntimeMetadataMismatch` and leaves every output.
fn assert_proof_refused(metadata_bytes: &[u8]) {
    let workspace = opened(metadata_bytes);
    let handle = NonNull::new(workspace.as_ptr().cast_mut().cast::<handle::Metadata>());
    let empty = Slice { ptr: ptr::null(), len: 0 };
    let (mut scratch_required, mut written, mut digest) = (0x5A_usize, 0xA5_usize, [0xCC_u8; 32]);
    let proof_input = ShieldProofInput {
        call: empty,
        extension: empty,
        implicit: empty,
        outer_extension: empty,
        outer_implicit: empty,
        decimals: signing_transaction::tests::DECIMALS,
        token_symbol: signing_transaction::tests::lent(b"TAO"),
    };
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        seal::bittensor_metal_shield_proof_encode(
            handle,
            Some(NonNull::from(&proof_input)),
            NO_SCRATCH,
            Some(NonNull::from(&mut scratch_required)),
            NO_WORKSPACE,
            Some(NonNull::from(&mut written)),
            Some(NonNull::from(&mut digest)),
        )
    };
    assert_eq!(status, Status::RuntimeMetadataMismatch);
    assert_eq!((scratch_required, written, digest), (0x5A, 0xA5, [0xCC; 32]));
}

/// Checks that init refuses a Shield transaction over `metadata_bytes`, whose proof covers the
/// `MevShield` call it finds by name, with `RuntimeMetadataMismatch`, and leaves every output.
fn assert_init_refused(metadata_bytes: &[u8], form: ProofForm) {
    let mut work = Vec::new();
    let metadata = metadata_of(metadata_bytes, &mut work);
    let encoding = metadata.call_encoding(b"MevShield", b"submit_encrypted").unwrap().unwrap();
    let call = alloc::vec![encoding.pallet_index, encoding.call_index, 0];
    let row = signing::TRANSACTION.rows().next().unwrap();
    let extension = signing_transaction::tests::field(&row, "extension");
    let mut implicit = signing_transaction::tests::field(&row, "implicit");
    let mut outer = OuterValues::vector(&signing_transaction::tests::ZERO_ACCOUNT);
    let additional = OuterCall {
        call: [encoding.pallet_index, encoding.call_index],
        extension: &outer.extension,
        implicit: &outer.implicit,
    };
    let (mut proof, mut digest) = tests::recorded_proof(&ProofInput {
        metadata: metadata_bytes,
        root: None,
        value: &call,
        extension: &extension,
        implicit: &implicit,
        outer: Some(additional),
        decimals: signing_transaction::tests::DECIMALS,
        token_symbol: b"TAO",
    });
    if form == ProofForm::NamedField {
        (proof, digest) = named_field(&proof);
    }
    put_digest(&mut implicit, &digest);
    put_digest(&mut outer.implicit, &digest);
    let inner = Signing::proved([proof, call, extension, implicit], Header::vector(), &[])
        .bound_to(&signing_transaction::tests::ZERO_ACCOUNT)
        .unwrap();
    assert_eq!(refused_init(&inner, &mut outer), Status::RuntimeMetadataMismatch);
    assert!(!inner.proven().available());
}

/// The status of an init over `inner` and `outer` with room for any transaction, which fails
/// and leaves every output and the signing transaction available.
fn refused_init(inner: &Signing, outer: &mut OuterValues) -> Status {
    let carrier = outer.carrier();
    let mut workspace = signing_transaction::tests::words(ROOM_BYTES);
    let mut scratch = alloc::vec![MARKER_WORD; crate::shield::SHIELD_SCRATCH_BYTES / 8];
    let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: ROOM_BYTES };
    let scratch_slice =
        Scratch { ptr: scratch.as_mut_ptr().cast(), len: crate::shield::SHIELD_SCRATCH_BYTES };
    let mut measurement = UNTOUCHED;
    let mut output = None;
    let status = init(inner, &carrier, scratch_slice, room, &mut measurement, Some(&mut output));
    assert!(output.is_none());
    assert_eq!(measurement, UNTOUCHED);
    assert!(signing_available(inner));
    status
}

/// The inner transaction `expect_initialization` binds for `mutation`: one whose proof does not
/// cover the outer call, one whose era is placed against the key's expiry, or the vector's.
fn inner_for(mutation: Mutation, outer: &OuterValues) -> Signing {
    let row = shield::TRANSACTION.rows().next().unwrap();
    let expires_at =
        u32::try_from(row.get("next_key_expires_at").unwrap().parse_unsigned().unwrap()).unwrap();
    let before_expiry = match mutation {
        Mutation::OuterClosure => {
            return Signing::of(
                vectors::metadata::SUBTENSOR_SPEC452_V16,
                &signing_transaction::tests::ZERO_ACCOUNT,
                &signing_transaction::tests::current_call(),
                &[],
                Era::Mortal,
            )
            .unwrap();
        }
        Mutation::InnerBeforeKey => 0,
        Mutation::InnerAfterKey => 5,
        Mutation::InnerKeyAtBirth => 1,
        Mutation::InnerKeyAtLastBlock => 4,
        Mutation::GenesisHash
        | Mutation::Nonce
        | Mutation::ExpiredKey
        | Mutation::OuterPeriod
        | Mutation::MissingState
        | Mutation::AbsentState
        | Mutation::KeyLength
        | Mutation::KeyNoncanonical => {
            return inner_of(
                vectors::metadata::SUBTENSOR_SPEC452_V16,
                &signing_transaction::tests::ZERO_ACCOUNT,
                Era::Mortal,
                outer,
            );
        }
    };
    let number = expires_at.checked_sub(before_expiry).unwrap();
    signing_transaction::tests::shield_fixture(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &signing_transaction::tests::current_call(),
        &outer.values(),
        number,
        INNER_PERIOD,
    )
    .bound_to(&signing_transaction::tests::ZERO_ACCOUNT)
    .unwrap()
}

/// Checks that init over the vector's Shield transaction changed by `mutation` returns
/// `expected`: a failure leaves every output and the signing transaction available; a success
/// holds it.
fn expect_initialization(mutation: Mutation, expected: Status) {
    let mut outer = OuterValues::mutated(mutation);
    let signing = inner_for(mutation, &outer);
    let carrier = outer.carrier();
    let mut measured = UNTOUCHED;
    let measuring = init(&signing, &carrier, NO_SCRATCH, NO_WORKSPACE, &mut measured, None);
    assert_eq!(measuring, Status::InsufficientWorkspace, "{mutation:?}");
    let mut workspace = alloc::vec![MARKER_WORD; measured.workspace.div_ceil(8)];
    let mut scratch = signing_transaction::tests::words(crate::shield::SHIELD_SCRATCH_BYTES);
    let mut old_storage = [0x7D_u8; 8];
    let old = NonNull::new(old_storage.as_mut_ptr().cast::<ShieldTransaction>());
    let mut retained = old;
    let mut measurement = UNTOUCHED;
    let (message_status, message_before) = signing_transaction::tests::message_of(signing.handle());
    assert_eq!(message_status, Status::Ok);
    let proof_before = signing_transaction::tests::bytes_of(signing.proven().workspace());
    let signing_before = signing_transaction::tests::bytes_of(signing.workspace());
    let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: measured.workspace };
    let scratch_slice =
        Scratch { ptr: scratch.as_mut_ptr().cast(), len: crate::shield::SHIELD_SCRATCH_BYTES };
    let status =
        init(&signing, &carrier, scratch_slice, room, &mut measurement, Some(&mut retained));
    assert_eq!(status, expected, "{mutation:?}");
    assert_eq!(signing_transaction::tests::bytes_of(signing.proven().workspace()), proof_before);
    if expected == Status::Ok {
        assert!(!signing_available(&signing));
        assert!(retained.is_some() && retained != old);
        assert_eq!(measurement, measured);
        return;
    }
    assert!(signing_available(&signing));
    assert_eq!(signing_transaction::tests::bytes_of(signing.workspace()), signing_before);
    assert_eq!(retained, old);
    assert_eq!(old_storage, [0x7D; 8]);
    assert_eq!(measurement, UNTOUCHED);
    assert_eq!(
        signing_transaction::tests::message_of(signing.handle()),
        (Status::Ok, message_before)
    );
}

/// The status of the inner signing message export of `shield` into `out`, and what it left in
/// the length out-parameter, which holds `0xA5` before.
fn inner_message(shield: Option<NonNull<ShieldTransaction>>, output: &mut [u8]) -> (Status, usize) {
    let mut written = 0xA5_usize;
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        view::bittensor_metal_shield_transaction_inner_signing_message_encode(
            shield,
            MutSlice { ptr: output.as_mut_ptr(), len: output.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    (status, written)
}

#[test]
fn shield_requires_the_authenticated_runtime_call_and_pallet_call_relationship() {
    for (from, to) in [
        (&b"node_subtensor_runtime"[..], &b"node_subtensor_runtimx"[..]),
        (b"pallet_shield", b"pallet_shielx"),
        (b"BoundedVec", b"BoundedVex"),
    ] {
        let changed = signing_transaction::tests::replaced(
            vectors::metadata::SUBTENSOR_SPEC452_V16,
            from,
            to,
        );
        assert_proof_refused(&changed);
        if from != b"node_subtensor_runtime" {
            assert_init_refused(&changed, ProofForm::Generated);
        }
    }
    let sequence = direct_sequence();
    assert_proof_refused(&sequence);
    assert_init_refused(&sequence, ProofForm::Generated);
    assert_init_refused(vectors::metadata::SUBTENSOR_SPEC452_V16, ProofForm::NamedField);
}

#[test]
fn shield_storage_interpretation_does_not_depend_on_uncommitted_metadata_declarations() {
    let mut changed = Vec::from(vectors::metadata::SUBTENSOR_SPEC452_V16);
    let mut work = Vec::new();
    let metadata = metadata_of(vectors::metadata::SUBTENSOR_SPEC452_V16, &mut work);
    for name in [&b"NextKey"[..], b"NextKeyExpiresAt"] {
        let entry = metadata.storage_entry_encoding(b"MevShield", name).unwrap().unwrap();
        let encoded = metadata.byte_slice(entry.key.name).unwrap();
        assert_eq!(encoded, name);
        changed[encoded
            .as_ptr()
            .addr()
            .checked_sub(vectors::metadata::SUBTENSOR_SPEC452_V16.as_ptr().addr())
            .unwrap()] = b'X';
    }
    let mut outer = OuterValues::vector(&signing_transaction::tests::ZERO_ACCOUNT);
    let inner = inner_of(&changed, &signing_transaction::tests::ZERO_ACCOUNT, Era::Mortal, &outer);
    let expected =
        signing_transaction::tests::field(&signing::TRANSACTION.rows().next().unwrap(), "implicit");
    let implicit = &inner.proven().values()[3];
    assert_eq!(
        implicit[implicit.len().checked_sub(32).unwrap()..],
        expected[expected.len().checked_sub(32).unwrap()..]
    );
    let shield = Shielded::bound(&inner, &mut outer);
    let row = shield::TRANSACTION.rows().next().unwrap();
    let encoded_key = signing_transaction::tests::field(&row, "encoded_next_key");
    let mut key = Slice { ptr: ptr::null(), len: 0 };
    // SAFETY: the transaction's buffers outlive the call.
    let key_status = unsafe {
        view::bittensor_metal_shield_transaction_next_key(
            shield.handle,
            Some(NonNull::from(&mut key)),
        )
    };
    assert_eq!(key_status, Status::Ok);
    // SAFETY: the key lies in the workspace, which outlives the read.
    let key_bytes = unsafe { slice::from_raw_parts(key.ptr, key.len) };
    assert_eq!(key_bytes, &encoded_key[2..]);
    let mut expires_at = 0_u64;
    // SAFETY: as above.
    let expiry_status = unsafe {
        view::bittensor_metal_shield_transaction_next_key_expires_at(
            shield.handle,
            Some(NonNull::from(&mut expires_at)),
        )
    };
    assert_eq!(expiry_status, Status::Ok);
    let expected_expiry = row.get("next_key_expires_at").unwrap().parse_unsigned().unwrap();
    assert_eq!(u128::from(expires_at), expected_expiry);
}

#[test]
fn shield_requires_the_authenticated_check_nonce_schema() {
    let nonce_field = b"\x00\xe5\x01\x01\x20T::Nonce";
    let balance_field = b"\x00\x75\x02\x01\x30BalanceOf<T>";
    let path = signing_transaction::tests::replaced(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        b"check_nonce",
        b"check_noncx",
    );
    assert_eq!(occurrences(vectors::metadata::SUBTENSOR_SPEC452_V16, nonce_field), 1);
    assert_eq!(occurrences(vectors::metadata::SUBTENSOR_SPEC452_V16, balance_field), 1);
    let mut primitive = Vec::from(vectors::metadata::SUBTENSOR_SPEC452_V16);
    let at = position(vectors::metadata::SUBTENSOR_SPEC452_V16, nonce_field)
        .unwrap()
        .checked_add(1)
        .unwrap();
    let type_id = <[u8; 2]>::try_from(&balance_field[1..3]).unwrap();
    *<&mut [u8; 2]>::try_from(&mut primitive[at..at.checked_add(2).unwrap()]).unwrap() = type_id;
    for changed in [path, primitive] {
        let mut work = Vec::new();
        let metadata = metadata_of(&changed, &mut work);
        let tree = merkle::measure_tree(&metadata).unwrap();
        let mut scratch = alloc::vec![0_u8; tree.scratch];
        let digest = merkle::metadata_hash(
            &metadata,
            signing_transaction::tests::DECIMALS,
            b"TAO",
            &mut scratch,
        )
        .unwrap();
        let mut outer = OuterValues::vector(&signing_transaction::tests::ZERO_ACCOUNT);
        put_digest(&mut outer.implicit, &digest);
        let inner =
            inner_of(&changed, &signing_transaction::tests::ZERO_ACCOUNT, Era::Mortal, &outer);
        let implicit = &inner.proven().values()[3];
        assert_eq!(implicit[implicit.len().checked_sub(32).unwrap()..], digest[..]);
        assert_eq!(refused_init(&inner, &mut outer), Status::RuntimeMetadataMismatch);
    }
}

#[test]
fn shield_reports_each_retained_transaction_relationship_at_construction() {
    let cases = [
        (Mutation::MissingState, Status::MetadataMalformed),
        (Mutation::AbsentState, Status::MetadataStorageAbsent),
        (Mutation::OuterClosure, Status::MetadataProofIncomplete),
        (Mutation::GenesisHash, Status::SubtensorGenesisHashMismatch),
        (Mutation::Nonce, Status::ShieldNonceMismatch),
        (Mutation::ExpiredKey, Status::ShieldKeyExpired),
        (Mutation::OuterPeriod, Status::ShieldValidityMismatch),
        (Mutation::InnerBeforeKey, Status::ShieldValidityMismatch),
        (Mutation::InnerAfterKey, Status::ShieldValidityMismatch),
        (Mutation::KeyLength, Status::ShieldInvalidKey),
        (Mutation::KeyNoncanonical, Status::ShieldInvalidKey),
        (Mutation::InnerKeyAtBirth, Status::Ok),
        (Mutation::InnerKeyAtLastBlock, Status::Ok),
    ];
    for (mutation, expected) in cases {
        expect_initialization(mutation, expected);
    }
}

/// A read-only Shield export with one output destination.
type ReadView<T> =
    unsafe extern "C" fn(Option<NonNull<ShieldTransaction>>, Option<NonNull<T>>) -> Status;

/// Checks both null arguments and a destination inside the transaction's workspace.
fn check_view_boundaries<T>(shield: &Shielded, label: &str, read: ReadView<T>) {
    let mut output = Carrier::of::<T>(signing_transaction::tests::MARKER);
    let workspace = signing_transaction::tests::bytes_of(&shield.workspace);
    let cases = [
        ("null transaction", None, output.as_ptr(), Status::InvalidArgument),
        ("null output", shield.handle, None, Status::InvalidArgument),
        (
            "output in workspace",
            shield.handle,
            shield.handle.map(NonNull::cast),
            Status::OverlappingRanges,
        ),
    ];
    for (case, carrier, destination, expected) in cases {
        // SAFETY: the live handle is unchanged. Each non-null destination holds a T and is
        // aligned. The workspace destination must be rejected before any write.
        let returned = unsafe { read(carrier, destination) };
        assert_eq!(returned, expected, "{label} {case}");
        assert!(
            output.bytes().iter().all(|&byte| byte == signing_transaction::tests::MARKER),
            "{label} {case}"
        );
        assert_eq!(
            signing_transaction::tests::bytes_of(&shield.workspace),
            workspace,
            "{label} {case}"
        );
    }
    // SAFETY: the live handle and its buffers are unchanged, and output holds a disjoint T.
    let admitted = unsafe { read(shield.handle, output.as_ptr()) };
    assert_eq!(admitted, Status::Ok, "{label} valid arguments");
}

/// Checks the read-only views that have only a transaction and one output.
fn check_shield_views(shield: &Shielded) {
    let accounts: [(&str, ReadView<AccountId32>); 2] = [
        ("inner account", view::bittensor_metal_shield_transaction_inner_account),
        ("outer account", view::bittensor_metal_shield_transaction_outer_account),
    ];
    let hashes: [(&str, ReadView<H256>); 4] = [
        ("block hash", view::bittensor_metal_shield_transaction_outer_block_hash),
        ("parent hash", view::bittensor_metal_shield_transaction_outer_parent_hash),
        ("state root", view::bittensor_metal_shield_transaction_outer_state_root),
        ("extrinsics root", view::bittensor_metal_shield_transaction_outer_extrinsics_root),
    ];
    let numbers: [(&str, ReadView<u64>); 4] = [
        ("number", view::bittensor_metal_shield_transaction_outer_number),
        ("period", view::bittensor_metal_shield_transaction_outer_period),
        ("death", view::bittensor_metal_shield_transaction_outer_death_exclusive),
        ("expiry", view::bittensor_metal_shield_transaction_next_key_expires_at),
    ];
    for (label, read) in accounts {
        check_view_boundaries(shield, label, read);
    }
    for (label, read) in hashes {
        check_view_boundaries(shield, label, read);
    }
    for (label, read) in numbers {
        check_view_boundaries(shield, label, read);
    }
    check_view_boundaries(
        shield,
        "outer call",
        view::bittensor_metal_shield_transaction_outer_call,
    );
    check_view_boundaries(
        shield,
        "outer header",
        view::bittensor_metal_shield_transaction_outer_encoded_header,
    );
    check_view_boundaries(shield, "next key", view::bittensor_metal_shield_transaction_next_key);
    check_view_boundaries(
        shield,
        "extension count",
        view::bittensor_metal_shield_transaction_outer_extension_count,
    );
}

#[test]
fn shield_rejects_moved_workspace_and_retains_its_live_input_spans() {
    let mut outer = OuterValues::vector(&signing_transaction::tests::ZERO_ACCOUNT);
    let inner = inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &signing_transaction::tests::ZERO_ACCOUNT,
        Era::Mortal,
        &outer,
    );
    let shield = Shielded::bound(&inner, &mut outer);
    check_shield_views(&shield);
    let mut expected = [signing_transaction::tests::MARKER; 256];
    let (status, expected_len) = inner_message(shield.handle, &mut expected);
    assert_eq!(status, Status::Ok);
    outer.nodes.clear();
    outer.slices.clear();
    let mut moved = shield.workspace.clone();
    let workspace_before = signing_transaction::tests::bytes_of(&shield.workspace);
    let mut output = [signing_transaction::tests::MARKER; 256];
    let moved_handle = NonNull::new(moved.as_mut_ptr().cast());
    assert_eq!(inner_message(moved_handle, &mut output), (Status::InvalidArgument, 0xA5));
    assert_eq!(output, [signing_transaction::tests::MARKER; 256]);
    assert_eq!(signing_transaction::tests::bytes_of(&shield.workspace), workspace_before);
    assert_eq!(signing_transaction::tests::bytes_of(&moved), workspace_before);
    for input in [&mut outer.extension, &mut outer.implicit, &mut outer.header] {
        let before = input.clone();
        assert_eq!(inner_message(shield.handle, input), (Status::OverlappingRanges, 0xA5));
        assert_eq!(*input, before);
    }
    let address = inner.handle().unwrap().addr().get();
    let stored = u64::try_from(address).unwrap();
    let own = inner.workspace().iter().position(|&word| word == stored).unwrap();
    let word = inner.handle().unwrap().as_ptr().cast::<u64>().wrapping_add(own);
    // SAFETY: the word is within the writable workspace and no reference to it is live.
    unsafe { word.write(stored ^ 1) };
    assert_eq!(inner_message(shield.handle, &mut output), (Status::InvalidArgument, 0xA5));
    assert_eq!(output, [signing_transaction::tests::MARKER; 256]);
    // SAFETY: as above.
    unsafe { word.write(stored) };
    assert_eq!(inner_message(shield.handle, &mut output), (Status::Ok, expected_len));
    assert_eq!(output[..expected_len], expected[..expected_len]);
}

#[test]
fn shield_init_rejects_proof_node_overlapping_scratch() {
    let mut outer = OuterValues::vector(&signing_transaction::tests::ZERO_ACCOUNT);
    let inner = inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &signing_transaction::tests::ZERO_ACCOUNT,
        Era::Mortal,
        &outer,
    );
    let mut measurement = UNTOUCHED;
    let base_carrier = outer.carrier();
    assert_eq!(
        init(&inner, &base_carrier, NO_SCRATCH, NO_WORKSPACE, &mut measurement, None),
        Status::InsufficientWorkspace
    );
    let mut workspace = signing_transaction::tests::words(measurement.workspace);
    let mut scratch = alloc::vec![MARKER_WORD; crate::shield::SHIELD_SCRATCH_BYTES / 8];
    let first_node = outer.nodes[0].clone();
    assert!(first_node.len() <= crate::shield::SHIELD_SCRATCH_BYTES);
    // SAFETY: `scratch` holds `SHIELD_SCRATCH_BYTES` bytes and is writable.
    let scratch_bytes = unsafe {
        slice::from_raw_parts_mut(
            scratch.as_mut_ptr().cast::<u8>(),
            crate::shield::SHIELD_SCRATCH_BYTES,
        )
    };
    for (slot, &byte) in scratch_bytes.iter_mut().zip(&first_node) {
        *slot = byte;
    }
    let scratch_before = scratch.clone();
    let workspace_before = workspace.clone();
    let mut slices: Vec<Slice> =
        outer.nodes.iter().map(|node| signing_transaction::tests::lent(node)).collect();
    slices[0] = Slice { ptr: scratch.as_ptr().cast(), len: first_node.len() };
    let mut carrier = outer.carrier();
    carrier.state_proof_nodes = SliceSlice { ptr: slices.as_ptr(), len: slices.len() };
    let scratch_slice =
        Scratch { ptr: scratch.as_mut_ptr().cast(), len: crate::shield::SHIELD_SCRATCH_BYTES };
    let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: measurement.workspace };
    let mut out_measurement = UNTOUCHED;
    let mut handle = None;
    let status =
        init(&inner, &carrier, scratch_slice, room, &mut out_measurement, Some(&mut handle));
    assert_eq!(status, Status::OverlappingRanges);
    assert!(handle.is_none());
    assert_eq!(out_measurement, UNTOUCHED);
    assert_eq!(scratch, scratch_before);
    assert_eq!(workspace, workspace_before);
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn shield_init_accepts_uninit_buffers_and_rejects_oversized_forged_handle() {
    let mut outer = OuterValues::vector(&signing_transaction::tests::ZERO_ACCOUNT);
    let inner = inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &signing_transaction::tests::ZERO_ACCOUNT,
        Era::Mortal,
        &outer,
    );
    let carrier = outer.carrier();
    let mut measurement = UNTOUCHED;
    assert_eq!(
        init(&inner, &carrier, NO_SCRATCH, NO_WORKSPACE, &mut measurement, None),
        Status::InsufficientWorkspace
    );
    let mut workspace =
        alloc::vec![mem::MaybeUninit::<u64>::uninit(); measurement.workspace.div_ceil(8)];
    let mut scratch =
        alloc::vec![mem::MaybeUninit::<u64>::uninit(); crate::shield::SHIELD_SCRATCH_BYTES / 8];
    let scratch_slice =
        Scratch { ptr: scratch.as_mut_ptr().cast(), len: crate::shield::SHIELD_SCRATCH_BYTES };
    let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: measurement.workspace };
    let mut handle = None;
    assert_eq!(
        init(&inner, &carrier, scratch_slice, room, &mut measurement, Some(&mut handle)),
        Status::Ok
    );
    assert!(handle.is_some());
    let mut message = [signing_transaction::tests::MARKER; 256];
    assert_eq!(inner_message(handle, &mut message).0, Status::Ok);
    let mut forged = alloc::vec![0_u64; measurement.workspace.div_ceil(8)];
    // SAFETY: `workspace` was initialized by `init` over `measurement.workspace` bytes.
    unsafe {
        ptr::copy_nonoverlapping(
            workspace.as_ptr().cast::<u8>(),
            forged.as_mut_ptr().cast::<u8>(),
            measurement.workspace,
        );
    }
    let forged_addr = forged.as_ptr().addr();
    // `address` is at offset 24 (word 3), `workspace_len` follows it immediately.
    let addr_ptr = forged.as_mut_ptr().wrapping_byte_add(24).cast::<usize>();
    // SAFETY: `forged` is 8-byte aligned and holds the full handle header.
    unsafe { addr_ptr.write(forged_addr) };
    // SAFETY: `workspace_len` immediately follows `address` inside the header.
    let len_ptr = unsafe { addr_ptr.add(1) };
    // SAFETY: `len_ptr` is aligned and writable within `forged`.
    unsafe { len_ptr.write(usize::MAX / 2 + 1) };
    let forged_handle = NonNull::new(forged.as_mut_ptr().cast());
    assert_eq!(inner_message(forged_handle, &mut message), (Status::InvalidArgument, 0xA5));
}

#[test]
fn shield_init_rejects_outer_inputs_overlapping_signing_workspace() {
    let mut outer = OuterValues::vector(&signing_transaction::tests::ZERO_ACCOUNT);
    let inner = inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &signing_transaction::tests::ZERO_ACCOUNT,
        Era::Immortal,
        &outer,
    );
    let signing_before = signing_transaction::tests::bytes_of(inner.workspace());
    let signing_base = inner.workspace().as_ptr().cast::<u8>();
    let mut carrier = outer.carrier();
    carrier.extension = Slice { ptr: signing_base, len: 16 };
    let mut measurement = UNTOUCHED;
    let mut output = None;
    let ext_overlap =
        init(&inner, &carrier, NO_SCRATCH, NO_WORKSPACE, &mut measurement, Some(&mut output));
    assert_eq!(ext_overlap, Status::OverlappingRanges);
    assert_eq!(measurement, UNTOUCHED);
    assert!(output.is_none());

    let carrier_in_signing =
        NonNull::new(inner.workspace().as_ptr().cast_mut().cast::<ShieldOuterTransactionInput>());
    // SAFETY: `carrier_in_signing` is 8-byte aligned and aliases the signing workspace.
    let carrier_overlap = unsafe {
        bittensor_metal_shield_transaction_init(
            inner.handle(),
            carrier_in_signing,
            NO_SCRATCH,
            NO_WORKSPACE,
            Some(NonNull::from(&mut measurement)),
            Some(NonNull::from(&mut output)),
        )
    };
    assert_eq!(carrier_overlap, Status::OverlappingRanges);
    assert_eq!(measurement, UNTOUCHED);
    assert!(output.is_none());
    assert!(signing_available(&inner));
    assert_eq!(signing_transaction::tests::bytes_of(inner.workspace()), signing_before);
}
