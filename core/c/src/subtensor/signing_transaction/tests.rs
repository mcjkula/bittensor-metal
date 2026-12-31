//! Tests of the signing transaction exports over the pinned runtime: measurement, binding a proof
//! transaction to its mortal header and `LastRuntimeUpgrade`, views, and failure atomicity.

extern crate alloc;

use alloc::vec::Vec;
use core::{mem, ops};

use bittensor_crypto::{ed25519, secp256k1, sr25519};
use bittensor_metadata::proof::{verify, wire};
use bittensor_metadata::registry::{TypeDef, TypeId};
use bittensor_metadata::value::WalkError;
use bittensor_runtime::cursor::{CursorError, Decoder, ExtrinsicCursor, PartKind};
use bittensor_runtime::era::MortalEra;
use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::signed::in_place::{self, Placed};
use bittensor_runtime::signed::{self, MultiSignature, Signer};
use bittensor_subtensor::signing_transaction;
use vectors::metadata_proof::{self, OuterCall, ProofInput};
use vectors::table::{Cell, Row};
use vectors::{shield, signing};

use super::*;
use crate::metadata::tests::{self, Opened};
use crate::metadata::{open, proof_transaction};
use crate::subtensor::authorization::{
    HashedCommitment, HashedDescriptor, HashedSignerAddress, MlDsa65SignerAddress,
};
use crate::subtensor::signing_transaction::profile::{SigningHashedAuthority, SigningPqAuthority};

/// The byte a test fills an output with, to see that a failed call leaves it.
pub(crate) const MARKER: u8 = 0xA5;

/// `BT_SUBTENSOR_SIGNING_TRANSACTION_MORTALITY_IMMORTAL`.
const MORTALITY_IMMORTAL: u8 = 0;

/// The mortal fields of an immortal transaction's view.
const ZERO_MORTAL: MortalView = MortalView {
    encoded_header: Slice { ptr: ptr::null(), len: 0 },
    encoded_digest: Slice { ptr: ptr::null(), len: 0 },
    block_hash: [0; 32],
    parent_hash: [0; 32],
    state_root: [0; 32],
    extrinsics_root: [0; 32],
    number: 0,
    period: 0,
    death_exclusive: 0,
};

/// The decimals of the proof vectors' token.
pub(crate) const DECIMALS: u8 = 9;

/// The pallet and call indices of `MevShield::submit_encrypted` in the pinned metadata.
pub(crate) const SUBMIT_ENCRYPTED: [u8; 2] = [30, 1];

/// The offset of `CheckMetadataHash`'s `Option` in the vector's implicit values.
const METADATA_HASH_OFFSET: usize = 72;

/// The span of the `CheckGenesis` hash in the vector's implicit values, after the two versions.
const GENESIS_SPAN: ops::Range<usize> = 8..40;

/// The span of the `CheckEra` hash in the vector's implicit values, after the genesis hash.
pub(crate) const ERA_SPAN: ops::Range<usize> = 40..72;

/// The era period of the header vector's extension.
const PERIOD: u64 = 128;

/// No preimages.
const NO_PREIMAGES: CallPreimageInputSlice = CallPreimageInputSlice { ptr: ptr::null(), len: 0 };

/// No scratch.
const NO_SCRATCH: Scratch = Scratch { ptr: ptr::null_mut(), len: 0 };

/// No workspace.
const NO_WORKSPACE: MutSlice = MutSlice { ptr: ptr::null_mut(), len: 0 };

/// The remark the retained signing tests sign.
const REMARK: [u8; 3] = [0, 0, 0];

/// A word of marker bytes.
const MARKER_WORD: u64 = u64::from_le_bytes([MARKER; 8]);

/// A word of the bytes the fixture fills its proof scratch with.
const SCRATCH_WORD: u64 = u64::from_le_bytes([0x5A; 8]);

/// A measurement of marker bytes.
pub(crate) const UNTOUCHED: SigningTransactionMeasurement = SigningTransactionMeasurement {
    workspace: usize::from_le_bytes([MARKER; size_of::<usize>()]),
    scratch: usize::from_le_bytes([MARKER; size_of::<usize>()]),
    signed_extrinsic_ed25519: usize::from_le_bytes([MARKER; size_of::<usize>()]),
    signed_extrinsic_sr25519: usize::from_le_bytes([MARKER; size_of::<usize>()]),
    signed_extrinsic_ecdsa: usize::from_le_bytes([MARKER; size_of::<usize>()]),
};

/// The tags of the address and of the ed25519, sr25519 and ECDSA signatures in the pinned
/// metadata.
pub(crate) const PINNED_TAGS: [u8; 4] = [0, 0, 1, 2];

/// The tags [`variant_indices_changed`] gives the address and the signatures.
const CHANGED_TAGS: [u8; 4] = [17, 21, 22, 23];

/// The schemes, in header order.
pub(crate) const SCHEMES: [SigningScheme; 3] =
    [SigningScheme::Ed25519, SigningScheme::Sr25519, SigningScheme::Ecdsa];

/// Whether a fixture's transaction has the header vector's mortal era or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Era {
    /// The header vector's era.
    Mortal,
    /// No era.
    Immortal,
}

/// A test signer for one signature scheme.
pub(crate) enum TestSigner {
    /// An ed25519 seed.
    Ed25519(ed25519::Seed),
    /// An sr25519 keypair from a mini secret.
    Sr25519(sr25519::Keypair),
    /// A secp256k1 private key.
    Ecdsa(secp256k1::PrivateKey),
}

/// A signature of one scheme.
#[derive(Debug, Clone, Copy)]
pub(crate) enum TestSignature {
    /// An ed25519 signature.
    Ed25519(Ed25519Signature),
    /// An sr25519 signature.
    Sr25519(Sr25519Signature),
    /// A recoverable ECDSA signature.
    Ecdsa(EcdsaSignature),
}

/// A proof transaction handle in a workspace the fixture owns, over values it owns.
pub(crate) struct Proven {
    /// The proof, the call and the extension and implicit values.
    values: [Vec<u8>; 4],
    /// The workspace, in words for the handle's alignment.
    workspace: Vec<u64>,
    /// The handle the init export returned.
    handle: Option<NonNull<ProofTransaction>>,
}

/// The header vector's header and proof nodes.
pub(crate) struct Header {
    /// The header.
    encoded: Vec<u8>,
    /// The proof nodes of `System::LastRuntimeUpgrade`.
    nodes: Vec<Vec<u8>>,
    /// The nodes, lent.
    slices: Vec<Slice>,
}

/// The arguments of one init call.
#[derive(Clone, Copy)]
struct Init<'call> {
    /// The proof transaction.
    transaction: Option<NonNull<ProofTransaction>>,
    /// The signer.
    account: &'call AccountId32,
    /// The header.
    header: Slice,
    /// The proof nodes.
    nodes: SliceSlice,
    /// The scratch.
    scratch: Scratch,
    /// The workspace.
    workspace: MutSlice,
}

/// The fields of a mortality view, for comparison.
#[derive(Debug, PartialEq, Eq)]
struct ViewFields {
    /// The kind.
    kind: u8,
    /// The gap.
    gap: [u8; VIEW_GAP],
    /// The block hash, the parent hash, the state root and the extrinsics root.
    hashes: [[u8; 32]; 4],
    /// The number, the period and the first block past the era.
    numbers: [u64; 3],
    /// The address and length of the header and of its digest.
    slices: [usize; 4],
}

/// An init call that fails over a fixed signing transaction, binding and workspace.
struct Failing<'call> {
    /// The binding every attempt starts from.
    binding: Init<'call>,
    /// The signing transaction the out-parameter holds before each attempt.
    signing: Option<NonNull<SigningTransaction>>,
    /// The measurement the out-parameter holds before each attempt.
    measurement: SigningTransactionMeasurement,
    /// The workspace's bytes before each attempt.
    before: Vec<u8>,
}

/// A signing transaction over a call of the pinned runtime in fixture-owned buffers.
pub(crate) struct Signing {
    /// The proof transaction.
    proven: Proven,
    /// The header and its proof nodes; empty for an immortal transaction.
    header: Header,
    /// The preimages the transaction binds.
    inputs: Vec<CallPreimageInput>,
    /// The signing workspace.
    workspace: Vec<u64>,
    /// The handle the init export returned.
    handle: Option<NonNull<SigningTransaction>>,
    /// The proof scratch.
    scratch: Vec<u64>,
    /// What the init export measured.
    measurement: SigningTransactionMeasurement,
}

impl Proven {
    /// Binds `values` in a new workspace.
    pub(crate) fn of(values: [Vec<u8>; 4]) -> Self {
        let mut proven = Self { values, workspace: Vec::new(), handle: None };
        let required = proven.workspace_len();
        proven.workspace = words(required);
        assert_eq!(proven.init(), Status::Ok);
        proven
    }

    /// The handle.
    pub(crate) const fn handle(&self) -> Option<NonNull<ProofTransaction>> {
        self.handle
    }

    /// Whether no signing transaction holds the transaction.
    pub(crate) fn available(&self) -> bool {
        // SAFETY: init wrote the handle, and its workspace outlives the call.
        let (bound, _) =
            unsafe { proof_transaction::admitted_transaction(self.handle(), []) }.unwrap();
        // SAFETY: as above.
        unsafe { bound.require_available() }.is_ok()
    }

    /// The owner byte after the handle.
    pub(crate) fn owner(&self) -> u8 {
        let mut bytes = self.workspace.iter().flat_map(|word| word.to_le_bytes());
        bytes.nth(handle::PROOF_TRANSACTION_HANDLE_BYTES).unwrap()
    }

    /// The proof, the call and the extension and implicit values.
    pub(crate) const fn values(&self) -> &[Vec<u8>; 4] {
        &self.values
    }

    /// The workspace.
    pub(crate) fn workspace(&self) -> &[u64] {
        &self.workspace
    }

    /// The proof, the call and the extension and implicit values, to change.
    pub(crate) const fn values_mut(&mut self) -> &mut [Vec<u8>; 4] {
        &mut self.values
    }

    /// The workspace the init export requires.
    fn workspace_len(&self) -> usize {
        let [proof, call, extension, implicit] = &self.values;
        let (mut required, mut handle) = (0_usize, None);
        // SAFETY: every buffer outlives the call.
        let status = unsafe {
            open::bt_metadata_proof_transaction_init(
                lent(proof),
                lent(call),
                lent(extension),
                lent(implicit),
                NO_WORKSPACE,
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!(status, Status::InsufficientWorkspace);
        required
    }

    /// Runs the init export again in the workspace, as the test reuses one.
    fn init(&mut self) -> Status {
        let [proof, call, extension, implicit] = &self.values;
        let len = self.workspace.len().saturating_mul(size_of::<u64>());
        let room = MutSlice { ptr: self.workspace.as_mut_ptr().cast(), len };
        let mut required = 0;
        // SAFETY: every buffer outlives the call.
        unsafe {
            open::bt_metadata_proof_transaction_init(
                lent(proof),
                lent(call),
                lent(extension),
                lent(implicit),
                room,
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut self.handle)),
            )
        }
    }
}

impl Clone for Header {
    fn clone(&self) -> Self {
        let nodes = self.nodes.clone();
        let slices = nodes.iter().map(|node| lent(node)).collect();
        Self { encoded: self.encoded.clone(), nodes, slices }
    }
}

impl Header {
    /// The header vector's.
    pub(crate) fn vector() -> Self {
        let row = signing::TRANSACTION.rows().next().unwrap();
        let cell = row.get("last_runtime_upgrade_proof_nodes").unwrap();
        let nodes: Vec<Vec<u8>> = cell.items().map(bytes_of_cell).collect();
        let slices = nodes.iter().map(|node| lent(node)).collect();
        Self { encoded: field(&row, "encoded_header"), nodes, slices }
    }

    /// No header and no proof nodes.
    pub(crate) const fn none() -> Self {
        Self { encoded: Vec::new(), nodes: Vec::new(), slices: Vec::new() }
    }

    /// Flips the low bit of the first byte of the first proof node, and lends every node again:
    /// the write ends the borrow the lent slices held.
    fn flip_first_node(&mut self) {
        self.nodes[0][0] ^= 1;
        // reason: one slice is lent for each node.
        for (slice, node) in self.slices.iter_mut().zip(&self.nodes) {
            *slice = lent(node);
        }
    }

    /// The node slices, `count` of them.
    const fn nodes(&self, count: usize) -> SliceSlice {
        SliceSlice { ptr: self.slices.as_ptr(), len: count }
    }
}

impl Init<'_> {
    /// Calls the init export, measuring only when `out` is `None`.
    fn call(
        &self,
        measurement: &mut SigningTransactionMeasurement,
        output: Option<&mut Option<NonNull<SigningTransaction>>>,
    ) -> Status {
        let input = SigningTransactionInput {
            account: *self.account,
            encoded_header: self.header,
            last_runtime_upgrade_proof_nodes: self.nodes,
            preimage_calls: NO_PREIMAGES,
        };
        // SAFETY: every buffer outlives the call.
        unsafe {
            bt_subtensor_signing_transaction_init(
                self.transaction,
                Some(NonNull::from(&input)),
                self.scratch,
                self.workspace,
                Some(NonNull::from(measurement)),
                output.map(NonNull::from),
            )
        }
    }

    /// The same call over `transaction`.
    const fn over(self, transaction: Option<NonNull<ProofTransaction>>) -> Self {
        Self {
            transaction,
            account: self.account,
            header: self.header,
            nodes: self.nodes,
            scratch: self.scratch,
            workspace: self.workspace,
        }
    }

    /// The same call with `scratch` and `workspace`.
    const fn within(self, scratch: Scratch, workspace: MutSlice) -> Self {
        Self {
            transaction: self.transaction,
            account: self.account,
            header: self.header,
            nodes: self.nodes,
            scratch,
            workspace,
        }
    }

    /// The same call with `header`.
    const fn under(self, header: Slice) -> Self {
        Self {
            transaction: self.transaction,
            account: self.account,
            header,
            nodes: self.nodes,
            scratch: self.scratch,
            workspace: self.workspace,
        }
    }
}

impl ViewFields {
    /// The fields of `view`.
    fn of(view: &MortalityView) -> Self {
        let mortal = view.mortal;
        Self {
            kind: view.kind,
            gap: view.gap,
            hashes: [
                mortal.block_hash,
                mortal.parent_hash,
                mortal.state_root,
                mortal.extrinsics_root,
            ],
            numbers: [mortal.number, mortal.period, mortal.death_exclusive],
            slices: [
                mortal.encoded_header.ptr.addr(),
                mortal.encoded_header.len,
                mortal.encoded_digest.ptr.addr(),
                mortal.encoded_digest.len,
            ],
        }
    }
}

impl Failing<'_> {
    /// The status of an init over `failed` with `encoded` as the header, the first `count` of
    /// `header`'s nodes and `transaction`, which leaves `failed` and the out-parameter.
    fn status(
        &self,
        failed: &mut [u64],
        header: &Header,
        encoded: &[u8],
        count: usize,
        transaction: Option<NonNull<ProofTransaction>>,
    ) -> Status {
        let attempt = Init {
            transaction,
            account: self.binding.account,
            header: lent(encoded),
            nodes: header.nodes(count),
            scratch: self.binding.scratch,
            workspace: workspace_of(failed, self.measurement.workspace),
        };
        let mut output = self.signing;
        let mut reported = self.measurement;
        let status = attempt.call(&mut reported, Some(&mut output));
        assert_eq!(output, self.signing);
        assert_eq!(bytes_of(failed), self.before);
        status
    }
}

