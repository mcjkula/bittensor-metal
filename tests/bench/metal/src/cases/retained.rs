//! Retained signing transaction, Shield transaction and `VersionedOrder` benchmarks.

use bittensor_crypto::ed25519::{self, Seed, Signature};
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::proof::generate::{CallInput, Generator, TransactionParts};
use bittensor_metadata::proof::parts::Parts;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::proof::{merkle, transaction, verify, wire};
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::trie::{self, ProofIndex};
use bittensor_runtime::extrinsic::{self, SigningScheme};
use bittensor_runtime::message::{self, Payload};
use bittensor_runtime::sign;
use bittensor_runtime::signed::{self, MultiSignature, Signer};
use bittensor_shield::{aead, ciphertext, kem, proof};
use bittensor_subtensor::signing_transaction::{self, Mortality};
use bittensor_subtensor::versioned_order::{Order, SigningForm};
use vectors::{signing, versioned_order};
use zeroize::Zeroize as _;

use crate::error::BenchError;
use crate::{measure, vector};

/// Byte length of an encoded `MultiSignature::Ed25519`.
pub(crate) const ORDER_SIGNATURE_BYTES: usize = 65;

/// Prepared RFC-0078 proofs, workspaces and signatures for retained signing workflows.
pub(crate) struct RetainedBench {
    /// Ordinary transaction RFC-0078 proof bytes.
    ordinary_proof: Vec<u8>,
    /// Combined inner+outer Shield RFC-0078 proof bytes.
    combined_proof: Vec<u8>,
    /// Inner transaction extension bytes.
    extension: Vec<u8>,
    /// Inner transaction implicit bytes (with embedded metadata digest).
    implicit: Vec<u8>,
    /// Outer Shield transaction extension bytes.
    outer_extension: Vec<u8>,
    /// Outer Shield transaction implicit bytes.
    outer_implicit: Vec<u8>,
    /// Workspace reused by ordinary proof verification.
    ordinary_workspace: Vec<u8>,
    /// Workspace reused by combined proof verification.
    combined_workspace: Vec<u8>,
    /// Workspace reused by outer proof verification inside Shield transaction.
    outer_proof_workspace: Vec<u8>,
    /// Scratch reused by trie proof indexing for inner mortality verification.
    inner_trie_scratch: Vec<u8>,
    /// Scratch reused by trie proof indexing for outer Shield verification.
    outer_trie_scratch: Vec<u8>,
    /// Encoded FINNEY block header.
    encoded_header: Vec<u8>,
    /// State proof nodes for `System.LastRuntimeUpgrade`.
    upgrade_nodes: Vec<Vec<u8>>,
    /// State proof nodes for `MevShield.NextKey` and expiry.
    shield_nodes: Vec<Vec<u8>>,
    /// Signing account (Ed25519 public key).
    account: [u8; 32],
    /// Precomputed Ed25519 inner signature.
    inner_signature: Signature,
    /// Precomputed Ed25519 outer signature.
    outer_signature: Signature,
    /// Heap-allocated Shield ciphertext scratch.
    shield_scratch: Box<ciphertext::Scratch>,
    /// Deterministic Shield encapsulation seed (`0x65` repeated).
    shield_seed: [u8; kem::SEED_BYTES],
    /// Deterministic Shield AEAD nonce (`0x87` repeated).
    shield_nonce: [u8; aead::NONCE_BYTES],
    /// Intermediate buffer for inner signed extrinsic during Shield sealing.
    inner_extrinsic_buf: Vec<u8>,
    /// Intermediate buffer for outer `MevShield.submit_encrypted` call.
    outer_call_buf: Vec<u8>,
    /// Reusable final extrinsic output buffer.
    output: Vec<u8>,
    /// Expected ordinary signed extrinsic bytes.
    ordinary_expected: Vec<u8>,
    /// Measured Shield final extrinsic length.
    shield_output_len: usize,
    /// Value-proof envelope for `VersionedOrder`.
    order_envelope: Vec<u8>,
    /// SCALE-encoded `VersionedOrder`.
    order_encoded: Vec<u8>,
    /// Workspace reused by `ProofValueCursor::new`.
    order_proof_workspace: Vec<u8>,
    /// Expected order signer account id.
    order_account: [u8; 32],
    /// Valid Ed25519 signature for the readable order form.
    order_signature: Signature,
}

