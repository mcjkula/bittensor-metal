//! Shield Release 499 authorization bounds and successor-authority validation exports.
//!
//! Pure arithmetic and commitment-chain validation; links zero post-quantum cryptographic code.

use core::ptr::NonNull;

use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_shield::transaction::{
    self, AccountAuthority, AuthorizationMode, Bounds, BoundsError, BoundsInput, HashedAuthority,
    PostQuantumAuthority, SuccessorAuthority, SuccessorAuthorityError, TransactionAuthority,
    ValidatedSuccessor,
};
use bittensor_subtensor::authorization::Profile;
use bittensor_subtensor::authorization::hashed::{self, HashedScheme};
use bittensor_subtensor::authorization::pq_descriptor::{self, PqProfile};

use crate::crypto::account_ids::AccountId32;
use crate::range::{Extent, Separated};
use crate::status::Status;
use crate::{admission, slice};

/// `BT_SHIELD_AUTHORIZATION_CLASSICAL_ED25519`.
pub const AUTHORIZATION_CLASSICAL_ED25519: u32 = 0;

/// `BT_SHIELD_AUTHORIZATION_CLASSICAL_SR25519`.
pub const AUTHORIZATION_CLASSICAL_SR25519: u32 = 1;

/// `BT_SHIELD_AUTHORIZATION_CLASSICAL_ECDSA`.
pub const AUTHORIZATION_CLASSICAL_ECDSA: u32 = 2;

/// `BT_SHIELD_AUTHORIZATION_HASHED_SR25519`.
pub const AUTHORIZATION_HASHED_SR25519: u32 = 3;

/// `BT_SHIELD_AUTHORIZATION_HASHED_ED25519`.
pub const AUTHORIZATION_HASHED_ED25519: u32 = 4;

/// `BT_SHIELD_AUTHORIZATION_MLDSA65_ROTATING`.
pub const AUTHORIZATION_MLDSA65_ROTATING: u32 = 5;

/// `BT_SHIELD_AUTHORIZATION_MLDSA65_FIXED`.
pub const AUTHORIZATION_MLDSA65_FIXED: u32 = 6;

/// `BT_SHIELD_AUTHORIZATION_FALCON512_ROTATING`.
pub const AUTHORIZATION_FALCON512_ROTATING: u32 = 7;

/// `BT_SHIELD_AUTHORIZATION_FALCON512_FIXED`.
pub const AUTHORIZATION_FALCON512_FIXED: u32 = 8;

/// `BT_SHIELD_AUTHORIZATION_FALCON1024_ROTATING`.
pub const AUTHORIZATION_FALCON1024_ROTATING: u32 = 9;

/// `BT_SHIELD_AUTHORIZATION_FALCON1024_FIXED`.
pub const AUTHORIZATION_FALCON1024_FIXED: u32 = 10;

/// Stored mode sentinel for handles initialized by [`crate::shield::bind::bt_shield_transaction_init`],
/// accepting any classical signature scheme (`Ed25519`, `Sr25519`, or `Ecdsa`).
pub(crate) const MODE_CLASSICAL_ANY: u8 = 0x0F;

/// Packs an inner mode nibble and an outer mode nibble into one byte for `ShieldHandle`.
pub(crate) const fn pack_modes(inner: u8, outer: u8) -> u8 {
    (outer << 4) | (inner & 0x0F)
}

/// The header's `BtShieldTransactionBoundsInput`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ShieldTransactionBoundsInput {
    /// Bytes of the inner transaction's encoded extension values.
    pub inner_extension_len: usize,
    /// Bytes of the inner transaction's encoded call.
    pub inner_call_len: usize,
    /// Bytes of the outer transaction's encoded extension values.
    pub outer_extension_len: usize,
    /// `BT_SHIELD_AUTHORIZATION_*` mode of the inner transaction.
    pub inner_mode: u32,
    /// `BT_SHIELD_AUTHORIZATION_*` mode of the outer transaction.
    pub outer_mode: u32,
}

/// The header's `BtShieldTransactionBounds`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ShieldTransactionBounds {
    /// Bytes of the inner signed extrinsic.
    pub inner_extrinsic: usize,
    /// Bytes of the outer `MevShield::submit_encrypted` call.
    pub outer_call: usize,
    /// Bytes of the outer signed extrinsic.
    pub final_extrinsic: usize,
}

