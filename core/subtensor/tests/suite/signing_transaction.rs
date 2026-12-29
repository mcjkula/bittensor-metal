//! End-to-end tests for Subtensor signing transactions: RFC-0078 mode checks, ordinary classical
//! signing, link-isolated Hashed v1 (`sr25519` and `Ed25519`), ML-DSA-65 (rotating and fixed),
//! Falcon-512 and Falcon-1024 (rotating and fixed), caller-trusted and trie-storage-proof-backed
//! authority verification, in-place encoding, `ExtrinsicCursor` round-trip decoding, and failure
//! atomicity regressions.

use core::ops::Range;

use bittensor_crypto::falcon::{
    KeygenScratch512, KeygenScratch1024, SecretKey512, SecretKey1024, SignScratch512,
    SignScratch1024, VerifyScratch512, VerifyScratch1024,
};
use bittensor_crypto::mldsa::{KeygenScratch, SignScratch, SigningKey, VerifyScratch};
use bittensor_crypto::{ed25519, hash, secp256k1, sr25519};
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::{ProofError, verify};
use bittensor_metadata::trie::{ProofIndex, TrieError, index_workspace_len, node};
use bittensor_runtime::cursor::{Decoder, ExtrinsicCursor, PartKind};
use bittensor_runtime::era::{self, Era};
use bittensor_runtime::extrinsic::{self, SigningScheme};
use bittensor_runtime::signed::in_place::Placed;
use bittensor_runtime::{sign, signed};
use bittensor_scale::{compact, sequence};
use bittensor_subtensor::authorization::falcon::{
    self, Falcon512Mode, Falcon1024Mode, FalconProfile, Sign512Request, Sign1024Request,
    SignerAddress512Ref, SignerAddress1024Ref,
};
use bittensor_subtensor::authorization::hashed::{self, HashedScheme};
use bittensor_subtensor::authorization::mldsa::{self, MlDsaProfile, SignRequest};
use bittensor_subtensor::authorization::pq_descriptor::{PqAuthority, PqDescriptor, PqProfile};
use bittensor_subtensor::authorization::{self, DerivedSeed, MasterSeed, Profile};
use bittensor_subtensor::signing_transaction::authority::{
    self, AuthorityError, HashedAuthority, PqAuthorityInput,
};
use bittensor_subtensor::signing_transaction::{
    self, EncodeError, InPlaceParts, ProfileEncodeError, SigningTransaction,
};
use bittensor_subtensor::storage_value;
use vectors::table::Row;
use vectors::{metadata_proof, signing};

/// Byte marker filling output buffers to verify failure atomicity.
const MARKER: u8 = 0xA5;

/// Secondary marker filling in-place staging buffers before failure checks.
const STAGING_MARKER: u8 = 0x5A;

/// Byte range of `CheckGenesis`'s implicit hash in the pinned vector's implicit values.
const GENESIS_SPAN: Range<usize> = 8..40;

/// Byte range of `CheckMortality`'s implicit block hash in the pinned vector's implicit values.
const ERA_SPAN: Range<usize> = 40..72;

/// Byte offset of `CheckMetadataHash`'s 32-byte `Some(digest)` in the pinned implicit values.
const METADATA_DIGEST_OFFSET: usize = 73;

/// Spec version carried by the pinned Subtensor metadata fixture.
const PINNED_SPEC_VERSION: u32 = subtensor_metadata::SPEC_VERSION;

/// Spec name carried by the pinned Subtensor metadata fixture.
const PINNED_SPEC_NAME: &[u8] = b"node-subtensor";

/// Maximum inline value length in `LayoutV1` tries.
const MAX_INLINE_VALUE: usize = 32;

/// `MultiAddress::Raw` variant index in pinned Subtensor metadata.
const RAW_ADDRESS_TAG: u8 = 2;

/// Optional extra key-value leaf placed beside `System::LastRuntimeUpgrade` in a test trie.
struct ExtraLeaf<'bytes> {
    /// Full storage key bytes.
    key: &'bytes [u8],
    /// Encoded storage value bytes.
    value: &'bytes [u8],
}

/// Copies `source` into `destination`, asserting identical lengths.
fn copy_exact(destination: &mut [u8], source: &[u8]) {
    assert_eq!(destination.len(), source.len());
    // reason: lengths are asserted identical above.
    for (slot, &byte) in destination.iter_mut().zip(source) {
        *slot = byte;
    }
}

/// Returns the parsed bytes of hex column `column` in `row`.
fn row_bytes(row: &Row, column: &str) -> Vec<u8> {
    let cell = row.get(column).unwrap();
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// Builds a `MasterSeed` initialized with `bytes`.
fn master_seed(bytes: &[u8; 32]) -> MasterSeed {
    let mut seed = MasterSeed::ZERO;
    seed.fill(bytes);
    seed
}

/// Complete mortal transaction fixture with an authentic RFC-0078 proof, block header, and
/// `LayoutV1` state proof nodes anchored at the header's state root.
struct MortalFixture {
    /// RFC-0078 metadata proof bytes.
    proof: Vec<u8>,
    /// Encoded call bytes.
    call: Vec<u8>,
    /// Encoded explicit transaction extensions.
    extension: Vec<u8>,
    /// Encoded implicit transaction extensions.
    implicit: Vec<u8>,
    /// Encoded Substrate block header whose state root matches `nodes`.
    header: Vec<u8>,
    /// Block number bound to the mortal era.
    block_number: u32,
    /// Period of the mortal era.
    period: u64,
    /// `LayoutV1` trie proof nodes proving `System::LastRuntimeUpgrade` and optional account data.
    nodes: Vec<Vec<u8>>,
}

impl MortalFixture {
    /// Builds a mortal fixture from the pinned Subtensor RFC-0078 proof, optionally binding an
    /// extra `HashedAccounts` storage leaf into the same trie root.
    fn pinned(extra_leaf: Option<&ExtraLeaf<'_>>) -> Self {
        let row = metadata_proof::RECORDED
            .rows()
            .find(|entry| {
                entry.get("kind").unwrap().as_str() == "transaction"
                    && entry.get("base").unwrap().as_str() == "pinned"
                    && entry.get("patches").unwrap().as_str().is_empty()
            })
            .unwrap();
        let proof = row_bytes(&row, "proof");
        let call = row_bytes(&row, "value");
        let extension = row_bytes(&row, "extension");
        let mut implicit = row_bytes(&row, "implicit");
        let (Era::Mortal(mortal), _) = era::decode(&extension).unwrap() else {
            panic!("recorded pinned transaction fixture must be mortal");
        };
        let block_number = u32::try_from(mortal.phase()).unwrap();
        let period = mortal.period();

        let (state_root, nodes) = build_state_trie(extra_leaf);
        let header = encode_header(block_number, &state_root);
        let mut block_hash = [0_u8; 32];
        hash::blake2_256_public(&header, &mut block_hash);
        copy_exact(&mut implicit[ERA_SPAN], &block_hash);

        Self { proof, call, extension, implicit, header, block_number, period, nodes }
    }

    /// Mutates the proof to rename `MultiAddress::Raw` to `Oth` and updates `CheckMetadataHash`
    /// so `Transaction::open` and `SigningTransaction::open` accept it without a `Raw` variant.
    fn without_raw_variant(mut self) -> Self {
        let at = self
            .proof
            .array_windows::<4>()
            .position(|window| window == b"\x0cRaw")
            .expect("pinned proof contains MultiAddress::Raw");
        copy_exact(&mut self.proof[at..at + 4], b"\x0cOth");
        let measurement = verify::measure(&self.proof).unwrap();
        let mut scratch = vec![0_u8; measurement.scratch_size];
        let view = verify::verified_view(&measurement, &mut scratch).unwrap();
        let digest = *view.digest();
        copy_exact(
            &mut self.implicit[METADATA_DIGEST_OFFSET..METADATA_DIGEST_OFFSET + 32],
            &digest,
        );
        self
    }

    /// Opens the RFC-0078 proof transaction into `workspace`.
    fn open_proof<'fixture>(
        &'fixture self,
        workspace: &'fixture mut Vec<u8>,
    ) -> Transaction<'fixture> {
        let len = Transaction::workspace_len(&self.proof).unwrap();
        workspace.resize(len, 0);
        Transaction::open(&self.proof, &self.call, &self.extension, &self.implicit, workspace)
            .unwrap()
    }

    /// Returns borrowed slices of the state proof nodes.
    fn node_slices(&self) -> Vec<&[u8]> {
        self.nodes.iter().map(Vec::as_slice).collect()
    }

    /// Opens a retained [`SigningTransaction`] bound to `account`.
    fn open_signing<'fixture>(
        &'fixture self,
        transaction: &'fixture Transaction<'fixture>,
        account: &[u8; 32],
    ) -> SigningTransaction<'fixture, 'fixture> {
        let slices = self.node_slices();
        let mut scratch = vec![0_u8; index_workspace_len(slices.len()).unwrap()];
        SigningTransaction::open(
            transaction,
            account,
            &self.header,
            slices.as_slice(),
            &mut scratch,
        )
        .unwrap()
    }
}

/// Encodes a canonical Substrate header with `number`, `state_root`, and an empty digest.
fn encode_header(number: u32, state_root: &[u8; 32]) -> Vec<u8> {
    let mut encoded = Vec::with_capacity(104);
    encoded.extend_from_slice(&[0x11_u8; 32]);
    let mut number_buffer = [0_u8; compact::MAX_ENCODED_BYTES];
    let number_len = compact::encode_into(u128::from(number), &mut number_buffer).unwrap();
    encoded.extend_from_slice(&number_buffer[..number_len]);
    encoded.extend_from_slice(state_root);
    encoded.extend_from_slice(&[0x22_u8; 32]);
    encoded.push(0);
    encoded
}