impl TestSigner {
    /// The signer of `scheme` whose secret is `byte` repeated.
    pub(crate) fn of(scheme: SigningScheme, byte: u8) -> Self {
        match scheme {
            SigningScheme::Ed25519 => {
                let mut seed = ed25519::Seed::ZERO;
                seed.fill(&[byte; 32]);
                Self::Ed25519(seed)
            }
            SigningScheme::Sr25519 => {
                let mut keypair = sr25519::Keypair::ZERO;
                keypair.expand(&[byte; 32]);
                Self::Sr25519(keypair)
            }
            SigningScheme::Ecdsa => {
                let mut key = secp256k1::PrivateKey::ZERO;
                key.fill(&[byte; 32]);
                Self::Ecdsa(key)
            }
        }
    }

    /// The signer's account.
    pub(crate) fn account(&self) -> AccountId32 {
        let bytes = match self {
            Self::Ed25519(seed) => seed.public_key().bytes,
            Self::Sr25519(keypair) => keypair.public_key().bytes,
            Self::Ecdsa(key) => {
                let public = secp256k1::public_key(key).unwrap();
                let mut account = [0_u8; 32];
                hash::blake2_256(&public, &mut account);
                account
            }
        };
        AccountId32 { bytes }
    }

    /// The signature of `message`.
    pub(crate) fn sign(&self, message: &[u8]) -> TestSignature {
        match self {
            Self::Ed25519(seed) => TestSignature::Ed25519(Ed25519Signature {
                bytes: seed.sign(message).unwrap().bytes,
            }),
            Self::Sr25519(keypair) => {
                let mut bytes = [0_u8; 64];
                let input = sr25519::SignInput { context: b"substrate", message };
                keypair.sign(&input, &[0x24; 32], &mut bytes).unwrap();
                TestSignature::Sr25519(Sr25519Signature { bytes })
            }
            Self::Ecdsa(key) => {
                let mut digest = [0_u8; 32];
                hash::blake2_256(message, &mut digest);
                let signed = secp256k1::sign(key, &digest).unwrap();
                TestSignature::Ecdsa(EcdsaSignature { bytes: signed.encode() })
            }
        }
    }
}

impl Signing {
    /// The signing transaction of `call` over `metadata` for `account`, or the status the
    /// measurement returns when it is not `InsufficientWorkspace`.
    pub(crate) fn of(
        metadata_bytes: &[u8],
        account: &AccountId32,
        call: &[u8],
        inputs: &[CallPreimageInput],
        era: Era,
    ) -> Result<Self, Status> {
        Self::prepared(metadata_bytes, call, inputs, era, None).bound_to(account)
    }

    /// The fixture before its init: the proof of `call` with the header vector's values, its
    /// era taken out for an immortal transaction, and the metadata digest put in; with `outer`,
    /// the proof also covers the `MevShield` call of a Shield transaction with those outer
    /// extension and implicit values.
    pub(crate) fn prepared(
        metadata_bytes: &[u8],
        call: &[u8],
        inputs: &[CallPreimageInput],
        era: Era,
        outer: Option<&[Vec<u8>; 2]>,
    ) -> Self {
        let row = signing::TRANSACTION.rows().next().unwrap();
        let mut extension = field(&row, "extension");
        let mut implicit = field(&row, "implicit");
        if era == Era::Immortal {
            extension = [&[0_u8][..], &extension[2..]].concat();
            let genesis: [u8; 32] = array(&implicit[GENESIS_SPAN]);
            *<&mut [u8; 32]>::try_from(&mut implicit[ERA_SPAN]).unwrap() = genesis;
        }
        let header = match era {
            Era::Mortal => Header::vector(),
            Era::Immortal => Header::none(),
        };
        Self::sealed(metadata_bytes, [Vec::from(call), extension, implicit], header, inputs, outer)
    }

    /// The fixture of `values`, the proof, the call and the extension and implicit values, and
    /// `header` before its init.
    pub(crate) fn proved(
        values: [Vec<u8>; 4],
        header: Header,
        inputs: &[CallPreimageInput],
    ) -> Self {
        Self {
            proven: Proven::of(values),
            header,
            inputs: Vec::from(inputs),
            workspace: Vec::new(),
            handle: None,
            scratch: Vec::new(),
            measurement: UNTOUCHED,
        }
    }

    /// Calls the init export over the fixture's proof transaction, header and preimages.
    pub(crate) fn init(
        &self,
        account: &AccountId32,
        scratch: Scratch,
        workspace: MutSlice,
        measurement: &mut SigningTransactionMeasurement,
        output: Option<&mut Option<NonNull<SigningTransaction>>>,
    ) -> Status {
        let preimages = CallPreimageInputSlice {
            ptr: if self.inputs.is_empty() { ptr::null() } else { self.inputs.as_ptr() },
            len: self.inputs.len(),
        };
        let encoded = if self.header.encoded.is_empty() {
            Slice { ptr: ptr::null(), len: 0 }
        } else {
            lent(&self.header.encoded)
        };
        let nodes = SliceSlice {
            ptr: if self.header.slices.is_empty() {
                ptr::null()
            } else {
                self.header.slices.as_ptr()
            },
            len: self.header.slices.len(),
        };
        let input = SigningTransactionInput {
            account: *account,
            encoded_header: encoded,
            last_runtime_upgrade_proof_nodes: nodes,
            preimage_calls: preimages,
        };
        // SAFETY: every buffer outlives the call.
        unsafe {
            bt_subtensor_signing_transaction_init(
                self.proven.handle(),
                Some(NonNull::from(&input)),
                scratch,
                workspace,
                Some(NonNull::from(measurement)),
                output.map(NonNull::from),
            )
        }
    }

    /// The fixture of the same proof transaction values, header and preimages before its init;
    /// the proof is not generated again.
    pub(crate) fn copied(&self) -> Self {
        Self::proved(self.proven.values.clone(), self.header.clone(), &self.inputs)
    }

    /// The signing transaction.
    pub(crate) const fn handle(&self) -> Option<NonNull<SigningTransaction>> {
        self.handle
    }

    /// The proof transaction.
    pub(crate) const fn proven(&self) -> &Proven {
        &self.proven
    }

    /// The signing workspace.
    pub(crate) fn workspace(&self) -> &[u64] {
        &self.workspace
    }

    /// What the init export measured.
    pub(crate) const fn measurement(&self) -> SigningTransactionMeasurement {
        self.measurement
    }

    /// A fresh proof transaction over the same values, and `inputs` as the preimages.
    pub(crate) fn rebound(&mut self, inputs: Vec<CallPreimageInput>) {
        self.proven = Proven::of(self.proven.values.clone());
        self.inputs = inputs;
    }

    /// The proof transaction, to change.
    pub(crate) const fn proven_mut(&mut self) -> &mut Proven {
        &mut self.proven
    }

    /// The fixture measured and bound for `account`, or the status the measurement returns when
    /// it is not `InsufficientWorkspace`.
    pub(crate) fn bound_to(mut self, account: &AccountId32) -> Result<Self, Status> {
        let measured = self.measure(account);
        if measured != Status::InsufficientWorkspace {
            return Err(measured);
        }
        let bound = self.bind(account);
        if bound != Status::Ok {
            return Err(bound);
        }
        Ok(self)
    }

    /// The fixture of `values`, the call and the extension and implicit values, and `header`
    /// before its init: their proof over `metadata_bytes`, which also covers the `MevShield`
    /// call of a Shield transaction with the extension and implicit values of `outer`, and the
    /// metadata digest put in.
    fn sealed(
        metadata_bytes: &[u8],
        values: [Vec<u8>; 3],
        header: Header,
        inputs: &[CallPreimageInput],
        outer: Option<&[Vec<u8>; 2]>,
    ) -> Self {
        let [call, extension, mut implicit] = values;
        let shield = outer.map(|[outer_extension, outer_implicit]| OuterCall {
            call: SUBMIT_ENCRYPTED,
            extension: outer_extension,
            implicit: outer_implicit,
        });
        let (proof, digest) = tests::recorded_proof(&ProofInput {
            metadata: metadata_bytes,
            root: None,
            value: &call,
            extension: &extension,
            implicit: &implicit,
            outer: shield,
            decimals: DECIMALS,
            token_symbol: b"TAO",
        });
        let digest_at = implicit.len().checked_sub(digest.len()).unwrap();
        assert_eq!(implicit.get(digest_at.checked_sub(1).unwrap()), Some(&1));
        *<&mut [u8; 32]>::try_from(&mut implicit[digest_at..]).unwrap() = digest;
        Self::proved([proof, call, extension, implicit], header, inputs)
    }

    /// Measures the transaction and, once it is measured, takes its workspace and scratch.
    fn measure(&mut self, account: &AccountId32) -> Status {
        let mut measurement = UNTOUCHED;
        let status = self.init(account, NO_SCRATCH, NO_WORKSPACE, &mut measurement, None);
        if status == Status::InsufficientWorkspace {
            self.measurement = measurement;
            self.workspace = alloc::vec![MARKER_WORD; measurement.workspace.div_ceil(8)];
            self.scratch = alloc::vec![SCRATCH_WORD; measurement.scratch.div_ceil(8)];
        } else {
            assert_eq!(measurement, UNTOUCHED);
        }
        status
    }

    /// Binds the transaction in its workspace, after a workspace one byte short is refused.
    fn bind(&mut self, account: &AccountId32) -> Status {
        let measurement = self.measurement;
        let scratch = scratch_of(&mut self.scratch, measurement.scratch);
        let workspace_bytes = bytes_of(&self.workspace);
        let short_len = measurement.workspace.checked_sub(1).unwrap();
        let short = workspace_of(&mut self.workspace, short_len);
        let mut reported = UNTOUCHED;
        let mut output = None;
        let refused = self.init(account, scratch, short, &mut reported, Some(&mut output));
        assert_eq!(refused, Status::InsufficientWorkspace);
        assert_eq!(reported, measurement);
        assert!(output.is_none());
        assert_eq!(bytes_of(&self.workspace), workspace_bytes);
        let room = MutSlice { ptr: self.workspace.as_mut_ptr().cast(), len: measurement.workspace };
        let status = self.init(account, scratch, room, &mut reported, Some(&mut output));
        if status == Status::Ok {
            assert_eq!(output.map(NonNull::addr), NonNull::new(room.ptr).map(NonNull::addr));
            self.handle = output;
        }
        status
    }

    /// The signed extrinsic length of `scheme`.
    const fn required(&self, scheme: SigningScheme) -> usize {
        match scheme {
            SigningScheme::Ed25519 => self.measurement.signed_extrinsic_ed25519,
            SigningScheme::Sr25519 => self.measurement.signed_extrinsic_sr25519,
            SigningScheme::Ecdsa => self.measurement.signed_extrinsic_ecdsa,
        }
    }
}

/// The zero account.
pub(crate) const ZERO_ACCOUNT: AccountId32 = AccountId32 { bytes: [0; 32] };

/// The name the mortal era's variant 38 is refused with end to end; `subtensor`'s signing tests
/// refuse every misnamed variant.
const MISNAMED: &[u8] = b"Mortal37";

/// The accepted era tags signed end to end: the first, which has the smallest period, one more
/// of that period, the first and the last of the largest period. `subtensor`'s signing tests
/// check every accepted tag against the pinned variants and its birth.
const BOUND_TAGS: [u8; 4] = [0x01, 0x11, 0x0F, 0xFF];

/// The block the refused transactions' inner era starts at.
const MISNAMED_BIRTH: u32 = 7_499_906;

/// The block each accepted era's birth is taken below.
const NEAR_BLOCK: u64 = 7_500_000;

/// The pinned metadata's mortal era variant at index 0x26: its name's offset and the era type.
struct Mortal38 {
    /// The era type.
    era_type: TypeId,
    /// The offset of the name, after its length byte.
    offset: usize,
}

impl Mortal38 {
    /// The pinned metadata's.
    fn pinned() -> Self {
        let metadata = Opened::spec452_v16().metadata();
        let mut extensions = metadata.transaction_extension_cursor().unwrap();
        let mut wrapper = None;
        while let Some(extension) = extensions.next(&metadata).unwrap() {
            if extension.identifier == b"CheckMortality" {
                wrapper = Some(extension.ty);
            }
        }
        let wrapper_type = metadata.resolve(wrapper.unwrap()).unwrap().type_def;
        let TypeDef::Composite(fields) = wrapper_type else { panic!("CheckMortality is a struct") };
        let era_type = fields.iter().next().unwrap().unwrap().ty;
        let name = metadata.variant_name(era_type, 0x26).unwrap();
        assert_eq!(name, b"Mortal38");
        let offset = name
            .as_ptr()
            .addr()
            .checked_sub(vectors::metadata::SUBTENSOR_SPEC452_V16.as_ptr().addr())
            .unwrap();
        let length_at = offset.checked_sub(1).unwrap();
        assert_eq!(
            usize::from(vectors::metadata::SUBTENSOR_SPEC452_V16[length_at]),
            name.len().checked_mul(4).unwrap()
        );
        Self { era_type, offset }
    }

    /// The pinned metadata with the variant's name replaced by `Mortal37`, and the variant at
    /// index 37 renamed to `Mortal38`.
    fn renamed(&self) -> Vec<u8> {
        let length_at = self.offset.checked_sub(1).unwrap();
        let after = self.offset.checked_add(b"Mortal38".len()).unwrap();
        let length = u8::try_from(MISNAMED.len().checked_mul(4).unwrap()).unwrap();
        let mut changed = [
            &vectors::metadata::SUBTENSOR_SPEC452_V16[..length_at],
            &[length],
            MISNAMED,
            &vectors::metadata::SUBTENSOR_SPEC452_V16[after..],
        ]
        .concat();
        let metadata = Opened::spec452_v16().metadata();
        let other = metadata.variant_name(self.era_type, 37).unwrap();
        let at = other
            .as_ptr()
            .addr()
            .checked_sub(vectors::metadata::SUBTENSOR_SPEC452_V16.as_ptr().addr())
            .unwrap();
        overwrite(&mut changed[at..], b"Mortal38");
        changed
    }
}

/// The extrinsic version no signing transaction signs.
const VERSION_FIVE: u8 = 5;

/// `source` with every occurrence of `from` overwritten by `to`, which has the same length; at
/// least one occurrence is required.
pub(crate) fn replaced(source: &[u8], from: &[u8], to: &[u8]) -> Vec<u8> {
    assert_eq!(from.len(), to.len());
    let mut changed = Vec::from(source);
    let mut occurrences = 0_usize;
    let mut at = 0_usize;
    while let Some(rest) = changed.get_mut(at..) {
        if rest.starts_with(from) {
            overwrite(rest, to);
            occurrences = occurrences.checked_add(1).unwrap();
            at = at.checked_add(from.len()).unwrap();
        } else {
            at = at.checked_add(1).unwrap();
        }
    }
    assert_ne!(occurrences, 0);
    changed
}