/// The header's `BtShieldTransactionAuthority`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ShieldTransactionAuthority {
    /// Active signing generation (`0` for classical or fixed post-quantum profiles).
    pub generation: u64,
    /// Transaction nonce from `CheckNonce`.
    pub nonce: u32,
    /// `BT_SHIELD_AUTHORIZATION_*` mode.
    pub mode: u32,
    /// Permanent 32-byte account identifier.
    pub account: AccountId32,
    /// Active commitment (32 bytes zero-padded for Hashed v1; 64 bytes for PQ; ignored for
    /// classical).
    pub current_commitment: [u8; pq_descriptor::COMMITMENT_BYTES],
    /// Next commitment (32 bytes zero-padded for Hashed v1; 64 bytes for PQ; ignored for
    /// classical).
    pub next_commitment: [u8; pq_descriptor::COMMITMENT_BYTES],
}

const _: () = assert!(
    size_of::<ShieldTransactionBoundsInput>() == 3 * size_of::<usize>() + 2 * size_of::<u32>()
        && size_of::<ShieldTransactionBounds>() == 3 * size_of::<usize>()
        && size_of::<ShieldTransactionAuthority>()
            == size_of::<u64>() + 2 * size_of::<u32>() + 32 + 2 * pq_descriptor::COMMITMENT_BYTES
        && align_of::<ShieldTransactionAuthority>() == align_of::<u64>(),
    "Shield authorization carrier layouts have no implicit padding",
);

/// Computes exact Shield transaction wire bounds for selected inner and outer authorization modes.
///
/// # Safety
///
/// `input`, when not null and aligned, is readable; `output_bounds`, when not null and aligned,
/// is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_transaction_bounds_for(
    input: Option<NonNull<ShieldTransactionBoundsInput>>,
    output_bounds: Option<NonNull<ShieldTransactionBounds>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { compute(input, output_bounds) })
}

/// Validates outer-to-inner authority composition for a Shield transaction, writing whether both
/// transactions share one permanent account to `output_same_account`.
///
/// # Safety
///
/// `outer` and `inner`, when not null and aligned, are readable; `output_same_account`, when not
/// null, is writable for one byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_transaction_validate_successor_authority(
    outer: Option<NonNull<ShieldTransactionAuthority>>,
    inner: Option<NonNull<ShieldTransactionAuthority>>,
    output_same_account: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { validate_successor_authority(outer, inner, output_same_account) })
}

/// Parses a C `BT_SHIELD_AUTHORIZATION_*` value into [`AuthorizationMode`].
pub(crate) const fn parse_mode(value: u32) -> Option<AuthorizationMode> {
    match value {
        AUTHORIZATION_CLASSICAL_ED25519 => {
            Some(AuthorizationMode::Classical(SigningScheme::Ed25519))
        }
        AUTHORIZATION_CLASSICAL_SR25519 => {
            Some(AuthorizationMode::Classical(SigningScheme::Sr25519))
        }
        AUTHORIZATION_CLASSICAL_ECDSA => Some(AuthorizationMode::Classical(SigningScheme::Ecdsa)),
        AUTHORIZATION_HASHED_SR25519 => Some(AuthorizationMode::Profile(Profile::HashedSr25519)),
        AUTHORIZATION_HASHED_ED25519 => Some(AuthorizationMode::Profile(Profile::HashedEd25519)),
        AUTHORIZATION_MLDSA65_ROTATING => {
            Some(AuthorizationMode::Profile(Profile::MlDsa65Rotating))
        }
        AUTHORIZATION_MLDSA65_FIXED => Some(AuthorizationMode::Profile(Profile::MlDsa65Fixed)),
        AUTHORIZATION_FALCON512_ROTATING => {
            Some(AuthorizationMode::Profile(Profile::Falcon512Rotating))
        }
        AUTHORIZATION_FALCON512_FIXED => Some(AuthorizationMode::Profile(Profile::Falcon512Fixed)),
        AUTHORIZATION_FALCON1024_ROTATING => {
            Some(AuthorizationMode::Profile(Profile::Falcon1024Rotating))
        }
        AUTHORIZATION_FALCON1024_FIXED => {
            Some(AuthorizationMode::Profile(Profile::Falcon1024Fixed))
        }
        _ => None,
    }
}

/// Returns whether `value` is a `BT_SHIELD_AUTHORIZATION_*` mode supported by retained Shield
/// initialization (`bt_shield_transaction_init_for`).
pub(crate) const fn is_supported_retained_mode(value: u32) -> bool {
    matches!(
        value,
        AUTHORIZATION_CLASSICAL_ED25519
            | AUTHORIZATION_CLASSICAL_SR25519
            | AUTHORIZATION_CLASSICAL_ECDSA
            | AUTHORIZATION_MLDSA65_ROTATING
            | AUTHORIZATION_MLDSA65_FIXED
    )
}

