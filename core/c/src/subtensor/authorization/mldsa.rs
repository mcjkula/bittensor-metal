//! The Subtensor ML-DSA-65 authorization exports (profiles `4` rotating and `5` fixed).
//!
//! Link-isolated from every classical and Falcon export.

use core::ptr::NonNull;

use bittensor_crypto::mldsa::{KeyDecodeError, SignScratch, SigningKey};
use bittensor_crypto::wipe;
use bittensor_subtensor::authorization::DerivedSeed;
use bittensor_subtensor::authorization::mldsa::{
    self, DeriveError, MlDsaProfile, ParseError, SignError, SignRequest, SignerAddressRef,
    VerifyError,
};
use bittensor_subtensor::authorization::pq_descriptor::PqDescriptor;
use zeroize::Zeroize as _;

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::mldsa::{MlDsa65PublicKey, MlDsa65Randomness, MlDsa65SecretKey};
use crate::range::{Extent, Separated};
use crate::runtime::RuntimeTransaction;
use crate::slice::{self, Scratch};
use crate::status::Status;
use crate::subtensor::authorization::{
    self, MlDsa65SignerAddress, PqAuthority, PqCommitment, PqSignRequest, SubtensorDerivedSeed,
    SubtensorMasterSeed,
};

/// Computes the 64-byte ML-DSA-65 public-key commitment into `output_commitment`.
///
/// # Safety
///
/// `public_key`, when not null, is readable; `output_commitment`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_mldsa65_commitment(
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    output_commitment: Option<NonNull<PqCommitment>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { commitment(public_key, output_commitment) })
}

/// Computes the permanent 32-byte account identifier for an ML-DSA-65 descriptor `(profile,
/// *initial_commitment)` (`profile` is `4` rotating or `5` fixed).
///
/// # Safety
///
/// `initial_commitment`, when not null, is readable; `output_account_id`, when not null, is
/// writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_mldsa65_account_id(
    profile: u8,
    initial_commitment: Option<NonNull<PqCommitment>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { account_id(profile, initial_commitment, output_account_id) })
}

/// Derives the 32-byte ML-DSA-65 seed for `(profile, role, index)` via `HKDF-SHA-512`.
///
/// # Safety
///
/// `master`, when not null, is readable; `output_seed`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_mldsa65_derive_seed(
    master: Option<NonNull<SubtensorMasterSeed>>,
    profile: u8,
    role: u8,
    index: u64,
    output_seed: Option<NonNull<SubtensorDerivedSeed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive_seed(master, profile, role, index, output_seed) })
}

/// Derives the stateless fixed ML-DSA-65 (`profile = 5`) account from `*master` using `scratch`
/// (`bt_crypto_mldsa65_keygen_scratch_len()`), which is wiped.
///
/// Scans derivation indices `0..256` for the first off-curve account identifier and writes its
/// keypair, 66-byte descriptor, permanent 32-byte account identifier, and winning index.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `output_transaction_index`), is valid for its
/// role and separated from writable buffers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_mldsa65_derive_fixed_account(
    master: Option<NonNull<SubtensorMasterSeed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<MlDsa65PublicKey>>,
    output_secret_key: Option<NonNull<MlDsa65SecretKey>>,
    output_descriptor: Option<NonNull<authorization::PqDescriptor>>,
    output_account_id: Option<NonNull<AccountId32>>,
    output_transaction_index: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        derive_fixed_account(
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

/// Signs an ML-DSA-65 authorization proof into `output_signer_address` (`5,367` bytes), using
/// `scratch` (`bt_crypto_mldsa65_sign_scratch_len()`), which is wiped.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `request`), is valid for its role and separated
/// from writable buffers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_mldsa65_sign(
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    request: Option<NonNull<PqSignRequest>>,
    randomness: Option<NonNull<MlDsa65Randomness>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<MlDsa65SignerAddress>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign(secret_key, public_key, request, randomness, scratch, output_signer_address)
    })
}

/// Verifies a 5,367-byte ML-DSA-65 `*signer_address` over `*transaction` using `scratch`
/// (`bt_crypto_mldsa65_verify_scratch_len()`).
///
/// Pass a null `authority` for stateless fixed profile `5` verification, or a non-null
/// `*authority` for stateful authorization verification.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `transaction` and `authority`), is valid for its
/// role and separated from `scratch`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_mldsa65_verify(
    signer_address: Option<NonNull<MlDsa65SignerAddress>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    authority: Option<NonNull<PqAuthority>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify(signer_address, transaction, authority, scratch) })
}

