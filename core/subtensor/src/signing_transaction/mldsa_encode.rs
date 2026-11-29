//! Link-isolated ML-DSA-65 (rotating and fixed) terminal encoders for [`SigningTransaction`].
//!
//! Linking ML-DSA-65 retains zero Hashed v1 or Falcon verification code.

use crypto::mldsa::VerifyScratch;
use runtime::extrinsic::SigningScheme;
use runtime::extrinsic::signed::{Address, AddressSigner, MultiSignature};

use crate::authorization;
use crate::authorization::mldsa::{self, MlDsaProfile, SignerAddressRef, VerifyError};
use crate::authorization::pq_descriptor::PqAuthority;
use crate::signing_transaction::authority::{self, AuthorityError, PqAuthorityInput};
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
    let signer = AddressSigner {
        address_tag: raw_tag,
        address: Address::Raw(proof.as_bytes()),
        signature_tag: transaction.encoding.ed25519,
        signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
    };
    transaction.write_raw_ordinary(&signer, output)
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
    let signer = AddressSigner {
        address_tag: raw_tag,
        address: Address::Raw(proof.as_bytes()),
        signature_tag: transaction.encoding.ed25519,
        signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
    };
    transaction.write_raw_in_place(&signer, parts, scratch_staging, output)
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
    match *authority {
        PqAuthorityInput::StatelessFixed => {
            if header.profile() != MlDsaProfile::Fixed {
                return Err(ProfileEncodeError::InvalidAuthority(
                    AuthorityError::UnsupportedProfile,
                ));
            }
            if *header.account() != transaction.account {
                return Err(ProfileEncodeError::InvalidVerification(VerifyError::AccountMismatch));
            }
            mldsa::verify_proof(proof, &payload, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        PqAuthorityInput::Trusted(trusted) => {
            if trusted.descriptor.account_id() != transaction.account {
                return Err(ProfileEncodeError::InvalidAuthority(AuthorityError::AccountMismatch));
            }
            mldsa::verify_authorization(proof, &payload, trusted, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        PqAuthorityInput::StorageProof(nodes) => {
            let state_root = transaction
                .state_root()
                .ok_or(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingMortalHeader))?;
            let stored =
                authority::verify_pq_account_proof(&state_root, &transaction.account, nodes)
                    .map_err(ProfileEncodeError::InvalidAuthority)?;
            verify_stored(transaction, proof, stored.as_ref(), scratch)
        }
        PqAuthorityInput::IndexedProof(nodes) => {
            let state_root = transaction
                .state_root()
                .ok_or(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingMortalHeader))?;
            let stored =
                authority::verify_pq_account_proof(&state_root, &transaction.account, nodes)
                    .map_err(ProfileEncodeError::InvalidAuthority)?;
            verify_stored(transaction, proof, stored.as_ref(), scratch)
        }
    }
}

/// Verifies `proof` against an optional rotating record retrieved from
/// `HashedAccounts::MlDsaAccounts`.
fn verify_stored(
    transaction: &SigningTransaction<'_, '_>,
    proof: SignerAddressRef<'_>,
    stored: Option<&PqAuthority>,
    scratch: &mut VerifyScratch,
) -> Result<(), ProfileEncodeError<VerifyError>> {
    let payload = transaction.payload();
    let header = proof.header();
    match (header.profile(), stored) {
        (MlDsaProfile::Rotating, Some(resolved)) => {
            mldsa::verify_authorization(proof, &payload, resolved, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        (MlDsaProfile::Rotating, None) => {
            Err(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingAccount))
        }
        (MlDsaProfile::Fixed, None) => {
            if *header.account() != transaction.account {
                return Err(ProfileEncodeError::InvalidVerification(VerifyError::AccountMismatch));
            }
            mldsa::verify_proof(proof, &payload, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        (MlDsaProfile::Fixed, Some(_)) => {
            Err(ProfileEncodeError::InvalidVerification(VerifyError::ProfileMismatch))
        }
    }
}
