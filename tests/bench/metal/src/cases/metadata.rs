//! Metadata opening, value cursor, encoder cursor, proof generation and extrinsic cursor benchmarks.

use bittensor_metadata::cursor::{Node, Shape, ValueCursor};
use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::encoder::cursor::EncoderCursor;
use bittensor_metadata::proof::generate::{Generator, TransactionParts};
use bittensor_metadata::proof::merkle;
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::value::Scalar;
use bittensor_runtime::cursor::{Decoder, ExtrinsicCursor, PartKind};
use bittensor_runtime::message::{self, Payload};
use vectors::regression;

use crate::cases::crypto;
use crate::error::BenchError;
use crate::{measure, vector};

/// Base encoded `System.Account` storage value (56 bytes).
pub(crate) const SYSTEM_ACCOUNT_BASE: [u8; 56] = [
    0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x63, 0xC0, 0xEE, 0xF1, 0x7D, 0x8D, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80,
];

/// Expected encoded `System.remark([1, 2, 3])` call bytes.
pub(crate) const REMARK_CALL: [u8; 6] = [0, 0, 12, 1, 2, 3];

/// Number of value nodes emitted by one `System.Account` traversal.
pub(crate) const SYSTEM_ACCOUNT_NODE_COUNT: usize = 14;

/// Number of synthetic `System.Account` values prepared for batch benchmarks.
const SYSTEM_ACCOUNT_COUNT: usize = 1_000;

/// Staging buffer length for `workflow.storage.system_account_key_c`.
pub(crate) const STORAGE_KEY_STAGING_BYTES: usize = 96;

/// Expected length of a `System.Account` storage key.
const SYSTEM_ACCOUNT_KEY_BYTES: usize = 80;

/// Unhashed signing payload length for `runtime.write_payload_c_in_unit`.
const SIGNING_PAYLOAD_BYTES: usize = 87;

/// Explicit extension bytes used for payload and signing benchmarks.
pub(crate) const BENCH_EXTENSION: [u8; 8] = [0x26, 0x00, 0xB6, 0xE0, 0x01, 0x00, 0x00, 0x00];

/// Implicit extension bytes used for payload and signing benchmarks.
pub(crate) const BENCH_IMPLICIT: [u8; 73] = [
    0x5F, 0x02, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];

/// Signed extrinsic bytes drained by `runtime.extrinsic_cursor.drain_signed_c_in_unit`.
const BENCH_SIGNED_EXTRINSIC: [u8; 83] = [
    0x45, 0x01, 0x84, 0x01, 0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x26, 0x00, 0xB6, 0xE0, 0x01, 0, 0, 0, 0, 0, 12, 1, 2, 3,
];

/// Extension bytes used by `metadata.proof.generate`.
const PROOF_EXTENSION: [u8; 8] = [0x86, 0x05, 0xB6, 0xE0, 0x01, 0x00, 0x00, 0x01];

/// Implicit bytes used by `metadata.proof.generate`.
const PROOF_IMPLICIT: [u8; 105] = [
    0x5F, 0x02, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x8F, 0x9C, 0xF8, 0x56, 0xBF, 0x55, 0x8A, 0x14,
    0x44, 0x0E, 0x75, 0x56, 0x9C, 0x9E, 0x58, 0x59, 0x47, 0x57, 0x04, 0x8D, 0x7B, 0x3A, 0x84, 0xB5,
    0xD2, 0x5F, 0x6B, 0xD9, 0x78, 0x26, 0x31, 0x05, 0x55, 0xF2, 0xBC, 0xF8, 0xEB, 0xEB, 0xB9, 0xB9,
    0x61, 0x27, 0x57, 0x6D, 0xC5, 0x68, 0x4C, 0x42, 0x0C, 0xCF, 0xF1, 0xB3, 0xF6, 0x91, 0xBA, 0xE8,
    0x77, 0xB8, 0x00, 0x1D, 0xA1, 0x7D, 0x24, 0xF8, 0x01, 0x91, 0x60, 0x27, 0x19, 0x7B, 0xBC, 0x20,
    0x40, 0xC9, 0xC7, 0x23, 0xA2, 0xEA, 0xC6, 0x51, 0xE4, 0x89, 0x9D, 0x59, 0xA8, 0x86, 0x0F, 0x5F,
    0x99, 0x65, 0x9A, 0x68, 0x71, 0xA3, 0xCA, 0xD7, 0x52,
];

