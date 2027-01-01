//! `bittensor_crypto::mldsa` against vendored Subtensor `fips204` (ML-DSA-65): key generation, deterministic
//! and hedged pure-mode signing across empty/short/255-byte contexts, bidirectional
//! cross-verification (including `verify_mu`), tampered-input rejection, and all 20 pinned NIST
//! ACVP ML-DSA-65 vectors.

use bittensor_crypto::hash::keccak::Shake256;
use bittensor_crypto::mldsa::{
    self, ContextError, KeygenScratch, MU_BYTES, PUBLIC_KEY_BYTES, RND_BYTES, SECRET_KEY_BYTES,
    SEED_BYTES, SIGNATURE_BYTES, SignError, SignScratch, SigningKey, TR_BYTES, VerifyScratch,
    VerifyingKey, ml44, ml87,
};
use fips204::{ml_dsa_44, ml_dsa_65, ml_dsa_87};
use fips204::traits::{KeyGen as _, SerDes as _, Signer as _, Verifier as _};
use serde_json::Value;
use testing::SplitMix64;

/// Seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x4D4C_4453_4136_3509;

/// Number of drawn keypairs for keygen bit-for-bit parity.
const KEYGEN_DRAWS: usize = 20;

/// Number of drawn signing rounds (each exercised in deterministic and hedged modes).
const SIGN_DRAWS: usize = 16;

/// Pinned NIST ACVP ML-DSA-65 fixture (3 keygen + 2 siggen + 15 sigver = 20 vectors).
const NIST_ACVP_MLDSA65_JSON: &str = include_str!(
    "../../../../references/subtensor/primitives/hashed/tests/fixtures/nist-mldsa65.json"
);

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

fn draw_vec(random: &mut SplitMix64, len: usize) -> Vec<u8> {
    (0..len).map(|_| random.draw().to_le_bytes()[0]).collect()
}

fn hex_nibble(byte: u8) -> u8 {
    match byte {
        b'0'..=b'9' => byte - b'0',
        b'a'..=b'f' => byte - b'a' + 10,
        b'A'..=b'F' => byte - b'A' + 10,
        _ => panic!("invalid hex digit: {byte:#x}"),
    }
}

fn decode_hex_vec(text: &str) -> Vec<u8> {
    let (pairs, rem) = text.as_bytes().as_chunks::<2>();
    assert!(rem.is_empty(), "odd-length hex string");
    let mut out = Vec::with_capacity(pairs.len());
    for pair in pairs {
        out.push((hex_nibble(pair[0]) << 4) | hex_nibble(pair[1]));
    }
    out
}

fn decode_hex_array<const N: usize>(text: &str) -> [u8; N] {
    <[u8; N]>::try_from(decode_hex_vec(text)).expect("decoded hex length matches array size")
}

/// Computes FIPS 204 internal-mode message representative `mu = SHAKE256(tr || M, 64)`.
fn internal_mu(tr: &[u8; TR_BYTES], message: &[u8]) -> [u8; MU_BYTES] {
    let mut xof = Shake256::EMPTY;
    xof.update(tr);
    xof.update(message);
    let mut mu = [0_u8; MU_BYTES];
    xof.reader().squeeze(&mut mu);
    mu
}

