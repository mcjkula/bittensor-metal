//! `shield::kem` against ml-kem 0.2.3 on keys, ciphertexts and shared secrets from seeded draws,
//! and against libcrux-ml-kem 0.0.11 on the FIPS 203 vectors of `vectors::foreign`, on the same
//! draws, and on the validity of drawn malformed keys.

use libcrux_ml_kem::mlkem768 as libcrux;
use ml_kem::kem::Decapsulate as _;
use ml_kem::{B32, EncapsulateDeterministic as _, EncodedSizeUser as _, KemCore as _, MlKem768};
use shield::kem::{
    self, CIPHERTEXT_BYTES, DECAPSULATION_KEY_BYTES, DecapsulationKeyError,
    EMBEDDED_ENCAPSULATION_KEY_OFFSET, ENCAPSULATION_KEY_BYTES, EncapsulationKeyError, SEED_BYTES,
    SHARED_SECRET_BYTES, Scratch,
};
use testing::SplitMix64;
use vectors::foreign::ML_KEM768;
use vectors::table::Row;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x4D4C_4B45_4D00_0007;

/// Drawn key pairs, each encapsulated to and decapsulated.
const DRAWS: usize = 200;

/// Drawn malformed keys of each kind.
const MALFORMED_DRAWS: usize = 300;

/// Bytes of the encoded vector at the start of an encapsulation key.
const VECTOR_BYTES: usize = ENCAPSULATION_KEY_BYTES - SEED_BYTES;

/// Offset of the embedded hash in a decapsulation key.
const HASH_OFFSET: usize = EMBEDDED_ENCAPSULATION_KEY_OFFSET + ENCAPSULATION_KEY_BYTES;

/// The modulus q.
const MODULUS: u16 = 3329;

/// The outputs of one key generation, encapsulation and decapsulation.
#[derive(Debug, PartialEq, Eq)]
struct Run {
    encapsulation_key: Vec<u8>,
    decapsulation_key: Vec<u8>,
    ciphertext: Vec<u8>,
    shared_secret: Vec<u8>,
    decapsulated: Vec<u8>,
    rejected: Vec<u8>,
}

/// Seeds and a foreign ciphertext for one run.
struct Inputs {
    key_seed: [u8; SEED_BYTES],
    rejection_seed: [u8; SEED_BYTES],
    encapsulation_seed: [u8; SEED_BYTES],
    foreign_ciphertext: [u8; CIPHERTEXT_BYTES],
}

fn draw<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0; N];
    for chunk in bytes.chunks_mut(8) {
        let word = random.draw().to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
    bytes
}

fn draw_inputs(random: &mut SplitMix64) -> Inputs {
    Inputs {
        key_seed: draw(random),
        rejection_seed: draw(random),
        encapsulation_seed: draw(random),
        foreign_ciphertext: draw(random),
    }
}

fn ours(inputs: &Inputs) -> Run {
    let mut scratch = Scratch::EMPTY;
    let mut encapsulation_key = [0; ENCAPSULATION_KEY_BYTES];
    let mut decapsulation_key = [0; DECAPSULATION_KEY_BYTES];
    kem::keygen(
        &inputs.key_seed,
        &inputs.rejection_seed,
        &mut scratch,
        &mut encapsulation_key,
        &mut decapsulation_key,
    );
    let mut ciphertext = [0; CIPHERTEXT_BYTES];
    let mut shared_secret = [0; SHARED_SECRET_BYTES];
    kem::encapsulate(
        &encapsulation_key,
        &inputs.encapsulation_seed,
        &mut scratch,
        &mut ciphertext,
        &mut shared_secret,
    )
    .unwrap();
    let mut decapsulated = [0; SHARED_SECRET_BYTES];
    kem::decapsulate(&decapsulation_key, &ciphertext, &mut scratch, &mut decapsulated).unwrap();
    let mut rejected = [0; SHARED_SECRET_BYTES];
    kem::decapsulate(&decapsulation_key, &inputs.foreign_ciphertext, &mut scratch, &mut rejected)
        .unwrap();
    Run {
        encapsulation_key: encapsulation_key.to_vec(),
        decapsulation_key: decapsulation_key.to_vec(),
        ciphertext: ciphertext.to_vec(),
        shared_secret: shared_secret.to_vec(),
        decapsulated: decapsulated.to_vec(),
        rejected: rejected.to_vec(),
    }
}