/// Encodes `System::LastRuntimeUpgrade` for the pinned runtime (`452`, `"node-subtensor"`).
fn encode_last_runtime_upgrade() -> Vec<u8> {
    let mut encoded = Vec::new();
    let mut spec_buffer = [0_u8; compact::MAX_ENCODED_BYTES];
    let spec_len = compact::encode_into(u128::from(PINNED_SPEC_VERSION), &mut spec_buffer).unwrap();
    encoded.extend_from_slice(&spec_buffer[..spec_len]);
    let mut name_len_buffer = [0_u8; compact::MAX_ENCODED_BYTES];
    let name_len =
        compact::encode_into(u128::try_from(PINNED_SPEC_NAME.len()).unwrap(), &mut name_len_buffer)
            .unwrap();
    encoded.extend_from_slice(&name_len_buffer[..name_len]);
    encoded.extend_from_slice(PINNED_SPEC_NAME);
    encoded
}

/// Builds a `LayoutV1` state trie proving `System::LastRuntimeUpgrade` and an optional second
/// key-value entry under one shared state root.
fn build_state_trie(extra: Option<&ExtraLeaf<'_>>) -> ([u8; 32], Vec<Vec<u8>>) {
    let upgrade_key = storage_value::hashed_key(b"System", b"LastRuntimeUpgrade");
    let upgrade_value = encode_last_runtime_upgrade();
    let Some(extra) = extra else {
        let (leaf, value_node) = encode_leaf(&nibbles_of(&upgrade_key), &upgrade_value);
        let root = node::hash(&leaf);
        let mut nodes = vec![leaf];
        if let Some(value) = value_node {
            nodes.push(value);
        }
        return (root, nodes);
    };

    let nibbles_left = nibbles_of(&upgrade_key);
    let nibbles_right = nibbles_of(extra.key);
    let common =
        nibbles_left.iter().zip(&nibbles_right).take_while(|(left, right)| left == right).count();
    assert!(common < nibbles_left.len() && common < nibbles_right.len());
    let branch_left = nibbles_left[common];
    let branch_right = nibbles_right[common];
    assert_ne!(branch_left, branch_right);

    let (leaf_left, value_left) = encode_leaf(&nibbles_left[common + 1..], &upgrade_value);
    let (leaf_right, value_right) = encode_leaf(&nibbles_right[common + 1..], extra.value);
    let hash_left = node::hash(&leaf_left);
    let hash_right = node::hash(&leaf_right);
    let branch = encode_two_child_branch(
        &nibbles_left[..common],
        branch_left,
        &hash_left,
        branch_right,
        &hash_right,
    );
    let root = node::hash(&branch);
    let mut nodes = vec![branch, leaf_left, leaf_right];
    if let Some(value) = value_left {
        nodes.push(value);
    }
    if let Some(value) = value_right {
        nodes.push(value);
    }
    (root, nodes)
}

/// Encodes a `LayoutV1` branch node with two hashed children at nibbles `branch_left` and
/// `branch_right`.
fn encode_two_child_branch(
    common: &[u8],
    branch_left: u8,
    hash_left: &[u8; 32],
    branch_right: u8,
    hash_right: &[u8; 32],
) -> Vec<u8> {
    let mut branch = Vec::new();
    push_header(&mut branch, 0x80, 63, common.len());
    push_nibbles(&mut branch, common);
    let bitmap: u16 = (1_u16 << branch_left) | (1_u16 << branch_right);
    branch.extend_from_slice(&bitmap.to_le_bytes());
    let ordered =
        if branch_left < branch_right { [hash_left, hash_right] } else { [hash_right, hash_left] };
    for child in ordered {
        let mut prefix = [0_u8; compact::MAX_ENCODED_BYTES];
        let prefix_len = compact::encode_into(32, &mut prefix).unwrap();
        branch.extend_from_slice(&prefix[..prefix_len]);
        branch.extend_from_slice(child);
    }
    branch
}

/// Expands `bytes` into high-then-low 4-bit nibbles.
fn nibbles_of(bytes: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        output.push(byte >> 4_u8);
        output.push(byte & 0x0F);
    }
    output
}

/// Appends a `LayoutV1` node header with prefix `kind_bits`, inline nibble cap `max_in_header`,
/// and partial-key length `nibble_count`.
fn push_header(output: &mut Vec<u8>, kind_bits: u8, max_in_header: usize, nibble_count: usize) {
    if nibble_count < max_in_header {
        output.push(kind_bits | u8::try_from(nibble_count).unwrap());
        return;
    }
    output.push(kind_bits | u8::try_from(max_in_header).unwrap());
    let mut remaining = nibble_count - max_in_header;
    while remaining >= 255 {
        output.push(255);
        remaining -= 255;
    }
    output.push(u8::try_from(remaining).unwrap());
}

/// Appends partial-key `nibbles` in `LayoutV1` big-endian nibble packing.
fn push_nibbles(output: &mut Vec<u8>, nibbles: &[u8]) {
    let mut rest = nibbles;
    if !rest.len().is_multiple_of(2) {
        output.push(rest[0]);
        rest = &rest[1..];
    }
    let (pairs, _) = rest.as_chunks::<2>();
    for pair in pairs {
        output.push((pair[0] << 4_u8) | pair[1]);
    }
}

/// Encodes a `LayoutV1` leaf (inline when `value.len() <= 32`, else hashed with value node).
fn encode_leaf(partial: &[u8], value: &[u8]) -> (Vec<u8>, Option<Vec<u8>>) {
    let mut leaf = Vec::new();
    if value.len() <= MAX_INLINE_VALUE {
        push_header(&mut leaf, 0x40, 63, partial.len());
        push_nibbles(&mut leaf, partial);
        let mut len_buffer = [0_u8; compact::MAX_ENCODED_BYTES];
        let len_bytes =
            compact::encode_into(u128::try_from(value.len()).unwrap(), &mut len_buffer).unwrap();
        leaf.extend_from_slice(&len_buffer[..len_bytes]);
        leaf.extend_from_slice(value);
        (leaf, None)
    } else {
        push_header(&mut leaf, 0x20, 31, partial.len());
        push_nibbles(&mut leaf, partial);
        leaf.extend_from_slice(&node::hash(value));
        (leaf, Some(Vec::from(value)))
    }
}

/// Encodes a 74-byte `HashedAccounts::Accounts` `AccountRecord`.
fn encode_hashed_record(authority: &hashed::Authority) -> [u8; 74] {
    let mut record = [0_u8; 74];
    copy_exact(&mut record[..34], &authority.descriptor.encode());
    copy_exact(&mut record[34..42], &authority.generation.to_le_bytes());
    copy_exact(&mut record[42..74], &authority.expected_commitment);
    record
}

/// Encodes a 138-byte `HashedAccounts::MlDsaAccounts` `MlDsaAccountRecord`.
fn encode_pq_record(authority: &PqAuthority) -> [u8; 138] {
    let mut record = [0_u8; 138];
    copy_exact(&mut record[..66], &authority.descriptor.encode());
    copy_exact(&mut record[66..74], &authority.generation.to_le_bytes());
    copy_exact(&mut record[74..138], &authority.expected_commitment);
    record
}

/// Places `extension` and `call` inside a freshly sized `output` buffer to exercise overlapping
/// in-place extrinsic construction.
fn prepare_in_place_buffer(
    required: usize,
    extension: &[u8],
    call: &[u8],
) -> (Vec<u8>, InPlaceParts<'static>) {
    let mut output = vec![MARKER; required];
    let ext_start = 4;
    let call_start = ext_start + extension.len() + 3;
    copy_exact(&mut output[ext_start..ext_start + extension.len()], extension);
    copy_exact(&mut output[call_start..call_start + call.len()], call);
    let parts = InPlaceParts {
        extension: Placed {
            before: &[],
            within: ext_start..ext_start + extension.len(),
            after: &[],
        },
        call: Placed { before: &[], within: call_start..call_start + call.len(), after: &[] },
    };
    (output, parts)
}

/// Decodes `encoded` through `ExtrinsicCursor` against both the proof transaction and full pinned
/// metadata, returning `(raw_address_payload, signature_bytes)` after asserting exact structure.
fn decode_and_check_raw_extrinsic<'bytes>(
    transaction: &Transaction<'bytes>,
    encoded: &'bytes [u8],
    expected_raw_tag: u8,
    expected_sig_tag: u8,
) -> (&'bytes [u8], &'bytes [u8]) {
    let decoder = Decoder::ProofTransaction(transaction);
    let mut cursor = ExtrinsicCursor::new_proof_transaction(transaction, encoded).unwrap();
    let addr_part = cursor.next(decoder, encoded).unwrap().unwrap();
    assert_eq!(addr_part.kind, PartKind::Address);
    assert_eq!(addr_part.encoded[0], expected_raw_tag);
    let (raw_payload, trailing) = sequence::decode_bytes(&addr_part.encoded[1..]).unwrap();
    assert_eq!(trailing, &[]);

    let sig_part = cursor.next(decoder, encoded).unwrap().unwrap();
    assert_eq!(sig_part.kind, PartKind::Signature);
    assert_eq!(sig_part.encoded[0], expected_sig_tag);
    let sig_bytes = &sig_part.encoded[1..];

    let mut ext_seen = 0_usize;
    let mut call_seen = false;
    while let Some(part) = cursor.next(decoder, encoded).unwrap() {
        match part.kind {
            PartKind::Extension(_) => ext_seen += 1,
            PartKind::Call => {
                assert_eq!(part.encoded, transaction.call());
                call_seen = true;
            }
            PartKind::Address | PartKind::Signature => panic!("unexpected signer part"),
        }
    }
    assert_eq!(ext_seen, transaction.extension_count());
    assert!(call_seen);

    let mut required = 0_usize;
    assert_eq!(Metadata::open(subtensor_metadata::METADATA, &mut [], &mut required), Ok(None));
    let mut meta_workspace = vec![0_u8; required];
    let metadata = Metadata::init(subtensor_metadata::METADATA, &mut meta_workspace).unwrap();
    let meta_decoder = Decoder::Metadata(&metadata);
    let mut meta_cursor = ExtrinsicCursor::open(meta_decoder, encoded).unwrap();
    while meta_cursor.next(meta_decoder, encoded).unwrap().is_some() {}

    (raw_payload, sig_bytes)
}

