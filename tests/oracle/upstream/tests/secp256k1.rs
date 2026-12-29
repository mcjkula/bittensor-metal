//! `bittensor_crypto::secp256k1` against k256 0.13.4 on drawn private keys and message hashes: compressed
//! public keys, low-S signatures and recovery ids byte for byte, public-key recovery, and the
//! RFC 6979 nonce of rfc6979 0.4.0 through the r it commits to. Recovery of a high s is
//! compared through its low-S twin, since k256 rejects high-S signatures.

use bittensor_crypto::secp256k1::ecdsa::{self, RecoverError};
use bittensor_crypto::secp256k1::group::Point;
use bittensor_crypto::secp256k1::scalar::Scalar;
use bittensor_crypto::secp256k1::{self, PrivateKey};
use k256::FieldBytes;
use k256::ecdsa::{RecoveryId, SigningKey, VerifyingKey};
use k256::sha2::Sha256;
use testing::SplitMix64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x5EC2_5611_0000_0004;
const DRAWS: usize = 400;

/// The group order n, big-endian.
const ORDER: [u8; 32] = [
    0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFE,
    0xBA, 0xAE, 0xDC, 0xE6, 0xAF, 0x48, 0xA0, 0x3B, 0xBF, 0xD2, 0x5E, 0x8C, 0xD0, 0x36, 0x41, 0x41,
];

fn draw_bytes<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0_u8; N];
    for chunk in bytes.chunks_mut(8) {
        let word = random.draw().to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
    bytes
}

/// A drawn private key that both implementations accept.
fn draw_key(random: &mut SplitMix64) -> ([u8; 32], SigningKey) {
    loop {
        let bytes: [u8; 32] = draw_bytes(random);
        if let Ok(key) = SigningKey::from_bytes(&FieldBytes::from(bytes)) {
            return (bytes, key);
        }
    }
}

#[test]
fn public_keys_signatures_and_recovery_ids_agree() {
    let mut random = SplitMix64::new(SEED);
    for _ in 0..DRAWS {
        let (key_bytes, theirs) = draw_key(&mut random);
        let hash: [u8; 32] = draw_bytes(&mut random);
        let mut private_key = PrivateKey::ZERO;
        private_key.fill(&key_bytes);
        let public_key = secp256k1::public_key(&private_key).unwrap();
        let output = secp256k1::sign_with_public_key(&private_key, &hash).unwrap();
        let signature = secp256k1::sign(&private_key, &hash).unwrap();
        drop(private_key);
        let expected_public = theirs.verifying_key().to_encoded_point(true);
        assert_eq!(&public_key[..], expected_public.as_bytes());
        assert_eq!(output.public_key, public_key);
        let (dalek_signature, recovery_id) = theirs.sign_prehash_recoverable(&hash).unwrap();
        let encoded = signature.encode();
        assert_eq!(&encoded[..64], &dalek_signature.to_bytes()[..]);
        assert_eq!(encoded[64], recovery_id.to_byte());
        assert_eq!(output.signature.encode(), encoded);
        assert!(dalek_signature.normalize_s().is_none(), "k256 signs low-S");

        let recovered =
            ecdsa::recover(&hash, &signature.r_scalar, &signature.s_scalar, signature.recovery_id)
                .unwrap();
        let theirs_recovered =
            VerifyingKey::recover_from_prehash(&hash, &dalek_signature, recovery_id).unwrap();
        assert_eq!(
            &recovered.to_uncompressed()[..],
            theirs_recovered.to_encoded_point(false).as_bytes()
        );
    }
}

#[test]
fn recovery_of_drawn_signatures_agrees_including_failures() {
    let mut random = SplitMix64::new(SEED ^ 1);
    for _ in 0..DRAWS {
        let hash: [u8; 32] = draw_bytes(&mut random);
        let r_bytes: [u8; 32] = draw_bytes(&mut random);
        let s_bytes: [u8; 32] = draw_bytes(&mut random);
        let recovery_id = random.draw().to_le_bytes()[0] & 3;
        let (Ok(r_scalar), Ok(s_scalar)) = (Scalar::decode(&r_bytes), Scalar::decode(&s_bytes))
        else {
            continue;
        };
        let ours = ecdsa::recover(&hash, &r_scalar, &s_scalar, recovery_id);
        // k256 verifies the recovered key and so rejects a high s, which the crate recovers as
        // the EVM's ecrecover does; (r, n - s) with the parity bit flipped names the same key.
        let (theirs_s, theirs_id) = if s_scalar.is_low_s() {
            (s_bytes, recovery_id)
        } else {
            (s_scalar.negate().encode(), recovery_id ^ 1)
        };
        let theirs =
            k256::ecdsa::Signature::from_scalars(r_bytes, theirs_s).and_then(|signature| {
                VerifyingKey::recover_from_prehash(
                    &hash,
                    &signature,
                    RecoveryId::from_byte(theirs_id).unwrap(),
                )
            });
        match (ours, theirs) {
            (Ok(point), Ok(key)) => {
                assert_eq!(&point.to_uncompressed()[..], key.to_encoded_point(false).as_bytes());
            }
            (Err(RecoverError::InvalidSignature), Err(_)) => {}
            (ours, theirs) => panic!("ours {:?}, theirs {:?}", ours.is_ok(), theirs.is_ok()),
        }
    }
}

#[test]
fn the_rfc_6979_nonce_is_the_one_r_commits_to() {
    let mut random = SplitMix64::new(SEED ^ 2);
    for _ in 0..DRAWS {
        let (key_bytes, _) = draw_key(&mut random);
        let hash: [u8; 32] = draw_bytes(&mut random);
        let reduced = Scalar::reduce(&hash).encode();
        let nonce = rfc6979::generate_k::<Sha256, _>(
            &FieldBytes::from(key_bytes),
            &FieldBytes::from(ORDER),
            &FieldBytes::from(reduced),
            &[],
        );
        let nonce_bytes: [u8; 32] = nonce.into();
        let nonce_scalar = Scalar::decode(&nonce_bytes).unwrap();
        let nonce_point = Point::mul_generator_affine(&nonce_scalar).to_compressed();
        let mut x_bytes = [0_u8; 32];
        x_bytes.copy_from_slice(&nonce_point[1..]);
        let mut private_key = PrivateKey::ZERO;
        private_key.fill(&key_bytes);
        let signature = secp256k1::sign(&private_key, &hash).unwrap();
        drop(private_key);
        assert_eq!(signature.r_scalar.encode(), Scalar::reduce(&x_bytes).encode());
    }
}

#[test]
fn private_keys_outside_the_group_are_rejected_by_both() {
    let mut beyond = ORDER;
    beyond[31] = beyond[31].wrapping_add(1);
    for bytes in [[0_u8; 32], ORDER, beyond, [0xFF; 32]] {
        assert!(SigningKey::from_bytes(&FieldBytes::from(bytes)).is_err());
        let mut private_key = PrivateKey::ZERO;
        private_key.fill(&bytes);
        assert!(secp256k1::sign(&private_key, &[1; 32]).is_err());
        assert!(secp256k1::public_key(&private_key).is_err());
    }
}
