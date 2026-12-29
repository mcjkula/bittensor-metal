//! Link-isolated Hashed v1 (`sr25519` and `Ed25519`) terminal encoders for [`SigningTransaction`].
//!
//! Each scheme has its own concrete entry points so linking Hashed v1 `sr25519` retains zero
//! `Ed25519` or post-quantum code, and linking Hashed v1 `Ed25519` retains zero `sr25519` or
//! post-quantum code.

use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::signed::{Address, AddressSigner, MultiSignature};

use crate::authorization::hashed::{self, SignerAddressRef, VerifyError};
use crate::signing_transaction::authority::{self, HashedAuthority};
use crate::signing_transaction::{InPlaceParts, ProfileEncodeError, SigningTransaction};

/// Verifies a Hashed v1 `sr25519` authorization proof against `authority` and writes the complete
/// `MultiAddress::Raw` signed extrinsic to `output`.
pub(crate) fn encode_sr25519(
    transaction: &mut SigningTransaction<'_, '_>,
    signer_address: SignerAddressRef<'_>,
    signature: &[u8; hashed::SIGNATURE_BYTES],
    authority: &HashedAuthority<'_, '_>,
    output: &mut [u8],
) -> Result<usize, ProfileEncodeError<VerifyError>> {
    let raw_tag = transaction.prepare_raw_ordinary(
        hashed::SIGNER_ADDRESS_BYTES,
        SigningScheme::Sr25519,
        output.len(),
    )?;
    let resolved =
        authority::resolve_hashed(authority, &transaction.account, transaction.state_root_ref())
            .map_err(ProfileEncodeError::InvalidAuthority)?;
    let payload = transaction.payload();
    let _: [u8; hashed::COMMITMENT_BYTES] =
        hashed::verify_sr25519_signer_address(signer_address, signature, &payload, &resolved)
            .map_err(ProfileEncodeError::InvalidVerification)?;
    let signer = AddressSigner {
        address_tag: raw_tag,
        address: Address::Raw(signer_address.as_bytes()),
        signature_tag: transaction.encoding.sr25519,
        signature: MultiSignature::Sr25519(signature),
    };
    transaction.write_raw_ordinary(&signer, output)
}

/// Verifies a Hashed v1 `sr25519` authorization proof against `authority` and writes the complete
/// `MultiAddress::Raw` signed extrinsic in place into `output`.
pub(crate) fn encode_sr25519_in_place(
    transaction: &mut SigningTransaction<'_, '_>,
    signer_address: SignerAddressRef<'_>,
    signature: &[u8; hashed::SIGNATURE_BYTES],
    authority: &HashedAuthority<'_, '_>,
    parts: &InPlaceParts<'_>,
    scratch_staging: &mut [u8],
    output: &mut [u8],
) -> Result<usize, ProfileEncodeError<VerifyError>> {
    let raw_tag = transaction.prepare_raw_in_place(
        hashed::SIGNER_ADDRESS_BYTES,
        SigningScheme::Sr25519,
        parts,
        scratch_staging.len(),
        output,
    )?;
    let resolved =
        authority::resolve_hashed(authority, &transaction.account, transaction.state_root_ref())
            .map_err(ProfileEncodeError::InvalidAuthority)?;
    let payload = transaction.payload();
    let _: [u8; hashed::COMMITMENT_BYTES] =
        hashed::verify_sr25519_signer_address(signer_address, signature, &payload, &resolved)
            .map_err(ProfileEncodeError::InvalidVerification)?;
    let signer = AddressSigner {
        address_tag: raw_tag,
        address: Address::Raw(signer_address.as_bytes()),
        signature_tag: transaction.encoding.sr25519,
        signature: MultiSignature::Sr25519(signature),
    };
    transaction.write_raw_in_place(&signer, parts, scratch_staging, output)
}

/// Verifies a Hashed v1 `Ed25519` authorization proof against `authority` and writes the complete
/// `MultiAddress::Raw` signed extrinsic to `output`.
pub(crate) fn encode_ed25519(
    transaction: &mut SigningTransaction<'_, '_>,
    signer_address: SignerAddressRef<'_>,
    signature: &[u8; hashed::SIGNATURE_BYTES],
    authority: &HashedAuthority<'_, '_>,
    output: &mut [u8],
) -> Result<usize, ProfileEncodeError<VerifyError>> {
    let raw_tag = transaction.prepare_raw_ordinary(
        hashed::SIGNER_ADDRESS_BYTES,
        SigningScheme::Ed25519,
        output.len(),
    )?;
    let resolved =
        authority::resolve_hashed(authority, &transaction.account, transaction.state_root_ref())
            .map_err(ProfileEncodeError::InvalidAuthority)?;
    let payload = transaction.payload();
    let _: [u8; hashed::COMMITMENT_BYTES] =
        hashed::verify_ed25519_signer_address(signer_address, signature, &payload, &resolved)
            .map_err(ProfileEncodeError::InvalidVerification)?;
    let signer = AddressSigner {
        address_tag: raw_tag,
        address: Address::Raw(signer_address.as_bytes()),
        signature_tag: transaction.encoding.ed25519,
        signature: MultiSignature::Ed25519(signature),
    };
    transaction.write_raw_ordinary(&signer, output)
}

/// Verifies a Hashed v1 `Ed25519` authorization proof against `authority` and writes the complete
/// `MultiAddress::Raw` signed extrinsic in place into `output`.
pub(crate) fn encode_ed25519_in_place(
    transaction: &mut SigningTransaction<'_, '_>,
    signer_address: SignerAddressRef<'_>,
    signature: &[u8; hashed::SIGNATURE_BYTES],
    authority: &HashedAuthority<'_, '_>,
    parts: &InPlaceParts<'_>,
    scratch_staging: &mut [u8],
    output: &mut [u8],
) -> Result<usize, ProfileEncodeError<VerifyError>> {
    let raw_tag = transaction.prepare_raw_in_place(
        hashed::SIGNER_ADDRESS_BYTES,
        SigningScheme::Ed25519,
        parts,
        scratch_staging.len(),
        output,
    )?;
    let resolved =
        authority::resolve_hashed(authority, &transaction.account, transaction.state_root_ref())
            .map_err(ProfileEncodeError::InvalidAuthority)?;
    let payload = transaction.payload();
    let _: [u8; hashed::COMMITMENT_BYTES] =
        hashed::verify_ed25519_signer_address(signer_address, signature, &payload, &resolved)
            .map_err(ProfileEncodeError::InvalidVerification)?;
    let signer = AddressSigner {
        address_tag: raw_tag,
        address: Address::Raw(signer_address.as_bytes()),
        signature_tag: transaction.encoding.ed25519,
        signature: MultiSignature::Ed25519(signature),
    };
    transaction.write_raw_in_place(&signer, parts, scratch_staging, output)
}