/// Derives a rotating ML-DSA-65 generation-0 keypair, next commitment, and authority fixture.
fn setup_rotating_mldsa(
    seed_bytes: &[u8; 32],
    keygen: &mut KeygenScratch,
) -> (Box<[u8; mldsa::PUBLIC_KEY_BYTES]>, Box<SigningKey>, [u8; 64], PqAuthority) {
    let master = master_seed(seed_bytes);
    let mut pk0 = Box::new([0_u8; mldsa::PUBLIC_KEY_BYTES]);
    let mut sk0 = Box::new(SigningKey::ZERO);
    let desc = mldsa::derive_rotating_descriptor(&master, keygen, &mut pk0, &mut sk0).unwrap();
    let mut pk1 = Box::new([0_u8; mldsa::PUBLIC_KEY_BYTES]);
    let mut sk1 = Box::new(SigningKey::ZERO);
    mldsa::derive_keypair(&master, MlDsaProfile::Rotating, 1, keygen, &mut pk1, &mut sk1);
    let next_commit = mldsa::commitment_bytes(&pk1);
    let auth = PqAuthority {
        descriptor: desc,
        generation: 0,
        expected_commitment: *desc.initial_commitment(),
    };
    (pk0, sk0, next_commit, auth)
}

/// Derives a rotating Falcon-512 generation-0 seed/keypair, next commitment, and authority.
fn setup_rotating_falcon512(
    seed_bytes: &[u8; 32],
    keygen: &mut KeygenScratch512,
) -> (DerivedSeed, Box<[u8; falcon::PUBLIC_KEY_BYTES_512]>, Box<SecretKey512>, [u8; 64], PqAuthority)
{
    let master = master_seed(seed_bytes);
    let mut pk0 = Box::new([0_u8; falcon::PUBLIC_KEY_BYTES_512]);
    let mut sk0 = Box::new(SecretKey512::ZERO);
    let desc = falcon::derive_512_rotating_descriptor(&master, keygen, &mut pk0, &mut sk0).unwrap();
    let mut pk1 = Box::new([0_u8; falcon::PUBLIC_KEY_BYTES_512]);
    let mut sk1 = Box::new(SecretKey512::ZERO);
    falcon::derive_512_keypair(&master, Falcon512Mode::Rotating, 1, keygen, &mut pk1, &mut sk1)
        .unwrap();
    let next_commit = falcon::commitment_512_bytes(Falcon512Mode::Rotating, &pk1);
    let mut seed0 = DerivedSeed::ZERO;
    falcon::derive_seed(&master, FalconProfile::Rotating512, 0, 0, &mut seed0).unwrap();
    let auth = PqAuthority {
        descriptor: desc,
        generation: 0,
        expected_commitment: *desc.initial_commitment(),
    };
    (seed0, pk0, sk0, next_commit, auth)
}

/// Derives a rotating Falcon-1024 generation-0 seed/keypair, next commitment, and authority.
fn setup_rotating_falcon1024(
    seed_bytes: &[u8; 32],
    keygen: &mut KeygenScratch1024,
) -> (
    DerivedSeed,
    Box<[u8; falcon::PUBLIC_KEY_BYTES_1024]>,
    Box<SecretKey1024>,
    [u8; 64],
    PqAuthority,
) {
    let master = master_seed(seed_bytes);
    let mut pk0 = Box::new([0_u8; falcon::PUBLIC_KEY_BYTES_1024]);
    let mut sk0 = Box::new(SecretKey1024::ZERO);
    let desc =
        falcon::derive_1024_rotating_descriptor(&master, keygen, &mut pk0, &mut sk0).unwrap();
    let mut pk1 = Box::new([0_u8; falcon::PUBLIC_KEY_BYTES_1024]);
    let mut sk1 = Box::new(SecretKey1024::ZERO);
    falcon::derive_1024_keypair(&master, Falcon1024Mode::Rotating, 1, keygen, &mut pk1, &mut sk1)
        .unwrap();
    let next_commit = falcon::commitment_1024_bytes(Falcon1024Mode::Rotating, &pk1);
    let mut seed0 = DerivedSeed::ZERO;
    falcon::derive_seed(&master, FalconProfile::Rotating1024, 0, 0, &mut seed0).unwrap();
    let auth = PqAuthority {
        descriptor: desc,
        generation: 0,
        expected_commitment: *desc.initial_commitment(),
    };
    (seed0, pk0, sk0, next_commit, auth)
}

#[test]
fn rfc0078_mode_and_option_labels_cannot_change_their_standard_indices() {
    let rows: Vec<Row> = signing::RFC0078_MODES.rows().collect();
    assert_eq!(rows.len(), 2);
    for row in &rows {
        let proof = row_bytes(row, "proof");
        let call = row_bytes(row, "call");
        let extension = row_bytes(row, "extension");
        let implicit = row_bytes(row, "implicit");
        let mut workspace = vec![0_u8; Transaction::workspace_len(&proof).unwrap()];
        assert_eq!(
            Transaction::open(&proof, &call, &extension, &implicit, &mut workspace),
            Err(ProofError::MetadataHashMismatch),
            "{}",
            row.get("name").unwrap().as_str()
        );
    }
}

#[test]
fn extrinsic_len_for_profile_matches_all_eight_profiles() {
    let fixture = MortalFixture::pinned(None);
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let signing = fixture.open_signing(&proof_tx, &[0x44; 32]);
    let ext_len = fixture.extension.len();
    let call_len = fixture.call.len();

    let cases = [
        (Profile::HashedSr25519, 106_usize, SigningScheme::Sr25519),
        (Profile::HashedEd25519, 106, SigningScheme::Ed25519),
        (Profile::MlDsa65Rotating, 5_367, SigningScheme::Ed25519),
        (Profile::MlDsa65Fixed, 5_367, SigningScheme::Ed25519),
        (Profile::Falcon512Rotating, 1_669, SigningScheme::Ed25519),
        (Profile::Falcon512Fixed, 1_669, SigningScheme::Ed25519),
        (Profile::Falcon1024Rotating, 3_179, SigningScheme::Ed25519),
        (Profile::Falcon1024Fixed, 3_179, SigningScheme::Ed25519),
    ];
    for (profile, proof_len, scheme) in cases {
        let expected =
            signed::encoded_len_with_raw_address(proof_len, scheme, ext_len, call_len).unwrap();
        assert_eq!(signing.extrinsic_len_for_profile(profile), Some(expected));
        assert_eq!(
            signing_transaction::profile_extrinsic_len(profile, ext_len, call_len),
            Some(expected)
        );
    }
    assert_eq!(signing.raw_address_tag(), Ok(Some(RAW_ADDRESS_TAG)));
    assert_eq!(signing.header().unwrap().number(), u64::from(fixture.block_number));
    assert_eq!(signing.header().unwrap().period(), fixture.period);
}

#[test]
fn ordinary_ed25519_sr25519_ecdsa_ordinary_and_in_place_roundtrip() {
    let fixture = MortalFixture::pinned(None);
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);

    let mut ed_seed = ed25519::Seed::ZERO;
    ed_seed.fill(&[0x11; 32]);
    let ed_account = ed_seed.public_key().bytes;
    let mut tx_ordinary = fixture.open_signing(&proof_tx, &ed_account);
    let mut message = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
    let message_len = tx_ordinary.write_signing_message(&mut message).unwrap();
    let ed_sig = ed_seed.sign(&message[..message_len]).unwrap().bytes;
    let required = tx_ordinary.extrinsic_len(SigningScheme::Ed25519).unwrap();

    let mut short = vec![MARKER; required - 1];
    assert_eq!(
        tx_ordinary.encode_ed25519(&ed_sig, &mut short),
        Err(EncodeError::OutputTooSmall { required })
    );
    assert!(short.iter().all(|&byte| byte == MARKER));
    assert!(!tx_ordinary.is_consumed());

    let mut bad_sig = ed_sig;
    bad_sig[0] ^= 1;
    let mut output = vec![MARKER; required];
    assert_eq!(
        tx_ordinary.encode_ed25519(&bad_sig, &mut output),
        Err(EncodeError::InvalidSignature)
    );
    assert!(output.iter().all(|&byte| byte == MARKER));
    assert_eq!(tx_ordinary.encode_ed25519(&ed_sig, &mut output), Ok(required));
    assert!(tx_ordinary.is_consumed());
    assert_eq!(tx_ordinary.encode_ed25519(&ed_sig, &mut output), Err(EncodeError::Closed));

    let mut tx_in_place = fixture.open_signing(&proof_tx, &ed_account);
    let (mut in_place_output, parts) =
        prepare_in_place_buffer(required, &fixture.extension, &fixture.call);
    let mut staging = vec![STAGING_MARKER; fixture.extension.len()];
    assert_eq!(
        tx_in_place.encode_ed25519_in_place(&ed_sig, &parts, &mut staging, &mut in_place_output),
        Ok(required)
    );
    assert_eq!(in_place_output, output);

    let mut sr_pair = sr25519::Keypair::ZERO;
    sr_pair.expand(&[0x22; 32]);
    let mut sr_sig = [0_u8; 64];
    let sr_input =
        sr25519::SignInput { context: extrinsic::SUBSTRATE, message: &message[..message_len] };
    sr_pair.sign(&sr_input, &[0x33; 32], &mut sr_sig).unwrap();
    let mut sr_tx = fixture.open_signing(&proof_tx, &sr_pair.public_key().bytes);
    let mut sr_output = vec![MARKER; sr_tx.extrinsic_len(SigningScheme::Sr25519).unwrap()];
    assert_eq!(sr_tx.encode_sr25519(&sr_sig, &mut sr_output), Ok(sr_output.len()));

    let mut ecdsa_key = secp256k1::PrivateKey::ZERO;
    ecdsa_key.fill(&[0x44; 32]);
    let mut ecdsa_account = [0_u8; 32];
    let mut ecdsa_sig = [0_u8; 65];
    sign::ecdsa_message(&ecdsa_key, &message[..message_len], &mut ecdsa_account, &mut ecdsa_sig)
        .unwrap();
    let mut ec_tx = fixture.open_signing(&proof_tx, &ecdsa_account);
    let ec_required = ec_tx.extrinsic_len(SigningScheme::Ecdsa).unwrap();
    let mut ec_output = vec![MARKER; ec_required];
    assert_eq!(ec_tx.encode_ecdsa(&ecdsa_sig, &mut ec_output), Ok(ec_required));

    for encoded in [&output, &sr_output, &ec_output] {
        let mut cursor = ExtrinsicCursor::new_proof_transaction(&proof_tx, encoded).unwrap();
        let decoder = Decoder::ProofTransaction(&proof_tx);
        while cursor.next(decoder, encoded).unwrap().is_some() {}
    }
}