/// Overwrites the start of `bytes` with `with`.
pub(crate) fn overwrite(bytes: &mut [u8], with: &[u8]) {
    assert!(bytes.len() >= with.len());
    // reason: `bytes` is at least as long as `with`.
    for (slot, &byte) in bytes.iter_mut().zip(with) {
        *slot = byte;
    }
}

/// The bytes of a hex cell.
pub(crate) fn bytes_of_cell(cell: Cell) -> Vec<u8> {
    let mut output = alloc::vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// The bytes of the field `name` of `row`.
pub(crate) fn field(row: &Row, name: &str) -> Vec<u8> {
    bytes_of_cell(row.get(name).unwrap())
}

/// The array `bytes` holds.
fn array<const N: usize>(bytes: &[u8]) -> [u8; N] {
    <[u8; N]>::try_from(bytes).unwrap()
}

/// The slice that lends `bytes`.
pub(crate) const fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

/// Words of zero bytes holding at least `len` bytes.
pub(crate) fn words(len: usize) -> Vec<u64> {
    alloc::vec![0_u64; len.div_ceil(size_of::<u64>())]
}

/// The proof of `values` the generator writes over the pinned metadata with `token_symbol`,
/// and the metadata digest.
fn proof_of(values: &[Vec<u8>; 3], token_symbol: &[u8]) -> (Vec<u8>, [u8; 32]) {
    let [call, extension, implicit] = values;
    tests::recorded_proof(&tests::transaction_input(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &[call, extension, implicit],
        token_symbol,
    ))
}

/// The scratch `words` lends.
fn scratch_of(words: &mut [u64], len: usize) -> Scratch {
    Scratch { ptr: words.as_mut_ptr().cast(), len }
}

/// The workspace `words` lends.
fn workspace_of(words: &mut [u64], len: usize) -> MutSlice {
    MutSlice { ptr: words.as_mut_ptr().cast(), len }
}

/// The bytes of `words`.
pub(crate) fn bytes_of(words: &[u64]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

#[test]
fn the_handle_fits_transaction_end() {
    let expected = if size_of::<usize>() == 8 { 168 } else { 128 };
    assert_eq!(TRANSACTION_END, expected);
    assert_eq!(bt_subtensor_signing_transaction_workspace_align(), 8);
}

#[test]
fn align_workspace_offset_rounds_up_and_fails_closed() {
    let alignment = PREIMAGE_ALIGNMENT;
    assert_eq!(align_workspace_offset(0), Some(0));
    assert_eq!(align_workspace_offset(1), Some(alignment));
    assert_eq!(align_workspace_offset(alignment), Some(alignment));
    assert_eq!(align_workspace_offset(alignment + 1), Some(2 * alignment));
    assert_eq!(
        align_workspace_offset(usize::MAX - alignment + 1),
        Some(usize::MAX - alignment + 1)
    );
    assert_eq!(align_workspace_offset(usize::MAX - alignment + 2), None);
    assert_eq!(align_workspace_offset(usize::MAX), None);
}

#[test]
#[expect(clippy::too_many_lines, reason = "end-to-end binding and signing flow in sequence")]
fn subtensor_signing_transaction_binds_its_proof_mortal_header_and_last_runtime_upgrade() {
    let current = metadata_proof::CURRENT.rows().next().unwrap();
    let row = signing::TRANSACTION.rows().next().unwrap();
    let call = field(&current, "call");
    let extension = field(&row, "extension");
    let implicit = field(&row, "implicit");
    let expected_digest: [u8; 32] = array(&implicit[METADATA_HASH_OFFSET + 1..]);
    let values = [call.clone(), extension.clone(), implicit.clone()];
    let (proof, digest) = proof_of(&values, b"TAO");
    assert_eq!(digest, expected_digest);
    let mut proven = Proven::of([proof.clone(), call.clone(), extension.clone(), implicit.clone()]);
    let mut header = Header::vector();
    let all = header.slices.len();
    let account = AccountId32 { bytes: [0; 32] };
    let mut measurement = UNTOUCHED;
    let measuring = Init {
        transaction: proven.handle(),
        account: &account,
        header: lent(&header.encoded),
        nodes: header.nodes(all),
        scratch: NO_SCRATCH,
        workspace: NO_WORKSPACE,
    };
    assert_eq!(measuring.call(&mut measurement, None), Status::InsufficientWorkspace);
    let mut scratch_words = words(measurement.scratch);
    let scratch = scratch_of(&mut scratch_words, measurement.scratch);
    let mut workspace = words(measurement.workspace);
    let room = workspace_of(&mut workspace, measurement.workspace);

    // A proof whose token symbol differs has its own digest, which the implicit values carry.
    let (changed_proof, changed_digest) = proof_of(&values, b"UAO");
    assert_ne!(changed_digest, expected_digest);
    let mut changed_implicit = implicit.clone();
    assert_eq!(changed_implicit.get(METADATA_HASH_OFFSET), Some(&1));
    assert_eq!(changed_implicit.len(), METADATA_HASH_OFFSET + 1 + changed_digest.len());
    changed_implicit.truncate(METADATA_HASH_OFFSET + 1);
    changed_implicit.extend_from_slice(&changed_digest);
    let changed = Proven::of([changed_proof, call.clone(), extension.clone(), changed_implicit]);
    let mut consistent = UNTOUCHED;
    let changed_measuring = measuring.over(changed.handle());
    assert_eq!(changed_measuring.call(&mut consistent, None), Status::InsufficientWorkspace);
    assert_eq!(consistent, measurement);
    assert!(changed.available());
    let mut changed_signing = None;
    let changed_binding = changed_measuring.within(scratch, room);
    assert_eq!(changed_binding.call(&mut consistent, Some(&mut changed_signing)), Status::Ok);
    assert!(!changed.available());
    let mut reconstructed = [MARKER; 32];
    // SAFETY: the handle is one init wrote, and the output is valid for a write.
    let status = unsafe {
        open::bt_metadata_proof_transaction_digest(
            changed.handle(),
            Some(NonNull::from(&mut reconstructed).cast()),
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!(reconstructed, changed_digest);

    // A short workspace reports the measurement and leaves the workspace.
    let mut short = alloc::vec![MARKER_WORD; measurement.workspace.div_ceil(8)];
    let short_bytes = bytes_of(&short);
    let short_room = workspace_of(&mut short, measurement.workspace - 1);
    let mut short_required = UNTOUCHED;
    let mut none = None;
    let short_binding = measuring.within(scratch, short_room);
    assert_eq!(
        short_binding.call(&mut short_required, Some(&mut none)),
        Status::InsufficientWorkspace
    );
    assert_eq!(short_required, measurement);
    assert!(none.is_none());
    assert_eq!(bytes_of(&short), short_bytes);
    short_required = UNTOUCHED;
    assert_eq!(short_binding.call(&mut short_required, None), Status::InsufficientWorkspace);
    assert_eq!(short_required, measurement);
    assert_eq!(bytes_of(&short), short_bytes);

    // Measuring with a workspace large enough is an invalid argument and writes nothing.
    workspace.fill(MARKER_WORD);
    let filled = bytes_of(&workspace);
    let mut denied = UNTOUCHED;
    let denying = measuring.within(scratch, workspace_of(&mut workspace, measurement.workspace));
    assert_eq!(denying.call(&mut denied, None), Status::InvalidArgument);
    assert_eq!(bytes_of(&workspace), filled);
    assert_eq!(denied, UNTOUCHED);

    let binding = measuring.within(scratch, workspace_of(&mut workspace, measurement.workspace));
    let mut signing = None;
    assert_eq!(binding.call(&mut measurement, Some(&mut signing)), Status::Ok);
    assert_eq!(signing.map(NonNull::addr), NonNull::new(workspace.as_mut_ptr()).map(NonNull::addr));
    assert_eq!(proven.owner(), 1);
    let (status_2, mortality) = view(signing);
    assert_eq!(status_2, Status::Ok);
    assert_eq!(mortality.kind, MORTALITY_MORTAL);
    let mortal = mortality.mortal;
    let mut returned = AccountId32 { bytes: [MARKER; 32] };
    // SAFETY: the signing transaction is one init wrote, and the output is valid for a write.
    let status_3 = unsafe {
        bt_subtensor_signing_transaction_account(signing, Some(NonNull::from(&mut returned)))
    };
    assert_eq!(status_3, Status::Ok);
    assert_eq!(returned.bytes, account.bytes);
    assert_eq!(mortal.encoded_header.ptr, header.encoded.as_ptr());
    assert_eq!(mortal.encoded_header.len, header.encoded.len());
    // SAFETY: the digest lies in the header, which outlives the read.
    let digest_bytes =
        unsafe { slice::from_raw_parts(mortal.encoded_digest.ptr, mortal.encoded_digest.len) };
    assert_eq!(digest_bytes, field(&row, "encoded_digest"));
    assert_eq!(mortal.block_hash, array::<32>(&field(&row, "block_hash")));
    assert_eq!(mortal.parent_hash, array::<32>(&field(&row, "parent_hash")));
    assert_eq!(mortal.state_root, array::<32>(&field(&row, "state_root")));
    assert_eq!(mortal.extrinsics_root, array::<32>(&field(&row, "extrinsics_root")));
    let number = u64::try_from(row.get("block_number").unwrap().parse_unsigned().unwrap()).unwrap();
    assert_eq!(mortal.number, number);
    assert_eq!(mortal.period, PERIOD);
    assert_eq!(mortal.death_exclusive, mortal.number + mortal.period);

    // The view reads the handle, not the proof nodes or the scratch.
    header.flip_first_node();
    // reason: written through the lent carrier, which the later calls still lend; a write
    // through `scratch_words` would end its borrow.
    // SAFETY: the carrier addresses `scratch.len` bytes of `scratch_words`, which outlive it.
    unsafe { scratch.ptr.write_bytes(MARKER, scratch.len) };
    let (status_4, again) = view(signing);
    assert_eq!(status_4, Status::Ok);
    assert_eq!(ViewFields::of(&again), ViewFields::of(&mortality));
    header.flip_first_node();

    // A moved handle does not hold its own address.
    let mut moved = workspace.clone();
    let moved_handle = NonNull::new(moved.as_mut_ptr().cast());
    assert_eq!(view(moved_handle).0, Status::InvalidArgument);

    // Every failure leaves the workspace and the out-parameter.
    assert_eq!(proven.init(), Status::Ok);
    let mut failed = alloc::vec![MARKER_WORD; workspace.len()];
    let failing = Failing {
        binding: measuring.within(scratch, NO_WORKSPACE),
        signing,
        measurement,
        before: bytes_of(&failed),
    };
    for length in 0..header.encoded.len() {
        let truncated = Vec::from(&header.encoded[..length]);
        let status_6 = failing.status(&mut failed, &header, &truncated, all, proven.handle());
        assert_eq!(status_6, Status::MetadataMalformed, "a header of {length} bytes");
    }
    let mut trailing = header.encoded.clone();
    trailing.push(0);
    assert_eq!(
        failing.status(&mut failed, &header, &trailing, all, proven.handle()),
        Status::MetadataMalformed
    );
    let mut changed_header = header.encoded.clone();
    changed_header[0] ^= 1;
    assert_eq!(
        failing.status(&mut failed, &header, &changed_header, all, proven.handle()),
        Status::SubtensorBlockHashMismatch
    );
    assert_eq!(
        failing.status(&mut failed, &header, &header.encoded, all - 1, proven.handle()),
        Status::MetadataMalformed
    );

    let mut misaligned = words(measurement.workspace + 1);
    let misaligned_room = MutSlice {
        ptr: misaligned.as_mut_ptr().cast::<u8>().wrapping_add(1),
        len: measurement.workspace,
    };
    let mut output = signing;
    let misaligned_attempt = measuring.within(scratch, misaligned_room);
    assert_eq!(
        misaligned_attempt.call(&mut measurement.clone(), Some(&mut output)),
        Status::MisalignedBuffer
    );

    let mut overlapping = words(header.encoded.len());
    let overlapping_len = header.encoded.len();
    let overlapping_bytes = overlapping.as_mut_ptr().cast::<u8>();
    // SAFETY: the words hold the header's bytes.
    unsafe {
        ptr::copy_nonoverlapping(header.encoded.as_ptr(), overlapping_bytes, overlapping_len)
    };
    let overlapping_attempt = measuring
        .under(Slice { ptr: overlapping_bytes, len: overlapping_len })
        .within(scratch, MutSlice { ptr: overlapping_bytes, len: overlapping_len });
    assert_eq!(
        overlapping_attempt.call(&mut measurement.clone(), Some(&mut output)),
        Status::OverlappingRanges
    );

    // An extension whose era is not one mortal era fails before any output is written.
    let mut invalid_era = extension.clone();
    invalid_era[0] = 0x86;
    invalid_era[1] = 0x0D;
    proven.values[2] = invalid_era;
    assert_eq!(proven.init(), Status::Ok);
    let transaction_before = proven.workspace.clone();
    let mut reported = UNTOUCHED;
    let era_attempt = measuring
        .over(proven.handle())
        .within(scratch, workspace_of(&mut failed, measurement.workspace));
    output = signing;
    assert_eq!(era_attempt.call(&mut reported, Some(&mut output)), Status::MetadataMalformed);
    assert_eq!(reported, UNTOUCHED);
    assert_eq!(output, signing);
    assert_eq!(bytes_of(&failed), failing.before);
    assert_eq!(proven.workspace, transaction_before);

    let mut wrong_birth = extension.clone();
    wrong_birth[1] = 1;
    proven.values[2] = wrong_birth;
    assert_eq!(proven.init(), Status::Ok);
    assert_eq!(
        failing.status(&mut failed, &header, &header.encoded, all, proven.handle()),
        Status::SubtensorEraBirthMismatch
    );

    let different = metadata_proof::TRANSACTION.rows().next().unwrap();
    let different =
        Proven::of(["proof", "call", "extension", "implicit"].map(|name| field(&different, name)));
    assert_eq!(
        failing.status(&mut failed, &header, &header.encoded, all, different.handle()),
        Status::MetadataProofIncomplete
    );
}

/// The mortality view the export writes for `signing`.
pub(crate) fn view(signing: Option<NonNull<SigningTransaction>>) -> (Status, MortalityView) {
    let mut written = MortalityView { kind: MARKER, gap: [MARKER; VIEW_GAP], mortal: ZERO_MORTAL };
    // SAFETY: the signing transaction is one init wrote or not, and the output is valid for a
    // write.
    let status = unsafe {
        bt_subtensor_signing_transaction_mortality_view(signing, Some(NonNull::from(&mut written)))
    };
    (status, written)
}

/// Calls the in-place encode export of `signature`'s scheme.
pub(crate) fn encode_final(
    signing: Option<NonNull<SigningTransaction>>,
    signature: &TestSignature,
    output: MutSlice,
    written: &mut usize,
) -> Status {
    let written = Some(NonNull::from(written));
    match signature {
        // SAFETY: every buffer outlives the call.
        TestSignature::Ed25519(bytes) => unsafe {
            bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(
                signing,
                Some(NonNull::from(bytes)),
                output,
                written,
            )
        },
        // SAFETY: every buffer outlives the call.
        TestSignature::Sr25519(bytes) => unsafe {
            bt_subtensor_signing_transaction_signed_extrinsic_sr25519_in_place_encode(
                signing,
                Some(NonNull::from(bytes)),
                output,
                written,
            )
        },
        // SAFETY: every buffer outlives the call.
        TestSignature::Ecdsa(bytes) => unsafe {
            bt_subtensor_signing_transaction_signed_extrinsic_ecdsa_in_place_encode(
                signing,
                Some(NonNull::from(bytes)),
                output,
                written,
            )
        },
    }
}

/// The signing message of `signing`.
pub(crate) fn message_of(signing: Option<NonNull<SigningTransaction>>) -> (Status, Vec<u8>) {
    let mut message = alloc::vec![MARKER; 256];
    let mut len = 0_usize;
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        bt_subtensor_signing_transaction_signing_message_encode(
            signing,
            MutSlice { ptr: message.as_mut_ptr(), len: message.len() },
            Some(NonNull::from(&mut len)),
        )
    };
    message.truncate(len);
    (status, message)
}

/// The current proof vector's call.
pub(crate) fn current_call() -> Vec<u8> {
    field(&metadata_proof::CURRENT.rows().next().unwrap(), "call")
}

/// Checks that `signing` refuses a short output, an ECDSA recovery byte out of range and
/// another signer's signature of `message`, and leaves `output` each time.
fn assert_refusals(
    signing: &Signing,
    scheme: SigningScheme,
    signature: &TestSignature,
    message: &[u8],
    output: &mut [u8],
) {
    let required = output.len();
    let mut written = 0_usize;
    let short = MutSlice { ptr: output.as_mut_ptr(), len: required.checked_sub(1).unwrap() };
    assert_eq!(
        encode_final(signing.handle(), signature, short, &mut written),
        Status::OutputTooSmall
    );
    assert_eq!(written, required);
    assert!(output.iter().all(|&byte| byte == MARKER));
    let whole = MutSlice { ptr: output.as_mut_ptr(), len: required };
    if let TestSignature::Ecdsa(mut invalid) = *signature {
        invalid.bytes[64] = 31;
        written = 0x5A;
        let status =
            encode_final(signing.handle(), &TestSignature::Ecdsa(invalid), whole, &mut written);
        assert_eq!(status, Status::CryptoVerificationFailed);
        assert_eq!(written, 0x5A);
        assert!(output.iter().all(|&byte| byte == MARKER));
    }
    let wrong = TestSigner::of(scheme, 0x42).sign(message);
    written = 0x5A;
    assert_eq!(
        encode_final(signing.handle(), &wrong, whole, &mut written),
        Status::CryptoVerificationFailed
    );
    assert_eq!(written, 0x5A);
    assert!(output.iter().all(|&byte| byte == MARKER));
}

/// Checks that `legacy`, a signed extrinsic whose ECDSA recovery byte is 27 above the one of
/// `signature`, differs from the extrinsic `ordinary` writes for `signature` in that byte alone.
fn assert_one_legacy_byte(ordinary: &Signing, signature: &TestSignature, legacy: &[u8]) {
    let required = legacy.len();
    let mut normal = alloc::vec![0_u8; required];
    let mut normal_written = 0_usize;
    let room = MutSlice { ptr: normal.as_mut_ptr(), len: required };
    assert_eq!(encode_final(ordinary.handle(), signature, room, &mut normal_written), Status::Ok);
    assert_eq!(normal_written, required);
    // reason: both extrinsics are `required` bytes long.
    let differences: Vec<(u8, u8)> = normal
        .iter()
        .zip(legacy)
        .filter(|pair| pair.0 != pair.1)
        .map(|(&own, &other)| (own, other))
        .collect();
    assert_eq!(differences.len(), 1);
    let (own, other) = differences[0];
    assert_eq!(u16::from(own).checked_add(27), Some(u16::from(other)));
}

#[test]
fn retained_signing_measures_and_completes_every_scheme_of_a_mortal_pinned_transaction() {
    assert_completes_every_scheme(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        PINNED_TAGS,
        Era::Mortal,
    );
}

#[test]
fn retained_signing_measures_and_completes_every_scheme_of_an_immortal_pinned_transaction() {
    assert_completes_every_scheme(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        PINNED_TAGS,
        Era::Immortal,
    );
}

#[test]
fn retained_signing_measures_and_completes_every_scheme_under_changed_variant_indices_mortal() {
    assert_completes_every_scheme(&variant_indices_changed(), CHANGED_TAGS, Era::Mortal);
}

#[test]
fn retained_signing_measures_and_completes_every_scheme_under_changed_variant_indices_immortal() {
    assert_completes_every_scheme(&variant_indices_changed(), CHANGED_TAGS, Era::Immortal);
}

/// Checks that a signing transaction of `REMARK` over `source` in `era` measures and completes
/// under every scheme, with the variant indices `tags`.
fn assert_completes_every_scheme(source: &[u8], tags: [u8; 4], era: Era) {
    let prepared = Signing::prepared(source, &REMARK, &[], era, None);
    for scheme in SCHEMES {
        assert_completes(source, &prepared, tags, era, scheme);
    }
}

/// The pinned metadata with the variant indices of `MultiAddress::Id` and of the three
/// `MultiSignature` variants changed to [`CHANGED_TAGS`].
fn variant_indices_changed() -> Vec<u8> {
    let metadata = Opened::spec452_v16().metadata();
    let header = metadata.extrinsic().unwrap().header;
    let [address, ed25519_tag, sr25519_tag, ecdsa_tag] = CHANGED_TAGS;
    let renumbered: [(TypeId, &[u8], u8); 4] = [
        (header.address_ty, b"Id", address),
        (header.signature_ty, b"Ed25519", ed25519_tag),
        (header.signature_ty, b"Sr25519", sr25519_tag),
        (header.signature_ty, b"Ecdsa", ecdsa_tag),
    ];
    let mut changed = Vec::from(vectors::metadata::SUBTENSOR_SPEC452_V16);
    for (type_id, name, index) in renumbered {
        let variant = metadata.variant_by_name(type_id, name).unwrap().unwrap();
        let fields_end = variant.fields.bytes().as_ptr_range().end.addr();
        let at = fields_end
            .checked_sub(vectors::metadata::SUBTENSOR_SPEC452_V16.as_ptr().addr())
            .unwrap();
        assert_eq!(changed[at], variant.index);
        changed[at] = index;
    }
    changed
}

/// Checks that a transaction of `scheme` and `era` over the metadata `source`, whose address
/// and signatures carry `tags`, measures its signed extrinsic, refuses what it must, writes the
/// extrinsic the runtime writer builds once, and is consumed. Each transaction is bound from the
/// proof of `prepared`, the remark's over `source` in `era`, which is not generated again.
fn assert_completes(
    source: &[u8],
    prepared: &Signing,
    tags: [u8; 4],
    era: Era,
    scheme: SigningScheme,
) {
    let signer = TestSigner::of(scheme, 0x41);
    let account = signer.account();
    let signing = prepared.copied().bound_to(&account).unwrap();
    let review = prepared.copied().bound_to(&account).unwrap();
    if era == Era::Immortal {
        assert_eq!(signing.measurement.scratch, 0);
    }
    let required = signing.required(scheme);
    let (status, message) = message_of(signing.handle());
    assert_eq!(status, Status::Ok);
    let signature = signer.sign(&message);
    let mut output = alloc::vec![MARKER; required];
    assert_refusals(&signing, scheme, &signature, &message, &mut output);
    let whole = MutSlice { ptr: output.as_mut_ptr(), len: required };
    let accepted = match signature {
        TestSignature::Ecdsa(mut legacy) => {
            legacy.bytes[64] = legacy.bytes[64].checked_add(27).unwrap();
            TestSignature::Ecdsa(legacy)
        }
        TestSignature::Ed25519(_) | TestSignature::Sr25519(_) => signature,
    };
    let mut written = 0_usize;
    assert_eq!(encode_final(signing.handle(), &accepted, whole, &mut written), Status::Ok);
    assert_eq!(written, required);
    if scheme == SigningScheme::Ecdsa {
        let ordinary = prepared.copied().bound_to(&account).unwrap();
        assert_one_legacy_byte(&ordinary, &signature, &output);
    }
    assert_eq!(output, expected_extrinsic(&review, &account, &accepted, tags));
    assert_parts(source, &review, &output, tags, scheme);
    assert_eq!(review.proven.owner(), 1);
    assert_eq!(signing.proven.owner(), 2);
    assert_eq!(encode_final(signing.handle(), &signature, whole, &mut written), Status::Consumed);
    assert_eq!(message_of(signing.handle()).0, Status::Consumed);
}

/// Checks that the metadata `source` and the proof transaction of `review` read the same parts
/// of `signed`, whose address and signature of `scheme` carry `tags`, and, when the tags are
/// not the pinned ones, that the proof transaction refuses either tag set back to zero.
fn assert_parts(
    source: &[u8],
    review: &Signing,
    signed: &[u8],
    tags: [u8; 4],
    scheme: SigningScheme,
) {
    let mut work = Vec::new();
    let metadata = tests::core_view(source, &mut work);
    let [proof, call, extension, implicit] = &review.proven.values;
    let mut transaction_work = alloc::vec![0_u8; Transaction::workspace_len(proof).unwrap()];
    let transaction =
        Transaction::open(proof, call, extension, implicit, &mut transaction_work).unwrap();
    let by_metadata = Decoder::Metadata(&metadata);
    let by_proof = Decoder::ProofTransaction(&transaction);
    let mut cursor = ExtrinsicCursor::open(by_metadata, signed).unwrap();
    let mut proof_cursor = ExtrinsicCursor::new_proof_transaction(&transaction, signed).unwrap();
    let mut calls = 0_usize;
    while let Some(part) = cursor.next(by_metadata, signed).unwrap() {
        let proven = proof_cursor.next(by_proof, signed).unwrap().unwrap();
        assert_eq!(part.encoded, proven.encoded);
        let tag = match part.kind {
            PartKind::Address => Some(tags[0]),
            PartKind::Signature => Some(signature_tag(tags, scheme)),
            PartKind::Extension(_) => None,
            PartKind::Call => {
                assert_eq!(part.encoded, call.as_slice());
                calls = calls.checked_add(1).unwrap();
                None
            }
        };
        if let Some(expected) = tag {
            assert_eq!(part.encoded.first(), Some(&expected));
        }
        if tag.is_some() && tags != PINNED_TAGS {
            let at = part.encoded.as_ptr().addr().checked_sub(signed.as_ptr().addr()).unwrap();
            let mut untagged = Vec::from(signed);
            untagged[at] = 0;
            let refused = ExtrinsicCursor::new_proof_transaction(&transaction, &untagged);
            assert_eq!(refused, Err(CursorError::InvalidValue(WalkError::UnknownType)));
        }
    }
    assert_eq!(calls, 1);
    assert_eq!(proof_cursor.next(by_proof, signed), Ok(None));
}

/// The tag of `scheme`'s signature among `tags`.
const fn signature_tag(tags: [u8; 4], scheme: SigningScheme) -> u8 {
    match scheme {
        SigningScheme::Ed25519 => tags[1],
        SigningScheme::Sr25519 => tags[2],
        SigningScheme::Ecdsa => tags[3],
    }
}

/// The signed extrinsic the runtime writer builds for `review`'s transaction, signed by
/// `signature` for `account`, with the address and signature `tags`.
pub(crate) fn expected_extrinsic(
    review: &Signing,
    account: &AccountId32,
    signature: &TestSignature,
    tags: [u8; 4],
) -> Vec<u8> {
    let [_, call, extension, _] = &review.proven.values;
    let multi = match signature {
        TestSignature::Ed25519(bytes) => MultiSignature::Ed25519(&bytes.bytes),
        TestSignature::Sr25519(bytes) => MultiSignature::Sr25519(&bytes.bytes),
        TestSignature::Ecdsa(bytes) => MultiSignature::Ecdsa(&bytes.bytes),
    };
    let scheme = multi.scheme();
    let required = signed::encoded_len(scheme, extension.len(), call.len()).unwrap();
    let mut staging = alloc::vec![0_u8; extension.len()];
    let mut output = alloc::vec![0_u8; required];
    let signer = Signer {
        address_tag: tags[0],
        account_id: &account.bytes,
        signature_tag: signature_tag(tags, scheme),
        signature: multi,
    };
    let written = in_place::write_constructed(
        &signer,
        &Placed::apart(extension),
        &Placed::apart(call),
        &mut staging,
        &mut output,
    )
    .unwrap();
    assert_eq!(written, required);
    output
}

#[test]
fn retained_signing_accepts_immortal_mortality_without_fabricated_header_facts() {
    let account = AccountId32 { bytes: [0; 32] };
    let call = current_call();
    let signing =
        Signing::of(vectors::metadata::SUBTENSOR_SPEC452_V16, &account, &call, &[], Era::Immortal)
            .unwrap();
    assert_eq!(signing.measurement.scratch, 0);
    let (status, mortality) = view(signing.handle());
    assert_eq!(status, Status::Ok);
    assert_eq!(mortality.kind, MORTALITY_IMMORTAL);
    assert_eq!(
        ViewFields::of(&mortality),
        ViewFields::of(&MortalityView {
            kind: MORTALITY_IMMORTAL,
            gap: [0; VIEW_GAP],
            mortal: ZERO_MORTAL,
        })
    );
    let room_words = signing.measurement.workspace.div_ceil(8) + 4;
    for mutation in ["header", "nodes", "genesis"] {
        let [proof, immortal_call, extension, mut implicit] = signing.proven.values.clone();
        if mutation == "genesis" {
            implicit[GENESIS_SPAN.start] ^= 1;
        }
        let fresh = Proven::of([proof, immortal_call, extension, implicit]);
        let proof_before = fresh.workspace.clone();
        let node = [0_u8];
        let node_slices = [lent(&node)];
        let nodes = if mutation == "nodes" {
            SliceSlice { ptr: node_slices.as_ptr(), len: 1 }
        } else {
            SliceSlice { ptr: ptr::null(), len: 0 }
        };
        let header =
            if mutation == "header" { lent(&node) } else { Slice { ptr: ptr::null(), len: 0 } };
        let mut workspace = alloc::vec![MARKER_WORD; room_words];
        let mut scratch = alloc::vec![SCRATCH_WORD; 64];
        let workspace_before = workspace.clone();
        let scratch_before = scratch.clone();
        let attempt = Init {
            transaction: fresh.handle(),
            account: &account,
            header,
            nodes,
            scratch: scratch_of(&mut scratch, 64 * 8),
            workspace: workspace_of(&mut workspace, room_words * 8),
        };
        let mut measurement = UNTOUCHED;
        let mut output = signing.handle();
        let expected = if mutation == "genesis" {
            Status::SubtensorGenesisHashMismatch
        } else {
            Status::InvalidArgument
        };
        assert_eq!(attempt.call(&mut measurement, Some(&mut output)), expected, "{mutation}");
        assert_eq!(output, signing.handle());
        assert_eq!(measurement, UNTOUCHED);
        assert_eq!(workspace, workspace_before);
        assert_eq!(scratch, scratch_before);
        assert_eq!(fresh.workspace, proof_before);
        let measuring = attempt.within(NO_SCRATCH, NO_WORKSPACE);
        assert_eq!(measuring.call(&mut measurement, None), Status::InsufficientWorkspace);
    }
}

/// The fixture of `call` over `metadata_bytes` inside a Shield transaction with the `outer`
/// extension and implicit values, its inner era of `period` born at block `number`, and the
/// header vector's header set to that block number.
pub(crate) fn shield_fixture(
    metadata_bytes: &[u8],
    call: &[u8],
    outer: &[Vec<u8>; 2],
    number: u32,
    period: u64,
) -> Signing {
    let row = signing::TRANSACTION.rows().next().unwrap();
    let mut extension = field(&row, "extension");
    let mut implicit = field(&row, "implicit");
    let mut header = Header::vector();
    let era = MortalEra::new(period, u64::from(number));
    *extension.first_chunk_mut::<2>().unwrap() = era.encoded().to_le_bytes();
    let compact = number.checked_mul(4).unwrap() | 2;
    *<&mut [u8; 4]>::try_from(&mut header.encoded[32..36]).unwrap() = compact.to_le_bytes();
    let mut block_hash = [0_u8; 32];
    hash::blake2_256(&header.encoded, &mut block_hash);
    *<&mut [u8; 32]>::try_from(&mut implicit[ERA_SPAN]).unwrap() = block_hash;
    let values = [Vec::from(call), extension, implicit];
    Signing::sealed(metadata_bytes, values, header, &[], Some(outer))
}

#[test]
fn retained_signing_requires_authenticated_multiaddress_and_multisignature_identity() {
    let call = current_call();
    let names: [(&[u8], &[u8]); 2] =
        [(b"multiaddress", b"multiaddresx"), (b"MultiSignature", b"MultiSignaturx")];
    for (from, to) in names {
        let changed = replaced(vectors::metadata::SUBTENSOR_SPEC452_V16, from, to);
        let refused = Signing::of(&changed, &ZERO_ACCOUNT, &call, &[], Era::Mortal);
        assert_eq!(refused.err(), Some(Status::RuntimeMetadataMismatch), "{}", to.escape_ascii());
    }
}

#[test]
fn signing_transaction_requires_canonical_mortal_decimal_names_at_their_authenticated_indices() {
    let mortal = Mortal38::pinned();
    let call = current_call();
    let row = shield::TRANSACTION.rows().next().unwrap();
    let outer = [field(&row, "outer_extension"), field(&row, "outer_implicit")];
    let changed = mortal.renamed();
    let misnamed = shield_fixture(&changed, &call, &outer, MISNAMED_BIRTH, PERIOD);
    let refused = misnamed.bound_to(&ZERO_ACCOUNT).err();
    assert_eq!(refused, Some(Status::RuntimeMetadataMismatch));
    for tag in BOUND_TAGS {
        let period = 2_u64.unbounded_shl(u32::from(tag & 15));
        let phase = u64::from(tag >> 4_u32) * (period >> 12_u32).max(1);
        let number = u32::try_from(NEAR_BLOCK / period * period + phase).unwrap();
        let fixture =
            shield_fixture(vectors::metadata::SUBTENSOR_SPEC452_V16, &call, &outer, number, period);
        let signing = fixture.bound_to(&ZERO_ACCOUNT).unwrap();
        assert_eq!(signing.proven.values[2][0], tag);
        let (status, mortality) = view(signing.handle());
        assert_eq!(status, Status::Ok);
        assert_eq!(mortality.mortal.period, period, "tag {tag}");
        assert_eq!(mortality.mortal.number, u64::from(number), "tag {tag}");
    }
}

/// The handle at the start of `signing`'s workspace.
fn handle_of(signing: &mut Signing) -> &mut SigningHandle {
    // SAFETY: the workspace starts with the handle the init export wrote, at its alignment.
    unsafe { signing.handle().unwrap().cast::<SigningHandle>().as_mut() }
}

/// Writes the signer of `signing` into the start of its own workspace.
fn account_into_workspace(signing: &mut Signing) -> Status {
    let inside = NonNull::new(signing.workspace.as_mut_ptr().cast::<AccountId32>());
    // SAFETY: the handle is one the init export wrote, and the output lies in its workspace.
    unsafe { bt_subtensor_signing_transaction_account(signing.handle(), inside) }
}

/// The proof transaction vector with the extrinsic version of its proof changed to 5 and the
/// implicit metadata digest changed to the one the proof then rebuilds.
fn version_five_values() -> [Vec<u8>; 4] {
    let row = metadata_proof::TRANSACTION.rows().next().unwrap();
    let [mut proof, call, extension, mut implicit] =
        ["proof", "call", "extension", "implicit"].map(|name| field(&row, name));
    let original_digest = field(&row, "digest");
    let extrinsic = wire::decode(&proof).unwrap().extrinsic_encoded.as_ptr().addr();
    let version_at = extrinsic.checked_sub(proof.as_ptr().addr()).unwrap();
    assert_eq!(proof[version_at], 4);
    proof[version_at] = VERSION_FIVE;
    let measurement = verify::measure(&proof).unwrap();
    let mut scratch = alloc::vec![0_u8; measurement.scratch_size];
    let digest = *verify::verified_view(&measurement, &mut scratch).unwrap().digest();
    let digest_at = (0..implicit.len()).find(|&at| implicit[at..].starts_with(&original_digest));
    overwrite(&mut implicit[digest_at.unwrap()..], &digest);
    [proof, call, extension, implicit]
}

#[test]
fn valid_proofs_larger_than_32_kib_receive_exact_workspace_and_complete_signing() {
    let signer = TestSigner::of(SigningScheme::Ed25519, 0x43);
    let account = signer.account();
    let call = current_call();
    let signing = Signing::of(
        vectors::metadata::SUBTENSOR_LARGE_EXTENSIONS,
        &account,
        &call,
        &[],
        Era::Mortal,
    )
    .unwrap();
    let proven = &signing.proven;
    let required = proven.workspace_len();
    let [proof, retained_call, extension, implicit] = &proven.values;
    let parts = Transaction::workspace_len(proof).unwrap();
    assert_eq!(required, handle::PROOF_TRANSACTION_HANDLE_BYTES + 1 + parts);
    assert_eq!(proven.workspace.len(), required.div_ceil(8));
    assert!(required > 32 * 1024);

    let mut short = alloc::vec![MARKER_WORD; required.div_ceil(8)];
    let short_before = short.clone();
    let mut reported = 0_usize;
    let mut output = proven.handle();
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        open::bt_metadata_proof_transaction_init(
            lent(proof),
            lent(retained_call),
            lent(extension),
            lent(implicit),
            MutSlice { ptr: short.as_mut_ptr().cast(), len: required - 1 },
            Some(NonNull::from(&mut reported)),
            Some(NonNull::from(&mut output)),
        )
    };
    assert_eq!(status, Status::InsufficientWorkspace);
    assert_eq!(reported, required);
    assert_eq!(output, proven.handle());
    assert_eq!(short, short_before);

    let (message_status, message) = message_of(signing.handle());
    assert_eq!(message_status, Status::Ok);
    let signature = signer.sign(&message);
    let mut encoded = alloc::vec![0_u8; signing.measurement.signed_extrinsic_ed25519];
    let whole = MutSlice { ptr: encoded.as_mut_ptr(), len: encoded.len() };
    let mut written = 0_usize;
    assert_eq!(encode_final(signing.handle(), &signature, whole, &mut written), Status::Ok);
    assert_eq!(written, encoded.len());
    assert_eq!(encode_final(signing.handle(), &signature, whole, &mut written), Status::Consumed);
}

#[test]
fn authenticated_proof_version_five_cannot_transfer_to_retained_signing() {
    let values = version_five_values();
    let proven = Proven::of(values.clone());
    let [proof, call, extension, implicit] = &values;
    let mut work = alloc::vec![0_u8; Transaction::workspace_len(proof).unwrap()];
    let transaction = Transaction::open(proof, call, extension, implicit, &mut work).unwrap();
    assert_eq!(transaction.parts().view().extrinsic().version, VERSION_FIVE);
    let prepared = signing_transaction::prepare(&transaction).err();
    assert_eq!(prepared, Some(signing_transaction::PrepareError::UnsupportedExtrinsicVersion));

    let mut required = UNTOUCHED;
    let mut retained = None;
    let input = SigningTransactionInput {
        account: ZERO_ACCOUNT,
        encoded_header: Slice { ptr: ptr::null(), len: 0 },
        last_runtime_upgrade_proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        preimage_calls: NO_PREIMAGES,
    };
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        bt_subtensor_signing_transaction_init(
            proven.handle(),
            Some(NonNull::from(&input)),
            NO_SCRATCH,
            NO_WORKSPACE,
            Some(NonNull::from(&mut required)),
            Some(NonNull::from(&mut retained)),
        )
    };
    assert_eq!(status, Status::RuntimeUnsupportedExtrinsicVersion);
    assert!(retained.is_none());
    assert_eq!(required, UNTOUCHED);
    assert!(proven.available());
    let mut cursor = transaction.call_value_cursor();
    while cursor.next_node().unwrap().is_some() {}
}

#[test]
fn signing_transaction_rejects_an_extent_that_hides_its_retained_workspace() {
    for extent in [0, TRANSACTION_END - 1, usize::MAX / 2 + 1] {
        let mut signing = Signing::of(
            vectors::metadata::SUBTENSOR_SPEC452_V16,
            &ZERO_ACCOUNT,
            &current_call(),
            &[],
            Era::Mortal,
        )
        .unwrap();
        assert_eq!(account_into_workspace(&mut signing), Status::OverlappingRanges);
        let complete = handle_of(&mut signing).workspace_len;
        handle_of(&mut signing).workspace_len = extent;
        let before = bytes_of(&signing.workspace);
        assert_eq!(account_into_workspace(&mut signing), Status::InvalidArgument);
        assert_eq!(bytes_of(&signing.workspace), before);
        let mut message = [0x5A_u8; 256];
        let mut written = 0xA5_usize;
        // SAFETY: every buffer outlives the call.
        let status = unsafe {
            bt_subtensor_signing_transaction_signing_message_encode(
                signing.handle(),
                MutSlice { ptr: message.as_mut_ptr(), len: message.len() },
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(status, Status::InvalidArgument);
        assert_eq!(written, 0xA5);
        assert_eq!(message, [0x5A; 256]);
        assert_eq!(bytes_of(&signing.workspace), before);
        handle_of(&mut signing).workspace_len = complete;
        assert_eq!(view(signing.handle()).0, Status::Ok);
    }
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn signing_transaction_accepts_uninit_workspace() {
    let signer = TestSigner::of(SigningScheme::Ed25519, 0x33);
    let call_bytes = current_call();
    let prepared = Signing::prepared(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &call_bytes,
        &[],
        Era::Mortal,
        None,
    );
    let mut required = UNTOUCHED;
    let mut handle = None;
    let input = SigningTransactionInput {
        account: signer.account(),
        encoded_header: Slice {
            ptr: prepared.header.encoded.as_ptr(),
            len: prepared.header.encoded.len(),
        },
        last_runtime_upgrade_proof_nodes: SliceSlice {
            ptr: prepared.header.slices.as_ptr(),
            len: prepared.header.slices.len(),
        },
        preimage_calls: NO_PREIMAGES,
    };
    // SAFETY: every buffer outlives the call.
    let measure_status = unsafe {
        bt_subtensor_signing_transaction_init(
            prepared.proven.handle(),
            Some(NonNull::from(&input)),
            NO_SCRATCH,
            NO_WORKSPACE,
            Some(NonNull::from(&mut required)),
            Some(NonNull::from(&mut handle)),
        )
    };
    assert_eq!(measure_status, Status::InsufficientWorkspace);
    let mut uninit_workspace =
        alloc::vec![mem::MaybeUninit::<u64>::uninit(); required.workspace.div_ceil(8)];
    let mut uninit_scratch =
        alloc::vec![mem::MaybeUninit::<u64>::uninit(); required.scratch.div_ceil(8)];
    let scratch = Scratch { ptr: uninit_scratch.as_mut_ptr().cast(), len: required.scratch };
    let room = MutSlice { ptr: uninit_workspace.as_mut_ptr().cast(), len: required.workspace };
    // SAFETY: `uninit_workspace` and `uninit_scratch` are aligned, separated, and sized.
    let init_status = unsafe {
        bt_subtensor_signing_transaction_init(
            prepared.proven.handle(),
            Some(NonNull::from(&input)),
            scratch,
            room,
            Some(NonNull::from(&mut required)),
            Some(NonNull::from(&mut handle)),
        )
    };
    assert_eq!(init_status, Status::Ok);
    let (msg_status, message) = message_of(handle);
    assert_eq!(msg_status, Status::Ok);
    let signature = signer.sign(&message);
    let mut exact = 0_usize;
    assert_eq!(encode_final(handle, &signature, NO_WORKSPACE, &mut exact), Status::OutputTooSmall);
    let mut uninit_out = alloc::vec![mem::MaybeUninit::<u8>::uninit(); exact];
    let mut written = 0_usize;
    let output = MutSlice { ptr: uninit_out.as_mut_ptr().cast(), len: exact };
    assert_eq!(encode_final(handle, &signature, output, &mut written), Status::Ok);
    assert_eq!(written, exact);
    // SAFETY: `encode_final` initialized `written` bytes.
    let encoded = unsafe { slice::from_raw_parts(uninit_out.as_ptr().cast::<u8>(), written) };
    assert_eq!(encoded.len(), exact);
}

#[test]
fn signing_transaction_in_place_encode_handles_edge_placements() {
    let signer = TestSigner::of(SigningScheme::Ed25519, 0x33);
    let call_bytes = current_call();
    let reference = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &signer.account(),
        &call_bytes,
        &[],
        Era::Mortal,
    )
    .unwrap();
    let (_, ref_msg) = message_of(reference.handle());
    let ref_sig = signer.sign(&ref_msg);
    let mut exact = 0_usize;
    assert_eq!(
        encode_final(reference.handle(), &ref_sig, NO_WORKSPACE, &mut exact),
        Status::OutputTooSmall
    );
    let mut expected = alloc::vec![MARKER; exact];
    let mut ref_written = 0_usize;
    let ref_out = MutSlice { ptr: expected.as_mut_ptr(), len: exact };
    assert_eq!(encode_final(reference.handle(), &ref_sig, ref_out, &mut ref_written), Status::Ok);
    assert_eq!(ref_written, exact);

    for at_end in [false, true] {
        let mut signing = Signing::of(
            vectors::metadata::SUBTENSOR_SPEC452_V16,
            &signer.account(),
            &call_bytes,
            &[],
            Era::Mortal,
        )
        .unwrap();
        let (_, message) = message_of(signing.handle());
        let sig = signer.sign(&message);
        let call_slice = signing.proven_mut().values_mut()[1].clone();
        let mut shared = alloc::vec![MARKER; exact];
        let offset = if at_end { exact.checked_sub(call_slice.len()).unwrap() } else { 0 };
        for (slot, &byte) in shared[offset..].iter_mut().zip(&call_slice) {
            *slot = byte;
        }
        let target = MutSlice { ptr: shared.as_mut_ptr(), len: exact };
        // SAFETY: `shared` is readable across the placed range and `target` matches its bounds.
        let placed_call = unsafe {
            encode::placed(
                Slice { ptr: shared.as_ptr().wrapping_add(offset), len: call_slice.len() },
                target,
            )
        };
        assert_eq!(placed_call.within, offset..offset + call_slice.len());
        assert_eq!(placed_call.before.len(), 0);
        assert_eq!(placed_call.after.len(), 0);
        let mut out_written = 0_usize;
        assert_eq!(encode_final(signing.handle(), &sig, target, &mut out_written), Status::Ok);
        assert_eq!(out_written, exact);
        assert_eq!(shared, expected);
    }
}

#[test]
fn signing_transaction_in_place_encode_rejects_signature_in_retained_workspaces() {
    let signer = TestSigner::of(SigningScheme::Ed25519, 0x33);
    let signing = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &signer.account(),
        &REMARK,
        &[],
        Era::Immortal,
    )
    .unwrap();
    let required = signing.required(SigningScheme::Ed25519);
    let mut output = alloc::vec![MARKER; required];
    let mut written = 0x5A_usize;
    let out_slice = MutSlice { ptr: output.as_mut_ptr(), len: required };
    for sig_ptr in [
        NonNull::new(signing.workspace.as_ptr().cast_mut().cast::<Ed25519Signature>()),
        NonNull::new(signing.proven.workspace.as_ptr().cast_mut().cast::<Ed25519Signature>()),
    ] {
        // SAFETY: handles are valid; `sig_ptr` aliases a retained workspace and must be rejected.
        let status = unsafe {
            bt_subtensor_signing_transaction_signed_extrinsic_ed25519_in_place_encode(
                signing.handle(),
                sig_ptr,
                out_slice,
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(status, Status::OverlappingRanges);
        assert_eq!(written, 0x5A);
        assert!(output.iter().all(|&byte| byte == MARKER));
    }
    assert_eq!(message_of(signing.handle()).0, Status::Ok);
}

#[test]
fn signing_transaction_init_rejects_inputs_overlapping_proof_workspace() {
    let prepared = Signing::prepared(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &REMARK,
        &[],
        Era::Mortal,
        None,
    );
    let proof_before = prepared.proven.workspace.clone();
    let proof_base = prepared.proven.workspace.as_ptr().cast::<u8>();
    let mut measurement = UNTOUCHED;
    let mut output = None;
    let overlapping_header = SigningTransactionInput {
        account: ZERO_ACCOUNT,
        encoded_header: Slice { ptr: proof_base, len: 16 },
        last_runtime_upgrade_proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        preimage_calls: NO_PREIMAGES,
    };
    // SAFETY: buffers outlive the call; `encoded_header` aliases the proof workspace.
    let header_status = unsafe {
        bt_subtensor_signing_transaction_init(
            prepared.proven.handle(),
            Some(NonNull::from(&overlapping_header)),
            NO_SCRATCH,
            NO_WORKSPACE,
            Some(NonNull::from(&mut measurement)),
            Some(NonNull::from(&mut output)),
        )
    };
    assert_eq!(header_status, Status::OverlappingRanges);
    assert_eq!(measurement, UNTOUCHED);
    assert!(output.is_none());

    let input_in_proof = NonNull::new(
        prepared.proven.workspace.as_ptr().cast_mut().cast::<SigningTransactionInput>(),
    );
    // SAFETY: `input_in_proof` is 8-byte aligned and aliases the proof workspace.
    let input_status = unsafe {
        bt_subtensor_signing_transaction_init(
            prepared.proven.handle(),
            input_in_proof,
            NO_SCRATCH,
            NO_WORKSPACE,
            Some(NonNull::from(&mut measurement)),
            Some(NonNull::from(&mut output)),
        )
    };
    assert_eq!(input_status, Status::OverlappingRanges);
    assert_eq!(measurement, UNTOUCHED);
    assert!(output.is_none());
    assert!(prepared.proven.available());
    assert_eq!(prepared.proven.workspace, proof_before);
}

#[test]
fn signing_transaction_init_wipes_handle_when_preimage_binding_fails() {
    let row = vectors::call_preimage::PREIMAGE.rows().next().unwrap();
    let preimage_call = field(&row, "preimage");
    let (envelope, _) = tests::recorded_proof(&tests::value_input(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        TypeId::new(140),
        &preimage_call,
    ));
    let preimage = [CallPreimageInput { envelope: lent(&envelope), call: lent(&preimage_call) }];
    let prepared = Signing::prepared(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &REMARK,
        &preimage,
        Era::Immortal,
        None,
    );
    let mut measured = UNTOUCHED;
    assert_eq!(
        prepared.init(&ZERO_ACCOUNT, NO_SCRATCH, NO_WORKSPACE, &mut measured, None),
        Status::InsufficientWorkspace
    );
    let mut abandoned = words(measured.workspace);
    let room = MutSlice { ptr: abandoned.as_mut_ptr().cast(), len: measured.workspace };
    let (mut reported, mut abandoned_out) = (UNTOUCHED, None);
    let failed =
        prepared.init(&ZERO_ACCOUNT, NO_SCRATCH, room, &mut reported, Some(&mut abandoned_out));
    assert_eq!(failed, Status::SubtensorCallPreimageUnrelated);
    assert!(abandoned_out.is_none());
    assert!(prepared.proven.available());

    let valid_binding = Init {
        transaction: prepared.proven.handle(),
        account: &ZERO_ACCOUNT,
        header: Slice { ptr: ptr::null(), len: 0 },
        nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        scratch: NO_SCRATCH,
        workspace: NO_WORKSPACE,
    };
    let mut valid_measured = UNTOUCHED;
    assert_eq!(valid_binding.call(&mut valid_measured, None), Status::InsufficientWorkspace);
    let mut valid_workspace = words(valid_measured.workspace);
    let valid_room = workspace_of(&mut valid_workspace, valid_measured.workspace);
    let mut valid_handle = None;
    assert_eq!(
        valid_binding
            .within(NO_SCRATCH, valid_room)
            .call(&mut valid_measured, Some(&mut valid_handle)),
        Status::Ok
    );
    assert_eq!(view(valid_handle).0, Status::Ok);
    let stale_handle = NonNull::new(abandoned.as_mut_ptr().cast::<SigningTransaction>());
    assert_eq!(view(stale_handle).0, Status::InvalidArgument);
}

#[test]
fn signing_transaction_profile_encoders_ignore_uninit_inactive_authority_fields() {
    let commit = HashedCommitment { bytes: [0x44; 32] };
    let mut desc_bytes = [0_u8; 34];
    desc_bytes[0] = 1;
    desc_bytes[1] = 3;
    // reason: `desc_bytes[2..]` and `commit.bytes` are both 32 bytes.
    for (destination, source) in desc_bytes.iter_mut().skip(2).zip(commit.bytes.iter()) {
        *destination = *source;
    }
    let mut account = AccountId32 { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let acct_st = unsafe {
        crate::subtensor::authorization::hashed::bt_subtensor_hashed_v1_account_id(
            3,
            Some(NonNull::from(&commit)),
            Some(NonNull::from(&mut account)),
        )
    };
    assert_eq!(acct_st, Status::Ok);
    let signing = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        &REMARK,
        &[],
        Era::Immortal,
    )
    .unwrap();
    let desc = HashedDescriptor { bytes: desc_bytes };
    assert_hashed_signing_authority_ignores_uninit_fields(&signing, &desc, &commit);
    assert_pq_signing_authority_ignores_uninit_fields(&signing);
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller fields under Miri")]
fn assert_hashed_signing_authority_ignores_uninit_fields(
    signing: &Signing,
    desc: &HashedDescriptor,
    commit: &HashedCommitment,
) {
    let mut hashed_auth = mem::MaybeUninit::<SigningHashedAuthority>::uninit();
    let h_ptr = hashed_auth.as_mut_ptr();
    // SAFETY: initializes active trusted fields, leaving `reserved`, `trusted.reserved`, and
    // `proof_nodes` uninitialized.
    unsafe {
        admission::tests::write_field(
            h_ptr,
            offset_of!(SigningHashedAuthority, kind),
            &profile::SIGNING_AUTHORITY_TRUSTED,
        );
    }
    // SAFETY: as above.
    unsafe {
        admission::tests::write_field(
            h_ptr,
            offset_of!(SigningHashedAuthority, trusted.generation),
            &0_u64,
        );
    }
    // SAFETY: as above.
    unsafe {
        admission::tests::write_field(
            h_ptr,
            offset_of!(SigningHashedAuthority, trusted.descriptor),
            desc,
        );
    }
    // SAFETY: as above.
    unsafe {
        admission::tests::write_field(
            h_ptr,
            offset_of!(SigningHashedAuthority, trusted.expected_commitment),
            commit,
        );
    }
    let zero_addr = HashedSignerAddress { bytes: [0; 106] };
    let zero_sig = Ed25519Signature { bytes: [0; 64] };
    let mut output = [MARKER; 256];
    let mut written: usize = 0x5A;
    // SAFETY: active fields of `hashed_auth` are initialized; buffers are distinct.
    let hashed_st = unsafe {
        hashed::bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode(
            signing.handle(),
            Some(NonNull::from(&zero_addr)),
            Some(NonNull::from(&zero_sig)),
            NonNull::new(h_ptr),
            MutSlice { ptr: output.as_mut_ptr(), len: output.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(hashed_st, Status::CryptoMalformed);
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller fields under Miri")]
fn assert_pq_signing_authority_ignores_uninit_fields(signing: &Signing) {
    let mut pq_auth = mem::MaybeUninit::<SigningPqAuthority>::uninit();
    let p_ptr = pq_auth.as_mut_ptr();
    // SAFETY: initializes `kind` for stateless fixed mode, leaving `reserved`, `trusted`, and
    // `proof_nodes` uninitialized.
    unsafe {
        admission::tests::write_field(
            p_ptr,
            offset_of!(SigningPqAuthority, kind),
            &profile::SIGNING_AUTHORITY_STATELESS_FIXED,
        );
    }
    let zero_pq = alloc::boxed::Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    let mut scratch = alloc::vec![0_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];
    let mut pq_out = alloc::vec![MARKER; 6_000];
    let mut written: usize = 0x5A;
    // SAFETY: active field of `pq_auth` is initialized; buffers are distinct.
    let pq_st = unsafe {
        mldsa::bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode(
            signing.handle(),
            Some(NonNull::from(&*zero_pq)),
            NonNull::new(p_ptr),
            Scratch {
                ptr: scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            MutSlice { ptr: pq_out.as_mut_ptr(), len: pq_out.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(pq_st, Status::CryptoMalformed);
}

#[test]
fn signing_transaction_mldsa65_sign_and_in_place_overlap_match_disjoint() {
    let mut master = bittensor_subtensor::authorization::MasterSeed::ZERO;
    master.fill(&[0x37; 32]);
    let mut kg = alloc::boxed::Box::new(bittensor_crypto::mldsa::KeygenScratch::EMPTY);
    let mut pk_raw = alloc::boxed::Box::new([0_u8; 1_952]);
    let mut sk_key = alloc::boxed::Box::new(bittensor_crypto::mldsa::SigningKey::ZERO);
    let fixed = bittensor_subtensor::authorization::mldsa::derive_fixed_account(
        &master,
        &mut kg,
        &mut pk_raw,
        &mut sk_key,
    )
    .unwrap();
    let account = AccountId32 { bytes: fixed.descriptor.account_id() };
    let sk = alloc::boxed::Box::new(crate::crypto::mldsa::MlDsa65SecretKey {
        bytes: *sk_key.expose_secret(),
    });
    let pk = alloc::boxed::Box::new(crate::crypto::mldsa::MlDsa65PublicKey { bytes: *pk_raw });
    let sign_in = crate::subtensor::authorization::MlDsa65SigningInput {
        generation: 0,
        next_commitment: crate::subtensor::authorization::PqCommitment {
            bytes: *fixed.descriptor.initial_commitment(),
        },
        randomness: crate::crypto::mldsa::MlDsa65Randomness { bytes: [0x19; 32] },
    };
    let signing_ref = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        &REMARK,
        &[],
        Era::Immortal,
    )
    .unwrap();
    let mut sign_scratch = alloc::vec![0_u32; crate::crypto::mldsa::SIGN_SCRATCH_BYTES / 4];
    let mut addr = alloc::boxed::Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: distinct aligned buffers.
    let st_sign = unsafe {
        mldsa::bt_subtensor_signing_transaction_mldsa65_sign(
            signing_ref.handle(),
            5,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&sign_in)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *addr)),
        )
    };
    assert_eq!(st_sign, Status::Ok);
    assert!(sign_scratch.iter().all(|&word| word == 0));

    // Must match standalone `bt_subtensor_mldsa65_sign` byte-for-byte.
    let [_, call, ext, imp] = signing_ref.proven().values();
    let standalone_req = crate::subtensor::authorization::PqSignRequest {
        generation: 0,
        transaction: crate::runtime::RuntimeTransaction {
            call: lent(call),
            extension: lent(ext),
            implicit: lent(imp),
        },
        account,
        next_commitment: crate::subtensor::authorization::PqCommitment {
            bytes: *fixed.descriptor.initial_commitment(),
        },
        profile: 5,
    };
    let mut standalone_addr = alloc::boxed::Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: distinct aligned buffers.
    let st_standalone = unsafe {
        crate::subtensor::authorization::mldsa::bt_subtensor_mldsa65_sign(
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&standalone_req)),
            Some(NonNull::from(&sign_in.randomness)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *standalone_addr)),
        )
    };
    assert_eq!(st_standalone, Status::Ok);
    assert_eq!(addr.bytes, standalone_addr.bytes);

    let auth = SigningPqAuthority {
        trusted: crate::subtensor::authorization::PqAuthority {
            generation: 0,
            descriptor: crate::subtensor::authorization::PqDescriptor { bytes: [0; 66] },
            expected_commitment: crate::subtensor::authorization::PqCommitment { bytes: [0; 64] },
        },
        proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        kind: profile::SIGNING_AUTHORITY_STATELESS_FIXED,
    };
    let mut verify_scratch = alloc::vec![0_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];
    let mut required = 0_usize;
    // SAFETY: empty output probes exact encoded length.
    let st_probe = unsafe {
        mldsa::bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode(
            signing_ref.handle(),
            Some(NonNull::from(&*addr)),
            Some(NonNull::from(&auth)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            NO_WORKSPACE,
            Some(NonNull::from(&mut required)),
        )
    };
    assert_eq!(st_probe, Status::OutputTooSmall);
    let mut expected = alloc::vec![MARKER; required];
    let mut written = 0_usize;
    // SAFETY: distinct buffers.
    let st_disjoint = unsafe {
        mldsa::bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode(
            signing_ref.handle(),
            Some(NonNull::from(&*addr)),
            Some(NonNull::from(&auth)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            MutSlice { ptr: expected.as_mut_ptr(), len: expected.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((st_disjoint, written), (Status::Ok, required));
    assert_mldsa65_in_place_over_call(&account, &addr, &auth, &expected);
}

/// Binds a signing transaction over raw `call` and `ext` slices inside a caller-owned buffer.
///
/// # Safety
///
/// `call` and `ext` must point to readable bytes that remain valid until the returned handle is
/// consumed or dropped.
unsafe fn open_shared_signing(
    proof: &[u8],
    imp: &[u8],
    call: Slice,
    ext: Slice,
    account: AccountId32,
    proof_ws: &mut [u64],
    sign_ws: &mut Vec<u64>,
) -> Option<NonNull<SigningTransaction>> {
    let mut proof_req = 0_usize;
    let mut proof_handle = None;
    let p_len = proof_ws.len().saturating_mul(8);
    // SAFETY: `proof`, `imp`, `call`, `ext`, and `proof_ws` outlive the returned handle.
    let st_p = unsafe {
        open::bt_metadata_proof_transaction_init(
            lent(proof),
            call,
            ext,
            lent(imp),
            workspace_of(proof_ws, p_len),
            Some(NonNull::from(&mut proof_req)),
            Some(NonNull::from(&mut proof_handle)),
        )
    };
    assert_eq!(st_p, Status::Ok);
    let input = SigningTransactionInput {
        account,
        encoded_header: Slice { ptr: ptr::null(), len: 0 },
        last_runtime_upgrade_proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        preimage_calls: NO_PREIMAGES,
    };
    let mut meas = UNTOUCHED;
    // SAFETY: measuring init.
    let st_m = unsafe {
        bt_subtensor_signing_transaction_init(
            proof_handle,
            Some(NonNull::from(&input)),
            NO_SCRATCH,
            NO_WORKSPACE,
            Some(NonNull::from(&mut meas)),
            None,
        )
    };
    assert_eq!(st_m, Status::InsufficientWorkspace);
    *sign_ws = words(meas.workspace);
    let mut sign_handle = None;
    // SAFETY: binds signing transaction over `call` and `ext`.
    let st_i = unsafe {
        bt_subtensor_signing_transaction_init(
            proof_handle,
            Some(NonNull::from(&input)),
            NO_SCRATCH,
            workspace_of(sign_ws, meas.workspace),
            Some(NonNull::from(&mut meas)),
            Some(NonNull::from(&mut sign_handle)),
        )
    };
    assert_eq!(st_i, Status::Ok);
    sign_handle
}

fn assert_mldsa65_in_place_over_call(
    account: &AccountId32,
    addr: &MlDsa65SignerAddress,
    auth: &SigningPqAuthority,
    expected: &[u8],
) {
    let prepared = Signing::prepared(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &REMARK,
        &[],
        Era::Immortal,
        None,
    );
    let [proof, call, ext, imp] = prepared.proven().values();
    let mut shared = alloc::vec![MARKER; expected.len()];
    let call_off = 32_usize;
    let ext_off = 64_usize;
    shared[call_off..call_off + call.len()].copy_from_slice(call);
    shared[ext_off..ext_off + ext.len()].copy_from_slice(ext);
    let mut proof_ws = words(65_536);
    let mut sign_ws = Vec::new();
    // SAFETY: `shared` keeps `call` and `ext` readable until consumption below.
    let sign_handle = unsafe {
        open_shared_signing(
            proof,
            imp,
            Slice { ptr: shared.as_ptr().wrapping_add(call_off), len: call.len() },
            Slice { ptr: shared.as_ptr().wrapping_add(ext_off), len: ext.len() },
            *account,
            &mut proof_ws,
            &mut sign_ws,
        )
    };
    let mut verify_scratch = alloc::vec![0_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];
    let mut written = 0x5A_usize;
    // SAFETY: `output` aliasing `verify_scratch` must be rejected atomically.
    let st_alias = unsafe {
        mldsa::bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode(
            sign_handle,
            Some(NonNull::from(addr)),
            Some(NonNull::from(auth)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            MutSlice { ptr: verify_scratch.as_mut_ptr().cast(), len: expected.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((st_alias, written), (Status::OverlappingRanges, 0x5A));
    // SAFETY: `shared` overlaps consumed `call` and `extension` only.
    let st_ip = unsafe {
        mldsa::bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode(
            sign_handle,
            Some(NonNull::from(addr)),
            Some(NonNull::from(auth)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            MutSlice { ptr: shared.as_mut_ptr(), len: shared.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((st_ip, written), (Status::Ok, expected.len()));
    assert_eq!(shared, expected);
}

#[test]
fn signing_transaction_hashed_and_falcon_in_place_overlap_match_disjoint() {
    assert_hashed_in_place_both_schemes();
    assert_falcon_in_place_both_sizes();
}

fn assert_hashed_in_place_both_schemes() {
    let ed = TestSigner::of(SigningScheme::Ed25519, 0x41);
    let sr = TestSigner::of(SigningScheme::Sr25519, 0x42);
    let TestSigner::Ed25519(ed_seed) = &ed else { unreachable!() };
    let TestSigner::Sr25519(sr_kp) = &sr else { unreachable!() };
    let ed_pk = ed_seed.public_key().bytes;
    let sr_pk = sr_kp.public_key().bytes;
    let ed_c = bittensor_subtensor::authorization::hashed::key_commitment(
        bittensor_subtensor::authorization::hashed::HashedScheme::Ed25519,
        &ed_pk,
    );
    let sr_c = bittensor_subtensor::authorization::hashed::key_commitment(
        bittensor_subtensor::authorization::hashed::HashedScheme::Sr25519,
        &sr_pk,
    );
    let ed_desc = bittensor_subtensor::authorization::hashed::Descriptor::try_new(
        bittensor_subtensor::authorization::hashed::HashedScheme::Ed25519,
        &ed_c,
    )
    .unwrap();
    let sr_desc = bittensor_subtensor::authorization::hashed::Descriptor::try_new(
        bittensor_subtensor::authorization::hashed::HashedScheme::Sr25519,
        &sr_c,
    )
    .unwrap();
    let next_c = HashedCommitment { bytes: [0x88; 32] };
    assert_hashed_ed25519_in_place(&[0x41; 32], &ed_desc, &ed_c, &next_c);
    assert_hashed_sr25519_in_place(&[0x42; 32], &sr_desc, &sr_c, &next_c);
}

fn assert_hashed_ed25519_in_place(
    ed_seed_bytes: &[u8; 32],
    desc: &bittensor_subtensor::authorization::hashed::Descriptor,
    commit: &[u8; 32],
    next_c: &HashedCommitment,
) {
    let account = AccountId32 { bytes: desc.account_id() };
    let signing_ref = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        &REMARK,
        &[],
        Era::Immortal,
    )
    .unwrap();
    let [proof, call, ext, imp] = signing_ref.proven().values();
    let tx = crate::runtime::RuntimeTransaction {
        call: lent(call),
        extension: lent(ext),
        implicit: lent(imp),
    };
    let sign_auth = crate::subtensor::authorization::HashedSigningAuthority {
        generation: 0,
        account,
        next_commitment: *next_c,
    };
    let c_seed = crate::crypto::ed25519::Ed25519Seed { bytes: *ed_seed_bytes };
    let mut addr = HashedSignerAddress { bytes: [0; 106] };
    let mut sig = Ed25519Signature { bytes: [0; 64] };
    // SAFETY: distinct buffers.
    let sign_ed_status = unsafe {
        crate::subtensor::authorization::hashed::bt_subtensor_hashed_v1_sign_ed25519(
            Some(NonNull::from(&c_seed)),
            Some(NonNull::from(&sign_auth)),
            Some(NonNull::from(&tx)),
            Some(NonNull::from(&mut addr)),
            Some(NonNull::from(&mut sig)),
        )
    };
    assert_eq!(sign_ed_status, Status::Ok);
    let auth = SigningHashedAuthority {
        trusted: crate::subtensor::authorization::HashedVerifyAuthority {
            generation: 0,
            descriptor: HashedDescriptor { bytes: desc.encode() },
            expected_commitment: HashedCommitment { bytes: *commit },
        },
        proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        kind: profile::SIGNING_AUTHORITY_TRUSTED,
    };
    let mut expected = alloc::vec![MARKER; 512];
    let mut exp_len = 0_usize;
    // SAFETY: distinct buffers.
    let encode_ed_status = unsafe {
        hashed::bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode(
            signing_ref.handle(),
            Some(NonNull::from(&addr)),
            Some(NonNull::from(&sig)),
            Some(NonNull::from(&auth)),
            MutSlice { ptr: expected.as_mut_ptr(), len: expected.len() },
            Some(NonNull::from(&mut exp_len)),
        )
    };
    assert_eq!(encode_ed_status, Status::Ok);
    expected.truncate(exp_len);
    let mut shared = alloc::vec![MARKER; exp_len];
    shared[16..16 + call.len()].copy_from_slice(call);
    shared[32..32 + ext.len()].copy_from_slice(ext);
    let mut proof_ws = words(65_536);
    let mut sign_ws = Vec::new();
    // SAFETY: `shared` keeps `call` and `ext` readable until consumption below.
    let sh = unsafe {
        open_shared_signing(
            proof,
            imp,
            Slice { ptr: shared.as_ptr().wrapping_add(16), len: call.len() },
            Slice { ptr: shared.as_ptr().wrapping_add(32), len: ext.len() },
            account,
            &mut proof_ws,
            &mut sign_ws,
        )
    };
    let mut got_len = 0_usize;
    // SAFETY: `shared` overlaps consumed `call` and `ext`.
    let in_place_ed_status = unsafe {
        hashed::bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode(
            sh,
            Some(NonNull::from(&addr)),
            Some(NonNull::from(&sig)),
            Some(NonNull::from(&auth)),
            MutSlice { ptr: shared.as_mut_ptr(), len: shared.len() },
            Some(NonNull::from(&mut got_len)),
        )
    };
    assert_eq!(in_place_ed_status, Status::Ok);
    assert_eq!((got_len, shared), (exp_len, expected));
}

fn assert_hashed_sr25519_in_place(
    sr_mini_bytes: &[u8; 32],
    desc: &bittensor_subtensor::authorization::hashed::Descriptor,
    commit: &[u8; 32],
    next_c: &HashedCommitment,
) {
    let account = AccountId32 { bytes: desc.account_id() };
    let signing_ref = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        &REMARK,
        &[],
        Era::Immortal,
    )
    .unwrap();
    let [proof, call, ext, imp] = signing_ref.proven().values();
    let tx = crate::runtime::RuntimeTransaction {
        call: lent(call),
        extension: lent(ext),
        implicit: lent(imp),
    };
    let sign_auth = crate::subtensor::authorization::HashedSigningAuthority {
        generation: 0,
        account,
        next_commitment: *next_c,
    };
    let mini = crate::crypto::sr25519::Sr25519MiniSecret { bytes: *sr_mini_bytes };
    let mut c_kp = crate::crypto::sr25519::Sr25519Keypair { bytes: [0; 96] };
    // SAFETY: distinct buffers.
    let keypair_status = unsafe {
        crate::crypto::sr25519::bt_crypto_sr25519_keypair_from_mini_secret(
            Some(NonNull::from(&mini)),
            Some(NonNull::from(&mut c_kp)),
        )
    };
    assert_eq!(keypair_status, Status::Ok);
    let entropy = crate::crypto::sr25519::Sr25519SigningEntropy { bytes: [0x29; 32] };
    let mut addr = HashedSignerAddress { bytes: [0; 106] };
    let mut sig = Sr25519Signature { bytes: [0; 64] };
    // SAFETY: distinct buffers.
    let sign_sr_status = unsafe {
        crate::subtensor::authorization::hashed::bt_subtensor_hashed_v1_sign_sr25519(
            Some(NonNull::from(&c_kp)),
            Some(NonNull::from(&sign_auth)),
            Some(NonNull::from(&tx)),
            Some(NonNull::from(&entropy)),
            Some(NonNull::from(&mut addr)),
            Some(NonNull::from(&mut sig)),
        )
    };
    assert_eq!(sign_sr_status, Status::Ok);
    let auth = SigningHashedAuthority {
        trusted: crate::subtensor::authorization::HashedVerifyAuthority {
            generation: 0,
            descriptor: HashedDescriptor { bytes: desc.encode() },
            expected_commitment: HashedCommitment { bytes: *commit },
        },
        proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        kind: profile::SIGNING_AUTHORITY_TRUSTED,
    };
    let mut expected = alloc::vec![MARKER; 512];
    let mut exp_len = 0_usize;
    // SAFETY: distinct buffers.
    let encode_sr_status = unsafe {
        hashed::bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode(
            signing_ref.handle(),
            Some(NonNull::from(&addr)),
            Some(NonNull::from(&sig)),
            Some(NonNull::from(&auth)),
            MutSlice { ptr: expected.as_mut_ptr(), len: expected.len() },
            Some(NonNull::from(&mut exp_len)),
        )
    };
    assert_eq!(encode_sr_status, Status::Ok);
    expected.truncate(exp_len);
    let mut shared = alloc::vec![MARKER; exp_len];
    shared[8..8 + call.len()].copy_from_slice(call);
    shared[24..24 + ext.len()].copy_from_slice(ext);
    let mut proof_ws = words(65_536);
    let mut sign_ws = Vec::new();
    // SAFETY: `shared` keeps `call` and `ext` readable until consumption below.
    let sh = unsafe {
        open_shared_signing(
            proof,
            imp,
            Slice { ptr: shared.as_ptr().wrapping_add(8), len: call.len() },
            Slice { ptr: shared.as_ptr().wrapping_add(24), len: ext.len() },
            account,
            &mut proof_ws,
            &mut sign_ws,
        )
    };
    let mut got_len = 0_usize;
    // SAFETY: `shared` overlaps consumed `call` and `ext`.
    let in_place_sr_status = unsafe {
        hashed::bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode(
            sh,
            Some(NonNull::from(&addr)),
            Some(NonNull::from(&sig)),
            Some(NonNull::from(&auth)),
            MutSlice { ptr: shared.as_mut_ptr(), len: shared.len() },
            Some(NonNull::from(&mut got_len)),
        )
    };
    assert_eq!(in_place_sr_status, Status::Ok);
    assert_eq!((got_len, shared), (exp_len, expected));
}

fn assert_falcon_in_place_both_sizes() {
    let stateless_auth = SigningPqAuthority {
        trusted: crate::subtensor::authorization::PqAuthority {
            generation: 0,
            descriptor: crate::subtensor::authorization::PqDescriptor { bytes: [0; 66] },
            expected_commitment: crate::subtensor::authorization::PqCommitment { bytes: [0; 64] },
        },
        proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        kind: profile::SIGNING_AUTHORITY_STATELESS_FIXED,
    };
    assert_falcon512_in_place(&stateless_auth);
    assert_falcon1024_in_place(&stateless_auth);
}

fn assert_falcon512_in_place(stateless_auth: &SigningPqAuthority) {
    let mut master = bittensor_subtensor::authorization::MasterSeed::ZERO;
    master.fill(&[0x48; 32]);
    let mut kg = alloc::boxed::Box::new(bittensor_crypto::falcon::KeygenScratch512::EMPTY);
    let mut pk_raw = alloc::boxed::Box::new([0_u8; 897]);
    let mut sk_key = alloc::boxed::Box::new(bittensor_crypto::falcon::SecretKey512::ZERO);
    let fixed = bittensor_subtensor::authorization::falcon::derive_512_fixed_account(
        &master,
        &mut kg,
        &mut pk_raw,
        &mut sk_key,
    )
    .unwrap();
    let account = AccountId32 { bytes: fixed.descriptor.account_id() };
    let signing_ref = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        &REMARK,
        &[],
        Era::Immortal,
    )
    .unwrap();
    let [proof, call, ext, imp] = signing_ref.proven().values();
    let mut derived = bittensor_subtensor::authorization::DerivedSeed::ZERO;
    bittensor_subtensor::authorization::falcon::derive_seed(
        &master,
        bittensor_subtensor::authorization::falcon::Falcon512Mode::Fixed.to_falcon_profile(),
        0,
        fixed.transaction_index,
        &mut derived,
    )
    .unwrap();
    let c_derived =
        crate::subtensor::authorization::SubtensorDerivedSeed { bytes: *derived.expose_secret() };
    let c_sk = alloc::boxed::Box::new(crate::crypto::falcon::Falcon512SecretKey {
        bytes: *sk_key.expose_secret(),
    });
    let c_pk = alloc::boxed::Box::new(crate::crypto::falcon::Falcon512PublicKey { bytes: *pk_raw });
    let request = crate::subtensor::authorization::PqSignRequest {
        generation: 0,
        transaction: crate::runtime::RuntimeTransaction {
            call: lent(call),
            extension: lent(ext),
            implicit: lent(imp),
        },
        account,
        next_commitment: crate::subtensor::authorization::PqCommitment {
            bytes: *fixed.descriptor.initial_commitment(),
        },
        profile: 7,
    };
    let rnd = crate::subtensor::authorization::FalconRandomness { bytes: [0x21; 32] };
    let mut sign_scratch = alloc::vec![0_u64; crate::crypto::falcon::SIGN_512_SCRATCH_BYTES / 8];
    let mut addr =
        alloc::boxed::Box::new(crate::subtensor::authorization::Falcon512SignerAddress {
            bytes: [0; 1_669],
        });
    // SAFETY: distinct buffers.
    let sign_512_status = unsafe {
        crate::subtensor::authorization::falcon::bt_subtensor_falcon512_sign(
            Some(NonNull::from(&c_derived)),
            Some(NonNull::from(&*c_sk)),
            Some(NonNull::from(&*c_pk)),
            Some(NonNull::from(&request)),
            Some(NonNull::from(&rnd)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::SIGN_512_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *addr)),
        )
    };
    assert_eq!(sign_512_status, Status::Ok);
    let mut ver_scratch = alloc::vec![0_u16; crate::crypto::falcon::VERIFY_512_SCRATCH_BYTES / 2];
    let mut expected = alloc::vec![MARKER; 2_500];
    let mut exp_len = 0_usize;
    // SAFETY: distinct buffers.
    let encode_512_status = unsafe {
        falcon::bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode(
            signing_ref.handle(),
            Some(NonNull::from(&*addr)),
            Some(NonNull::from(stateless_auth)),
            Scratch {
                ptr: ver_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::VERIFY_512_SCRATCH_BYTES,
            },
            MutSlice { ptr: expected.as_mut_ptr(), len: expected.len() },
            Some(NonNull::from(&mut exp_len)),
        )
    };
    assert_eq!(encode_512_status, Status::Ok);
    expected.truncate(exp_len);
    let mut shared = alloc::vec![MARKER; exp_len];
    shared[20..20 + call.len()].copy_from_slice(call);
    shared[40..40 + ext.len()].copy_from_slice(ext);
    let mut proof_ws = words(65_536);
    let mut sign_ws = Vec::new();
    // SAFETY: `shared` keeps `call` and `ext` readable until consumption below.
    let sh = unsafe {
        open_shared_signing(
            proof,
            imp,
            Slice { ptr: shared.as_ptr().wrapping_add(20), len: call.len() },
            Slice { ptr: shared.as_ptr().wrapping_add(40), len: ext.len() },
            account,
            &mut proof_ws,
            &mut sign_ws,
        )
    };
    let mut got_len = 0_usize;
    // SAFETY: `shared` overlaps consumed `call` and `ext`.
    let in_place_512_status = unsafe {
        falcon::bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode(
            sh,
            Some(NonNull::from(&*addr)),
            Some(NonNull::from(stateless_auth)),
            Scratch {
                ptr: ver_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::VERIFY_512_SCRATCH_BYTES,
            },
            MutSlice { ptr: shared.as_mut_ptr(), len: shared.len() },
            Some(NonNull::from(&mut got_len)),
        )
    };
    assert_eq!(in_place_512_status, Status::Ok);
    assert_eq!((got_len, shared), (exp_len, expected));
}

fn assert_falcon1024_in_place(stateless_auth: &SigningPqAuthority) {
    let mut master = bittensor_subtensor::authorization::MasterSeed::ZERO;
    master.fill(&[0x49; 32]);
    let mut kg = alloc::boxed::Box::new(bittensor_crypto::falcon::KeygenScratch1024::EMPTY);
    let mut pk_raw = alloc::boxed::Box::new([0_u8; 1_793]);
    let mut sk_key = alloc::boxed::Box::new(bittensor_crypto::falcon::SecretKey1024::ZERO);
    let fixed = bittensor_subtensor::authorization::falcon::derive_1024_fixed_account(
        &master,
        &mut kg,
        &mut pk_raw,
        &mut sk_key,
    )
    .unwrap();
    let account = AccountId32 { bytes: fixed.descriptor.account_id() };
    let signing_ref = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        &REMARK,
        &[],
        Era::Immortal,
    )
    .unwrap();
    let [proof, call, ext, imp] = signing_ref.proven().values();
    let mut derived = bittensor_subtensor::authorization::DerivedSeed::ZERO;
    bittensor_subtensor::authorization::falcon::derive_seed(
        &master,
        bittensor_subtensor::authorization::falcon::Falcon1024Mode::Fixed.to_falcon_profile(),
        0,
        fixed.transaction_index,
        &mut derived,
    )
    .unwrap();
    let c_derived =
        crate::subtensor::authorization::SubtensorDerivedSeed { bytes: *derived.expose_secret() };
    let c_sk = alloc::boxed::Box::new(crate::crypto::falcon::Falcon1024SecretKey {
        bytes: *sk_key.expose_secret(),
    });
    let c_pk =
        alloc::boxed::Box::new(crate::crypto::falcon::Falcon1024PublicKey { bytes: *pk_raw });
    let request = crate::subtensor::authorization::PqSignRequest {
        generation: 0,
        transaction: crate::runtime::RuntimeTransaction {
            call: lent(call),
            extension: lent(ext),
            implicit: lent(imp),
        },
        account,
        next_commitment: crate::subtensor::authorization::PqCommitment {
            bytes: *fixed.descriptor.initial_commitment(),
        },
        profile: 9,
    };
    let rnd = crate::subtensor::authorization::FalconRandomness { bytes: [0x22; 32] };
    let mut sign_scratch = alloc::vec![0_u64; crate::crypto::falcon::SIGN_1024_SCRATCH_BYTES / 8];
    let mut addr =
        alloc::boxed::Box::new(crate::subtensor::authorization::Falcon1024SignerAddress {
            bytes: [0; 3_179],
        });
    // SAFETY: distinct buffers.
    let sign_1024_status = unsafe {
        crate::subtensor::authorization::falcon::bt_subtensor_falcon1024_sign(
            Some(NonNull::from(&c_derived)),
            Some(NonNull::from(&*c_sk)),
            Some(NonNull::from(&*c_pk)),
            Some(NonNull::from(&request)),
            Some(NonNull::from(&rnd)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::SIGN_1024_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *addr)),
        )
    };
    assert_eq!(sign_1024_status, Status::Ok);
    let mut ver_scratch = alloc::vec![0_u16; crate::crypto::falcon::VERIFY_1024_SCRATCH_BYTES / 2];
    let mut expected = alloc::vec![MARKER; 4_000];
    let mut exp_len = 0_usize;
    // SAFETY: distinct buffers.
    let encode_1024_status = unsafe {
        falcon::bt_subtensor_signing_transaction_signed_extrinsic_falcon1024_in_place_encode(
            signing_ref.handle(),
            Some(NonNull::from(&*addr)),
            Some(NonNull::from(stateless_auth)),
            Scratch {
                ptr: ver_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::VERIFY_1024_SCRATCH_BYTES,
            },
            MutSlice { ptr: expected.as_mut_ptr(), len: expected.len() },
            Some(NonNull::from(&mut exp_len)),
        )
    };
    assert_eq!(encode_1024_status, Status::Ok);
    expected.truncate(exp_len);
    let mut shared = alloc::vec![MARKER; exp_len];
    shared[20..20 + call.len()].copy_from_slice(call);
    shared[40..40 + ext.len()].copy_from_slice(ext);
    let mut proof_ws = words(65_536);
    let mut sign_ws = Vec::new();
    // SAFETY: `shared` keeps `call` and `ext` readable until consumption below.
    let sh = unsafe {
        open_shared_signing(
            proof,
            imp,
            Slice { ptr: shared.as_ptr().wrapping_add(20), len: call.len() },
            Slice { ptr: shared.as_ptr().wrapping_add(40), len: ext.len() },
            account,
            &mut proof_ws,
            &mut sign_ws,
        )
    };
    let mut got_len = 0_usize;
    // SAFETY: `shared` overlaps consumed `call` and `ext`.
    let in_place_1024_status = unsafe {
        falcon::bt_subtensor_signing_transaction_signed_extrinsic_falcon1024_in_place_encode(
            sh,
            Some(NonNull::from(&*addr)),
            Some(NonNull::from(stateless_auth)),
            Scratch {
                ptr: ver_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::VERIFY_1024_SCRATCH_BYTES,
            },
            MutSlice { ptr: shared.as_mut_ptr(), len: shared.len() },
            Some(NonNull::from(&mut got_len)),
        )
    };
    assert_eq!(in_place_1024_status, Status::Ok);
    assert_eq!((got_len, shared), (exp_len, expected));
}

#[test]
fn signing_transaction_mldsa65_works_on_pinned_spec607_metadata() {
    let mut master = bittensor_subtensor::authorization::MasterSeed::ZERO;
    master.fill(&[0x67; 32]);
    let mut kg_scratch = alloc::boxed::Box::new(bittensor_crypto::mldsa::KeygenScratch::EMPTY);
    let mut pk_bytes = alloc::boxed::Box::new([0_u8; 1_952]);
    let mut sk_key = alloc::boxed::Box::new(bittensor_crypto::mldsa::SigningKey::ZERO);
    let fixed = bittensor_subtensor::authorization::mldsa::derive_fixed_account(
        &master,
        &mut kg_scratch,
        &mut pk_bytes,
        &mut sk_key,
    )
    .unwrap();
    let pk = alloc::boxed::Box::new(crate::crypto::mldsa::MlDsa65PublicKey { bytes: *pk_bytes });
    let sk = alloc::boxed::Box::new(crate::crypto::mldsa::MlDsa65SecretKey {
        bytes: *sk_key.expose_secret(),
    });
    let account = AccountId32 { bytes: fixed.descriptor.account_id() };

    // Build a live RFC-0078 proof directly from the pinned spec-607 metadata (immortal, mode 1).
    let meta_bytes = subtensor_metadata::METADATA;
    let meta_ws_len = bittensor_metadata::decode::census::workspace_len(meta_bytes).unwrap();
    let mut meta_ws = alloc::vec![0_u8; meta_ws_len];
    let metadata =
        bittensor_metadata::decode::open::Metadata::init(meta_bytes, &mut meta_ws).unwrap();
    let info = bittensor_metadata::proof::merkle::digest_info(&metadata, 9, b"TAO");
    // Immortal Era (0x00), Nonce 0 (0x00), Tip 0 (0x00), CheckMetadataHash::Enabled (0x01).
    let ext = alloc::vec![0x00_u8, 0x00, 0x00, 0x01];
    let mut imp = alloc::vec![0_u8; 105];
    imp[0..4].copy_from_slice(&metadata.spec_version().to_le_bytes());
    imp[4..8].copy_from_slice(&metadata.transaction_version().to_le_bytes());
    imp[72] = 1; // Some(metadata_digest)
    let parts = bittensor_metadata::proof::generate::TransactionParts {
        call: &REMARK,
        extension: &ext,
        implicit: &imp,
    };
    let generator =
        bittensor_metadata::proof::generate::Generator::transaction(&metadata, &parts, None, &info)
            .unwrap();
    let mut gen_scratch = alloc::vec![0_u8; generator.scratch_len()];
    let mut proof = alloc::vec![0_u8; generator.output_len().unwrap()];
    let written_proof = generator.write(&mut gen_scratch, &mut proof).unwrap();
    proof.truncate(written_proof.len);
    imp[73..105].copy_from_slice(&written_proof.digest);

    let mut proof_ws = words(65_536);
    let mut sign_ws = Vec::new();
    // SAFETY: `REMARK`, `ext`, `proof`, and `imp` outlive the returned handle.
    let sign_handle = unsafe {
        open_shared_signing(
            &proof,
            &imp,
            lent(&REMARK),
            lent(&ext),
            account,
            &mut proof_ws,
            &mut sign_ws,
        )
    };
    let sign_in = crate::subtensor::authorization::MlDsa65SigningInput {
        generation: 0,
        next_commitment: crate::subtensor::authorization::PqCommitment {
            bytes: *fixed.descriptor.initial_commitment(),
        },
        randomness: crate::crypto::mldsa::MlDsa65Randomness { bytes: [0x29; 32] },
    };
    let mut sign_scratch = alloc::vec![0_u32; crate::crypto::mldsa::SIGN_SCRATCH_BYTES / 4];
    let mut addr = alloc::boxed::Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: distinct buffers against the pinned spec-607 metadata fixture.
    let sign_st = unsafe {
        mldsa::bt_subtensor_signing_transaction_mldsa65_sign(
            sign_handle,
            5,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&sign_in)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *addr)),
        )
    };
    assert_eq!(sign_st, Status::Ok);
    let mut required = 0_usize;
    // SAFETY: distinct buffers.
    let len_st = unsafe {
        profile::bt_subtensor_signing_transaction_profile_extrinsic_len(
            sign_handle,
            5,
            Some(NonNull::from(&mut required)),
        )
    };
    assert_eq!(len_st, Status::Ok);
    let auth = SigningPqAuthority {
        trusted: crate::subtensor::authorization::PqAuthority {
            generation: 0,
            descriptor: crate::subtensor::authorization::PqDescriptor { bytes: [0; 66] },
            expected_commitment: crate::subtensor::authorization::PqCommitment { bytes: [0; 64] },
        },
        proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        kind: profile::SIGNING_AUTHORITY_STATELESS_FIXED,
    };
    let mut verify_scratch = alloc::vec![0_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];
    let mut output = alloc::vec![0_u8; required];
    let mut written = 0_usize;
    // SAFETY: distinct buffers.
    let enc_st = unsafe {
        mldsa::bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode(
            sign_handle,
            Some(NonNull::from(&*addr)),
            Some(NonNull::from(&auth)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            MutSlice { ptr: output.as_mut_ptr(), len: output.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((enc_st, written), (Status::Ok, required));
}