/// Decoded inputs for the `VersionedOrder` benchmark.
struct PreparedOrder {
    /// Value-proof envelope.
    envelope: Vec<u8>,
    /// SCALE-encoded order bytes.
    encoded: Vec<u8>,
    /// Workspace capacity for verifying `envelope`.
    workspace_len: usize,
    /// Expected signer account id.
    account: [u8; 32],
    /// Valid readable Ed25519 signature.
    signature: Signature,
}

/// Generated proofs and transaction inputs shared by ordinary and Shield benchmarks.
struct PreparedProofs {
    /// Ordinary RFC-0078 proof bytes.
    ordinary_proof: Vec<u8>,
    /// Combined inner+outer RFC-0078 proof bytes.
    combined_proof: Vec<u8>,
    /// Inner extension bytes.
    extension: Vec<u8>,
    /// Inner implicit bytes with embedded metadata digest.
    implicit: Vec<u8>,
    /// Outer extension bytes.
    outer_extension: Vec<u8>,
    /// Outer implicit bytes.
    outer_implicit: Vec<u8>,
    /// Encoded FINNEY block header.
    encoded_header: Vec<u8>,
    /// State proof nodes for `System.LastRuntimeUpgrade`.
    upgrade_nodes: Vec<Vec<u8>>,
    /// State proof nodes for `MevShield.NextKey` and expiry.
    shield_nodes: Vec<Vec<u8>>,
}

