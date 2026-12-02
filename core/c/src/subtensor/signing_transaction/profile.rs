//! Authorization-profile carriers, length query, and shared non-cryptographic encoding helpers
//! for retained [`SigningTransaction`] handles.
//!
//! Retains zero post-quantum cryptographic code.

use core::ptr::NonNull;

use crypto::hash;
use runtime::extrinsic::SigningScheme;
use runtime::extrinsic::message::Payload;
use runtime::extrinsic::signed::{self, AddressSigner, PartsError};
use subtensor::authorization::Profile;
use subtensor::signing_transaction::authority::AuthorityError;

use crate::admission;
use crate::metadata::storage::{self, LentNodes};
use crate::range::{Extent, Separated};
use crate::slice::{MutSlice, Slice, SliceSlice, UnalignedElements};
use crate::status::Status;
use crate::subtensor::authorization::{HashedAuthority, PqAuthority};
use crate::subtensor::signing_transaction::{self, AdmittedSigning, SigningTransaction, status};

/// Authority supplied directly as an independently trusted record.
pub const SIGNING_AUTHORITY_TRUSTED: u8 = 0;

/// Authority verified from a `HashedAccounts` trie storage proof against the mortal header state
/// root.
pub const SIGNING_AUTHORITY_STORAGE_PROOF: u8 = 1;

/// Stateless off-curve fixed post-quantum authority (profiles `5`, `7`, and `9`).
pub const SIGNING_AUTHORITY_STATELESS_FIXED: u8 = 2;

/// Explicit zero-padding bytes trailing [`SigningHashedAuthority::kind`] and
/// [`SigningPqAuthority::kind`].
const AUTHORITY_RESERVED_BYTES: usize = 7;

/// Authority carrier for Hashed v1 retained signing-transaction encoders
/// (`BittensorMetalSubtensorSigningHashedAuthority`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SigningHashedAuthority {
    /// `BITTENSOR_METAL_SUBTENSOR_SIGNING_AUTHORITY_TRUSTED` (`0`) or `..._STORAGE_PROOF` (`1`).
    pub kind: u8,
    /// Explicit zero padding.
    pub reserved: [u8; AUTHORITY_RESERVED_BYTES],
    /// Trusted authority record (used when `kind == 0`).
    pub trusted: HashedAuthority,
    /// `HashedAccounts::Accounts` trie proof nodes (used when `kind == 1`).
    pub proof_nodes: SliceSlice,
}

/// Authority carrier for post-quantum retained signing-transaction encoders
/// (`BittensorMetalSubtensorSigningPqAuthority`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SigningPqAuthority {
    /// `..._TRUSTED` (`0`), `..._STORAGE_PROOF` (`1`), or `..._STATELESS_FIXED` (`2`).
    pub kind: u8,
    /// Explicit zero padding.
    pub reserved: [u8; AUTHORITY_RESERVED_BYTES],
    /// Trusted authority record (used when `kind == 0`).
    pub trusted: PqAuthority,
    /// `HashedAccounts::MlDsaAccounts` trie proof nodes (used when `kind == 1`).
    pub proof_nodes: SliceSlice,
}

const _: () = assert!(
    size_of::<SigningHashedAuthority>()
        == 8 + size_of::<HashedAuthority>() + size_of::<SliceSlice>()
        && size_of::<SigningPqAuthority>()
            == 8 + size_of::<PqAuthority>() + size_of::<SliceSlice>()
        && align_of::<SigningHashedAuthority>() == align_of::<u64>()
        && align_of::<SigningPqAuthority>() == align_of::<u64>(),
    "signing-transaction authority carriers have no implicit padding",
);

/// Computes the exact byte length of the `MultiAddress::Raw` signed extrinsic for `transaction`
/// under authorization `profile` (`1`, `3`, or `4..=9`) into `output_len`.
///
/// # Safety
///
/// `transaction`, when not null and aligned, addresses a signing transaction its init export
/// wrote; `output_len`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_signing_transaction_profile_extrinsic_len(
    transaction: Option<NonNull<SigningTransaction>>,
    profile: u8,
    output_len: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { extrinsic_len(transaction, profile, output_len) })
}

