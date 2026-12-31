//! Link-isolated Falcon-512 and Falcon-1024 terminal encoders for retained [`SigningTransaction`]
//! handles.
//!
//! Falcon-512 and Falcon-1024 are strictly separate so linking one retains zero code from the
//! other, ML-DSA-65, or Hashed v1.

use core::ptr::NonNull;

use bittensor_crypto::falcon::{VerifyScratch512, VerifyScratch1024};
use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::message::Payload;
use bittensor_runtime::signed::{Address, AddressSigner, MultiSignature};
use bittensor_subtensor::authorization;
use bittensor_subtensor::authorization::falcon::{
    self, Falcon512Mode, Falcon1024Mode, SignerAddress512Ref, SignerAddress1024Ref,
};
use bittensor_subtensor::signing_transaction::authority;
use zeroize::Zeroize as _;

use crate::admission;
use crate::range::Extent;
use crate::slice::{self, MutSlice, Scratch, Slice};
use crate::status::Status;
use crate::subtensor::authorization::{Falcon512SignerAddress, Falcon1024SignerAddress};
use crate::subtensor::signing_transaction::profile::{
    self, InPlaceTarget, RawEncodeSpec, SigningPqAuthority,
};
use crate::subtensor::signing_transaction::{AdmittedSigning, SigningTransaction};

/// Verifies a Falcon-512 proof and writes the `MultiAddress::Raw` signed extrinsic in place.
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
pub unsafe extern "C" fn bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode(
    transaction: Option<NonNull<SigningTransaction>>,
    signer_address: Option<NonNull<Falcon512SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    scratch: Scratch,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode_512(transaction, signer_address, authority, scratch, output, output_written)
    })
}

/// Verifies a Falcon-1024 proof and writes the `MultiAddress::Raw` signed extrinsic in place.
///
/// Verifies `*signer_address` against `*authority` using `scratch`, writes the extrinsic carrying
/// the `[0x4D; 64]` Ed25519 carrier in place into `output`, and consumes `transaction`.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_signing_transaction_signed_extrinsic_falcon1024_in_place_encode(
    transaction: Option<NonNull<SigningTransaction>>,
    signer_address: Option<NonNull<Falcon1024SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    scratch: Scratch,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode_1024(transaction, signer_address, authority, scratch, output, output_written)
    })
}

/// Verifies a Falcon-512 `parsed` proof against `auth` and `signing`'s account and payload.
///
/// # Safety
///
/// Any `proof_nodes` carried by `auth` and the mortal header bound to `signing` are readable.
unsafe fn verify_512_with_authority(
    signing: &AdmittedSigning,
    parsed: SignerAddress512Ref<'_>,
    payload: &Payload<'_>,
    auth: &SigningPqAuthority,
    working: &mut VerifyScratch512,
) -> Result<(), Status> {
    let account = signing.account_bytes();
    let header = parsed.header();
    match auth.kind {
        profile::SIGNING_AUTHORITY_STATELESS_FIXED => {
            if header.mode() != Falcon512Mode::Fixed {
                return Err(Status::InvalidArgument);
            }
            if header.account() != account {
                return Err(Status::CryptoVerificationFailed);
            }
            falcon::verify_512_proof(parsed, payload, working)
                .map_err(crate::subtensor::authorization::falcon::verify_status)
        }
        profile::SIGNING_AUTHORITY_TRUSTED => {
            let resolved = crate::subtensor::authorization::decode_pq_authority(&auth.trusted)?;
            if resolved.descriptor.account_id() != *account {
                return Err(Status::CryptoVerificationFailed);
            }
            falcon::verify_512_authorization(parsed, payload, &resolved, working)
                .map_err(crate::subtensor::authorization::falcon::verify_status)
        }
        profile::SIGNING_AUTHORITY_STORAGE_PROOF => {
            // SAFETY: mortal header bytes remain readable for the call.
            let state_root = unsafe { profile::mortal_state_root(signing) }?;
            // SAFETY: `proof_nodes` were separated and remain readable for the call.
            let nodes = unsafe { profile::lent_nodes(auth.proof_nodes) }?;
            let stored = authority::verify_pq_account_proof(&state_root, account, &nodes)
                .map_err(profile::authority_status)?;
            match (header.mode(), stored.as_ref()) {
                (Falcon512Mode::Rotating, Some(resolved)) => {
                    falcon::verify_512_authorization(parsed, payload, resolved, working)
                        .map_err(crate::subtensor::authorization::falcon::verify_status)
                }
                (Falcon512Mode::Rotating, None) => Err(Status::MetadataStorageAbsent),
                (Falcon512Mode::Fixed, None) => {
                    if header.account() != account {
                        return Err(Status::CryptoVerificationFailed);
                    }
                    falcon::verify_512_proof(parsed, payload, working)
                        .map_err(crate::subtensor::authorization::falcon::verify_status)
                }
                (Falcon512Mode::Fixed, Some(_)) => Err(Status::CryptoVerificationFailed),
            }
        }
        _ => Err(Status::InvalidArgument),
    }
}

