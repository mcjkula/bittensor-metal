//! The exports that move a Shield transaction on.
//!
//! They write its proof, seal its signed inner extrinsic into the outer call, write the outer
//! signing message, and write the outer extrinsic in place once its signature verifies.

use core::ptr::{self, NonNull};

use crypto::{hash, ss58, wipe};
use metadata::decode::QueryError;
use metadata::proof::generate::{Generator, TransactionParts};
use metadata::proof::merkle;
use metadata::registry::wire::ViewError;
use metadata::schema::SchemaError;
use runtime::extrinsic::encoding::{EncodingError, VariantError};
use runtime::extrinsic::message::{self, Payload, TransactionMessageError};
use runtime::extrinsic::sign::VerifyError;
use runtime::extrinsic::signed::{self, MultiSignature, Signer, in_place};
use shield::ciphertext;
use shield::proof::{self, CallInputError};
use shield::transaction::{self, SealError};

use crate::admission;
use crate::crypto::ecdsa::EcdsaSignature;
use crate::crypto::ed25519::Ed25519Signature;
use crate::crypto::sr25519::Sr25519Signature;
use crate::metadata::generate::{self, AdmittedOutputs, ProofOutputs};
use crate::metadata::handle::{AdmittedMetadata, Metadata};
use crate::metadata::query;
use crate::range::{Extent, Range, Separated, SingleCheck};
use crate::runtime::SchemeSignature;
use crate::shield::handle::{self, AdmittedShield};
use crate::shield::{ShieldEncryptSeed, ShieldEncryptedTransaction, ShieldTransaction};
use crate::slice::{self, MutSlice, Scratch, Slice};
use crate::status::Status;
use crate::subtensor::signing_transaction::{self, encode};

/// The header's `BittensorMetalShieldProofInput`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ShieldProofInput {
    /// The encoded inner call.
    pub call: Slice,
    /// The encoded inner explicit extension values.
    pub extension: Slice,
    /// The encoded inner implicit extension values.
    pub implicit: Slice,
    /// The encoded outer explicit extension values.
    pub outer_extension: Slice,
    /// The encoded outer implicit extension values.
    pub outer_implicit: Slice,
    /// The chain's token decimals.
    pub decimals: u8,
    /// The chain's token symbol.
    pub token_symbol: Slice,
}

const _: () = assert!(
    size_of::<ShieldProofInput>() == 6 * size_of::<Slice>() + size_of::<usize>()
        && align_of::<ShieldProofInput>() == align_of::<usize>(),
    "BittensorMetalShieldProofInput layout",
);

/// The call, extension, implicit, outer extension, outer implicit and token symbol slices.
const PROOF_VALUES: usize = 6;

/// Words of stack below the encrypt exports' frames that [`encrypt_signed`] reaches on the
/// Cortex-M33, which [`timing::wipe_stack`] clears once the inner extrinsic is sealed or refused.
const ENCRYPT_STACK_WORDS: usize = 1838;

