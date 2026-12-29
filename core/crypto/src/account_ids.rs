//! Account identifiers derived by hashing: FRAME multisig, derivative, pure proxy, ECDSA, and
//! Subtensor off-curve safe composite accounts.
//!
//! Spec: FRAME `pallet-multisig` `multi_account_id`, `pallet-utility` `derivative_account_id`,
//! `pallet-proxy` `pure_account`, `MultiSigner::Ecdsa` (`blake2_256(pk33)`), and Subtensor
//! `subtensor-hashed::safe` (`safe_multi_account_id`, `safe_derivative_account_id`,
//! `safe_pure_account_id`).

use core::error::Error;
use core::fmt;

use crate::hash::blake2b::Blake2b;
use crate::secp256k1::group;
use crate::ss58::ACCOUNT_ID_BYTES;
use crate::{cast, curve25519, hash, prefixed};

/// The pallet identifier in front of multisig and derivative accounts.
const UTILITY_PALLET_ID: &[u8] = b"modlpy/utilisuba";

/// The pallet identifier in front of pure proxy accounts.
const PROXY_PALLET_ID: &[u8] = b"modlpy/proxy____";

/// Maximum attempts searched by safe composite account derivation (`0..64`).
pub const MAX_SAFE_DERIVATION_ATTEMPTS: u8 = 64;

/// Maximum signatories accepted by [`safe_multi_account_id`].
pub const MAX_SAFE_MULTISIG_SIGNATORIES: usize = 100;

/// Minimum signatories accepted by [`safe_multi_account_id`].
const MIN_SAFE_MULTISIG_SIGNATORIES: usize = 2;

/// Even-y prefix byte of a compressed SEC1 secp256k1 public key.
const ECDSA_EVEN_PREFIX: u8 = 0x02;

/// Odd-y prefix byte of a compressed SEC1 secp256k1 public key.
const ECDSA_ODD_PREFIX: u8 = 0x03;

/// SCALE-encoded safe multisig domain: `Compact(26) || b"subtensor/safe-multisig/v1"`.
const SAFE_MULTISIG_DOMAIN_ENCODED: &[u8; 27] = b"\x68subtensor/safe-multisig/v1";

/// SCALE-encoded safe derivative domain: `Compact(28) || b"subtensor/safe-derivative/v1"`.
const SAFE_DERIVATIVE_DOMAIN_ENCODED: &[u8; 29] = b"\x70subtensor/safe-derivative/v1";

/// SCALE-encoded safe pure proxy domain: `Compact(22) || b"subtensor/safe-pure/v1"`.
const SAFE_PURE_DOMAIN_ENCODED: &[u8; 23] = b"\x58subtensor/safe-pure/v1";

const _: () = {
    let [ms_len, ms_rest @ ..] = *SAFE_MULTISIG_DOMAIN_ENCODED;
    assert!(ms_len == 26 * 4 && ms_rest.len() == 26, "safe multisig domain SCALE prefix");
    let [deriv_len, deriv_rest @ ..] = *SAFE_DERIVATIVE_DOMAIN_ENCODED;
    assert!(deriv_len == 28 * 4 && deriv_rest.len() == 28, "safe derivative domain SCALE prefix");
    let [pure_len, pure_rest @ ..] = *SAFE_PURE_DOMAIN_ENCODED;
    assert!(pure_len == 22 * 4 && pure_rest.len() == 22, "safe pure domain SCALE prefix");
};

/// Reasons a compressed secp256k1 public key gives no account id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EcdsaAccountError {
    /// The leading SEC1 parity byte is neither `0x02` nor `0x03`.
    InvalidPrefix,
}

impl fmt::Display for EcdsaAccountError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidPrefix => {
                f.write_str("compressed secp256k1 public key prefix is neither 0x02 nor 0x03")
            }
        }
    }
}

impl Error for EcdsaAccountError {}

/// Reasons a safe composite account derivation yields no off-curve account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafeAccountError {
    /// All [`MAX_SAFE_DERIVATION_ATTEMPTS`] candidates decoded as a legacy Curve25519 key.
    DerivationExhausted,
}