/// Returns whether `stored` is a valid mode byte recorded in `ShieldHandle`.
pub(crate) fn is_valid_stored_mode(stored: u8) -> bool {
    stored == MODE_CLASSICAL_ANY || is_supported_retained_mode(u32::from(stored))
}

/// Returns whether a stored `ShieldHandle` mode selects a classical signature scheme.
pub(crate) fn is_classical_stored_mode(stored: u8) -> bool {
    stored == MODE_CLASSICAL_ANY || u32::from(stored) <= AUTHORIZATION_CLASSICAL_ECDSA
}

/// Returns whether a stored `ShieldHandle` mode selects ML-DSA-65.
pub(crate) fn is_mldsa65_stored_mode(stored: u8) -> bool {
    matches!(u32::from(stored), AUTHORIZATION_MLDSA65_ROTATING | AUTHORIZATION_MLDSA65_FIXED)
}

/// Returns whether a stored `ShieldHandle` mode permits classical signing scheme `scheme`.
pub(crate) fn mode_matches_classical(stored: u8, scheme: SigningScheme) -> bool {
    if stored == MODE_CLASSICAL_ANY {
        return true;
    }
    let expected = match scheme {
        SigningScheme::Ed25519 => AUTHORIZATION_CLASSICAL_ED25519,
        SigningScheme::Sr25519 => AUTHORIZATION_CLASSICAL_SR25519,
        SigningScheme::Ecdsa => AUTHORIZATION_CLASSICAL_ECDSA,
    };
    u32::from(stored) == expected
}

/// Extracts the leading 32-byte Hashed v1 commitment, requiring trailing bytes to be zero.
fn hashed_commitment(
    bytes: &[u8; pq_descriptor::COMMITMENT_BYTES],
) -> Result<&[u8; hashed::COMMITMENT_BYTES], Status> {
    let Some((head, tail)) = bytes.split_first_chunk::<{ hashed::COMMITMENT_BYTES }>() else {
        return Err(Status::InvalidArgument);
    };
    if tail.iter().any(|&byte| byte != 0) {
        return Err(Status::InvalidArgument);
    }
    Ok(head)
}

/// Converts a C [`ShieldTransactionAuthority`] into a Rust [`TransactionAuthority`].
fn parse_authority(raw: &ShieldTransactionAuthority) -> Result<TransactionAuthority<'_>, Status> {
    let authority = match raw.mode {
        AUTHORIZATION_CLASSICAL_ED25519 => AccountAuthority::Classical(SigningScheme::Ed25519),
        AUTHORIZATION_CLASSICAL_SR25519 => AccountAuthority::Classical(SigningScheme::Sr25519),
        AUTHORIZATION_CLASSICAL_ECDSA => AccountAuthority::Classical(SigningScheme::Ecdsa),
        AUTHORIZATION_HASHED_SR25519 => AccountAuthority::Hashed(HashedAuthority {
            scheme: HashedScheme::Sr25519,
            generation: raw.generation,
            current_commitment: hashed_commitment(&raw.current_commitment)?,
            next_commitment: hashed_commitment(&raw.next_commitment)?,
        }),
        AUTHORIZATION_HASHED_ED25519 => AccountAuthority::Hashed(HashedAuthority {
            scheme: HashedScheme::Ed25519,
            generation: raw.generation,
            current_commitment: hashed_commitment(&raw.current_commitment)?,
            next_commitment: hashed_commitment(&raw.next_commitment)?,
        }),
        AUTHORIZATION_MLDSA65_ROTATING => pq_authority(PqProfile::MlDsaRotating, raw),
        AUTHORIZATION_MLDSA65_FIXED => pq_authority(PqProfile::MlDsaFixed, raw),
        AUTHORIZATION_FALCON512_ROTATING => pq_authority(PqProfile::Falcon512Rotating, raw),
        AUTHORIZATION_FALCON512_FIXED => pq_authority(PqProfile::Falcon512Fixed, raw),
        AUTHORIZATION_FALCON1024_ROTATING => pq_authority(PqProfile::Falcon1024Rotating, raw),
        AUTHORIZATION_FALCON1024_FIXED => pq_authority(PqProfile::Falcon1024Fixed, raw),
        _ => return Err(Status::InvalidArgument),
    };
    Ok(TransactionAuthority { account: &raw.account.bytes, nonce: raw.nonce, authority })
}

