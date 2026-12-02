//! The Subtensor Hashed v1 authorization exports (`sr25519` and `Ed25519`).
//!
//! Retains zero post-quantum cryptographic code, and keeps `sr25519` and `Ed25519` signing and
//! verification entry points separate.

use core::ptr::NonNull;

use crypto::ed25519;
use subtensor::authorization::DerivedSeed;
use subtensor::authorization::hashed::{
    self, Authority, Descriptor, DescriptorError, HashedScheme, ParseError, SignError,
    SignerAddressRef, SigningAuthority, VerifyError,
};

use crate::crypto::account_ids::AccountId32;
use crate::crypto::ed25519::{Ed25519Seed, Ed25519Signature};
use crate::crypto::sr25519::{self, Sr25519Keypair, Sr25519Signature, Sr25519SigningEntropy};
use crate::range::{Extent, Separated};
use crate::runtime::RuntimeTransaction;
use crate::status::Status;
use crate::subtensor::authorization::{
    self, HashedAuthority, HashedCommitment, HashedSignerAddress, HashedSigningAuthority,
    SubtensorDerivedSeed, SubtensorMasterSeed,
};
use crate::{admission, slice};

/// Computes the 32-byte Hashed v1 key commitment of `*public_key` under `scheme` (`1 = sr25519`,
/// `3 = Ed25519`).
///
/// # Safety
///
/// `public_key`, when not null, is readable; `output_commitment`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_hashed_v1_commitment(
    scheme: u8,
    public_key: Option<NonNull<[u8; hashed::PUBLIC_KEY_BYTES]>>,
    output_commitment: Option<NonNull<HashedCommitment>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { commitment(scheme, public_key, output_commitment) })
}

/// Computes the 32-byte permanent account id of a Hashed v1 descriptor `(scheme,
/// *initial_commitment)`.
///
/// # Safety
///
/// `initial_commitment`, when not null, is readable; `output_account_id`, when not null, is
/// writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_hashed_v1_account_id(
    scheme: u8,
    initial_commitment: Option<NonNull<HashedCommitment>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { account_id(scheme, initial_commitment, output_account_id) })
}

/// Derives the 32-byte Hashed v1 per-generation seed via RFC 5869 `HKDF-SHA-256`.
///
/// # Safety
///
/// `master`, when not null, is readable; `output_seed`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_hashed_v1_derive_seed(
    master: Option<NonNull<SubtensorMasterSeed>>,
    scheme: u8,
    generation: u64,
    output_seed: Option<NonNull<SubtensorDerivedSeed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive_seed(master, scheme, generation, output_seed) })
}

/// Signs `transaction` with a pre-derived Hashed v1 `sr25519` `*keypair`, writing the 106-byte
/// `SignerAddress` to `output_signer_address` and the 64-byte signature to `output_signature`.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `authority` and `transaction`), is valid for its
/// role and separated as required.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_hashed_v1_sign_sr25519(
    keypair: Option<NonNull<Sr25519Keypair>>,
    authority: Option<NonNull<HashedSigningAuthority>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    output_signer_address: Option<NonNull<HashedSignerAddress>>,
    output_signature: Option<NonNull<Sr25519Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign_sr25519(
            keypair,
            authority,
            transaction,
            entropy,
            output_signer_address,
            output_signature,
        )
    })
}

/// Signs `transaction` with a pre-derived Hashed v1 `Ed25519` `*seed`, writing the 106-byte
/// `SignerAddress` to `output_signer_address` and the 64-byte signature to `output_signature`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_hashed_v1_sign_sr25519`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_hashed_v1_sign_ed25519(
    seed: Option<NonNull<Ed25519Seed>>,
    authority: Option<NonNull<HashedSigningAuthority>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    output_signer_address: Option<NonNull<HashedSignerAddress>>,
    output_signature: Option<NonNull<Ed25519Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign_ed25519(seed, authority, transaction, output_signer_address, output_signature)
    })
}