#[test]
fn drawn_seeds_keygen_agrees_bit_for_bit_with_fips204() {
    let mut random = SplitMix64::new(SEED);
    let mut scratch = Box::new(KeygenScratch::EMPTY);
    let mut seeds = vec![[0_u8; SEED_BYTES], [0xFF_u8; SEED_BYTES]];
    for _ in 0..KEYGEN_DRAWS {
        seeds.push(draw_array::<SEED_BYTES>(&mut random));
    }

    for (index, seed) in seeds.iter().enumerate() {
        let mut ours_pk = [0_u8; PUBLIC_KEY_BYTES];
        let mut ours_sk = [0_u8; SECRET_KEY_BYTES];
        mldsa::keygen_from_seed(seed, &mut scratch, &mut ours_pk, &mut ours_sk);

        let mut typed_pk = VerifyingKey::ZERO;
        let mut typed_sk = SigningKey::ZERO;
        SigningKey::generate_into(seed, &mut scratch, &mut typed_pk, &mut typed_sk);
        assert_eq!(*typed_pk.as_bytes(), ours_pk, "typed pk mismatch on seed {index}");
        assert_eq!(*typed_sk.expose_secret(), ours_sk, "typed sk mismatch on seed {index}");

        let (theirs_pk, theirs_sk) = ml_dsa_65::KG::keygen_from_seed(seed);
        let theirs_pk_bytes = theirs_pk.into_bytes();
        let theirs_sk_bytes = theirs_sk.into_bytes();

        assert_eq!(ours_pk, theirs_pk_bytes, "pk mismatch on seed {index}");
        assert_eq!(ours_sk, theirs_sk_bytes, "sk mismatch on seed {index}");

        let mut computed_tr = [0_u8; TR_BYTES];
        mldsa::compute_tr(&ours_pk, &mut computed_tr);
        let mut embedded_tr = [0_u8; TR_BYTES];
        typed_sk.tr(&mut embedded_tr);
        assert_eq!(computed_tr, embedded_tr, "tr mismatch on seed {index}");
        assert_eq!(&ours_sk[64..128], &computed_tr, "sk embedded tr mismatch on seed {index}");
    }
}

#[test]
fn drawn_messages_and_contexts_sign_and_cross_verify_bit_for_bit() {
    let mut random = SplitMix64::new(SEED ^ 1);
    let mut keygen_scratch = Box::new(KeygenScratch::EMPTY);
    let mut sign_scratch = Box::new(SignScratch::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch::EMPTY);

    let max_ctx = [0x3C_u8; 255];
    let fixed_contexts: [&[u8]; 3] = [b"", b"bittensor/ms/v2/tx", &max_ctx];

    for draw in 0..SIGN_DRAWS {
        let seed = draw_array::<SEED_BYTES>(&mut random);
        let mut ours_pk = VerifyingKey::ZERO;
        let mut ours_sk = SigningKey::ZERO;
        SigningKey::generate_into(&seed, &mut keygen_scratch, &mut ours_pk, &mut ours_sk);

        let (theirs_pk, theirs_sk) = ml_dsa_65::KG::keygen_from_seed(&seed);
        assert_eq!(*ours_pk.as_bytes(), theirs_pk.clone().into_bytes(), "draw {draw}");

        let msg_len = match draw {
            0 => 0,
            1 => 1,
            2 => 136,
            3 => 272,
            _ => usize::try_from(random.draw() % 512).unwrap(),
        };
        let message = draw_vec(&mut random, msg_len);
        let drawn_ctx_len = usize::try_from(random.draw() % 256).unwrap();
        let drawn_ctx = draw_vec(&mut random, drawn_ctx_len);

        let contexts: Vec<&[u8]> = if draw < 4 {
            fixed_contexts.iter().copied().chain(core::iter::once(drawn_ctx.as_slice())).collect()
        } else {
            vec![fixed_contexts[draw % fixed_contexts.len()], drawn_ctx.as_slice()]
        };

        let mut tr = [0_u8; TR_BYTES];
        ours_pk.tr(&mut tr);

        for (ctx_idx, ctx) in contexts.into_iter().enumerate() {
            let mut mu = [0_u8; MU_BYTES];
            mldsa::compute_mu(&tr, ctx, &message, &mut mu).unwrap();

            // Deterministic (`rnd = [0; 32]`) and hedged (`rnd != 0`) signing.
            let mut hedged_rnd = draw_array::<RND_BYTES>(&mut random);
            if hedged_rnd == [0_u8; RND_BYTES] {
                hedged_rnd[0] = 1;
            }
            for (is_det, rnd) in [(true, [0_u8; RND_BYTES]), (false, hedged_rnd)] {
                let mut ours_sig = [0_u8; SIGNATURE_BYTES];
                if is_det {
                    ours_sk
                        .sign_deterministic(ctx, &message, &mut sign_scratch, &mut ours_sig)
                        .unwrap();
                } else {
                    ours_sk
                        .sign_with_context(ctx, &message, &rnd, &mut sign_scratch, &mut ours_sig)
                        .unwrap();
                }

                let theirs_sig = theirs_sk.try_sign_with_seed(&rnd, &message, ctx).unwrap();
                assert_eq!(
                    ours_sig, theirs_sig,
                    "signature mismatch: draw {draw}, ctx_idx {ctx_idx}, det={is_det}"
                );

                // `sign_mu` matches pure-mode signature bit-for-bit.
                let mut mu_sig = [0_u8; SIGNATURE_BYTES];
                ours_sk.sign_mu(&mu, &rnd, &mut sign_scratch, &mut mu_sig).unwrap();
                assert_eq!(
                    mu_sig, ours_sig,
                    "sign_mu mismatch: draw {draw}, ctx_idx {ctx_idx}, det={is_det}"
                );

                // Cross-verify Metal signature with fips204 (`verify` and `verify_mu`).
                assert!(
                    theirs_pk.verify(&message, &ours_sig, ctx),
                    "fips204 verify rejected Metal sig: draw {draw}, ctx_idx {ctx_idx}"
                );
                assert!(
                    theirs_pk.verify_mu(&mu, &ours_sig),
                    "fips204 verify_mu rejected Metal sig: draw {draw}, ctx_idx {ctx_idx}"
                );

                // Cross-verify fips204 signature with Metal (`verify` and `verify_mu`).
                assert!(
                    ours_pk.verify(ctx, &message, &theirs_sig, &mut verify_scratch),
                    "Metal verify rejected fips204 sig: draw {draw}, ctx_idx {ctx_idx}"
                );
                assert!(
                    ours_pk.verify_mu(&mu, &theirs_sig, &mut verify_scratch),
                    "Metal verify_mu rejected fips204 sig: draw {draw}, ctx_idx {ctx_idx}"
                );
            }
        }
    }
}

