//! Link-isolated ML-DSA-65 (rotating and fixed) terminal encoders for [`SigningTransaction`].
//!
//! Linking ML-DSA-65 retains zero Hashed v1 or Falcon verification code.

use bittensor_crypto::mldsa::VerifyScratch;
use bittensor_runtime::extrinsic::SigningScheme;

use crate::authorization::RotationMode;
use crate::authorization::mldsa::{self, MlDsaProfile, SignerAddressRef, VerifyError};
use crate::signing_transaction::authority::{self, PqAuthorityInput, PqResolveError};
use crate::signing_transaction::{InPlaceParts, ProfileEncodeError, SigningTransaction};

/// Verifies a rotating or fixed ML-DSA-65 authorization proof against `authority` and writes the
/// complete `MultiAddress::Raw` (`5,367 B` proof + `[0x4D; 64]` Ed25519 carrier) signed extrinsic
/// to `output`.
pub(crate) fn encode(
    transaction: &mut SigningTransaction<'_, '_>,
    proof: SignerAddressRef<'_>,
    authority: &PqAuthorityInput<'_, '_>,
    scratch: &mut VerifyScratch,
    output: &mut [u8],
) -> Result<usize, ProfileEncodeError<VerifyError>> {
    let raw_tag = transaction.prepare_raw_ordinary(
        mldsa::SIGNER_ADDRESS_BYTES,
        SigningScheme::Ed25519,
        output.len(),
    )?;
    verify_proof(transaction, proof, authority, scratch)?;
    transaction.write_carrier_ordinary(raw_tag, proof.as_bytes(), output)
}

/// Verifies a rotating or fixed ML-DSA-65 authorization proof against `authority` and writes the
/// complete `MultiAddress::Raw` signed extrinsic in place into `output`.
pub(crate) fn encode_in_place(
    transaction: &mut SigningTransaction<'_, '_>,
    proof: SignerAddressRef<'_>,
    authority: &PqAuthorityInput<'_, '_>,
    parts: &InPlaceParts<'_>,
    scratch_verify: &mut VerifyScratch,
    scratch_staging: &mut [u8],
    output: &mut [u8],
) -> Result<usize, ProfileEncodeError<VerifyError>> {
    let raw_tag = transaction.prepare_raw_in_place(
        mldsa::SIGNER_ADDRESS_BYTES,
        SigningScheme::Ed25519,
        parts,
        scratch_staging.len(),
        output,
    )?;
    verify_proof(transaction, proof, authority, scratch_verify)?;
    transaction.write_carrier_in_place(raw_tag, proof.as_bytes(), parts, scratch_staging, output)
}

/// Verifies `proof` over `transaction.payload()` against `authority` and `transaction.account`.
fn verify_proof(
    transaction: &SigningTransaction<'_, '_>,
    proof: SignerAddressRef<'_>,
    authority: &PqAuthorityInput<'_, '_>,
    scratch: &mut VerifyScratch,
) -> Result<(), ProfileEncodeError<VerifyError>> {
    let payload = transaction.payload();
    let header = proof.header();
    let mode = match header.profile() {
        MlDsaProfile::Fixed => RotationMode::Fixed,
        MlDsaProfile::Rotating => RotationMode::Rotating,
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
        Some(trusted) => mldsa::verify_authorization(proof, &payload, &trusted, scratch)
            .map_err(ProfileEncodeError::InvalidVerification),
        None => {
            if *header.account() != transaction.account {
                return Err(ProfileEncodeError::InvalidVerification(VerifyError::AccountMismatch));
            }
            mldsa::verify_proof(proof, &payload, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
    }
}