#[test]
fn hashed_v1_sr25519_trusted_and_storage_proof_roundtrip() {
    let master = master_seed(&[0x12; 32]);
    let desc = hashed::derive_sr25519_descriptor(&master);
    let account = desc.account_id();
    let auth = hashed::Authority {
        descriptor: desc,
        generation: 1,
        expected_commitment: hashed::derive_sr25519_commitment(&master, 1),
    };
    let key = authority::hashed_account_storage_key(&account);
    let record = encode_hashed_record(&auth);
    let leaf = ExtraLeaf { key: &key, value: &record };
    let fixture = MortalFixture::pinned(Some(&leaf));
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut signing = fixture.open_signing(&proof_tx, &account);

    let mut addr_bytes = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut sig = [0_u8; hashed::SIGNATURE_BYTES];
    hashed::sign_sr25519_from_master(
        &master,
        1,
        &signing.payload(),
        &[0x77; 32],
        &mut addr_bytes,
        &mut sig,
    )
    .unwrap();
    let addr = hashed::SignerAddressRef::parse(&addr_bytes).unwrap();
    let required = signing.extrinsic_len_for_profile(Profile::HashedSr25519).unwrap();

    let mut output_trusted = vec![MARKER; required];
    assert_eq!(
        signing.encode_hashed_sr25519(
            addr,
            &sig,
            &HashedAuthority::Trusted(&auth),
            &mut output_trusted,
        ),
        Ok(required)
    );
    assert!(signing.is_consumed());

    let mut signing_in_place = fixture.open_signing(&proof_tx, &account);
    let nodes = fixture.node_slices();
    let (mut output_in_place, parts) =
        prepare_in_place_buffer(required, &fixture.extension, &fixture.call);
    let mut staging = vec![STAGING_MARKER; fixture.extension.len()];
    assert_eq!(
        signing_in_place.encode_hashed_sr25519_in_place(
            addr,
            &sig,
            &HashedAuthority::StorageProof(&nodes),
            &parts,
            &mut staging,
            &mut output_in_place,
        ),
        Ok(required)
    );
    assert_eq!(output_in_place, output_trusted);

    let (raw, sig_wire) = decode_and_check_raw_extrinsic(
        &proof_tx,
        &output_trusted,
        RAW_ADDRESS_TAG,
        signing.encoding().sr25519,
    );
    assert_eq!(raw, &addr_bytes);
    assert_eq!(sig_wire, &sig);
    let parsed = hashed::SignerAddressRef::parse(raw).unwrap();
    let sig_arr = <&[u8; 64]>::try_from(sig_wire).unwrap();
    let next =
        hashed::verify_sr25519_signer_address(parsed, sig_arr, &signing.payload(), &auth).unwrap();
    assert_eq!(next, hashed::derive_sr25519_commitment(&master, 2));
}

#[test]
fn hashed_v1_ed25519_trusted_and_indexed_proof_roundtrip() {
    let master = master_seed(&[0x34; 32]);
    let desc = hashed::derive_ed25519_descriptor(&master);
    let account = desc.account_id();
    let auth = hashed::Authority {
        descriptor: desc,
        generation: 0,
        expected_commitment: *desc.initial_commitment(),
    };
    let key = authority::hashed_account_storage_key(&account);
    let record = encode_hashed_record(&auth);
    let leaf = ExtraLeaf { key: &key, value: &record };
    let fixture = MortalFixture::pinned(Some(&leaf));
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut signing = fixture.open_signing(&proof_tx, &account);

    let mut addr_bytes = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut sig = [0_u8; hashed::SIGNATURE_BYTES];
    hashed::sign_ed25519_from_master(&master, 0, &signing.payload(), &mut addr_bytes, &mut sig)
        .unwrap();
    let addr = hashed::SignerAddressRef::parse(&addr_bytes).unwrap();
    let required = signing.extrinsic_len_for_profile(Profile::HashedEd25519).unwrap();

    let nodes = fixture.node_slices();
    let mut index_workspace = vec![0_u8; index_workspace_len(nodes.len()).unwrap()];
    let index = ProofIndex::try_new(nodes.as_slice(), &mut index_workspace).unwrap();
    let mut output_proof = vec![MARKER; required];
    assert_eq!(
        signing.encode_hashed_ed25519(
            addr,
            &sig,
            &HashedAuthority::IndexedProof(&index),
            &mut output_proof,
        ),
        Ok(required)
    );

    let mut signing_in_place = fixture.open_signing(&proof_tx, &account);
    let (mut output_in_place, parts) =
        prepare_in_place_buffer(required, &fixture.extension, &fixture.call);
    let mut staging = vec![STAGING_MARKER; fixture.extension.len()];
    assert_eq!(
        signing_in_place.encode_hashed_ed25519_in_place(
            addr,
            &sig,
            &HashedAuthority::Trusted(&auth),
            &parts,
            &mut staging,
            &mut output_in_place,
        ),
        Ok(required)
    );
    assert_eq!(output_in_place, output_proof);

    let (raw, sig_wire) = decode_and_check_raw_extrinsic(
        &proof_tx,
        &output_proof,
        RAW_ADDRESS_TAG,
        signing.encoding().ed25519,
    );
    let parsed = hashed::SignerAddressRef::parse(raw).unwrap();
    let sig_arr = <&[u8; 64]>::try_from(sig_wire).unwrap();
    let next =
        hashed::verify_ed25519_signer_address(parsed, sig_arr, &signing.payload(), &auth).unwrap();
    assert_eq!(next, hashed::derive_ed25519_commitment(&master, 1));
}

/// Signs a Hashed v1 `sr25519` generation-0 transaction proof for `signing`.
fn sign_hashed_sr25519_gen0(
    master: &MasterSeed,
    signing: &SigningTransaction<'_, '_>,
    entropy: &[u8; 32],
) -> ([u8; hashed::SIGNER_ADDRESS_BYTES], [u8; hashed::SIGNATURE_BYTES]) {
    let mut addr_bytes = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut sig = [0_u8; hashed::SIGNATURE_BYTES];
    hashed::sign_sr25519_from_master(
        master,
        0,
        &signing.payload(),
        entropy,
        &mut addr_bytes,
        &mut sig,
    )
    .unwrap();
    (addr_bytes, sig)
}

/// Signs an ML-DSA-65 proof over `signing`'s payload.
fn sign_mldsa65_for(
    signing_key: &SigningKey,
    public_key: &[u8; mldsa::PUBLIC_KEY_BYTES],
    profile: MlDsaProfile,
    next_commitment: &[u8; 64],
    signing: &SigningTransaction<'_, '_>,
    scratch: &mut SignScratch,
) -> Box<[u8; mldsa::SIGNER_ADDRESS_BYTES]> {
    let mut proof_bytes = Box::new([0_u8; mldsa::SIGNER_ADDRESS_BYTES]);
    let payload = signing.payload();
    let request = SignRequest {
        account: signing.account(),
        profile,
        generation: 0,
        next_commitment,
        payload: &payload,
        randomness: &[0_u8; 32],
    };
    mldsa::sign_with_key(signing_key, public_key, &request, scratch, &mut proof_bytes).unwrap();
    proof_bytes
}

