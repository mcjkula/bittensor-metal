//! The EVM key association of Subtensor: an EIP-191 message over a hotkey and a block number,
//! its recoverable signature with v of 27 to 30, and the address that signed it.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::keccak::{self, Keccak256};
use bittensor_crypto::secp256k1::PrivateKey;
use bittensor_crypto::secp256k1::ecdsa::{self, RecoverError, SignError};
use bittensor_crypto::secp256k1::scalar::{self, DecodeError, Scalar};
use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroizing;

use crate::{h160, signature};

/// Bytes of a hotkey: an account id.
pub const HOTKEY_BYTES: usize = 32;

/// The EIP-191 prefix of a signed message of 64 bytes.
const EIP191_PREFIX: [u8; 28] = *b"\x19Ethereum Signed Message:\n64";

/// The offset Ethereum adds to a recovery id to form v.
const V_OFFSET: u8 = 27;

const _: () = assert!(
    keccak::DIGEST_256_BYTES == ecdsa::MESSAGE_HASH_BYTES,
    "the message hash is a Keccak-256 digest"
);

/// Reasons an association signature names no address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecoverAddressError {
    /// r or s is not below the group order.
    InvalidScalar(DecodeError),
    /// The signature recovers no public key.
    InvalidSignature(RecoverError),
}

impl From<DecodeError> for RecoverAddressError {
    // laws: unverified -- wraps foreign bittensor_crypto scalar decode error
    fn from(source: DecodeError) -> Self {
        Self::InvalidScalar(source)
    }
}

impl From<RecoverError> for RecoverAddressError {
    // laws: unverified -- wraps foreign bittensor_crypto recovery error
    fn from(source: RecoverError) -> Self {
        Self::InvalidSignature(source)
    }
}

impl fmt::Display for RecoverAddressError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidScalar(_) => "association signature scalar is invalid",
            Self::InvalidSignature(_) => "association signature recovers no address",
        })
    }
}

impl Error for RecoverAddressError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidScalar(source) => Some(source),
            Self::InvalidSignature(source) => Some(source),
        }
    }
}

// laws: unverified -- hashes EIP-191 association message via bittensor_crypto Keccak256
/// The Keccak-256 of the EIP-191 message that associates `hotkey` at `block_number`.
// reason: kept out of line so that the sponge is not in the frame of a signer while it signs:
// on Cortex-M33 the association sign peaked at 3,832 bytes of stack with it inline.
#[inline(never)]
#[must_use]
pub fn message_hash(
    hotkey: &[u8; HOTKEY_BYTES],
    block_number: u64,
) -> [u8; keccak::DIGEST_256_BYTES] {
    let mut block_hash = [0_u8; keccak::DIGEST_256_BYTES];
    Keccak256::hash_public(&block_number.to_le_bytes(), &mut block_hash);
    let mut digest = [0_u8; keccak::DIGEST_256_BYTES];
    let mut keccak = Keccak256::EMPTY;
    keccak.update_public(&EIP191_PREFIX);
    keccak.update_public(hotkey);
    keccak.update_public(&block_hash);
    keccak.finalize_public(&mut digest);
    digest
}

// laws: unverified -- runs secp256k1 signing under bittensor_timing data-independent barrier
/// Signs the association of `hotkey` at `block_number` with `private_key` into `signature`: r,
/// s, then v of 27 to 30. Nothing is written on failure.
///
/// # Errors
///
/// [`SignError::InvalidPrivateKey`] when the key is zero, or not below the group order.
// reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
#[inline(never)]
pub fn sign(
    hotkey: &[u8; HOTKEY_BYTES],
    block_number: u64,
    private_key: &PrivateKey,
    signature: &mut [u8; ecdsa::SIGNATURE_BYTES],
) -> Result<(), SignError> {
    // Declared first, the guard is dropped last: the scalar is wiped where it lies before the
    // timing mode is restored.
    let _timing_guard = DataIndependentTiming::enable();
    let decoded = h160::private_scalar(private_key);
    let Ok(scalar) = &decoded else { return Err(SignError::InvalidPrivateKey) };
    let signed = ecdsa::sign(scalar, &message_hash(hotkey, block_number), ecdsa::MAX_RECOVERY_ID)?;
    let (scalars, recovery) = signature.as_chunks_mut::<{ scalar::ENCODED_BYTES }>();
    // reason: the encoding is two scalars, r then s, and one byte after them.
    for (slot, part) in scalars.iter_mut().zip([&signed.r_scalar, &signed.s_scalar]) {
        *slot = part.encode();
    }
    // A recovery id is at most MAX_RECOVERY_ID, so the sum never wraps.
    for byte in recovery {
        *byte = signed.recovery_id.wrapping_add(V_OFFSET);
    }
    Ok(())
}

