//! The exports that write the RFC-0078 metadata digest of a metadata handle and the proofs of a
//! transaction or a value against it, and measure the scratch they take.

use core::ptr::NonNull;

use metadata::proof::generate::{Generator, TransactionParts};
use metadata::proof::{GenerateError, merkle};
use metadata::registry::TypeId;

use crate::admission;
use crate::metadata::handle::{AdmittedMetadata, Metadata};
use crate::metadata::{open, query};
use crate::range::{Extent, Separated};
use crate::slice::{self, MutSlice, Scratch, Slice};
use crate::status::Status;

/// The header's `BittensorMetalMetadataProofInput`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MetadataProofInput {
    /// The encoded call.
    pub call: Slice,
    /// The encoded explicit extension values.
    pub extension: Slice,
    /// The encoded implicit extension values.
    pub implicit: Slice,
    /// The chain's token decimals.
    pub decimals: u8,
    /// The chain's token symbol.
    pub token_symbol: Slice,
}

/// The header's `BittensorMetalMetadataProofTypeInput`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct MetadataProofTypeInput {
    /// The root Metadata `TypeId`.
    pub root_type_id: u32,
    /// The encoded SCALE value.
    pub encoded_value: Slice,
    /// The chain's token decimals.
    pub decimals: u8,
    /// The chain's token symbol.
    pub token_symbol: Slice,
}

const _: () = assert!(
    size_of::<MetadataProofInput>() == 4 * size_of::<Slice>() + size_of::<usize>()
        && align_of::<MetadataProofInput>() == align_of::<usize>()
        && size_of::<MetadataProofTypeInput>() == 2 * size_of::<Slice>() + 2 * size_of::<usize>()
        && align_of::<MetadataProofTypeInput>() == align_of::<usize>(),
    "metadata proof input layouts",
);

/// The out-parameters a proof write fills.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ProofOutputs {
    /// The scratch the proof's tree takes.
    pub scratch: Scratch,
    /// Where the scratch the tree needs goes.
    pub scratch_required: Option<NonNull<usize>>,
    /// The proof's bytes.
    pub output: MutSlice,
    /// Where the proof's length goes.
    pub written: Option<NonNull<usize>>,
    /// Where the metadata digest goes.
    pub metadata_hash: Option<NonNull<[u8; open::DIGEST_BYTES]>>,
}

/// The out-parameters of a proof write, admitted.
pub(crate) struct AdmittedOutputs {
    /// The scratch slice.
    scratch: MutSlice,
    /// Where the scratch the tree needs goes.
    scratch_required: NonNull<usize>,
    /// The proof's output slice.
    output: MutSlice,
    /// Where the proof's length goes.
    written: NonNull<usize>,
    /// Where the metadata digest goes.
    metadata_hash: NonNull<[u8; open::DIGEST_BYTES]>,
    /// Separation evidence for both slices.
    separated: Separated,
}

/// Outputs a proof write fills.
pub(crate) const PROOF_OUTPUTS: usize = 5;

impl ProofOutputs {
    /// The writable output extents in C parameter order.
    pub(crate) fn writable(&self) -> [Extent; PROOF_OUTPUTS] {
        [
            self.scratch.extent(),
            Extent::pointee(self.scratch_required),
            self.output.extent(),
            Extent::pointee(self.written),
            Extent::pointee(self.metadata_hash),
        ]
    }
}

/// Writes the scratch bytes a metadata digest or a proof of `metadata` takes to `out_required`.
///
/// # Safety
///
/// `metadata`, when not null and aligned, is a handle `bittensor_metal_metadata_init` wrote,
/// whose bytes are unchanged; `out_required`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_encode_scratch_size(
    metadata: Option<NonNull<Metadata>>,
    out_required: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { scratch_size(metadata, out_required) })
}

/// Writes the RFC-0078 digest of `metadata` with the token `decimals` and `token_symbol` to
/// `out_metadata_hash`, building its tree in `scratch`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_encode_scratch_size`]; `token_symbol` lends readable
/// bytes and `scratch` bytes for writing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_hash(
    metadata: Option<NonNull<Metadata>>,
    decimals: u8,
    token_symbol: Slice,
    scratch: Scratch,
    out_metadata_hash: Option<NonNull<[u8; open::DIGEST_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        hash(metadata, decimals, token_symbol, scratch, out_metadata_hash)
    })
}

/// Writes the RFC-0078 proof of the transaction in `input` to `out`.
///
/// Its length goes to `out_written`, the metadata digest to `out_metadata_hash` and the scratch
/// it took to `out_scratch_required`.
///
/// A short scratch writes the scratch and the output it needs and gives
/// `BITTENSOR_METAL_STATUS_INSUFFICIENT_SCRATCH`; a short output writes the output it needs and
/// gives `BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_hash`]; `input`, when not null and aligned, is readable along
/// with its slices, `out` lends bytes for writing, and the out-parameters, when not null, are
/// valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_encode(
    metadata: Option<NonNull<Metadata>>,
    input: Option<NonNull<MetadataProofInput>>,
    scratch: Scratch,
    output_scratch_required: Option<NonNull<usize>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
    output_metadata_hash: Option<NonNull<[u8; open::DIGEST_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        transaction_proof(
            metadata,
            input,
            &ProofOutputs {
                scratch,
                scratch_required: output_scratch_required,
                output,
                written: output_written,
                metadata_hash: output_metadata_hash,
            },
        )
    })
}

/// Writes the envelope of the RFC-0078 proof of the value in `input` to `output`, as
/// [`bittensor_metal_metadata_proof_encode`] writes a transaction's proof.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_encode(
    metadata: Option<NonNull<Metadata>>,
    input: Option<NonNull<MetadataProofTypeInput>>,
    scratch: Scratch,
    output_scratch_required: Option<NonNull<usize>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
    output_metadata_hash: Option<NonNull<[u8; open::DIGEST_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        value_proof(
            metadata,
            input,
            &ProofOutputs {
                scratch,
                scratch_required: output_scratch_required,
                output,
                written: output_written,
                metadata_hash: output_metadata_hash,
            },
        )
    })
}

/// Measures the scratch size required for a metadata buffer.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_encode_scratch_size`].
unsafe fn scratch_size(
    carrier: Option<NonNull<Metadata>>,
    out_required: Option<NonNull<usize>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) =
        unsafe { query::admitted_metadata(carrier, [Extent::pointee(out_required)], []) }?;
    let output = admission::admitted(out_required)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.metadata() }?;
    let measurement = merkle::measure_tree(&metadata).map_err(proof_encode_status)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, measurement.scratch) };
    Ok(())
}

/// Writes a metadata digest.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_hash`].
unsafe fn hash(
    carrier: Option<NonNull<Metadata>>,
    decimals: u8,
    token_symbol: Slice,
    scratch: Scratch,
    out_metadata_hash: Option<NonNull<[u8; open::DIGEST_BYTES]>>,
) -> Result<(), Status> {
    let writable = [scratch.extent(), Extent::pointee(out_metadata_hash)];
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, separated) =
        unsafe { query::admitted_metadata(carrier, writable, [token_symbol.extent()]) }?;
    // SAFETY: the caller guarantees the symbol is readable.
    let symbol = unsafe { admission::input(token_symbol) }?;
    let output = admission::admitted(out_metadata_hash)?;
    if str::from_utf8(symbol).is_err() {
        return Err(Status::InvalidArgument);
    }
    let mut roots = merkle::DigestInput {
        type_information_tree_root: [0_u8; open::DIGEST_BYTES],
        extrinsic_metadata_hash: [0_u8; open::DIGEST_BYTES],
    };
    // SAFETY: the handle is admitted and its bytes stay as init left them; `scratch` is separated.
    let spec_name = unsafe { build_hash_inputs(&bound, scratch, separated, &mut roots) }?;
    // SAFETY: `out` is admitted and separated from every buffer of the call.
    unsafe { write_digest(&bound, spec_name, decimals, symbol, &roots, output) }
}

/// Computes the RFC-0078 metadata digest from `roots` and writes it to `out` out of line so
/// `DigestFields` and the 32-byte digest do not occupy `hash`'s stack while `build_hash_inputs`
/// runs.
///
/// # Safety
///
/// `out` is admitted and separated from every buffer of the call.
// reason: keeps 56 bytes of `DigestFields` and digest return storage off `hash`'s stack during
// `build_hash_inputs` on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn write_digest(
    bound: &AdmittedMetadata,
    spec_name: &[u8],
    decimals: u8,
    symbol: &[u8],
    roots: &merkle::DigestInput,
    output: NonNull<[u8; open::DIGEST_BYTES]>,
) -> Result<(), Status> {
    let info = metadata::proof::wire::DigestFields {
        spec_version: bound.opened().spec_version,
        spec_name,
        base58_prefix: bound.opened().ss58_prefix,
        decimals,
        token_symbol: symbol,
    };
    let digest =
        merkle::digest_from_info(&info, roots).map_err(|_malformed| Status::MetadataMalformed)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, digest) };
    Ok(())
}