#[test]
fn tampered_inputs_are_rejected_identically_by_both() {
    let mut random = SplitMix64::new(SEED ^ 2);
    let mut keygen_scratch = Box::new(KeygenScratch::EMPTY);
    let mut sign_scratch = Box::new(SignScratch::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch::EMPTY);

    for draw in 0..8 {
        let seed = draw_array::<SEED_BYTES>(&mut random);
        let mut pk_bytes = [0_u8; PUBLIC_KEY_BYTES];
        let mut sk_bytes = [0_u8; SECRET_KEY_BYTES];
        mldsa::keygen_from_seed(&seed, &mut keygen_scratch, &mut pk_bytes, &mut sk_bytes);

        let theirs_pk = ml_dsa_65::PublicKey::try_from_bytes(pk_bytes).unwrap();
        let theirs_sk = ml_dsa_65::PrivateKey::try_from_bytes(sk_bytes).unwrap();

        let ctx_len =
            if draw == 0 { 0 } else { usize::try_from(1 + (random.draw() % 64)).unwrap() };
        let ctx = draw_vec(&mut random, ctx_len);
        let msg_len = usize::try_from(1 + (random.draw() % 128)).unwrap();
        let message = draw_vec(&mut random, msg_len);
        let rnd = draw_array::<RND_BYTES>(&mut random);

        let mut sig = [0_u8; SIGNATURE_BYTES];
        mldsa::sign_with_context(&sk_bytes, &ctx, &message, &rnd, &mut sign_scratch, &mut sig)
            .unwrap();
        let mut tr = [0_u8; TR_BYTES];
        mldsa::compute_tr(&pk_bytes, &mut tr);
        let mut mu = [0_u8; MU_BYTES];
        mldsa::compute_mu(&tr, &ctx, &message, &mut mu).unwrap();

        assert!(mldsa::verify(&pk_bytes, &ctx, &message, &sig, &mut verify_scratch));
        assert!(theirs_pk.verify(&message, &sig, &ctx));

        // Tampered signature bytes across c_tilde, z, and h.
        for offset in [0_usize, 47, 48, 1_500, 3_247, 3_248, 3_308] {
            let mut bad_sig = sig;
            bad_sig[offset] ^= 0x01;
            assert!(
                !mldsa::verify(&pk_bytes, &ctx, &message, &bad_sig, &mut verify_scratch),
                "Metal accepted tampered sig at offset {offset}, draw {draw}"
            );
            assert!(
                !theirs_pk.verify(&message, &bad_sig, &ctx),
                "fips204 accepted tampered sig at offset {offset}, draw {draw}"
            );
            assert!(
                !mldsa::verify_mu(&pk_bytes, &mu, &bad_sig, &mut verify_scratch),
                "Metal verify_mu accepted tampered sig at offset {offset}, draw {draw}"
            );
            assert!(
                !theirs_pk.verify_mu(&mu, &bad_sig),
                "fips204 verify_mu accepted tampered sig at offset {offset}, draw {draw}"
            );
        }

        // Tampered public key bytes across rho and t1.
        for offset in [0_usize, 31, 32, 1_000, 1_951] {
            let mut bad_pk_bytes = pk_bytes;
            bad_pk_bytes[offset] ^= 0x01;
            let bad_theirs_pk = ml_dsa_65::PublicKey::try_from_bytes(bad_pk_bytes).unwrap();
            assert!(
                !mldsa::verify(&bad_pk_bytes, &ctx, &message, &sig, &mut verify_scratch),
                "Metal accepted tampered pk at offset {offset}, draw {draw}"
            );
            assert!(
                !bad_theirs_pk.verify(&message, &sig, &ctx),
                "fips204 accepted tampered pk at offset {offset}, draw {draw}"
            );
        }

        // Tampered message.
        let mut bad_msg = message.clone();
        bad_msg[0] ^= 0x01;
        assert!(!mldsa::verify(&pk_bytes, &ctx, &bad_msg, &sig, &mut verify_scratch));
        assert!(!theirs_pk.verify(&bad_msg, &sig, &ctx));

        // Tampered context.
        let mut bad_ctx = ctx.clone();
        if bad_ctx.is_empty() {
            bad_ctx.push(0);
        } else {
            bad_ctx[0] ^= 0x01;
        }
        assert!(!mldsa::verify(&pk_bytes, &bad_ctx, &message, &sig, &mut verify_scratch));
        assert!(!theirs_pk.verify(&message, &sig, &bad_ctx));

        // Tampered mu.
        let mut bad_mu = mu;
        bad_mu[0] ^= 0x80;
        assert!(!mldsa::verify_mu(&pk_bytes, &bad_mu, &sig, &mut verify_scratch));
        assert!(!theirs_pk.verify_mu(&bad_mu, &sig));

        // Context exceeding 255 bytes rejected identically by both during sign and verify.
        let oversized_ctx = [0xAA_u8; 256];
        let mut scratch_sig = [0_u8; SIGNATURE_BYTES];
        assert_eq!(
            mldsa::compute_mu(&tr, &oversized_ctx, &message, &mut mu),
            Err(ContextError::TooLong)
        );
        assert_eq!(
            mldsa::sign_with_context(
                &sk_bytes,
                &oversized_ctx,
                &message,
                &rnd,
                &mut sign_scratch,
                &mut scratch_sig,
            ),
            Err(SignError::ContextTooLong)
        );
        assert!(theirs_sk.try_sign_with_seed(&rnd, &message, &oversized_ctx).is_err());
        assert!(!mldsa::verify(&pk_bytes, &oversized_ctx, &message, &sig, &mut verify_scratch));
        assert!(!theirs_pk.verify(&message, &sig, &oversized_ctx));
    }
}