/// Writes the RFC-0078 proof of a transaction whose call is then sealed into
/// `MevShield::submit_encrypted` with the outer extension and implicit values: the proof also
/// covers the outer call.
///
/// # Safety
///
/// `metadata`, when not null and aligned, is a handle `bittensor_metal_metadata_init` wrote,
/// whose buffers are unchanged; `input`, when not null and aligned, is readable along with its
/// slices, `out` and the scratch lend bytes for writing, and the out-parameters, when not null,
/// are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_proof_encode(
    metadata: Option<NonNull<Metadata>>,
    input: Option<NonNull<ShieldProofInput>>,
    scratch: Scratch,
    output_scratch_required: Option<NonNull<usize>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
    output_metadata_hash: Option<NonNull<[u8; hash::BLAKE2_256_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        proof_encode(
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

/// [`bittensor_metal_shield_proof_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_proof_encode`].
unsafe fn proof_encode(
    carrier: Option<NonNull<Metadata>>,
    input_ptr: Option<NonNull<ShieldProofInput>>,
    outputs: &ProofOutputs,
) -> Result<(), Status> {
    let input_ptr = slice::aligned(input_ptr).map_err(Status::pointer)?;
    let writable = outputs.writable();
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, separated) =
        unsafe { query::admitted_metadata(carrier, writable, [Extent::pointee(Some(input_ptr))]) }?;
    // SAFETY: `input_ptr` is admitted aligned, separated from writable buffers, and readable.
    let proof_input = unsafe { input_ptr.read() };
    let values = [
        proof_input.call,
        proof_input.extension,
        proof_input.implicit,
        proof_input.outer_extension,
        proof_input.outer_implicit,
        proof_input.token_symbol,
    ];
    let lent = values.map(Slice::extent);
    let separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
    let mut read = [&[][..]; PROOF_VALUES];
    // reason: both arrays hold the proof values.
    for (slot, value) in read.iter_mut().zip(&values) {
        // SAFETY: the caller guarantees the values are readable.
        *slot = unsafe { admission::input(*value) }?;
    }
    let mut admitted_outputs = generate::admit_outputs(outputs, separated)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    unsafe {
        generate_and_write_shield_proof(
            &bound,
            &read,
            proof_input.decimals,
            outputs,
            &mut admitted_outputs,
        )
    }
}

/// Builds the Shield proof generator and writes the proof out of line.
///
/// # Safety
///
/// The metadata handle's buffers stay readable and `admitted_outputs` are separated and writable.
// reason: stack-frame barrier keeping the 350-byte Generator frame out of early-rejection calls
// of bittensor_metal_shield_proof_encode on Cortex-M33.
#[inline(never)]
unsafe fn generate_and_write_shield_proof(
    bound: &AdmittedMetadata,
    read: &[&[u8]; PROOF_VALUES],
    decimals: u8,
    outputs: &ProofOutputs,
    admitted_outputs: &mut AdmittedOutputs,
) -> Result<(), Status> {
    let &[call, extension, implicit, outer_extension, outer_implicit, symbol] = read;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let metadata = unsafe { bound.metadata() }?;
    let outer =
        proof::call_input(&metadata, outer_extension, outer_implicit).map_err(call_input_status)?;
    let info = merkle::digest_info(&metadata, decimals, symbol);
    let parts = TransactionParts { call, extension, implicit };
    let generator = Generator::transaction(&metadata, &parts, Some(&outer), &info)
        .map_err(generate::proof_encode_status)?;
    let scratch_needed = generator.scratch_len();
    let output_needed = generator.output_len().map_err(generate::proof_encode_status)?;
    if outputs.scratch.len >= scratch_needed && outputs.output.len < output_needed {
        let scratch_required = admission::admitted(outputs.scratch_required)?;
        let written_out = admission::admitted(outputs.written)?;
        // SAFETY: the out-parameters are admitted and separated from every buffer.
        unsafe { admission::put(scratch_required, scratch_needed) };
        // SAFETY: as above.
        unsafe { admission::put(written_out, output_needed) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: as above.
    unsafe { generate::written(&generator, admitted_outputs) }
}

/// Seals the inner extrinsic signed by `*signature` into the outer call, and writes the
/// encrypted transaction's address to `out_encrypted`.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a Shield transaction the init export wrote,
/// whose buffers stay; `signature` and `seed`, when not null, are valid for reads; the scratch,
/// when its pointer is not null, for writes of its length; `out_encrypted`, when not null, for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_ed25519_encrypt(
    carrier: Option<NonNull<ShieldTransaction>>,
    signature: Option<NonNull<Ed25519Signature>>,
    seed: Option<NonNull<ShieldEncryptSeed>>,
    scratch: Scratch,
    out_encrypted: Option<NonNull<Option<NonNull<ShieldEncryptedTransaction>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encrypt(carrier, signature, seed, scratch, out_encrypted) })
}