/// Verifies a Hashed v1 `sr25519` `*signer_address` and `*signature` over `*transaction` against
/// `*authority`, writing the verified successor commitment to `output_next_commitment`.
///
/// # Safety
///
/// Every pointer, when not null (and aligned for `transaction` and `authority`), is valid for its
/// role.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_hashed_v1_verify_sr25519(
    signer_address: Option<NonNull<HashedSignerAddress>>,
    signature: Option<NonNull<Sr25519Signature>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    authority: Option<NonNull<HashedAuthority>>,
    output_next_commitment: Option<NonNull<HashedCommitment>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        verify_sr25519(signer_address, signature, transaction, authority, output_next_commitment)
    })
}

/// Verifies a Hashed v1 `Ed25519` `*signer_address` and `*signature` over `*transaction` against
/// `*authority`, writing the verified successor commitment to `output_next_commitment`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_hashed_v1_verify_sr25519`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_hashed_v1_verify_ed25519(
    signer_address: Option<NonNull<HashedSignerAddress>>,
    signature: Option<NonNull<Ed25519Signature>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    authority: Option<NonNull<HashedAuthority>>,
    output_next_commitment: Option<NonNull<HashedCommitment>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        verify_ed25519(signer_address, signature, transaction, authority, output_next_commitment)
    })
}

/// Maps Hashed v1 signing errors to C API statuses.
const fn sign_status(failure: SignError) -> Status {
    match failure {
        SignError::GenerationExhausted
        | SignError::InvalidNextCommitment
        | SignError::PayloadTooLarge => Status::InvalidArgument,
        SignError::InvalidSignature => Status::CryptoMalformed,
    }
}

/// Maps Hashed v1 verification errors to C API statuses.
pub(crate) const fn verify_status(failure: VerifyError) -> Status {
    match failure {
        VerifyError::PayloadTooLarge | VerifyError::GenerationExhausted => Status::InvalidArgument,
        VerifyError::AccountMismatch
        | VerifyError::CommitmentMismatch
        | VerifyError::GenerationMismatch
        | VerifyError::InvalidNextCommitment
        | VerifyError::InvalidSignature
        | VerifyError::SchemeMismatch => Status::CryptoVerificationFailed,
    }
}

/// Maps Hashed v1 descriptor errors to C API statuses.
pub(crate) const fn descriptor_status(failure: DescriptorError) -> Status {
    match failure {
        DescriptorError::InvalidLength
        | DescriptorError::UnsupportedScheme
        | DescriptorError::UnsupportedVersion
        | DescriptorError::ZeroCommitment => Status::CryptoMalformed,
    }
}

/// Maps Hashed v1 parse errors to C API statuses.
pub(crate) const fn parse_status(failure: ParseError) -> Status {
    match failure {
        ParseError::InvalidLength
        | ParseError::UnsupportedScheme
        | ParseError::UnsupportedVersion => Status::CryptoMalformed,
    }
}

/// Decodes a C [`HashedAuthority`] into a validated Rust [`Authority`].
pub(crate) fn decode_authority(raw: &HashedAuthority) -> Result<Authority, Status> {
    let descriptor = Descriptor::decode(&raw.descriptor.bytes).map_err(descriptor_status)?;
    Ok(Authority {
        descriptor,
        generation: raw.generation,
        expected_commitment: raw.expected_commitment.bytes,
    })
}

/// [`bittensor_metal_subtensor_hashed_v1_commitment`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_hashed_v1_commitment`].
unsafe fn commitment(
    scheme: u8,
    public_key: Option<NonNull<[u8; hashed::PUBLIC_KEY_BYTES]>>,
    output_commitment: Option<NonNull<HashedCommitment>>,
) -> Result<(), Status> {
    let scheme = HashedScheme::parse(scheme).ok_or(Status::InvalidArgument)?;
    let public_key = admission::admitted(public_key)?;
    let output = admission::admitted(output_commitment)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(public_key))])?;
    // SAFETY: `public_key` is admitted and separated from `output`; alignment is 1.
    let pk = unsafe { public_key.as_ref() };
    let digest = hashed::key_commitment(scheme, pk);
    // SAFETY: `output` is admitted and separated from `public_key`.
    unsafe { admission::put(output, HashedCommitment { bytes: digest }) };
    Ok(())
}

