//! Timelock encryption against the `fullident_*`, `tle_ciphertext` and `quicknet_verify` tables
//! of `vectors::foreign`, plus malformed-input and tamper rejection tests.

use core::{array, iter};

use bittensor_crypto::hash::sha2::Sha256;
use bittensor_timelock::bls12_381::field::Fr;
use bittensor_timelock::bls12_381::group::{self, g1, g2};
use bittensor_timelock::bls12_381::jacobian::{CanonicalScalar, ScalarScratch};
use bittensor_timelock::bls12_381::{fp12, hash_to_g1, pairing};
use bittensor_timelock::ibe::{
    self, CiphertextError, DecryptError, DecryptScratch, EncryptError, Entropy, Scratch,
};
use bittensor_timelock::quicknet::{self, VerifyError};
use vectors::foreign;
use vectors::table::{Row, Table};

/// Bytes of U, V and W with their prefixes.
const HEADER_BYTES: usize = 176;

/// The pulse of drand quicknet round 1000.
struct Pulse {
    /// The drand public key.
    public_key: [u8; 96],
    /// The signature.
    signature: [u8; 48],
    /// The randomness.
    randomness: [u8; 32],
}

/// A ciphertext of the extra-body test, reframed with `extra` body bytes, the cipher suite
/// `suite` and `suffix` trailing bytes.
struct Framing {
    extra: usize,
    suffix: usize,
    suite: &'static [u8],
}

impl Pulse {
    /// The pulse of the row `wanted` of the verification table.
    fn of(wanted: &str) -> Self {
        let row = find(foreign::QUICKNET_VERIFY, wanted);
        Self {
            public_key: array(&row, "public_key"),
            signature: array(&row, "signature"),
            randomness: array(&row, "randomness"),
        }
    }

    /// The result of decrypting `ciphertext` with the pulse at `round` into 64 bytes of 0xA5,
    /// checking that the scratch is wiped.
    fn decrypt(&self, round: u64, ciphertext: &[u8]) -> (Result<usize, DecryptError>, Vec<u8>) {
        let mut scratch = DecryptScratch::ZERO;
        let mut output = vec![0xA5; 64];
        let result = ibe::decrypt(
            &self.public_key,
            &self.signature,
            round,
            &self.randomness,
            ciphertext,
            &mut scratch,
            &mut output,
        );
        assert_eq!(format!("{scratch:?}"), format!("{:?}", DecryptScratch::ZERO));
        (result, output)
    }

    /// Checks that decrypting `ciphertext` fails with `expected` and writes nothing.
    fn rejects(&self, round: u64, ciphertext: &[u8], expected: DecryptError) {
        let (result, output) = self.decrypt(round, ciphertext);
        assert_eq!(result, Err(expected));
        assert_eq!(output, vec![0xA5; 64]);
    }
}

/// `ciphertext` with the byte at `index` changed by `change`.
fn mutated(ciphertext: &[u8], index: usize, change: fn(&mut u8)) -> Vec<u8> {
    let mut copy = Vec::from(ciphertext);
    change(&mut copy[index]);
    copy
}

/// `ciphertext` with the length prefix at `offset` set to `value`.
fn with_len(ciphertext: &[u8], offset: usize, value: u64) -> Vec<u8> {
    [&ciphertext[..offset], &value.to_le_bytes(), &ciphertext[offset..][8..]].concat()
}

/// The bytes of the hex cell `field` of `row`.
fn bytes(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).expect("the table has the field");
    let mut output = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the cell holds hex bytes");
    output
}

/// The fixed-length bytes of the hex cell `field` of `row`.
fn array<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    <[u8; N]>::try_from(bytes(row, field)).expect("the cell holds the length")
}

/// The id of `row`.
fn id(row: &Row) -> &'static str {
    row.get("id").expect("the table has ids").as_str()
}

