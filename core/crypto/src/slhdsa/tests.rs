use super::*;

#[test]
fn wots_digits_and_fors_indices_match_spec_boundaries() {
    let all_zero = [0_u8; 16];
    let digits = tree::wots_digits(all_zero);
    // All 32 message nibbles are 0, checksum = 32 * 15 = 480 = 0x1E0 -> [1, 14, 0].
    assert_eq!(&digits[..32], &[0_u8; 32]);
    assert_eq!(&digits[32..], &[1_u8, 14, 0]);

    let all_ff = [0xFF_u8; 16];
    let digits_ff = tree::wots_digits(all_ff);
    assert_eq!(&digits_ff[..32], &[15_u8; 32]);
    assert_eq!(&digits_ff[32..], &[0_u8, 0, 0]);

    let md = [
        0xAB, 0xCD, 0xEF, 0x00, 0x00, 0x00, 0xFF, 0xFF, 0xFF, 0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC,
        0xDE, 0xF0, 0x12, 0x34, 0x56, 0x78,
    ];
    let indices = tree::fors_indices(&md);
    assert_eq!(indices[0], 0xABC);
    assert_eq!(indices[1], 0xDEF);
    assert_eq!(indices[2], 0x000);
    assert_eq!(indices[3], 0x000);
    assert_eq!(indices[4], 0xFFF);
    assert_eq!(indices[5], 0xFFF);
    assert_eq!(indices[12], 0x345);
    assert_eq!(indices[13], 0x678);
}

#[test]
fn keygen_sign_verify_round_trip_and_tamper_rejection() {
    let seed = [0x5A_u8; SEED_BYTES];
    let mut public_key = VerifyingKey::ZERO;
    let mut secret_key = SigningKey::ZERO;
    SigningKey::generate_into(&seed, &mut public_key, &mut secret_key);
    assert_eq!(secret_key.verifying_key(), public_key);

    let context = b"bittensor/pq-keys/v1/transaction";
    let message = b"slh-dsa-shake-128s-round-trip";
    let mut signature = [0_u8; SIGNATURE_BYTES];
    secret_key.sign_deterministic(context, message, &mut signature).unwrap();
    assert!(public_key.verify(context, message, &signature));

    let mut hedged_sig = [0_u8; SIGNATURE_BYTES];
    secret_key.sign_hedged(context, message, [0x99_u8; RND_BYTES], &mut hedged_sig).unwrap();
    assert_ne!(hedged_sig, signature);
    assert!(public_key.verify(context, message, &hedged_sig));

    let mut bad_sig = signature;
    bad_sig[0] ^= 1;
    assert!(!public_key.verify(context, message, &bad_sig));

    let mut bad_sig_tail = signature;
    bad_sig_tail[SIGNATURE_BYTES - 1] ^= 1;
    assert!(!public_key.verify(context, message, &bad_sig_tail));

    assert!(!public_key.verify(b"wrong-ctx", message, &signature));
    assert!(!public_key.verify(context, b"wrong-msg", &signature));

    let long_ctx = [0_u8; MAX_CONTEXT_BYTES + 1];
    assert_eq!(
        secret_key.sign_deterministic(&long_ctx, message, &mut bad_sig),
        Err(SignError::ContextTooLong)
    );
    assert_eq!(bad_sig, [0_u8; SIGNATURE_BYTES]);
    assert!(!public_key.verify(&long_ctx, message, &signature));
}
