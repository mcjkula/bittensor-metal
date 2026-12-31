//! The Subtensor Falcon-512 and Falcon-1024 authorization exports (profiles `6..=9`).
//!
//! Link-isolated from every classical and ML-DSA export, with Falcon-512 and Falcon-1024 kept
//! strictly separate so linking one parameter set retains zero code from the other.

use core::ptr::NonNull;

use bittensor_crypto::falcon::{SecretKey512, SecretKey1024};
use bittensor_subtensor::authorization::DerivedSeed;
use bittensor_subtensor::authorization::falcon::{
    self, DeriveError, Falcon512Mode, Falcon1024Mode, ParseError, Sign512Request, Sign1024Request,
    SignError, SignerAddress512Ref, SignerAddress1024Ref, VerifyError,
};
use bittensor_subtensor::authorization::pq_descriptor::PqDescriptor;
use zeroize::Zeroize as _;

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::falcon::{
    Falcon512PublicKey, Falcon512SecretKey, Falcon1024PublicKey, Falcon1024SecretKey,
};
use crate::range::{Extent, Separated};
use crate::runtime::RuntimeTransaction;
use crate::slice::{self, Scratch};
use crate::status::Status;
use crate::subtensor::authorization::{
    self, Falcon512SignerAddress, Falcon1024SignerAddress, FalconRandomness, PqAuthority,
    PqCommitment, PqSignRequest, SubtensorDerivedSeed, SubtensorMasterSeed,
};

/// Computes the 64-byte Falcon-512 commitment binding `profile` (`6` rotating or `7` fixed).
///
/// # Safety
///
/// `public_key`, when not null, is readable; `output_commitment`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon512_commitment(
    profile: u8,
    public_key: Option<NonNull<Falcon512PublicKey>>,
    output_commitment: Option<NonNull<PqCommitment>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { commitment_512(profile, public_key, output_commitment) })
}

/// Computes the permanent 32-byte account identifier for a Falcon-512 descriptor (`profile` is `6`
/// rotating or `7` fixed).
///
/// # Safety
///
/// `initial_commitment`, when not null, is readable; `output_account_id`, when not null, is
/// writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon512_account_id(
    profile: u8,
    initial_commitment: Option<NonNull<PqCommitment>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { account_id_512(profile, initial_commitment, output_account_id) })
}

/// Derives the 32-byte Falcon-512 seed for `(profile, role, index)` via `HKDF-SHA-512`.
///
/// # Safety
///
/// `master`, when not null, is readable; `output_seed`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon512_derive_seed(
    master: Option<NonNull<SubtensorMasterSeed>>,
    profile: u8,
    role: u8,
    index: u64,
    output_seed: Option<NonNull<SubtensorDerivedSeed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive_seed_512(master, profile, role, index, output_seed) })
}

/// Derives the stateless fixed Falcon-512 (`profile = 7`) account from `*master` using `scratch`
/// (`bt_crypto_falcon512_keygen_scratch_len()`), which is wiped.
///
/// Scans derivation indices `0..256` for the first off-curve account identifier and writes its
/// keypair, 66-byte descriptor, permanent 32-byte account identifier, and winning index.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `output_transaction_index`), is valid for its
/// role and separated from writable buffers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon512_derive_fixed_account(
    master: Option<NonNull<SubtensorMasterSeed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon512PublicKey>>,
    output_secret_key: Option<NonNull<Falcon512SecretKey>>,
    output_descriptor: Option<NonNull<authorization::PqDescriptor>>,
    output_account_id: Option<NonNull<AccountId32>>,
    output_transaction_index: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        derive_fixed_account_512(
            master,
            scratch,
            output_public_key,
            output_secret_key,
            output_descriptor,
            output_account_id,
            output_transaction_index,
        )
    })
}

