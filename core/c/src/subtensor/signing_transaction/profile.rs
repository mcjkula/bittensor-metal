//! Authorization-profile carriers, length query, and shared non-cryptographic encoding helpers
//! for retained [`SigningTransaction`] handles.
//!
//! Retains zero post-quantum cryptographic code.

use core::ptr::NonNull;

use bittensor_crypto::{hash, wipe};
use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::message::Payload;
use bittensor_runtime::signed::{self, AddressSigner, in_place};
use bittensor_subtensor::authorization::Profile;
use bittensor_subtensor::signing_transaction::authority::AuthorityError;

use crate::admission;
use crate::metadata::storage::{self, LentNodes};
use crate::range::{self, Extent, Separated};
use crate::slice::{MutSlice, Slice, SliceSlice, UnalignedElements};
use crate::status::Status;
use crate::subtensor::authorization::{HashedVerifyAuthority, PqAuthority};
use crate::subtensor::signing_transaction::{
    self, AdmittedSigning, SigningTransaction, encode, status,
};

/// Authority supplied directly as an independently trusted record.
pub const SIGNING_AUTHORITY_TRUSTED: u8 = 0;

/// Authority verified from a `HashedAccounts` trie storage proof against the mortal header state
/// root.
pub const SIGNING_AUTHORITY_STORAGE_PROOF: u8 = 1;

/// Stateless off-curve fixed post-quantum authority (profiles `5`, `7`, and `9`).
pub const SIGNING_AUTHORITY_STATELESS_FIXED: u8 = 2;

/// Authority carrier for Hashed v1 retained signing-transaction encoders
/// (`BtSubtensorSigningHashedAuthority`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SigningHashedAuthority {
    /// Trusted authority record (used when `kind == 0`).
    pub trusted: HashedVerifyAuthority,
    /// `HashedAccounts::Accounts` trie proof nodes (used when `kind == 1`).
    pub proof_nodes: SliceSlice,
    /// `BT_SUBTENSOR_SIGNING_AUTHORITY_TRUSTED` (`0`) or `..._STORAGE_PROOF` (`1`).
    pub kind: u8,
}

/// Authority carrier for post-quantum retained signing-transaction encoders
/// (`BtSubtensorSigningPqAuthority`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SigningPqAuthority {
    /// Trusted authority record (used when `kind == 0`).
    pub trusted: PqAuthority,
    /// `HashedAccounts::MlDsaAccounts` trie proof nodes (used when `kind == 1`).
    pub proof_nodes: SliceSlice,
    /// `..._TRUSTED` (`0`), `..._STORAGE_PROOF` (`1`), or `..._STATELESS_FIXED` (`2`).
    pub kind: u8,
}

/// Alignment of [`SigningHashedAuthority`] and [`SigningPqAuthority`].
const SIGNING_AUTHORITY_ALIGN: usize =
    if align_of::<u64>() > align_of::<usize>() { align_of::<u64>() } else { align_of::<usize>() };

const _: () = assert!(
    size_of::<SigningHashedAuthority>()
        == (size_of::<HashedVerifyAuthority>() + size_of::<SliceSlice>() + 1)
            .next_multiple_of(SIGNING_AUTHORITY_ALIGN)
        && size_of::<SigningPqAuthority>()
            == (size_of::<PqAuthority>() + size_of::<SliceSlice>() + 1)
                .next_multiple_of(SIGNING_AUTHORITY_ALIGN)
        && align_of::<SigningHashedAuthority>() == SIGNING_AUTHORITY_ALIGN
        && align_of::<SigningPqAuthority>() == SIGNING_AUTHORITY_ALIGN,
    "signing-transaction authority carriers match C ABI layout",
);

/// Computes the exact byte length of the `MultiAddress::Raw` signed extrinsic for `transaction`
/// under authorization `profile` (`1`, `3`, or `4..=9`) into `output_len`.
///
/// # Safety
///
/// `transaction`, when not null and aligned, addresses a signing transaction its init export
/// wrote; `output_len`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_signing_transaction_profile_extrinsic_len(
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

/// Prepared state for a `MultiAddress::Raw` in-place signing-transaction terminal encode.
pub(crate) struct PreparedRaw<'call> {
    /// The admitted signing transaction handle.
    pub signing: AdmittedSigning,
    /// Resolved `MultiAddress::Raw` variant tag.
    pub raw_tag: u8,
    /// Exact encoded signed extrinsic byte length.
    pub required: usize,
    /// Complete unshortened signing payload (`call`, `extension`, `implicit`).
    pub payload: Payload<'call>,
    /// Proof that `output` is separated from all non-consumed buffers and workspaces.
    pub separated: Separated,
}

/// Parameters for preparing a `MultiAddress::Raw` in-place signing-transaction terminal encode.
pub(crate) struct RawEncodeSpec {
    /// Optional `HashedAccounts` trie proof nodes when `kind == STORAGE_PROOF`.
    pub proof_nodes: Option<SliceSlice>,
    /// Exact byte length of the `MultiAddress::Raw` proof payload.
    pub proof_len: usize,
    /// Carrier `MultiSignature` scheme.
    pub scheme: SigningScheme,
    /// Caller's output buffer for the signed extrinsic (may overlap consumed `call`/`extension`).
    pub output: MutSlice,
    /// Admitted length output pointer.
    pub output_written: NonNull<usize>,
}

