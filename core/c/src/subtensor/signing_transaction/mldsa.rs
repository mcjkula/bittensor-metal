//! Link-isolated ML-DSA-65 terminal encoder for retained [`SigningTransaction`] handles.
//!
//! Retains zero Hashed v1 or Falcon cryptographic code.

use core::ptr::NonNull;

use bittensor_crypto::mldsa::VerifyScratch;
use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::message::Payload;
use bittensor_runtime::signed::{Address, AddressSigner, MultiSignature};
use bittensor_subtensor::authorization;
use bittensor_subtensor::authorization::mldsa::{self, MlDsaProfile, SignerAddressRef};
use bittensor_subtensor::signing_transaction::authority;
use zeroize::Zeroize as _;

use crate::admission;
use crate::range::Extent;
use crate::slice::{self, MutSlice, Scratch};
use crate::status::Status;
use crate::subtensor::authorization::MlDsa65SignerAddress;
use crate::subtensor::signing_transaction::profile::{self, RawEncodeSpec, SigningPqAuthority};
use crate::subtensor::signing_transaction::{AdmittedSigning, SigningTransaction};

/// Verifies an ML-DSA-65 proof and writes the `MultiAddress::Raw` signed extrinsic.
///
/// Verifies `*signer_address` against `*authority` using `scratch`, writes the extrinsic carrying
/// the `[0x4D; 64]` Ed25519 carrier into `output`, and consumes `transaction`.
///
/// # Safety
///
/// `transaction` addresses an available signing transaction; `signer_address` and `authority`
/// (aligned) are readable along with any proof nodes; `scratch`, `output`, and `output_written`
/// are writable and separated from every input and retained workspace.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_encode(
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

/// Verifies an ML-DSA-65 `parsed` proof against `auth` and `signing`'s account and payload.
///
/// # Safety
///
/// Any `proof_nodes` carried by `auth` and the mortal header bound to `signing` are readable.
unsafe fn verify_with_authority(
    signing: &AdmittedSigning,
    parsed: SignerAddressRef<'_>,
    payload: &Payload<'_>,
    auth: &SigningPqAuthority,
    working: &mut VerifyScratch,
) -> Result<(), Status> {
    let account = signing.account_bytes();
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
            // SAFETY: mortal header bytes remain readable for the call.
            let state_root = unsafe { profile::mortal_state_root(signing) }?;
            // SAFETY: `proof_nodes` were separated and remain readable for the call.
            let nodes = unsafe { profile::lent_nodes(auth.proof_nodes) }?;
            let stored = authority::verify_pq_account_proof(&state_root, account, &nodes)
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

/// [`bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_encode`].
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
    let writable = [scratch.extent(), output.extent(), Extent::pointee(Some(written))];
    let borrowed = [Extent::pointee(Some(signer_address)), Extent::pointee(Some(authority_ptr))];
    let separated = admission::separate_slices(&writable, &borrowed)?;
    // SAFETY: `authority_ptr` is admitted aligned and separated from writable buffers.
    let auth = unsafe { authority_ptr.as_ref() };
    let nodes = if auth.kind == profile::SIGNING_AUTHORITY_STORAGE_PROOF {
        Some(auth.proof_nodes)
    } else {
        None
    };
    let spec = RawEncodeSpec {
        proof_nodes: nodes,
        proof_len: mldsa::SIGNER_ADDRESS_BYTES,
        scheme: SigningScheme::Ed25519,
        output,
        output_written: written,
    };
    // SAFETY: `transaction` is admitted and all writable/borrowed buffers are checked.
    let prepared = unsafe { profile::prepare_raw(transaction, &writable, separated, &spec) }?;
    // SAFETY: `signer_address` is admitted and separated from writable buffers; alignment is 1.
    let MlDsa65SignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    let parsed = SignerAddressRef::parse(addr_bytes)
        .map_err(crate::subtensor::authorization::mldsa::parse_status)?;
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    // SAFETY: `auth` and any proof nodes were separated and remain readable.
    let outcome = unsafe {
        verify_with_authority(&prepared.signing, parsed, &prepared.payload, auth, working)
    };
    working.zeroize();
    outcome?;
    let signer = AddressSigner {
        address_tag: prepared.raw_tag,
        address: Address::Raw(parsed.as_bytes()),
        signature_tag: prepared.signing.encoding().ed25519,
        signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
    };
    // SAFETY: `output` and `written` are admitted and separated; signing transaction is consumed.
    unsafe { profile::write_and_consume(prepared, &signer, output, written) }
}