/// Verifies a Falcon-1024 `parsed` proof against `auth` and `signing`'s account and payload.
///
/// # Safety
///
/// Any `proof_nodes` carried by `auth` and the mortal header bound to `signing` are readable.
unsafe fn verify_1024_with_authority(
    signing: &AdmittedSigning,
    parsed: SignerAddress1024Ref<'_>,
    payload: &Payload<'_>,
    auth: &SigningPqAuthority,
    working: &mut VerifyScratch1024,
) -> Result<(), Status> {
    let account = signing.account_bytes();
    let header = parsed.header();
    match auth.kind {
        profile::SIGNING_AUTHORITY_STATELESS_FIXED => {
            if header.mode() != Falcon1024Mode::Fixed {
                return Err(Status::InvalidArgument);
            }
            if header.account() != account {
                return Err(Status::CryptoVerificationFailed);
            }
            falcon::verify_1024_proof(parsed, payload, working)
                .map_err(crate::subtensor::authorization::falcon::verify_status)
        }
        profile::SIGNING_AUTHORITY_TRUSTED => {
            let resolved = crate::subtensor::authorization::decode_pq_authority(&auth.trusted)?;
            if resolved.descriptor.account_id() != *account {
                return Err(Status::CryptoVerificationFailed);
            }
            falcon::verify_1024_authorization(parsed, payload, &resolved, working)
                .map_err(crate::subtensor::authorization::falcon::verify_status)
        }
        profile::SIGNING_AUTHORITY_STORAGE_PROOF => {
            // SAFETY: mortal header bytes remain readable for the call.
            let state_root = unsafe { profile::mortal_state_root(signing) }?;
            // SAFETY: `proof_nodes` were separated and remain readable for the call.
            let nodes = unsafe { profile::lent_nodes(auth.proof_nodes) }?;
            let stored = authority::verify_pq_account_proof(&state_root, account, &nodes)
                .map_err(profile::authority_status)?;
            match (header.mode(), stored.as_ref()) {
                (Falcon1024Mode::Rotating, Some(resolved)) => {
                    falcon::verify_1024_authorization(parsed, payload, resolved, working)
                        .map_err(crate::subtensor::authorization::falcon::verify_status)
                }
                (Falcon1024Mode::Rotating, None) => Err(Status::MetadataStorageAbsent),
                (Falcon1024Mode::Fixed, None) => {
                    if header.account() != account {
                        return Err(Status::CryptoVerificationFailed);
                    }
                    falcon::verify_1024_proof(parsed, payload, working)
                        .map_err(crate::subtensor::authorization::falcon::verify_status)
                }
                (Falcon1024Mode::Fixed, Some(_)) => Err(Status::CryptoVerificationFailed),
            }
        }
        _ => Err(Status::InvalidArgument),
    }
}

/// [`bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode`].
unsafe fn encode_512(
    transaction: Option<NonNull<SigningTransaction>>,
    signer_address: Option<NonNull<Falcon512SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    scratch: Scratch,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let authority_ptr = slice::aligned(authority).map_err(Status::pointer)?;
    let written = admission::admitted(output_written)?;
    let mut working = crate::crypto::falcon::admit_verify_512_scratch(scratch)?;
    let non_in_place = [scratch.extent(), Extent::pointee(Some(written))];
    let all_writable = [output.extent(), non_in_place[0], non_in_place[1]];
    let borrowed = [Extent::pointee(Some(signer_address)), Extent::pointee(Some(authority_ptr))];
    let separated = admission::separate_slices(&all_writable, &borrowed)?;
    // SAFETY: `authority_ptr` is admitted aligned and separated from writable buffers.
    let auth = unsafe { authority_ptr.as_ref() };
    let nodes = if auth.kind == profile::SIGNING_AUTHORITY_STORAGE_PROOF {
        Some(auth.proof_nodes)
    } else {
        None
    };
    let spec = RawEncodeSpec {
        proof_nodes: nodes,
        proof_len: falcon::SIGNER_ADDRESS_BYTES_512,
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
    let Falcon512SignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    let parsed = SignerAddress512Ref::parse(addr_bytes)
        .map_err(crate::subtensor::authorization::falcon::parse_status)?;
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    // SAFETY: `auth` and any proof nodes were separated and remain readable.
    let outcome = unsafe {
        verify_512_with_authority(&prepared.signing, parsed, &prepared.payload, auth, working)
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

/// [`bt_subtensor_signing_transaction_signed_extrinsic_falcon1024_in_place_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_signed_extrinsic_falcon1024_in_place_encode`].
unsafe fn encode_1024(
    transaction: Option<NonNull<SigningTransaction>>,
    signer_address: Option<NonNull<Falcon1024SignerAddress>>,
    authority: Option<NonNull<SigningPqAuthority>>,
    scratch: Scratch,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let authority_ptr = slice::aligned(authority).map_err(Status::pointer)?;
    let written = admission::admitted(output_written)?;
    let mut working = crate::crypto::falcon::admit_verify_1024_scratch(scratch)?;
    let non_in_place = [scratch.extent(), Extent::pointee(Some(written))];
    let all_writable = [output.extent(), non_in_place[0], non_in_place[1]];
    let borrowed = [Extent::pointee(Some(signer_address)), Extent::pointee(Some(authority_ptr))];
    let separated = admission::separate_slices(&all_writable, &borrowed)?;
    // SAFETY: `authority_ptr` is admitted aligned and separated from writable buffers.
    let auth = unsafe { authority_ptr.as_ref() };
    let nodes = if auth.kind == profile::SIGNING_AUTHORITY_STORAGE_PROOF {
        Some(auth.proof_nodes)
    } else {
        None
    };
    let spec = RawEncodeSpec {
        proof_nodes: nodes,
        proof_len: falcon::SIGNER_ADDRESS_BYTES_1024,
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
    let Falcon1024SignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    let parsed = SignerAddress1024Ref::parse(addr_bytes)
        .map_err(crate::subtensor::authorization::falcon::parse_status)?;
    // SAFETY: `working` is admitted aligned and separated; zeroing initializes caller scratch.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    // SAFETY: `auth` and any proof nodes were separated and remain readable.
    let outcome = unsafe {
        verify_1024_with_authority(&prepared.signing, parsed, &prepared.payload, auth, working)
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