#[test]
fn all_20_nist_acvp_vectors_agree_with_fips204() {
    let fixture: Value = serde_json::from_str(NIST_ACVP_MLDSA65_JSON).unwrap();
    let mut keygen_scratch = Box::new(KeygenScratch::EMPTY);
    let mut sign_scratch = Box::new(SignScratch::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch::EMPTY);

    let mut keygen_count = 0_usize;
    for group in fixture["keygen"].as_array().unwrap() {
        for test in group["tests"].as_array().unwrap() {
            let tc_id = test["tcId"].as_u64().unwrap();
            let seed = decode_hex_array::<SEED_BYTES>(test["seed"].as_str().unwrap());
            let expected_pk = decode_hex_array::<PUBLIC_KEY_BYTES>(test["pk"].as_str().unwrap());
            let expected_sk = decode_hex_array::<SECRET_KEY_BYTES>(test["sk"].as_str().unwrap());

            let mut ours_pk = [0_u8; PUBLIC_KEY_BYTES];
            let mut ours_sk = [0_u8; SECRET_KEY_BYTES];
            mldsa::keygen_from_seed(&seed, &mut keygen_scratch, &mut ours_pk, &mut ours_sk);

            let (theirs_pk, theirs_sk) = ml_dsa_65::KG::keygen_from_seed(&seed);
            assert_eq!(ours_pk, expected_pk, "ACVP keygen pk tcId {tc_id}");
            assert_eq!(ours_sk, expected_sk, "ACVP keygen sk tcId {tc_id}");
            assert_eq!(theirs_pk.into_bytes(), expected_pk, "fips204 keygen pk tcId {tc_id}");
            assert_eq!(theirs_sk.into_bytes(), expected_sk, "fips204 keygen sk tcId {tc_id}");
            keygen_count += 1;
        }
    }
    assert_eq!(keygen_count, 3);

    let mut siggen_count = 0_usize;
    for group in fixture["siggen"].as_array().unwrap() {
        let deterministic = group["deterministic"].as_bool().unwrap();
        for test in group["tests"].as_array().unwrap() {
            let tc_id = test["tcId"].as_u64().unwrap();
            let sk = decode_hex_array::<SECRET_KEY_BYTES>(test["sk"].as_str().unwrap());
            let message = decode_hex_vec(test["message"].as_str().unwrap());
            let expected_sig =
                decode_hex_array::<SIGNATURE_BYTES>(test["signature"].as_str().unwrap());
            let rnd = if deterministic {
                [0_u8; RND_BYTES]
            } else {
                decode_hex_array::<RND_BYTES>(test["rnd"].as_str().unwrap())
            };

            let tr = <[u8; TR_BYTES]>::try_from(&sk[64..128]).unwrap();
            let mu = internal_mu(&tr, &message);

            let mut ours_sig = [0_u8; SIGNATURE_BYTES];
            mldsa::sign_mu(&sk, &mu, &rnd, &mut sign_scratch, &mut ours_sig).unwrap();
            assert_eq!(ours_sig, expected_sig, "ACVP siggen tcId {tc_id}");

            let theirs_sk = ml_dsa_65::PrivateKey::try_from_bytes(sk).unwrap();
            let theirs_pk = theirs_sk.get_public_key();
            let pk_bytes = theirs_pk.clone().into_bytes();
            assert!(theirs_pk.verify_mu(&mu, &ours_sig), "fips204 verify_mu siggen tcId {tc_id}");
            assert!(
                mldsa::verify_mu(&pk_bytes, &mu, &ours_sig, &mut verify_scratch),
                "Metal verify_mu siggen tcId {tc_id}"
            );
            siggen_count += 1;
        }
    }
    assert_eq!(siggen_count, 2);

    let mut sigver_count = 0_usize;
    let mut sigver_positive = 0_usize;
    for group in fixture["sigver"].as_array().unwrap() {
        let pk_bytes = decode_hex_array::<PUBLIC_KEY_BYTES>(group["pk"].as_str().unwrap());
        let theirs_pk = ml_dsa_65::PublicKey::try_from_bytes(pk_bytes).unwrap();
        let mut tr = [0_u8; TR_BYTES];
        mldsa::compute_tr(&pk_bytes, &mut tr);

        for test in group["tests"].as_array().unwrap() {
            let tc_id = test["tcId"].as_u64().unwrap();
            let message = decode_hex_vec(test["message"].as_str().unwrap());
            let sig = decode_hex_array::<SIGNATURE_BYTES>(test["signature"].as_str().unwrap());
            let expected = test["testPassed"].as_bool().unwrap();

            let mu = internal_mu(&tr, &message);
            let ours_ok = mldsa::verify_mu(&pk_bytes, &mu, &sig, &mut verify_scratch);
            let theirs_ok = theirs_pk.verify_mu(&mu, &sig);

            assert_eq!(ours_ok, expected, "Metal ACVP sigver tcId {tc_id}");
            assert_eq!(theirs_ok, expected, "fips204 ACVP sigver tcId {tc_id}");
            sigver_count += 1;
            sigver_positive += usize::from(expected);
        }
    }
    assert_eq!(sigver_count, 15);
    assert!(sigver_positive > 0 && sigver_positive < sigver_count);
    assert_eq!(keygen_count + siggen_count + sigver_count, 20);
}