/// Parses a Release 499 authorization profile wire tag (`1`, `3`, or `4..=9`).
const fn parse(byte: u8) -> Option<Profile> {
    match byte {
        1 => Some(Profile::HashedSr25519),
        3 => Some(Profile::HashedEd25519),
        4 => Some(Profile::MlDsa65Rotating),
        5 => Some(Profile::MlDsa65Fixed),
        6 => Some(Profile::Falcon512Rotating),
        7 => Some(Profile::Falcon512Fixed),
        8 => Some(Profile::Falcon1024Rotating),
        9 => Some(Profile::Falcon1024Fixed),
        _ => None,
    }
}

/// Maps `HashedAccounts` authority resolution errors to C API statuses.
pub(crate) const fn authority_status(failure: AuthorityError) -> Status {
    match failure {
        AuthorityError::InvalidProof(trie_error) => storage::trie_status(trie_error),
        AuthorityError::MissingAccount => Status::MetadataStorageAbsent,
        AuthorityError::MissingMortalHeader
        | AuthorityError::GenerationOverflow
        | AuthorityError::UnsupportedProfile => Status::InvalidArgument,
        AuthorityError::AccountMismatch | AuthorityError::CommitmentMismatch => {
            Status::CryptoVerificationFailed
        }
        AuthorityError::InvalidHashedDescriptor(_)
        | AuthorityError::InvalidPqDescriptor(_)
        | AuthorityError::InvalidValue => Status::MetadataMalformed,
    }
}

/// Prepared state for a `MultiAddress::Raw` signing-transaction terminal encode.
pub(crate) struct PreparedRaw<'call> {
    /// The admitted signing transaction handle.
    pub signing: AdmittedSigning,
    /// Resolved `MultiAddress::Raw` variant tag.
    pub raw_tag: u8,
    /// Exact encoded signed extrinsic byte length.
    pub required: usize,
    /// Complete unshortened signing payload (`call`, `extension`, `implicit`).
    pub payload: Payload<'call>,
    /// Proof that writable buffers are separated from all inputs and retained buffers.
    pub separated: Separated,
}

/// Parameters for preparing a `MultiAddress::Raw` signing-transaction terminal encode.
pub(crate) struct RawEncodeSpec {
    /// Optional `HashedAccounts` trie proof nodes when `kind == STORAGE_PROOF`.
    pub proof_nodes: Option<SliceSlice>,
    /// Exact byte length of the `MultiAddress::Raw` proof payload.
    pub proof_len: usize,
    /// Carrier `MultiSignature` scheme.
    pub scheme: SigningScheme,
    /// Caller's output buffer for the signed extrinsic.
    pub output: MutSlice,
    /// Admitted length output pointer.
    pub output_written: NonNull<usize>,
}

/// Admits `transaction`, checks availability, separates `writable` from all retained buffers and
/// `borrowed` slices (plus optional `spec.proof_nodes`), resolves `MultiAddress::Raw`, and checks
/// `spec.output` capacity (writing `required` to `spec.output_written` on `OutputTooSmall`).
///
/// # Safety
///
/// `transaction` addresses a signing transaction its init export wrote; `writable` and `borrowed`
/// describe caller buffers; `spec.proof_nodes`, when `Some`, lends readable `Slice` descriptors
/// and node bytes; `spec.output_written` is admitted and included in `writable`.
pub(crate) unsafe fn prepare_raw<'call>(
    transaction: Option<NonNull<SigningTransaction>>,
    writable: &[Extent],
    borrowed: &[Extent],
    spec: &RawEncodeSpec,
) -> Result<PreparedRaw<'call>, Status> {
    let separated = admission::validate_writable(writable)?;
    // SAFETY: the caller guarantees a signing transaction its init export wrote.
    let admitted = unsafe { signing_transaction::locate(transaction.map(NonNull::cast)) }?;
    // SAFETY: the signing transaction's workspace stays readable.
    let separated = unsafe { admitted.separate_from_slices(writable, Some(separated)) }?;
    let mut separated = admission::check_borrowed_slices(writable, borrowed, separated)?;
    if let Some(nodes) = spec.proof_nodes {
        separated = admission::check_one_borrowed(writable, nodes.extent(), separated)?;
        // SAFETY: the descriptor extent is admitted and the caller lends its slices.
        let descriptors =
            unsafe { UnalignedElements::try_new(nodes.ptr, nodes.len) }.map_err(Status::extent)?;
        for node in descriptors {
            separated = admission::check_one_borrowed(writable, node.extent(), separated)?;
        }
    }
    if admitted.handle().available != signing_transaction::AVAILABLE {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the proof transaction and its buffers stay as init left them.
    let tx = unsafe { admitted.transaction() }?;
    let raw_tag = subtensor::signing_transaction::raw_address_tag_of(&tx)
        .map_err(status::prepare)?
        .ok_or(Status::RuntimeMetadataMismatch)?;
    // SAFETY: the proof transaction's call, extension, and implicit slices stay readable.
    let payload = unsafe { admitted.payload() }?;
    let required = signed::encoded_len_with_raw_address(
        spec.proof_len,
        spec.scheme,
        payload.extension.len(),
        payload.call.len(),
    )
    .ok_or(Status::RuntimeEncodeMismatch)?;
    if spec.output.len < required {
        // SAFETY: `spec.output_written` is admitted and separated from every buffer.
        unsafe { admission::put(spec.output_written, required) };
        return Err(Status::OutputTooSmall);
    }
    Ok(PreparedRaw { signing: admitted, raw_tag, required, payload, separated })
}

