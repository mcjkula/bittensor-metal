//! Unit tests for FIPS 204 ML-DSA-44 arithmetic, keygen, signing, verification, and zeroization.

use super::*;

#[test]
fn decompose_44_matches_exact_definition_across_all_residues() {
    let gamma2 = codec::GAMMA2;
    let two_gamma2 = 2_i32 * gamma2;
    for residue in 0_i32..field::MODULUS {
        let (r1, r0) = codec::decompose(residue);
        assert!((0_i32..=43_i32).contains(&r1), "residue={residue} r1={r1}");
        assert!((-gamma2..=gamma2).contains(&r0), "residue={residue} r0={r0}");
        let reconstructed = field::freeze(r1 * two_gamma2 + r0);
        assert_eq!(reconstructed, residue, "residue={residue} r1={r1} r0={r0}");
        assert_eq!(codec::use_hint(0, residue), r1);
        let hinted = codec::use_hint(1, residue);
        assert!((0_i32..=43_i32).contains(&hinted), "residue={residue} hinted={hinted}");
    }
}

#[test]
fn keygen_sign_verify_round_trip_and_tamper_rejection() {
    let seed = [0x42_u8; SEED_BYTES];
    let mut kg_scratch = KeygenScratch::EMPTY;
    let mut pk = [0_u8; PUBLIC_KEY_BYTES];
    let mut sk = SigningKey::ZERO;
    SigningKey::generate_into_bytes(&seed, &mut kg_scratch, &mut pk, &mut sk);

    let mut sign_scratch = SignScratch::EMPTY;
    let mut sig = [0_u8; SIGNATURE_BYTES];
    sk.sign_deterministic(
        b"bittensor/pq-keys/v1/transaction",
        b"hello ml-dsa-44",
        &mut sign_scratch,
        &mut sig,
    )
    .unwrap();

    let mut verify_scratch = VerifyScratch::EMPTY;
    assert!(verify(
        &pk,
        b"bittensor/pq-keys/v1/transaction",
        b"hello ml-dsa-44",
        &sig,
        &mut verify_scratch
    ));
    assert!(!verify(
        &pk,
        b"bittensor/pq-keys/v1/transaction",
        b"tampered",
        &sig,
        &mut verify_scratch
    ));
    assert!(!verify(&pk, b"wrong-ctx", b"hello ml-dsa-44", &sig, &mut verify_scratch));

    let mut bad_sig = sig;
    bad_sig[0] ^= 1;
    assert!(!verify(
        &pk,
        b"bittensor/pq-keys/v1/transaction",
        b"hello ml-dsa-44",
        &bad_sig,
        &mut verify_scratch
    ));

    let mut bad_sk = *sk.expose_secret();
    bad_sk[128] = 0xFF; // symbols 7 > 4
    let mut decoded = SigningKey::ZERO;
    assert_eq!(
        SigningKey::decode_into(&bad_sk, &mut decoded),
        Err(KeyDecodeError::InvalidSecretCoefficient)
    );
    assert_eq!(*decoded.expose_secret(), [0_u8; SECRET_KEY_BYTES]);
}