impl fmt::Display for SafeAccountError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::DerivationExhausted => {
                f.write_str("safe account derivation exhausted all attempts")
            }
        }
    }
}

impl Error for SafeAccountError {}

/// Reasons signatories and a threshold give no safe multisig account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SafeMultisigError {
    /// All [`MAX_SAFE_DERIVATION_ATTEMPTS`] candidates decoded as a legacy Curve25519 key.
    DerivationExhausted,
    /// Two signatories are equal.
    DuplicateSignatory,
    /// A signatory sorts before the one ahead of it.
    SignatoriesOutOfOrder,
    /// The threshold exceeds the number of signatories.
    ThresholdTooHigh,
    /// Fewer than two signatories were supplied.
    TooFewSignatories,
    /// More than [`MAX_SAFE_MULTISIG_SIGNATORIES`] signatories were supplied.
    TooManySignatories,
    /// The threshold is zero.
    ZeroThreshold,
}

impl fmt::Display for SafeMultisigError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::DerivationExhausted => "safe multisig derivation exhausted all attempts",
            Self::DuplicateSignatory => "multisig signatories contain a duplicate",
            Self::SignatoriesOutOfOrder => "multisig signatories are not strictly ascending",
            Self::ThresholdTooHigh => "multisig threshold exceeds the number of signatories",
            Self::TooFewSignatories => "safe multisig requires at least two signatories",
            Self::TooManySignatories => "safe multisig exceeds the maximum number of signatories",
            Self::ZeroThreshold => "safe multisig threshold is zero",
        })
    }
}

impl Error for SafeMultisigError {}

/// Reasons signatories give no multisig account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultisigError {
    /// Two signatories are equal.
    DuplicateSignatory,
    /// A signatory sorts before the one ahead of it.
    SignatoriesOutOfOrder,
    /// More than `u32::MAX` signatories, the longest SCALE sequence.
    TooManySignatories,
}

impl fmt::Display for MultisigError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::DuplicateSignatory => "multisig signatories contain a duplicate",
            Self::SignatoriesOutOfOrder => "multisig signatories are not strictly ascending",
            Self::TooManySignatories => "multisig signatory count exceeds u32::MAX",
        })
    }
}

impl Error for MultisigError {}