#[test]
fn ml44_keygen_sign_verify_and_tamper_agree_bit_for_bit_with_fips204() {
    let mut random = SplitMix64::new(SEED ^ 0x44);
    let mut keygen_scratch = Box::new(ml44::KeygenScratch::EMPTY);
    let mut sign_scratch = Box::new(ml44::SignScratch::EMPTY);
    let mut verify_scratch = Box::new(ml44::VerifyScratch::EMPTY);

    let max_ctx = [0x44_u8; 255];
    let contexts: [&[u8]; 3] = [b"", b"bittensor/pq-keys/v1/transaction", &max_ctx];

    for draw in 0..12_usize {
        let seed = match draw {
            0 => [0_u8; ml44::SEED_BYTES],
            1 => [0xFF_u8; ml44::SEED_BYTES],
            _ => draw_array::<{ ml44::SEED_BYTES }>(&mut random),
        };
        let mut ours_pk = ml44::VerifyingKey::ZERO;
        let mut ours_sk = ml44::SigningKey::ZERO;
        ml44::SigningKey::generate_into(&seed, &mut keygen_scratch, &mut ours_pk, &mut ours_sk);

        let (theirs_pk, theirs_sk) = ml_dsa_44::KG::keygen_from_seed(&seed);
        assert_eq!(*ours_pk.as_bytes(), theirs_pk.clone().into_bytes(), "ml44 pk draw {draw}");
        assert_eq!(
            *ours_sk.expose_secret(),
            theirs_sk.clone().into_bytes(),
            "ml44 sk draw {draw}"
        );

        let msg_len = match draw {
            0 => 0,
            1 => 1,
            2 => 136,
            _ => usize::try_from(random.draw() % 256).unwrap(),
        };
        let message = draw_vec(&mut random, msg_len);
        let ctx = contexts[draw % contexts.len()];
        let mut tr = [0_u8; ml44::TR_BYTES];
        ours_pk.tr(&mut tr);
        let mut mu = [0_u8; ml44::MU_BYTES];
        ml44::compute_mu(&tr, ctx, &message, &mut mu).unwrap();

        let hedged_rnd = draw_array::<{ ml44::RND_BYTES }>(&mut random);
        for (is_det, rnd) in [(true, [0_u8; ml44::RND_BYTES]), (false, hedged_rnd)] {
            let mut ours_sig = [0_u8; ml44::SIGNATURE_BYTES];
            if is_det {
                ours_sk
                    .sign_deterministic(ctx, &message, &mut sign_scratch, &mut ours_sig)
                    .unwrap();
            } else {
                ours_sk
                    .sign_with_context(ctx, &message, &rnd, &mut sign_scratch, &mut ours_sig)
                    .unwrap();
            }
            let theirs_sig = theirs_sk.try_sign_with_seed(&rnd, &message, ctx).unwrap();
            assert_eq!(ours_sig, theirs_sig, "ml44 sig draw {draw} det={is_det}");

            assert!(theirs_pk.verify(&message, &ours_sig, ctx));
            assert!(theirs_pk.verify_mu(&mu, &ours_sig));
            assert!(ours_pk.verify(ctx, &message, &theirs_sig, &mut verify_scratch));
            assert!(ours_pk.verify_mu(&mu, &theirs_sig, &mut verify_scratch));

            if draw < 4 && is_det {
                for offset in [0_usize, 31, 32, 1_200, 2_335, 2_336, 2_419] {
                    let mut bad_sig = ours_sig;
                    bad_sig[offset] ^= 0x01;
                    assert!(!ours_pk.verify(ctx, &message, &bad_sig, &mut verify_scratch));
                    assert!(!theirs_pk.verify(&message, &bad_sig, ctx));
                }
            }
        }
    }
}

