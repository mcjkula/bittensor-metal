//! Live address-bound proof and signing handles built from recorded proof vectors.

use core::ptr::{self, NonNull};

use c::crypto::account_ids::AccountId32;
use c::metadata::handle::ProofTransaction;
use c::metadata::open;
use c::metadata::proof_transaction::{self, ProofTransactionExtrinsicMetadata};
use c::slice::{MutSlice, Scratch, Slice, SliceSlice};
use c::status::Status;
use c::subtensor::signing_transaction::{
    self, CallPreimageInput, CallPreimageInputSlice, SigningTransaction, SigningTransactionInput,
    SigningTransactionMeasurement,
};
use vectors::metadata_proof::{OuterCall, ProofInput};
use vectors::{call_preimage, signing};

use crate::support::fixture;
use crate::support::slots::{NodeList, Room};

/// Bytes reserved when encoding a signing message.
const MESSAGE_CAPACITY: usize = 512;

/// An empty writable workspace used for measuring calls.
const EMPTY_WORKSPACE: MutSlice = MutSlice { ptr: ptr::null_mut(), len: 0 };

/// An empty scratch slice used for measuring calls.
const EMPTY_SCRATCH: Scratch = Scratch { ptr: ptr::null_mut(), len: 0 };

/// The mortal header and `System::LastRuntimeUpgrade` proof nodes from the signing vector.
#[derive(Debug)]
pub(crate) struct SigningHeader {
    /// Encoded mortal header bytes.
    encoded_header: Room,
    /// Proof nodes proving `System::LastRuntimeUpgrade`.
    nodes: NodeList,
}

/// One valid call preimage envelope and call from the call-preimage vector.
#[derive(Debug)]
pub(crate) struct PreimageFixture {
    /// Recorded proof value envelope for [`Self::call`].
    envelope: Room,
    /// Encoded preimage call bytes.
    call: Room,
}

/// An opened [`ProofTransaction`] together with all buffers it retains.
#[derive(Debug)]
pub(crate) struct LiveProof {
    /// Recorded metadata proof bytes.
    #[expect(
        dead_code,
        reason = "keeps proof bytes alive while the ProofTransaction handle borrows them"
    )]
    proof: Room,
    /// Encoded call bytes.
    #[expect(
        dead_code,
        reason = "keeps call bytes alive while the ProofTransaction handle borrows them"
    )]
    call: Room,
    /// Encoded extension bytes.
    #[expect(
        dead_code,
        reason = "keeps extension bytes alive while the ProofTransaction handle borrows them"
    )]
    extension: Room,
    /// Encoded implicit bytes.
    #[expect(
        dead_code,
        reason = "keeps implicit bytes alive while the ProofTransaction handle borrows them"
    )]
    implicit: Room,
    /// Address-bound proof transaction workspace with trailing headroom.
    workspace: Room,
}

/// An opened [`SigningTransaction`] together with its retained proof, header, and preimage.
#[derive(Debug)]
pub(crate) struct LiveSigning {
    /// Retained proof transaction.
    proof: LiveProof,
    /// Retained mortal header and proof nodes.
    #[expect(
        dead_code,
        reason = "keeps header bytes alive while the SigningTransaction handle borrows them"
    )]
    header: SigningHeader,
    /// Retained optional call preimage fixture.
    #[expect(
        dead_code,
        reason = "keeps preimage buffers alive while the SigningTransaction handle borrows them"
    )]
    preimage: Option<PreimageFixture>,
    /// Measurement reported at initialization.
    measurement: SigningTransactionMeasurement,
    /// Address-bound signing transaction workspace with trailing headroom.
    workspace: Room,
}

impl SigningHeader {
    /// Loads the mortal header and runtime-upgrade proof nodes from the signing vector.
    pub(crate) fn recorded() -> Self {
        let row = signing::TRANSACTION.rows().next().unwrap();
        let bytes = fixture::field(&row, "encoded_header");
        let encoded_header = Room::bound_workspace(bytes.len());
        encoded_header.copy_from(&bytes);
        let nodes = NodeList::from_row(&row, "last_runtime_upgrade_proof_nodes");
        Self { encoded_header, nodes }
    }

    /// Returns the encoded header as a [`Slice`].
    pub(crate) const fn header_slice(&self) -> Slice {
        self.encoded_header.slice()
    }

    /// Returns the proof node descriptors.
    pub(crate) fn node_descriptors(&self) -> Vec<Slice> {
        self.nodes.descriptors()
    }
}