/// Where a pure proxy was created: the block and the extrinsic within it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Location {
    /// The block number.
    pub block_number: u32,
    /// The index of the extrinsic in the block.
    pub extrinsic_index: u32,
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// The multisig account of strictly ascending `signatories` under `threshold`. The threshold is
/// hashed as it is; whether it admits a dispatch is the runtime's rule.
pub fn multi_account_id(
    signatories: &[[u8; ACCOUNT_ID_BYTES]],
    threshold: u16,
) -> Result<[u8; ACCOUNT_ID_BYTES], MultisigError> {
    let mut account_id = [0_u8; ACCOUNT_ID_BYTES];
    multi_account_id_into(signatories, threshold, &mut account_id)?;
    Ok(account_id)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes to `account_id` the multisig account of [`multi_account_id`]. Nothing is written on
/// failure.
pub fn multi_account_id_into(
    signatories: &[[u8; ACCOUNT_ID_BYTES]],
    threshold: u16,
    account_id: &mut [u8; ACCOUNT_ID_BYTES],
) -> Result<(), MultisigError> {
    let count = signatory_count(signatories.len())?;
    for [prior, current] in signatories.array_windows() {
        if prior == current {
            return Err(MultisigError::DuplicateSignatory);
        }
        if prior > current {
            return Err(MultisigError::SignatoriesOutOfOrder);
        }
    }
    let mut hash = Blake2b::<ACCOUNT_ID_BYTES>::EMPTY;
    hash.update_public(UTILITY_PALLET_ID);
    prefixed::absorb_u32_public(count, &mut hash);
    hash.update_public(signatories.as_flattened());
    hash.update_public(&threshold.to_le_bytes());
    hash.finalize_public(account_id);
    Ok(())
}

/// The count of signatories as the `u32` a SCALE sequence length holds.
fn signatory_count(count: usize) -> Result<u32, MultisigError> {
    u32::try_from(count).ok().ok_or(MultisigError::TooManySignatories)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// The derivative account of `who` at `index`.
#[must_use]
pub fn derivative_account_id(who: &[u8; ACCOUNT_ID_BYTES], index: u16) -> [u8; ACCOUNT_ID_BYTES] {
    let mut hash = Blake2b::<ACCOUNT_ID_BYTES>::EMPTY;
    hash.update_public(UTILITY_PALLET_ID);
    hash.update_public(who);
    hash.update_public(&index.to_le_bytes());
    let mut account_id = [0_u8; ACCOUNT_ID_BYTES];
    hash.finalize_public(&mut account_id);
    account_id
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// The pure proxy account that `who` created at `location` with the SCALE-encoded `proxy_type`
/// and `index`.
#[must_use]
pub fn pure_account_id(
    who: &[u8; ACCOUNT_ID_BYTES],
    location: Location,
    proxy_type: &[u8],
    index: u16,
) -> [u8; ACCOUNT_ID_BYTES] {
    let mut hash = Blake2b::<ACCOUNT_ID_BYTES>::EMPTY;
    hash.update_public(PROXY_PALLET_ID);
    hash.update_public(who);
    hash.update_public(&location.block_number.to_le_bytes());
    hash.update_public(&location.extrinsic_index.to_le_bytes());
    hash.update_public(proxy_type);
    hash.update_public(&index.to_le_bytes());
    let mut account_id = [0_u8; ACCOUNT_ID_BYTES];
    hash.finalize_public(&mut account_id);
    account_id
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// The Substrate account id of the compressed SEC1 secp256k1 public key
/// `compressed_public_key`: `blake2_256(compressed_public_key)`.
///
/// Rejects keys whose leading parity byte is neither `0x02` nor `0x03`.
pub fn ecdsa_account_id(
    compressed_public_key: &[u8; group::COMPRESSED_BYTES],
) -> Result<[u8; ACCOUNT_ID_BYTES], EcdsaAccountError> {
    let [prefix, ..] = *compressed_public_key;
    if !matches!(prefix, ECDSA_EVEN_PREFIX | ECDSA_ODD_PREFIX) {
        return Err(EcdsaAccountError::InvalidPrefix);
    }
    let mut account_id = [0_u8; ACCOUNT_ID_BYTES];
    hash::blake2_256_public(compressed_public_key, &mut account_id);
    Ok(account_id)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// The off-curve safe multisig account of strictly ascending `signatories` (`2..=100`) under
/// `threshold` (`1..=signatories.len()`).
///
/// Searches `attempt` in `0..64` over `blake2_256(SCALE(domain, (signatories, threshold),
/// attempt))` and returns the first candidate satisfying
/// [`curve25519::rejects_legacy_public_keys`]. Fails closed on exhaustion.
pub fn safe_multi_account_id(
    signatories: &[[u8; ACCOUNT_ID_BYTES]],
    threshold: u16,
) -> Result<[u8; ACCOUNT_ID_BYTES], SafeMultisigError> {
    let mut account_id = [0_u8; ACCOUNT_ID_BYTES];
    safe_multi_account_id_into(signatories, threshold, &mut account_id)?;
    Ok(account_id)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes to `account_id` the safe multisig account of [`safe_multi_account_id`]. Nothing is
/// written on failure.
pub fn safe_multi_account_id_into(
    signatories: &[[u8; ACCOUNT_ID_BYTES]],
    threshold: u16,
    account_id: &mut [u8; ACCOUNT_ID_BYTES],
) -> Result<(), SafeMultisigError> {
    if signatories.len() < MIN_SAFE_MULTISIG_SIGNATORIES {
        return Err(SafeMultisigError::TooFewSignatories);
    }
    if signatories.len() > MAX_SAFE_MULTISIG_SIGNATORIES {
        return Err(SafeMultisigError::TooManySignatories);
    }
    if threshold == 0 {
        return Err(SafeMultisigError::ZeroThreshold);
    }
    if usize::from(threshold) > signatories.len() {
        return Err(SafeMultisigError::ThresholdTooHigh);
    }
    for [prior, current] in signatories.array_windows() {
        if prior == current {
            return Err(SafeMultisigError::DuplicateSignatory);
        }
        if prior > current {
            return Err(SafeMultisigError::SignatoriesOutOfOrder);
        }
    }
    let count = cast::truncate_usize_to_u32(signatories.len());
    let derived = derive_safe_account(SAFE_MULTISIG_DOMAIN_ENCODED, |state| {
        prefixed::absorb_u32_public(count, state);
        state.update_public(signatories.as_flattened());
        state.update_public(&threshold.to_le_bytes());
    })
    .map_err(|SafeAccountError::DerivationExhausted| SafeMultisigError::DerivationExhausted)?;
    *account_id = derived;
    Ok(())
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// The off-curve safe derivative account of `who` at `index`.
///
/// Searches `attempt` in `0..64` over `blake2_256(SCALE(domain, (who, index), attempt))` and
/// returns the first candidate satisfying [`curve25519::rejects_legacy_public_keys`]. Fails closed
/// on exhaustion.
pub fn safe_derivative_account_id(
    who: &[u8; ACCOUNT_ID_BYTES],
    index: u16,
) -> Result<[u8; ACCOUNT_ID_BYTES], SafeAccountError> {
    derive_safe_account(SAFE_DERIVATIVE_DOMAIN_ENCODED, |state| {
        state.update_public(who);
        state.update_public(&index.to_le_bytes());
    })
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// The off-curve safe pure proxy account that `who` created at `location` with the SCALE-encoded
/// `proxy_type` and `index`.
///
/// Matches `pallet-proxy`'s safe manifest order `(who, proxy_type, index, height, ext_index)` and
/// searches `attempt` in `0..64` for the first candidate satisfying
/// [`curve25519::rejects_legacy_public_keys`]. Fails closed on exhaustion.
pub fn safe_pure_account_id(
    who: &[u8; ACCOUNT_ID_BYTES],
    location: Location,
    proxy_type: &[u8],
    index: u16,
) -> Result<[u8; ACCOUNT_ID_BYTES], SafeAccountError> {
    derive_safe_account(SAFE_PURE_DOMAIN_ENCODED, |state| {
        state.update_public(who);
        state.update_public(proxy_type);
        state.update_public(&index.to_le_bytes());
        state.update_public(&location.block_number.to_le_bytes());
        state.update_public(&location.extrinsic_index.to_le_bytes());
    })
}

/// Hashes `encoded_domain || manifest || attempt` for `attempt` in `0..64` until a candidate
/// satisfies [`curve25519::rejects_legacy_public_keys`].
fn derive_safe_account<F: Fn(&mut Blake2b<ACCOUNT_ID_BYTES>)>(
    encoded_domain: &[u8],
    absorb_manifest: F,
) -> Result<[u8; ACCOUNT_ID_BYTES], SafeAccountError> {
    derive_safe_with(|attempt| {
        let mut state = Blake2b::<ACCOUNT_ID_BYTES>::EMPTY;
        state.update_public(encoded_domain);
        absorb_manifest(&mut state);
        state.update_public(&[attempt]);
        let mut candidate = [0_u8; ACCOUNT_ID_BYTES];
        state.finalize_public(&mut candidate);
        candidate
    })
}

/// Runs the exact 64-attempt off-curve derivation loop over `candidate_at(attempt)`.
fn derive_safe_with<F: FnMut(u8) -> [u8; ACCOUNT_ID_BYTES]>(
    mut candidate_at: F,
) -> Result<[u8; ACCOUNT_ID_BYTES], SafeAccountError> {
    for attempt in 0..MAX_SAFE_DERIVATION_ATTEMPTS {
        let candidate = candidate_at(attempt);
        if curve25519::rejects_legacy_public_keys(&candidate) {
            return Ok(candidate);
        }
    }
    Err(SafeAccountError::DerivationExhausted)
}

#[cfg(test)]
mod tests {
    use core::str;

    use super::*;

    const SIGNATORIES: [[u8; 32]; 3] = [[0x11; 32], [0x22; 32], [0x33; 32]];

    /// A multisig of the first `count` signatories under `threshold`, and its account.
    struct Case {
        count: usize,
        threshold: u16,
        expected: &'static str,
    }

    fn hex32(text: &str) -> [u8; 32] {
        let mut bytes = [0_u8; 32];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        // reason: the hex text holds the 32 pairs of the account.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }

    #[test]
    fn multisig_account_id_hashes_frame_ordered_signatories() {
        assert_eq!(
            multi_account_id(&SIGNATORIES, 2),
            Ok(hex32("2406ece07636b132f3091e772b0408c7aa0d1543f5df80881a69fd518a4b0034"))
        );
        assert_eq!(
            multi_account_id(&[[0x11; 32], [0x33; 32], [0x33; 32]], 2),
            Err(MultisigError::DuplicateSignatory)
        );
        assert_eq!(
            multi_account_id(&[[0x33; 32], [0x11; 32]], 2),
            Err(MultisigError::SignatoriesOutOfOrder)
        );
    }

    #[test]
    fn a_count_beyond_u32_is_rejected() {
        assert_eq!(signatory_count(0), Ok(0));
        assert_eq!(signatory_count(0xFFFF_FFFF), Ok(u32::MAX));
        assert_eq!(signatory_count(1 << 32), Err(MultisigError::TooManySignatories));
        assert_eq!(signatory_count(usize::MAX), Err(MultisigError::TooManySignatories));
    }

    #[test]
    fn derivative_account_id_matches_frame() {
        assert_eq!(
            derivative_account_id(&[0xAA; 32], 42),
            hex32("76042edcb632f292aac80ae83ee7e67b98f17f1ab0a99d1b63ef45e4d47be2ac")
        );
    }

    #[test]
    fn pure_account_id_matches_the_pallet_proxy_tuple() {
        let location = Location { block_number: 123, extrinsic_index: 4 };
        assert_eq!(
            pure_account_id(&[0x11; 32], location, &[2], 7),
            hex32("5efb3c1277690092dcb455264e603868962856da4031139c4c86873bc143fb2a")
        );
    }

    #[test]
    fn the_multisig_tuple_has_no_threshold_policy() {
        let cases = [
            Case {
                count: 2,
                threshold: 3,
                expected: "ecb7ccae04eef6695f7bd7db1be83e633d3841d83e5c6586659ca84bb0a62fd8",
            },
            Case {
                count: 2,
                threshold: 1,
                expected: "48c8706e7653b7cf80932ed38f61a9c6ad318dc9eb88389f85739c3851aa117e",
            },
            Case {
                count: 2,
                threshold: 0,
                expected: "d9e89407cb5591b2c4c8163717983db7282aa1380b49930e0525e1795b38252b",
            },
            Case {
                count: 2,
                threshold: 65_535,
                expected: "48fc7be8dc3ade755819f0e0a91d8985d51db10757a34f3f1a05666ab20e5ade",
            },
            Case {
                count: 1,
                threshold: 1,
                expected: "c921a33e86cb7d937bf19edd861d760a1cbb51974965ebfe3cd309f4a9f3a395",
            },
            Case {
                count: 1,
                threshold: 0,
                expected: "cbe67360f4bbea99a883a9ff321cf8fc41cee5759063665813b8c2ac9a749818",
            },
            Case {
                count: 0,
                threshold: 0,
                expected: "1acd2d9aa32bc21fb3f84031f1e61b7c382ca2b244f7d0a2f32c4187904f9fae",
            },
            Case {
                count: 0,
                threshold: 2,
                expected: "5d2b16cae2323c85837cf9c547ecb1d009fc009a82171e3231e060ead9f3b997",
            },
        ];
        for Case { count, threshold, expected } in cases {
            assert_eq!(
                multi_account_id(&SIGNATORIES[..count], threshold),
                Ok(hex32(expected)),
                "{count} {threshold}"
            );
        }
    }

    #[test]
    fn ecdsa_account_id_hashes_compressed_key_and_rejects_bad_prefix() {
        let mut even = [0x11_u8; group::COMPRESSED_BYTES];
        even[0] = ECDSA_EVEN_PREFIX;
        let mut expected_even = [0_u8; ACCOUNT_ID_BYTES];
        hash::blake2_256_public(&even, &mut expected_even);
        assert_eq!(ecdsa_account_id(&even), Ok(expected_even));

        let mut odd = [0x22_u8; group::COMPRESSED_BYTES];
        odd[0] = ECDSA_ODD_PREFIX;
        let mut expected_odd = [0_u8; ACCOUNT_ID_BYTES];
        hash::blake2_256_public(&odd, &mut expected_odd);
        assert_eq!(ecdsa_account_id(&odd), Ok(expected_odd));

        for bad_prefix in [0x00_u8, 0x01, 0x04, 0xFF] {
            let mut invalid = [0x33_u8; group::COMPRESSED_BYTES];
            invalid[0] = bad_prefix;
            assert_eq!(ecdsa_account_id(&invalid), Err(EcdsaAccountError::InvalidPrefix));
        }
    }

    #[test]
    fn safe_multisig_matches_upstream_vectors_and_validates_bounds() {
        let two = [[1_u8; 32], [2_u8; 32]];
        let expected_2_of_2 =
            hex32("2a229586f1080d8fe0c8b0054e714552eeff5d1c852d931c07075c3c5acd5f6d");
        assert_eq!(safe_multi_account_id(&two, 2), Ok(expected_2_of_2));
        assert!(curve25519::rejects_legacy_public_keys(&expected_2_of_2));

        let three = [[1_u8; 32], [2_u8; 32], [3_u8; 32]];
        let expected_2_of_3 =
            hex32("ac41577a3fbc8615cae86a48a256f1878be1ea6b4c59301dbe1ceeb90324602e");
        let expected_legacy =
            hex32("3ffd20eb97bafd6f5af8d026cd11101f1553fa9cb4b8a37d1721314fbbb48fc5");
        assert_eq!(multi_account_id(&three, 2), Ok(expected_legacy));
        assert_eq!(safe_multi_account_id(&three, 2), Ok(expected_2_of_3));
        assert!(curve25519::rejects_legacy_public_keys(&expected_2_of_3));

        let mut untouched = [0xA5_u8; ACCOUNT_ID_BYTES];
        assert_eq!(
            safe_multi_account_id_into(&[[1_u8; 32]], 1, &mut untouched),
            Err(SafeMultisigError::TooFewSignatories)
        );
        assert_eq!(untouched, [0xA5; ACCOUNT_ID_BYTES]);
        assert_eq!(safe_multi_account_id(&two, 0), Err(SafeMultisigError::ZeroThreshold));
        assert_eq!(safe_multi_account_id(&two, 3), Err(SafeMultisigError::ThresholdTooHigh));
        assert_eq!(
            safe_multi_account_id(&[[2_u8; 32], [2_u8; 32]], 2),
            Err(SafeMultisigError::DuplicateSignatory)
        );
        assert_eq!(
            safe_multi_account_id(&[[2_u8; 32], [1_u8; 32]], 2),
            Err(SafeMultisigError::SignatoriesOutOfOrder)
        );

        let mut max_signatories = [[0_u8; 32]; MAX_SAFE_MULTISIG_SIGNATORIES];
        for (index, account) in max_signatories.iter_mut().enumerate() {
            account[31] = u8::try_from(index).unwrap();
        }
        let max_account = safe_multi_account_id(&max_signatories, 50).unwrap();
        assert!(curve25519::rejects_legacy_public_keys(&max_account));

        let mut over_max = [[0_u8; 32]; MAX_SAFE_MULTISIG_SIGNATORIES + 1];
        for (index, account) in over_max.iter_mut().enumerate() {
            account[31] = u8::try_from(index).unwrap();
        }
        assert_eq!(safe_multi_account_id(&over_max, 2), Err(SafeMultisigError::TooManySignatories));
    }

    #[test]
    fn safe_derivative_and_safe_pure_match_scale_preimages_and_order() {
        let who = [1_u8; 32];
        let index = 7_u16;
        let derived = safe_derivative_account_id(&who, index).unwrap();
        assert!(curve25519::rejects_legacy_public_keys(&derived));
        assert_ne!(derived, derivative_account_id(&who, index));

        let expected_derivative = (0..MAX_SAFE_DERIVATION_ATTEMPTS)
            .map(|attempt| {
                let mut digest = [0_u8; 32];
                Blake2b::<ACCOUNT_ID_BYTES>::hash_parts_public(
                    &[b"\x70subtensor/safe-derivative/v1", &who, &index.to_le_bytes(), &[attempt]],
                    &mut digest,
                );
                digest
            })
            .find(curve25519::rejects_legacy_public_keys)
            .unwrap();
        assert_eq!(derived, expected_derivative);

        let location = Location { block_number: 1, extrinsic_index: 0 };
        let proxy_type = [0_u8];
        let pure = safe_pure_account_id(&who, location, &proxy_type, index).unwrap();
        assert!(curve25519::rejects_legacy_public_keys(&pure));
        assert_ne!(pure, pure_account_id(&who, location, &proxy_type, index));

        let expected_pure = (0..MAX_SAFE_DERIVATION_ATTEMPTS)
            .map(|attempt| {
                let mut digest = [0_u8; 32];
                Blake2b::<ACCOUNT_ID_BYTES>::hash_parts_public(
                    &[
                        b"\x58subtensor/safe-pure/v1",
                        &who,
                        &proxy_type,
                        &index.to_le_bytes(),
                        &location.block_number.to_le_bytes(),
                        &location.extrinsic_index.to_le_bytes(),
                        &[attempt],
                    ],
                    &mut digest,
                );
                digest
            })
            .find(curve25519::rejects_legacy_public_keys)
            .unwrap();
        assert_eq!(pure, expected_pure);
    }

    #[test]
    fn safe_pure_order_differs_from_legacy_and_derivative_advances_past_on_curve() {
        let who = [1_u8; 32];
        let index = 7_u16;
        let location = Location { block_number: 1, extrinsic_index: 0 };
        let proxy_type = [0_u8];
        let pure = safe_pure_account_id(&who, location, &proxy_type, index).unwrap();

        let swapped_pure = (0..MAX_SAFE_DERIVATION_ATTEMPTS)
            .map(|attempt| {
                let mut digest = [0_u8; 32];
                Blake2b::<ACCOUNT_ID_BYTES>::hash_parts_public(
                    &[
                        b"\x58subtensor/safe-pure/v1",
                        &who,
                        &location.block_number.to_le_bytes(),
                        &location.extrinsic_index.to_le_bytes(),
                        &proxy_type,
                        &index.to_le_bytes(),
                        &[attempt],
                    ],
                    &mut digest,
                );
                digest
            })
            .find(curve25519::rejects_legacy_public_keys)
            .unwrap();
        assert_ne!(pure, swapped_pure);

        let mut saw_retry = false;
        for sweep_index in 0_u16..128 {
            let account = safe_derivative_account_id(&[42_u8; 32], sweep_index).unwrap();
            assert!(curve25519::rejects_legacy_public_keys(&account));
            assert_eq!(account, safe_derivative_account_id(&[42_u8; 32], sweep_index).unwrap());
            let mut attempt_zero = [0_u8; 32];
            Blake2b::<ACCOUNT_ID_BYTES>::hash_parts_public(
                &[
                    b"\x70subtensor/safe-derivative/v1",
                    &[42_u8; 32],
                    &sweep_index.to_le_bytes(),
                    &[0_u8],
                ],
                &mut attempt_zero,
            );
            if account != attempt_zero {
                assert!(!curve25519::rejects_legacy_public_keys(&attempt_zero));
                saw_retry = true;
            }
        }
        assert!(saw_retry);
    }

    #[test]
    fn safe_derivation_exhaustion_checks_exact_64_attempts_and_fails_closed() {
        let mut seen = [0_u8; 64];
        assert_eq!(seen.len(), usize::from(MAX_SAFE_DERIVATION_ATTEMPTS));
        let mut count = 0_usize;
        let result = derive_safe_with(|attempt| {
            seen[count] = attempt;
            count += 1;
            [0_u8; ACCOUNT_ID_BYTES]
        });
        assert_eq!(result, Err(SafeAccountError::DerivationExhausted));
        assert_eq!(count, usize::from(MAX_SAFE_DERIVATION_ATTEMPTS));
        for (index, byte) in seen.iter().enumerate() {
            assert_eq!(usize::from(*byte), index);
        }
    }
}
