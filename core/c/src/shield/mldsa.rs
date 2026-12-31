//! Link-isolated ML-DSA-65 Shield exports: inner/outer retained signing, inner encryption, and
//! outer in-place extrinsic construction.
//!
//! Strictly separated from classical Shield and Falcon modules so linking any classical closure
//! retains zero ML-DSA-65 code.

use core::ptr::NonNull;

use bittensor_crypto::wipe;
use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::message::Payload;
use bittensor_runtime::signed::{self, Address, AddressSigner, MultiSignature, in_place};
use bittensor_shield::ciphertext;
use bittensor_shield::transaction::{
    self, AccountAuthority, BindError, PostQuantumAuthority, SuccessorAuthority,
    TransactionAuthority,
};
use bittensor_subtensor::authorization;
use bittensor_subtensor::authorization::mldsa::{
    self, MlDsaProfile, SignRequest, SignerAddressRef,
};
use zeroize::Zeroize as _;

use crate::admission;
use crate::crypto::mldsa::{MlDsa65PublicKey, MlDsa65SecretKey};
use crate::range::{self, Extent, Separated};
use crate::shield::handle::{self, AdmittedShield};
use crate::shield::{
    ShieldEncryptSeed, ShieldEncryptedTransaction, ShieldTransaction, bounds, seal,
};
use crate::slice::{self, MutSlice, Scratch, Slice, SliceSlice, UnalignedElements};
use crate::status::Status;
use crate::subtensor::authorization::{MlDsa65SignerAddress, MlDsa65SigningInput};
use crate::subtensor::signing_transaction::profile::{self, SigningPqAuthority};
use crate::subtensor::signing_transaction::{self, encode};

/// Words of stack below [`bt_shield_transaction_mldsa65_encrypt`]'s frame that
/// [`encrypt_mldsa65_signed`] reaches on Cortex-M33, cleared on both success and failure.
const ENCRYPT_STACK_WORDS: usize = 2048;

/// Words of stack below [`bt_shield_transaction_inner_mldsa65_sign`]'s frame that
/// [`inner_sign`] reaches on Cortex-M33, cleared on both success and failure so inner
/// plaintext signer-address bytes do not linger on the stack.
const INNER_SIGN_STACK_WORDS: usize = 3400;

const _: () = assert!(
    crate::crypto::mldsa::VERIFY_SCRATCH_BYTES >= crate::shield::SHIELD_SCRATCH_BYTES
        && crate::crypto::mldsa::VERIFY_SCRATCH_ALIGNMENT
            .is_multiple_of(crate::shield::SHIELD_SCRATCH_ALIGNMENT),
    "ML-DSA-65 verify scratch covers Shield encryption scratch sequentially",
);

/// Signs the inner payload of a Shield transaction with ML-DSA-65.
///
/// Accepts `profile` `4` (rotating) or `5` (fixed), writes the `5,367`-byte signer address to
/// `output_signer_address`, and wipes `scratch` (`bt_crypto_mldsa65_sign_scratch_len()`).
///
/// The handle must have been initialized via `bt_shield_transaction_init_for` with the matching
/// ML-DSA-65 inner mode (`BT_SHIELD_AUTHORIZATION_MLDSA65_ROTATING` or `..._FIXED`).
///
/// # Safety
///
/// `transaction` addresses an initial Shield transaction; `secret_key`, `public_key`, and
/// `input` (aligned) are readable; `scratch` and `output_signer_address` are writable and
/// separated from every input and retained buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_transaction_inner_mldsa65_sign(
    transaction: Option<NonNull<ShieldTransaction>>,
    profile: u8,
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    input: Option<NonNull<MlDsa65SigningInput>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<MlDsa65SignerAddress>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        inner_sign_and_wipe(
            transaction,
            profile,
            secret_key,
            public_key,
            input,
            scratch,
            output_signer_address,
        )
    })
}