/// Builds a [`AccountAuthority::PostQuantum`] borrowing `raw`'s 64-byte commitments.
const fn pq_authority(
    profile: PqProfile,
    raw: &ShieldTransactionAuthority,
) -> AccountAuthority<'_> {
    AccountAuthority::PostQuantum(PostQuantumAuthority {
        profile,
        generation: raw.generation,
        current_commitment: &raw.current_commitment,
        next_commitment: &raw.next_commitment,
    })
}

/// Maps successor-authority validation failures to C API statuses.
pub(crate) const fn successor_status(failure: SuccessorAuthorityError) -> Status {
    match failure {
        SuccessorAuthorityError::NonceMismatch => Status::ShieldNonceMismatch,
        SuccessorAuthorityError::CommitmentMismatch
        | SuccessorAuthorityError::FixedCommitmentChanged
        | SuccessorAuthorityError::GenerationMismatch
        | SuccessorAuthorityError::ProfileMismatch => Status::ShieldValidityMismatch,
        SuccessorAuthorityError::GenerationOverflow
        | SuccessorAuthorityError::NonZeroFixedGeneration
        | SuccessorAuthorityError::NonceOverflow
        | SuccessorAuthorityError::UnchangedCommitment
        | SuccessorAuthorityError::ZeroCommitment => Status::InvalidArgument,
    }
}

/// [`bt_shield_transaction_bounds_for`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_transaction_bounds_for`].
unsafe fn compute(
    input: Option<NonNull<ShieldTransactionBoundsInput>>,
    output_bounds: Option<NonNull<ShieldTransactionBounds>>,
) -> Result<(), Status> {
    let input = slice::aligned(input).map_err(Status::pointer)?;
    let output = slice::aligned(output_bounds).map_err(Status::pointer)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(input))])?;
    // SAFETY: `input` is admitted aligned and separated from `output`.
    let raw = unsafe { input.as_ref() };
    let inner_mode = parse_mode(raw.inner_mode).ok_or(Status::InvalidArgument)?;
    let outer_mode = parse_mode(raw.outer_mode).ok_or(Status::InvalidArgument)?;
    let Bounds { inner_extrinsic, outer_call, final_extrinsic } =
        transaction::bounds_for(&BoundsInput {
            inner_mode,
            inner_extension_len: raw.inner_extension_len,
            inner_call_len: raw.inner_call_len,
            outer_mode,
            outer_extension_len: raw.outer_extension_len,
        })
        .map_err(|BoundsError::TooLarge| Status::InvalidArgument)?;
    // SAFETY: `output` is admitted aligned and separated from `input`.
    unsafe {
        output.write(ShieldTransactionBounds { inner_extrinsic, outer_call, final_extrinsic });
    }
    Ok(())
}

