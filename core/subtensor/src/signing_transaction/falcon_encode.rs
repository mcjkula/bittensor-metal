//! Link-isolated Falcon-512 and Falcon-1024 (rotating and fixed) terminal encoders for
//! [`SigningTransaction`].
//!
//! Falcon-512 and Falcon-1024 are distinct concrete functions so linking Falcon-512 retains zero
//! Falcon-1024, ML-DSA-65, or Hashed v1 code (and vice versa).

use crypto::falcon::{VerifyScratch512, VerifyScratch1024};
use runtime::extrinsic::SigningScheme;
use runtime::extrinsic::signed::{Address, AddressSigner, MultiSignature};

use crate::authorization;
use crate::authorization::falcon::{
    self, Falcon512Mode, Falcon1024Mode, SignerAddress512Ref, SignerAddress1024Ref, VerifyError,
};
use crate::authorization::pq_descriptor::PqAuthority;
use crate::signing_transaction::authority::{self, AuthorityError, PqAuthorityInput};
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
    let signer = AddressSigner {
        address_tag: raw_tag,
        address: Address::Raw(proof.as_bytes()),
        signature_tag: transaction.encoding.ed25519,
        signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
    };
    transaction.write_raw_ordinary(&signer, output)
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
    let signer = AddressSigner {
        address_tag: raw_tag,
        address: Address::Raw(proof.as_bytes()),
        signature_tag: transaction.encoding.ed25519,
        signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
    };
    transaction.write_raw_in_place(&signer, parts, scratch_staging, output)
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
    let signer = AddressSigner {
        address_tag: raw_tag,
        address: Address::Raw(proof.as_bytes()),
        signature_tag: transaction.encoding.ed25519,
        signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
    };
    transaction.write_raw_ordinary(&signer, output)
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
    let signer = AddressSigner {
        address_tag: raw_tag,
        address: Address::Raw(proof.as_bytes()),
        signature_tag: transaction.encoding.ed25519,
        signature: MultiSignature::Ed25519(&authorization::CARRIER_SIGNATURE),
    };
    transaction.write_raw_in_place(&signer, parts, scratch_staging, output)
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
    match *authority {
        PqAuthorityInput::StatelessFixed => {
            if header.mode() != Falcon512Mode::Fixed {
                return Err(ProfileEncodeError::InvalidAuthority(
                    AuthorityError::UnsupportedProfile,
                ));
            }
            if *header.account() != transaction.account {
                return Err(ProfileEncodeError::InvalidVerification(VerifyError::AccountMismatch));
            }
            falcon::verify_512_proof(proof, &payload, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        PqAuthorityInput::Trusted(trusted) => {
            if trusted.descriptor.account_id() != transaction.account {
                return Err(ProfileEncodeError::InvalidAuthority(AuthorityError::AccountMismatch));
            }
            falcon::verify_512_authorization(proof, &payload, trusted, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        PqAuthorityInput::StorageProof(nodes) => {
            let state_root = transaction
                .state_root()
                .ok_or(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingMortalHeader))?;
            let stored =
                authority::verify_pq_account_proof(&state_root, &transaction.account, nodes)
                    .map_err(ProfileEncodeError::InvalidAuthority)?;
            verify_512_stored(transaction, proof, stored.as_ref(), scratch)
        }
        PqAuthorityInput::IndexedProof(nodes) => {
            let state_root = transaction
                .state_root()
                .ok_or(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingMortalHeader))?;
            let stored =
                authority::verify_pq_account_proof(&state_root, &transaction.account, nodes)
                    .map_err(ProfileEncodeError::InvalidAuthority)?;
            verify_512_stored(transaction, proof, stored.as_ref(), scratch)
        }
    }
}

/// Verifies a Falcon-512 `proof` against an optional rotating record retrieved from
/// `HashedAccounts::MlDsaAccounts`.
fn verify_512_stored(
    transaction: &SigningTransaction<'_, '_>,
    proof: SignerAddress512Ref<'_>,
    stored: Option<&PqAuthority>,
    scratch: &mut VerifyScratch512,
) -> Result<(), ProfileEncodeError<VerifyError>> {
    let payload = transaction.payload();
    let header = proof.header();
    match (header.mode(), stored) {
        (Falcon512Mode::Rotating, Some(resolved)) => {
            falcon::verify_512_authorization(proof, &payload, resolved, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        (Falcon512Mode::Rotating, None) => {
            Err(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingAccount))
        }
        (Falcon512Mode::Fixed, None) => {
            if *header.account() != transaction.account {
                return Err(ProfileEncodeError::InvalidVerification(VerifyError::AccountMismatch));
            }
            falcon::verify_512_proof(proof, &payload, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        (Falcon512Mode::Fixed, Some(_)) => {
            Err(ProfileEncodeError::InvalidVerification(VerifyError::ProfileMismatch))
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
    match *authority {
        PqAuthorityInput::StatelessFixed => {
            if header.mode() != Falcon1024Mode::Fixed {
                return Err(ProfileEncodeError::InvalidAuthority(
                    AuthorityError::UnsupportedProfile,
                ));
            }
            if *header.account() != transaction.account {
                return Err(ProfileEncodeError::InvalidVerification(VerifyError::AccountMismatch));
            }
            falcon::verify_1024_proof(proof, &payload, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        PqAuthorityInput::Trusted(trusted) => {
            if trusted.descriptor.account_id() != transaction.account {
                return Err(ProfileEncodeError::InvalidAuthority(AuthorityError::AccountMismatch));
            }
            falcon::verify_1024_authorization(proof, &payload, trusted, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        PqAuthorityInput::StorageProof(nodes) => {
            let state_root = transaction
                .state_root()
                .ok_or(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingMortalHeader))?;
            let stored =
                authority::verify_pq_account_proof(&state_root, &transaction.account, nodes)
                    .map_err(ProfileEncodeError::InvalidAuthority)?;
            verify_1024_stored(transaction, proof, stored.as_ref(), scratch)
        }
        PqAuthorityInput::IndexedProof(nodes) => {
            let state_root = transaction
                .state_root()
                .ok_or(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingMortalHeader))?;
            let stored =
                authority::verify_pq_account_proof(&state_root, &transaction.account, nodes)
                    .map_err(ProfileEncodeError::InvalidAuthority)?;
            verify_1024_stored(transaction, proof, stored.as_ref(), scratch)
        }
    }
}

/// Verifies a Falcon-1024 `proof` against an optional rotating record retrieved from
/// `HashedAccounts::MlDsaAccounts`.
fn verify_1024_stored(
    transaction: &SigningTransaction<'_, '_>,
    proof: SignerAddress1024Ref<'_>,
    stored: Option<&PqAuthority>,
    scratch: &mut VerifyScratch1024,
) -> Result<(), ProfileEncodeError<VerifyError>> {
    let payload = transaction.payload();
    let header = proof.header();
    match (header.mode(), stored) {
        (Falcon1024Mode::Rotating, Some(resolved)) => {
            falcon::verify_1024_authorization(proof, &payload, resolved, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        (Falcon1024Mode::Rotating, None) => {
            Err(ProfileEncodeError::InvalidAuthority(AuthorityError::MissingAccount))
        }
        (Falcon1024Mode::Fixed, None) => {
            if *header.account() != transaction.account {
                return Err(ProfileEncodeError::InvalidVerification(VerifyError::AccountMismatch));
            }
            falcon::verify_1024_proof(proof, &payload, scratch)
                .map_err(ProfileEncodeError::InvalidVerification)
        }
        (Falcon1024Mode::Fixed, Some(_)) => {
            Err(ProfileEncodeError::InvalidVerification(VerifyError::ProfileMismatch))
        }
    }
}