impl PreimageFixture {
    /// Loads the first preimage call and its recorded proof value envelope.
    pub(crate) fn recorded() -> Self {
        let row = call_preimage::PREIMAGE.rows().next().unwrap();
        let call_bytes = fixture::field(&row, "preimage");
        let envelope_bytes = fixture::recorded_proof(&ProofInput {
            metadata: vectors::metadata::SUBTENSOR_SPEC452_V16,
            root: Some(140),
            value: &call_bytes,
            extension: &[],
            implicit: &[],
            outer: None,
            decimals: fixture::DECIMALS,
            token_symbol: fixture::TOKEN_SYMBOL,
        });
        Self { envelope: Room::copy_of(&envelope_bytes), call: Room::copy_of(&call_bytes) }
    }

    /// Returns the preimage call root from the call-preimage vector.
    pub(crate) fn root_call() -> Vec<u8> {
        let row = call_preimage::ROOTS.rows().next().unwrap();
        fixture::field(&row, "call")
    }

    /// Returns the C input struct referencing this preimage.
    pub(crate) const fn input(&self) -> CallPreimageInput {
        CallPreimageInput { envelope: self.envelope.slice(), call: self.call.slice() }
    }
}

impl LiveProof {
    /// Opens a [`ProofTransaction`] from the recorded proof of `call` with the signing vector's
    /// extension and implicit values and optional Shield `outer` call.
    pub(crate) fn for_signing(call: &[u8], outer: Option<&OuterCall<'_>>) -> Self {
        let row = signing::TRANSACTION.rows().next().unwrap();
        let extension_bytes = fixture::field(&row, "extension");
        let implicit_bytes = fixture::field(&row, "implicit");
        let proof_bytes = fixture::recorded_proof(&ProofInput {
            metadata: vectors::metadata::SUBTENSOR_SPEC452_V16,
            root: None,
            value: call,
            extension: &extension_bytes,
            implicit: &implicit_bytes,
            outer: outer.copied(),
            decimals: fixture::DECIMALS,
            token_symbol: fixture::TOKEN_SYMBOL,
        });
        let proof = Room::copy_of(&proof_bytes);
        let call_room = Room::copy_of(call);
        let extension = Room::copy_of(&extension_bytes);
        let implicit = Room::copy_of(&implicit_bytes);
        let mut required = 0_usize;
        let mut handle = None;
        let mut workspace = Room::bound_workspace(4_096);
        // SAFETY: all inputs point into live `Room`s, and `workspace` is disjoint and writable.
        let mut status = unsafe {
            open::bittensor_metal_metadata_proof_transaction_init(
                proof.slice(),
                call_room.slice(),
                extension.slice(),
                implicit.slice(),
                workspace.mut_slice(),
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        if status == Status::InsufficientWorkspace {
            assert!(required > 0, "proof transaction workspace size is nonzero");
            workspace = Room::bound_workspace(required);
            // SAFETY: `workspace` holds `required` writable bytes disjoint from inputs and outputs.
            status = unsafe {
                open::bittensor_metal_metadata_proof_transaction_init(
                    proof.slice(),
                    call_room.slice(),
                    extension.slice(),
                    implicit.slice(),
                    workspace.mut_slice(),
                    Some(NonNull::from(&mut required)),
                    Some(NonNull::from(&mut handle)),
                )
            };
        }
        assert_eq!(status, Status::Ok, "proof transaction opens");
        assert_eq!(handle, workspace.handle());
        Self { proof, call: call_room, extension, implicit, workspace }
    }

    /// Returns the address-bound [`ProofTransaction`] handle pointer.
    pub(crate) fn handle(&self) -> Option<NonNull<ProofTransaction>> {
        self.workspace.handle()
    }

    /// Returns the address-bound workspace backing.
    pub(crate) const fn workspace(&self) -> &Room {
        &self.workspace
    }

    /// Reads the local call type id from the opened proof transaction.
    pub(crate) fn call_type_id(&self) -> u32 {
        let mut metadata = ProofTransactionExtrinsicMetadata {
            address_type_id: 0,
            call_type_id: 0,
            signature_type_id: 0,
            gap: core::array::from_fn(|_| 0),
            extension_count: 0,
            version: 0,
            tail: core::array::from_fn(|_| 0),
        };
        // SAFETY: the handle is live and `metadata` is a disjoint stack destination.
        let status = unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_extrinsic_metadata(
                self.handle(),
                Some(NonNull::from(&mut metadata)),
            )
        };
        assert_eq!(status, Status::Ok, "proof transaction extrinsic metadata reads");
        metadata.call_type_id
    }
}

impl LiveSigning {
    /// Wraps an already-initialized signing transaction workspace with its retained buffers.
    pub(crate) const fn from_initialized(
        proof: LiveProof,
        header: SigningHeader,
        preimage: Option<PreimageFixture>,
        measurement: &SigningTransactionMeasurement,
        workspace: Room,
    ) -> Self {
        Self { proof, header, preimage, measurement: *measurement, workspace }
    }