/// Maps ML-DSA-65 parse errors to C API statuses.
pub(crate) const fn parse_status(failure: ParseError) -> Status {
    match failure {
        ParseError::InvalidLength
        | ParseError::UnsupportedProfile
        | ParseError::UnsupportedVersion => Status::CryptoMalformed,
    }
}

/// Maps ML-DSA-65 verification errors to C API statuses.
pub(crate) const fn verify_status(failure: VerifyError) -> Status {
    match failure {
        VerifyError::PayloadTooLarge | VerifyError::GenerationExhausted => Status::InvalidArgument,
        VerifyError::AccountMismatch
        | VerifyError::CommitmentMismatch
        | VerifyError::GenerationMismatch
        | VerifyError::InvalidNextCommitment
        | VerifyError::InvalidSignature
        | VerifyError::InvalidStatelessAuthority
        | VerifyError::ProfileMismatch
        | VerifyError::UnsupportedDescriptorProfile => Status::CryptoVerificationFailed,
    }
}

/// Maps ML-DSA-65 signing errors to C API statuses.
const fn sign_status(failure: SignError) -> Status {
    match failure {
        SignError::GenerationExhausted
        | SignError::InvalidNextCommitment
        | SignError::InvalidStatelessAuthority
        | SignError::PayloadTooLarge
        | SignError::Sign(bittensor_crypto::mldsa::SignError::ContextTooLong) => {
            Status::InvalidArgument
        }
        SignError::PublicKeyMismatch
        | SignError::Sign(
            bittensor_crypto::mldsa::SignError::InvalidSecretKey
            | bittensor_crypto::mldsa::SignError::RejectionLimitExceeded,
        ) => Status::CryptoMalformed,
    }
}

/// Maps ML-DSA-65 seed-derivation errors to C API statuses.
const fn derive_status(failure: DeriveError) -> Status {
    match failure {
        DeriveError::UnsupportedRole | DeriveError::SearchExhausted => Status::InvalidArgument,
        DeriveError::InvalidDescriptor(descriptor_error) => {
            authorization::pq_descriptor_status(descriptor_error)
        }
    }
}

/// [`bt_subtensor_mldsa65_commitment`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_mldsa65_commitment`].
unsafe fn commitment(
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    output_commitment: Option<NonNull<PqCommitment>>,
) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    let output = admission::admitted(output_commitment)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(public_key))])?;
    // SAFETY: `public_key` is admitted and separated from `output`; alignment is 1.
    let MlDsa65PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    let digest = mldsa::commitment_bytes(pk);
    // SAFETY: `output` is admitted and separated from `public_key`.
    unsafe { admission::put(output, PqCommitment { bytes: digest }) };
    Ok(())
}

/// [`bt_subtensor_mldsa65_account_id`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_mldsa65_account_id`].
unsafe fn account_id(
    profile: u8,
    initial_commitment: Option<NonNull<PqCommitment>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let profile = MlDsaProfile::parse(profile).ok_or(Status::InvalidArgument)?;
    let initial = admission::admitted(initial_commitment)?;
    let output = admission::admitted(output_account_id)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(initial))])?;
    // SAFETY: `initial` is admitted and separated from `output`; alignment is 1.
    let PqCommitment { bytes: init_bytes } = unsafe { initial.as_ref() };
    let descriptor = PqDescriptor::try_new(profile.to_pq_profile(), init_bytes)
        .map_err(authorization::pq_descriptor_status)?;
    let account = mldsa::account_id(&descriptor);
    // SAFETY: `output` is admitted and separated from `initial`.
    unsafe { admission::put(output, AccountId32 { bytes: account }) };
    Ok(())
}

/// [`bt_subtensor_mldsa65_derive_seed`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_mldsa65_derive_seed`].
unsafe fn derive_seed(
    master: Option<NonNull<SubtensorMasterSeed>>,
    profile: u8,
    role: u8,
    index: u64,
    output_seed: Option<NonNull<SubtensorDerivedSeed>>,
) -> Result<(), Status> {
    let profile = MlDsaProfile::parse(profile).ok_or(Status::InvalidArgument)?;
    let master = admission::admitted(master)?;
    let output = admission::admitted(output_seed)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(master))])?;
    // SAFETY: `master` is admitted and separated from `output`.
    let master_seed = unsafe { authorization::lent_master(master) };
    let mut derived = DerivedSeed::ZERO;
    mldsa::derive_seed(master_seed, profile, role, index, &mut derived).map_err(derive_status)?;
    // SAFETY: `output` is admitted and separated from `master`; `derived` wipes on drop.
    unsafe { admission::copy_bytes(output, derived.expose_secret()) };
    Ok(())
}