/// Admits `transaction`, checks availability, separates `non_in_place_writable` (such as
/// `scratch` and `output_written`) from every retained buffer, separates `spec.output` from all
/// workspaces and caller inputs while permitting overlap with consumed `call`/`extension` slices,
/// separates `borrowed_inputs` and optional `spec.proof_nodes` from both retained workspaces and
/// every writable buffer, resolves `MultiAddress::Raw`, and checks `spec.output` capacity.
///
/// # Safety
///
/// `transaction` addresses a signing transaction its init export wrote; `all_writable` (`[output,
/// non_in_place_writable...]`) was already validated and separated from `borrowed_inputs` by
/// `separated` (so `spec.output.extent()` already passed `Extent::range()`); `spec.proof_nodes`,
/// when `Some`, lends readable `Slice` descriptors and node bytes; `spec.output_written` is
/// admitted and included in `non_in_place_writable`.
pub(crate) unsafe fn prepare_raw_in_place<'call>(
    transaction: Option<NonNull<SigningTransaction>>,
    all_writable: &[Extent],
    non_in_place_writable: &[Extent],
    borrowed_inputs: &[Extent],
    mut separated: Separated,
    spec: &RawEncodeSpec,
) -> Result<PreparedRaw<'call>, Status> {
    // SAFETY: the caller guarantees a signing transaction its init export wrote.
    let admitted = unsafe { signing_transaction::locate(transaction.map(NonNull::cast)) }?;
    // SAFETY: the signing transaction's workspace stays readable.
    let _: Separated =
        unsafe { admitted.separate_from_slices(non_in_place_writable, Some(separated)) }?;
    let workspaces = [admitted.workspace(), admitted.proof_workspace()];
    separated = admission::check_borrowed_slices(all_writable, &workspaces, separated)?;
    for &borrowed in borrowed_inputs {
        range::check_disjoint_validated(borrowed, &workspaces).map_err(Status::ranges)?;
    }
    if let Some(nodes) = spec.proof_nodes {
        let nodes_extent = nodes.extent();
        separated = admission::check_one_borrowed(all_writable, nodes_extent, separated)?;
        range::check_disjoint_validated(nodes_extent, &workspaces).map_err(Status::ranges)?;
        // SAFETY: the descriptor extent is admitted and the caller lends its slices.
        let descriptors =
            unsafe { UnalignedElements::try_new(nodes.ptr, nodes.len) }.map_err(Status::extent)?;
        for node in descriptors {
            let node_extent = node.extent();
            separated = admission::check_one_borrowed(all_writable, node_extent, separated)?;
            range::check_disjoint_validated(node_extent, &workspaces).map_err(Status::ranges)?;
        }
    }
    if admitted.handle().available != signing_transaction::AVAILABLE {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the proof transaction and its buffers stay as init left them.
    let tx = unsafe { admitted.transaction() }?;
    let raw_tag = bittensor_subtensor::signing_transaction::raw_address_tag_of(&tx)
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

/// Slice targets for [`write_in_place_and_consume`].
pub(crate) struct InPlaceTarget {
    /// Consumed call bytes (may overlap `output`).
    pub call: Slice,
    /// Consumed extension bytes (may overlap `output`).
    pub extension: Slice,
    /// Exact encoded signed extrinsic byte length.
    pub required: usize,
    /// Caller's output buffer.
    pub output: MutSlice,
    /// Admitted length output pointer.
    pub output_written: NonNull<usize>,
}

/// Writes the verified `MultiAddress::Raw` signed extrinsic in place into `target.output`, wipes
/// the staging slice, consumes `signing`, and writes the encoded byte length to
/// `target.output_written`.
///
/// # Safety
///
/// `target.output` holds at least `target.required` writable bytes separated from both retained
/// workspaces, `target.output_written`, and every slice borrowed by `signer`; any overlap with
/// `target.{call,extension}` is handled via [`encode::placed`] and
/// [`in_place::write_constructed_address`]. Verification has already finished and no live borrow
/// of the implicit slice or mortal header remains.
pub(crate) unsafe fn write_in_place_and_consume(
    signing: AdmittedSigning,
    target: &InPlaceTarget,
    separated: Separated,
    signer: &AddressSigner<'_>,
) -> Result<(), Status> {
    let prefix = MutSlice { ptr: target.output.ptr, len: target.required };
    // SAFETY: `target.call` bytes outside `prefix` stay readable for the call.
    let placed_call = unsafe { encode::placed(target.call, prefix) };
    // SAFETY: `target.extension` bytes outside `prefix` stay readable for the call.
    let placed_extension = unsafe { encode::placed(target.extension, prefix) };
    // SAFETY: staging lies inside the signing workspace, separated from `output` and `signer`.
    let staging = unsafe { signing.staging() };
    // SAFETY: `output` is writable and separated from every non-consumed buffer; overlap with
    // `target.call` and `target.extension` is preserved by `in_place_room`.
    let room = unsafe {
        encode::in_place_room(
            target.output,
            target.required,
            &placed_call.within,
            &placed_extension.within,
            separated,
        )
    }?;
    let written =
        in_place::write_constructed_address(signer, &placed_extension, &placed_call, staging, room)
            .map_err(status::in_place)?;
    wipe::bytes(staging);
    // SAFETY: the proof transaction's workspace is writable and no borrow of it is used after.
    unsafe { signing.consume() };
    // SAFETY: `target.output_written` is admitted and separated.
    unsafe { admission::put(target.output_written, written) };
    Ok(())
}

/// [`bt_subtensor_signing_transaction_profile_extrinsic_len`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_profile_extrinsic_len`].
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
    let len = bittensor_subtensor::signing_transaction::profile_extrinsic_len(
        profile,
        bound.extension().len,
        bound.call().len,
    )
    .ok_or(Status::RuntimeEncodeMismatch)?;
    // SAFETY: `output` is admitted and separated from every buffer.
    unsafe { admission::put(output, len) };
    Ok(())
}