#[test]
fn mldsa65_rotating_trusted_and_storage_proof_roundtrip() {
    let mut keygen = Box::new(KeygenScratch::EMPTY);
    let mut sign_scratch = Box::new(SignScratch::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch::EMPTY);
    let (pk0, sk0, next_commit, auth) = setup_rotating_mldsa(&[0x51; 32], &mut keygen);
    let account = auth.descriptor.account_id();
    let key = authority::pq_account_storage_key(&account);
    let record = encode_pq_record(&auth);
    let leaf = ExtraLeaf { key: &key, value: &record };
    let fixture = MortalFixture::pinned(Some(&leaf));
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut tx = fixture.open_signing(&proof_tx, &account);

    let proof_bytes =
        sign_mldsa65_for(&sk0, &pk0, MlDsaProfile::Rotating, &next_commit, &tx, &mut sign_scratch);
    let proof = mldsa::SignerAddressRef::parse(proof_bytes.as_slice()).unwrap();
    let required = tx.extrinsic_len_for_profile(Profile::MlDsa65Rotating).unwrap();
    let mut output = vec![MARKER; required];
    assert_eq!(
        tx.encode_mldsa65(
            proof,
            &PqAuthorityInput::Trusted(&auth),
            &mut verify_scratch,
            &mut output,
        ),
        Ok(required)
    );

    let mut tx_in_place = fixture.open_signing(&proof_tx, &account);
    let nodes = fixture.node_slices();
    let (mut output_in_place, parts) =
        prepare_in_place_buffer(required, &fixture.extension, &fixture.call);
    let mut staging = vec![STAGING_MARKER; fixture.extension.len()];
    assert_eq!(
        tx_in_place.encode_mldsa65_in_place(
            proof,
            &PqAuthorityInput::StorageProof(&nodes),
            &parts,
            &mut verify_scratch,
            &mut staging,
            &mut output_in_place,
        ),
        Ok(required)
    );
    assert_eq!(output_in_place, output);

    let mut index_workspace = vec![0_u8; index_workspace_len(nodes.len()).unwrap()];
    let index = ProofIndex::try_new(nodes.as_slice(), &mut index_workspace).unwrap();
    let mut tx_indexed = fixture.open_signing(&proof_tx, &account);
    let mut output_indexed = vec![MARKER; required];
    assert_eq!(
        tx_indexed.encode_mldsa65(
            proof,
            &PqAuthorityInput::IndexedProof(&index),
            &mut verify_scratch,
            &mut output_indexed,
        ),
        Ok(required)
    );
    assert_eq!(output_indexed, output);

    let (raw, sig) =
        decode_and_check_raw_extrinsic(&proof_tx, &output, RAW_ADDRESS_TAG, tx.encoding().ed25519);
    assert_eq!(sig, &authorization::CARRIER_SIGNATURE);
    let parsed = mldsa::SignerAddressRef::parse(raw).unwrap();
    mldsa::verify_authorization(parsed, &tx.payload(), &auth, &mut verify_scratch).unwrap();
}

#[test]
fn mldsa65_fixed_stateless_trusted_and_storage_proof_roundtrip() {
    let mut keygen = Box::new(KeygenScratch::EMPTY);
    let mut sign_scratch = Box::new(SignScratch::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch::EMPTY);
    let mut pk = Box::new([0_u8; mldsa::PUBLIC_KEY_BYTES]);
    let mut sk = Box::new(SigningKey::ZERO);
    let fixed =
        mldsa::derive_fixed_account(&master_seed(&[0x52; 32]), &mut keygen, &mut pk, &mut sk)
            .unwrap();
    let account = fixed.descriptor.account_id();
    let commit = *fixed.descriptor.initial_commitment();
    let auth =
        PqAuthority { descriptor: fixed.descriptor, generation: 0, expected_commitment: commit };
    let fixture = MortalFixture::pinned(None);
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut tx = fixture.open_signing(&proof_tx, &account);

    let proof_bytes =
        sign_mldsa65_for(&sk, &pk, MlDsaProfile::Fixed, &commit, &tx, &mut sign_scratch);
    let proof = mldsa::SignerAddressRef::parse(proof_bytes.as_slice()).unwrap();
    let required = tx.extrinsic_len_for_profile(Profile::MlDsa65Fixed).unwrap();

    let mut output_stateless = vec![MARKER; required];
    assert_eq!(
        tx.encode_mldsa65(
            proof,
            &PqAuthorityInput::StatelessFixed,
            &mut verify_scratch,
            &mut output_stateless,
        ),
        Ok(required)
    );
    let mut tx_trusted = fixture.open_signing(&proof_tx, &account);
    let mut output_trusted = vec![MARKER; required];
    assert_eq!(
        tx_trusted.encode_mldsa65(
            proof,
            &PqAuthorityInput::Trusted(&auth),
            &mut verify_scratch,
            &mut output_trusted,
        ),
        Ok(required)
    );
    assert_eq!(output_trusted, output_stateless);

    let mut tx_proof = fixture.open_signing(&proof_tx, &account);
    let nodes = fixture.node_slices();
    let (mut output_proof, parts) =
        prepare_in_place_buffer(required, &fixture.extension, &fixture.call);
    let mut staging = vec![STAGING_MARKER; fixture.extension.len()];
    assert_eq!(
        tx_proof.encode_mldsa65_in_place(
            proof,
            &PqAuthorityInput::StorageProof(&nodes),
            &parts,
            &mut verify_scratch,
            &mut staging,
            &mut output_proof,
        ),
        Ok(required)
    );
    assert_eq!(output_proof, output_stateless);

    let (raw, sig) = decode_and_check_raw_extrinsic(
        &proof_tx,
        &output_stateless,
        RAW_ADDRESS_TAG,
        tx.encoding().ed25519,
    );
    assert_eq!(sig, &authorization::CARRIER_SIGNATURE);
    let parsed = mldsa::SignerAddressRef::parse(raw).unwrap();
    mldsa::verify_proof(parsed, &tx.payload(), &mut verify_scratch).unwrap();
}

#[test]
fn falcon512_rotating_trusted_and_storage_proof_roundtrip() {
    let mut keygen = Box::new(KeygenScratch512::EMPTY);
    let mut sign_scratch = Box::new(SignScratch512::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch512::EMPTY);
    let (seed0, pk0, sk0, next_commit, auth) = setup_rotating_falcon512(&[0x61; 32], &mut keygen);
    let account = auth.descriptor.account_id();
    let key = authority::pq_account_storage_key(&account);
    let record = encode_pq_record(&auth);
    let leaf = ExtraLeaf { key: &key, value: &record };
    let fixture = MortalFixture::pinned(Some(&leaf));
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut tx = fixture.open_signing(&proof_tx, &account);

    let mut proof_bytes = Box::new([0_u8; falcon::SIGNER_ADDRESS_BYTES_512]);
    let payload = tx.payload();
    let request = Sign512Request {
        account: &account,
        mode: Falcon512Mode::Rotating,
        generation: 0,
        next_commitment: &next_commit,
        payload: &payload,
        randomness: &[0x19; 32],
    };
    falcon::sign_512_with_key(&seed0, &sk0, &pk0, &request, &mut sign_scratch, &mut proof_bytes)
        .unwrap();
    let proof = SignerAddress512Ref::parse(proof_bytes.as_slice()).unwrap();
    let required = tx.extrinsic_len_for_profile(Profile::Falcon512Rotating).unwrap();

    let mut output = vec![MARKER; required];
    assert_eq!(
        tx.encode_falcon512(
            proof,
            &PqAuthorityInput::Trusted(&auth),
            &mut verify_scratch,
            &mut output,
        ),
        Ok(required)
    );
    let mut tx_in_place = fixture.open_signing(&proof_tx, &account);
    let nodes = fixture.node_slices();
    let (mut output_in_place, parts) =
        prepare_in_place_buffer(required, &fixture.extension, &fixture.call);
    let mut staging = vec![STAGING_MARKER; fixture.extension.len()];
    assert_eq!(
        tx_in_place.encode_falcon512_in_place(
            proof,
            &PqAuthorityInput::StorageProof(&nodes),
            &parts,
            &mut verify_scratch,
            &mut staging,
            &mut output_in_place,
        ),
        Ok(required)
    );
    assert_eq!(output_in_place, output);

    let (raw, sig) =
        decode_and_check_raw_extrinsic(&proof_tx, &output, RAW_ADDRESS_TAG, tx.encoding().ed25519);
    assert_eq!(sig, &authorization::CARRIER_SIGNATURE);
    falcon::verify_512_authorization(
        SignerAddress512Ref::parse(raw).unwrap(),
        &payload,
        &auth,
        &mut verify_scratch,
    )
    .unwrap();
}

/// Derives a fixed Falcon-512 keypair, seed, and authority for `seed_bytes`.
fn setup_fixed_falcon512(
    seed_bytes: &[u8; 32],
    keygen: &mut KeygenScratch512,
) -> (DerivedSeed, Box<[u8; falcon::PUBLIC_KEY_BYTES_512]>, Box<SecretKey512>, PqAuthority) {
    let master = master_seed(seed_bytes);
    let mut pk = Box::new([0_u8; falcon::PUBLIC_KEY_BYTES_512]);
    let mut sk = Box::new(SecretKey512::ZERO);
    let fixed = falcon::derive_512_fixed_account(&master, keygen, &mut pk, &mut sk).unwrap();
    let mut seed = DerivedSeed::ZERO;
    falcon::derive_seed(&master, FalconProfile::Fixed512, 0, fixed.transaction_index, &mut seed)
        .unwrap();
    let auth = PqAuthority {
        descriptor: fixed.descriptor,
        generation: 0,
        expected_commitment: *fixed.descriptor.initial_commitment(),
    };
    (seed, pk, sk, auth)
}