/// Signs a Falcon-512 authorization proof into `output_signer_address` (`1,669` bytes), using
/// `scratch` (`bt_crypto_falcon512_sign_scratch_len()`), which is wiped.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `request`), is valid for its role and separated
/// from writable buffers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon512_sign(
    seed: Option<NonNull<SubtensorDerivedSeed>>,
    secret_key: Option<NonNull<Falcon512SecretKey>>,
    public_key: Option<NonNull<Falcon512PublicKey>>,
    request: Option<NonNull<PqSignRequest>>,
    randomness: Option<NonNull<FalconRandomness>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<Falcon512SignerAddress>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign_512(seed, secret_key, public_key, request, randomness, scratch, output_signer_address)
    })
}

/// Verifies a 1,669-byte Falcon-512 `*signer_address` over `*transaction` using `scratch`
/// (`bt_crypto_falcon512_verify_scratch_len()`).
///
/// Pass a null `authority` for stateless fixed profile `7` verification, or a non-null
/// `*authority` for stateful authorization verification.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `transaction` and `authority`), is valid for its
/// role and separated from `scratch`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon512_verify(
    signer_address: Option<NonNull<Falcon512SignerAddress>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    authority: Option<NonNull<PqAuthority>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify_512(signer_address, transaction, authority, scratch) })
}

/// Computes the 64-byte Falcon-1024 commitment binding `profile` (`8` rotating or `9` fixed).
///
/// # Safety
///
/// `public_key`, when not null, is readable; `output_commitment`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon1024_commitment(
    profile: u8,
    public_key: Option<NonNull<Falcon1024PublicKey>>,
    output_commitment: Option<NonNull<PqCommitment>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { commitment_1024(profile, public_key, output_commitment) })
}

/// Computes the permanent 32-byte account identifier for a Falcon-1024 descriptor (`profile` is
/// `8` rotating or `9` fixed).
///
/// # Safety
///
/// `initial_commitment`, when not null, is readable; `output_account_id`, when not null, is
/// writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon1024_account_id(
    profile: u8,
    initial_commitment: Option<NonNull<PqCommitment>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { account_id_1024(profile, initial_commitment, output_account_id) })
}

/// Derives the 32-byte Falcon-1024 seed for `(profile, role, index)` via `HKDF-SHA-512`.
///
/// # Safety
///
/// `master`, when not null, is readable; `output_seed`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon1024_derive_seed(
    master: Option<NonNull<SubtensorMasterSeed>>,
    profile: u8,
    role: u8,
    index: u64,
    output_seed: Option<NonNull<SubtensorDerivedSeed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive_seed_1024(master, profile, role, index, output_seed) })
}

/// Derives the stateless fixed Falcon-1024 (`profile = 9`) account from `*master` using
/// `scratch` (`bt_crypto_falcon1024_keygen_scratch_len()`), which is wiped.
///
/// Scans derivation indices `0..256` for the first off-curve account identifier and writes its
/// keypair, 66-byte descriptor, permanent 32-byte account identifier, and winning index.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `output_transaction_index`), is valid for its
/// role and separated from writable buffers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon1024_derive_fixed_account(
    master: Option<NonNull<SubtensorMasterSeed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon1024PublicKey>>,
    output_secret_key: Option<NonNull<Falcon1024SecretKey>>,
    output_descriptor: Option<NonNull<authorization::PqDescriptor>>,
    output_account_id: Option<NonNull<AccountId32>>,
    output_transaction_index: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        derive_fixed_account_1024(
            master,
            scratch,
            output_public_key,
            output_secret_key,
            output_descriptor,
            output_account_id,
            output_transaction_index,
        )
    })
}

/// Signs a Falcon-1024 authorization proof into `output_signer_address` (`3,179` bytes), using
/// `scratch` (`bt_crypto_falcon1024_sign_scratch_len()`), which is wiped.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `request`), is valid for its role and separated
/// from writable buffers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon1024_sign(
    seed: Option<NonNull<SubtensorDerivedSeed>>,
    secret_key: Option<NonNull<Falcon1024SecretKey>>,
    public_key: Option<NonNull<Falcon1024PublicKey>>,
    request: Option<NonNull<PqSignRequest>>,
    randomness: Option<NonNull<FalconRandomness>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<Falcon1024SignerAddress>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign_1024(seed, secret_key, public_key, request, randomness, scratch, output_signer_address)
    })
}