/// As [`bittensor_metal_shield_transaction_ed25519_encrypt`], for an sr25519 signature.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_ed25519_encrypt`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_sr25519_encrypt(
    carrier: Option<NonNull<ShieldTransaction>>,
    signature: Option<NonNull<Sr25519Signature>>,
    seed: Option<NonNull<ShieldEncryptSeed>>,
    scratch: Scratch,
    out_encrypted: Option<NonNull<Option<NonNull<ShieldEncryptedTransaction>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encrypt(carrier, signature, seed, scratch, out_encrypted) })
}

/// As [`bittensor_metal_shield_transaction_ed25519_encrypt`], for an ECDSA signature.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_ed25519_encrypt`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_ecdsa_encrypt(
    carrier: Option<NonNull<ShieldTransaction>>,
    signature: Option<NonNull<EcdsaSignature>>,
    seed: Option<NonNull<ShieldEncryptSeed>>,
    scratch: Scratch,
    out_encrypted: Option<NonNull<Option<NonNull<ShieldEncryptedTransaction>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encrypt(carrier, signature, seed, scratch, out_encrypted) })
}

/// Writes the outer transaction's signing message to `out`, and its length to `out_written`, or
/// the length it needs when `out` is too short.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses an encrypted Shield transaction, whose buffers
/// stay; `out`, when its pointer is not null, is writable for its length, and `out_written`,
/// when not null, valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { outer_signing_message(carrier, output, out_written) })
}

/// Verifies `*signature` over the outer signing message and writes the outer extrinsic to `out`
/// in place, and its length to `out_written`; the transaction is consumed.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses an encrypted Shield transaction, whose buffers
/// stay; `signature`, when not null, is valid for a read; `out`, when its pointer is not null, is
/// writable for its length; `out_written`, when not null, valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    signature: Option<NonNull<Ed25519Signature>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode_final(carrier, signature, output, out_written) })
}

/// As [`bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode`], for an sr25519
/// signature.
///
/// # Safety
///
/// As [`bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_encrypted_transaction_sr25519_in_place_encode(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    signature: Option<NonNull<Sr25519Signature>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode_final(carrier, signature, output, out_written) })
}

/// As [`bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode`], for an ECDSA
/// signature.
///
/// # Safety
///
/// As [`bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_encrypted_transaction_ecdsa_in_place_encode(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    signature: Option<NonNull<EcdsaSignature>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode_final(carrier, signature, output, out_written) })
}

/// Seals the signed inner extrinsic and clears the stack its calls used.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_ed25519_encrypt`].
unsafe fn encrypt<T: SchemeSignature + Copy + 'static>(
    carrier: Option<NonNull<ShieldTransaction>>,
    signature: Option<NonNull<T>>,
    seed: Option<NonNull<ShieldEncryptSeed>>,
    scratch: Scratch,
    out_encrypted: Option<NonNull<Option<NonNull<ShieldEncryptedTransaction>>>>,
) -> Result<(), Status> {
    const {
        assert!(align_of::<T>() == 1, "header signatures are byte arrays with alignment 1");
    }
    let signature = match admission::admitted(signature) {
        Ok(signature) => signature,
        Err(status) => {
            timing::wipe_stack::<ENCRYPT_STACK_WORDS>();
            return Err(status);
        }
    };
    let signature_extent = Extent::pointee(Some(signature));
    let carried: *const dyn SchemeSignature = signature.as_ptr().cast_const();
    // SAFETY: the caller's guarantees pass on unchanged; `carried` is not dereferenced until
    // `encrypt_signed` separates `signature_extent` from every writable buffer.
    let encrypted =
        unsafe { encrypt_signed(carrier, carried, signature_extent, seed, scratch, out_encrypted) };
    // The copies of the signature and of the signer's account, parts of the inner extrinsic, stay
    // in the dead frames of the calls, whether the extrinsic is sealed or refused.
    timing::wipe_stack::<ENCRYPT_STACK_WORDS>();
    encrypted
}