/// Token decimals for RFC-0078 metadata digest info.
pub(crate) const TAO_DECIMALS: u8 = 9;

/// Token symbol for RFC-0078 metadata digest info.
pub(crate) const TAO_SYMBOL: &[u8] = b"TAO";

/// Encoded `System.remark` byte sequence payload (`[1, 2, 3]` with compact length `3 << 2 = 12`).
const REMARK_ENCODED_PAYLOAD: [u8; 4] = [0x0C, 0x01, 0x02, 0x03];

/// Prepared metadata workspace, synthetic `System.Account` values and proof buffers.
pub(crate) struct MetadataBench<'meta> {
    /// Opened FINNEY V16 metadata.
    metadata: &'meta Metadata<'meta>,
    /// Workspace byte length of the pinned FINNEY V16 metadata.
    workspace_len: usize,
    /// Scratch workspace reused by `init_known_workspace` and `open_metadata`.
    reopen_workspace: Vec<u8>,
    /// 1,000 varying encoded `System.Account` payloads.
    system_accounts: Vec<[u8; 56]>,
    /// Expected 80-byte `System.Account` storage key for the zero account.
    expected_zero_account_key: [u8; SYSTEM_ACCOUNT_KEY_BYTES],
    /// Pre-allocated scratch for `metadata.proof.generate`.
    proof_scratch: Vec<u8>,
    /// Pre-allocated output buffer for `metadata.proof.generate`.
    proof_output: Vec<u8>,
}

impl<'meta> MetadataBench<'meta> {
    /// Prepares all metadata and proof benchmark buffers from an already-opened `metadata`.
    pub(crate) fn try_new(
        metadata: &'meta Metadata<'meta>,
        workspace_len: usize,
    ) -> Result<Self, BenchError> {
        let key_row = vector::row_by_id(regression::STORAGE_KEY, "system.account.zero")?;
        let expected_zero_account_key = vector::parse_array(vector::cell(&key_row, "expected")?)?;

        let mut system_accounts = Vec::with_capacity(SYSTEM_ACCOUNT_COUNT);
        for index in 0..SYSTEM_ACCOUNT_COUNT {
            system_accounts.push(make_system_account(index));
        }

        let info = merkle::digest_info(metadata, TAO_DECIMALS, TAO_SYMBOL);
        let parts = TransactionParts {
            call: &REMARK_CALL,
            extension: &PROOF_EXTENSION,
            implicit: &PROOF_IMPLICIT,
        };
        let generator = Generator::transaction(metadata, &parts, None, &info)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let proof_scratch = vec![0_u8; generator.scratch_len()];
        let output_len = generator.output_len().map_err(|_failed| BenchError::InvalidOperation)?;
        let proof_output = vec![0_u8; output_len];

        Ok(Self {
            metadata,
            workspace_len,
            reopen_workspace: vec![0_u8; workspace_len],
            system_accounts,
            expected_zero_account_key,
            proof_scratch,
            proof_output,
        })
    }

    /// Workspace byte length of the pinned FINNEY V16 metadata.
    pub(crate) const fn workspace_len(&self) -> usize {
        self.workspace_len
    }

    /// Prepared synthetic `System.Account` payloads.
    pub(crate) fn system_accounts(&self) -> &[[u8; 56]] {
        &self.system_accounts
    }