/// Verifies a 3,179-byte Falcon-1024 `*signer_address` over `*transaction` using `scratch`
/// (`bt_crypto_falcon1024_verify_scratch_len()`).
///
/// Pass a null `authority` for stateless fixed profile `9` verification, or a non-null
/// `*authority` for stateful authorization verification.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `transaction` and `authority`), is valid for its
/// role and separated from `scratch`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_falcon1024_verify(
    signer_address: Option<NonNull<Falcon1024SignerAddress>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    authority: Option<NonNull<PqAuthority>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify_1024(signer_address, transaction, authority, scratch) })
}

/// Maps Falcon parse errors to C API statuses.
pub(crate) const fn parse_status(failure: ParseError) -> Status {
    match failure {
        ParseError::InvalidLength
        | ParseError::UnsupportedProfile
        | ParseError::UnsupportedVersion => Status::CryptoMalformed,
    }
}

/// Maps Falcon verification errors to C API statuses.
pub(crate) const fn verify_status(failure: VerifyError) -> Status {
    match failure {
        VerifyError::PayloadTooLarge | VerifyError::GenerationExhausted => Status::InvalidArgument,
        VerifyError::InvalidSignature(verify_error) => {
            crate::crypto::falcon::verify_status(verify_error)
        }
        VerifyError::AccountMismatch
        | VerifyError::CommitmentMismatch
        | VerifyError::GenerationMismatch
        | VerifyError::InvalidNextCommitment
        | VerifyError::InvalidStatelessAuthority
        | VerifyError::ProfileMismatch
        | VerifyError::UnsupportedDescriptorProfile => Status::CryptoVerificationFailed,
    }
}

/// Maps Falcon signing errors to C API statuses.
const fn sign_status(failure: SignError) -> Status {
    match failure {
        SignError::ContextTooLong
        | SignError::GenerationExhausted
        | SignError::InvalidNextCommitment
        | SignError::InvalidStatelessAuthority
        | SignError::PayloadTooLarge => Status::InvalidArgument,
        SignError::Keygen(_) | SignError::Sign(_) => Status::CryptoMalformed,
    }
}

/// Maps Falcon seed-derivation errors to C API statuses.
const fn derive_status(failure: DeriveError) -> Status {
    match failure {
        DeriveError::UnsupportedRole | DeriveError::SearchExhausted => Status::InvalidArgument,
        DeriveError::InvalidDescriptor(descriptor_error) => {
            authorization::pq_descriptor_status(descriptor_error)
        }
        DeriveError::Keygen(_) => Status::CryptoMalformed,
    }
}

/// [`bt_subtensor_falcon512_commitment`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon512_commitment`].
unsafe fn commitment_512(
    profile: u8,
    public_key: Option<NonNull<Falcon512PublicKey>>,
    output_commitment: Option<NonNull<PqCommitment>>,
) -> Result<(), Status> {
    let mode = Falcon512Mode::parse(profile).ok_or(Status::InvalidArgument)?;
    let public_key = admission::admitted(public_key)?;
    let output = admission::admitted(output_commitment)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(public_key))])?;
    // SAFETY: `public_key` is admitted and separated from `output`; alignment is 1.
    let Falcon512PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    let digest = falcon::commitment_512_bytes(mode, pk);
    // SAFETY: `output` is admitted and separated from `public_key`.
    unsafe { admission::put(output, PqCommitment { bytes: digest }) };
    Ok(())
}