#[test]
fn falcon512_fixed_stateless_trusted_and_storage_proof_roundtrip() {
    let mut keygen = Box::new(KeygenScratch512::EMPTY);
    let mut sign_scratch = Box::new(SignScratch512::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch512::EMPTY);
    let (seed, pk, sk, auth) = setup_fixed_falcon512(&[0x62; 32], &mut keygen);
    let account = auth.descriptor.account_id();
    let fixture = MortalFixture::pinned(None);
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut tx = fixture.open_signing(&proof_tx, &account);

    let mut proof_bytes = Box::new([0_u8; falcon::SIGNER_ADDRESS_BYTES_512]);
    let payload = tx.payload();
    let request = Sign512Request {
        account: &account,
        mode: Falcon512Mode::Fixed,
        generation: 0,
        next_commitment: &auth.expected_commitment,
        payload: &payload,
        randomness: &[0x29; 32],
    };
    falcon::sign_512_with_key(&seed, &sk, &pk, &request, &mut sign_scratch, &mut proof_bytes)
        .unwrap();
    let proof = SignerAddress512Ref::parse(proof_bytes.as_slice()).unwrap();
    let required = tx.extrinsic_len_for_profile(Profile::Falcon512Fixed).unwrap();

    let mut output = vec![MARKER; required];
    assert_eq!(
        tx.encode_falcon512(
            proof,
            &PqAuthorityInput::StatelessFixed,
            &mut verify_scratch,
            &mut output,
        ),
        Ok(required)
    );
    let mut tx_trusted = fixture.open_signing(&proof_tx, &account);
    let mut output_trusted = vec![MARKER; required];
    assert_eq!(
        tx_trusted.encode_falcon512(
            proof,
            &PqAuthorityInput::Trusted(&auth),
            &mut verify_scratch,
            &mut output_trusted,
        ),
        Ok(required)
    );
    assert_eq!(output_trusted, output);

    let mut tx_proof = fixture.open_signing(&proof_tx, &account);
    let nodes = fixture.node_slices();
    let mut output_proof = vec![MARKER; required];
    assert_eq!(
        tx_proof.encode_falcon512(
            proof,
            &PqAuthorityInput::StorageProof(&nodes),
            &mut verify_scratch,
            &mut output_proof,
        ),
        Ok(required)
    );
    assert_eq!(output_proof, output);

    let (raw, sig) =
        decode_and_check_raw_extrinsic(&proof_tx, &output, RAW_ADDRESS_TAG, tx.encoding().ed25519);
    assert_eq!(sig, &authorization::CARRIER_SIGNATURE);
    let parsed = SignerAddress512Ref::parse(raw).unwrap();
    falcon::verify_512_proof(parsed, &payload, &mut verify_scratch).unwrap();
}

#[test]
fn falcon1024_rotating_trusted_and_storage_proof_roundtrip() {
    let mut keygen = Box::new(KeygenScratch1024::EMPTY);
    let mut sign_scratch = Box::new(SignScratch1024::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch1024::EMPTY);
    let (seed0, pk0, sk0, next_commit, auth) = setup_rotating_falcon1024(&[0x81; 32], &mut keygen);
    let account = auth.descriptor.account_id();
    let key = authority::pq_account_storage_key(&account);
    let record = encode_pq_record(&auth);
    let leaf = ExtraLeaf { key: &key, value: &record };
    let fixture = MortalFixture::pinned(Some(&leaf));
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut tx = fixture.open_signing(&proof_tx, &account);

    let mut proof_bytes = Box::new([0_u8; falcon::SIGNER_ADDRESS_BYTES_1024]);
    let payload = tx.payload();
    let request = Sign1024Request {
        account: &account,
        mode: Falcon1024Mode::Rotating,
        generation: 0,
        next_commitment: &next_commit,
        payload: &payload,
        randomness: &[0x39; 32],
    };
    falcon::sign_1024_with_key(&seed0, &sk0, &pk0, &request, &mut sign_scratch, &mut proof_bytes)
        .unwrap();
    let proof = SignerAddress1024Ref::parse(proof_bytes.as_slice()).unwrap();
    let required = tx.extrinsic_len_for_profile(Profile::Falcon1024Rotating).unwrap();

    let mut output = vec![MARKER; required];
    assert_eq!(
        tx.encode_falcon1024(
            proof,
            &PqAuthorityInput::Trusted(&auth),
            &mut verify_scratch,
            &mut output,
        ),
        Ok(required)
    );
    let mut tx_in_place = fixture.open_signing(&proof_tx, &account);
    let nodes = fixture.node_slices();
    let (mut output_in_place, parts) =
        prepare_in_place_buffer(required, &fixture.extension, &fixture.call);
    let mut staging = vec![STAGING_MARKER; fixture.extension.len()];
    assert_eq!(
        tx_in_place.encode_falcon1024_in_place(
            proof,
            &PqAuthorityInput::StorageProof(&nodes),
            &parts,
            &mut verify_scratch,
            &mut staging,
            &mut output_in_place,
        ),
        Ok(required)
    );
    assert_eq!(output_in_place, output);

    let (raw, sig) =
        decode_and_check_raw_extrinsic(&proof_tx, &output, RAW_ADDRESS_TAG, tx.encoding().ed25519);
    assert_eq!(sig, &authorization::CARRIER_SIGNATURE);
    falcon::verify_1024_authorization(
        SignerAddress1024Ref::parse(raw).unwrap(),
        &payload,
        &auth,
        &mut verify_scratch,
    )
    .unwrap();
}

#[test]
fn falcon1024_fixed_stateless_and_storage_proof_roundtrip() {
    let mut keygen = Box::new(KeygenScratch1024::EMPTY);
    let mut sign_scratch = Box::new(SignScratch1024::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch1024::EMPTY);

    let master = master_seed(&[0x82; 32]);
    let mut pk = Box::new([0_u8; falcon::PUBLIC_KEY_BYTES_1024]);
    let mut sk = Box::new(SecretKey1024::ZERO);
    let fixed = falcon::derive_1024_fixed_account(&master, &mut keygen, &mut pk, &mut sk).unwrap();
    let account = fixed.descriptor.account_id();
    let commit = *fixed.descriptor.initial_commitment();
    let fixture = MortalFixture::pinned(None);
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut tx = fixture.open_signing(&proof_tx, &account);

    let mut seed = DerivedSeed::ZERO;
    falcon::derive_seed(&master, FalconProfile::Fixed1024, 0, fixed.transaction_index, &mut seed)
        .unwrap();
    let mut proof_bytes = Box::new([0_u8; falcon::SIGNER_ADDRESS_BYTES_1024]);
    let payload = tx.payload();
    let request = Sign1024Request {
        account: &account,
        mode: Falcon1024Mode::Fixed,
        generation: 0,
        next_commitment: &commit,
        payload: &payload,
        randomness: &[0x49; 32],
    };
    falcon::sign_1024_with_key(&seed, &sk, &pk, &request, &mut sign_scratch, &mut proof_bytes)
        .unwrap();
    let proof = SignerAddress1024Ref::parse(proof_bytes.as_slice()).unwrap();
    let required = tx.extrinsic_len_for_profile(Profile::Falcon1024Fixed).unwrap();

    let mut output = vec![MARKER; required];
    assert_eq!(
        tx.encode_falcon1024(
            proof,
            &PqAuthorityInput::StatelessFixed,
            &mut verify_scratch,
            &mut output,
        ),
        Ok(required)
    );
    let mut tx_proof = fixture.open_signing(&proof_tx, &account);
    let nodes = fixture.node_slices();
    let mut output_proof = vec![MARKER; required];
    assert_eq!(
        tx_proof.encode_falcon1024(
            proof,
            &PqAuthorityInput::StorageProof(&nodes),
            &mut verify_scratch,
            &mut output_proof,
        ),
        Ok(required)
    );
    assert_eq!(output_proof, output);

    let (raw, sig) =
        decode_and_check_raw_extrinsic(&proof_tx, &output, RAW_ADDRESS_TAG, tx.encoding().ed25519);
    assert_eq!(sig, &authorization::CARRIER_SIGNATURE);
    falcon::verify_1024_proof(
        SignerAddress1024Ref::parse(raw).unwrap(),
        &payload,
        &mut verify_scratch,
    )
    .unwrap();
}

#[test]
fn storage_keys_and_record_decoders_match_spec_and_reject_malformed_records() {
    let account_id = [0xAB; 32];
    let mut pallet = [0_u8; 16];
    let mut accounts_entry = [0_u8; 16];
    let mut mldsa_entry = [0_u8; 16];
    let mut account_hash = [0_u8; 16];
    hash::twox_128(b"HashedAccounts", &mut pallet);
    hash::twox_128(b"Accounts", &mut accounts_entry);
    hash::twox_128(b"MlDsaAccounts", &mut mldsa_entry);
    hash::blake2_128_public(&account_id, &mut account_hash);

    let hashed_key = authority::hashed_account_storage_key(&account_id);
    assert_eq!(&hashed_key[0..16], &pallet);
    assert_eq!(&hashed_key[16..32], &accounts_entry);
    assert_eq!(&hashed_key[32..48], &account_hash);
    assert_eq!(&hashed_key[48..80], &account_id);

    let pq_key = authority::pq_account_storage_key(&account_id);
    assert_eq!(&pq_key[0..16], &pallet);
    assert_eq!(&pq_key[16..32], &mldsa_entry);
    assert_eq!(&pq_key[32..48], &account_hash);
    assert_eq!(&pq_key[48..80], &account_id);

    let desc = hashed::derive_sr25519_descriptor(&master_seed(&[0x91; 32]));
    let account = desc.account_id();
    let auth = hashed::Authority {
        descriptor: desc,
        generation: 0,
        expected_commitment: *desc.initial_commitment(),
    };
    let record = encode_hashed_record(&auth);
    assert_eq!(
        authority::decode_hashed_account_record(&account, &record[..73]),
        Err(AuthorityError::InvalidValue)
    );
    let mut zero_commit = record;
    zero_commit[42..74].fill(0);
    assert_eq!(
        authority::decode_hashed_account_record(&account, &zero_commit),
        Err(AuthorityError::InvalidValue)
    );
    let mut gen0_bad = record;
    gen0_bad[42] ^= 1;
    assert_eq!(
        authority::decode_hashed_account_record(&account, &gen0_bad),
        Err(AuthorityError::CommitmentMismatch)
    );
    let mut max_gen = record;
    copy_exact(&mut max_gen[34..42], &u64::MAX.to_le_bytes());
    assert_eq!(
        authority::decode_hashed_account_record(&account, &max_gen),
        Err(AuthorityError::GenerationOverflow)
    );

    let mut keygen = Box::new(KeygenScratch::EMPTY);
    let mut fix_pk = Box::new([0_u8; mldsa::PUBLIC_KEY_BYTES]);
    let mut fix_sk = Box::new(SigningKey::ZERO);
    let fixed = mldsa::derive_fixed_account(
        &master_seed(&[0x99; 32]),
        &mut keygen,
        &mut fix_pk,
        &mut fix_sk,
    )
    .unwrap();
    let fix_pq_auth = PqAuthority {
        descriptor: fixed.descriptor,
        generation: 0,
        expected_commitment: *fixed.descriptor.initial_commitment(),
    };
    let bad_pq_record = encode_pq_record(&fix_pq_auth);
    assert_eq!(
        authority::decode_pq_account_record(&fixed.descriptor.account_id(), &bad_pq_record),
        Err(AuthorityError::UnsupportedProfile)
    );
}