/// The round of `row`.
fn round(row: &Row) -> u64 {
    let value = row.get("round").expect("the table has rounds").parse_unsigned().expect("a round");
    u64::try_from(value).expect("a round fits u64")
}

/// The row `wanted` of `table`.
fn find(table: Table, wanted: &str) -> Row {
    table.rows().find(|row| id(row) == wanted).expect("the table has the row")
}

/// The SHA-256 digest of `input`.
fn sha256(input: &[u8]) -> [u8; 32] {
    let mut digest = [0_u8; 32];
    let mut state = Sha256::EMPTY;
    state.update(input);
    state.finalize(&mut digest);
    digest
}

/// The scalar and key cells of `row`.
fn secrets(row: &Row) -> ([u8; 32], [u8; 32]) {
    (array(row, "t_ark_le"), array(row, "aes_key"))
}

/// The ciphertext of `plaintext`, or the error of the encryption, into an output of `len` bytes
/// of 0xA5.
fn encrypt(
    public_key: &[u8; 96],
    plaintext: &[u8],
    round: u64,
    entropy: &Entropy<'_>,
    len: usize,
) -> (Result<usize, EncryptError>, Vec<u8>) {
    let mut scratch = Scratch::ZERO;
    let mut output = vec![0xA5; len];
    let result = ibe::encrypt(public_key, plaintext, round, entropy, &mut scratch, &mut output);
    (result, output)
}

/// The arkworks encoding of the value of the last pairing.
fn pairing_target(scratch: &pairing::SecretScratch) -> [u8; fp12::ARK_BYTES] {
    let mut encoded = [0_u8; fp12::ARK_BYTES];
    let mut fp12_scratch = fp12::SecretScratch::ZERO;
    scratch.value().encode_ark(&mut fp12_scratch, &mut encoded);
    encoded
}

#[test]
fn the_overhead_of_an_empty_message_is_244_bytes() {
    assert_eq!(ibe::ciphertext_len(0), Ok(244));
    assert_eq!(ibe::OVERHEAD_BYTES, 244);
    assert_eq!(ibe::ciphertext_len(usize::MAX), Err(ibe::CiphertextLenError::LengthOverflow));
}

#[test]
fn encryption_checks_the_output_before_the_round_and_the_round_before_the_public_key() {
    let aes_key = array::from_fn(|index| u8::from(index == 0));
    let entropy = Entropy { scalar_le: &[0; 32], aes_key: &aes_key, nonce: &[0; 12] };
    let public_key = [0_u8; 96];
    let (result, output) = encrypt(&public_key, &[], 0, &entropy, 243);
    assert_eq!(result, Err(EncryptError::OutputTooSmall { required: 244 }));
    assert_eq!(output, vec![0xA5; 243]);
    let mut scratch = Scratch::ZERO;
    let mut full = [0xA5_u8; 244];
    assert_eq!(
        ibe::encrypt(&public_key, &[], 0, &entropy, &mut scratch, &mut full),
        Err(EncryptError::InvalidRound)
    );
    assert_eq!(format!("{scratch:?}"), format!("{:?}", Scratch::ZERO));
    assert_eq!(full, [0xA5; 244]);
}

#[test]
fn encryption_rejects_an_all_zero_aes_key_before_the_output() {
    let entropy = Entropy { scalar_le: &[1; 32], aes_key: &[0; 32], nonce: &[0; 12] };
    let (result, output) = encrypt(&quicknet::PUBLIC_KEY, &[0x42], 1, &entropy, 0);
    assert_eq!(result, Err(EncryptError::InvalidAesKey));
    assert_eq!(output, Vec::<u8>::new());
}

#[test]
fn h2_of_the_generator_pairing_matches_the_foreign_table() {
    let pairing_row = find(foreign::BLS12_381_PAIRING, "generator");
    for row in foreign::FULLIDENT_H2.rows() {
        assert_eq!(
            sha256(&bytes(&pairing_row, "final_ark")),
            array(&row, "output"),
            "{}",
            id(&row)
        );
    }
}