/// [`bt_subtensor_falcon512_account_id`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon512_account_id`].
unsafe fn account_id_512(
    profile: u8,
    initial_commitment: Option<NonNull<PqCommitment>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let mode = Falcon512Mode::parse(profile).ok_or(Status::InvalidArgument)?;
    let initial = admission::admitted(initial_commitment)?;
    let output = admission::admitted(output_account_id)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(initial))])?;
    // SAFETY: `initial` is admitted and separated from `output`; alignment is 1.
    let PqCommitment { bytes: init_bytes } = unsafe { initial.as_ref() };
    let descriptor = PqDescriptor::try_new(mode.to_pq_profile(), init_bytes)
        .map_err(authorization::pq_descriptor_status)?;
    // SAFETY: `output` is admitted and separated from `initial`.
    unsafe { admission::put(output, AccountId32 { bytes: descriptor.account_id() }) };
    Ok(())
}

/// [`bt_subtensor_falcon512_derive_seed`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon512_derive_seed`].
unsafe fn derive_seed_512(
    master: Option<NonNull<SubtensorMasterSeed>>,
    profile: u8,
    role: u8,
    index: u64,
    output_seed: Option<NonNull<SubtensorDerivedSeed>>,
) -> Result<(), Status> {
    let mode = Falcon512Mode::parse(profile).ok_or(Status::InvalidArgument)?;
    let master = admission::admitted(master)?;
    let output = admission::admitted(output_seed)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(master))])?;
    // SAFETY: `master` is admitted and separated from `output`.
    let master_seed = unsafe { authorization::lent_master(master) };
    let mut derived = DerivedSeed::ZERO;
    falcon::derive_seed(master_seed, mode.to_falcon_profile(), role, index, &mut derived)
        .map_err(derive_status)?;
    // SAFETY: `output` is admitted and separated from `master`; `derived` wipes on drop.
    unsafe { admission::copy_bytes(output, derived.expose_secret()) };
    Ok(())
}

/// [`bt_subtensor_falcon512_derive_fixed_account`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon512_derive_fixed_account`].
unsafe fn derive_fixed_account_512(
    master: Option<NonNull<SubtensorMasterSeed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon512PublicKey>>,
    output_secret_key: Option<NonNull<Falcon512SecretKey>>,
    output_descriptor: Option<NonNull<authorization::PqDescriptor>>,
    output_account_id: Option<NonNull<AccountId32>>,
    output_transaction_index: Option<NonNull<u64>>,
) -> Result<(), Status> {
    let master = admission::admitted(master)?;
    let out_public = admission::admitted(output_public_key)?;
    let out_secret = admission::admitted(output_secret_key)?;
    let out_descriptor = admission::admitted(output_descriptor)?;
    let out_account = admission::admitted(output_account_id)?;
    let out_index = slice::aligned(output_transaction_index).map_err(Status::pointer)?;
    let mut working = crate::crypto::falcon::admit_keygen_512_scratch(scratch)?;
    let writable = [
        scratch.extent(),
        Extent::pointee(Some(out_public)),
        Extent::pointee(Some(out_secret)),
        Extent::pointee(Some(out_descriptor)),
        Extent::pointee(Some(out_account)),
        Extent::pointee(Some(out_index)),
    ];
    let _: Separated = admission::separate_slices(&writable, &[Extent::pointee(Some(master))])?;
    // SAFETY: `master` is admitted and separated from every writable buffer.
    let master_seed = unsafe { authorization::lent_master(master) };
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut public = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    let mut secret = SecretKey512::ZERO;
    let outcome = falcon::derive_512_fixed_account(master_seed, working, &mut public, &mut secret);
    working.zeroize();
    let fixed = outcome.map_err(derive_status)?;
    // SAFETY: every output is admitted, aligned as required, and pairwise separated.
    unsafe { admission::copy_bytes(out_public, &public) };
    // SAFETY: as above; `secret` zeroizes on drop.
    unsafe { admission::copy_bytes(out_secret, secret.expose_secret()) };
    // SAFETY: as above.
    unsafe { admission::copy_bytes(out_descriptor, &fixed.descriptor.encode()) };
    // SAFETY: as above.
    unsafe { admission::put(out_account, AccountId32 { bytes: fixed.descriptor.account_id() }) };
    // SAFETY: `out_index` is admitted aligned and separated from every other buffer.
    unsafe { out_index.write(fixed.transaction_index) };
    Ok(())
}