// laws: unverified -- recovers secp256k1 public key via bittensor_crypto and zeroize
/// The address whose association of `hotkey` at `block_number` is `signature`; v may be the
/// recovery id or the recovery id plus 27.
pub fn recover(
    hotkey: &[u8; HOTKEY_BYTES],
    block_number: u64,
    signature: &[u8; ecdsa::SIGNATURE_BYTES],
) -> Result<[u8; h160::ADDRESS_BYTES], RecoverAddressError> {
    let (r_bytes, s_bytes, v_byte) = signature::split(signature);
    let r_scalar = Scalar::decode(r_bytes)?;
    let s_scalar = Scalar::decode(s_bytes)?;
    let recovery_id = v_byte.checked_sub(V_OFFSET).unwrap_or(v_byte);
    let hash = message_hash(hotkey, block_number);
    let public_key = Zeroizing::new(ecdsa::recover(&hash, &r_scalar, &s_scalar, recovery_id)?);
    Ok(h160::from_affine(&public_key))
}

#[cfg(test)]
mod tests {
    use bittensor_crypto::hash;

    use super::*;
    use crate::tests;

    /// The address of the uncompressed public key `hex_text`, hashed here with Keccak-256.
    fn address_of(hex_text: &str) -> [u8; h160::ADDRESS_BYTES] {
        let public_key: [u8; 65] = tests::hex(hex_text);
        let mut digest = [0_u8; keccak::DIGEST_256_BYTES];
        hash::keccak_256(&public_key[1..], &mut digest);
        <[u8; h160::ADDRESS_BYTES]>::try_from(&digest[12..]).unwrap()
    }

    /// The signature r = 2, s = 1, with `v_byte` after them.
    fn small_signature(v_byte: u8) -> [u8; ecdsa::SIGNATURE_BYTES] {
        let mut signature = [0_u8; ecdsa::SIGNATURE_BYTES];
        signature[31] = 2;
        signature[63] = 1;
        signature[64] = v_byte;
        signature
    }

    #[test]
    fn recover_admits_raw_and_normalized_two_bit_recovery_ids() {
        let hotkey: [u8; HOTKEY_BYTES] = {
            let mut key = [0_u8; HOTKEY_BYTES];
            key[0] = 2;
            key
        };
        let even = address_of(
            "0424973cc626c4563cf7df774e36bad5a919ae998f3f6369c497e82c2a893dec4690a076b5639291537960507a5a63af4c890cda250a06b2d2e918f65698f2674f",
        );
        let odd = address_of(
            "04470195e1b20b02fdc9d5ceab2e33c0a1ea91ea3c2e4ae0f8a2f7a0f4147fc545859db49f250dca2b2bb66e536bfd1f790c5fead743682fab3cf16ca7e4932bc5",
        );
        for v_byte in [2, 29] {
            assert_eq!(recover(&hotkey, 99, &small_signature(v_byte)), Ok(even));
        }
        for v_byte in [3, 30] {
            assert_eq!(recover(&hotkey, 99, &small_signature(v_byte)), Ok(odd));
        }
        for v_byte in [4, 26, 31, 255] {
            assert_eq!(
                recover(&hotkey, 99, &small_signature(v_byte)),
                Err(RecoverAddressError::InvalidSignature(RecoverError::InvalidSignature))
            );
        }
    }

    #[test]
    fn recover_rejects_scalars_at_the_group_order() {
        let mut signature = small_signature(27);
        signature[..32].fill(0xFF);
        assert_eq!(
            recover(&[0; HOTKEY_BYTES], 1, &signature),
            Err(RecoverAddressError::InvalidScalar(DecodeError::NonCanonical))
        );
        let mut high_s = small_signature(27);
        high_s[32..64].fill(0xFF);
        assert_eq!(
            recover(&[0; HOTKEY_BYTES], 1, &high_s),
            Err(RecoverAddressError::InvalidScalar(DecodeError::NonCanonical))
        );
    }

    #[test]
    fn sign_rejects_a_zero_private_key() {
        let key = PrivateKey::ZERO;
        let mut signature = [0xA5; ecdsa::SIGNATURE_BYTES];
        assert_eq!(
            sign(&[0; HOTKEY_BYTES], 1, &key, &mut signature),
            Err(SignError::InvalidPrivateKey)
        );
        assert_eq!(signature, [0xA5; ecdsa::SIGNATURE_BYTES]);
    }
}