#[test]
fn h4_matches_the_foreign_table() {
    for row in foreign::FULLIDENT_H4.rows() {
        let digest = sha256(&bytes(&row, "input"));
        assert_eq!(digest, array(&row, "digest"), "{}", id(&row));
        let output = bytes(&row, "output");
        assert_eq!(digest.get(..output.len()), Some(output.as_slice()), "{}", id(&row));
    }
}

#[test]
fn sigma_is_the_sha256_digest_of_the_caller_scalar() {
    for row in foreign::FULLIDENT_ENTROPY.rows() {
        let sigma = sha256(&bytes(&row, "t_ark_le"));
        assert_eq!(sigma, array(&row, "sigma"), "{}", id(&row));
        let digest = sha256(&[sigma.as_slice(), &bytes(&row, "aes_key")].concat());
        assert_eq!(digest, array(&row, "r_digest_be"), "{}", id(&row));
    }
}

#[test]
fn the_components_of_every_encryption_match_the_foreign_table() {
    let mut rows = 0_usize;
    for row in foreign::FULLIDENT_COMPONENTS.rows() {
        rows += 1;
        let identity_digest = quicknet::round_identity(round(&row)).unwrap();
        assert_eq!(identity_digest, array(&row, "identity_digest"), "{}", id(&row));
        let identity = hash_to_g1::hash(&identity_digest, quicknet::DST);
        let expected_identity = g1::decode_compressed(&bytes(&row, "identity_point")).unwrap();
        assert!(identity.point().eql(expected_identity.point()), "{}", id(&row));
        let public_key_bytes: [u8; 96] = array(&row, "public_key");
        let public_key = g2::decode_compressed(&public_key_bytes).unwrap();
        let r_le: [u8; 32] = array(&row, "r_ark_le");
        let u_point = g2::Projective::from_affine(&g2::GENERATOR).mul_scalar(&r_le).affine();
        let expected_u: [u8; 96] = array(&row, "u");
        assert_eq!(g2::encode_compressed(&u_point), expected_u, "{}", id(&row));
        let public_key_times_r =
            g2::Projective::from_affine(public_key.point()).mul_scalar(&r_le).affine();
        assert_eq!(
            g2::encode_compressed(&public_key_times_r),
            array(&row, "public_key_times_r"),
            "{}",
            id(&row)
        );
        let mut pairing_scratch = pairing::SecretScratch::ZERO;
        pairing::pair_secret(identity.point(), &public_key_times_r, &mut pairing_scratch).unwrap();
        let target = pairing_target(&pairing_scratch);
        assert_eq!(target.as_slice(), bytes(&row, "pairing_target_ark"), "{}", id(&row));
        assert_eq!(sha256(&target), array(&row, "v_mask"), "{}", id(&row));
        let (scalar_le, aes_key) = secrets(&row);
        let entropy = Entropy { scalar_le: &scalar_le, aes_key: &aes_key, nonce: &[0; 12] };
        let (result, output) = encrypt(&public_key_bytes, &[0; 32], round(&row), &entropy, 512);
        if scalar_le == [0; 32] {
            assert_eq!(result, Err(EncryptError::InvalidScalar), "{}", id(&row));
            continue;
        }
        assert_eq!(result, Ok(276), "{}", id(&row));
        assert_eq!(output.get(..96), Some(expected_u.as_slice()), "{}", id(&row));
        assert_eq!(
            output.get(..HEADER_BYTES),
            Some(bytes(&row, "ciphertext_ark").as_slice()),
            "{}",
            id(&row)
        );
    }
    assert!(rows > 0);
}