/// [`bt_subtensor_falcon512_sign`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon512_sign`].
unsafe fn sign_512(
    seed: Option<NonNull<SubtensorDerivedSeed>>,
    secret_key: Option<NonNull<Falcon512SecretKey>>,
    public_key: Option<NonNull<Falcon512PublicKey>>,
    request: Option<NonNull<PqSignRequest>>,
    randomness: Option<NonNull<FalconRandomness>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<Falcon512SignerAddress>>,
) -> Result<(), Status> {
    let seed = admission::admitted(seed)?;
    let secret_key = admission::admitted(secret_key)?;
    let public_key = admission::admitted(public_key)?;
    let request = slice::aligned(request).map_err(Status::pointer)?;
    let randomness = admission::admitted(randomness)?;
    let output_address = admission::admitted(output_signer_address)?;
    let mut working = crate::crypto::falcon::admit_sign_512_scratch(scratch)?;
    let writable = [scratch.extent(), Extent::pointee(Some(output_address))];
    let separated = admission::separate_slices(
        &writable,
        &[
            Extent::pointee(Some(seed)),
            Extent::pointee(Some(secret_key)),
            Extent::pointee(Some(public_key)),
            Extent::pointee(Some(request)),
            Extent::pointee(Some(randomness)),
        ],
    )?;
    // SAFETY: `request` is admitted aligned and separated from writable buffers.
    let request_value = unsafe { request.as_ref() };
    let _: Separated = admission::check_borrowed_slices(
        &writable,
        &request_value.transaction.extents(),
        separated,
    )?;
    let mode = Falcon512Mode::parse(request_value.profile).ok_or(Status::InvalidArgument)?;
    // SAFETY: `request_value.transaction` slices are admitted and readable.
    let payload = unsafe { request_value.transaction.payload() }?;
    // SAFETY: `seed`, `secret_key`, `public_key`, `randomness` are admitted and separated.
    let derived_seed = unsafe { authorization::lent_derived(seed) };
    // SAFETY: as above.
    let sk = unsafe { crate::crypto::falcon::lent_secret_512(secret_key) };
    // SAFETY: as above.
    let Falcon512PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: as above.
    let FalconRandomness { bytes: rnd } = unsafe { randomness.as_ref() };
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let sign_req = Sign512Request {
        account: &request_value.account.bytes,
        mode,
        generation: request_value.generation,
        next_commitment: &request_value.next_commitment.bytes,
        payload: &payload,
        randomness: rnd,
    };
    let mut encoded = [0_u8; falcon::SIGNER_ADDRESS_BYTES_512];
    let outcome = falcon::sign_512_with_key(derived_seed, sk, pk, &sign_req, working, &mut encoded);
    working.zeroize();
    outcome.map_err(sign_status)?;
    // SAFETY: `output_address` is admitted and separated; written only on Ok.
    unsafe { admission::copy_bytes(output_address, &encoded) };
    Ok(())
}