/// [`bt_shield_transaction_validate_successor_authority`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_transaction_validate_successor_authority`].
unsafe fn validate_successor_authority(
    outer: Option<NonNull<ShieldTransactionAuthority>>,
    inner: Option<NonNull<ShieldTransactionAuthority>>,
    output_same_account: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let outer = slice::aligned(outer).map_err(Status::pointer)?;
    let inner = slice::aligned(inner).map_err(Status::pointer)?;
    let output = admission::admitted(output_same_account)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(outer)), Extent::pointee(Some(inner))],
    )?;
    // SAFETY: `outer` and `inner` are admitted aligned and separated from `output`.
    let outer_raw = unsafe { outer.as_ref() };
    // SAFETY: as above.
    let inner_raw = unsafe { inner.as_ref() };
    let pair = SuccessorAuthority {
        outer: parse_authority(outer_raw)?,
        inner: parse_authority(inner_raw)?,
    };
    let validated = transaction::validate_successor_authority(&pair).map_err(successor_status)?;
    let same_account = match validated {
        ValidatedSuccessor::SameAccount { mode: _ } => 1_u8,
        ValidatedSuccessor::DifferentAccount { outer_mode: _, inner_mode: _ } => 0_u8,
    };
    // SAFETY: `output` is admitted and separated from both inputs.
    unsafe { admission::put(output, same_account) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use core::mem;

    use super::*;

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller outputs under Miri")]
    fn shield_bounds_for_and_successor_authority_validate_and_accept_uninit() {
        let input = ShieldTransactionBoundsInput {
            inner_extension_len: 20,
            inner_call_len: 64,
            outer_extension_len: 20,
            inner_mode: AUTHORIZATION_MLDSA65_ROTATING,
            outer_mode: AUTHORIZATION_MLDSA65_ROTATING,
        };
        let mut bounds_uninit = mem::MaybeUninit::<ShieldTransactionBounds>::uninit();
        // SAFETY: distinct aligned buffers.
        let status = unsafe {
            bt_shield_transaction_bounds_for(
                Some(NonNull::from(&input)),
                NonNull::new(bounds_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(status, Status::Ok);
        // SAFETY: initialized on `Ok`.
        let bounds = unsafe { bounds_uninit.assume_init() };
        assert!(bounds.inner_extrinsic > 5_367);
        assert!(bounds.outer_call > bounds.inner_extrinsic);
        assert!(bounds.final_extrinsic > bounds.outer_call + 5_367);

        let outer = ShieldTransactionAuthority {
            generation: 5,
            nonce: 10,
            mode: AUTHORIZATION_MLDSA65_ROTATING,
            account: AccountId32 { bytes: [0x11; 32] },
            current_commitment: [0xAA; 64],
            next_commitment: [0xBB; 64],
        };
        let inner = ShieldTransactionAuthority {
            generation: 6,
            nonce: 11,
            mode: AUTHORIZATION_MLDSA65_ROTATING,
            account: AccountId32 { bytes: [0x11; 32] },
            current_commitment: [0xBB; 64],
            next_commitment: [0xCC; 64],
        };
        let mut same = mem::MaybeUninit::<u8>::uninit();
        // SAFETY: distinct aligned buffers.
        let ok_status = unsafe {
            bt_shield_transaction_validate_successor_authority(
                Some(NonNull::from(&outer)),
                Some(NonNull::from(&inner)),
                NonNull::new(same.as_mut_ptr()),
            )
        };
        assert_eq!(ok_status, Status::Ok);
        // SAFETY: initialized on `Ok`.
        assert_eq!(unsafe { same.assume_init() }, 1);

        let mut bad_nonce = inner;
        bad_nonce.nonce = 10;
        let mut flag = 0xA5_u8;
        // SAFETY: distinct aligned buffers.
        let bad_status = unsafe {
            bt_shield_transaction_validate_successor_authority(
                Some(NonNull::from(&outer)),
                Some(NonNull::from(&bad_nonce)),
                Some(NonNull::from(&mut flag)),
            )
        };
        assert_eq!((bad_status, flag), (Status::ShieldNonceMismatch, 0xA5));
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller fields under Miri")]
    fn shield_successor_authority_ignores_uninit_classical_fields() {
        let mut outer = mem::MaybeUninit::<ShieldTransactionAuthority>::uninit();
        let mut inner = mem::MaybeUninit::<ShieldTransactionAuthority>::uninit();
        let outer_ptr = outer.as_mut_ptr();
        let inner_ptr = inner.as_mut_ptr();
        let account = AccountId32 { bytes: [0x22; 32] };
        // SAFETY: initializes only fields active in classical mode, leaving generation and
        // commitments uninitialized.
        unsafe {
            admission::tests::write_field(
                outer_ptr,
                mem::offset_of!(ShieldTransactionAuthority, nonce),
                &7_u32,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                outer_ptr,
                mem::offset_of!(ShieldTransactionAuthority, mode),
                &AUTHORIZATION_CLASSICAL_ED25519,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                outer_ptr,
                mem::offset_of!(ShieldTransactionAuthority, account),
                &account,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                inner_ptr,
                mem::offset_of!(ShieldTransactionAuthority, nonce),
                &8_u32,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                inner_ptr,
                mem::offset_of!(ShieldTransactionAuthority, mode),
                &AUTHORIZATION_CLASSICAL_ED25519,
            );
        }
        // SAFETY: as above.
        unsafe {
            admission::tests::write_field(
                inner_ptr,
                mem::offset_of!(ShieldTransactionAuthority, account),
                &account,
            );
        }
        let mut same = mem::MaybeUninit::<u8>::uninit();
        // SAFETY: active fields of `outer` and `inner` are initialized; `same` is distinct.
        let status = unsafe {
            bt_shield_transaction_validate_successor_authority(
                NonNull::new(outer_ptr),
                NonNull::new(inner_ptr),
                NonNull::new(same.as_mut_ptr()),
            )
        };
        assert_eq!(status, Status::Ok);
        // SAFETY: initialized on `Ok`.
        assert_eq!(unsafe { same.assume_init() }, 1);
    }
}