/// The steps of [`encrypt`] before the wipe, compiled once across all three signature schemes.
///
/// # Safety
///
/// `signature` addresses a readable alignment-1 signature for `signature_extent`; all other
/// guarantees are as [`bittensor_metal_shield_transaction_ed25519_encrypt`].
// reason: stack-wipe barrier keeping its frame below the caller's wiped region and collapsing 3
// signature schemes into 1 body on Cortex-M33.
#[inline(never)]
unsafe fn encrypt_signed(
    carrier: Option<NonNull<ShieldTransaction>>,
    signature: *const dyn SchemeSignature,
    signature_extent: Extent,
    seed: Option<NonNull<ShieldEncryptSeed>>,
    scratch: Scratch,
    out_encrypted: Option<NonNull<Option<NonNull<ShieldEncryptedTransaction>>>>,
) -> Result<(), Status> {
    let seed = admission::admitted(seed)?;
    let output = admission::admitted(out_encrypted)?;
    let working = crate::shield::admit_scratch(scratch)?;
    let lent = [signature_extent, Extent::pointee(Some(seed))];
    let writable = [scratch.extent(), Extent::pointee(Some(output))];
    // SAFETY: the caller guarantees a Shield transaction the init export wrote.
    let (mut shield, _) =
        unsafe { handle::admit_initial(carrier.map(NonNull::cast), writable, lent) }?;
    let _: Separated =
        admission::separate([shield.workspace()], [signature_extent, Extent::pointee(Some(seed))])?;
    // SAFETY: `signature` is admitted and separated from every writable buffer; header signatures
    // are byte arrays with alignment 1 where every bit pattern is valid.
    let carried = unsafe { &*signature };
    // SAFETY: the seed is admitted and separated from every buffer the call writes; the carrier
    // takes every bit pattern at any alignment.
    let seed = unsafe { seed.as_ref() };
    // SAFETY: the signing transaction and its proof transaction stay as init left them.
    let payload = unsafe { shield.signing().payload() }?;
    // SAFETY: the workspace and scratch are writable, separated from every other buffer, and no
    // other reference to the workspace's temporary bytes is live.
    let len = unsafe { seal(&shield, &payload, carried, seed, working) }?;
    // SAFETY: the handle is writable, and no reference to its bytes is live.
    unsafe { shield.encrypted(len) };
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, Some(shield.address().cast())) };
    Ok(())
}

/// Verifies the inner signature, writes the signed inner extrinsic to the workspace and seals it
/// into the outer call. The inner extrinsic buffer is wiped, and the outer call buffer is wiped on
/// any failure, including a failed verification.
///
/// # Safety
///
/// The workspace is writable, and no other reference to its temporary bytes is live.
// reason: the signature comes as a trait object, so that each encrypt export links only its
// scheme's verifier and the three share one body: the Cortex-M33 shield module link is 212,902
// bytes this way and 213,654 with a body per scheme (GEN-4, a code-size budget).
unsafe fn seal(
    shield: &AdmittedShield,
    payload: &Payload<'_>,
    carried: &dyn SchemeSignature,
    seed: &ShieldEncryptSeed,
    mut scratch: NonNull<ciphertext::Scratch>,
) -> Result<usize, Status> {
    let account = shield.signing().account();
    let signature = carried.multi();
    // SAFETY: the caller's guarantee passes on.
    let (outer_call, transition) = unsafe { shield.buffers() };
    let encoding = shield.signing().encoding();
    let signer = Signer {
        address_tag: encoding.address,
        account_id: &account,
        signature_tag: encoding.signature_tag(signature.scheme()),
        signature,
    };
    let inner =
        transition.get_mut(..shield.inner_extrinsic_max()).ok_or(Status::InvalidArgument)?;
    let verified = subtensor::signing_transaction::verify_with(payload, |message| {
        carried.verify(&account, message)
    })
    .map_err(signing_transaction::status::signing);
    let sealed = match verified {
        Ok(()) => match signed::write_parts(&signer, payload.extension, payload.call, inner) {
            Ok(len) => {
                // SAFETY: verification succeeded, and `scratch` is admitted, aligned and separated;
                // zeroing initializes caller scratch only after signature verification passes.
                unsafe { scratch.as_ptr().write_bytes(0, 1) };
                // SAFETY: `scratch` is now initialized and exclusively lent.
                let working = unsafe { scratch.as_mut() };
                write_sealed(shield, inner.get(..len), seed, working, outer_call)
            }
            Err(_unwritten) => Err(Status::InvalidArgument),
        },
        Err(status) => Err(status),
    };
    wipe::bytes(inner);
    if sealed.is_err() {
        wipe::bytes(outer_call);
    }
    sealed
}