    /// Opens a [`SigningTransaction`] over `proof` for `account` and an optional `preimage`.
    pub(crate) fn open(
        proof: LiveProof,
        account: &AccountId32,
        preimage: Option<PreimageFixture>,
    ) -> Self {
        let header = SigningHeader::recorded();
        let node_slices = header.node_descriptors();
        let proof_nodes = SliceSlice { ptr: node_slices.as_ptr(), len: node_slices.len() };
        let preimage_slot = preimage.as_ref().map(PreimageFixture::input);
        let preimage_calls = match &preimage_slot {
            Some(input) => CallPreimageInputSlice { ptr: input, len: 1 },
            None => CallPreimageInputSlice { ptr: ptr::null(), len: 0 },
        };
        let mut measurement = SigningTransactionMeasurement {
            workspace: 0,
            scratch: 0,
            signed_extrinsic_ed25519: 0,
            signed_extrinsic_sr25519: 0,
            signed_extrinsic_ecdsa: 0,
        };
        let input = SigningTransactionInput {
            account: *account,
            encoded_header: header.header_slice(),
            last_runtime_upgrade_proof_nodes: proof_nodes,
            preimage_calls,
        };
        // SAFETY: measuring call with null `out_signing_transaction` writes only `measurement`.
        let measured = unsafe {
            signing_transaction::bittensor_metal_subtensor_signing_transaction_init(
                proof.handle(),
                Some(NonNull::from(&input)),
                EMPTY_SCRATCH,
                EMPTY_WORKSPACE,
                Some(NonNull::from(&mut measurement)),
                None,
            )
        };
        assert_eq!(measured, Status::InsufficientWorkspace);
        assert!(measurement.workspace > 0 && measurement.scratch > 0);
        let scratch = Room::with_capacity(measurement.scratch, measurement.scratch, 0);
        let workspace = Room::bound_workspace(measurement.workspace);
        let mut handle = None;
        // SAFETY: all inputs are live and disjoint from `scratch`, `workspace`, and outputs.
        let status = unsafe {
            signing_transaction::bittensor_metal_subtensor_signing_transaction_init(
                proof.handle(),
                Some(NonNull::from(&input)),
                scratch.scratch(),
                workspace.mut_slice(),
                Some(NonNull::from(&mut measurement)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!(status, Status::Ok, "signing transaction opens");
        assert_eq!(handle, workspace.handle());
        Self { proof, header, preimage, measurement, workspace }
    }

    /// Returns the address-bound [`SigningTransaction`] handle pointer.
    pub(crate) fn handle(&self) -> Option<NonNull<SigningTransaction>> {
        self.workspace.handle()
    }

    /// Returns the address-bound workspace backing.
    pub(crate) const fn workspace(&self) -> &Room {
        &self.workspace
    }

    /// Returns the measurement reported when this signing transaction opened.
    pub(crate) const fn measurement(&self) -> SigningTransactionMeasurement {
        self.measurement
    }

    /// Returns the local call type id of the retained proof transaction.
    pub(crate) fn call_type_id(&self) -> u32 {
        self.proof.call_type_id()
    }

    /// Encodes and returns the signing message of this transaction.
    pub(crate) fn signing_message(&self) -> Vec<u8> {
        let mut buffer = vec![0_u8; MESSAGE_CAPACITY];
        let mut written = 0_usize;
        let output = MutSlice { ptr: buffer.as_mut_ptr(), len: buffer.len() };
        // SAFETY: the handle is live and `out` and `written` are disjoint writable destinations.
        let status = unsafe {
            signing_transaction::bittensor_metal_subtensor_signing_transaction_signing_message_encode(
                self.handle(),
                output,
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(status, Status::Ok, "signing message encodes");
        buffer.truncate(written);
        buffer
    }
}