#[test]
fn ml87_verify_and_tamper_agree_bit_for_bit_with_fips204() {
    let mut random = SplitMix64::new(SEED ^ 0x87);
    let mut verify_scratch = Box::new(ml87::VerifyScratch::EMPTY);

    let max_ctx = [0x87_u8; 255];
    let contexts: [&[u8]; 3] = [b"", b"bittensor/consensus/grandpa/v1", &max_ctx];

    for draw in 0..16_usize {
        let seed = match draw {
            0 => [0_u8; mldsa::SEED_BYTES],
            1 => [0xFF_u8; mldsa::SEED_BYTES],
            _ => draw_array::<{ mldsa::SEED_BYTES }>(&mut random),
        };
        let (theirs_pk, theirs_sk) = ml_dsa_87::KG::keygen_from_seed(&seed);
        let pk_bytes = theirs_pk.clone().into_bytes();
        let mut ours_pk = ml87::VerifyingKey::ZERO;
        ours_pk.fill(&pk_bytes);

        let msg_len = match draw {
            0 => 0,
            1 => 1,
            2 => 53,
            3 => 136,
            _ => usize::try_from(random.draw() % 256).unwrap(),
        };
        let message = draw_vec(&mut random, msg_len);
        let ctx = contexts[draw % contexts.len()];
        let mut tr = [0_u8; ml87::TR_BYTES];
        ours_pk.tr(&mut tr);
        let mut mu = [0_u8; ml87::MU_BYTES];
        ml87::compute_mu(&tr, ctx, &message, &mut mu).unwrap();

        let hedged_rnd = draw_array::<{ mldsa::RND_BYTES }>(&mut random);
        for (is_det, rnd) in [(true, [0_u8; mldsa::RND_BYTES]), (false, hedged_rnd)] {
            let theirs_sig = theirs_sk.try_sign_with_seed(&rnd, &message, ctx).unwrap();
            assert!(theirs_pk.verify(&message, &theirs_sig, ctx));
            assert!(theirs_pk.verify_mu(&mu, &theirs_sig));
            assert!(ours_pk.verify(ctx, &message, &theirs_sig, &mut verify_scratch));
            assert!(ours_pk.verify_mu(&mu, &theirs_sig, &mut verify_scratch));
            assert!(verify_scratch.verify_ml87(&pk_bytes, ctx, &message, &theirs_sig));

            if draw < 4 && is_det {
                for offset in [0_usize, 63, 64, 2_000, 4_543, 4_544, 4_626] {
                    let mut bad_sig = theirs_sig;
                    bad_sig[offset] ^= 0x01;
                    assert!(!ours_pk.verify(ctx, &message, &bad_sig, &mut verify_scratch));
                    assert!(!theirs_pk.verify(&message, &bad_sig, ctx));
                }
                let mut bad_pk = pk_bytes;
                bad_pk[draw * 700 % ml87::PUBLIC_KEY_BYTES] ^= 0x01;
                assert!(!ml87::verify(&bad_pk, ctx, &message, &theirs_sig, &mut verify_scratch));
                let mut bad_mu = mu;
                bad_mu[draw] ^= 0x01;
                assert!(!ours_pk.verify_mu(&bad_mu, &theirs_sig, &mut verify_scratch));
                assert!(!ours_pk.verify(b"wrong-ctx", &message, &theirs_sig, &mut verify_scratch));
                assert!(!ours_pk.verify(&[0_u8; 256], &message, &theirs_sig, &mut verify_scratch));
            }
        }
    }
}