/// Verifies an ML-DSA-65 inner proof and seals the inner extrinsic into the outer call.
///
/// Verifies `*signer_address` against `*authority`, writes the `MultiAddress::Raw` inner
/// extrinsic into workspace, seals it to `MevShield::NextKey` under `*seed`, and publishes the
/// encrypted Shield transaction to `out_encrypted`.
///
/// Uses one `scratch` (`bt_crypto_mldsa65_verify_scratch_len()` bytes aligned to
/// `bt_crypto_mldsa65_verify_scratch_align()`), which is wiped after ML-DSA-65 verification and
/// reused for ML-KEM-768 + XChaCha20-Poly1305 sealing, then wiped again.
///
/// # Safety
///
/// `transaction` addresses an initial Shield transaction initialized for the matching ML-DSA-65
/// inner mode; `signer_address`, `authority` (aligned, with any proof nodes), and `seed` are
/// readable; `scratch` and `out_encrypted` are writable and separated from every input and
/// retained buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_transaction_mldsa65_encrypt(
    transaction: Option<NonNull<ShieldTransaction>>,
    signer_address: Option<NonNull<MlDsa65SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    seed: Option<NonNull<ShieldEncryptSeed>>,
    scratch: Scratch,
    out_encrypted: Option<NonNull<Option<NonNull<ShieldEncryptedTransaction>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encrypt_and_wipe(transaction, signer_address, authority, seed, scratch, out_encrypted)
    })
}

/// Signs the outer `MevShield::submit_encrypted` payload of an encrypted Shield transaction with
/// ML-DSA-65.
///
/// Accepts `profile` `4` (rotating) or `5` (fixed), writes the `5,367`-byte signer address to
/// `output_signer_address`, and wipes `scratch` (`bt_crypto_mldsa65_sign_scratch_len()`).
///
/// The handle must have been initialized via `bt_shield_transaction_init_for` with the matching
/// ML-DSA-65 outer mode.
///
/// # Safety
///
/// `transaction` addresses an encrypted Shield transaction; `secret_key`, `public_key`, and
/// `input` (aligned) are readable; `scratch` and `output_signer_address` are writable and
/// separated from every input and retained buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_encrypted_transaction_outer_mldsa65_sign(
    transaction: Option<NonNull<ShieldEncryptedTransaction>>,
    profile: u8,
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    input: Option<NonNull<MlDsa65SigningInput>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<MlDsa65SignerAddress>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        outer_sign(
            transaction,
            profile,
            secret_key,
            public_key,
            input,
            scratch,
            output_signer_address,
        )
    })
}

/// Verifies an outer ML-DSA-65 proof and writes the outer extrinsic in place.
///
/// Verifies `*signer_address` against `*authority` using `scratch`
/// (`bt_crypto_mldsa65_verify_scratch_len()`), writes the outer `MultiAddress::Raw` signed
/// extrinsic in place into `output`, and consumes the retained Shield chain.
///
/// `output` may overlap consumed outer `extension`, `implicit`, and `encoded_header` bytes, but
/// must not overlap any retained workspace, `scratch`, `signer_address`, `authority`,
/// `proof_nodes`, or `out_written`. When `authority->kind == STORAGE_PROOF`, proof nodes are
/// authenticated against the outer mortal header's `state_root`.
///
/// # Safety
///
/// `transaction` addresses an encrypted Shield transaction initialized for the matching ML-DSA-65
/// outer mode; `signer_address` and `authority` (aligned, with any proof nodes) are readable;
/// `scratch`, `output`, and `out_written` are writable and separated as documented above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_encrypted_transaction_mldsa65_in_place_encode(
    transaction: Option<NonNull<ShieldEncryptedTransaction>>,
    signer_address: Option<NonNull<MlDsa65SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    scratch: Scratch,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode_final(transaction, signer_address, authority, scratch, output, out_written)
    })
}

/// Returns whether a stored `ShieldHandle` mode matches `profile`.
fn mode_matches_mldsa65(stored: u8, profile: MlDsaProfile) -> bool {
    let expected = match profile {
        MlDsaProfile::Rotating => bounds::AUTHORIZATION_MLDSA65_ROTATING,
        MlDsaProfile::Fixed => bounds::AUTHORIZATION_MLDSA65_FIXED,
    };
    u32::from(stored) == expected
}

/// Runs [`inner_sign`] below a stack-wipe barrier and clears stack frames on return.
///
/// # Safety
///
/// As [`bt_shield_transaction_inner_mldsa65_sign`].
unsafe fn inner_sign_and_wipe(
    transaction: Option<NonNull<ShieldTransaction>>,
    profile: u8,
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    input: Option<NonNull<MlDsa65SigningInput>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<MlDsa65SignerAddress>>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    let result = unsafe {
        inner_sign(
            transaction,
            profile,
            secret_key,
            public_key,
            input,
            scratch,
            output_signer_address,
        )
    };
    bittensor_timing::wipe_stack::<INNER_SIGN_STACK_WORDS>();
    result
}