#[test]
fn every_tle_ciphertext_matches_the_foreign_table() {
    let public_key: [u8; 96] = array(&find(foreign::FULLIDENT_COMPONENTS, "zero"), "public_key");
    for row in foreign::TLE_CIPHERTEXT.rows() {
        let (scalar_le, aes_key) = secrets(&row);
        let nonce = array(&row, "nonce");
        let entropy = Entropy { scalar_le: &scalar_le, aes_key: &aes_key, nonce: &nonce };
        let plaintext = bytes(&row, "plaintext");
        let (result, output) = encrypt(&public_key, &plaintext, round(&row), &entropy, 512);
        if scalar_le == [0; 32] {
            assert_eq!(result, Err(EncryptError::InvalidScalar), "{}", id(&row));
            continue;
        }
        check_ciphertext(&row, result, &output);
        let (short, sentinel) = encrypt(&public_key, &plaintext, round(&row), &entropy, 275);
        assert_eq!(short, Err(EncryptError::OutputTooSmall { required: 276 }), "{}", id(&row));
        assert_eq!(sentinel, vec![0xA5; 275], "{}", id(&row));
    }
}

/// Checks that `output` holds the ciphertext of `row` and 0xA5 after it, and its header, body and
/// cipher suite.
fn check_ciphertext(row: &Row, result: Result<usize, EncryptError>, output: &[u8]) {
    let expected = bytes(row, "ciphertext_ark");
    let written = result.unwrap();
    assert_eq!(written, expected.len(), "{}", id(row));
    let (ciphertext, rest) = output.split_at_checked(written).unwrap();
    assert_eq!(ciphertext, expected.as_slice(), "{}", id(row));
    assert!(rest.iter().all(|byte| *byte == 0xA5), "{}", id(row));
    let (header, after_header) = ciphertext.split_first_chunk::<HEADER_BYTES>().unwrap();
    assert_eq!(header.as_slice(), bytes(row, "header_ark").as_slice(), "{}", id(row));
    let (body_prefix, after_prefix) = after_header.split_first_chunk::<8>().unwrap();
    let body_len = usize::try_from(u64::from_le_bytes(*body_prefix)).unwrap();
    let (body, after_body) = after_prefix.split_at_checked(body_len).unwrap();
    assert_eq!(body, bytes(row, "body_ark").as_slice(), "{}", id(row));
    let (_, suite) = after_body.split_first_chunk::<8>().unwrap();
    assert_eq!(suite, bytes(row, "cipher_suite").as_slice(), "{}", id(row));
}

#[test]
fn the_nonzero_scalar_ciphertext_is_exact() {
    for row in foreign::FULLIDENT_NONZERO_SCALAR.rows() {
        let public_key_bytes: [u8; 96] = array(&row, "public_key");
        let (scalar_le, aes_key) = secrets(&row);
        let nonce = array(&row, "nonce");
        let entropy = Entropy { scalar_le: &scalar_le, aes_key: &aes_key, nonce: &nonce };
        assert_ne!(scalar_le, [0; 32]);
        let plaintext = bytes(&row, "plaintext");
        let r_le: [u8; 32] = array(&row, "r_ark_le");
        let public_key = g2::decode_compressed(&public_key_bytes).unwrap();
        let expected_public_key_times_r: [u8; 96] = array(&row, "public_key_times_r");
        let public_key_times_r =
            g2::Projective::from_affine(public_key.point()).mul_scalar(&r_le).affine();
        assert_eq!(g2::encode_compressed(&public_key_times_r), expected_public_key_times_r);
        check_secret_multiplications(&row, &public_key, &r_le);
        let identity =
            hash_to_g1::hash(&quicknet::round_identity(round(&row)).unwrap(), quicknet::DST);
        let mut pairing_scratch = pairing::SecretScratch::ZERO;
        pairing::pair_secret(identity.point(), &public_key_times_r, &mut pairing_scratch).unwrap();
        let target = pairing_target(&pairing_scratch);
        assert_eq!(target.as_slice(), bytes(&row, "pairing_target_ark"));
        assert_eq!(sha256(&target), array(&row, "v_mask"));
        let (result, output) = encrypt(&public_key_bytes, &plaintext, round(&row), &entropy, 512);
        check_ciphertext(&row, result, &output);
        let written = result.unwrap();
        let short_len = written.checked_sub(1).unwrap();
        let (short, sentinel) =
            encrypt(&public_key_bytes, &plaintext, round(&row), &entropy, short_len);
        assert_eq!(short, Err(EncryptError::OutputTooSmall { required: written }));
        assert_eq!(sentinel, vec![0xA5; short_len]);
    }
}