/// Builds the Merkle tree and writes its roots into `roots` out of line so `Metadata` and
/// `BuiltTree` are released before `merkle::digest_from_info` allocates its `Blake3` state on the
/// stack.
///
/// # Safety
///
/// `bound`'s bytes stay readable.
// reason: releases 260+ bytes of `Metadata` and `BuiltTree` stack slots before `digest_from_info`
// runs without returning `(DigestFields, DigestInput)` by value on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn build_hash_inputs<'call>(
    bound: &'call AdmittedMetadata,
    scratch: Scratch,
    separated: Separated,
    roots: &mut merkle::DigestInput,
) -> Result<&'call [u8], Status> {
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.metadata() }?;
    let measurement = merkle::measure_tree(&metadata).map_err(proof_encode_status)?;
    if scratch.len < measurement.scratch {
        return Err(Status::InsufficientScratch);
    }
    // SAFETY: `scratch` is separated and holds `measurement.scratch` bytes; zero only the prefix
    // the Merkle builder actually uses.
    let working =
        unsafe { admission::output_zeroed(scratch.bytes(), measurement.scratch, separated) }?;
    let built =
        merkle::write_tree(&metadata, &measurement, working).map_err(proof_encode_status)?;
    *roots = built.roots;
    Ok(metadata.spec_name())
}

/// Writes a transaction's metadata proof.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_encode`].
unsafe fn transaction_proof(
    carrier: Option<NonNull<Metadata>>,
    input_ptr: Option<NonNull<MetadataProofInput>>,
    outputs: &ProofOutputs,
) -> Result<(), Status> {
    let input_ptr = slice::aligned(input_ptr).map_err(Status::pointer)?;
    let writable = outputs.writable();
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, separated) =
        unsafe { query::admitted_metadata(carrier, writable, [Extent::pointee(Some(input_ptr))]) }?;
    // SAFETY: `input_ptr` is admitted aligned, separated from writable buffers, and readable.
    let proof_input = unsafe { input_ptr.read() };
    let lent = [
        proof_input.call.extent(),
        proof_input.extension.extent(),
        proof_input.implicit.extent(),
        proof_input.token_symbol.extent(),
    ];
    let separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    // SAFETY: the caller guarantees the values and the symbol are readable.
    let call = unsafe { admission::input(proof_input.call) }?;
    // SAFETY: as for the call.
    let extension = unsafe { admission::input(proof_input.extension) }?;
    // SAFETY: as for the call.
    let implicit = unsafe { admission::input(proof_input.implicit) }?;
    // SAFETY: as for the call.
    let symbol = unsafe { admission::input(proof_input.token_symbol) }?;
    let parts = TransactionParts { call, extension, implicit };
    let mut admitted_outputs = admit_outputs(outputs, separated)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    unsafe {
        write_transaction_proof(&bound, &parts, proof_input.decimals, symbol, &mut admitted_outputs)
    }
}

/// Generates and writes a transaction proof out of line.
///
/// # Safety
///
/// `bound`'s buffers stay readable and `admitted_outputs` are admitted and separated.
// reason: stack-frame barrier keeping the 350-byte Generator frame out of early-rejection calls
// of bittensor_metal_metadata_proof_encode on Cortex-M33.
#[inline(never)]
unsafe fn write_transaction_proof(
    bound: &AdmittedMetadata,
    parts: &TransactionParts<'_>,
    decimals: u8,
    symbol: &[u8],
    admitted_outputs: &mut AdmittedOutputs,
) -> Result<(), Status> {
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.metadata() }?;
    let info = merkle::digest_info(&metadata, decimals, symbol);
    let generator =
        Generator::transaction(&metadata, parts, None, &info).map_err(proof_encode_status)?;
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { written(&generator, admitted_outputs) }
}

/// Writes a value's metadata proof.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_encode`].
unsafe fn value_proof(
    carrier: Option<NonNull<Metadata>>,
    input_ptr: Option<NonNull<MetadataProofTypeInput>>,
    outputs: &ProofOutputs,
) -> Result<(), Status> {
    let input_ptr = slice::aligned(input_ptr).map_err(Status::pointer)?;
    let writable = outputs.writable();
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, separated) =
        unsafe { query::admitted_metadata(carrier, writable, [Extent::pointee(Some(input_ptr))]) }?;
    // SAFETY: `input_ptr` is admitted aligned, separated from writable buffers, and readable.
    let proof_input = unsafe { input_ptr.read() };
    let lent = [proof_input.encoded_value.extent(), proof_input.token_symbol.extent()];
    let separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    // SAFETY: the caller guarantees the value and the symbol are readable.
    let encoded = unsafe { admission::input(proof_input.encoded_value) }?;
    // SAFETY: as above.
    let symbol = unsafe { admission::input(proof_input.token_symbol) }?;
    let mut admitted_outputs = admit_outputs(outputs, separated)?;
    let root = TypeId::new(proof_input.root_type_id);
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    unsafe {
        write_value_proof(
            &bound,
            root,
            encoded,
            proof_input.decimals,
            symbol,
            &mut admitted_outputs,
        )
    }
}

/// Generates and writes a value proof out of line.
///
/// # Safety
///
/// `bound`'s buffers stay readable and `admitted_outputs` are admitted and separated.
// reason: stack-frame barrier keeping the 350-byte Generator frame out of early-rejection calls
// of bittensor_metal_metadata_proof_value_encode on Cortex-M33.
#[inline(never)]
unsafe fn write_value_proof(
    bound: &AdmittedMetadata,
    root: TypeId,
    encoded: &[u8],
    decimals: u8,
    symbol: &[u8],
    admitted_outputs: &mut AdmittedOutputs,
) -> Result<(), Status> {
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.metadata() }?;
    let info = merkle::digest_info(&metadata, decimals, symbol);
    let generator =
        Generator::value(&metadata, root, encoded, &info).map_err(proof_encode_status)?;
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { written(&generator, admitted_outputs) }
}

/// Admits the out-parameters of a proof write in C parameter order; every failure is an invalid
/// argument.
pub(crate) fn admit_outputs(
    outputs: &ProofOutputs,
    separated: Separated,
) -> Result<AdmittedOutputs, Status> {
    let scratch = outputs.scratch.bytes();
    let scratch_required = admission::admitted(outputs.scratch_required)?;
    let written = admission::admitted(outputs.written)?;
    let metadata_hash = admission::admitted(outputs.metadata_hash)?;
    Ok(AdmittedOutputs {
        scratch,
        scratch_required,
        output: outputs.output,
        written,
        metadata_hash,
        separated,
    })
}