#[test]
fn subtensor_grandpa_verifies_fips204_ml87_justification() {
    use bittensor_subtensor::grandpa::{
        self, GRANDPA_CONTEXT, PqGrandpaError, VerifyScratch as GrandpaScratch,
        wire::{AuthorityFormat, ConsensusSchemeId, PqAuthorities},
    };

    let seed = [0x87_u8; mldsa::SEED_BYTES];
    let (theirs_pk, theirs_sk) = ml_dsa_87::KG::keygen_from_seed(&seed);
    let pk_bytes = theirs_pk.into_bytes();

    // Canonical PqAuthorityList: Vec<(PqAuthorityId::Pq { MlDsa87, pk }, weight=1)>.
    let mut auth_encoded = Vec::new();
    auth_encoded.push(1 << 2);
    auth_encoded.extend_from_slice(&[1, ConsensusSchemeId::MlDsa87 as u8]);
    let mut pk_len = [0_u8; 5];
    let n = bittensor_scale::compact::encode_into(
        u128::from(u32::try_from(pk_bytes.len()).unwrap()),
        &mut pk_len,
    )
    .unwrap();
    auth_encoded.extend_from_slice(&pk_len[..n]);
    auth_encoded.extend_from_slice(&pk_bytes);
    auth_encoded.extend_from_slice(&1_u64.to_le_bytes());

    let authorities = PqAuthorities::decode(&auth_encoded, AuthorityFormat::Canonical).unwrap();
    assert!(authorities.is_pq_activated());
    assert!(authorities.is_all_pq());

    let round = 7_u64;
    let set_id = 3_u64;
    let target_hash = [0x42_u8; 32];
    let target_number = 99_u32;

    let mut msg = Vec::new();
    msg.push(1);
    msg.extend_from_slice(&target_hash);
    msg.extend_from_slice(&target_number.to_le_bytes());
    msg.extend_from_slice(&round.to_le_bytes());
    msg.extend_from_slice(&set_id.to_le_bytes());
    let sig_bytes = theirs_sk.try_sign_with_seed(&[0_u8; 32], &msg, GRANDPA_CONTEXT).unwrap();

    // Encode GrandpaJustification with AuthoritySignature::Ml(sig_bytes) and PqAuthorityId::Pq.
    let mut just = Vec::new();
    just.extend_from_slice(&round.to_le_bytes());
    just.extend_from_slice(&target_hash);
    just.extend_from_slice(&target_number.to_le_bytes());
    just.push(1 << 2);
    just.extend_from_slice(&target_hash);
    just.extend_from_slice(&target_number.to_le_bytes());
    just.extend_from_slice(&[0xFF, 0xFF, ConsensusSchemeId::MlDsa87 as u8]);
    just.extend_from_slice(&sig_bytes);
    just.extend_from_slice(&auth_encoded[1..auth_encoded.len() - 8]);
    just.push(0);

    let mut scratch = Box::new(GrandpaScratch::EMPTY);
    let mut ws = vec![0_u8; grandpa::workspace_len(1, 0).unwrap()];
    let verified =
        grandpa::verify_justification(&just, set_id, &authorities, &mut scratch, &mut ws).unwrap();
    assert_eq!(verified.round, round);
    assert_eq!(verified.target.hash, target_hash);
    assert_eq!(verified.target.number, target_number);

    let mut bad_just = just;
    let sig_start = 8 + 32 + 4 + 1 + 32 + 4 + 3;
    bad_just[sig_start] ^= 0x01;
    assert_eq!(
        grandpa::verify_justification(&bad_just, set_id, &authorities, &mut scratch, &mut ws),
        Err(PqGrandpaError::InvalidSignature)
    );
}