/// Checks the endomorphism, comb and paired affine multiplications by the r of `row` against U
/// and r times the public key.
fn check_secret_multiplications(row: &Row, public_key: &g2::SubgroupPoint, r_le: &[u8; 32]) {
    let mut scalar = CanonicalScalar::ZERO;
    scalar.encode_from(&Fr::decode(r_le).unwrap());
    let (expected_u, _) = array::<HEADER_BYTES>(row, "header_ark")
        .split_first_chunk::<96>()
        .map(|(prefix, rest)| (*prefix, rest.len()))
        .unwrap();
    let expected_public_key_times_r: [u8; 96] = array(row, "public_key_times_r");
    let mut scratch = ScalarScratch::ZERO;
    let mut generator_projective = g2::Projective::INFINITY;
    g2::mul_scalar_projective_secret(
        &g2::SubgroupPoint::GENERATOR,
        &scalar,
        &mut scratch,
        &mut generator_projective,
    )
    .unwrap();
    assert_eq!(g2::encode_compressed(&generator_projective.affine()), expected_u);
    let mut public_key_projective = g2::Projective::INFINITY;
    g2::mul_scalar_projective_secret(public_key, &scalar, &mut scratch, &mut public_key_projective)
        .unwrap();
    assert_eq!(g2::encode_compressed(&public_key_projective.affine()), expected_public_key_times_r);
    g2::Projective::mul_scalar_projective_comb_secret(
        &g2::GENERATOR_COMB,
        &scalar,
        &mut scratch,
        &mut generator_projective,
    );
    let mut generator_affine = g2::GENERATOR;
    let mut public_key_affine = g2::GENERATOR;
    g2::Projective::to_affine_pair_secret(
        &generator_projective,
        &public_key_projective,
        &mut scratch,
        &mut generator_affine,
        &mut public_key_affine,
    )
    .unwrap();
    assert_eq!(g2::encode_compressed(&generator_affine), expected_u);
    assert_eq!(g2::encode_compressed(&public_key_affine), expected_public_key_times_r);
}

#[test]
fn encryption_rejects_a_scalar_equal_to_the_fr_modulus() {
    let public_key: [u8; 96] = array(&find(foreign::FULLIDENT_COMPONENTS, "zero"), "public_key");
    let mut modulus = [
        0x73, 0xED, 0xA7, 0x53, 0x29, 0x9D, 0x7D, 0x48, 0x33, 0x39, 0xD8, 0x08, 0x09, 0xA1, 0xD8,
        0x05, 0x53, 0xBD, 0xA4, 0x02, 0xFF, 0xFE, 0x5B, 0xFE, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00,
        0x00, 0x01,
    ];
    modulus.reverse();
    let entropy = Entropy { scalar_le: &modulus, aes_key: &[1; 32], nonce: &[0; 12] };
    let (result, _output) = encrypt(&public_key, &[0; 32], 1000, &entropy, 512);
    assert_eq!(result, Err(EncryptError::InvalidScalar));
}

#[test]
fn decryption_verifies_the_pulse_then_recovers_the_message() {
    let row = find(foreign::TLE_CIPHERTEXT, "zero_t_message_32");
    let pulse = Pulse::of("valid_round_1000");
    let ciphertext = bytes(&row, "ciphertext_ark");
    let plaintext = bytes(&row, "plaintext");
    let (result, output) = pulse.decrypt(round(&row), &ciphertext);
    assert_eq!(result, Ok(32));
    assert_eq!(&output[..32], plaintext.as_slice());
    assert_eq!(&output[32..], [0xA5; 32].as_slice());
}