/// [`bt_subtensor_falcon512_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon512_verify`].
unsafe fn verify_512(
    signer_address: Option<NonNull<Falcon512SignerAddress>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    authority: Option<NonNull<PqAuthority>>,
    scratch: Scratch,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let transaction = slice::aligned(transaction).map_err(Status::pointer)?;
    let authority = match authority {
        Some(ptr) => Some(slice::aligned(Some(ptr)).map_err(Status::pointer)?),
        None => None,
    };
    let mut working = crate::crypto::falcon::admit_verify_512_scratch(scratch)?;
    let writable = [scratch.extent()];
    let separated = admission::separate_slices(
        &writable,
        &[
            Extent::pointee(Some(signer_address)),
            Extent::pointee(Some(transaction)),
            Extent::pointee(authority),
        ],
    )?;
    // SAFETY: `transaction` is admitted aligned and separated from `scratch`.
    let tx = unsafe { transaction.read() };
    let _: Separated = admission::check_borrowed_slices(&writable, &tx.extents(), separated)?;
    let decoded_authority = match authority {
        // SAFETY: `authority` is admitted aligned and separated from `scratch`.
        Some(ptr) => Some(authorization::decode_pq_authority(unsafe { ptr.as_ref() })?),
        None => None,
    };
    // SAFETY: `tx` slices are readable.
    let payload = unsafe { tx.payload() }?;
    // SAFETY: `signer_address` is admitted and separated from `scratch`; alignment is 1.
    let Falcon512SignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    let parsed = SignerAddress512Ref::parse(addr_bytes).map_err(parse_status)?;
    if decoded_authority.is_none() && parsed.header().mode() != Falcon512Mode::Fixed {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let outcome = match &decoded_authority {
        Some(auth) => falcon::verify_512_authorization(parsed, &payload, auth, working),
        None => falcon::verify_512_proof(parsed, &payload, working),
    };
    working.zeroize();
    outcome.map_err(verify_status)
}

/// [`bt_subtensor_falcon1024_commitment`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon1024_commitment`].
unsafe fn commitment_1024(
    profile: u8,
    public_key: Option<NonNull<Falcon1024PublicKey>>,
    output_commitment: Option<NonNull<PqCommitment>>,
) -> Result<(), Status> {
    let mode = Falcon1024Mode::parse(profile).ok_or(Status::InvalidArgument)?;
    let public_key = admission::admitted(public_key)?;
    let output = admission::admitted(output_commitment)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(public_key))])?;
    // SAFETY: `public_key` is admitted and separated from `output`; alignment is 1.
    let Falcon1024PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    let digest = falcon::commitment_1024_bytes(mode, pk);
    // SAFETY: `output` is admitted and separated from `public_key`.
    unsafe { admission::put(output, PqCommitment { bytes: digest }) };
    Ok(())
}

/// [`bt_subtensor_falcon1024_account_id`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon1024_account_id`].
unsafe fn account_id_1024(
    profile: u8,
    initial_commitment: Option<NonNull<PqCommitment>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let mode = Falcon1024Mode::parse(profile).ok_or(Status::InvalidArgument)?;
    let initial = admission::admitted(initial_commitment)?;
    let output = admission::admitted(output_account_id)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(initial))])?;
    // SAFETY: `initial` is admitted and separated from `output`; alignment is 1.
    let PqCommitment { bytes: init_bytes } = unsafe { initial.as_ref() };
    let descriptor = PqDescriptor::try_new(mode.to_pq_profile(), init_bytes)
        .map_err(authorization::pq_descriptor_status)?;
    // SAFETY: `output` is admitted and separated from `initial`.
    unsafe { admission::put(output, AccountId32 { bytes: descriptor.account_id() }) };
    Ok(())
}

/// [`bt_subtensor_falcon1024_derive_seed`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon1024_derive_seed`].
unsafe fn derive_seed_1024(
    master: Option<NonNull<SubtensorMasterSeed>>,
    profile: u8,
    role: u8,
    index: u64,
    output_seed: Option<NonNull<SubtensorDerivedSeed>>,
) -> Result<(), Status> {
    let mode = Falcon1024Mode::parse(profile).ok_or(Status::InvalidArgument)?;
    let master = admission::admitted(master)?;
    let output = admission::admitted(output_seed)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(master))])?;
    // SAFETY: `master` is admitted and separated from `output`.
    let master_seed = unsafe { authorization::lent_master(master) };
    let mut derived = DerivedSeed::ZERO;
    falcon::derive_seed(master_seed, mode.to_falcon_profile(), role, index, &mut derived)
        .map_err(derive_status)?;
    // SAFETY: `output` is admitted and separated from `master`; `derived` wipes on drop.
    unsafe { admission::copy_bytes(output, derived.expose_secret()) };
    Ok(())
}