fn rust_crypto(inputs: &Inputs) -> Run {
    let key_seed = B32::from(inputs.key_seed);
    let rejection_seed = B32::from(inputs.rejection_seed);
    let (decapsulation_key, encapsulation_key) =
        MlKem768::generate_deterministic(&key_seed, &rejection_seed);
    let (ciphertext, shared_secret) =
        encapsulation_key.encapsulate_deterministic(&B32::from(inputs.encapsulation_seed)).unwrap();
    let decapsulated = decapsulation_key.decapsulate(&ciphertext).unwrap();
    let foreign = ml_kem::Ciphertext::<MlKem768>::from(inputs.foreign_ciphertext);
    let rejected = decapsulation_key.decapsulate(&foreign).unwrap();
    Run {
        encapsulation_key: encapsulation_key.as_bytes().to_vec(),
        decapsulation_key: decapsulation_key.as_bytes().to_vec(),
        ciphertext: ciphertext.to_vec(),
        shared_secret: shared_secret.to_vec(),
        decapsulated: decapsulated.to_vec(),
        rejected: rejected.to_vec(),
    }
}

fn libcrux(inputs: &Inputs) -> Run {
    let mut randomness = [0; 2 * SEED_BYTES];
    randomness[..SEED_BYTES].copy_from_slice(&inputs.key_seed);
    randomness[SEED_BYTES..].copy_from_slice(&inputs.rejection_seed);
    let key_pair = libcrux::generate_key_pair(randomness);
    let (ciphertext, shared_secret) =
        libcrux::encapsulate(key_pair.public_key(), inputs.encapsulation_seed);
    let decapsulated = libcrux::decapsulate(key_pair.private_key(), &ciphertext);
    let foreign = libcrux::MlKem768Ciphertext::from(inputs.foreign_ciphertext);
    let rejected = libcrux::decapsulate(key_pair.private_key(), &foreign);
    Run {
        encapsulation_key: key_pair.public_key().as_slice().to_vec(),
        decapsulation_key: key_pair.private_key().as_slice().to_vec(),
        ciphertext: ciphertext.as_slice().to_vec(),
        shared_secret: shared_secret.to_vec(),
        decapsulated: decapsulated.to_vec(),
        rejected: rejected.to_vec(),
    }
}

fn bytes<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field).unwrap().parse_bytes().unwrap()
}

#[test]
fn every_foreign_vector_agrees_with_libcrux() {
    for row in ML_KEM768.rows() {
        let inputs = Inputs {
            key_seed: bytes(&row, "d"),
            rejection_seed: bytes(&row, "z"),
            encapsulation_seed: bytes(&row, "m"),
            foreign_ciphertext: bytes(&row, "implicit_rejection.ciphertext"),
        };
        let expected = Run {
            encapsulation_key: bytes::<ENCAPSULATION_KEY_BYTES>(&row, "ek").to_vec(),
            decapsulation_key: bytes::<DECAPSULATION_KEY_BYTES>(&row, "dk").to_vec(),
            ciphertext: bytes::<CIPHERTEXT_BYTES>(&row, "ciphertext").to_vec(),
            shared_secret: bytes::<SHARED_SECRET_BYTES>(&row, "shared_secret").to_vec(),
            decapsulated: bytes::<SHARED_SECRET_BYTES>(&row, "shared_secret").to_vec(),
            rejected: bytes::<SHARED_SECRET_BYTES>(&row, "implicit_rejection.shared_secret")
                .to_vec(),
        };
        assert_eq!(libcrux(&inputs), expected, "libcrux, {}", row.get("id").unwrap().as_str());
        assert_eq!(rust_crypto(&inputs), expected, "ml-kem, {}", row.get("id").unwrap().as_str());
        assert_eq!(ours(&inputs), expected, "shield, {}", row.get("id").unwrap().as_str());
    }
}

#[test]
fn drawn_seeds_agree_with_ml_kem_and_libcrux() {
    let mut random = SplitMix64::new(SEED);
    for draw in 0..DRAWS {
        let inputs = draw_inputs(&mut random);
        let ours = ours(&inputs);
        assert_eq!(ours, rust_crypto(&inputs), "ml-kem, draw {draw}");
        assert_eq!(ours, libcrux(&inputs), "libcrux, draw {draw}");
    }
}

#[test]
fn deterministic_seed_patterns_agree_with_ml_kem() {
    for round in 0..100_usize {
        let seed: [u8; 2 * SEED_BYTES] =
            core::array::from_fn(|index| (index * 17 + round * 29) as u8);
        let inputs = Inputs {
            key_seed: seed[..SEED_BYTES].try_into().unwrap(),
            rejection_seed: seed[SEED_BYTES..].try_into().unwrap(),
            encapsulation_seed: core::array::from_fn(|index| (index * 31 + round * 13) as u8),
            foreign_ciphertext: [round as u8; CIPHERTEXT_BYTES],
        };
        assert_eq!(ours(&inputs), rust_crypto(&inputs), "round {round}");
    }
}