/// [`bt_subtensor_mldsa65_derive_fixed_account`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_mldsa65_derive_fixed_account`].
unsafe fn derive_fixed_account(
    master: Option<NonNull<SubtensorMasterSeed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<MlDsa65PublicKey>>,
    output_secret_key: Option<NonNull<MlDsa65SecretKey>>,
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
    let mut working = crate::crypto::mldsa::admit_keygen_scratch(scratch)?;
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
    let mut public = [0_u8; mldsa::PUBLIC_KEY_BYTES];
    let mut secret = SigningKey::ZERO;
    let outcome = mldsa::derive_fixed_account(master_seed, working, &mut public, &mut secret);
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

/// Signs `request` into `output_address` using admitted `working`, clearing `working` and
/// staging memory before return.
///
/// # Safety
///
/// Every pointer is admitted, aligned as required, and writable buffers (`working`,
/// `output_address`) are separated from all readable buffers and each other.
pub(crate) unsafe fn sign_into(
    secret_key: NonNull<MlDsa65SecretKey>,
    public_key: NonNull<MlDsa65PublicKey>,
    request: &SignRequest<'_>,
    mut working: NonNull<SignScratch>,
    output_address: NonNull<MlDsa65SignerAddress>,
) -> Result<(), Status> {
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes and wipes scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `secret_key` and `public_key` are admitted and separated; alignment is 1.
    let MlDsa65SecretKey { bytes: sk_raw } = unsafe { secret_key.as_ref() };
    // SAFETY: as above.
    let MlDsa65PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    let mut sk = SigningKey::ZERO;
    SigningKey::decode_into(sk_raw, &mut sk)
        .map_err(|KeyDecodeError::InvalidSecretCoefficient| Status::CryptoMalformed)?;
    // SAFETY: `working` is initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut encoded = [0_u8; mldsa::SIGNER_ADDRESS_BYTES];
    let outcome = mldsa::sign_with_key(&sk, pk, request, working, &mut encoded);
    working.zeroize();
    let result = match outcome {
        Ok(()) => {
            // SAFETY: `output_address` is admitted and separated; written only on `Ok`.
            unsafe { admission::copy_bytes(output_address, &encoded) };
            Ok(())
        }
        Err(failed) => Err(sign_status(failed)),
    };
    wipe::bytes(&mut encoded);
    result
}

/// [`bt_subtensor_mldsa65_sign`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_mldsa65_sign`].
unsafe fn sign(
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    request: Option<NonNull<PqSignRequest>>,
    randomness: Option<NonNull<MlDsa65Randomness>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<MlDsa65SignerAddress>>,
) -> Result<(), Status> {
    let secret_key = admission::admitted(secret_key)?;
    let public_key = admission::admitted(public_key)?;
    let request = slice::aligned(request).map_err(Status::pointer)?;
    let randomness = admission::admitted(randomness)?;
    let output_address = admission::admitted(output_signer_address)?;
    let working = crate::crypto::mldsa::admit_sign_scratch(scratch)?;
    let writable = [scratch.extent(), Extent::pointee(Some(output_address))];
    let separated = admission::separate_slices(
        &writable,
        &[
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
    let profile = MlDsaProfile::parse(request_value.profile).ok_or(Status::InvalidArgument)?;
    // SAFETY: `request_value.transaction` slices are admitted and readable.
    let payload = unsafe { request_value.transaction.payload() }?;
    // SAFETY: `randomness` is admitted and separated; alignment is 1.
    let MlDsa65Randomness { bytes: rnd } = unsafe { randomness.as_ref() };
    let sign_req = SignRequest {
        account: &request_value.account.bytes,
        profile,
        generation: request_value.generation,
        next_commitment: &request_value.next_commitment.bytes,
        payload: &payload,
        randomness: rnd,
    };
    // SAFETY: every pointer is admitted and separated; `working` and staging are wiped.
    unsafe { sign_into(secret_key, public_key, &sign_req, working, output_address) }
}

/// [`bt_subtensor_mldsa65_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_mldsa65_verify`].
unsafe fn verify(
    signer_address: Option<NonNull<MlDsa65SignerAddress>>,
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
    let mut working = crate::crypto::mldsa::admit_verify_scratch(scratch)?;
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
    let MlDsa65SignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    let parsed = SignerAddressRef::parse(addr_bytes).map_err(parse_status)?;
    if decoded_authority.is_none() && parsed.header().profile() != MlDsaProfile::Fixed {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let outcome = match &decoded_authority {
        Some(auth) => mldsa::verify_authorization(parsed, &payload, auth, working),
        None => mldsa::verify_proof(parsed, &payload, working),
    };
    working.zeroize();
    outcome.map_err(verify_status)
}