#[test]
fn decryption_accepts_trailing_bytes_after_the_cipher_suite() {
    let row = find(foreign::TLE_CIPHERTEXT, "zero_t_message_32");
    let pulse = Pulse::of("valid_round_1000");
    let ciphertext = bytes(&row, "ciphertext_ark");
    let plaintext = bytes(&row, "plaintext");
    for suffix_len in 1..=32_usize {
        let mut trailing = ciphertext.clone();
        let suffix_byte = u8::try_from(suffix_len).unwrap();
        trailing.extend(
            (0..suffix_byte).map(|index| index.wrapping_mul(149).wrapping_add(suffix_byte)),
        );
        let (result, output) = pulse.decrypt(round(&row), &trailing);
        assert_eq!(result, Ok(32), "{suffix_len}");
        assert_eq!(&output[..32], plaintext.as_slice(), "{suffix_len}");
    }
}

#[test]
fn decryption_accepts_extra_body_bytes_and_rejects_another_cipher_suite() {
    let row = find(foreign::TLE_CIPHERTEXT, "zero_t_message_32");
    let pulse = Pulse::of("valid_round_1000");
    let ciphertext = bytes(&row, "ciphertext_ark");
    let plaintext = bytes(&row, "plaintext");
    let cases = [
        Framing { extra: 1, suffix: 0, suite: b"AES_GCM_" },
        Framing { extra: 32, suffix: 0, suite: b"AES_GCM_" },
        Framing { extra: 32, suffix: 32, suite: b"AES_GCM_" },
        Framing { extra: 0, suffix: 0, suite: b"" },
        Framing { extra: 0, suffix: 0, suite: b"OTHER___" },
        Framing { extra: 32, suffix: 32, suite: b"OTHER___" },
    ];
    for Framing { extra, suffix, suite } in cases {
        let body_len = u64::try_from(extra.checked_add(76).unwrap()).unwrap();
        let mut framed = [
            &ciphertext[..HEADER_BYTES],
            &body_len.to_le_bytes(),
            &ciphertext[HEADER_BYTES + 8..260],
        ]
        .concat();
        framed.extend(iter::repeat_n(0xA7, extra));
        framed.extend(u64::try_from(suite.len()).unwrap().to_le_bytes());
        framed.extend(suite);
        framed.extend(iter::repeat_n(0x5B, suffix));
        if suite != b"AES_GCM_" {
            pulse.rejects(
                round(&row),
                &framed,
                DecryptError::Ciphertext(CiphertextError::UnsupportedCipherSuite),
            );
            continue;
        }
        let (result, output) = pulse.decrypt(round(&row), &framed);
        assert_eq!(result, Ok(32));
        assert_eq!(&output[..32], plaintext.as_slice());
        assert_eq!(&output[32..], [0xA5; 32].as_slice());
    }
}

#[test]
fn decryption_rejects_each_named_malformation() {
    let row = find(foreign::TLE_CIPHERTEXT, "zero_t_message_32");
    let pulse = Pulse::of("valid_round_1000");
    let ciphertext = bytes(&row, "ciphertext_ark");
    let malformed = DecryptError::Ciphertext;
    let cases = [
        (Vec::from(&ciphertext[..95]), malformed(CiphertextError::UnexpectedEnd)),
        (
            mutated(&ciphertext, 0, |byte| *byte &= 0x7F),
            malformed(CiphertextError::Point(group::DecodeError::MissingCompression)),
        ),
        (with_len(&ciphertext, 96, 31), malformed(CiphertextError::InvalidVLength)),
        (with_len(&ciphertext, 136, 31), malformed(CiphertextError::InvalidWLength)),
        (with_len(&ciphertext, 176, 1000), malformed(CiphertextError::UnexpectedEnd)),
        (with_len(&ciphertext, 176, u64::MAX), malformed(CiphertextError::UnexpectedEnd)),
        (with_len(&ciphertext, 184, 15), malformed(CiphertextError::TagMissing)),
        (with_len(&ciphertext, 240, 11), malformed(CiphertextError::InvalidNonceLength)),
        (
            mutated(&ciphertext, 268, |byte| *byte ^= 1),
            malformed(CiphertextError::UnsupportedCipherSuite),
        ),
        (mutated(&ciphertext, 104, |byte| *byte ^= 1), DecryptError::FullIdentMismatch),
        (mutated(&ciphertext, 224, |byte| *byte ^= 1), DecryptError::TagMismatch),
    ];
    for (bytes, error) in cases {
        pulse.rejects(round(&row), &bytes, error);
    }
}