/// [`bittensor_metal_subtensor_hashed_v1_account_id`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_hashed_v1_account_id`].
unsafe fn account_id(
    scheme: u8,
    initial_commitment: Option<NonNull<HashedCommitment>>,
    output_account_id: Option<NonNull<AccountId32>>,
) -> Result<(), Status> {
    let scheme = HashedScheme::parse(scheme).ok_or(Status::InvalidArgument)?;
    let initial = admission::admitted(initial_commitment)?;
    let output = admission::admitted(output_account_id)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(initial))])?;
    // SAFETY: `initial` is admitted and separated from `output`; alignment is 1.
    let HashedCommitment { bytes: init_bytes } = unsafe { initial.as_ref() };
    let descriptor = Descriptor::try_new(scheme, init_bytes).map_err(descriptor_status)?;
    let account = hashed::account_id(&descriptor);
    // SAFETY: `output` is admitted and separated from `initial`.
    unsafe { admission::put(output, AccountId32 { bytes: account }) };
    Ok(())
}

/// [`bittensor_metal_subtensor_hashed_v1_derive_seed`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_hashed_v1_derive_seed`].
unsafe fn derive_seed(
    master: Option<NonNull<SubtensorMasterSeed>>,
    scheme: u8,
    generation: u64,
    output_seed: Option<NonNull<SubtensorDerivedSeed>>,
) -> Result<(), Status> {
    let scheme = HashedScheme::parse(scheme).ok_or(Status::InvalidArgument)?;
    let master = admission::admitted(master)?;
    let output = admission::admitted(output_seed)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(master))])?;
    // SAFETY: `master` is admitted and separated from `output`.
    let master_seed = unsafe { authorization::lent_master(master) };
    let mut derived = DerivedSeed::ZERO;
    hashed::derive_seed(master_seed, scheme, generation, &mut derived);
    // SAFETY: `output` is admitted and separated from `master`; `derived` wipes on drop.
    unsafe { admission::put(output, SubtensorDerivedSeed { bytes: *derived.expose_secret() }) };
    Ok(())
}

/// [`bittensor_metal_subtensor_hashed_v1_sign_sr25519`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_hashed_v1_sign_sr25519`].
unsafe fn sign_sr25519(
    keypair: Option<NonNull<Sr25519Keypair>>,
    authority: Option<NonNull<HashedSigningAuthority>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    output_signer_address: Option<NonNull<HashedSignerAddress>>,
    output_signature: Option<NonNull<Sr25519Signature>>,
) -> Result<(), Status> {
    let keypair = admission::admitted(keypair)?;
    let authority = slice::aligned(authority).map_err(Status::pointer)?;
    let transaction = slice::aligned(transaction).map_err(Status::pointer)?;
    let entropy = admission::admitted(entropy)?;
    let output_address = admission::admitted(output_signer_address)?;
    let output_sig = admission::admitted(output_signature)?;
    let writable = [Extent::pointee(Some(output_address)), Extent::pointee(Some(output_sig))];
    let separated = admission::separate_slices(
        &writable,
        &[
            Extent::pointee(Some(keypair)),
            Extent::pointee(Some(authority)),
            Extent::pointee(Some(transaction)),
            Extent::pointee(Some(entropy)),
        ],
    )?;
    // SAFETY: `transaction` is admitted aligned and separated from writable buffers.
    let tx = unsafe { transaction.read() };
    let _: Separated = admission::check_borrowed_slices(&writable, &tx.extents(), separated)?;
    // SAFETY: `authority` is admitted aligned and separated from writable buffers.
    let auth = unsafe { authority.read() };
    // SAFETY: `tx` slices are admitted and readable.
    let payload = unsafe { tx.payload() }?;
    // SAFETY: `keypair` and `entropy` are admitted and separated; alignment is 1.
    let kp = unsafe { sr25519::lent_keypair(keypair) }?;
    // SAFETY: as above.
    let Sr25519SigningEntropy { bytes: rnd } = unsafe { entropy.as_ref() };
    let mut address_bytes = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut sig_bytes = [0_u8; hashed::SIGNATURE_BYTES];
    let signing_auth = SigningAuthority {
        account: &auth.account.bytes,
        generation: auth.generation,
        next_commitment: &auth.next_commitment.bytes,
    };
    hashed::sign_sr25519_with_keypair(
        kp,
        &signing_auth,
        &payload,
        rnd,
        &mut address_bytes,
        &mut sig_bytes,
    )
    .map_err(sign_status)?;
    // SAFETY: outputs are admitted and separated; written only on Ok.
    unsafe { admission::put(output_address, HashedSignerAddress { bytes: address_bytes }) };
    // SAFETY: as above.
    unsafe { admission::put(output_sig, Sr25519Signature { bytes: sig_bytes }) };
    Ok(())
}