/// [`bt_subtensor_falcon1024_derive_fixed_account`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon1024_derive_fixed_account`].
unsafe fn derive_fixed_account_1024(
    master: Option<NonNull<SubtensorMasterSeed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon1024PublicKey>>,
    output_secret_key: Option<NonNull<Falcon1024SecretKey>>,
    output_descriptor: Option<NonNull<authorization::PqDescriptor>>,
    output_account_id: Option<NonNull<AccountId32>>,
    output_transaction_index: Option<NonNull<u64>>,
) -> Result<(), Status> {
    let master = admission::admitted(master)?;
    let out_public = admission::admitted(output_public_key)?;
    let out_secret = admission::admitted(output_secret_key)?;
    let out_descriptor = admission::admitted(output_descriptor)?;
    let out_account = admission::admitted(output_account_id)?;
    let out_index = slice::aligned(output_transaction_index).map_err(Status::pointer)?;
    let mut working = crate::crypto::falcon::admit_keygen_1024_scratch(scratch)?;
    let writable = [
        scratch.extent(),
        Extent::pointee(Some(out_public)),
        Extent::pointee(Some(out_secret)),
        Extent::pointee(Some(out_descriptor)),
        Extent::pointee(Some(out_account)),
        Extent::pointee(Some(out_index)),
    ];
    let _: Separated = admission::separate_slices(&writable, &[Extent::pointee(Some(master))])?;
    // SAFETY: `master` is admitted and separated from every writable buffer.
    let master_seed = unsafe { authorization::lent_master(master) };
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut public = [0_u8; falcon::PUBLIC_KEY_BYTES_1024];
    let mut secret = SecretKey1024::ZERO;
    let outcome = falcon::derive_1024_fixed_account(master_seed, working, &mut public, &mut secret);
    working.zeroize();
    let fixed = outcome.map_err(derive_status)?;
    // SAFETY: every output is admitted, aligned as required, and pairwise separated.
    unsafe { admission::copy_bytes(out_public, &public) };
    // SAFETY: as above; `secret` zeroizes on drop.
    unsafe { admission::copy_bytes(out_secret, secret.expose_secret()) };
    // SAFETY: as above.
    unsafe { admission::copy_bytes(out_descriptor, &fixed.descriptor.encode()) };
    // SAFETY: as above.
    unsafe { admission::put(out_account, AccountId32 { bytes: fixed.descriptor.account_id() }) };
    // SAFETY: `out_index` is admitted aligned and separated from every other buffer.
    unsafe { out_index.write(fixed.transaction_index) };
    Ok(())
}