/// Seals the written inner extrinsic into `output`.
fn write_sealed(
    shield: &AdmittedShield,
    extrinsic: Option<&[u8]>,
    seed: &ShieldEncryptSeed,
    scratch: &mut ciphertext::Scratch,
    output: &mut [u8],
) -> Result<usize, Status> {
    let extrinsic = extrinsic.ok_or(Status::InvalidArgument)?;
    transaction::seal(
        shield.call(),
        shield.next_key_bytes(),
        extrinsic,
        &seed.encapsulation_seed,
        &seed.nonce,
        scratch,
        output,
    )
    .map_err(sealing)
}

/// Writes the outer signing message.
///
/// # Safety
///
/// As [`bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode`].
unsafe fn outer_signing_message(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let _: Option<Range> = output.extent().range().map_err(Status::extent)?;
    let written_out = admission::admitted(out_written)?;
    let writable = [output.extent(), Extent::pointee(out_written)];
    // SAFETY: the caller guarantees an encrypted Shield transaction.
    let (shield, _) = unsafe { handle::admit_encrypted(carrier.map(NonNull::cast), writable, []) }?;
    // SAFETY: the transaction's buffers stay as init and encrypt left them.
    let payload = unsafe { outer_payload(&shield) }?;
    match message::write_transaction_with(&payload, output.len, |offset, bytes| {
        // SAFETY: `output` is validated and separated from every buffer of the call;
        // `write_transaction_with` only invokes this callback with non-empty `bytes` fitting inside
        // `output.len`.
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), output.ptr.wrapping_add(offset), bytes.len());
        }
    }) {
        Ok(len) => {
            // SAFETY: the out-parameter is admitted and separated from every buffer.
            unsafe { admission::put(written_out, len) };
            Ok(())
        }
        Err(TransactionMessageError::OutputTooSmall { required }) => {
            // SAFETY: as above.
            unsafe { admission::put(written_out, required) };
            Err(Status::OutputTooSmall)
        }
        Err(TransactionMessageError::TooLarge) => Err(Status::InvalidArgument),
    }
}

/// The outer transaction's payload: the outer call and the outer values.
///
/// # Safety
///
/// The transaction's buffers and the outer values stay as init and encrypt left them.
unsafe fn outer_payload<'call>(shield: &AdmittedShield) -> Result<Payload<'call>, Status> {
    // SAFETY: the caller's guarantee passes on.
    let call = unsafe { shield.outer_call() };
    // SAFETY: as above.
    let extension = unsafe { shield.extension().bytes() }.map_err(Status::extent)?;
    // SAFETY: as above.
    let implicit = unsafe { shield.implicit().bytes() }.map_err(Status::extent)?;
    Ok(Payload { call, extension, implicit })
}

