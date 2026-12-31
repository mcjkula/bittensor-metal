//! Link-isolated Hashed v1 (`sr25519` and `Ed25519`) terminal encoders for retained
//! [`SigningTransaction`] handles.
//!
//! Retains zero post-quantum cryptographic code.

use core::ptr::NonNull;

use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::signed::{Address, AddressSigner, MultiSignature};
use bittensor_subtensor::authorization::hashed::{self, Authority, SignerAddressRef};
use bittensor_subtensor::signing_transaction::authority;

use crate::admission;
use crate::crypto::ed25519::Ed25519Signature;
use crate::crypto::sr25519::Sr25519Signature;
use crate::range::Extent;
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;
use crate::subtensor::authorization::HashedSignerAddress;
use crate::subtensor::signing_transaction::profile::{
    self, InPlaceTarget, RawEncodeSpec, SigningHashedAuthority,
};
use crate::subtensor::signing_transaction::{AdmittedSigning, SigningTransaction};

/// Verifies a Hashed v1 `sr25519` `*signer_address` and `*signature` against `*authority`,
/// writes the `MultiAddress::Raw` signed extrinsic in place into `output`, and consumes
/// `transaction`.
///
/// `output` may overlap consumed `call`, `extension`, `implicit`, `header`, and preimage inputs,
/// but must not overlap either retained workspace, `signer_address`, `signature`, `authority`,
/// `proof_nodes`, or `output_written`.
///
/// # Safety
///
/// `transaction` addresses an available signing transaction; `signer_address`, `signature`, and
/// `authority` (aligned) are readable along with any proof nodes; `output` and `output_written`
/// are writable and separated as documented above.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode(
    transaction: Option<NonNull<SigningTransaction>>,
    signer_address: Option<NonNull<HashedSignerAddress>>,
    signature: Option<NonNull<Sr25519Signature>>,
    authority: Option<NonNull<SigningHashedAuthority>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode_sr25519(transaction, signer_address, signature, authority, output, output_written)
    })
}

/// Verifies a Hashed v1 `Ed25519` `*signer_address` and `*signature` against `*authority`,
/// writes the `MultiAddress::Raw` signed extrinsic in place into `output`, and consumes
/// `transaction`.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode(
    transaction: Option<NonNull<SigningTransaction>>,
    signer_address: Option<NonNull<HashedSignerAddress>>,
    signature: Option<NonNull<Ed25519Signature>>,
    authority: Option<NonNull<SigningHashedAuthority>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode_ed25519(transaction, signer_address, signature, authority, output, output_written)
    })
}

/// Resolves a caller-supplied [`SigningHashedAuthority`] bound to `signing.account_bytes()`.
///
/// # Safety
///
/// `authority` is validated and any `proof_nodes` it carries are separated and readable.
unsafe fn resolve_authority(
    signing: &AdmittedSigning,
    authority: &SigningHashedAuthority,
) -> Result<Authority, Status> {
    let account = signing.account_bytes();
    match authority.kind {
        profile::SIGNING_AUTHORITY_TRUSTED => {
            let resolved =
                crate::subtensor::authorization::hashed::decode_authority(&authority.trusted)?;
            if resolved.descriptor.account_id() != *account {
                return Err(Status::CryptoVerificationFailed);
            }
            Ok(resolved)
        }
        profile::SIGNING_AUTHORITY_STORAGE_PROOF => {
            // SAFETY: mortal header bytes remain readable for the call.
            let state_root = unsafe { profile::mortal_state_root(signing) }?;
            // SAFETY: `proof_nodes` were separated and remain readable for the call.
            let nodes = unsafe { profile::lent_nodes(authority.proof_nodes) }?;
            authority::verify_hashed_account_proof(&state_root, account, &nodes)
                .map_err(profile::authority_status)
        }
        _ => Err(Status::InvalidArgument),
    }
}