/// Writes the proof `generator` measured: a short scratch publishes the scratch and output sizes,
/// and a short output publishes the output size.
///
/// # Safety
///
/// The out-parameters are admitted and separated from every buffer of the call.
pub(crate) unsafe fn written(
    generator: &Generator<'_, '_>,
    outputs: &mut AdmittedOutputs,
) -> Result<(), Status> {
    let scratch_needed = generator.scratch_len();
    let output_needed = generator.output_len().map_err(proof_encode_status)?;
    if outputs.scratch.len < scratch_needed {
        // SAFETY: the out-parameters are admitted and separated from every buffer.
        unsafe { admission::put(outputs.scratch_required, scratch_needed) };
        // SAFETY: as above.
        unsafe { admission::put(outputs.written, output_needed) };
        return Err(Status::InsufficientScratch);
    }
    if outputs.output.len < output_needed {
        // SAFETY: as above.
        unsafe { admission::put(outputs.written, output_needed) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the scratch is separated and holds `scratch_needed` bytes.
    let scratch =
        unsafe { admission::output_zeroed(outputs.scratch, scratch_needed, outputs.separated) }?;
    // SAFETY: the output is separated and holds `output_needed` bytes.
    let output =
        unsafe { admission::output_zeroed(outputs.output, output_needed, outputs.separated) }?;
    let proof = generator.write(scratch, output).map_err(proof_encode_status)?;
    // SAFETY: as above.
    unsafe { admission::put(outputs.metadata_hash, proof.digest) };
    // SAFETY: as above.
    unsafe { admission::put(outputs.written, proof.len) };
    // SAFETY: as above.
    unsafe { admission::put(outputs.scratch_required, scratch_needed) };
    Ok(())
}

/// The status of a digest or proof that cannot be written.
pub(crate) const fn proof_encode_status(failure: GenerateError) -> Status {
    match failure {
        GenerateError::InvalidTokenSymbol => Status::InvalidArgument,
        GenerateError::ScratchTooSmall => Status::InsufficientScratch,
        GenerateError::UnknownType => Status::RuntimeUnknownType,
        GenerateError::NestingTooDeep => Status::MetadataNestingTooDeep,
        GenerateError::UnsupportedExtrinsicVersion => Status::RuntimeUnsupportedExtrinsicVersion,
        GenerateError::OutputTooSmall => Status::OutputTooSmall,
        GenerateError::InvalidPrimitive
        | GenerateError::InvalidCompactPrimitive
        | GenerateError::InvalidField
        | GenerateError::Overflow
        | GenerateError::Malformed
        | GenerateError::MissingLeaf
        | GenerateError::ProofGeometryMismatch
        | GenerateError::InvalidSpecName => Status::MetadataMalformed,
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;
    extern crate std;

    use alloc::vec::Vec;
    use core::{ptr, slice};
    use std::sync;

    use crypto::hash;
    use metadata::proof::parts::Parts;
    use vectors::table::Row;
    use vectors::{bit_sequence, metadata_proof};

    use super::*;
    use crate::metadata::cursor::{ValueCursor, ValueEncoderCursor};
    use crate::metadata::encoder::{self, BitSequenceInput};
    use crate::metadata::handle::{self, ProofTransaction};
    use crate::metadata::node::{self, BitSequence, CursorNode, CursorNodeMutSlice};
    use crate::metadata::tests::{self, Carrier, Opened, Proven};
    use crate::metadata::{proof_transaction, proof_value, value};

    /// Bytes of a size output.
    const WORD: usize = size_of::<usize>();

    /// A size output no call wrote.
    const UNTOUCHED: usize = usize::from_le_bytes([tests::MARKER; WORD]);

    /// Nodes one batch read of a cursor walk writes.
    const BATCH: usize = 4;

    /// A token symbol that is not UTF-8.
    const INVALID_SYMBOL: &[u8] = &[0xFF];

    /// The bit-sequence set `v16-u16-msb0`, opened once per process.
    #[expect(
        clippy::disallowed_types,
        reason = "made once per test process and only read; its handles stay at its address"
    )]
    static U16_MSB0: sync::OnceLock<BitSet> = sync::OnceLock::new();

    /// Where the buffers of a proof write lie in one caller allocation, in bytes from its start.
    #[derive(Debug, Clone, Copy)]
    struct Places {
        /// The scratch.
        scratch: usize,
        /// Bytes of the scratch.
        scratch_len: usize,
        /// The proof's bytes.
        output: usize,
        /// Bytes of the output.
        out_len: usize,
        /// The scratch size.
        required: usize,
        /// The proof's length.
        written: usize,
        /// The metadata digest.
        digest: usize,
    }

    /// The proof the core writes for the same inputs.
    #[derive(Debug)]
    struct Expected {
        /// The proof's bytes.
        proof: Vec<u8>,
        /// The metadata digest.
        digest: [u8; open::DIGEST_BYTES],
        /// The scratch the tree takes.
        scratch: usize,
    }

    /// The memory of one proof write with the status it returned.
    #[derive(Debug)]
    struct Call {
        /// The status.
        status: Status,
        /// The caller allocation that holds every output.
        memory: Carrier,
        /// Where the outputs lie in it.
        places: Places,
    }

    /// What a proof write reads besides its outputs.
    #[derive(Debug, Clone, Copy)]
    enum Proved<'input> {
        /// A transaction.
        Transaction {
            /// Its call, explicit and implicit extension values.
            values: [&'input [u8]; 3],
        },
        /// One value of a root type.
        Value {
            /// The root type.
            root: u32,
            /// The value's encoding.
            encoded: &'input [u8],
        },
    }

    /// One output of a proof write.
    #[derive(Debug, Clone, Copy)]
    enum Output {
        /// The scratch.
        Scratch,
        /// The scratch size.
        Required,
        /// The proof's bytes.
        Out,
        /// The proof's length.
        Written,
        /// The metadata digest.
        Digest,
    }

    impl Output {
        /// Every output.
        const ALL: [Self; 5] =
            [Self::Scratch, Self::Required, Self::Out, Self::Written, Self::Digest];

        /// `outputs` with this one at `at`, one byte long when it is a buffer.
        fn moved(self, outputs: &ProofOutputs, at: *mut u8) -> ProofOutputs {
            let mut moved = *outputs;
            match self {
                Self::Scratch => moved.scratch = Scratch { ptr: at, len: 1 },
                Self::Required => moved.scratch_required = NonNull::new(at.cast()),
                Self::Out => moved.output = MutSlice { ptr: at, len: 1 },
                Self::Written => moved.written = NonNull::new(at.cast()),
                Self::Digest => moved.metadata_hash = NonNull::new(at.cast()),
            }
            moved
        }
    }

    impl Places {
        /// Places one after another for `scratch_len` scratch and `out_len` output bytes.
        fn apart(scratch_len: usize, out_len: usize) -> Self {
            let output = scratch_len.checked_next_multiple_of(WORD).unwrap();
            let required = sum(output, out_len).checked_next_multiple_of(WORD).unwrap();
            let written = sum(required, WORD);
            let digest = sum(written, WORD);
            Self { scratch: 0, scratch_len, output, out_len, required, written, digest }
        }

        /// Bytes the places span.
        fn len(self) -> usize {
            let ends = [
                sum(self.scratch, self.scratch_len),
                sum(self.output, self.out_len),
                sum(self.required, WORD),
                sum(self.written, WORD),
                sum(self.digest, open::DIGEST_BYTES),
            ];
            ends.into_iter().max().unwrap_or(0)
        }

        /// These places with `output` at `offset`.
        fn with(mut self, output: Output, offset: usize) -> Self {
            match output {
                Output::Scratch => self.scratch = offset,
                Output::Required => self.required = offset,
                Output::Out => self.output = offset,
                Output::Written => self.written = offset,
                Output::Digest => self.digest = offset,
            }
            self
        }

        /// These places with `len` bytes of scratch.
        fn with_scratch_len(mut self, len: usize) -> Self {
            self.scratch_len = len;
            self
        }

        /// These places with `len` bytes of output.
        fn with_out_len(mut self, len: usize) -> Self {
            self.out_len = len;
            self
        }

        /// The outputs at these places of `memory`.
        fn outputs(self, memory: &mut Carrier) -> ProofOutputs {
            ProofOutputs {
                scratch: Scratch {
                    ptr: tests::raw(memory.at(self.scratch)),
                    len: self.scratch_len,
                },
                scratch_required: memory.at(self.required),
                output: MutSlice { ptr: tests::raw(memory.at(self.output)), len: self.out_len },
                written: memory.at(self.written),
                metadata_hash: memory.at(self.digest),
            }
        }
    }

    impl Call {
        /// The size output at `offset`.
        fn word(&self, offset: usize) -> usize {
            self.memory.read(offset)
        }

        /// The scratch size the call reported.
        fn required(&self) -> usize {
            self.word(self.places.required)
        }

        /// The proof length the call reported.
        fn written(&self) -> usize {
            self.word(self.places.written)
        }

        /// The proof's bytes.
        fn output(&self) -> &[u8] {
            &self.memory.bytes()[self.places.output..sum(self.places.output, self.places.out_len)]
        }

        /// The metadata digest.
        fn digest(&self) -> &[u8] {
            &self.memory.bytes()[self.places.digest..sum(self.places.digest, open::DIGEST_BYTES)]
        }

        /// The scratch, output and digest bytes, which a refused write leaves.
        fn unwritten(&self) -> impl Iterator<Item = &u8> {
            let scratch = &self.memory.bytes()[..self.places.scratch_len];
            scratch.iter().chain(self.output()).chain(self.digest())
        }

        /// Whether the call left every output byte as it was.
        fn untouched(&self) -> bool {
            self.memory.bytes().iter().all(|&byte| byte == tests::MARKER)
        }
    }

    /// One bit-sequence vector: its bits in one store and order, and their encoding.
    #[derive(Debug)]
    struct BitVector {
        /// Number of bits.
        bit_len: u32,
        /// The bits, `0` and `1` characters in sequence order.
        bits: &'static str,
        /// The SCALE encoding.
        encoded: Vec<u8>,
        /// The stores the encoding ends with.
        storage: Vec<u8>,
    }

    /// One bit-sequence metadata set, opened, with the cells its checks read.
    #[derive(Debug)]
    struct BitSet {
        /// The metadata.
        opened: Opened,
        /// Its row.
        row: Row,
        /// The bit-sequence type.
        type_id: u32,
        /// The call's pallet and call index.
        prefix: Vec<u8>,
    }

    /// An export that starts a value cursor on one extension value of a proof transaction.
    type ExtensionStart = unsafe extern "C" fn(
        Option<NonNull<ProofTransaction>>,
        usize,
        Option<NonNull<ValueCursor>>,
    ) -> Status;

    /// Returns `left + right`.
    fn sum(left: usize, right: usize) -> usize {
        left.checked_add(right).unwrap()
    }

    /// Returns `left - right`.
    fn difference(left: usize, right: usize) -> usize {
        left.checked_sub(right).unwrap()
    }

    /// Writes the proof of `proved` with `symbol` to `outputs`.
    fn encode(
        opened: &Opened,
        proved: &Proved<'_>,
        symbol: &[u8],
        outputs: &ProofOutputs,
    ) -> Status {
        let &ProofOutputs { scratch, scratch_required, output, written, metadata_hash } = outputs;
        match *proved {
            Proved::Transaction { values: [call, extension, implicit] } => {
                let proof_input = MetadataProofInput {
                    call: tests::lent(call),
                    extension: tests::lent(extension),
                    implicit: tests::lent(implicit),
                    decimals: tests::DECIMALS,
                    token_symbol: tests::lent(symbol),
                };
                // SAFETY: the handle is one init wrote, the inputs outlive the call, and every
                // output is null or lies in memory the test owns.
                unsafe {
                    bittensor_metal_metadata_proof_encode(
                        opened.handle(),
                        Some(NonNull::from(&proof_input)),
                        scratch,
                        scratch_required,
                        output,
                        written,
                        metadata_hash,
                    )
                }
            }
            Proved::Value { root, encoded } => {
                let proof_input = MetadataProofTypeInput {
                    root_type_id: root,
                    encoded_value: tests::lent(encoded),
                    decimals: tests::DECIMALS,
                    token_symbol: tests::lent(symbol),
                };
                // SAFETY: as for a transaction.
                unsafe {
                    bittensor_metal_metadata_proof_value_encode(
                        opened.handle(),
                        Some(NonNull::from(&proof_input)),
                        scratch,
                        scratch_required,
                        output,
                        written,
                        metadata_hash,
                    )
                }
            }
        }
    }

    /// Writes the proof of `proved` to outputs at `places`, each filled with the marker.
    fn placed(opened: &Opened, proved: &Proved<'_>, places: &Places) -> Call {
        let mut memory = Carrier::filled(places.len(), tests::MARKER);
        let outputs = places.outputs(&mut memory);
        let status = encode(opened, proved, tests::TOKEN_SYMBOL, &outputs);
        Call { status, memory, places: *places }
    }

    /// The proof the core writes for `proved` over the pinned metadata, as the recorded vectors
    /// hold it.
    fn current_expected(proved: &Proved<'_>) -> Expected {
        let input = match *proved {
            Proved::Transaction { values: [call, extension, implicit] } => {
                tests::transaction_input(
                    subtensor_metadata::METADATA,
                    &[call, extension, implicit],
                    tests::TOKEN_SYMBOL,
                )
            }
            Proved::Value { root, encoded } => {
                tests::value_input(subtensor_metadata::METADATA, TypeId::new(root), encoded)
            }
        };
        let row = metadata_proof::recorded(&input).unwrap();
        let scratch = usize::try_from(row.get("scratch").unwrap().parse_unsigned().unwrap());
        Expected {
            proof: tests::field(&row, "proof"),
            digest: row.get("digest").unwrap().parse_bytes().unwrap(),
            scratch: scratch.unwrap(),
        }
    }

    /// The call, explicit and implicit extension values of the current proof vector.
    fn current() -> [Vec<u8>; 3] {
        let row = metadata_proof::CURRENT.rows().next().unwrap();
        [
            tests::field(&row, "call"),
            tests::field(&row, "extension"),
            tests::field(&row, "implicit"),
        ]
    }

    /// The parts of `values`, borrowed.
    fn parts_of(values: &[Vec<u8>; 3]) -> [&[u8]; 3] {
        let [call, extension, implicit] = values;
        [call, extension, implicit]
    }

    /// The scratch size the export reports for `opened`.
    fn scratch_size(opened: &Opened) -> (Status, usize) {
        let mut required = UNTOUCHED;
        // SAFETY: the handle is one init wrote, and the output is valid for a write.
        let status = unsafe {
            bittensor_metal_metadata_proof_encode_scratch_size(
                opened.handle(),
                Some(NonNull::from(&mut required)),
            )
        };
        (status, required)
    }

    /// The digest the hash export writes for `opened` with `symbol` and `scratch_len` scratch.
    fn hashed(
        opened: &Opened,
        symbol: &[u8],
        scratch_len: usize,
    ) -> (Status, [u8; open::DIGEST_BYTES]) {
        let mut scratch = alloc::vec![tests::MARKER; scratch_len];
        let mut digest = [tests::MARKER; open::DIGEST_BYTES];
        // SAFETY: the handle is one init wrote, the symbol outlives the call, and the outputs are
        // valid for writes.
        let status = unsafe {
            bittensor_metal_metadata_hash(
                opened.handle(),
                tests::DECIMALS,
                tests::lent(symbol),
                Scratch { ptr: scratch.as_mut_ptr(), len: scratch.len() },
                Some(NonNull::from(&mut digest)),
            )
        };
        (status, digest)
    }

    #[test]
    fn proof_encode_status_reports_exact_public_failure_boundaries() {
        for (failure, status) in [
            (GenerateError::OutputTooSmall, Status::OutputTooSmall),
            (GenerateError::InvalidCompactPrimitive, Status::MetadataMalformed),
            (GenerateError::InvalidPrimitive, Status::MetadataMalformed),
            (GenerateError::InvalidTokenSymbol, Status::InvalidArgument),
            (GenerateError::ScratchTooSmall, Status::InsufficientScratch),
            (GenerateError::UnknownType, Status::RuntimeUnknownType),
            (GenerateError::NestingTooDeep, Status::MetadataNestingTooDeep),
            (
                GenerateError::UnsupportedExtrinsicVersion,
                Status::RuntimeUnsupportedExtrinsicVersion,
            ),
            (GenerateError::InvalidField, Status::MetadataMalformed),
            (GenerateError::Overflow, Status::MetadataMalformed),
            (GenerateError::Malformed, Status::MetadataMalformed),
            (GenerateError::MissingLeaf, Status::MetadataMalformed),
            (GenerateError::ProofGeometryMismatch, Status::MetadataMalformed),
            (GenerateError::InvalidSpecName, Status::MetadataMalformed),
        ] {
            assert_eq!(proof_encode_status(failure), status, "{failure}");
        }
    }

    #[test]
    fn the_scratch_size_and_the_digest_are_the_core_measurement_and_digest() {
        let opened = Opened::pinned();
        let metadata = opened.metadata();
        let tree = merkle::measure_tree(&metadata).unwrap();
        assert_eq!(scratch_size(opened), (Status::Ok, tree.scratch));
        let mut scratch = alloc::vec![0_u8; tree.scratch];
        let digest =
            merkle::metadata_hash(&metadata, tests::DECIMALS, tests::TOKEN_SYMBOL, &mut scratch);
        assert_eq!(
            hashed(opened, tests::TOKEN_SYMBOL, tree.scratch),
            (Status::Ok, digest.unwrap())
        );
        let short = hashed(opened, tests::TOKEN_SYMBOL, difference(tree.scratch, 1));
        assert_eq!(short, (Status::InsufficientScratch, [tests::MARKER; open::DIGEST_BYTES]));
        let invalid = hashed(opened, INVALID_SYMBOL, tree.scratch);
        assert_eq!(invalid, (Status::InvalidArgument, [tests::MARKER; open::DIGEST_BYTES]));
        // SAFETY: the handle is one init wrote; a null output is refused before any write.
        let missing =
            unsafe { bittensor_metal_metadata_proof_encode_scratch_size(opened.handle(), None) };
        assert_eq!(missing, Status::InvalidArgument);
        // SAFETY: as above; an output inside the handle is refused before any write.
        let inside = unsafe {
            bittensor_metal_metadata_proof_encode_scratch_size(opened.handle(), opened.at(0))
        };
        assert_eq!(inside, Status::OverlappingRanges);
    }

    #[test]
    fn a_hash_output_inside_its_scratch_or_the_handle_is_refused_before_writes() {
        let opened = Opened::pinned();
        let (_, len) = scratch_size(opened);
        let mut memory = Carrier::filled(len, tests::MARKER);
        let before = Vec::from(opened.bytes());
        for digest in [memory.at(sum(len, 1).checked_div(2).unwrap()), opened.at(0)] {
            // SAFETY: the handle is one init wrote and the outputs lie in memory the test owns;
            // the overlap is refused before any write.
            let status = unsafe {
                bittensor_metal_metadata_hash(
                    opened.handle(),
                    tests::DECIMALS,
                    tests::lent(tests::TOKEN_SYMBOL),
                    Scratch { ptr: tests::raw(memory.at(0)), len },
                    digest,
                )
            };
            assert_eq!(status, Status::OverlappingRanges);
            assert!(memory.bytes().iter().all(|&byte| byte == tests::MARKER));
            assert_eq!(opened.bytes(), before.as_slice());
        }
    }

    #[test]
    fn rfc_0078_proof_value_envelopes_report_their_sizes() {
        let opened = Opened::pinned();
        let [call, _, _] = current();
        let root = opened.metadata().call_ty().get();
        let proved = Proved::Value { root, encoded: &call };
        let expected = current_expected(&proved);
        let len = expected.proof.len();
        let places = Places::apart(expected.scratch, len);
        let mut memory = Carrier::filled(places.len(), tests::MARKER);
        let mut outputs = places.outputs(&mut memory);
        outputs.output = MutSlice { ptr: ptr::null_mut(), len: 0 };
        let status = encode(opened, &proved, tests::TOKEN_SYMBOL, &outputs);
        let probe = Call { status, memory, places: places.with_out_len(0) };
        assert_eq!(
            (probe.status, probe.written(), probe.required()),
            (Status::OutputTooSmall, len, UNTOUCHED)
        );
        let short = placed(opened, &proved, &Places::apart(expected.scratch, difference(len, 1)));
        assert_eq!(
            (short.status, short.written(), short.required()),
            (Status::OutputTooSmall, len, UNTOUCHED)
        );
        assert!(short.output().iter().chain(short.digest()).all(|&byte| byte == tests::MARKER));
        let starved = placed(opened, &proved, &Places::apart(difference(expected.scratch, 1), len));
        let reported = (starved.status, starved.required(), starved.written());
        assert_eq!(reported, (Status::InsufficientScratch, expected.scratch, len));
        assert!(starved.output().iter().chain(starved.digest()).all(|&byte| byte == tests::MARKER));
        for aliased in [
            places.with(Output::Out, places.scratch),
            places.with(Output::Digest, places.scratch),
            places.with(Output::Digest, places.output),
        ] {
            let refused = placed(opened, &proved, &aliased);
            assert_eq!(refused.status, Status::OverlappingRanges);
            assert!(refused.untouched());
        }
    }

    #[test]
    fn rfc_0078_proof_value_envelopes_write_once() {
        let opened = Opened::pinned();
        let [call, _, _] = current();
        let root = opened.metadata().call_ty().get();
        let proved = Proved::Value { root, encoded: &call };
        let expected = current_expected(&proved);
        let len = expected.proof.len();
        let places = Places::apart(expected.scratch, len);
        let written = placed(opened, &proved, &places);
        assert_eq!(
            (written.status, written.written(), written.required()),
            (Status::Ok, len, expected.scratch)
        );
        assert_eq!(written.output(), expected.proof.as_slice());
        assert_eq!(written.digest(), expected.digest.as_slice());
        let (reopened, _, _) = Proven::open(Vec::from(written.output()), call.clone());
        assert_eq!(reopened, Status::Ok);
    }

    #[test]
    fn parity_transaction_proof_matches_identical_pinned_inputs() {
        let expectation = metadata_proof::EXPECTATION_EXTERNAL.rows().next().unwrap();
        let row = metadata_proof::EXTERNAL.rows().next().unwrap();
        let mut metadata_sha256 = [0_u8; open::DIGEST_BYTES];
        hash::sha2_256(vectors::metadata::SUBTENSOR_SPEC419_V15, &mut metadata_sha256);
        assert_eq!(Vec::from(metadata_sha256), tests::field(&expectation, "metadata_sha256"));
        let opened = Opened::of(vectors::metadata::SUBTENSOR_SPEC419_V15);
        let metadata = opened.metadata();
        assert_eq!(
            u128::from(metadata.spec_version()),
            expectation.get("spec_version").unwrap().parse_unsigned().unwrap()
        );
        assert_eq!(metadata.spec_name(), expectation.get("spec_name").unwrap().as_str().as_bytes());
        assert_eq!(
            usize::from(metadata.ss58_prefix()),
            tests::unsigned(&expectation, "base58_prefix")
        );
        assert_eq!(usize::from(tests::DECIMALS), tests::unsigned(&expectation, "decimals"));
        assert_eq!(
            tests::TOKEN_SYMBOL,
            expectation.get("token_symbol").unwrap().as_str().as_bytes()
        );
        let values = [
            tests::field(&row, "call"),
            tests::field(&expectation, "extension"),
            tests::field(&expectation, "implicit"),
        ];
        let proof = tests::field(&row, "proof");
        let digest = tests::field(&row, "digest");
        assert_eq!(digest, tests::field(&expectation, "digest"));
        let (status, scratch) = scratch_size(&opened);
        assert_eq!(status, Status::Ok);
        let call = placed(
            &opened,
            &Proved::Transaction { values: parts_of(&values) },
            &Places::apart(scratch, proof.len()),
        );
        assert_eq!((call.status, call.written()), (Status::Ok, proof.len()));
        assert_eq!(call.output(), proof.as_slice());
        assert_eq!(call.digest(), digest.as_slice());
    }

    #[test]
    fn proof_writes_reject_mutable_aliases_before_writes() {
        let opened = Opened::pinned();
        let values = current();
        let proved = Proved::Transaction { values: parts_of(&values) };
        let expected = current_expected(&proved);
        let places = Places::apart(expected.scratch, expected.proof.len());
        let aliased = placed(opened, &proved, &places.with(Output::Out, places.scratch));
        assert_eq!(aliased.status, Status::OverlappingRanges);
        assert!(aliased.untouched());
        let mut memory = Carrier::filled(places.len(), tests::MARKER);
        let outputs = places.outputs(&mut memory);
        assert_eq!(encode(opened, &proved, INVALID_SYMBOL, &outputs), Status::InvalidArgument);
        assert!(memory.bytes().iter().all(|&byte| byte == tests::MARKER));
        let mut padded = Vec::from(tests::TOKEN_SYMBOL);
        padded.resize(open::DIGEST_BYTES, tests::MARKER);
        let mut symbol = Carrier::copied(&padded);
        let symbol_before = symbol.clone();
        let mut lent_memory = Carrier::filled(places.len(), tests::MARKER);
        let mut lent_outputs = places.outputs(&mut lent_memory);
        lent_outputs.metadata_hash = symbol.at(0);
        let token = &symbol.bytes()[..tests::TOKEN_SYMBOL.len()];
        assert_eq!(encode(opened, &proved, token, &lent_outputs), Status::OverlappingRanges);
        assert!(lent_memory.bytes().iter().all(|&byte| byte == tests::MARKER));
        assert_eq!(symbol, symbol_before);
    }

    /// Checks that each of `refusals` is refused with its status, that an aliased output, a
    /// short scratch and a short output are refused, and that none of them writes, before
    /// `well_formed` writes its proof.
    fn assert_publication_preserved(well_formed: &Proved<'_>, refusals: &[(Proved<'_>, Status)]) {
        let opened = Opened::pinned();
        let expected = current_expected(well_formed);
        let places = Places::apart(expected.scratch, expected.proof.len());
        for (proved, status) in refusals {
            let refused = placed(opened, proved, &places);
            assert_eq!(refused.status, *status);
            assert!(refused.untouched());
        }
        for aliased in [
            places.with(Output::Required, places.scratch),
            places.with(Output::Written, places.output),
            places.with(Output::Written, places.required),
        ] {
            let refused = placed(opened, well_formed, &aliased);
            assert_eq!(refused.status, Status::OverlappingRanges);
            assert!(refused.untouched());
        }
        let short = places.with_scratch_len(difference(places.scratch_len, 1));
        let refused = placed(opened, well_formed, &short);
        let reported = (refused.status, refused.required(), refused.written());
        assert_eq!(reported, (Status::InsufficientScratch, expected.scratch, expected.proof.len()));
        assert!(refused.unwritten().all(|&byte| byte == tests::MARKER));
        let cramped = places.with_out_len(difference(places.out_len, 1));
        let overflowed = placed(opened, well_formed, &cramped);
        let sizes = (overflowed.status, overflowed.required(), overflowed.written());
        assert_eq!(sizes, (Status::OutputTooSmall, UNTOUCHED, expected.proof.len()));
        assert!(overflowed.unwritten().all(|&byte| byte == tests::MARKER));
        let written = placed(opened, well_formed, &places);
        assert_eq!(written.status, Status::Ok);
        assert_eq!(written.output(), expected.proof.as_slice());
    }

    #[test]
    fn transaction_proof_writes_preserve_publication_across_malformed_inputs_aliases_and_capacities()
     {
        let [call, extension, implicit] = current();
        let trailing_call = [call.as_slice(), &[0]].concat();
        let trailing_implicit = [implicit.as_slice(), &[0]].concat();
        let refusals = [
            (
                Proved::Transaction { values: [&trailing_call, &extension, &implicit] },
                Status::MetadataMalformed,
            ),
            (
                Proved::Transaction { values: [&call, &extension, &trailing_implicit] },
                Status::MetadataMalformed,
            ),
        ];
        let well_formed = Proved::Transaction { values: [&call, &extension, &implicit] };
        assert_publication_preserved(&well_formed, &refusals);
    }

    #[test]
    fn value_proof_writes_preserve_publication_across_malformed_inputs_aliases_and_capacities() {
        let [call, _, _] = current();
        let trailing_call = [call.as_slice(), &[0]].concat();
        let root = Opened::pinned().metadata().call_ty().get();
        let refusals = [
            (Proved::Value { root, encoded: &trailing_call }, Status::MetadataMalformed),
            (Proved::Value { root: u32::MAX, encoded: &call }, Status::RuntimeUnknownType),
        ];
        assert_publication_preserved(&Proved::Value { root, encoded: &call }, &refusals);
    }

    /// The first, quarter, middle, three-quarter and last bytes of the `len` bytes at `start`.
    fn samples(start: *mut u8, len: usize) -> [*mut u8; 5] {
        let quarter = len.checked_div(4).unwrap();
        let last = difference(len, 1);
        [0, quarter, sum(quarter, quarter), difference(last, quarter), last]
            .map(|offset| start.wrapping_add(offset))
    }

    #[test]
    fn proof_outputs_inside_what_a_handle_retains_are_refused_before_writes() {
        let opened = Opened::pinned();
        let [call, _, _] = current();
        let proved = Proved::Value { root: opened.metadata().call_ty().get(), encoded: &call };
        let expected = current_expected(&proved);
        let places = Places::apart(expected.scratch, expected.proof.len());
        let before = Vec::from(opened.bytes());
        let handle = tests::raw(opened.at(0));
        let tables = tests::raw(opened.at(handle::METADATA_HANDLE_BYTES));
        let retained = [
            samples(handle, handle::METADATA_HANDLE_BYTES),
            samples(opened.source().as_ptr().cast_mut(), opened.source().len()),
            samples(tables, opened.table_bytes()),
        ];
        for at in retained.into_iter().flatten() {
            for output in Output::ALL {
                let mut memory = Carrier::filled(places.len(), tests::MARKER);
                let outputs = output.moved(&places.outputs(&mut memory), at);
                let status = encode(opened, &proved, tests::TOKEN_SYMBOL, &outputs);
                assert_eq!(status, Status::OverlappingRanges, "{output:?}");
                assert!(memory.bytes().iter().all(|&byte| byte == tests::MARKER));
                assert_eq!(opened.bytes(), before.as_slice());
            }
        }
        let written = placed(opened, &proved, &places);
        assert_eq!((written.status, written.output()), (Status::Ok, expected.proof.as_slice()));
    }

    /// The bit-sequence set `v16-u16-msb0`, shared by the tests that only read it.
    fn u16_msb0() -> &'static BitSet {
        U16_MSB0.get_or_init(|| bit_set("v16-u16-msb0"))
    }

    /// The bit-sequence set whose identifier is `id`.
    fn bit_set(id: &str) -> BitSet {
        let index =
            bit_sequence::METADATA.rows().position(|row| row.get("id").unwrap().as_str() == id);
        let (row, source) = tests::bit_metadata(
            bit_sequence::METADATA,
            bit_sequence::METADATA_PATCHES,
            index.unwrap(),
        );
        let type_id = u32::try_from(tests::unsigned(&row, "type_id")).unwrap();
        let prefix = tests::field(&row, "call_prefix");
        BitSet { opened: Opened::owning(source), row, type_id, prefix }
    }

    /// The vectors of the store and order of `set`.
    fn bit_vectors(set: &BitSet) -> Vec<BitVector> {
        let store = tests::unsigned(&set.row, "store");
        let order = tests::unsigned(&set.row, "order");
        bit_sequence::VECTORS
            .rows()
            .filter(|row| {
                tests::unsigned(row, "store") == store && tests::unsigned(row, "order") == order
            })
            .map(|row| BitVector {
                bit_len: u32::try_from(tests::unsigned(&row, "bit_len")).unwrap(),
                bits: row.get("bits").unwrap().as_str(),
                encoded: tests::field(&row, "encoded"),
                storage: tests::field(&row, "storage"),
            })
            .collect()
    }

    /// The digest the bit-sequence expectations record for `set`.
    fn bit_digest(set: &BitSet) -> Vec<u8> {
        let id = set.row.get("id").unwrap().as_str();
        let row = metadata_proof::EXPECTATION_METADATA
            .rows()
            .find(|row| row.get("id").unwrap().as_str() == id);
        tests::field(&row.unwrap(), "digest")
    }

    /// The bytes `lent` lends.
    fn bytes_of(lent: Slice) -> &'static [u8] {
        if lent.len == 0 {
            return &[];
        }
        // SAFETY: every slice a node lends points into bytes the test keeps for its whole run.
        unsafe { slice::from_raw_parts(lent.ptr, lent.len) }
    }

    /// Reads the next node of `cursor` into a node and a flag that start as the marker.
    fn next_node(cursor: &mut Carrier) -> (Status, Carrier, u8) {
        let mut node = Carrier::of::<CursorNode>(tests::MARKER);
        let mut present = tests::MARKER;
        // SAFETY: the cursor is one an init export wrote over bytes the test keeps, and the
        // outputs are valid for writes.
        let status = unsafe {
            value::bittensor_metal_metadata_value_cursor_next(
                cursor.as_ptr(),
                node.as_ptr(),
                Some(NonNull::from(&mut present)),
            )
        };
        (status, node, present)
    }

    /// Checks that `node` is the bit sequence of `vector`, encoded as `encoded`, with its bits
    /// borrowed from the end of `encoded`.
    fn check_bit_node(node: &CursorNode, set: &BitSet, vector: &BitVector, encoded: &[u8]) {
        assert_eq!((node.value.kind, node.value.child_count), (node::KIND_BIT_SEQUENCE, 0));
        // SAFETY: a bit-sequence node's detail is its format.
        let format = unsafe { node.value.detail.bit_sequence_format };
        let store = usize::from(format.store);
        assert_eq!(store, tests::unsigned(&set.row, "store"));
        assert_eq!(usize::from(format.order), tests::unsigned(&set.row, "order"));
        let bits = bit_sequence_of(node);
        assert_eq!(bits.bit_len, vector.bit_len);
        let borrowed = bytes_of(bits.bytes);
        assert_eq!(borrowed, vector.storage.as_slice());
        assert_eq!(bytes_of(node.encoded), encoded);
        if !borrowed.is_empty() {
            let end = encoded.as_ptr().wrapping_add(difference(encoded.len(), borrowed.len()));
            assert_eq!(borrowed.as_ptr(), end);
        }
        assert_eq!(usize::try_from(vector.bit_len).unwrap(), vector.bits.len());
        let store_bytes = store.checked_div(8).unwrap();
        for (index, expected) in vector.bits.bytes().enumerate() {
            let position = index.checked_rem(store).unwrap();
            let numeric =
                if format.order == 0 { position } else { difference(store, sum(position, 1)) };
            let at = sum(
                index.checked_div(store).unwrap().checked_mul(store_bytes).unwrap(),
                numeric.checked_div(8).unwrap(),
            );
            let shift = u32::try_from(numeric.checked_rem(8).unwrap()).unwrap();
            let bit = borrowed[at].checked_shr(shift).unwrap() & 1;
            assert_eq!(expected, b'0'.checked_add(bit).unwrap());
        }
    }

    /// The bits a bit-sequence node carries.
    fn bit_sequence_of(node: &CursorNode) -> BitSequence {
        // SAFETY: a bit-sequence node's payload is a primitive value.
        let primitive = unsafe { node.value.payload.primitive_value };
        // SAFETY: a bit-sequence node's primitive value is its bits.
        unsafe { primitive.bit_sequence }
    }

    /// The node a carrier holds.
    fn node_in(node: &mut Carrier) -> CursorNode {
        // SAFETY: the carrier holds a node a cursor wrote, and every bit pattern of its fields is
        // valid.
        unsafe { node.as_ptr::<CursorNode>().unwrap().read() }
    }

    /// Walks `cursor` with both reads and checks that its one bit sequence is `vector`.
    fn check_cursor(cursor: &mut Carrier, set: &BitSet, vector: &BitVector, encoded: &[u8]) {
        let mut copied = cursor.clone();
        let mut found = 0_usize;
        loop {
            let (status, mut node, present) = next_node(cursor);
            assert_eq!(status, Status::Ok);
            if present == 0 {
                break;
            }
            let node = node_in(&mut node);
            if node.value.kind == node::KIND_BIT_SEQUENCE {
                check_bit_node(&node, set, vector, encoded);
                found = sum(found, 1);
            }
        }
        assert_eq!(found, 1);
        let mut batch =
            Carrier::filled(BATCH.checked_mul(size_of::<CursorNode>()).unwrap(), tests::MARKER);
        let nodes =
            CursorNodeMutSlice { ptr: tests::raw(batch.as_ptr::<CursorNode>()), len: BATCH };
        loop {
            let (mut written, mut done) = (UNTOUCHED, tests::MARKER);
            // SAFETY: the cursor is one an init export wrote over bytes the test keeps, and the
            // outputs are valid for writes.
            let status = unsafe {
                value::bittensor_metal_metadata_value_cursor_next_many(
                    copied.as_ptr(),
                    nodes,
                    Some(NonNull::from(&mut written)),
                    Some(NonNull::from(&mut done)),
                )
            };
            assert_eq!(status, Status::Ok);
            for index in 0..written {
                let at = index.checked_mul(size_of::<CursorNode>()).unwrap();
                // SAFETY: the batch holds `written` nodes the cursor wrote, each aligned.
                let node = unsafe { batch.at::<CursorNode>(at).unwrap().read() };
                if node.value.kind == node::KIND_BIT_SEQUENCE {
                    check_bit_node(&node, set, vector, encoded);
                    found = sum(found, 1);
                }
            }
            if done != 0 {
                break;
            }
        }
        assert_eq!(found, 2);
    }

    /// Starts a value cursor on `encoded` as a value of `type_id`.
    fn type_cursor(opened: &Opened, type_id: u32, encoded: &[u8]) -> Carrier {
        let mut cursor = Carrier::of::<ValueCursor>(0);
        // SAFETY: the handle is one init wrote, the value outlives the cursor's use, and the
        // output is valid for a write.
        let status = unsafe {
            value::bittensor_metal_metadata_value_cursor_type_init(
                opened.handle(),
                type_id,
                tests::lent(encoded),
                cursor.as_ptr(),
            )
        };
        assert_eq!(status, Status::Ok);
        cursor
    }

    /// Checks that both reads of a value cursor on `encoded` fail with `MetadataMalformed` and
    /// leave the cursor and every output.
    fn expect_malformed(opened: &Opened, type_id: u32, encoded: &[u8]) {
        let mut cursor = type_cursor(opened, type_id, encoded);
        let before = cursor.clone();
        let (status, node, present) = next_node(&mut cursor);
        assert_eq!((status, present), (Status::MetadataMalformed, tests::MARKER));
        assert_eq!((&cursor, node), (&before, Carrier::of::<CursorNode>(tests::MARKER)));
        let mut batch = Carrier::of::<CursorNode>(tests::MARKER);
        let (mut written, mut done) = (UNTOUCHED, tests::MARKER);
        let nodes = CursorNodeMutSlice { ptr: tests::raw(batch.as_ptr::<CursorNode>()), len: 1 };
        // SAFETY: as for one node.
        let stepped = unsafe {
            value::bittensor_metal_metadata_value_cursor_next_many(
                cursor.as_ptr(),
                nodes,
                Some(NonNull::from(&mut written)),
                Some(NonNull::from(&mut done)),
            )
        };
        assert_eq!((stepped, written, done), (Status::MetadataMalformed, UNTOUCHED, tests::MARKER));
        assert_eq!((&cursor, batch), (&before, Carrier::of::<CursorNode>(tests::MARKER)));
    }

    /// Starts an encoder on one value of `type_id` written to `out`.
    fn encoder(opened: &Opened, type_id: u32, output: &mut Carrier) -> Carrier {
        let mut cursor = Carrier::of::<ValueEncoderCursor>(0);
        let room = MutSlice { ptr: tests::raw(output.at(0)), len: output.bytes().len() };
        // SAFETY: the handle is one init wrote, the output stays lent to the encoder, and the
        // cursor is valid for a write.
        let status = unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_type_init(
                opened.handle(),
                type_id,
                room,
                cursor.as_ptr(),
            )
        };
        assert_eq!(status, Status::Ok);
        cursor
    }

    /// Pushes `input` to `cursor` and returns the status and the reported size.
    fn push_bits(cursor: &mut Carrier, input: &BitSequenceInput) -> (Status, usize) {
        let mut written = UNTOUCHED;
        // SAFETY: the cursor is one an init export wrote, its output is still lent, the input
        // outlives the call, and the size output is valid for a write.
        let status = unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push(
                cursor.as_ptr(),
                Some(NonNull::from(input)),
                Some(NonNull::from(&mut written)),
            )
        };
        (status, written)
    }

    /// Encodes `vector` through the encoder exports and checks the bytes and the refusals of a
    /// cursor of the wrong kind and of a finished one.
    fn check_bit_encoder(set: &BitSet, vector: &BitVector, store_type: u32) {
        let mut output = Carrier::filled(open::DIGEST_BYTES, tests::MARKER);
        let mut cursor = encoder(&set.opened, set.type_id, &mut output);
        let input =
            BitSequenceInput { bit_len: vector.bit_len, bytes: tests::lent(&vector.storage) };
        assert_eq!(push_bits(&mut cursor, &input).0, Status::Ok);
        let (mut written, mut error_field) = (UNTOUCHED, u32::MAX);
        // SAFETY: as for the push; the outputs are valid for writes.
        let status = unsafe {
            encoder::bittensor_metal_metadata_value_encode(
                cursor.as_ptr(),
                Some(NonNull::from(&mut written)),
                Some(NonNull::from(&mut error_field)),
            )
        };
        assert_eq!(status, Status::Ok);
        assert_eq!(&output.bytes()[..written], vector.encoded.as_slice());
        let mut other = Carrier::filled(open::DIGEST_BYTES, tests::MARKER);
        let wrong_kind = encoder(&set.opened, store_type, &mut other);
        for mut refused in [wrong_kind.clone(), cursor] {
            let before = (refused.clone(), output.clone(), other.clone());
            let reported = push_bits(&mut refused, &input);
            assert_eq!(reported, (Status::RuntimeEncodeMismatch, UNTOUCHED));
            assert_eq!((refused, output.clone(), other.clone()), before);
        }
        let mut refused = wrong_kind;
        let before = (refused.clone(), other.clone());
        let aliased = BitSequenceInput { bit_len: 8, bytes: tests::lent(&other.bytes()[..1]) };
        let (pushed, reported) = push_bits(&mut refused, &aliased);
        assert!(matches!(pushed, Status::RuntimeEncodeMismatch | Status::OverlappingRanges));
        assert_eq!((reported, refused, other), (UNTOUCHED, before.0, before.1));
    }

    /// Checks that a node output one byte past an aligned start is refused before any write.
    fn check_misaligned_node(cursor: &mut Carrier) {
        let before = cursor.clone();
        let mut unaligned =
            Carrier::filled(sum(size_of::<CursorNode>(), align_of::<CursorNode>()), tests::MARKER);
        let mut present = tests::MARKER;
        // SAFETY: the cursor is one init wrote; the node output, one byte past an aligned start,
        // is refused before any write.
        let status = unsafe {
            value::bittensor_metal_metadata_value_cursor_next(
                cursor.as_ptr(),
                unaligned.at(1),
                Some(NonNull::from(&mut present)),
            )
        };
        assert_eq!((status, present), (Status::MisalignedBuffer, tests::MARKER));
        assert!(unaligned.bytes().iter().all(|&byte| byte == tests::MARKER));
        assert_eq!(*cursor, before);
    }

    /// Checks the proof value of `vector`, behind the prefix of `set`, against `envelope` and its
    /// `digest`.
    fn check_proven_vector(set: &BitSet, vector: &BitVector, envelope: &[u8], digest: &[u8]) {
        let call = [set.prefix.as_slice(), &vector.encoded].concat();
        let (opened, _, value) = Proven::open(Vec::from(envelope), call);
        assert_eq!(opened, Status::Ok);
        let mut returned = [tests::MARKER; open::DIGEST_BYTES];
        // SAFETY: the handle is one init wrote; the output is valid for a write.
        let digested = unsafe {
            open::bittensor_metal_metadata_proof_value_digest(
                value.handle(),
                Some(NonNull::from(&mut returned)),
            )
        };
        assert_eq!((digested, returned.as_slice()), (Status::Ok, digest));
        let mut proven = Carrier::of::<ValueCursor>(0);
        // SAFETY: as above.
        let started = unsafe {
            proof_value::bittensor_metal_metadata_proof_value_cursor_init(
                value.handle(),
                proven.as_ptr(),
            )
        };
        assert_eq!(started, Status::Ok);
        check_cursor(&mut proven, set, vector, &value.encoded()[set.prefix.len()..]);
    }

    /// Sets a padding bit of `vector` and checks the cursor refuses it, when its last store has
    /// padding.
    fn check_padding(set: &BitSet, vector: &BitVector) -> bool {
        let store = u32::try_from(tests::unsigned(&set.row, "store")).unwrap();
        let used = vector.bit_len.checked_rem(store).unwrap();
        if used == 0 {
            return false;
        }
        let mut invalid = vector.encoded.clone();
        let store_bytes = usize::try_from(store.checked_div(8).unwrap()).unwrap();
        let first_final = difference(invalid.len(), store_bytes);
        let numeric = if tests::unsigned(&set.row, "order") == 0 { used } else { 0 };
        let at = sum(first_final, usize::try_from(numeric.checked_div(8).unwrap()).unwrap());
        invalid[at] |= 1_u8.checked_shl(numeric.checked_rem(8).unwrap()).unwrap();
        expect_malformed(&set.opened, set.type_id, &invalid);
        true
    }

    #[test]
    fn shared_upstream_bit_vectors_agree_through_the_c_exports() {
        let set = u16_msb0();
        let (measured, scratch) = scratch_size(&set.opened);
        assert_eq!(measured, Status::Ok);
        let digest = bit_digest(set);
        let (hashed_status, hash) = hashed(&set.opened, tests::TOKEN_SYMBOL, scratch);
        assert_eq!((hashed_status, Vec::from(hash)), (Status::Ok, digest.clone()));
        let empty_call = [set.prefix.as_slice(), &[0]].concat();
        let root = u32::try_from(tests::unsigned(&set.row, "call_type_id")).unwrap();
        let proved = Proved::Value { root, encoded: &empty_call };
        let probe = placed(&set.opened, &proved, &Places::apart(scratch, 0));
        assert_eq!(probe.status, Status::OutputTooSmall);
        let envelope = placed(&set.opened, &proved, &Places::apart(scratch, probe.written()));
        assert_eq!((envelope.status, envelope.digest()), (Status::Ok, digest.as_slice()));
        let envelope = Vec::from(envelope.output());
        let (opened_empty, _, _) = Proven::open_in(envelope.clone(), empty_call, 0);
        assert_eq!(opened_empty, Status::InsufficientWorkspace);
        let (mut truncations, mut padding_failures) = (0_usize, 0_usize);
        let vectors = bit_vectors(set);
        assert_eq!(vectors.len(), 18);
        for vector in &vectors {
            let mut cursor = type_cursor(&set.opened, set.type_id, &vector.encoded);
            check_misaligned_node(&mut cursor);
            let (first, mut node, _) = next_node(&mut cursor.clone());
            assert_eq!(first, Status::Ok);
            let bits = bit_sequence_of(&node_in(&mut node));
            check_cursor(&mut cursor, set, vector, &vector.encoded);
            check_bit_encoder(set, vector, bits.bit_store_type);
            check_proven_vector(set, vector, &envelope, &digest);
            truncations = sum(truncations, vector.encoded.len());
            for len in 0..vector.encoded.len() {
                expect_malformed(&set.opened, set.type_id, &vector.encoded[..len]);
            }
            if check_padding(set, vector) {
                padding_failures = sum(padding_failures, 1);
            }
        }
        for invalid in [
            &[1_u8, 0][..],
            &[2, 0, 0, 0],
            &[3, 0, 0, 0, 0],
            &[2, 0, 0, 0x80],
            &[3, 0xFF, 0xFF, 0xFF, 0xFF],
        ] {
            expect_malformed(&set.opened, set.type_id, invalid);
        }
        assert!(truncations > 0 && padding_failures > 0);
    }

    #[test]
    fn selected_transaction_proofs_include_an_empty_bit_sequence_through_the_c_exports() {
        assert_selected_bit_sequence(0);
    }

    #[test]
    fn selected_transaction_proofs_include_a_nine_bit_sequence_through_the_c_exports() {
        assert_selected_bit_sequence(9);
    }

    /// Checks that the C exports prove a transaction whose call and extension values hold the
    /// `u16` MSB-first bit sequence of `bit_len` bits, and walk it back.
    fn assert_selected_bit_sequence(bit_len: u32) {
        let set = u16_msb0();
        let (_, scratch) = scratch_size(&set.opened);
        let digest = bit_digest(set);
        let [_, base_extension, mut base_implicit] = current();
        let meta = set.opened.metadata();
        *base_implicit.first_chunk_mut::<4>().unwrap() = meta.spec_version().to_le_bytes();
        *base_implicit[4..].first_chunk_mut::<4>().unwrap() =
            meta.transaction_version().to_le_bytes();
        let index = tests::unsigned(&set.row, "extension_index");
        let mut cases = 0_usize;
        for vector in bit_vectors(set).iter().filter(|vector| vector.bit_len == bit_len) {
            let call = [set.prefix.as_slice(), &vector.encoded].concat();
            let extension = [base_extension.as_slice(), &vector.encoded].concat();
            let digest_at = difference(base_implicit.len(), open::DIGEST_BYTES);
            let implicit = [&base_implicit[..digest_at], &digest, &vector.encoded].concat();
            let proved = Proved::Transaction { values: [&call, &extension, &implicit] };
            let probe = placed(&set.opened, &proved, &Places::apart(scratch, 0));
            assert_eq!(probe.status, Status::OutputTooSmall);
            let proof = placed(&set.opened, &proved, &Places::apart(scratch, probe.written()));
            assert_eq!((proof.status, proof.digest()), (Status::Ok, digest.as_slice()));
            let mut workspace = opened_transaction(&[proof.output(), &call, &extension, &implicit]);
            let handle = NonNull::new(workspace.as_mut_ptr().cast::<ProofTransaction>());
            let mut cursor = Carrier::of::<ValueCursor>(0);
            // SAFETY: the handle is one init wrote; the cursor is valid for a write.
            let status = unsafe {
                proof_transaction::bittensor_metal_metadata_proof_transaction_value_cursor_call_init(
                    handle,
                    cursor.as_ptr(),
                )
            };
            assert_eq!(status, Status::Ok);
            check_cursor(&mut cursor, set, vector, &call[set.prefix.len()..]);
            let starts: [(ExtensionStart, &[u8]); 2] = [
                (
                    proof_transaction::bittensor_metal_metadata_proof_transaction_value_cursor_extension_init,
                    &extension[base_extension.len()..],
                ),
                (
                    proof_transaction::bittensor_metal_metadata_proof_transaction_value_cursor_implicit_init,
                    &implicit[base_implicit.len()..],
                ),
            ];
            for (start, values) in starts {
                let mut extension_cursor = Carrier::of::<ValueCursor>(0);
                // SAFETY: as above.
                let started = unsafe { start(handle, index, extension_cursor.as_ptr()) };
                assert_eq!(started, Status::Ok);
                check_cursor(&mut extension_cursor, set, vector, values);
            }
            cases = sum(cases, 1);
        }
        assert_eq!(cases, 1);
    }

    /// The workspace of the proof transaction `values` (proof, call, explicit and implicit
    /// extension values) open, its handle first; the values outlive the handle's use.
    fn opened_transaction(values: &[&[u8]; 4]) -> Vec<u64> {
        let &[proof, call, extension, implicit] = values;
        let parts = Parts::workspace_len(proof).unwrap();
        let len = sum(sum(handle::PROOF_TRANSACTION_HANDLE_BYTES, 1), parts);
        let mut workspace = alloc::vec![0_u64; len.div_ceil(size_of::<u64>())];
        let (mut required, mut handle) = (0_usize, None);
        // SAFETY: every buffer outlives the call.
        let status = unsafe {
            open::bittensor_metal_metadata_proof_transaction_init(
                tests::lent(proof),
                tests::lent(call),
                tests::lent(extension),
                tests::lent(implicit),
                MutSlice { ptr: workspace.as_mut_ptr().cast(), len },
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!(status, Status::Ok);
        workspace
    }
}