/// Runs [`encrypt_mldsa65_signed`] below a stack-wipe barrier and clears stack frames on return.
///
/// # Safety
///
/// As [`bt_shield_transaction_mldsa65_encrypt`].
unsafe fn encrypt_and_wipe(
    transaction: Option<NonNull<ShieldTransaction>>,
    signer_address: Option<NonNull<MlDsa65SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    seed: Option<NonNull<ShieldEncryptSeed>>,
    scratch: Scratch,
    out_encrypted: Option<NonNull<Option<NonNull<ShieldEncryptedTransaction>>>>,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    let result = unsafe {
        encrypt_mldsa65_signed(transaction, signer_address, authority, seed, scratch, out_encrypted)
    };
    bittensor_timing::wipe_stack::<ENCRYPT_STACK_WORDS>();
    result
}

/// Checks `nodes` (both descriptor array and every node slice) disjoint from `writable` and
/// `workspaces`.
///
/// # Safety
///
/// `nodes` describes readable `Slice` descriptors when `nodes.len != 0`.
unsafe fn check_proof_nodes(
    writable: &[Extent],
    workspaces: &[Extent],
    nodes: SliceSlice,
    mut separated: Separated,
) -> Result<Separated, Status> {
    let nodes_extent = nodes.extent();
    separated = admission::check_one_borrowed(writable, nodes_extent, separated)?;
    range::check_disjoint_validated(nodes_extent, workspaces).map_err(Status::ranges)?;
    // SAFETY: `nodes_extent` is validated and the caller lends its descriptors.
    let descriptors =
        unsafe { UnalignedElements::try_new(nodes.ptr, nodes.len) }.map_err(Status::extent)?;
    for node in descriptors {
        let node_extent = node.extent();
        separated = admission::check_one_borrowed(writable, node_extent, separated)?;
        range::check_disjoint_validated(node_extent, workspaces).map_err(Status::ranges)?;
    }
    Ok(separated)
}