#[test]
fn hashed_v1_storage_proof_and_genesis_mismatch_regressions() {
    let master = master_seed(&[0x91; 32]);
    let desc = hashed::derive_sr25519_descriptor(&master);
    let account = desc.account_id();
    let auth = hashed::Authority {
        descriptor: desc,
        generation: 0,
        expected_commitment: *desc.initial_commitment(),
    };
    let key = authority::hashed_account_storage_key(&account);
    let record = encode_hashed_record(&auth);
    let leaf = ExtraLeaf { key: &key, value: &record };
    let fixture = MortalFixture::pinned(Some(&leaf));
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut signing = fixture.open_signing(&proof_tx, &account);

    let (addr_bytes, sig) = sign_hashed_sr25519_gen0(&master, &signing, &[0x55; 32]);
    let addr = hashed::SignerAddressRef::parse(&addr_bytes).unwrap();
    let required = signing.extrinsic_len_for_profile(Profile::HashedSr25519).unwrap();
    let mut output = vec![MARKER; required];

    assert_eq!(
        signing.encode_hashed_sr25519(addr, &sig, &HashedAuthority::StorageProof(&[]), &mut output),
        Err(ProfileEncodeError::InvalidAuthority(AuthorityError::InvalidProof(
            TrieError::ProofNodeMissing
        )))
    );
    let mut tampered_nodes = fixture.nodes.clone();
    tampered_nodes[0][0] ^= 1;
    let tampered_slices: Vec<&[u8]> = tampered_nodes.iter().map(Vec::as_slice).collect();
    assert_eq!(
        signing.encode_hashed_sr25519(
            addr,
            &sig,
            &HashedAuthority::StorageProof(&tampered_slices),
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidAuthority(AuthorityError::InvalidProof(
            TrieError::ProofNodeMissing
        )))
    );

    let absent_fixture = MortalFixture::pinned(None);
    let mut absent_workspace = Vec::new();
    let absent_proof_tx = absent_fixture.open_proof(&mut absent_workspace);
    let mut absent_signing = absent_fixture.open_signing(&absent_proof_tx, &account);
    let absent_nodes = absent_fixture.node_slices();
    assert_eq!(
        absent_signing.encode_hashed_sr25519(
            addr,
            &sig,
            &HashedAuthority::StorageProof(&absent_nodes),
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingAccount))
    );

    let mut genesis_fixture = MortalFixture::pinned(Some(&leaf));
    genesis_fixture.implicit[GENESIS_SPAN.start] ^= 1;
    let mut genesis_workspace = Vec::new();
    let genesis_proof_tx = genesis_fixture.open_proof(&mut genesis_workspace);
    let mut genesis_signing = genesis_fixture.open_signing(&genesis_proof_tx, &account);
    assert_ne!(genesis_signing.genesis_hash().unwrap(), signing.genesis_hash().unwrap());
    assert_eq!(
        genesis_signing.encode_hashed_sr25519(
            addr,
            &sig,
            &HashedAuthority::Trusted(&auth),
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidVerification(hashed::VerifyError::InvalidSignature))
    );
    assert!(output.iter().all(|&byte| byte == MARKER));
}

#[test]
fn hashed_v1_authority_mismatch_and_signature_regressions() {
    let master = master_seed(&[0x94; 32]);
    let desc = hashed::derive_sr25519_descriptor(&master);
    let account = desc.account_id();
    let auth = hashed::Authority {
        descriptor: desc,
        generation: 0,
        expected_commitment: *desc.initial_commitment(),
    };
    let fixture = MortalFixture::pinned(None);
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut signing = fixture.open_signing(&proof_tx, &account);

    let (addr_bytes, sig) = sign_hashed_sr25519_gen0(&master, &signing, &[0x56; 32]);
    let addr = hashed::SignerAddressRef::parse(&addr_bytes).unwrap();
    let required = signing.extrinsic_len_for_profile(Profile::HashedSr25519).unwrap();
    let mut output = vec![MARKER; required];

    let other_desc = hashed::derive_sr25519_descriptor(&master_seed(&[0x92; 32]));
    let other_auth = hashed::Authority {
        descriptor: other_desc,
        generation: 0,
        expected_commitment: *other_desc.initial_commitment(),
    };
    assert_eq!(
        signing.encode_hashed_sr25519(
            addr,
            &sig,
            &HashedAuthority::Trusted(&other_auth),
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidAuthority(AuthorityError::AccountMismatch))
    );
    let wrong_gen = hashed::Authority { generation: 1, ..auth };
    assert_eq!(
        signing.encode_hashed_sr25519(
            addr,
            &sig,
            &HashedAuthority::Trusted(&wrong_gen),
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidVerification(hashed::VerifyError::GenerationMismatch))
    );
    let mut bad_commit = auth.expected_commitment;
    bad_commit[0] ^= 1;
    let wrong_commit = hashed::Authority { expected_commitment: bad_commit, ..auth };
    assert_eq!(
        signing.encode_hashed_sr25519(
            addr,
            &sig,
            &HashedAuthority::Trusted(&wrong_commit),
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidVerification(hashed::VerifyError::CommitmentMismatch))
    );
    let mut bad_sig = sig;
    bad_sig[0] ^= 1;
    assert_eq!(
        signing.encode_hashed_sr25519(
            addr,
            &bad_sig,
            &HashedAuthority::Trusted(&auth),
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidVerification(hashed::VerifyError::InvalidSignature))
    );
    assert!(output.iter().all(|&byte| byte == MARKER));
}

#[test]
fn hashed_v1_short_output_and_consumed_owner_atomicity() {
    let master = master_seed(&[0x93; 32]);
    let desc = hashed::derive_sr25519_descriptor(&master);
    let account = desc.account_id();
    let auth = hashed::Authority {
        descriptor: desc,
        generation: 0,
        expected_commitment: *desc.initial_commitment(),
    };
    let fixture = MortalFixture::pinned(None);
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut signing = fixture.open_signing(&proof_tx, &account);

    let (addr_bytes, sig) = sign_hashed_sr25519_gen0(&master, &signing, &[0x66; 32]);
    let addr = hashed::SignerAddressRef::parse(&addr_bytes).unwrap();
    let required = signing.extrinsic_len_for_profile(Profile::HashedSr25519).unwrap();

    let mut short = vec![MARKER; required - 1];
    assert_eq!(
        signing.encode_hashed_sr25519(addr, &sig, &HashedAuthority::Trusted(&auth), &mut short),
        Err(ProfileEncodeError::OutputTooSmall { required })
    );
    assert!(short.iter().all(|&byte| byte == MARKER));
    assert!(!signing.is_consumed());

    let mut output = vec![MARKER; required];
    assert_eq!(
        signing.encode_hashed_sr25519(addr, &sig, &HashedAuthority::Trusted(&auth), &mut output),
        Ok(required)
    );
    assert!(signing.is_consumed());
    let mut second = vec![MARKER; required];
    assert_eq!(
        signing.encode_hashed_sr25519(addr, &sig, &HashedAuthority::Trusted(&auth), &mut second),
        Err(ProfileEncodeError::Closed)
    );
    assert!(second.iter().all(|&byte| byte == MARKER));
}

#[test]
fn hashed_v1_in_place_staging_placement_and_content_atomicity() {
    let master = master_seed(&[0x95; 32]);
    let desc = hashed::derive_sr25519_descriptor(&master);
    let account = desc.account_id();
    let auth = hashed::Authority {
        descriptor: desc,
        generation: 0,
        expected_commitment: *desc.initial_commitment(),
    };
    let fixture = MortalFixture::pinned(None);
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut signing = fixture.open_signing(&proof_tx, &account);

    let (addr_bytes, sig) = sign_hashed_sr25519_gen0(&master, &signing, &[0x67; 32]);
    let addr = hashed::SignerAddressRef::parse(&addr_bytes).unwrap();
    let required = signing.extrinsic_len_for_profile(Profile::HashedSr25519).unwrap();
    let (mut in_place_output, in_place_parts) =
        prepare_in_place_buffer(required, &fixture.extension, &fixture.call);

    let mut bad_staging = vec![STAGING_MARKER; fixture.extension.len() + 1];
    assert_eq!(
        signing.encode_hashed_sr25519_in_place(
            addr,
            &sig,
            &HashedAuthority::Trusted(&auth),
            &in_place_parts,
            &mut bad_staging,
            &mut in_place_output,
        ),
        Err(ProfileEncodeError::StagingMismatch)
    );
    assert!(bad_staging.iter().all(|&byte| byte == STAGING_MARKER));

    let bad_placement = InPlaceParts {
        extension: Placed { before: &[], within: 0..required + 1, after: &[] },
        call: in_place_parts.call.clone(),
    };
    let mut good_staging = vec![STAGING_MARKER; fixture.extension.len()];
    assert_eq!(
        signing.encode_hashed_sr25519_in_place(
            addr,
            &sig,
            &HashedAuthority::Trusted(&auth),
            &bad_placement,
            &mut good_staging,
            &mut in_place_output,
        ),
        Err(ProfileEncodeError::InvalidPlacement)
    );

    let mut tampered = in_place_output.clone();
    tampered[4] ^= 1;
    let snapshot = tampered.clone();
    assert_eq!(
        signing.encode_hashed_sr25519_in_place(
            addr,
            &sig,
            &HashedAuthority::Trusted(&auth),
            &in_place_parts,
            &mut good_staging,
            &mut tampered,
        ),
        Err(ProfileEncodeError::InPlaceMismatch)
    );
    assert_eq!(tampered, snapshot);
    assert!(good_staging.iter().all(|&byte| byte == STAGING_MARKER));
}