/// `key` with the 12-bit field `field` of its encoded vector set to `value`.
fn with_field<const N: usize>(mut key: [u8; N], start: usize, field: usize, value: u16) -> [u8; N] {
    let offset = start + field / 2 * 3;
    let triple = &mut key[offset..offset + 3];
    if field % 2 == 0 {
        triple[0] = value as u8;
        triple[1] = (triple[1] & 0xF0) | (value >> 8) as u8;
    } else {
        triple[1] = (triple[1] & 0x0F) | ((value & 0x0F) << 4) as u8;
        triple[2] = (value >> 4) as u8;
    }
    key
}

#[test]
fn drawn_noncanonical_encapsulation_keys_are_rejected_as_libcrux_rejects_them() {
    let mut random = SplitMix64::new(SEED ^ 1);
    let mut scratch = Scratch::EMPTY;
    for draw in 0..MALFORMED_DRAWS {
        let inputs = draw_inputs(&mut random);
        let valid: [u8; ENCAPSULATION_KEY_BYTES] =
            ours(&inputs).encapsulation_key.try_into().unwrap();
        assert!(libcrux::validate_public_key(&libcrux::MlKem768PublicKey::from(valid)));
        assert_eq!(kem::validate_encapsulation_key(&valid, &mut scratch), Ok(()));
        let field = (random.draw() % (VECTOR_BYTES as u64 / 3 * 2)) as usize;
        let value = MODULUS + (random.draw() % u64::from(4096 - MODULUS)) as u16;
        let malformed = with_field(valid, 0, field, value);
        assert!(
            !libcrux::validate_public_key(&libcrux::MlKem768PublicKey::from(malformed)),
            "draw {draw}"
        );
        assert_eq!(
            kem::validate_encapsulation_key(&malformed, &mut scratch),
            Err(EncapsulationKeyError::NonCanonical),
            "draw {draw}"
        );
    }
}

#[test]
fn drawn_hash_mismatches_are_rejected_as_libcrux_rejects_them() {
    let mut random = SplitMix64::new(SEED ^ 2);
    let mut scratch = Scratch::EMPTY;
    let ciphertext = libcrux::MlKem768Ciphertext::from([0; CIPHERTEXT_BYTES]);
    for draw in 0..MALFORMED_DRAWS {
        let inputs = draw_inputs(&mut random);
        let valid: [u8; DECAPSULATION_KEY_BYTES] =
            ours(&inputs).decapsulation_key.try_into().unwrap();
        assert!(libcrux::validate_private_key(
            &libcrux::MlKem768PrivateKey::from(valid),
            &ciphertext
        ));
        assert_eq!(kem::validate_decapsulation_key(&valid, &mut scratch), Ok(()));
        let mut malformed = valid;
        let bit = (random.draw() % 256) as usize;
        malformed[HASH_OFFSET + bit / 8] ^= 1 << (bit % 8);
        assert!(
            !libcrux::validate_private_key(
                &libcrux::MlKem768PrivateKey::from(malformed),
                &ciphertext
            ),
            "draw {draw}"
        );
        assert_eq!(
            kem::validate_decapsulation_key(&malformed, &mut scratch),
            Err(DecapsulationKeyError::HashMismatch),
            "draw {draw}"
        );
    }
}

#[test]
fn drawn_noncanonical_embedded_keys_are_rejected_as_libcrux_rejects_their_public_part() {
    let mut random = SplitMix64::new(SEED ^ 3);
    let mut scratch = Scratch::EMPTY;
    for draw in 0..MALFORMED_DRAWS {
        let inputs = draw_inputs(&mut random);
        let valid: [u8; DECAPSULATION_KEY_BYTES] =
            ours(&inputs).decapsulation_key.try_into().unwrap();
        let field = (random.draw() % (VECTOR_BYTES as u64 / 3 * 2)) as usize;
        let value = MODULUS + (random.draw() % u64::from(4096 - MODULUS)) as u16;
        let malformed = with_field(valid, EMBEDDED_ENCAPSULATION_KEY_OFFSET, field, value);
        let embedded: [u8; ENCAPSULATION_KEY_BYTES] =
            malformed[EMBEDDED_ENCAPSULATION_KEY_OFFSET..HASH_OFFSET].try_into().unwrap();
        assert!(!libcrux::validate_public_key(&libcrux::MlKem768PublicKey::from(embedded)));
        assert_eq!(
            kem::validate_decapsulation_key(&malformed, &mut scratch),
            Err(DecapsulationKeyError::NonCanonicalEncapsulationKey),
            "draw {draw}"
        );
    }
}
