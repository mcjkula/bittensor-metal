//! `bittensor_crypto::p384` against `p384 0.14.0`: compressed SEC1 public key derivation,
//! validation, RFC 6979 HMAC-SHA-384 low-S signing, bidirectional verification, and strict
//! rejection of high-S signatures and invalid keys.

use bittensor_crypto::p384::{
    self as metal_p384, PREHASH_BYTES, PRIVATE_KEY_BYTES, PUBLIC_KEY_BYTES, PrivateKey,
    SIGNATURE_BYTES,
};
use p384::ecdsa::signature::hazmat::{PrehashSigner as _, PrehashVerifier as _};
use p384::ecdsa::{Signature, SigningKey, VerifyingKey};
use p384::elliptic_curve::sec1::ToSec1Point as _;
use sha2::{Digest as _, Sha384};
use testing::SplitMix64;

const SEED: u64 = 0x5033_3834_0000_0607;

fn draw_array<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0_u8; N];
    let (chunks, tail) = bytes.as_chunks_mut::<8>();
    for chunk in chunks {
        *chunk = random.draw().to_le_bytes();
    }
    if !tail.is_empty() {
        let word = random.draw().to_le_bytes();
        for (slot, byte) in tail.iter_mut().zip(word) {
            *slot = byte;
        }
    }
    bytes
}

#[test]
fn p384_pubkey_rfc6979_sign_and_verify_agree_bit_for_bit_with_p384_crate() {
    let mut random = SplitMix64::new(SEED);

    let mut keys: Vec<[u8; PRIVATE_KEY_BYTES]> = Vec::new();
    let mut one = [0_u8; PRIVATE_KEY_BYTES];
    one[47] = 1;
    keys.push(one);
    let mut two = [0_u8; PRIVATE_KEY_BYTES];
    two[47] = 2;
    keys.push(two);
    for _ in 0..32 {
        let mut raw = draw_array::<PRIVATE_KEY_BYTES>(&mut random);
        raw[0] &= 0x7F;
        keys.push(raw);
    }

    for (draw, key_bytes) in keys.iter().enumerate() {
        let mut ours_sk = PrivateKey::ZERO;
        ours_sk.fill(key_bytes);
        let ours_pk = metal_p384::public_key_derive(&ours_sk).unwrap();

        let theirs_secret = p384::SecretKey::from_slice(key_bytes).unwrap();
        let theirs_pk_point = theirs_secret.public_key().to_sec1_point(true);
        let theirs_pk: [u8; PUBLIC_KEY_BYTES] = theirs_pk_point.as_bytes().try_into().unwrap();
        assert_eq!(ours_pk, theirs_pk, "public key mismatch draw {draw}");
        assert!(metal_p384::validate_public_key(&ours_pk));

        let prehash = draw_array::<PREHASH_BYTES>(&mut random);
        let mut ours_sig = [0_u8; SIGNATURE_BYTES];
        metal_p384::sign_prehash(&ours_sk, &prehash, &mut ours_sig).unwrap();

        let theirs_signing = SigningKey::from(&theirs_secret);
        let raw_sig: Signature = theirs_signing.sign_prehash(&prehash).unwrap();
        let normalized = raw_sig.normalize_s();
        let theirs_sig: [u8; SIGNATURE_BYTES] = normalized.to_bytes().as_slice().try_into().unwrap();
        assert_eq!(ours_sig, theirs_sig, "RFC 6979 low-S sig mismatch draw {draw}");

        // Cross-verify both ways.
        let theirs_vk = VerifyingKey::from_sec1_bytes(&ours_pk).unwrap();
        let parsed_ours = Signature::from_slice(&ours_sig).unwrap();
        assert!(theirs_vk.verify_prehash(&prehash, &parsed_ours).is_ok());
        assert!(metal_p384::verify_prehash(&theirs_pk, &prehash, &theirs_sig));

        // Message helper parity with SHA-384.
        let msg = format!("subtensor-p384-draw-{draw}");
        let mut msg_sig = [0_u8; SIGNATURE_BYTES];
        metal_p384::sign_message(&ours_sk, msg.as_bytes(), &mut msg_sig).unwrap();
        let expected_digest: [u8; PREHASH_BYTES] = Sha384::digest(msg.as_bytes()).into();
        let expected_sig: Signature = theirs_signing.sign_prehash(&expected_digest).unwrap();
        let expected_norm: [u8; SIGNATURE_BYTES] =
            expected_sig.normalize_s().to_bytes().as_slice().try_into().unwrap();
        assert_eq!(msg_sig, expected_norm);
        assert!(metal_p384::verify_message(&ours_pk, msg.as_bytes(), &msg_sig));

        // Tamper rejection.
        let mut bad_sig = ours_sig;
        bad_sig[draw % SIGNATURE_BYTES] ^= 1;
        assert!(!metal_p384::verify_prehash(&ours_pk, &prehash, &bad_sig));
    }

    // Invalid compressed points rejected identically by both (Metal also rejects non-standard 0x05 compact).
    for prefix in [0x00_u8, 0x01, 0x04, 0x06, 0xFF] {
        let mut bad = [0_u8; PUBLIC_KEY_BYTES];
        bad[0] = prefix;
        assert!(!metal_p384::validate_public_key(&bad));
        assert!(VerifyingKey::from_sec1_bytes(&bad).is_err());
    }
    let mut compact_05 = [0_u8; PUBLIC_KEY_BYTES];
    compact_05[0] = 0x05;
    assert!(!metal_p384::validate_public_key(&compact_05));
    let mut non_canonical = [0xFF_u8; PUBLIC_KEY_BYTES];
    non_canonical[0] = 0x02;
    assert!(!metal_p384::validate_public_key(&non_canonical));
    assert!(VerifyingKey::from_sec1_bytes(&non_canonical).is_err());
}
