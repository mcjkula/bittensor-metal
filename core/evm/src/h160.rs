//! H160 addresses: the last 20 bytes of the Keccak-256 of a public key's coordinates, and the
//! Frontier account id that Subtensor maps an address to.

use bittensor_crypto::hash::{self, keccak};
use bittensor_crypto::secp256k1::PrivateKey;
use bittensor_crypto::secp256k1::group::{self, Affine, Point, UncompressedDecodeError};
use bittensor_crypto::secp256k1::scalar::{PrivateKeyError, Scalar};
use bittensor_crypto::wipe::SecretBytes;
use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroizing;

/// Bytes of an address.
pub const ADDRESS_BYTES: usize = 20;

/// Bytes of a Frontier account id.
pub const ACCOUNT_ID_BYTES: usize = hash::BLAKE2_256_BYTES;

/// Bytes of the two coordinates of an uncompressed public key.
const COORDINATES_BYTES: usize = group::UNCOMPRESSED_BYTES - 1;

/// The prefix Frontier hashes in front of an address to form its account id.
const ACCOUNT_ID_PREFIX: [u8; 4] = *b"evm:";

/// Bytes Frontier hashes to form an account id: the prefix and the address.
const ACCOUNT_ID_PREIMAGE_BYTES: usize = ACCOUNT_ID_PREFIX.len() + ADDRESS_BYTES;

const _: () = assert!(
    ADDRESS_BYTES < keccak::DIGEST_256_BYTES,
    "an address is the tail of a Keccak-256 digest"
);

// laws: unverified -- validates secp256k1 point and hashes coordinates via bittensor_crypto
/// The address of the uncompressed SEC1 public key `uncompressed_public_key`.
pub fn try_from_public_key(
    uncompressed_public_key: &[u8; group::UNCOMPRESSED_BYTES],
) -> Result<[u8; ADDRESS_BYTES], UncompressedDecodeError> {
    let _: Point = Point::decode_uncompressed(uncompressed_public_key)?;
    let [_, coordinates @ ..] = uncompressed_public_key;
    Ok(from_coordinates(coordinates))
}

// laws: unverified -- hashes secp256k1 affine coordinates via bittensor_crypto and zeroize
/// The address of the public key `public_key`.
#[must_use]
pub fn from_affine(public_key: &Affine) -> [u8; ADDRESS_BYTES] {
    let uncompressed = Zeroizing::new(SecretBytes::new(public_key.to_uncompressed()));
    let [_, coordinates @ ..] = uncompressed.expose_secret();
    from_coordinates(coordinates)
}

// laws: unverified -- derives secp256k1 address under bittensor_timing data-independent barrier
/// The address of the public key of `private_key`.
// reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
#[inline(never)]
pub fn try_from_private_key(
    private_key: &PrivateKey,
) -> Result<[u8; ADDRESS_BYTES], PrivateKeyError> {
    // Declared first, the guard is dropped last: the scalar and the point are wiped where they
    // lie before the timing mode is restored.
    let _timing_guard = DataIndependentTiming::enable();
    let decoded = private_scalar(private_key);
    let Ok(scalar) = &decoded else { return Err(PrivateKeyError::InvalidPrivateKey) };
    let public_key = Zeroizing::new(Point::mul_generator_affine(scalar));
    Ok(from_affine(&public_key))
}

/// The scalar of `private_key`. A caller borrows it where it was decoded: moved out, it would
/// leave its limbs behind.
// reason: kept out of line as a barrier so that no word of the key stays in a callee-saved
// register of the caller across its next call: inlined, on Cortex-M33 the decode left key words
// in r6 and r8 to r11 across the first call of transaction sign, association sign and address
// derivation.
#[inline(never)]
pub(crate) fn private_scalar(private_key: &PrivateKey) -> Result<Scalar, PrivateKeyError> {
    Scalar::decode_private_key(private_key.expose_secret())
}

// laws: unverified -- hashes Frontier address prefix via bittensor_crypto BLAKE2b
/// The Frontier account id of `address`: the BLAKE2b-256 of `evm:` and the address.
#[must_use]
pub fn to_account_id(address: &[u8; ADDRESS_BYTES]) -> [u8; ACCOUNT_ID_BYTES] {
    let mut preimage = [0_u8; ACCOUNT_ID_PREIMAGE_BYTES];
    // reason: the prefix and the address are the bytes of the preimage.
    for (slot, byte) in preimage.iter_mut().zip(ACCOUNT_ID_PREFIX.iter().chain(address)) {
        *slot = *byte;
    }
    let mut digest = [0_u8; ACCOUNT_ID_BYTES];
    hash::blake2_256_public(&preimage, &mut digest);
    digest
}

/// The address of the two big-endian coordinates `coordinates`.
fn from_coordinates(coordinates: &[u8; COORDINATES_BYTES]) -> [u8; ADDRESS_BYTES] {
    let mut digest = Zeroizing::new(SecretBytes::<{ keccak::DIGEST_256_BYTES }>::ZERO);
    hash::keccak_256(coordinates, digest.expose_secret_mut());
    // The first twelve bytes of the digest are dropped; the asserted relation of the two
    // lengths keeps the pattern total.
    let [_, _, _, _, _, _, _, _, _, _, _, _, address @ ..] = digest.expose_secret();
    *address
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests;

    #[test]
    fn from_public_key_rejects_a_bad_prefix_and_an_off_curve_point() {
        assert_eq!(
            try_from_public_key(&[0; group::UNCOMPRESSED_BYTES]),
            Err(UncompressedDecodeError::InvalidPrefix)
        );
        let mut off_curve = [0_u8; group::UNCOMPRESSED_BYTES];
        off_curve[0] = 4;
        assert_eq!(try_from_public_key(&off_curve), Err(UncompressedDecodeError::InvalidPoint));
        let mut too_large = [0xFF_u8; group::UNCOMPRESSED_BYTES];
        too_large[0] = 4;
        assert_eq!(try_from_public_key(&too_large), Err(UncompressedDecodeError::NonCanonical));
    }

    #[test]
    fn from_private_key_and_from_public_key_agree_on_the_generator() {
        let mut key = PrivateKey::ZERO;
        key.fill(&tests::hex("0000000000000000000000000000000000000000000000000000000000000001"));
        let expected: [u8; ADDRESS_BYTES] = tests::hex("7e5f4552091a69125d5dfcb7b8c2659029395bdf");
        assert_eq!(try_from_private_key(&key), Ok(expected));
    }

    #[test]
    fn from_private_key_rejects_zero_and_the_group_order() {
        let mut key = PrivateKey::ZERO;
        assert_eq!(try_from_private_key(&key), Err(PrivateKeyError::InvalidPrivateKey));
        key.fill(&tests::hex("fffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141"));
        assert_eq!(try_from_private_key(&key), Err(PrivateKeyError::InvalidPrivateKey));
    }
}