/// [`bt_shield_transaction_inner_mldsa65_sign`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_transaction_inner_mldsa65_sign`].
// reason: stack-wipe barrier keeping dead inner-signing frames below `wipe_stack`.
#[inline(never)]
unsafe fn inner_sign(
    carrier: Option<NonNull<ShieldTransaction>>,
    profile: u8,
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    input: Option<NonNull<MlDsa65SigningInput>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<MlDsa65SignerAddress>>,
) -> Result<(), Status> {
    let profile = MlDsaProfile::parse(profile).ok_or(Status::InvalidArgument)?;
    let secret_key = admission::admitted(secret_key)?;
    let public_key = admission::admitted(public_key)?;
    let input_ptr = slice::aligned(input).map_err(Status::pointer)?;
    let output_address = admission::admitted(output_signer_address)?;
    let working = crate::crypto::mldsa::admit_sign_scratch(scratch)?;
    let writable = [scratch.extent(), Extent::pointee(Some(output_address))];
    let borrowed = [
        Extent::pointee(Some(secret_key)),
        Extent::pointee(Some(public_key)),
        Extent::pointee(Some(input_ptr)),
    ];
    // SAFETY: `carrier` addresses an initial Shield transaction.
    let (shield, _) =
        unsafe { handle::admit_initial(carrier.map(NonNull::cast), writable, borrowed) }?;
    if !mode_matches_mldsa65(shield.inner_mode(), profile) {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `input_ptr` is admitted aligned and separated from writable buffers.
    let input_value = unsafe { input_ptr.as_ref() };
    let signing = shield.signing();
    // SAFETY: the held signing transaction stays as init left it.
    let payload = unsafe { signing.payload() }?;
    let sign_req = SignRequest {
        account: signing.account_bytes(),
        profile,
        generation: input_value.generation,
        next_commitment: &input_value.next_commitment.bytes,
        payload: &payload,
        randomness: &input_value.randomness.bytes,
    };
    // SAFETY: all pointers are admitted and separated; `working` and staging are wiped.
    unsafe {
        crate::subtensor::authorization::mldsa::sign_into(
            secret_key,
            public_key,
            &sign_req,
            working,
            output_address,
        )
    }
}

/// [`bt_shield_encrypted_transaction_outer_mldsa65_sign`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_encrypted_transaction_outer_mldsa65_sign`].
unsafe fn outer_sign(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    profile: u8,
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    input: Option<NonNull<MlDsa65SigningInput>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<MlDsa65SignerAddress>>,
) -> Result<(), Status> {
    let profile = MlDsaProfile::parse(profile).ok_or(Status::InvalidArgument)?;
    let secret_key = admission::admitted(secret_key)?;
    let public_key = admission::admitted(public_key)?;
    let input_ptr = slice::aligned(input).map_err(Status::pointer)?;
    let output_address = admission::admitted(output_signer_address)?;
    let working = crate::crypto::mldsa::admit_sign_scratch(scratch)?;
    let writable = [scratch.extent(), Extent::pointee(Some(output_address))];
    let borrowed = [
        Extent::pointee(Some(secret_key)),
        Extent::pointee(Some(public_key)),
        Extent::pointee(Some(input_ptr)),
    ];
    // SAFETY: `carrier` addresses an encrypted Shield transaction.
    let (shield, _) =
        unsafe { handle::admit_encrypted(carrier.map(NonNull::cast), writable, borrowed) }?;
    if !mode_matches_mldsa65(shield.outer_mode(), profile) {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `input_ptr` is admitted aligned and separated from writable buffers.
    let input_value = unsafe { input_ptr.as_ref() };
    let account = shield.account();
    // SAFETY: the outer call and outer values stay as init and encrypt left them.
    let payload = unsafe { shield.outer_payload() }?;
    let sign_req = SignRequest {
        account: &account,
        profile,
        generation: input_value.generation,
        next_commitment: &input_value.next_commitment.bytes,
        payload: &payload,
        randomness: &input_value.randomness.bytes,
    };
    // SAFETY: all pointers are admitted and separated; `working` and staging are wiped.
    unsafe {
        crate::subtensor::authorization::mldsa::sign_into(
            secret_key,
            public_key,
            &sign_req,
            working,
            output_address,
        )
    }
}

/// Body of [`bt_shield_transaction_mldsa65_encrypt`] kept below the stack-wipe barrier.
///
/// # Safety
///
/// As [`bt_shield_transaction_mldsa65_encrypt`].
// reason: stack-wipe barrier keeping dead verification/sealing frames below `wipe_stack`.
#[inline(never)]
unsafe fn encrypt_mldsa65_signed(
    carrier: Option<NonNull<ShieldTransaction>>,
    signer_address: Option<NonNull<MlDsa65SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    seed: Option<NonNull<ShieldEncryptSeed>>,
    scratch: Scratch,
    out_encrypted: Option<NonNull<Option<NonNull<ShieldEncryptedTransaction>>>>,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let authority_ptr = slice::aligned(authority).map_err(Status::pointer)?;
    let seed = admission::admitted(seed)?;
    let output = admission::admitted(out_encrypted)?;
    let verify_scratch = crate::crypto::mldsa::admit_verify_scratch(scratch)?;
    let writable = [scratch.extent(), Extent::pointee(Some(output))];
    let borrowed = [
        Extent::pointee(Some(signer_address)),
        Extent::pointee(Some(authority_ptr)),
        Extent::pointee(Some(seed)),
    ];
    // SAFETY: `carrier` addresses an initial Shield transaction.
    let (mut shield, separated) =
        unsafe { handle::admit_initial(carrier.map(NonNull::cast), writable, borrowed) }?;
    let workspaces = [shield.workspace()];
    let _: Separated = admission::separate_slices(&workspaces, &borrowed)?;
    // SAFETY: `authority_ptr` is admitted aligned and separated from writable buffers and workspace.
    let auth = unsafe { authority_ptr.as_ref() };
    if auth.kind == profile::SIGNING_AUTHORITY_STORAGE_PROOF {
        // SAFETY: `auth.proof_nodes` descriptors are readable when non-empty.
        let _: Separated =
            unsafe { check_proof_nodes(&writable, &workspaces, auth.proof_nodes, separated) }?;
    }
    // SAFETY: `signer_address` and `seed` are admitted and separated; alignment is 1.
    let MlDsa65SignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    // SAFETY: as above.
    let seed_value = unsafe { seed.as_ref() };
    let parsed = SignerAddressRef::parse(addr_bytes)
        .map_err(crate::subtensor::authorization::mldsa::parse_status)?;
    if !mode_matches_mldsa65(shield.inner_mode(), parsed.header().profile()) {
        return Err(Status::InvalidArgument);
    }
    let signing = shield.signing();
    // SAFETY: the held signing transaction stays as init left it.
    let tx = unsafe { signing.transaction() }?;
    let raw_tag = bittensor_subtensor::signing_transaction::raw_address_tag_of(&tx)
        .map_err(signing_transaction::status::prepare)?
        .ok_or(Status::RuntimeMetadataMismatch)?;
    // SAFETY: as above.
    let payload = unsafe { signing.payload() }?;
    // SAFETY: workspace and scratch are separated and writable; no aliasing reference is live.
    let len = unsafe {
        verify_and_seal_inner(&shield, raw_tag, parsed, &payload, auth, seed_value, verify_scratch)
    }?;
    // SAFETY: the handle is writable and no reference to its bytes is live.
    unsafe { shield.encrypted(len) };
    // SAFETY: `output` is admitted and separated from every buffer.
    unsafe { admission::put(output, Some(shield.address().cast())) };
    Ok(())
}

/// Verifies `parsed` over the inner `payload`, writes the `MultiAddress::Raw` inner extrinsic,
/// and seals it into `shield`'s outer call buffer while reusing `verify_scratch` sequentially.
///
/// # Safety
///
/// `shield`'s workspace and `verify_scratch` are writable and separated from every input; `auth`
/// and any proof nodes stay readable.
unsafe fn verify_and_seal_inner(
    shield: &AdmittedShield,
    raw_tag: u8,
    parsed: SignerAddressRef<'_>,
    payload: &Payload<'_>,
    auth: &SigningPqAuthority,
    seed: &ShieldEncryptSeed,
    mut verify_scratch: NonNull<bittensor_crypto::mldsa::VerifyScratch>,
) -> Result<usize, Status> {
    let signing = shield.signing();
    let state_root = if auth.kind == profile::SIGNING_AUTHORITY_STORAGE_PROOF {
        // SAFETY: inner mortal header bytes remain readable for the call.
        Some(unsafe { profile::mortal_state_root(&signing) }?)
    } else {
        None
    };
    // SAFETY: `verify_scratch` is admitted aligned and separated; zeroing initializes it.
    unsafe { verify_scratch.as_ptr().write_bytes(0, 1) };
    let verify_outcome = {
        // SAFETY: `verify_scratch` is now initialized and exclusively lent.
        let working = unsafe { verify_scratch.as_mut() };
        // SAFETY: `auth` and any proof nodes were separated and remain readable.
        let outcome = unsafe {
            signing_transaction::mldsa::verify_with_authority(
                signing.account_bytes(),
                state_root.as_ref(),
                parsed,
                payload,
                auth,
                working,
            )
        };
        working.zeroize();
        outcome
    };
    verify_outcome?;
    let sealed = {
        // SAFETY: workspace temporary buffers are writable and unborrowed.
        let (outer_call, transition) = unsafe { shield.buffers() };
        let inner =
            transition.get_mut(..shield.inner_extrinsic_max()).ok_or(Status::InvalidArgument)?;
        let signer = AddressSigner {
            address_tag: raw_tag,
            address: Address::Raw(parsed.as_bytes()),
            signature_tag: signing.encoding().ed25519,
            signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
        };
        let sealed =
            match signed::write_address_parts(&signer, payload.extension, payload.call, inner) {
                Ok(len) => {
                    let mut kem_scratch: NonNull<ciphertext::Scratch> = verify_scratch.cast();
                    // SAFETY: compile-time assert guarantees `VerifyScratch` covers `ciphertext::Scratch`
                    // in size and alignment; `verify_scratch` borrow ended above.
                    unsafe { kem_scratch.as_ptr().write_bytes(0, 1) };
                    // SAFETY: `kem_scratch` is now initialized and exclusively lent.
                    let kem_working = unsafe { kem_scratch.as_mut() };
                    let result =
                        seal::write_sealed(shield, inner.get(..len), seed, kem_working, outer_call);
                    kem_working.zeroize();
                    result
                }
                Err(_unwritten) => Err(Status::InvalidArgument),
            };
        wipe::bytes(inner);
        if sealed.is_err() {
            wipe::bytes(outer_call);
        }
        sealed
    }?;
    // SAFETY: `buffers()` borrow ended; workspace inner-authority slot is writable and unborrowed.
    unsafe { store_inner_authority(shield, parsed) }?;
    Ok(sealed)
}

/// Records the verified inner ML-DSA-65 generation and commitments in the workspace authority
/// slot when inner and outer share an account, so finalization validates successor continuity.
///
/// # Safety
///
/// `shield`'s workspace is writable and no other reference to `inner_authority_mut` is live.
unsafe fn store_inner_authority(
    shield: &AdmittedShield,
    parsed: SignerAddressRef<'_>,
) -> Result<(), Status> {
    if shield.account() != shield.signing().account() {
        return Ok(());
    }
    // SAFETY: caller guarantees workspace authority slot is writable and unborrowed.
    let slot = unsafe { shield.inner_authority_mut() }.ok_or(Status::InvalidArgument)?;
    let header = parsed.header();
    let Some((gen_slot, rest)) = slot.split_first_chunk_mut::<8>() else {
        return Err(Status::InvalidArgument);
    };
    let Some((cur_slot, rest)) = rest.split_first_chunk_mut::<64>() else {
        return Err(Status::InvalidArgument);
    };
    let Some((next_slot, _)) = rest.split_first_chunk_mut::<64>() else {
        return Err(Status::InvalidArgument);
    };
    *gen_slot = header.generation().to_le_bytes();
    *cur_slot = mldsa::commitment_bytes(header.public_key());
    *next_slot = *header.next_commitment();
    Ok(())
}

/// Validates outer-to-inner authority continuity for same-account ML-DSA-65 Shield transactions
/// using the stored inner generation and commitments and the real decoded `CheckNonce` values.
///
/// # Safety
///
/// `shield`'s workspaces, proof bytes, and outer extension/implicit bytes remain readable and
/// unborrowed mutably for the call.
unsafe fn validate_same_account_successor(
    shield: &AdmittedShield,
    outer_parsed: SignerAddressRef<'_>,
) -> Result<(), Status> {
    let outer_account = shield.account();
    if outer_account != shield.signing().account() {
        return Ok(());
    }
    // SAFETY: workspace stays readable and unborrowed mutably.
    let slot = unsafe { shield.inner_authority() }.ok_or(Status::InvalidArgument)?;
    let Some((gen_bytes, rest)) = slot.split_first_chunk::<8>() else {
        return Err(Status::InvalidArgument);
    };
    let Some((inner_cur, rest)) = rest.split_first_chunk::<64>() else {
        return Err(Status::InvalidArgument);
    };
    let Some((inner_next, _)) = rest.split_first_chunk::<64>() else {
        return Err(Status::InvalidArgument);
    };
    let inner_gen = u64::from_le_bytes(*gen_bytes);
    // SAFETY: retained signing transaction stays as init left it.
    let proven = unsafe { shield.signing().transaction() }?;
    let count = shield.outer_extension_count()?;
    // SAFETY: outer bounds stay readable.
    let outer_bounds = unsafe { shield.outer_bounds(count) }?;
    // SAFETY: outer extension bytes stay readable.
    let outer_ext = unsafe { shield.extension().bytes() }.map_err(Status::extent)?;
    // SAFETY: outer implicit bytes stay readable.
    let outer_imp = unsafe { shield.implicit().bytes() }.map_err(Status::extent)?;
    let outer_parts = proven
        .parts()
        .with_recorded_extensions(outer_ext, outer_imp, outer_bounds)
        .map_err(signing_transaction::status::proof)?;
    let inner_nonce = transaction::nonce(proven.parts())
        .map_err(|failure| handle::bind_status(BindError::InvalidNonce(failure)))?;
    let outer_nonce = transaction::nonce(&outer_parts)
        .map_err(|failure| handle::bind_status(BindError::InvalidNonce(failure)))?;
    let outer_header = outer_parsed.header();
    let outer_cur = mldsa::commitment_bytes(outer_header.public_key());
    let profile = outer_header.profile().to_pq_profile();
    let pair = SuccessorAuthority {
        outer: TransactionAuthority {
            account: &outer_account,
            nonce: outer_nonce,
            authority: AccountAuthority::PostQuantum(PostQuantumAuthority {
                profile,
                generation: outer_header.generation(),
                current_commitment: &outer_cur,
                next_commitment: outer_header.next_commitment(),
            }),
        },
        inner: TransactionAuthority {
            account: &outer_account,
            nonce: inner_nonce,
            authority: AccountAuthority::PostQuantum(PostQuantumAuthority {
                profile,
                generation: inner_gen,
                current_commitment: inner_cur,
                next_commitment: inner_next,
            }),
        },
    };
    let _ = transaction::validate_successor_authority(&pair).map_err(bounds::successor_status)?;
    Ok(())
}

/// [`bt_shield_encrypted_transaction_mldsa65_in_place_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_encrypted_transaction_mldsa65_in_place_encode`].
unsafe fn encode_final(
    carrier: Option<NonNull<ShieldEncryptedTransaction>>,
    signer_address: Option<NonNull<MlDsa65SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    scratch: Scratch,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let authority_ptr = slice::aligned(authority).map_err(Status::pointer)?;
    let written_out = admission::admitted(out_written)?;
    let verify_scratch = crate::crypto::mldsa::admit_verify_scratch(scratch)?;
    let non_in_place = [scratch.extent(), Extent::pointee(Some(written_out))];
    let all_writable = [output.extent(), non_in_place[0], non_in_place[1]];
    let borrowed = [Extent::pointee(Some(signer_address)), Extent::pointee(Some(authority_ptr))];
    let separated_inputs = admission::separate_slices(&all_writable, &borrowed)?;
    // SAFETY: `carrier` addresses an encrypted Shield transaction; `non_in_place` is separated
    // from every retained buffer and borrowed input.
    let (mut shield, _) =
        unsafe { handle::admit_encrypted(carrier.map(NonNull::cast), non_in_place, borrowed) }?;
    let workspaces =
        [shield.workspace(), shield.signing().workspace(), shield.signing().proof_workspace()];
    let mut separated =
        admission::check_borrowed_slices(&all_writable, &workspaces, separated_inputs)?;
    for &item in &borrowed {
        range::check_disjoint_validated(item, &workspaces).map_err(Status::ranges)?;
    }
    // SAFETY: `authority_ptr` is admitted aligned and separated from writable buffers and workspaces.
    let auth = unsafe { authority_ptr.as_ref() };
    if auth.kind == profile::SIGNING_AUTHORITY_STORAGE_PROOF {
        // SAFETY: `auth.proof_nodes` descriptors are readable when non-empty.
        separated =
            unsafe { check_proof_nodes(&all_writable, &workspaces, auth.proof_nodes, separated) }?;
    }
    let outer_mode = shield.outer_mode();
    if !bounds::is_mldsa65_stored_mode(outer_mode) {
        return Err(Status::InvalidArgument);
    }
    let extension_len = shield.extension().len;
    let outer_call_len = shield.outer_call_len();
    // SAFETY: the held signing transaction stays as init left it.
    let proven = unsafe { shield.signing().transaction() }?;
    let raw_tag = bittensor_subtensor::signing_transaction::raw_address_tag_of(&proven)
        .map_err(signing_transaction::status::prepare)?
        .ok_or(Status::RuntimeMetadataMismatch)?;
    let required = signed::encoded_len_with_raw_address(
        mldsa::SIGNER_ADDRESS_BYTES,
        SigningScheme::Ed25519,
        extension_len,
        outer_call_len,
    )
    .ok_or(Status::InvalidArgument)?;
    if output.len < required {
        // SAFETY: `written_out` is admitted and separated from every buffer.
        unsafe { admission::put(written_out, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: `signer_address` is admitted and separated; alignment is 1.
    let MlDsa65SignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    let parsed = SignerAddressRef::parse(addr_bytes)
        .map_err(crate::subtensor::authorization::mldsa::parse_status)?;
    if !mode_matches_mldsa65(outer_mode, parsed.header().profile()) {
        return Err(Status::InvalidArgument);
    }
    let write = OuterWrite { raw_tag, output, required, separated };
    // SAFETY: all buffers are admitted, separated, and validated for in-place construction.
    let len = unsafe { verify_and_write_outer(&shield, parsed, auth, verify_scratch, &write) }?;
    // SAFETY: the handle is writable and no reference to its bytes is live.
    unsafe { shield.consumed() };
    // SAFETY: the proof workspace is writable and no borrow of the transaction is used after.
    unsafe { shield.into_signing().consume() };
    // SAFETY: `written_out` is admitted and separated from every buffer.
    unsafe { admission::put(written_out, len) };
    Ok(())
}

/// Output placement parameters for [`verify_and_write_outer`].
struct OuterWrite {
    /// Resolved `MultiAddress::Raw` variant tag.
    raw_tag: u8,
    /// Caller's output buffer.
    output: MutSlice,
    /// Exact encoded outer extrinsic byte length.
    required: usize,
    /// Separation proof for `output`.
    separated: Separated,
}

/// Resolves the authenticated outer mortal state root when `auth` requests a storage proof.
///
/// # Safety
///
/// Outer mortal header bytes stay readable for the call.
unsafe fn outer_state_root(
    shield: &AdmittedShield,
    auth: &SigningPqAuthority,
) -> Result<Option<[u8; bittensor_crypto::hash::BLAKE2_256_BYTES]>, Status> {
    if auth.kind != profile::SIGNING_AUTHORITY_STORAGE_PROOF {
        return Ok(None);
    }
    // SAFETY: outer mortal header bytes stay readable for the call.
    let encoded_header = unsafe { admission::input(shield.encoded_header()) }?;
    let root =
        shield.outer_mortal_header().state_root(encoded_header).ok_or(Status::MetadataMalformed)?;
    Ok(Some(root))
}

/// Verifies `parsed` over the outer payload and writes the outer `MultiAddress::Raw` extrinsic
/// in place, wiping staging and outer call bytes on completion.
///
/// # Safety
///
/// As [`encode_final`]; `write.output` is separated from all workspaces, `scratch`, `parsed`,
/// `auth`, proof nodes, and `written_out`.
// reason: stack-frame barrier keeping verification and in-place construction out of
// early-rejection calls.
#[inline(never)]
unsafe fn verify_and_write_outer(
    shield: &AdmittedShield,
    parsed: SignerAddressRef<'_>,
    auth: &SigningPqAuthority,
    mut verify_scratch: NonNull<bittensor_crypto::mldsa::VerifyScratch>,
    write: &OuterWrite,
) -> Result<usize, Status> {
    let account = shield.account();
    // SAFETY: outer mortal header bytes stay readable for the call.
    let state_root = unsafe { outer_state_root(shield, auth) }?;
    let (call_slice, extension_slice) = {
        // SAFETY: the outer call and outer values stay as init and encrypt left them.
        let payload = unsafe { shield.outer_payload() }?;
        // SAFETY: `verify_scratch` is admitted aligned and separated; zeroing initializes it.
        unsafe { verify_scratch.as_ptr().write_bytes(0, 1) };
        // SAFETY: `verify_scratch` is now initialized and exclusively lent.
        let working = unsafe { verify_scratch.as_mut() };
        // SAFETY: `auth` and any proof nodes were separated and remain readable.
        let outcome = unsafe {
            signing_transaction::mldsa::verify_with_authority(
                &account,
                state_root.as_ref(),
                parsed,
                &payload,
                auth,
                working,
            )
        };
        working.zeroize();
        outcome?;
        // SAFETY: workspaces, proofs, and outer slices remain readable and unborrowed mutably.
        unsafe { validate_same_account_successor(shield, parsed) }?;
        (
            Slice { ptr: payload.call.as_ptr(), len: payload.call.len() },
            Slice { ptr: payload.extension.as_ptr(), len: payload.extension.len() },
        )
    };
    let len = {
        let target = MutSlice { ptr: write.output.ptr, len: write.required };
        // SAFETY: the outer call lies in the workspace, apart from `target`, and stays readable.
        let placed_call = unsafe { encode::placed(call_slice, target) };
        // SAFETY: outer extension bytes outside `target` stay readable for the call.
        let placed_extension = unsafe { encode::placed(extension_slice, target) };
        // SAFETY: staging lies in the workspace, apart from the outer call.
        let staging = unsafe { shield.staging() };
        // SAFETY: `write.output` is separated from workspaces, inputs, and length output.
        let room = unsafe {
            encode::in_place_room(
                write.output,
                write.required,
                &placed_call.within,
                &placed_extension.within,
                write.separated,
            )
        }?;
        let signer = AddressSigner {
            address_tag: write.raw_tag,
            address: Address::Raw(parsed.as_bytes()),
            signature_tag: shield.signing().encoding().ed25519,
            signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
        };
        let len = in_place::write_constructed_address(
            &signer,
            &placed_extension,
            &placed_call,
            staging,
            room,
        )
        .map_err(signing_transaction::status::in_place)?;
        wipe::bytes(staging);
        len
    };
    // SAFETY: the workspace is writable and every borrow of `outer_call` and `staging` ended.
    let outer_call = unsafe { shield.outer_call_mut() };
    wipe::bytes(outer_call);
    // SAFETY: workspace is writable and no other reference to the authority slot is live.
    if let Some(slot) = unsafe { shield.inner_authority_mut() } {
        wipe::bytes(slot);
    }
    Ok(len)
}

#[cfg(test)]
mod tests;