    /// Runs `workflow.metadata.workspace_size_finney_v16`.
    pub(crate) fn workspace_size_finney(&self) -> Result<u64, BenchError> {
        let _ = self;
        let required = census::workspace_len(measure::opaque(subtensor_metadata::METADATA))
            .map_err(|_failed| BenchError::InvalidOperation)?;
        Ok(u64::try_from(required).unwrap_or(u64::MAX))
    }

    /// Runs `workflow.storage.system_account_100` or `workflow.storage.system_account_1000`.
    pub(crate) fn system_accounts_batch(&self, count: usize) -> Result<u64, BenchError> {
        let type_id = self
            .metadata
            .storage_value_type(b"System", b"Account")
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let slice = self.system_accounts.get(..count).ok_or(BenchError::InvalidFixture)?;
        let mut checksum = measure::SYSTEM_ACCOUNT_CHECKSUM_SEED;
        for encoded in slice {
            let mut cursor =
                ValueCursor::new(self.metadata, type_id, measure::opaque(encoded.as_slice()));
            let mut nodes: [Option<Node<'_>>; SYSTEM_ACCOUNT_NODE_COUNT] =
                [None; SYSTEM_ACCOUNT_NODE_COUNT];
            let batch = cursor
                .next_nodes(|node, slot| *slot = Some(node), &mut nodes)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            if batch.written != SYSTEM_ACCOUNT_NODE_COUNT || !batch.done {
                return Err(BenchError::OutputMismatch);
            }
            let mut leaf_count: usize = 0;
            for node in nodes.into_iter().flatten() {
                if let Shape::Primitive(scalar) = node.value {
                    checksum = measure::mix_system_account_leaf(checksum, scalar_to_u128(&scalar)?);
                    leaf_count = leaf_count.saturating_add(1);
                }
            }
            if leaf_count != measure::SYSTEM_ACCOUNT_LEAF_COUNT {
                return Err(BenchError::OutputMismatch);
            }
        }
        Ok(checksum)
    }

    /// Runs `workflow.storage.system_account_same_task_100` or `1000`.
    pub(crate) fn system_accounts_same_task(&self, count: usize) -> Result<u64, BenchError> {
        let type_id = self
            .metadata
            .storage_value_type(b"System", b"Account")
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let slice = self.system_accounts.get(..count).ok_or(BenchError::InvalidFixture)?;
        let mut checksum = measure::SYSTEM_ACCOUNT_CHECKSUM_SEED;
        for encoded in slice {
            let mut cursor =
                ValueCursor::new(self.metadata, type_id, measure::opaque(encoded.as_slice()));
            let mut leaf_count: usize = 0;
            // Bound: each pass advances the cursor over the finite 56-byte System.Account value until done.
            while let Some(node) =
                cursor.next_node().map_err(|_failed| BenchError::InvalidOperation)?
            {
                if let Shape::Primitive(scalar) = node.value {
                    checksum = measure::mix_system_account_leaf(checksum, scalar_to_u128(&scalar)?);
                    leaf_count = leaf_count.saturating_add(1);
                }
            }
            if !cursor.done().map_err(|_failed| BenchError::InvalidOperation)?
                || leaf_count != measure::SYSTEM_ACCOUNT_LEAF_COUNT
            {
                return Err(BenchError::OutputMismatch);
            }
        }
        Ok(checksum)
    }

    /// Runs `workflow.storage.system_account_control_100` or `1000`.
    pub(crate) fn system_accounts_control(&self, count: usize) -> Result<u64, BenchError> {
        let slice = self.system_accounts.get(..count).ok_or(BenchError::InvalidFixture)?;
        let mut checksum = measure::SYSTEM_ACCOUNT_CHECKSUM_SEED;
        for encoded in slice {
            let bytes = measure::opaque(encoded);
            for offset in [0_usize, 4, 8, 12] {
                let word = read_u32_le(bytes, offset)?;
                checksum = measure::mix_system_account_leaf(checksum, u128::from(word));
            }
            for offset in [16_usize, 24, 32] {
                let word = read_u64_le(bytes, offset)?;
                checksum = measure::mix_system_account_leaf(checksum, u128::from(word));
            }
            let flags = read_u128_le(bytes, 40)?;
            checksum = measure::mix_system_account_leaf(checksum, flags);
        }
        Ok(checksum)
    }

    /// Runs `workflow.storage.system_account_key_c`.
    pub(crate) fn system_account_key_dynamic(&self) -> Result<u64, BenchError> {
        let zero_account = [0_u8; 32];
        let mut observation: u64 = 0;
        for _ in 0..crypto::MICRO_ITERATIONS {
            let mut output = [0_u8; STORAGE_KEY_STAGING_BYTES];
            let mut cursor =
                EncoderCursor::init_storage_key(self.metadata, b"System", b"Account", output.len())
                    .map_err(|_failed| BenchError::InvalidOperation)?;
            let _ = cursor
                .push_encoded(measure::opaque(&zero_account), &mut output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            let written =
                cursor.finalize(&mut output).map_err(|_failed| BenchError::InvalidOperation)?;
            let key = output.get(..written).ok_or(BenchError::OutputMismatch)?;
            if key != self.expected_zero_account_key.as_slice() {
                return Err(BenchError::OutputMismatch);
            }
            observation = observation.wrapping_add(u64::try_from(written).unwrap_or(u64::MAX));
        }
        Ok(observation)
    }

    /// Runs `runtime.call.typed_outer_rust`.
    pub(crate) fn call_typed_outer(&self) -> Result<u64, BenchError> {
        let mut checksum: u64 = 0;
        for _ in 0..crypto::MICRO_ITERATIONS {
            let mut output = [0_u8; REMARK_CALL.len()];
            let mut encoder =
                EncoderCursor::init_type(self.metadata, self.metadata.call_ty(), output.len());
            let _ = encoder
                .push_variant(0, &mut output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            let _ = encoder
                .push_variant(0, &mut output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            let _ = encoder
                .push_sequence(3, &mut output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            for byte in [1_u8, 2, 3] {
                let _ = encoder
                    .push_primitive(&Scalar::U8(measure::opaque(byte)), &mut output)
                    .map_err(|_failed| BenchError::InvalidOperation)?;
            }
            let written =
                encoder.finalize(&mut output).map_err(|_failed| BenchError::InvalidOperation)?;
            if written != REMARK_CALL.len() || output != REMARK_CALL {
                return Err(BenchError::OutputMismatch);
            }
            checksum = checksum.wrapping_add(measure::observe_bytes(&output));
        }
        Ok(checksum)
    }

    /// Runs `runtime.call.write_c_in_unit`.
    pub(crate) fn call_write(&self) -> Result<u64, BenchError> {
        let mut checksum: u64 = 0;
        for _ in 0..crypto::MICRO_ITERATIONS {
            let mut output = [0_u8; REMARK_CALL.len()];
            let mut encoder =
                EncoderCursor::init_call(self.metadata, b"System", b"remark", output.len())
                    .map_err(|_failed| BenchError::InvalidOperation)?;
            let _ = encoder
                .push_sequence(3, &mut output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            for byte in [1_u8, 2, 3] {
                let _ = encoder
                    .push_primitive(&Scalar::U8(measure::opaque(byte)), &mut output)
                    .map_err(|_failed| BenchError::InvalidOperation)?;
            }
            let written =
                encoder.finalize(&mut output).map_err(|_failed| BenchError::InvalidOperation)?;
            if written != REMARK_CALL.len() || output != REMARK_CALL {
                return Err(BenchError::OutputMismatch);
            }
            let first = output.first().copied().ok_or(BenchError::OutputMismatch)?;
            checksum = checksum
                .wrapping_add(u64::try_from(written).unwrap_or(u64::MAX))
                .wrapping_add(u64::from(first));
        }
        Ok(checksum)
    }

    /// Runs `runtime.call.push_encoded_c_in_unit`.
    pub(crate) fn call_push_encoded(&self) -> Result<u64, BenchError> {
        let mut checksum: u64 = 0;
        for _ in 0..crypto::MICRO_ITERATIONS {
            let mut output = [0_u8; REMARK_CALL.len()];
            let mut encoder =
                EncoderCursor::init_call(self.metadata, b"System", b"remark", output.len())
                    .map_err(|_failed| BenchError::InvalidOperation)?;
            let _ = encoder
                .push_encoded(measure::opaque(&REMARK_ENCODED_PAYLOAD), &mut output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            let written =
                encoder.finalize(&mut output).map_err(|_failed| BenchError::InvalidOperation)?;
            if written != REMARK_CALL.len() || output != REMARK_CALL {
                return Err(BenchError::OutputMismatch);
            }
            checksum = checksum.wrapping_add(measure::observe_bytes(&output));
        }
        Ok(checksum)
    }

    /// Runs `runtime.value.bytes_c_in_unit`.
    pub(crate) fn value_bytes(&self) -> Result<u64, BenchError> {
        let expected = [0x5A_u8; 32];
        let mut checksum: u64 = 0;
        for _ in 0..crypto::MICRO_ITERATIONS {
            let mut output = [0_u8; 32];
            let mut encoder = EncoderCursor::init_type(self.metadata, TypeId::new(1), output.len());
            let _ = encoder
                .push_bytes(measure::opaque(&expected), &mut output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            let written =
                encoder.finalize(&mut output).map_err(|_failed| BenchError::InvalidOperation)?;
            if written != expected.len() || output != expected {
                return Err(BenchError::OutputMismatch);
            }
            checksum = checksum.wrapping_add(u64::try_from(written).unwrap_or(u64::MAX));
        }
        Ok(checksum)
    }

    /// Runs `runtime.write_payload_c_in_unit`.
    pub(crate) fn write_payload(&self) -> Result<u64, BenchError> {
        let payload =
            Payload { call: &REMARK_CALL, extension: &BENCH_EXTENSION, implicit: &BENCH_IMPLICIT };
        let mut output = [0_u8; SIGNING_PAYLOAD_BYTES];
        let mut checksum: u64 = 0;
        for _ in 0..crypto::MICRO_ITERATIONS {
            let written =
                message::write_payload(self.metadata, measure::opaque(&payload), &mut output)
                    .map_err(|_failed| BenchError::InvalidOperation)?;
            let first = output.first().copied().ok_or(BenchError::OutputMismatch)?;
            checksum = checksum
                .wrapping_add(u64::try_from(written).unwrap_or(u64::MAX))
                .wrapping_add(u64::from(first));
        }
        Ok(checksum)
    }

    /// Runs `runtime.extrinsic_cursor.drain_signed_c_in_unit`.
    pub(crate) fn extrinsic_cursor(&self) -> Result<u64, BenchError> {
        let decoder = Decoder::Metadata(self.metadata);
        let mut checksum: u64 = 0;
        for _ in 0..crypto::MICRO_ITERATIONS {
            let mut cursor =
                ExtrinsicCursor::open(decoder, measure::opaque(&BENCH_SIGNED_EXTRINSIC))
                    .map_err(|_failed| BenchError::InvalidOperation)?;
            let mut part_count: u64 = 0;
            // Bound: each pass consumes one extrinsic part from the finite 83-byte extrinsic until done.
            while let Some(part) = cursor
                .next(decoder, &BENCH_SIGNED_EXTRINSIC)
                .map_err(|_failed| BenchError::InvalidOperation)?
            {
                let (kind_tag, ext_len) = match part.kind {
                    PartKind::Address => (0_u64, 0_usize),
                    PartKind::Signature => (1_u64, 0_usize),
                    PartKind::Extension(name) => (2_u64, name.len()),
                    PartKind::Call => (3_u64, 0_usize),
                };
                checksum = checksum
                    .wrapping_add(u64::from(part.type_id.get()))
                    .wrapping_add(u64::try_from(part.encoded.len()).unwrap_or(u64::MAX))
                    .wrapping_add(u64::try_from(ext_len).unwrap_or(u64::MAX))
                    .wrapping_add(kind_tag);
                part_count = part_count.wrapping_add(1);
            }
            checksum = checksum.wrapping_add(part_count);
        }
        Ok(checksum)
    }

    /// Runs `metadata.value_cursor.call_c_in_unit`.
    pub(crate) fn value_cursor_call(&self) -> Result<u64, BenchError> {
        let mut checksum: u64 = 0;
        for _ in 0..crypto::MICRO_ITERATIONS {
            let mut cursor = ValueCursor::new(
                self.metadata,
                self.metadata.call_ty(),
                measure::opaque(&REMARK_CALL),
            );
            // Bound: each pass visits one node of the finite 6-byte System.remark call until done.
            while let Some(node) =
                cursor.next_node().map_err(|_failed| BenchError::InvalidOperation)?
            {
                checksum = checksum
                    .wrapping_add(u64::from(node.type_id.get()))
                    .wrapping_add(u64::try_from(node.child_count).unwrap_or(u64::MAX));
            }
        }
        Ok(checksum)
    }

    /// Runs `workflow.metadata.init_finney_v16_known_workspace`.
    pub(crate) fn init_known_workspace(&mut self) -> Result<u64, BenchError> {
        let mut required: usize = 0;
        let opened = Metadata::open(
            measure::opaque(subtensor_metadata::METADATA),
            &mut self.reopen_workspace,
            &mut required,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        if opened.is_none() || required != self.workspace_len {
            return Err(BenchError::OutputMismatch);
        }
        let _ = measure::opaque(opened);
        Ok(u64::try_from(required).unwrap_or(u64::MAX))
    }

    /// Runs `workflow.metadata.open_finney_v16`.
    pub(crate) fn open_metadata(&mut self) -> Result<u64, BenchError> {
        let sized = census::workspace_len(measure::opaque(subtensor_metadata::METADATA))
            .map_err(|_failed| BenchError::InvalidOperation)?;
        if sized != self.workspace_len {
            return Err(BenchError::OutputMismatch);
        }
        let mut required: usize = 0;
        let opened = Metadata::open(
            measure::opaque(subtensor_metadata::METADATA),
            &mut self.reopen_workspace,
            &mut required,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        if opened.is_none() || required != self.workspace_len {
            return Err(BenchError::OutputMismatch);
        }
        let _ = measure::opaque(opened);
        Ok(u64::try_from(required).unwrap_or(u64::MAX))
    }

    /// Runs `metadata.proof.generate`.
    pub(crate) fn proof_generate(&mut self) -> Result<u64, BenchError> {
        let info = merkle::digest_info(self.metadata, TAO_DECIMALS, TAO_SYMBOL);
        let parts = TransactionParts {
            call: &REMARK_CALL,
            extension: &PROOF_EXTENSION,
            implicit: &PROOF_IMPLICIT,
        };
        let generator = Generator::transaction(self.metadata, measure::opaque(&parts), None, &info)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let scratch_len = generator.scratch_len();
        let written = generator
            .write(&mut self.proof_scratch, &mut self.proof_output)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let slice = self.proof_output.get(..written.len).ok_or(BenchError::OutputMismatch)?;
        let first = slice.first().copied().ok_or(BenchError::OutputMismatch)?;
        let last = slice.last().copied().ok_or(BenchError::OutputMismatch)?;
        let digest0 = written.digest.first().copied().ok_or(BenchError::OutputMismatch)?;
        Ok(u64::try_from(written.len)
            .unwrap_or(u64::MAX)
            .wrapping_add(u64::try_from(scratch_len).unwrap_or(u64::MAX))
            .wrapping_add(u64::from(digest0))
            .wrapping_add(u64::from(first))
            .wrapping_add(u64::from(last)))
    }
}

/// Constructs the `index`-th synthetic `System.Account` SCALE payload.
fn make_system_account(index: usize) -> [u8; 56] {
    let mut account = SYSTEM_ACCOUNT_BASE;
    let base = u64::try_from(index).unwrap_or(u64::MAX);
    let u32_fields = [
        (0_usize, u32::try_from(base.wrapping_add(3)).unwrap_or(u32::MAX)),
        (4, u32::try_from(base.wrapping_add(1)).unwrap_or(u32::MAX)),
        (8, u32::try_from(base.wrapping_add(2)).unwrap_or(u32::MAX)),
        (12, u32::try_from(base.wrapping_add(3)).unwrap_or(u32::MAX)),
    ];
    for (offset, value) in u32_fields {
        if let Some(slot) = account.get_mut(offset..offset + 4) {
            // reason: `slot` is 4 bytes and `value.to_le_bytes()` is 4 bytes.
            for (target, source) in slot.iter_mut().zip(value.to_le_bytes()) {
                *target = source;
            }
        }
    }
    let u64_fields = [
        (16_usize, base.wrapping_add(4)),
        (24, base.wrapping_add(5)),
        (32, base.wrapping_add(6)),
        (40, base.wrapping_add(7)),
    ];
    for (offset, value) in u64_fields {
        if let Some(slot) = account.get_mut(offset..offset + 8) {
            // reason: `slot` is 8 bytes and `value.to_le_bytes()` is 8 bytes.
            for (target, source) in slot.iter_mut().zip(value.to_le_bytes()) {
                *target = source;
            }
        }
    }
    account
}

/// Converts a `System.Account` numeric primitive scalar into `u128`.
fn scalar_to_u128(scalar: &Scalar<'_>) -> Result<u128, BenchError> {
    match *scalar {
        Scalar::U32(value) => Ok(u128::from(value)),
        Scalar::U64(value) => Ok(u128::from(value)),
        Scalar::U128(bytes) => Ok(u128::from_le_bytes(bytes)),
        Scalar::Bool(_)
        | Scalar::Char(_)
        | Scalar::Str(_)
        | Scalar::U8(_)
        | Scalar::U16(_)
        | Scalar::U256(_)
        | Scalar::I8(_)
        | Scalar::I16(_)
        | Scalar::I32(_)
        | Scalar::I64(_)
        | Scalar::I128(_)
        | Scalar::I256(_) => Err(BenchError::OutputMismatch),
    }
}

/// Reads a little-endian `u32` at `offset` in `bytes`.
fn read_u32_le(bytes: &[u8], offset: usize) -> Result<u32, BenchError> {
    let slice = bytes.get(offset..offset + 4).ok_or(BenchError::OutputMismatch)?;
    let array = slice.as_array::<4>().ok_or(BenchError::OutputMismatch)?;
    Ok(u32::from_le_bytes(*array))
}

/// Reads a little-endian `u64` at `offset` in `bytes`.
fn read_u64_le(bytes: &[u8], offset: usize) -> Result<u64, BenchError> {
    let slice = bytes.get(offset..offset + 8).ok_or(BenchError::OutputMismatch)?;
    let array = slice.as_array::<8>().ok_or(BenchError::OutputMismatch)?;
    Ok(u64::from_le_bytes(*array))
}

/// Reads a little-endian `u128` at `offset` in `bytes`.
fn read_u128_le(bytes: &[u8], offset: usize) -> Result<u128, BenchError> {
    let slice = bytes.get(offset..offset + 16).ok_or(BenchError::OutputMismatch)?;
    let array = slice.as_array::<16>().ok_or(BenchError::OutputMismatch)?;
    Ok(u128::from_le_bytes(*array))
}