/// [`bittensor_metal_subtensor_hashed_v1_sign_ed25519`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_hashed_v1_sign_ed25519`].
unsafe fn sign_ed25519(
    seed: Option<NonNull<Ed25519Seed>>,
    authority: Option<NonNull<HashedSigningAuthority>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    output_signer_address: Option<NonNull<HashedSignerAddress>>,
    output_signature: Option<NonNull<Ed25519Signature>>,
) -> Result<(), Status> {
    let seed = admission::admitted(seed)?;
    let authority = slice::aligned(authority).map_err(Status::pointer)?;
    let transaction = slice::aligned(transaction).map_err(Status::pointer)?;
    let output_address = admission::admitted(output_signer_address)?;
    let output_sig = admission::admitted(output_signature)?;
    let writable = [Extent::pointee(Some(output_address)), Extent::pointee(Some(output_sig))];
    let separated = admission::separate_slices(
        &writable,
        &[
            Extent::pointee(Some(seed)),
            Extent::pointee(Some(authority)),
            Extent::pointee(Some(transaction)),
        ],
    )?;
    // SAFETY: `transaction` is admitted aligned and separated from writable buffers.
    let tx = unsafe { transaction.read() };
    let _: Separated = admission::check_borrowed_slices(&writable, &tx.extents(), separated)?;
    // SAFETY: `authority` is admitted aligned and separated from writable buffers.
    let auth = unsafe { authority.read() };
    // SAFETY: `tx` slices are admitted and readable.
    let payload = unsafe { tx.payload() }?;
    // SAFETY: `ed25519::Seed` is `#[repr(transparent)]` over `[u8; 32]`; `seed` is admitted and
    // separated from writable buffers.
    let signer = unsafe { seed.cast::<ed25519::Seed>().as_ref() };
    let mut address_bytes = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut sig_bytes = [0_u8; hashed::SIGNATURE_BYTES];
    let signing_auth = SigningAuthority {
        account: &auth.account.bytes,
        generation: auth.generation,
        next_commitment: &auth.next_commitment.bytes,
    };
    hashed::sign_ed25519_with_seed(
        signer,
        &signing_auth,
        &payload,
        &mut address_bytes,
        &mut sig_bytes,
    )
    .map_err(sign_status)?;
    // SAFETY: outputs are admitted and separated; written only on Ok.
    unsafe { admission::put(output_address, HashedSignerAddress { bytes: address_bytes }) };
    // SAFETY: as above.
    unsafe { admission::put(output_sig, Ed25519Signature { bytes: sig_bytes }) };
    Ok(())
}

