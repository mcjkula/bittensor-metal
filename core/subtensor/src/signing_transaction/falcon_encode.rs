//! Link-isolated Falcon-512 and Falcon-1024 (rotating and fixed) terminal encoders for
//! [`SigningTransaction`].
//!
//! Falcon-512 and Falcon-1024 are distinct concrete functions so linking Falcon-512 retains zero
//! Falcon-1024, ML-DSA-65, or Hashed v1 code (and vice versa).

use bittensor_crypto::falcon::{VerifyScratch512, VerifyScratch1024};
use bittensor_runtime::extrinsic::SigningScheme;

use crate::authorization::RotationMode;
use crate::authorization::falcon::{
    self, Falcon512Mode, Falcon1024Mode, SignerAddress512Ref, SignerAddress1024Ref, VerifyError,
};
use crate::signing_transaction::authority::{self, PqAuthorityInput, PqResolveError};
use crate::signing_transaction::{InPlaceParts, ProfileEncodeError, SigningTransaction};

/// Verifies a rotating or fixed Falcon-512 authorization proof against `authority` and writes the
/// complete `MultiAddress::Raw` (`1,669 B` proof + `[0x4D; 64]` Ed25519 carrier) signed extrinsic
/// to `output`.
pub(crate) fn encode_512(
    transaction: &mut SigningTransaction<'_, '_>,
    proof: SignerAddress512Ref<'_>,
    authority: &PqAuthorityInput<'_, '_>,
    scratch: &mut VerifyScratch512,
    output: &mut [u8],
) -> Result<usize, ProfileEncodeError<VerifyError>> {
    let raw_tag = transaction.prepare_raw_ordinary(
        falcon::SIGNER_ADDRESS_BYTES_512,
        SigningScheme::Ed25519,
        output.len(),
    )?;
    verify_512_proof(transaction, proof, authority, scratch)?;
    transaction.write_carrier_ordinary(raw_tag, proof.as_bytes(), output)
}

/// Verifies a rotating or fixed Falcon-512 authorization proof against `authority` and writes the
/// complete `MultiAddress::Raw` signed extrinsic in place into `output`.
pub(crate) fn encode_512_in_place(
    transaction: &mut SigningTransaction<'_, '_>,
    proof: SignerAddress512Ref<'_>,
    authority: &PqAuthorityInput<'_, '_>,
    parts: &InPlaceParts<'_>,
    scratch_verify: &mut VerifyScratch512,
    scratch_staging: &mut [u8],
    output: &mut [u8],
) -> Result<usize, ProfileEncodeError<VerifyError>> {
    let raw_tag = transaction.prepare_raw_in_place(
        falcon::SIGNER_ADDRESS_BYTES_512,
        SigningScheme::Ed25519,
        parts,
        scratch_staging.len(),
        output,
    )?;
    verify_512_proof(transaction, proof, authority, scratch_verify)?;
    transaction.write_carrier_in_place(raw_tag, proof.as_bytes(), parts, scratch_staging, output)
}

/// Verifies a rotating or fixed Falcon-1024 authorization proof against `authority` and writes
/// the complete `MultiAddress::Raw` (`3,179 B` proof + `[0x4D; 64]` Ed25519 carrier) signed
/// extrinsic to `output`.
pub(crate) fn encode_1024(
    transaction: &mut SigningTransaction<'_, '_>,
    proof: SignerAddress1024Ref<'_>,
    authority: &PqAuthorityInput<'_, '_>,
    scratch: &mut VerifyScratch1024,
    output: &mut [u8],
) -> Result<usize, ProfileEncodeError<VerifyError>> {
    let raw_tag = transaction.prepare_raw_ordinary(
        falcon::SIGNER_ADDRESS_BYTES_1024,
        SigningScheme::Ed25519,
        output.len(),
    )?;
    verify_1024_proof(transaction, proof, authority, scratch)?;
    transaction.write_carrier_ordinary(raw_tag, proof.as_bytes(), output)
}