/// Verifies the outer signature and writes the outer extrinsic in place.
///
/// # Safety
///
/// As [`bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode`].
unsafe fn encode_final<T: SchemeSignature + Copy>(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    signature: Option<NonNull<T>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let lent_signature = Extent::pointee(Some(signature));
    const {
        assert!(align_of::<T>() == 1, "header signatures are byte arrays with alignment 1");
    }
    let _: Option<Range> = output.extent().range().map_err(Status::extent)?;
    let written_out = admission::admitted(out_written)?;
    // SAFETY: the caller guarantees an encrypted Shield transaction.
    let (mut shield, _) = unsafe {
        handle::admit_encrypted(
            carrier.map(NonNull::cast),
            [Extent::pointee(Some(written_out))],
            [lent_signature],
        )
    }?;
    let separated = separate_encode_final(&shield, output, written_out, lent_signature)?;
    // SAFETY: `signature` is admitted and separated from every writable buffer; `T` has alignment
    // 1 and every bit pattern is valid.
    let multi = unsafe { signature.as_ref() }.multi();
    let scheme = multi.scheme();
    let extension_len = shield.extension().len;
    let outer_call_len = shield.outer_call_len();
    let output_and_call_fit =
        isize::try_from(output.len).is_ok() && isize::try_from(outer_call_len).is_ok();
    let extensions_fit =
        isize::try_from(extension_len).is_ok() && isize::try_from(shield.implicit().len).is_ok();
    if !output_and_call_fit || !extensions_fit {
        return Err(Status::InvalidArgument);
    }
    let required = signed::encoded_len(scheme, extension_len, outer_call_len)
        .ok_or(Status::InvalidArgument)?;
    if output.len < required {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(written_out, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the buffers are admitted, separated and validated for in-place construction.
    let len = unsafe {
        verify_and_write_final(&shield, multi, T::verify_multi, output, required, separated)
    }?;
    // SAFETY: the handle is writable, and no reference to its bytes is live.
    unsafe { shield.consumed() };
    // SAFETY: the proof transaction's workspace is writable, as its init export required, and no
    // borrow of the transaction is used after this point.
    unsafe { shield.into_signing().consume() };
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(written_out, len) };
    Ok(())
}

/// Separates `output`, `written_out`, all three retained workspaces, and `signature` in its own
/// frame using four register arguments so temporary extent arrays and outgoing arguments stay off
/// `encode_final`'s stack during verification.
// reason: stack-frame barrier keeping temporary `Extent` and `SingleCheck` state off
// `encode_final`'s peak stack during `sr25519::verify` on Cortex-M33.
#[inline(never)]
fn separate_encode_final(
    shield: &AdmittedShield,
    output: MutSlice,
    written_out: NonNull<usize>,
    signature: Extent,
) -> Result<Separated, Status> {
    let shield_workspace = shield.workspace();
    let signing_workspace = shield.signing().workspace();
    let proof_workspace = shield.signing().proof_workspace();
    let terminal = [output.extent(), Extent::pointee(Some(written_out))];
    let separated = admission::validate_writable(&terminal)?;
    let separated = admission::check_one_borrowed(&terminal, shield_workspace, separated)?;
    let separated = admission::check_one_borrowed(&terminal, signing_workspace, separated)?;
    let separated = admission::check_one_borrowed(&terminal, proof_workspace, separated)?;
    let separated = admission::check_one_borrowed(&terminal, signature, separated)?;
    let _: Separated = SingleCheck::new(signature)
        .and_then(|check| check.without(shield_workspace))
        .and_then(|check| check.without(signing_workspace))
        .and_then(|check| check.without(proof_workspace))
        .map(SingleCheck::finish)
        .map_err(Status::ranges)?;
    Ok(separated)
}

/// Signature verification callback shared across all three schemes.
type SignatureVerifier =
    fn(MultiSignature<'_>, &[u8; ss58::ACCOUNT_ID_BYTES], &[u8]) -> Result<bool, VerifyError>;

/// Verifies `multi` over the outer payload and writes the outer signed extrinsic in place, wiping
/// staging and outer call bytes on completion.
///
/// # Safety
///
/// As [`encode_final`]; `out` is separated from the workspaces, signature and length output.
// reason: stack-frame barrier isolating verification and in-place construction from
// early-rejection calls across 3 signature schemes on Cortex-M33.
#[inline(never)]
unsafe fn verify_and_write_final(
    shield: &AdmittedShield,
    multi: MultiSignature<'_>,
    verify: SignatureVerifier,
    output: MutSlice,
    required: usize,
    separated: Separated,
) -> Result<usize, Status> {
    let account = shield.account();
    let (call_slice, extension_slice) = {
        // SAFETY: the transaction's buffers stay as init and encrypt left them.
        let payload = unsafe { outer_payload(shield) }?;
        subtensor::signing_transaction::verify_with(&payload, |message| {
            verify(multi, &account, message)
        })
        .map_err(signing_transaction::status::signing)?;
        (
            Slice { ptr: payload.call.as_ptr(), len: payload.call.len() },
            Slice { ptr: payload.extension.as_ptr(), len: payload.extension.len() },
        )
    };
    let len = {
        let target = MutSlice { ptr: output.ptr, len: required };
        // SAFETY: the outer call lies in the workspace, apart from the written prefix, and stays
        // readable.
        let call = unsafe { encode::placed(call_slice, target) };
        // SAFETY: the outer extension values outside the written prefix are readable and no write
        // of this call reaches them.
        let extension = unsafe { encode::placed(extension_slice, target) };
        // SAFETY: the workspace is writable, and the staging bytes lie apart from the outer call.
        let staging = unsafe { shield.staging() };
        // SAFETY: the output is separated from the workspaces, the signature and the length, and
        // its overlap with the extension values is described by `placed`.
        let room = unsafe {
            encode::in_place_room(output, required, &call.within, &extension.within, separated)
        }?;
        let encoding = shield.signing().encoding();
        let signer = Signer {
            address_tag: encoding.address,
            account_id: &account,
            signature_tag: encoding.signature_tag(multi.scheme()),
            signature: multi,
        };
        let len = in_place::write_constructed(&signer, &extension, &call, staging, room)
            .map_err(|failure| signing_transaction::status::in_place(&failure))?;
        wipe::bytes(staging);
        len
    };
    // SAFETY: the workspace is writable, and every borrow of the outer call and staging ended
    // above.
    let outer_call = unsafe { shield.outer_call_mut() };
    wipe::bytes(outer_call);
    Ok(len)
}

/// The status of an outer call that cannot be sealed.
const fn sealing(failure: SealError) -> Status {
    match failure {
        SealError::TooLarge => Status::InvalidArgument,
        SealError::InvalidKey => Status::ShieldInvalidKey,
    }
}

/// The status of a metadata without Shield's outer call.
const fn call_input_status(failure: CallInputError) -> Status {
    match failure {
        CallInputError::MalformedExtrinsic(_unread) | CallInputError::MalformedCall(_unread) => {
            Status::MetadataMalformed
        }
        CallInputError::UnsupportedEncoding(inner) => encoding_status(inner),
        CallInputError::MetadataMismatch(SchemaError::UnknownType) => Status::RuntimeUnknownType,
        CallInputError::MetadataMismatch(SchemaError::Malformed) => Status::MetadataMalformed,
        CallInputError::MetadataMismatch(SchemaError::MetadataMismatch) => {
            Status::RuntimeMetadataMismatch
        }
    }
}

/// The status of an outer extrinsic whose address or signature encoding is unreadable, over the
/// full metadata.
const fn encoding_status(failure: EncodingError) -> Status {
    match failure {
        EncodingError::InvalidPath(inner)
        | EncodingError::InvalidVariant(VariantError::InvalidField(inner)) => match inner {
            SchemaError::UnknownType => Status::RuntimeUnknownType,
            SchemaError::Malformed => Status::MetadataMalformed,
            SchemaError::MetadataMismatch => Status::RuntimeMetadataMismatch,
        },
        EncodingError::InvalidVariant(VariantError::InvalidType(QueryError::UnknownType)) => {
            Status::RuntimeUnknownType
        }
        EncodingError::InvalidVariant(
            VariantError::InvalidType(QueryError::Malformed)
            | VariantError::InvalidVariant(ViewError::Malformed),
        ) => Status::MetadataMalformed,
        EncodingError::InvalidVariant(
            VariantError::MetadataMismatch | VariantError::MissingVariant,
        ) => Status::RuntimeMetadataMismatch,
        EncodingError::InvalidVariant(VariantError::NestingTooDeep) => {
            Status::MetadataNestingTooDeep
        }
    }
}

#[cfg(test)]
mod tests;
