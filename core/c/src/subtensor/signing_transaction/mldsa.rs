//! Link-isolated ML-DSA-65 signing and in-place terminal encoding for retained
//! [`SigningTransaction`] handles.
//!
//! Retains zero Hashed v1 or Falcon cryptographic code.

use core::ptr::NonNull;

use bittensor_crypto::mldsa::VerifyScratch;
use bittensor_crypto::{hash, ss58};
use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::message::Payload;
use bittensor_runtime::signed::{Address, AddressSigner, MultiSignature};
use bittensor_subtensor::authorization;
use bittensor_subtensor::authorization::mldsa::{
    self, MlDsaProfile, SignRequest, SignerAddressRef,
};
use bittensor_subtensor::signing_transaction::authority;
use zeroize::Zeroize as _;

use crate::admission;
use crate::crypto::mldsa::{MlDsa65PublicKey, MlDsa65SecretKey};
use crate::range::Extent;
use crate::slice::{self, MutSlice, Scratch, Slice, SliceSlice};
use crate::status::Status;
use crate::subtensor::authorization::{MlDsa65SignerAddress, MlDsa65SigningInput};
use crate::subtensor::signing_transaction::profile::{
    self, InPlaceTarget, RawEncodeSpec, SigningPqAuthority,
};
use crate::subtensor::signing_transaction::{self, SigningTransaction};

/// Signs a retained signing transaction with ML-DSA-65.
///
/// Signs the authenticated unshortened `(call, extension, implicit)` payload of `transaction`
/// (`profile` is `4` rotating or `5` fixed) into `output_signer_address` (`5,367` bytes), using
/// `scratch` (`bt_crypto_mldsa65_sign_scratch_len()`), which is wiped.
///
/// # Safety
///
/// `transaction` addresses a signing transaction its init export wrote; `secret_key`,
/// `public_key`, and `input` (aligned) are readable; `scratch` and `output_signer_address` are
/// writable and separated from every input and retained buffer.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_signing_transaction_mldsa65_sign(
    transaction: Option<NonNull<SigningTransaction>>,
    profile: u8,
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    input: Option<NonNull<MlDsa65SigningInput>>,
    scratch: Scratch,
    output_signer_address: Option<NonNull<MlDsa65SignerAddress>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign(transaction, profile, secret_key, public_key, input, scratch, output_signer_address)
    })
}

/// Verifies an ML-DSA-65 proof and writes the `MultiAddress::Raw` signed extrinsic in place.
///
/// Verifies `*signer_address` against `*authority` using `scratch`, writes the extrinsic carrying
/// the `[0x4D; 64]` Ed25519 carrier in place into `output`, and consumes `transaction`. `output`
/// may overlap consumed `call`, `extension`, `implicit`, `header`, and preimage inputs, but must
/// not overlap either retained workspace, `scratch`, `signer_address`, `authority`, `proof_nodes`,
/// or `output_written`.
///
/// # Safety
///
/// `transaction` addresses an available signing transaction; `signer_address` and `authority`
/// (aligned) are readable along with any proof nodes; `scratch`, `output`, and `output_written`
/// are writable and separated as documented above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode(
    transaction: Option<NonNull<SigningTransaction>>,
    signer_address: Option<NonNull<MlDsa65SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    scratch: Scratch,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode(transaction, signer_address, authority, scratch, output, output_written)
    })
}

/// Verifies an ML-DSA-65 `parsed` proof against `auth`, `account`, optional authenticated mortal
/// `state_root` (required when `auth.kind == SIGNING_AUTHORITY_STORAGE_PROOF`), and `payload`.
///
/// # Safety
///
/// Any `proof_nodes` carried by `auth` are separated and readable for the call.
pub(crate) unsafe fn verify_with_authority(
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    state_root: Option<&[u8; hash::BLAKE2_256_BYTES]>,
    parsed: SignerAddressRef<'_>,
    payload: &Payload<'_>,
    auth: &SigningPqAuthority,
    working: &mut VerifyScratch,
) -> Result<(), Status> {
    let header = parsed.header();
    match auth.kind {
        profile::SIGNING_AUTHORITY_STATELESS_FIXED => {
            if header.profile() != MlDsaProfile::Fixed {
                return Err(Status::InvalidArgument);
            }
            if header.account() != account {
                return Err(Status::CryptoVerificationFailed);
            }
            mldsa::verify_proof(parsed, payload, working)
                .map_err(crate::subtensor::authorization::mldsa::verify_status)
        }
        profile::SIGNING_AUTHORITY_TRUSTED => {
            let resolved = crate::subtensor::authorization::decode_pq_authority(&auth.trusted)?;
            if resolved.descriptor.account_id() != *account {
                return Err(Status::CryptoVerificationFailed);
            }
            mldsa::verify_authorization(parsed, payload, &resolved, working)
                .map_err(crate::subtensor::authorization::mldsa::verify_status)
        }
        profile::SIGNING_AUTHORITY_STORAGE_PROOF => {
            let state_root = state_root.ok_or(Status::InvalidArgument)?;
            // SAFETY: `proof_nodes` were separated and remain readable for the call.
            let nodes = unsafe { profile::lent_nodes(auth.proof_nodes) }?;
            let stored = authority::verify_pq_account_proof(state_root, account, &nodes)
                .map_err(profile::authority_status)?;
            match (header.profile(), stored.as_ref()) {
                (MlDsaProfile::Rotating, Some(resolved)) => {
                    mldsa::verify_authorization(parsed, payload, resolved, working)
                        .map_err(crate::subtensor::authorization::mldsa::verify_status)
                }
                (MlDsaProfile::Rotating, None) => Err(Status::MetadataStorageAbsent),
                (MlDsaProfile::Fixed, None) => {
                    if header.account() != account {
                        return Err(Status::CryptoVerificationFailed);
                    }
                    mldsa::verify_proof(parsed, payload, working)
                        .map_err(crate::subtensor::authorization::mldsa::verify_status)
                }
                (MlDsaProfile::Fixed, Some(_)) => Err(Status::CryptoVerificationFailed),
            }
        }
        _ => Err(Status::InvalidArgument),
    }
}

