//! `bittensor_crypto::ed25519` against ed25519-dalek 2.2.0: public keys and signatures byte for byte on
//! drawn seeds and messages, verification of valid and tampered signatures, and the cases where
//! the cofactored ZIP-215 equation of the crate and dalek's `verify_strict` part by design.

use bittensor_crypto::ed25519::{self, PublicKey, Seed, Signature, VerifyError};
use ed25519_dalek::{Signer, SigningKey, Verifier, VerifyingKey};
use testing::SplitMix64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0xED25_5190_0000_0004;
const DRAWS: usize = 400;
const MAX_DRAWN_LEN: u64 = 300;

/// The encoding of the identity point.
const IDENTITY: [u8; 32] = {
    let mut bytes = [0_u8; 32];
    bytes[0] = 1;
    bytes
};

/// The encoding of a point of order 8, from the ZIP-215 small-order set.
const ORDER_EIGHT: [u8; 32] = [
    0xC7, 0x17, 0x6A, 0x70, 0x3D, 0x4D, 0xD8, 0x4F, 0xBA, 0x3C, 0x0B, 0x76, 0x0D, 0x10, 0x67, 0x0F,
    0x2A, 0x20, 0x53, 0xFA, 0x2C, 0x39, 0xCC, 0xC6, 0x4E, 0xC7, 0xFD, 0x77, 0x92, 0xAC, 0x03, 0x7A,
];

fn draw_bytes<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0_u8; N];
    for chunk in bytes.chunks_mut(8) {
        let word = random.draw().to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
    bytes
}

fn draw_vec(random: &mut SplitMix64) -> Vec<u8> {
    let len = usize::try_from(random.draw() % MAX_DRAWN_LEN).unwrap();
    (0..len).map(|_| random.draw().to_le_bytes()[0]).collect()
}

fn ours_verify(
    signature: &[u8; 64],
    public_key: &[u8; 32],
    message: &[u8],
) -> Result<bool, VerifyError> {
    ed25519::verify(&Signature { bytes: *signature }, &PublicKey { bytes: *public_key }, message)
}

#[test]
fn public_keys_and_signatures_agree_byte_for_byte() {
    let mut random = SplitMix64::new(SEED);
    for _ in 0..DRAWS {
        let seed_bytes: [u8; 32] = draw_bytes(&mut random);
        let message = draw_vec(&mut random);
        let mut seed = Seed::ZERO;
        seed.fill(&seed_bytes);
        let theirs = SigningKey::from_bytes(&seed_bytes);
        let public_key = seed.public_key();
        assert_eq!(public_key.bytes, theirs.verifying_key().to_bytes());
        let signature = seed.sign(&message).unwrap();
        assert_eq!(signature.bytes, theirs.sign(&message).to_bytes());
        let output = seed.sign_with_public_key(&message).unwrap();
        assert_eq!(
            (output.signature.bytes, output.public_key.bytes),
            (signature.bytes, public_key.bytes)
        );
        let verifying = theirs.verifying_key();
        let dalek_signature = ed25519_dalek::Signature::from_bytes(&signature.bytes);
        assert!(verifying.verify_strict(&message, &dalek_signature).is_ok());
        assert_eq!(ours_verify(&signature.bytes, &public_key.bytes, &message), Ok(true));
    }
}

#[test]
fn tampered_signatures_and_messages_are_rejected_by_both() {
    let mut random = SplitMix64::new(SEED ^ 1);
    for _ in 0..DRAWS {
        let seed_bytes: [u8; 32] = draw_bytes(&mut random);
        let mut message = draw_vec(&mut random);
        message.push(0);
        let theirs = SigningKey::from_bytes(&seed_bytes);
        let public_key = theirs.verifying_key().to_bytes();
        let mut signature = theirs.sign(&message).to_bytes();
        let bit = usize::try_from(random.draw() % 512).unwrap();
        signature[bit / 8] ^= 1 << (bit % 8);
        let dalek_signature = ed25519_dalek::Signature::from_bytes(&signature);
        let dalek = theirs.verifying_key().verify(&message, &dalek_signature).is_ok();
        let ours = ours_verify(&signature, &public_key, &message);
        assert!(!dalek, "bit {bit}");
        assert!(!matches!(ours, Ok(true)), "bit {bit}");
        let untouched = theirs.sign(&message).to_bytes();
        let last = message.len() - 1;
        message[last] ^= 1;
        assert_eq!(ours_verify(&untouched, &public_key, &message), Ok(false));
        let dalek_untouched = ed25519_dalek::Signature::from_bytes(&untouched);
        assert!(theirs.verifying_key().verify(&message, &dalek_untouched).is_err());
    }
}

#[test]
fn non_canonical_responses_are_rejected_by_both() {
    let theirs = SigningKey::from_bytes(&[9; 32]);
    let public_key = theirs.verifying_key().to_bytes();
    let mut signature = theirs.sign(b"abc").to_bytes();
    // S + L, still below 2^256: the same scalar, not canonically encoded.
    let order: [u8; 32] = [
        0xED, 0xD3, 0xF5, 0x5C, 0x1A, 0x63, 0x12, 0x58, 0xD6, 0x9C, 0xF7, 0xA2, 0xDE, 0xF9, 0xDE,
        0x14, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10,
    ];
    let mut carry = 0_u16;
    for (slot, add) in signature[32..].iter_mut().zip(order) {
        let sum = u16::from(*slot) + u16::from(add) + carry;
        *slot = sum.to_le_bytes()[0];
        carry = sum >> 8;
    }
    assert_eq!(carry, 0);
    assert_eq!(ours_verify(&signature, &public_key, b"abc"), Err(VerifyError::NonCanonical));
    let dalek_signature = ed25519_dalek::Signature::from_bytes(&signature);
    assert!(theirs.verifying_key().verify(b"abc", &dalek_signature).is_err());
    assert!(theirs.verifying_key().verify_strict(b"abc", &dalek_signature).is_err());
}

#[test]
fn small_order_keys_and_commitments_part_from_verify_strict() {
    // With S = 0 and a public key and R of small order, [8](S B - k A - R) is the identity for
    // every message: ZIP-215 accepts, and `verify_strict` rejects the weak key.
    for (public_key, commitment) in
        [(IDENTITY, IDENTITY), (ORDER_EIGHT, IDENTITY), (IDENTITY, ORDER_EIGHT)]
    {
        let mut signature = [0_u8; 64];
        signature[..32].copy_from_slice(&commitment);
        assert_eq!(ours_verify(&signature, &public_key, b"zip215"), Ok(true));
        let verifying = VerifyingKey::from_bytes(&public_key).unwrap();
        assert!(verifying.is_weak());
        let dalek_signature = ed25519_dalek::Signature::from_bytes(&signature);
        assert!(verifying.verify_strict(b"zip215", &dalek_signature).is_err());
    }
}

#[test]
fn a_public_key_that_is_no_point_is_rejected_by_both() {
    // y = 2 has no x on the curve.
    let mut public_key = [0_u8; 32];
    public_key[0] = 2;
    assert!(VerifyingKey::from_bytes(&public_key).is_err());
    assert_eq!(ours_verify(&[0; 64], &public_key, b""), Err(VerifyError::InvalidPublicKey));
}