#[test]
fn pq_storage_proof_and_stateless_policy_regressions() {
    let mut keygen = Box::new(KeygenScratch::EMPTY);
    let mut sign_scratch = Box::new(SignScratch::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch::EMPTY);
    let (pk0, sk0, next_commit, rot_auth) = setup_rotating_mldsa(&[0xA1; 32], &mut keygen);
    let rot_account = rot_auth.descriptor.account_id();

    let absent_fixture = MortalFixture::pinned(None);
    let mut workspace = Vec::new();
    let proof_tx = absent_fixture.open_proof(&mut workspace);
    let mut signing = absent_fixture.open_signing(&proof_tx, &rot_account);
    let proof_bytes = sign_mldsa65_for(
        &sk0,
        &pk0,
        MlDsaProfile::Rotating,
        &next_commit,
        &signing,
        &mut sign_scratch,
    );
    let proof = mldsa::SignerAddressRef::parse(proof_bytes.as_slice()).unwrap();
    let required = signing.extrinsic_len_for_profile(Profile::MlDsa65Rotating).unwrap();
    let mut output = vec![MARKER; required];

    assert_eq!(
        signing.encode_mldsa65(
            proof,
            &PqAuthorityInput::StatelessFixed,
            &mut verify_scratch,
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidAuthority(AuthorityError::UnsupportedProfile))
    );
    let absent_nodes = absent_fixture.node_slices();
    assert_eq!(
        signing.encode_mldsa65(
            proof,
            &PqAuthorityInput::StorageProof(&absent_nodes),
            &mut verify_scratch,
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingAccount))
    );
    let mut tampered_nodes = absent_fixture.nodes.clone();
    tampered_nodes[0][0] ^= 1;
    let tampered_slices: Vec<&[u8]> = tampered_nodes.iter().map(Vec::as_slice).collect();
    assert_eq!(
        signing.encode_mldsa65(
            proof,
            &PqAuthorityInput::StorageProof(&tampered_slices),
            &mut verify_scratch,
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidAuthority(AuthorityError::InvalidProof(
            TrieError::ProofNodeMissing
        )))
    );
    assert!(output.iter().all(|&byte| byte == MARKER));
}

#[test]
fn pq_tampered_signature_short_output_and_family_mismatch_regressions() {
    let mut keygen = Box::new(KeygenScratch::EMPTY);
    let mut sign_scratch = Box::new(SignScratch::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch::EMPTY);
    let (pk0, sk0, next_commit, rot_auth) = setup_rotating_mldsa(&[0xA2; 32], &mut keygen);
    let rot_account = rot_auth.descriptor.account_id();

    let fixture = MortalFixture::pinned(None);
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);
    let mut signing = fixture.open_signing(&proof_tx, &rot_account);
    let proof_bytes = sign_mldsa65_for(
        &sk0,
        &pk0,
        MlDsaProfile::Rotating,
        &next_commit,
        &signing,
        &mut sign_scratch,
    );
    let proof = mldsa::SignerAddressRef::parse(proof_bytes.as_slice()).unwrap();
    let required = signing.extrinsic_len_for_profile(Profile::MlDsa65Rotating).unwrap();
    let mut output = vec![MARKER; required];

    let mut tampered_bytes = proof_bytes.clone();
    tampered_bytes[mldsa::HEADER_BYTES] ^= 1;
    let tampered = mldsa::SignerAddressRef::parse(tampered_bytes.as_slice()).unwrap();
    assert_eq!(
        signing.encode_mldsa65(
            tampered,
            &PqAuthorityInput::Trusted(&rot_auth),
            &mut verify_scratch,
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidVerification(mldsa::VerifyError::InvalidSignature))
    );
    assert!(output.iter().all(|&byte| byte == MARKER));

    let mut short = vec![MARKER; required - 1];
    assert_eq!(
        signing.encode_mldsa65(
            proof,
            &PqAuthorityInput::Trusted(&rot_auth),
            &mut verify_scratch,
            &mut short,
        ),
        Err(ProfileEncodeError::OutputTooSmall { required })
    );
    assert!(short.iter().all(|&byte| byte == MARKER));

    let falcon_desc = PqDescriptor::try_new(PqProfile::Falcon512Rotating, &[0x77; 64]).unwrap();
    let wrong_family_auth = PqAuthority {
        descriptor: falcon_desc,
        generation: 0,
        expected_commitment: *falcon_desc.initial_commitment(),
    };
    let mut falcon_acct_tx = fixture.open_signing(&proof_tx, &falcon_desc.account_id());
    assert_eq!(
        falcon_acct_tx.encode_mldsa65(
            proof,
            &PqAuthorityInput::Trusted(&wrong_family_auth),
            &mut verify_scratch,
            &mut output,
        ),
        Err(ProfileEncodeError::InvalidVerification(
            mldsa::VerifyError::UnsupportedDescriptorProfile
        ))
    );
}

#[test]
fn missing_raw_address_variant_rejects_all_authorization_profiles_atomically() {
    let fixture = MortalFixture::pinned(None).without_raw_variant();
    let mut workspace = Vec::new();
    let proof_tx = fixture.open_proof(&mut workspace);

    let mut ed_seed = ed25519::Seed::ZERO;
    ed_seed.fill(&[0x31; 32]);
    let mut signing = fixture.open_signing(&proof_tx, &ed_seed.public_key().bytes);
    assert_eq!(signing.raw_address_tag(), Ok(None));

    let mut output = vec![MARKER; 6_000];
    assert_missing_raw_hashed_rejected(&mut signing, &mut output);
    assert_missing_raw_pq_rejected(&mut signing, &mut output);
    assert!(output.iter().all(|&byte| byte == MARKER));
    assert!(!signing.is_consumed());

    let mut message = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
    let message_len = signing.write_signing_message(&mut message).unwrap();
    let sig = ed_seed.sign(&message[..message_len]).unwrap().bytes;
    let required = signing.extrinsic_len(SigningScheme::Ed25519).unwrap();
    assert_eq!(signing.encode_ed25519(&sig, &mut output), Ok(required));
    assert!(signing.is_consumed());
}

/// Checks that both Hashed v1 encoders fail atomically with `MissingRawAddress`.
fn assert_missing_raw_hashed_rejected(signing: &mut SigningTransaction<'_, '_>, output: &mut [u8]) {
    let desc = hashed::Descriptor::try_new(HashedScheme::Sr25519, &[1; 32]).unwrap();
    let auth = hashed::Authority { descriptor: desc, generation: 0, expected_commitment: [1; 32] };
    let mut addr_raw = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    addr_raw[32] = hashed::VERSION;
    addr_raw[33] = hashed::SR25519_SCHEME_TAG;
    let sr_addr = hashed::SignerAddressRef::parse(&addr_raw).unwrap();
    assert_eq!(
        signing.encode_hashed_sr25519(sr_addr, &[0; 64], &HashedAuthority::Trusted(&auth), output),
        Err(ProfileEncodeError::MissingRawAddress)
    );
    addr_raw[33] = hashed::ED25519_SCHEME_TAG;
    let ed_addr = hashed::SignerAddressRef::parse(&addr_raw).unwrap();
    assert_eq!(
        signing.encode_hashed_ed25519(ed_addr, &[0; 64], &HashedAuthority::Trusted(&auth), output),
        Err(ProfileEncodeError::MissingRawAddress)
    );
}

/// Checks that ML-DSA-65, Falcon-512, and Falcon-1024 encoders fail atomically with
/// `MissingRawAddress`.
fn assert_missing_raw_pq_rejected(signing: &mut SigningTransaction<'_, '_>, output: &mut [u8]) {
    let mut mldsa_raw = Box::new([0_u8; mldsa::SIGNER_ADDRESS_BYTES]);
    mldsa_raw[32] = mldsa::VERSION;
    mldsa_raw[33] = mldsa::FIXED_ALGORITHM;
    let mldsa_proof = mldsa::SignerAddressRef::parse(mldsa_raw.as_slice()).unwrap();
    let mut mldsa_scratch = Box::new(VerifyScratch::EMPTY);
    assert_eq!(
        signing.encode_mldsa65(
            mldsa_proof,
            &PqAuthorityInput::StatelessFixed,
            &mut mldsa_scratch,
            output,
        ),
        Err(ProfileEncodeError::MissingRawAddress)
    );

    let mut f512_raw = Box::new([0_u8; falcon::SIGNER_ADDRESS_BYTES_512]);
    f512_raw[32] = falcon::VERSION;
    f512_raw[33] = falcon::FIXED_512_ALGORITHM;
    let f512_proof = SignerAddress512Ref::parse(f512_raw.as_slice()).unwrap();
    let mut f512_scratch = Box::new(VerifyScratch512::EMPTY);
    assert_eq!(
        signing.encode_falcon512(
            f512_proof,
            &PqAuthorityInput::StatelessFixed,
            &mut f512_scratch,
            output,
        ),
        Err(ProfileEncodeError::MissingRawAddress)
    );

    let mut f1024_raw = Box::new([0_u8; falcon::SIGNER_ADDRESS_BYTES_1024]);
    f1024_raw[32] = falcon::VERSION;
    f1024_raw[33] = falcon::FIXED_1024_ALGORITHM;
    let f1024_proof = SignerAddress1024Ref::parse(f1024_raw.as_slice()).unwrap();
    let mut f1024_scratch = Box::new(VerifyScratch1024::EMPTY);
    assert_eq!(
        signing.encode_falcon1024(
            f1024_proof,
            &PqAuthorityInput::StatelessFixed,
            &mut f1024_scratch,
            output,
        ),
        Err(ProfileEncodeError::MissingRawAddress)
    );
}