#[test]
fn decryption_rejects_a_wrong_pulse() {
    let row = find(foreign::TLE_CIPHERTEXT, "zero_t_message_32");
    let ciphertext = bytes(&row, "ciphertext_ark");
    let at = round(&row);
    let pulse = Pulse::of("valid_round_1000");
    let mut wrong_randomness = Pulse::of("valid_round_1000");
    wrong_randomness.randomness[0] ^= 1;
    wrong_randomness.rejects(at, &ciphertext, DecryptError::Pulse(VerifyError::RandomnessMismatch));
    pulse.rejects(at + 1, &ciphertext, DecryptError::Pulse(VerifyError::PairingMismatch));
    let mut wrong_key = Pulse::of("valid_round_1000");
    wrong_key.public_key = Pulse::of("wrong_public_key").public_key;
    wrong_key.rejects(at, &ciphertext, DecryptError::Pulse(VerifyError::PairingMismatch));
    let mut wrong_signature = Pulse::of("valid_round_1000");
    wrong_signature.signature = Pulse::of("wrong_signature").signature;
    wrong_signature.rejects(at, &ciphertext, DecryptError::Pulse(VerifyError::RandomnessMismatch));
    let mut malformed = Pulse::of("valid_round_1000");
    malformed.signature[0] &= 0x7F;
    malformed.rejects(
        at,
        &ciphertext,
        DecryptError::Pulse(VerifyError::Decode(group::DecodeError::MissingCompression)),
    );
}

#[test]
fn decryption_into_a_short_output_writes_nothing_and_names_the_length() {
    let row = find(foreign::TLE_CIPHERTEXT, "zero_t_message_32");
    let pulse = Pulse::of("valid_round_1000");
    let ciphertext = bytes(&row, "ciphertext_ark");
    let mut scratch = DecryptScratch::ZERO;
    let mut output = [0xA5_u8; 31];
    assert_eq!(
        ibe::decrypt(
            &pulse.public_key,
            &pulse.signature,
            round(&row),
            &pulse.randomness,
            &ciphertext,
            &mut scratch,
            &mut output
        ),
        Err(DecryptError::OutputTooSmall { required: 32 })
    );
    assert_eq!(output, [0xA5; 31]);
}

#[test]
fn a_round_trip_recovers_every_message_length() {
    let pulse = Pulse::of("valid_round_1000");
    let entropy = Entropy { scalar_le: &[7; 32], aes_key: &[9; 32], nonce: &[3; 12] };
    for len in [0_usize, 1, 15, 16, 17, 32, 33] {
        let plaintext: Vec<u8> = (0..len).map(|index| u8::try_from(index).unwrap()).collect();
        let (result, ciphertext) =
            encrypt(&pulse.public_key, &plaintext, 1000, &entropy, len + ibe::OVERHEAD_BYTES);
        assert_eq!(result, Ok(len + ibe::OVERHEAD_BYTES));
        let (opened, output) = pulse.decrypt(1000, &ciphertext);
        assert_eq!(opened, Ok(len));
        assert_eq!(&output[..len], plaintext.as_slice());
    }
}