/// [`bittensor_metal_subtensor_hashed_v1_verify_sr25519`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_hashed_v1_verify_sr25519`].
unsafe fn verify_sr25519(
    signer_address: Option<NonNull<HashedSignerAddress>>,
    signature: Option<NonNull<Sr25519Signature>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    authority: Option<NonNull<HashedAuthority>>,
    output_next_commitment: Option<NonNull<HashedCommitment>>,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let signature = admission::admitted(signature)?;
    let transaction = slice::aligned(transaction).map_err(Status::pointer)?;
    let authority = slice::aligned(authority).map_err(Status::pointer)?;
    let output_next = admission::admitted(output_next_commitment)?;
    let writable = [Extent::pointee(Some(output_next))];
    let separated = admission::separate_slices(
        &writable,
        &[
            Extent::pointee(Some(signer_address)),
            Extent::pointee(Some(signature)),
            Extent::pointee(Some(transaction)),
            Extent::pointee(Some(authority)),
        ],
    )?;
    // SAFETY: `transaction` is admitted aligned and separated from `output_next`.
    let tx = unsafe { transaction.read() };
    let _: Separated = admission::check_borrowed_slices(&writable, &tx.extents(), separated)?;
    // SAFETY: `authority` is admitted aligned and separated from `output_next`.
    let auth = decode_authority(&unsafe { authority.read() })?;
    // SAFETY: `tx` slices are readable.
    let payload = unsafe { tx.payload() }?;
    // SAFETY: `signer_address` and `signature` are admitted and separated; alignment is 1.
    let HashedSignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    // SAFETY: as above.
    let Sr25519Signature { bytes: sig_bytes } = unsafe { signature.as_ref() };
    let parsed = SignerAddressRef::parse(addr_bytes).map_err(parse_status)?;
    let next = hashed::verify_sr25519_signer_address(parsed, sig_bytes, &payload, &auth)
        .map_err(verify_status)?;
    // SAFETY: `output_next` is admitted and separated; written only on Ok.
    unsafe { admission::put(output_next, HashedCommitment { bytes: next }) };
    Ok(())
}

/// [`bittensor_metal_subtensor_hashed_v1_verify_ed25519`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_hashed_v1_verify_ed25519`].
unsafe fn verify_ed25519(
    signer_address: Option<NonNull<HashedSignerAddress>>,
    signature: Option<NonNull<Ed25519Signature>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    authority: Option<NonNull<HashedAuthority>>,
    output_next_commitment: Option<NonNull<HashedCommitment>>,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let signature = admission::admitted(signature)?;
    let transaction = slice::aligned(transaction).map_err(Status::pointer)?;
    let authority = slice::aligned(authority).map_err(Status::pointer)?;
    let output_next = admission::admitted(output_next_commitment)?;
    let writable = [Extent::pointee(Some(output_next))];
    let separated = admission::separate_slices(
        &writable,
        &[
            Extent::pointee(Some(signer_address)),
            Extent::pointee(Some(signature)),
            Extent::pointee(Some(transaction)),
            Extent::pointee(Some(authority)),
        ],
    )?;
    // SAFETY: `transaction` is admitted aligned and separated from `output_next`.
    let tx = unsafe { transaction.read() };
    let _: Separated = admission::check_borrowed_slices(&writable, &tx.extents(), separated)?;
    // SAFETY: `authority` is admitted aligned and separated from `output_next`.
    let auth = decode_authority(&unsafe { authority.read() })?;
    // SAFETY: `tx` slices are readable.
    let payload = unsafe { tx.payload() }?;
    // SAFETY: `signer_address` and `signature` are admitted and separated; alignment is 1.
    let HashedSignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    // SAFETY: as above.
    let Ed25519Signature { bytes: sig_bytes } = unsafe { signature.as_ref() };
    let parsed = SignerAddressRef::parse(addr_bytes).map_err(parse_status)?;
    let next = hashed::verify_ed25519_signer_address(parsed, sig_bytes, &payload, &auth)
        .map_err(verify_status)?;
    // SAFETY: `output_next` is admitted and separated; written only on Ok.
    unsafe { admission::put(output_next, HashedCommitment { bytes: next }) };
    Ok(())
}