impl RetainedBench {
    /// Generates the RFC-0078 proofs and reference signatures for all three retained benchmarks.
    pub(crate) fn try_new(metadata: &Metadata<'_>) -> Result<Self, BenchError> {
        let info = merkle::digest_info(
            metadata,
            crate::cases::metadata::TAO_DECIMALS,
            crate::cases::metadata::TAO_SYMBOL,
        );
        let order = prepare_order(metadata, &info)?;
        let spec452_bytes = vectors::metadata::SUBTENSOR_SPEC452_V16;
        let spec452_len =
            census::workspace_len(spec452_bytes).map_err(|_failed| BenchError::InvalidOperation)?;
        let mut spec452_work = vec![0_u8; spec452_len];
        let spec452 = Metadata::init(spec452_bytes, &mut spec452_work)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let spec452_info = merkle::digest_info(
            &spec452,
            crate::cases::metadata::TAO_DECIMALS,
            crate::cases::metadata::TAO_SYMBOL,
        );
        let proofs = prepare_proofs(&spec452, &spec452_info)?;
        let mut signing_seed = Seed::ZERO;
        signing_seed.fill(&[0x21_u8; ed25519::SEED_BYTES]);
        let account = signing_seed.public_key().bytes;
        let inner_signature = sign_payload(
            &signing_seed,
            &crate::cases::metadata::REMARK_CALL,
            &proofs.extension,
            &proofs.implicit,
        )?;
        let ordinary_expected = encode_ed25519_extrinsic(
            &account,
            &inner_signature,
            &proofs.extension,
            &crate::cases::metadata::REMARK_CALL,
        )?;
        let mut bench =
            build_unsealed(proofs, order, &account, &inner_signature, ordinary_expected)?;
        let outer_call_len = bench.seal_inner_to_outer()?;
        let outer_call =
            bench.outer_call_buf.get(..outer_call_len).ok_or(BenchError::OutputMismatch)?;
        bench.outer_signature =
            sign_payload(&signing_seed, outer_call, &bench.outer_extension, &bench.outer_implicit)?;
        signing_seed.zeroize();
        let outer_signer = Signer {
            address_tag: 0,
            account_id: &bench.account,
            signature_tag: 0,
            signature: MultiSignature::Ed25519(&bench.outer_signature.bytes),
        };
        bench.shield_output_len = signed::write_parts(
            &outer_signer,
            &bench.outer_extension,
            outer_call,
            &mut bench.output,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        Ok(bench)
    }

    /// Workspace bytes reported for `subtensor.signing_transaction.ed25519`.
    pub(crate) const fn ordinary_workspace_bytes(&self) -> usize {
        self.ordinary_workspace.len()
    }

    /// Scratch bytes reported for `subtensor.signing_transaction.ed25519`.
    pub(crate) const fn ordinary_scratch_bytes(&self) -> usize {
        self.inner_trie_scratch.len()
    }

    /// Output bytes reported for `subtensor.signing_transaction.ed25519`.
    pub(crate) const fn ordinary_output_bytes(&self) -> usize {
        self.ordinary_expected.len()
    }

    /// Workspace bytes reported for `shield.transaction.ed25519`.
    pub(crate) const fn shield_workspace_bytes(&self) -> usize {
        self.combined_workspace.len() + self.outer_proof_workspace.len()
    }

    /// Scratch bytes reported for `shield.transaction.ed25519`.
    pub(crate) const fn shield_scratch_bytes(&self) -> usize {
        let trie = self.inner_trie_scratch.len() + self.outer_trie_scratch.len();
        let shield = size_of::<ciphertext::Scratch>();
        if trie > shield { trie } else { shield }
    }

    /// Output bytes reported for `shield.transaction.ed25519`.
    pub(crate) const fn shield_output_bytes(&self) -> usize {
        self.shield_output_len
    }

    /// Workspace bytes reported for `subtensor.versioned_order.ed25519`.
    pub(crate) const fn order_workspace_bytes(&self) -> usize {
        self.order_proof_workspace.len() + size_of::<Order>()
    }

    /// Runs `subtensor.signing_transaction.ed25519`.
    pub(crate) fn ordinary(&mut self) -> Result<u64, BenchError> {
        let upgrade_slices: Vec<&[u8]> = self.upgrade_nodes.iter().map(Vec::as_slice).collect();
        let opened = transaction::Transaction::open(
            measure::opaque(&self.ordinary_proof),
            &crate::cases::metadata::REMARK_CALL,
            &self.extension,
            &self.implicit,
            &mut self.ordinary_workspace,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let prepared = signing_transaction::prepare(&opened)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let _ = signing_transaction::bind(
            opened.parts(),
            &self.encoded_header,
            upgrade_slices.as_slice(),
            &mut self.inner_trie_scratch,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let payload = Payload {
            call: &crate::cases::metadata::REMARK_CALL,
            extension: &self.extension,
            implicit: &self.implicit,
        };
        signing_transaction::verify_with(&payload, |message| {
            sign::verify_ed25519(&self.account, &self.inner_signature.bytes, message)
        })
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let signer = Signer {
            address_tag: prepared.encoding.address,
            account_id: &self.account,
            signature_tag: prepared.encoding.ed25519,
            signature: MultiSignature::Ed25519(&self.inner_signature.bytes),
        };
        let written = signed::write_parts(
            &signer,
            &self.extension,
            &crate::cases::metadata::REMARK_CALL,
            &mut self.output,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let result = self.output.get(..written).ok_or(BenchError::OutputMismatch)?;
        if result != self.ordinary_expected.as_slice() {
            return Err(BenchError::OutputMismatch);
        }
        Ok(measure::observe_bytes(result))
    }

    /// Runs `shield.transaction.ed25519`.
    pub(crate) fn encrypted(&mut self) -> Result<u64, BenchError> {
        let outer_call_len = self.seal_inner_to_outer()?;
        let outer_call =
            self.outer_call_buf.get(..outer_call_len).ok_or(BenchError::OutputMismatch)?;
        let outer_payload = Payload {
            call: outer_call,
            extension: &self.outer_extension,
            implicit: &self.outer_implicit,
        };
        signing_transaction::verify_with(&outer_payload, |message| {
            sign::verify_ed25519(&self.account, &self.outer_signature.bytes, message)
        })
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let outer_signer = Signer {
            address_tag: 0,
            account_id: &self.account,
            signature_tag: 0,
            signature: MultiSignature::Ed25519(&self.outer_signature.bytes),
        };
        let written =
            signed::write_parts(&outer_signer, &self.outer_extension, outer_call, &mut self.output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
        let result = self.output.get(..written).ok_or(BenchError::OutputMismatch)?;
        Ok(measure::observe_bytes(result))
    }

    /// Runs `subtensor.versioned_order.ed25519`.
    pub(crate) fn order(&mut self) -> Result<u64, BenchError> {
        let value = ProofValueCursor::open(
            measure::opaque(&self.order_envelope),
            measure::opaque(&self.order_encoded),
            &mut self.order_proof_workspace,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let retained = Order::try_new(&value, &self.order_account, SigningForm::Readable)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let output = retained
            .multi_signature_ed25519(&value, &self.order_signature)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let first = output.first().copied().ok_or(BenchError::OutputMismatch)?;
        let tail = output.get(1..).ok_or(BenchError::OutputMismatch)?;
        if first != 0 || tail != self.order_signature.bytes.as_slice() {
            return Err(BenchError::OutputMismatch);
        }
        Ok(measure::observe_bytes(&output))
    }

    /// Verifies the combined Shield proof, checks inner signature, and seals the inner extrinsic.
    fn seal_inner_to_outer(&mut self) -> Result<usize, BenchError> {
        let upgrade_slices: Vec<&[u8]> = self.upgrade_nodes.iter().map(Vec::as_slice).collect();
        let shield_slices: Vec<&[u8]> = self.shield_nodes.iter().map(Vec::as_slice).collect();
        let opened = transaction::Transaction::open(
            measure::opaque(&self.combined_proof),
            &crate::cases::metadata::REMARK_CALL,
            &self.extension,
            &self.implicit,
            &mut self.combined_workspace,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let prepared = signing_transaction::prepare(&opened)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let mortality = signing_transaction::bind(
            opened.parts(),
            &self.encoded_header,
            upgrade_slices.as_slice(),
            &mut self.inner_trie_scratch,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let outer_measure = verify::measure(&self.combined_proof)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let outer_parts = Parts::open(
            &self.combined_proof,
            &outer_measure,
            &self.outer_extension,
            &self.outer_implicit,
            &mut self.outer_proof_workspace,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let outer_index =
            ProofIndex::try_new(shield_slices.as_slice(), &mut self.outer_trie_scratch)
                .map_err(|_failed| BenchError::InvalidOperation)?;
        let mortal = match mortality {
            Mortality::Immortal => None,
            Mortality::Mortal(header) => Some(header),
        };
        let inner_input = bittensor_shield::transaction::Inner {
            parts: opened.parts(),
            account: &self.account,
            mortal,
        };
        let outer_input = bittensor_shield::transaction::Outer {
            parts: &outer_parts,
            account: &self.account,
            encoded_header: &self.encoded_header,
        };
        let binding = bittensor_shield::transaction::bind(&inner_input, &outer_input, &outer_index)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let call = binding.call;
        let next_key = *binding.next_key;
        self.verify_and_seal_inner(
            prepared.encoding.address,
            prepared.encoding.ed25519,
            call,
            &next_key,
        )
    }

    /// Verifies the inner Ed25519 signature, encodes the inner extrinsic, and seals it to `next_key`.
    fn verify_and_seal_inner(
        &mut self,
        address_tag: u8,
        signature_tag: u8,
        call: bittensor_shield::transaction::CallEncoding,
        next_key: &[u8; kem::ENCAPSULATION_KEY_BYTES],
    ) -> Result<usize, BenchError> {
        let inner_payload = Payload {
            call: &crate::cases::metadata::REMARK_CALL,
            extension: &self.extension,
            implicit: &self.implicit,
        };
        signing_transaction::verify_with(&inner_payload, |message| {
            sign::verify_ed25519(&self.account, &self.inner_signature.bytes, message)
        })
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let inner_signer = Signer {
            address_tag,
            account_id: &self.account,
            signature_tag,
            signature: MultiSignature::Ed25519(&self.inner_signature.bytes),
        };
        let inner_len = signed::write_parts(
            &inner_signer,
            &self.extension,
            &crate::cases::metadata::REMARK_CALL,
            &mut self.inner_extrinsic_buf,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        let inner_wire =
            self.inner_extrinsic_buf.get(..inner_len).ok_or(BenchError::OutputMismatch)?;
        bittensor_shield::transaction::seal(
            call,
            next_key,
            inner_wire,
            &self.shield_seed,
            &self.shield_nonce,
            &mut self.shield_scratch,
            &mut self.outer_call_buf,
        )
        .map_err(|_failed| BenchError::InvalidOperation)
    }
}

/// Allocates workspaces and buffers for a [`RetainedBench`] before sealing the reference Shield tx.
fn build_unsealed(
    proofs: PreparedProofs,
    order: PreparedOrder,
    account: &[u8; 32],
    inner_signature: &Signature,
    ordinary_expected: Vec<u8>,
) -> Result<RetainedBench, BenchError> {
    let ordinary_ws_len = transaction::Transaction::workspace_len(&proofs.ordinary_proof)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    let combined_ws_len = transaction::Transaction::workspace_len(&proofs.combined_proof)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    let inner_trie_len = trie::index_workspace_len(proofs.upgrade_nodes.len())
        .ok_or(BenchError::InvalidOperation)?;
    let outer_trie_len =
        trie::index_workspace_len(proofs.shield_nodes.len()).ok_or(BenchError::InvalidOperation)?;
    let bounds = bittensor_shield::transaction::bounds(
        proofs.extension.len(),
        crate::cases::metadata::REMARK_CALL.len(),
        proofs.outer_extension.len(),
    )
    .map_err(|_failed| BenchError::InvalidOperation)?;
    let output_len = ordinary_expected.len().max(bounds.final_extrinsic);
    Ok(RetainedBench {
        ordinary_proof: proofs.ordinary_proof,
        combined_proof: proofs.combined_proof,
        extension: proofs.extension,
        implicit: proofs.implicit,
        outer_extension: proofs.outer_extension,
        outer_implicit: proofs.outer_implicit,
        ordinary_workspace: vec![0_u8; ordinary_ws_len],
        combined_workspace: vec![0_u8; combined_ws_len],
        outer_proof_workspace: vec![0_u8; combined_ws_len],
        inner_trie_scratch: vec![0_u8; inner_trie_len],
        outer_trie_scratch: vec![0_u8; outer_trie_len],
        encoded_header: proofs.encoded_header,
        upgrade_nodes: proofs.upgrade_nodes,
        shield_nodes: proofs.shield_nodes,
        account: *account,
        inner_signature: *inner_signature,
        outer_signature: Signature { bytes: [0_u8; ed25519::SIGNATURE_BYTES] },
        shield_scratch: Box::new(ciphertext::Scratch::EMPTY),
        shield_seed: [0x65_u8; kem::SEED_BYTES],
        shield_nonce: [0x87_u8; aead::NONCE_BYTES],
        inner_extrinsic_buf: vec![0_u8; bounds.inner_extrinsic],
        outer_call_buf: vec![0_u8; bounds.outer_call],
        output: vec![0_u8; output_len],
        ordinary_expected,
        shield_output_len: 0,
        order_envelope: order.envelope,
        order_encoded: order.encoded,
        order_proof_workspace: vec![0_u8; order.workspace_len],
        order_account: order.account,
        order_signature: order.signature,
    })
}

/// Loads signing and Shield transaction vectors and generates their RFC-0078 proofs.
fn prepare_proofs(
    metadata: &Metadata<'_>,
    info: &wire::DigestFields<'_>,
) -> Result<PreparedProofs, BenchError> {
    let header_row = vector::first_row(signing::TRANSACTION)?;
    let shield_row = vector::first_row(vectors::shield::TRANSACTION)?;
    let extension = vector::parse_vec(vector::cell(&header_row, "extension")?)?;
    let mut implicit = vector::parse_vec(vector::cell(&header_row, "implicit")?)?;
    let encoded_header = vector::parse_vec(vector::cell(&header_row, "encoded_header")?)?;
    let upgrade_nodes =
        vector::parse_hex_list(vector::cell(&header_row, "last_runtime_upgrade_proof_nodes")?)?;
    let outer_extension = vector::parse_vec(vector::cell(&shield_row, "outer_extension")?)?;
    let outer_implicit = vector::parse_vec(vector::cell(&shield_row, "outer_implicit")?)?;
    let shield_nodes = vector::parse_hex_list(vector::cell(&shield_row, "state_proof_nodes")?)?;
    let parts = TransactionParts {
        call: &crate::cases::metadata::REMARK_CALL,
        extension: &extension,
        implicit: &implicit,
    };
    let (ordinary_proof, digest) = generate_transaction_proof(metadata, &parts, None, info)?;
    let extra = proof::call_input(metadata, &outer_extension, &outer_implicit)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    let (combined_proof, combined_digest) =
        generate_transaction_proof(metadata, &parts, Some(&extra), info)?;
    if digest != combined_digest {
        return Err(BenchError::OutputMismatch);
    }
    let digest_start =
        implicit.len().checked_sub(digest.len()).ok_or(BenchError::InvalidFixture)?;
    if let Some(tail) = implicit.get_mut(digest_start..) {
        // reason: `tail` was sliced to `digest.len()` bytes.
        for (target, source) in tail.iter_mut().zip(digest) {
            *target = source;
        }
    }
    Ok(PreparedProofs {
        ordinary_proof,
        combined_proof,
        extension,
        implicit,
        outer_extension,
        outer_implicit,
        encoded_header,
        upgrade_nodes,
        shield_nodes,
    })
}

/// Loads the `VersionedOrder` vector and builds its RFC-0078 value-proof envelope.
fn prepare_order(
    metadata: &Metadata<'_>,
    info: &wire::DigestFields<'_>,
) -> Result<PreparedOrder, BenchError> {
    let row = vector::first_row(versioned_order::ORDERS)?;
    let encoded = vector::parse_vec(vector::cell(&row, "encoded")?)?;
    let account = vector::parse_array(vector::cell(&row, "signer")?)?;
    let sig_bytes = vector::parse_array(vector::cell(&row, "readable_ed25519_signature")?)?;
    let order_type = find_versioned_order_type(metadata)?;
    let generator = Generator::value(metadata, order_type, &encoded, info)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let out_len = generator.output_len().map_err(|_failed| BenchError::InvalidOperation)?;
    let mut envelope = vec![0_u8; out_len];
    let written = generator
        .write(&mut scratch, &mut envelope)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    envelope.truncate(written.len);
    let workspace_len =
        ProofValueCursor::scratch_len(&envelope).map_err(|_failed| BenchError::InvalidOperation)?;
    Ok(PreparedOrder {
        envelope,
        encoded,
        workspace_len,
        account,
        signature: Signature { bytes: sig_bytes },
    })
}

/// Signs a transaction payload with Ed25519 using `seed`.
fn sign_payload(
    seed: &Seed,
    call: &[u8],
    extension: &[u8],
    implicit: &[u8],
) -> Result<Signature, BenchError> {
    let mut message_buf = [0_u8; extrinsic::MAX_SIGNING_MESSAGE_BYTES];
    let payload = Payload { call, extension, implicit };
    let message = message::write_transaction_fixed(&payload, &mut message_buf)
        .ok_or(BenchError::InvalidOperation)?;
    let sig = seed.sign(message).map_err(|_failed| BenchError::InvalidOperation)?;
    message_buf.zeroize();
    Ok(sig)
}

/// Encodes an Ed25519 signed extrinsic into a freshly sized vector.
fn encode_ed25519_extrinsic(
    account: &[u8; 32],
    signature: &Signature,
    extension: &[u8],
    call: &[u8],
) -> Result<Vec<u8>, BenchError> {
    let len = signed::encoded_len(SigningScheme::Ed25519, extension.len(), call.len())
        .ok_or(BenchError::InvalidOperation)?;
    let mut output = vec![0_u8; len];
    let signer = Signer {
        address_tag: 0,
        account_id: account,
        signature_tag: 0,
        signature: MultiSignature::Ed25519(&signature.bytes),
    };
    let written = signed::write_parts(&signer, extension, call, &mut output)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    if written != len {
        return Err(BenchError::OutputMismatch);
    }
    Ok(output)
}

/// Generates a transaction RFC-0078 proof into a freshly allocated vector.
fn generate_transaction_proof(
    metadata: &Metadata<'_>,
    parts: &TransactionParts<'_>,
    additional: Option<&CallInput<'_>>,
    info: &wire::DigestFields<'_>,
) -> Result<(Vec<u8>, [u8; 32]), BenchError> {
    let generator = Generator::transaction(metadata, parts, additional, info)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    let mut scratch = vec![0_u8; generator.scratch_len()];
    let out_len = generator.output_len().map_err(|_failed| BenchError::InvalidOperation)?;
    let mut output = vec![0_u8; out_len];
    let written = generator
        .write(&mut scratch, &mut output)
        .map_err(|_failed| BenchError::InvalidOperation)?;
    output.truncate(written.len);
    Ok((output, written.digest))
}

/// Finds the `TypeId` of `pallet_limit_orders::VersionedOrder` in `metadata`.
fn find_versioned_order_type(metadata: &Metadata<'_>) -> Result<TypeId, BenchError> {
    for raw in 0..metadata.type_count() {
        let id = TypeId::new(raw);
        let path = metadata.path(id).map_err(|_failed| BenchError::InvalidOperation)?;
        let mut segments = path.iter();
        let first = segments.next().transpose().map_err(|_failed| BenchError::InvalidOperation)?;
        let second = segments.next().transpose().map_err(|_failed| BenchError::InvalidOperation)?;
        let third = segments.next().transpose().map_err(|_failed| BenchError::InvalidOperation)?;
        if first == Some(b"pallet_limit_orders".as_slice())
            && second == Some(b"VersionedOrder".as_slice())
            && third.is_none()
        {
            return Ok(id);
        }
    }
    Err(BenchError::InvalidFixture)
}