/// Extracts the authenticated mortal header state root from `signing`, or fails with
/// [`Status::InvalidArgument`] when `signing` is immortal.
///
/// # Safety
///
/// The mortal header bytes bound to `signing` stay readable for the call.
pub(crate) unsafe fn mortal_state_root(
    signing: &AdmittedSigning,
) -> Result<[u8; hash::BLAKE2_256_BYTES], Status> {
    let mortal = signing.mortal_header().ok_or(Status::InvalidArgument)?;
    // SAFETY: `signing` retains the mortal header bytes readable for the call.
    let encoded_header = unsafe { admission::input(signing.handle().header()) }?;
    mortal.state_root(encoded_header).ok_or(Status::MetadataMalformed)
}

/// Borrows validated proof node slices as a [`LentNodes`] lookup.
///
/// # Safety
///
/// `proof_nodes` was separated and its descriptors and node bytes are readable for `'call`.
pub(crate) unsafe fn lent_nodes<'call>(
    proof_nodes: SliceSlice,
) -> Result<LentNodes<'call>, Status> {
    // SAFETY: the caller guarantees the proof node slices are readable.
    let slices: &'call [Slice] = unsafe { storage::slices_of(proof_nodes) }?;
    Ok(LentNodes::new(slices))
}

/// Writes the verified `MultiAddress::Raw` signed extrinsic into `output`, consumes `prepared`'s
/// signing transaction, and writes the encoded byte length to `output_written`.
///
/// # Safety
///
/// `output` holds at least `prepared.required` writable separated bytes; `output_written` is
/// admitted and separated; the signing transaction's proof workspace is writable for consumption.
pub(crate) unsafe fn write_and_consume(
    prepared: PreparedRaw<'_>,
    signer: &AddressSigner<'_>,
    output: MutSlice,
    output_written: NonNull<usize>,
) -> Result<(), Status> {
    // SAFETY: `output` is validated writable and separated by `prepare_raw`.
    let room = unsafe { admission::output_zeroed(output, prepared.required, prepared.separated) }?;
    let written = signed::write_address_parts(
        signer,
        prepared.payload.extension,
        prepared.payload.call,
        room,
    )
    .map_err(|failure| match failure {
        PartsError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
        PartsError::TooLarge => Status::RuntimeEncodeMismatch,
    })?;
    // SAFETY: the proof transaction's workspace is writable and no borrow of it is used after.
    unsafe { prepared.signing.consume() };
    // SAFETY: `output_written` is admitted and separated.
    unsafe { admission::put(output_written, written) };
    Ok(())
}

/// [`bittensor_metal_subtensor_signing_transaction_profile_extrinsic_len`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_signing_transaction_profile_extrinsic_len`].
unsafe fn extrinsic_len(
    transaction: Option<NonNull<SigningTransaction>>,
    profile: u8,
    output_len: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let profile = parse(profile).ok_or(Status::InvalidArgument)?;
    let output = admission::admitted(output_len)?;
    // SAFETY: the caller guarantees a signing transaction its init export wrote.
    let (admitted, _) = unsafe {
        signing_transaction::admit_signing(transaction, [Extent::pointee(Some(output))], [])
    }?;
    let bound = admitted.proof_transaction();
    let len = subtensor::signing_transaction::profile_extrinsic_len(
        profile,
        bound.extension().len,
        bound.call().len,
    )
    .ok_or(Status::RuntimeEncodeMismatch)?;
    // SAFETY: `output` is admitted and separated from every buffer.
    unsafe { admission::put(output, len) };
    Ok(())
}