/// Verifies a rotating or fixed Falcon-1024 authorization proof against `authority` and writes
/// the complete `MultiAddress::Raw` signed extrinsic in place into `output`.
pub(crate) fn encode_1024_in_place(
    transaction: &mut SigningTransaction<'_, '_>,
    proof: SignerAddress1024Ref<'_>,
    authority: &PqAuthorityInput<'_, '_>,
    parts: &InPlaceParts<'_>,
    scratch_verify: &mut VerifyScratch1024,
    scratch_staging: &mut [u8],
    output: &mut [u8],
) -> Result<usize, ProfileEncodeError<VerifyError>> {
    let raw_tag = transaction.prepare_raw_in_place(
        falcon::SIGNER_ADDRESS_BYTES_1024,
        SigningScheme::Ed25519,
        parts,
        scratch_staging.len(),
        output,
    )?;
    verify_1024_proof(transaction, proof, authority, scratch_verify)?;
    transaction.write_carrier_in_place(raw_tag, proof.as_bytes(), parts, scratch_staging, output)
}

/// Verifies a Falcon-512 `proof` over `transaction.payload()` against `authority` and
/// `transaction.account`.
fn verify_512_proof(
    transaction: &SigningTransaction<'_, '_>,
    proof: SignerAddress512Ref<'_>,
    authority: &PqAuthorityInput<'_, '_>,
    scratch: &mut VerifyScratch512,
) -> Result<(), ProfileEncodeError<VerifyError>> {
    let payload = transaction.payload();
    let header = proof.header();
    let mode = match header.mode() {
        Falcon512Mode::Fixed => RotationMode::Fixed,
        Falcon512Mode::Rotating => RotationMode::Rotating,
    };
    let resolved =
        authority::resolve_pq(authority, mode, &transaction.account, transaction.state_root_ref())
            .map_err(|failure| match failure {
                PqResolveError::Authority(error) => ProfileEncodeError::InvalidAuthority(error),
                PqResolveError::ProfileMismatch => {
                    ProfileEncodeError::InvalidVerification(VerifyError::ProfileMismatch)
                }
            })?;
    match resolved {
        Some(trusted) => falcon::verify_512_authorization(proof, &payload, &trusted, scratch)
            .map_err(ProfileEncodeError::InvalidVerification),
        None => {
            if *header.account() != transaction.account {
                return Err(ProfileEncodeError::InvalidVerification(VerifyError::AccountMismatch));
            }
            falcon::verify_512_proof(proof, &payload, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
    }
}

/// Verifies a Falcon-1024 `proof` over `transaction.payload()` against `authority` and
/// `transaction.account`.
fn verify_1024_proof(
    transaction: &SigningTransaction<'_, '_>,
    proof: SignerAddress1024Ref<'_>,
    authority: &PqAuthorityInput<'_, '_>,
    scratch: &mut VerifyScratch1024,
) -> Result<(), ProfileEncodeError<VerifyError>> {
    let payload = transaction.payload();
    let header = proof.header();
    let mode = match header.mode() {
        Falcon1024Mode::Fixed => RotationMode::Fixed,
        Falcon1024Mode::Rotating => RotationMode::Rotating,
    };
    let resolved =
        authority::resolve_pq(authority, mode, &transaction.account, transaction.state_root_ref())
            .map_err(|failure| match failure {
                PqResolveError::Authority(error) => ProfileEncodeError::InvalidAuthority(error),
                PqResolveError::ProfileMismatch => {
                    ProfileEncodeError::InvalidVerification(VerifyError::ProfileMismatch)
                }
            })?;
    match resolved {
        Some(trusted) => falcon::verify_1024_authorization(proof, &payload, &trusted, scratch)
            .map_err(ProfileEncodeError::InvalidVerification),
        None => {
            if *header.account() != transaction.account {
                return Err(ProfileEncodeError::InvalidVerification(VerifyError::AccountMismatch));
            }
            falcon::verify_1024_proof(proof, &payload, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
    }
}