/// [`bt_subtensor_signing_transaction_mldsa65_sign`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_mldsa65_sign`].
unsafe fn sign(
    transaction: Option<NonNull<SigningTransaction>>,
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
    // SAFETY: `transaction` is admitted and writable buffers are separated from all inputs and
    // retained buffers.
    let (admitted, _) =
        unsafe { signing_transaction::admit_signing_slices(transaction, &writable, &borrowed) }?;
    if !admitted.is_available() {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `input_ptr` is admitted aligned and separated from writable buffers.
    let input_value = unsafe { input_ptr.as_ref() };
    // SAFETY: the proof transaction and its slices stay as init left them.
    let payload = unsafe { admitted.payload() }?;
    let sign_req = SignRequest {
        account: admitted.account_bytes(),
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

/// Returns `auth.proof_nodes` when `auth` selects storage-proof authority.
const fn storage_proof_nodes(auth: &SigningPqAuthority) -> Option<SliceSlice> {
    if auth.kind == profile::SIGNING_AUTHORITY_STORAGE_PROOF {
        Some(auth.proof_nodes)
    } else {
        None
    }
}

/// [`bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode`].
unsafe fn encode(
    transaction: Option<NonNull<SigningTransaction>>,
    signer_address: Option<NonNull<MlDsa65SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    scratch: Scratch,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let authority_ptr = slice::aligned(authority).map_err(Status::pointer)?;
    let written = admission::admitted(output_written)?;
    let mut working = crate::crypto::mldsa::admit_verify_scratch(scratch)?;
    let non_in_place = [scratch.extent(), Extent::pointee(Some(written))];
    let all_writable = [output.extent(), non_in_place[0], non_in_place[1]];
    let borrowed = [Extent::pointee(Some(signer_address)), Extent::pointee(Some(authority_ptr))];
    let separated = admission::separate_slices(&all_writable, &borrowed)?;
    // SAFETY: `authority_ptr` is admitted aligned and separated from writable buffers.
    let auth = unsafe { authority_ptr.as_ref() };
    let spec = RawEncodeSpec {
        proof_nodes: storage_proof_nodes(auth),
        proof_len: mldsa::SIGNER_ADDRESS_BYTES,
        scheme: SigningScheme::Ed25519,
        output,
        output_written: written,
    };
    // SAFETY: `transaction` is admitted and all writable/borrowed buffers are checked.
    let prepared = unsafe {
        profile::prepare_raw_in_place(
            transaction,
            &all_writable,
            &non_in_place,
            &borrowed,
            separated,
            &spec,
        )
    }?;
    // SAFETY: `signer_address` is admitted and separated from writable buffers; alignment is 1.
    let MlDsa65SignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    let parsed = SignerAddressRef::parse(addr_bytes)
        .map_err(crate::subtensor::authorization::mldsa::parse_status)?;
    let state_root = if auth.kind == profile::SIGNING_AUTHORITY_STORAGE_PROOF {
        // SAFETY: mortal header bytes remain readable for the call.
        Some(unsafe { profile::mortal_state_root(&prepared.signing) }?)
    } else {
        None
    };
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    // SAFETY: `auth` and any proof nodes were separated and remain readable.
    let outcome = unsafe {
        verify_with_authority(
            prepared.signing.account_bytes(),
            state_root.as_ref(),
            parsed,
            &prepared.payload,
            auth,
            working,
        )
    };
    working.zeroize();
    outcome?;
    let target = InPlaceTarget {
        call: Slice { ptr: prepared.payload.call.as_ptr(), len: prepared.payload.call.len() },
        extension: Slice {
            ptr: prepared.payload.extension.as_ptr(),
            len: prepared.payload.extension.len(),
        },
        required: prepared.required,
        output,
        output_written: written,
    };
    let signer = AddressSigner {
        address_tag: prepared.raw_tag,
        address: Address::Raw(parsed.as_bytes()),
        signature_tag: prepared.signing.encoding().ed25519,
        signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
    };
    // SAFETY: verification ended; `output` is separated from workspaces, `written`, and `signer`.
    unsafe {
        profile::write_in_place_and_consume(prepared.signing, &target, prepared.separated, &signer)
    }
}