/// [`bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode`].
unsafe fn encode_sr25519(
    transaction: Option<NonNull<SigningTransaction>>,
    signer_address: Option<NonNull<HashedSignerAddress>>,
    signature: Option<NonNull<Sr25519Signature>>,
    authority: Option<NonNull<SigningHashedAuthority>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let signature = admission::admitted(signature)?;
    let authority_ptr = slice::aligned(authority).map_err(Status::pointer)?;
    let written = admission::admitted(output_written)?;
    let written_extent = Extent::pointee(Some(written));
    let all_writable = [output.extent(), written_extent];
    let borrowed = [
        Extent::pointee(Some(signer_address)),
        Extent::pointee(Some(signature)),
        Extent::pointee(Some(authority_ptr)),
    ];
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
        proof_len: hashed::SIGNER_ADDRESS_BYTES,
        scheme: SigningScheme::Sr25519,
        output,
        output_written: written,
    };
    // SAFETY: `transaction` is admitted and all writable/borrowed buffers are checked.
    let prepared = unsafe {
        profile::prepare_raw_in_place(
            transaction,
            &all_writable,
            &[written_extent],
            &borrowed,
            separated,
            &spec,
        )
    }?;
    // SAFETY: `auth` and any proof nodes were separated and remain readable.
    let resolved = unsafe { resolve_authority(&prepared.signing, auth) }?;
    // SAFETY: `signer_address` and `signature` are admitted and separated; alignment is 1.
    let HashedSignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    // SAFETY: as above.
    let Sr25519Signature { bytes: sig_bytes } = unsafe { signature.as_ref() };
    let parsed = SignerAddressRef::parse(addr_bytes)
        .map_err(crate::subtensor::authorization::hashed::parse_status)?;
    let _: [u8; hashed::COMMITMENT_BYTES] =
        hashed::verify_sr25519_signer_address(parsed, sig_bytes, &prepared.payload, &resolved)
            .map_err(crate::subtensor::authorization::hashed::verify_status)?;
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
        signature_tag: prepared.signing.encoding().sr25519,
        signature: MultiSignature::Sr25519(sig_bytes),
    };
    // SAFETY: verification ended; `output` is separated from workspaces, `written`, and `signer`.
    unsafe {
        profile::write_in_place_and_consume(prepared.signing, &target, prepared.separated, &signer)
    }
}

/// [`bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode`].
unsafe fn encode_ed25519(
    transaction: Option<NonNull<SigningTransaction>>,
    signer_address: Option<NonNull<HashedSignerAddress>>,
    signature: Option<NonNull<Ed25519Signature>>,
    authority: Option<NonNull<SigningHashedAuthority>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let signer_address = admission::admitted(signer_address)?;
    let signature = admission::admitted(signature)?;
    let authority_ptr = slice::aligned(authority).map_err(Status::pointer)?;
    let written = admission::admitted(output_written)?;
    let written_extent = Extent::pointee(Some(written));
    let all_writable = [output.extent(), written_extent];
    let borrowed = [
        Extent::pointee(Some(signer_address)),
        Extent::pointee(Some(signature)),
        Extent::pointee(Some(authority_ptr)),
    ];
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
        proof_len: hashed::SIGNER_ADDRESS_BYTES,
        scheme: SigningScheme::Ed25519,
        output,
        output_written: written,
    };
    // SAFETY: `transaction` is admitted and all writable/borrowed buffers are checked.
    let prepared = unsafe {
        profile::prepare_raw_in_place(
            transaction,
            &all_writable,
            &[written_extent],
            &borrowed,
            separated,
            &spec,
        )
    }?;
    // SAFETY: `auth` and any proof nodes were separated and remain readable.
    let resolved = unsafe { resolve_authority(&prepared.signing, auth) }?;
    // SAFETY: `signer_address` and `signature` are admitted and separated; alignment is 1.
    let HashedSignerAddress { bytes: addr_bytes } = unsafe { signer_address.as_ref() };
    // SAFETY: as above.
    let Ed25519Signature { bytes: sig_bytes } = unsafe { signature.as_ref() };
    let parsed = SignerAddressRef::parse(addr_bytes)
        .map_err(crate::subtensor::authorization::hashed::parse_status)?;
    let _: [u8; hashed::COMMITMENT_BYTES] =
        hashed::verify_ed25519_signer_address(parsed, sig_bytes, &prepared.payload, &resolved)
            .map_err(crate::subtensor::authorization::hashed::verify_status)?;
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
        signature: MultiSignature::Ed25519(sig_bytes),
    };
    // SAFETY: verification ended; `output` is separated from workspaces, `written`, and `signer`.
    unsafe {
        profile::write_in_place_and_consume(prepared.signing, &target, prepared.separated, &signer)
    }
}