/// [`bt_subtensor_falcon1024_sign`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon1024_sign`].
unsafe fn sign_1024(
    seed: Option<NonNull<SubtensorDerivedSeed>>,
    secret_key: Option<NonNull<Falcon1024SecretKey>>,
    public_key: Option<NonNull<Falcon1024PublicKey>>,
    request: Option<NonNull<PqSignRequest>>,
    randomness: Option<NonNull<FalconRandomness>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<Falcon1024SignerAddress>>,
) -> Result<(), Status> {
    let seed = admission::admitted(seed)?;
    let secret_key = admission::admitted(secret_key)?;
    let public_key = admission::admitted(public_key)?;
    let request = slice::aligned(request).map_err(Status::pointer)?;
    let randomness = admission::admitted(randomness)?;
    let output_address = admission::admitted(output_signer_address)?;
    let mut working = crate::crypto::falcon::admit_sign_1024_scratch(scratch)?;
    let writable = [scratch.extent(), Extent::pointee(Some(output_address))];
    let separated = admission::separate_slices(
        &writable,
        &[
            Extent::pointee(Some(seed)),
            Extent::pointee(Some(secret_key)),
            Extent::pointee(Some(public_key)),
            Extent::pointee(Some(request)),
            Extent::pointee(Some(randomness)),
        ],
    )?;
    // SAFETY: `request` is admitted aligned and separated from writable buffers.
    let request_value = unsafe { request.as_ref() };
    let _: Separated = admission::check_borrowed_slices(
        &writable,
        &request_value.transaction.extents(),
        separated,
    )?;
    let mode = Falcon1024Mode::parse(request_value.profile).ok_or(Status::InvalidArgument)?;
    // SAFETY: `request_value.transaction` slices are admitted and readable.
    let payload = unsafe { request_value.transaction.payload() }?;
    // SAFETY: `seed`, `secret_key`, `public_key`, `randomness` are admitted and separated.
    let derived_seed = unsafe { authorization::lent_derived(seed) };
    // SAFETY: as above.
    let sk = unsafe { crate::crypto::falcon::lent_secret_1024(secret_key) };
    // SAFETY: as above.
    let Falcon1024PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: as above.
    let FalconRandomness { bytes: rnd } = unsafe { randomness.as_ref() };
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let sign_req = Sign1024Request {
        account: &request_value.account.bytes,
        mode,
        generation: request_value.generation,
        next_commitment: &request_value.next_commitment.bytes,
        payload: &payload,
        randomness: rnd,
    };
    let mut encoded = [0_u8; falcon::SIGNER_ADDRESS_BYTES_1024];
    let outcome =
        falcon::sign_1024_with_key(derived_seed, sk, pk, &sign_req, working, &mut encoded);
    working.zeroize();
    outcome.map_err(sign_status)?;
    // SAFETY: `output_address` is admitted and separated; written only on Ok.
    unsafe { admission::copy_bytes(output_address, &encoded) };
    Ok(())
}

/// [`bt_subtensor_falcon1024_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_falcon1024_verify`].
unsafe fn verify_1024(
    signer_address: Option<NonNull<Falcon1024SignerAddress>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    authority: Option<NonNull<PqAuthority>>,
    scratch: Scratch,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let transaction = slice::aligned(transaction).map_err(Status::pointer)?;
    let authority = match authority {
        Some(ptr) => Some(slice::aligned(Some(ptr)).map_err(Status::pointer)?),
        None => None,
    };
    let mut working = crate::crypto::falcon::admit_verify_1024_scratch(scratch)?;
    let writable = [scratch.extent()];
    let separated = admission::separate_slices(
        &writable,
        &[
            Extent::pointee(Some(signer_address)),
            Extent::pointee(Some(transaction)),
            Extent::pointee(authority),
        ],
    )?;
    // SAFETY: `transaction` is admitted aligned and separated from `scratch`.
    let tx = unsafe { transaction.read() };
    let _: Separated = admission::check_borrowed_slices(&writable, &tx.extents(), separated)?;
    let decoded_authority = match authority {
        // SAFETY: `authority` is admitted aligned and separated from `scratch`.
        Some(ptr) => Some(authorization::decode_pq_authority(unsafe { ptr.as_ref() })?),
        None => None,
    };
    // SAFETY: `tx` slices are readable.
    let payload = unsafe { tx.payload() }?;
    // SAFETY: `signer_address` is admitted and separated from `scratch`; alignment is 1.
    let Falcon1024SignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    let parsed = SignerAddress1024Ref::parse(addr_bytes).map_err(parse_status)?;
    if decoded_authority.is_none() && parsed.header().mode() != Falcon1024Mode::Fixed {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let outcome = match &decoded_authority {
        Some(auth) => falcon::verify_1024_authorization(parsed, &payload, auth, working),
        None => falcon::verify_1024_proof(parsed, &payload, working),
    };
    working.zeroize();
    outcome.map_err(verify_status)
}
