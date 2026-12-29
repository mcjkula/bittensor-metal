//! `bittensor_crypto::falcon` against `fn-dsa 0.3.0` (`fn-dsa-kgen`, `fn-dsa-sign`, `fn-dsa-vrfy`,
//! `fn-dsa-comm`, `no_avx2`, `HASH_ID_ORIGINAL_FALCON`): bit-for-bit key generation, public-key
//! derivation, padded signature generation, bidirectional cross-verification (including streaming
//! `HashToPoint`), and malformed/tampered rejection for both Falcon-512 and Falcon-1024.

use bittensor_crypto::falcon::{
    self, DEGREE_512, DEGREE_1024, HashToPoint, KeygenScratch512, KeygenScratch1024, NONCE_BYTES,
    PUBLIC_KEY_BYTES_512, PUBLIC_KEY_BYTES_1024, SECRET_KEY_BYTES_512, SECRET_KEY_BYTES_1024,
    SEED_BYTES, SIGNATURE_BYTES_512, SIGNATURE_BYTES_1024, SecretKey512, SecretKey1024,
    SignScratch512, SignScratch1024, VerifyScratch512, VerifyScratch1024,
};
use fn_dsa_comm::shake::SHAKE256 as UpstreamShake256;
use fn_dsa_comm::{CryptoRng, RngCore, RngError};
use fn_dsa_kgen::{
    FN_DSA_LOGN_512, FN_DSA_LOGN_1024, KeyPairGenerator as _, KeyPairGenerator512,
    KeyPairGenerator1024,
};
use fn_dsa_sign::{
    DOMAIN_NONE, HASH_ID_ORIGINAL_FALCON, SigningKey as _, SigningKey512, SigningKey1024,
};
use fn_dsa_vrfy::{VerifyingKey as _, VerifyingKey512, VerifyingKey1024};
use testing::SplitMix64;

/// Seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0xFA1C_0451_2102_4001;

/// Deterministic RNG that yields one fixed 32-byte keygen seed to `fn-dsa-kgen`.
struct FixedSeedRng {
    seed: [u8; SEED_BYTES],
    used: bool,
}

impl FixedSeedRng {
    const fn new(seed: [u8; SEED_BYTES]) -> Self {
        Self { seed, used: false }
    }
}

impl RngCore for FixedSeedRng {
    fn next_u32(&mut self) -> u32 {
        unimplemented!("fn-dsa-kgen reads the 32-byte seed via fill_bytes")
    }

    fn next_u64(&mut self) -> u64 {
        unimplemented!("fn-dsa-kgen reads the 32-byte seed via fill_bytes")
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        assert!(!self.used, "FixedSeedRng consumed more than once");
        assert_eq!(dest.len(), SEED_BYTES);
        *dest.first_chunk_mut::<SEED_BYTES>().unwrap() = self.seed;
        self.used = true;
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), RngError> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for FixedSeedRng {}

/// Deterministic SHAKE256 stream RNG matching `bittensor_crypto::falcon::sign_{512,1024}_original`.
struct ShakeStreamRng {
    xof: UpstreamShake256,
}

impl ShakeStreamRng {
    fn new(entropy: &[u8]) -> Self {
        let mut xof = UpstreamShake256::new();
        xof.inject(entropy);
        xof.flip();
        Self { xof }
    }
}

impl RngCore for ShakeStreamRng {
    fn next_u32(&mut self) -> u32 {
        let mut bytes = [0_u8; 4];
        self.fill_bytes(&mut bytes);
        u32::from_le_bytes(bytes)
    }

    fn next_u64(&mut self) -> u64 {
        let mut bytes = [0_u8; 8];
        self.fill_bytes(&mut bytes);
        u64::from_le_bytes(bytes)
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        self.xof.extract(dest);
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), RngError> {
        self.fill_bytes(dest);
        Ok(())
    }
}

impl CryptoRng for ShakeStreamRng {}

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

#[test]
fn falcon_512_keygen_and_public_key_derivation_agree_bit_for_bit() {
    let mut random = SplitMix64::new(SEED);
    let mut keygen_scratch = Box::new(KeygenScratch512::EMPTY);
    let mut sign_scratch = Box::new(SignScratch512::EMPTY);
    let mut upstream_kg = Box::new(KeyPairGenerator512::default());

    let mut seeds = vec![[0_u8; SEED_BYTES], [0xFF_u8; SEED_BYTES]];
    for _ in 0..8 {
        seeds.push(draw_array::<SEED_BYTES>(&mut random));
    }

    for (index, seed) in seeds.iter().enumerate() {
        let mut ours_pk = [0_u8; PUBLIC_KEY_BYTES_512];
        let mut ours_sk = SecretKey512::ZERO;
        falcon::keygen_512_from_seed(seed, &mut keygen_scratch, &mut ours_pk, &mut ours_sk)
            .unwrap();

        let mut theirs_sk = [0_u8; SECRET_KEY_BYTES_512];
        let mut theirs_pk = [0_u8; PUBLIC_KEY_BYTES_512];
        let mut rng = FixedSeedRng::new(*seed);
        upstream_kg.keygen(FN_DSA_LOGN_512, &mut rng, &mut theirs_sk, &mut theirs_pk);

        assert_eq!(*ours_sk.expose_secret(), theirs_sk, "Falcon-512 sk mismatch on seed {index}");
        assert_eq!(ours_pk, theirs_pk, "Falcon-512 pk mismatch on seed {index}");

        let mut derived_pk = [0_u8; PUBLIC_KEY_BYTES_512];
        falcon::public_key_512(&ours_sk, &mut sign_scratch, &mut derived_pk).unwrap();
        assert_eq!(derived_pk, theirs_pk, "Falcon-512 derived pk mismatch on seed {index}");

        let upstream_sk = SigningKey512::decode(&theirs_sk).unwrap();
        let mut upstream_derived_pk = [0_u8; PUBLIC_KEY_BYTES_512];
        upstream_sk.to_verifying_key(&mut upstream_derived_pk);
        assert_eq!(upstream_derived_pk, ours_pk, "upstream derived pk mismatch on seed {index}");
    }
}

#[test]
fn falcon_1024_keygen_and_public_key_derivation_agree_bit_for_bit() {
    let mut random = SplitMix64::new(SEED ^ 1);
    let mut keygen_scratch = Box::new(KeygenScratch1024::EMPTY);
    let mut sign_scratch = Box::new(SignScratch1024::EMPTY);
    let mut upstream_kg = Box::new(KeyPairGenerator1024::default());

    let mut seeds = vec![[0_u8; SEED_BYTES], [0xFF_u8; SEED_BYTES]];
    for _ in 0..4 {
        seeds.push(draw_array::<SEED_BYTES>(&mut random));
    }

    for (index, seed) in seeds.iter().enumerate() {
        let mut ours_pk = [0_u8; PUBLIC_KEY_BYTES_1024];
        let mut ours_sk = SecretKey1024::ZERO;
        falcon::keygen_1024_from_seed(seed, &mut keygen_scratch, &mut ours_pk, &mut ours_sk)
            .unwrap();

        let mut theirs_sk = [0_u8; SECRET_KEY_BYTES_1024];
        let mut theirs_pk = [0_u8; PUBLIC_KEY_BYTES_1024];
        let mut rng = FixedSeedRng::new(*seed);
        upstream_kg.keygen(FN_DSA_LOGN_1024, &mut rng, &mut theirs_sk, &mut theirs_pk);

        assert_eq!(*ours_sk.expose_secret(), theirs_sk, "Falcon-1024 sk mismatch on seed {index}");
        assert_eq!(ours_pk, theirs_pk, "Falcon-1024 pk mismatch on seed {index}");

        let mut derived_pk = [0_u8; PUBLIC_KEY_BYTES_1024];
        falcon::public_key_1024(&ours_sk, &mut sign_scratch, &mut derived_pk).unwrap();
        assert_eq!(derived_pk, theirs_pk, "Falcon-1024 derived pk mismatch on seed {index}");

        let upstream_sk = SigningKey1024::decode(&theirs_sk).unwrap();
        let mut upstream_derived_pk = [0_u8; PUBLIC_KEY_BYTES_1024];
        upstream_sk.to_verifying_key(&mut upstream_derived_pk);
        assert_eq!(upstream_derived_pk, ours_pk, "upstream derived pk mismatch on seed {index}");
    }
}

#[test]
fn falcon_512_sign_and_cross_verify_agree_bit_for_bit() {
    let mut random = SplitMix64::new(SEED ^ 2);
    let mut keygen_scratch = Box::new(KeygenScratch512::EMPTY);
    let mut sign_scratch = Box::new(SignScratch512::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch512::EMPTY);

    for key_draw in 0..4 {
        let key_seed = draw_array::<SEED_BYTES>(&mut random);
        let mut pk = [0_u8; PUBLIC_KEY_BYTES_512];
        let mut sk = SecretKey512::ZERO;
        falcon::keygen_512_from_seed(&key_seed, &mut keygen_scratch, &mut pk, &mut sk).unwrap();

        let mut upstream_sk = Box::new(SigningKey512::decode(sk.expose_secret()).unwrap());
        let upstream_vk = VerifyingKey512::decode(&pk).unwrap();

        for (msg_idx, msg_len) in [0_usize, 1, 32, 136, 273].into_iter().enumerate() {
            let message = draw_vec(&mut random, msg_len);
            let entropy = draw_array::<48>(&mut random);

            let mut ours_sig = [0_u8; SIGNATURE_BYTES_512];
            falcon::sign_512_original(&sk, &message, &entropy, &mut sign_scratch, &mut ours_sig)
                .unwrap();

            let mut theirs_sig = [0_u8; SIGNATURE_BYTES_512];
            let mut rng = ShakeStreamRng::new(&entropy);
            upstream_sk.sign(
                &mut rng,
                &DOMAIN_NONE,
                &HASH_ID_ORIGINAL_FALCON,
                &message,
                &mut theirs_sig,
            );

            assert_eq!(
                ours_sig, theirs_sig,
                "Falcon-512 signature mismatch: key {key_draw}, msg {msg_idx}"
            );

            // Cross-verify Metal -> fn-dsa-vrfy and fn-dsa-sign -> Metal.
            assert!(
                upstream_vk.verify(&ours_sig, &DOMAIN_NONE, &HASH_ID_ORIGINAL_FALCON, &message),
                "fn-dsa-vrfy rejected Metal Falcon-512 sig: key {key_draw}, msg {msg_idx}"
            );
            assert_eq!(
                falcon::verify_512_original(&pk, &message, &theirs_sig, &mut verify_scratch),
                Ok(()),
                "Metal rejected fn-dsa-sign Falcon-512 sig: key {key_draw}, msg {msg_idx}"
            );

            // Streaming `HashToPoint` across chunk splits agrees with `verify_512_point`.
            let nonce = <&[u8; NONCE_BYTES]>::try_from(&theirs_sig[1..41]).unwrap();
            let mut hasher = HashToPoint::new(nonce);
            let split = message.len() / 3;
            hasher.update(&message[..split]);
            hasher.update(&message[split..]);
            let mut point = [0_u16; DEGREE_512];
            assert!(hasher.finish_512(&mut point));
            assert_eq!(
                falcon::verify_512_point(&pk, &point, &theirs_sig, &mut verify_scratch),
                Ok(()),
                "Metal verify_512_point failed: key {key_draw}, msg {msg_idx}"
            );
        }
    }
}

#[test]
fn falcon_1024_sign_and_cross_verify_agree_bit_for_bit() {
    let mut random = SplitMix64::new(SEED ^ 3);
    let mut keygen_scratch = Box::new(KeygenScratch1024::EMPTY);
    let mut sign_scratch = Box::new(SignScratch1024::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch1024::EMPTY);

    for key_draw in 0..3 {
        let key_seed = draw_array::<SEED_BYTES>(&mut random);
        let mut pk = [0_u8; PUBLIC_KEY_BYTES_1024];
        let mut sk = SecretKey1024::ZERO;
        falcon::keygen_1024_from_seed(&key_seed, &mut keygen_scratch, &mut pk, &mut sk).unwrap();

        let mut upstream_sk = Box::new(SigningKey1024::decode(sk.expose_secret()).unwrap());
        let upstream_vk = VerifyingKey1024::decode(&pk).unwrap();

        for (msg_idx, msg_len) in [0_usize, 1, 32, 136, 273].into_iter().enumerate() {
            let message = draw_vec(&mut random, msg_len);
            let entropy = draw_array::<48>(&mut random);

            let mut ours_sig = [0_u8; SIGNATURE_BYTES_1024];
            falcon::sign_1024_original(&sk, &message, &entropy, &mut sign_scratch, &mut ours_sig)
                .unwrap();

            let mut theirs_sig = [0_u8; SIGNATURE_BYTES_1024];
            let mut rng = ShakeStreamRng::new(&entropy);
            upstream_sk.sign(
                &mut rng,
                &DOMAIN_NONE,
                &HASH_ID_ORIGINAL_FALCON,
                &message,
                &mut theirs_sig,
            );

            assert_eq!(
                ours_sig, theirs_sig,
                "Falcon-1024 signature mismatch: key {key_draw}, msg {msg_idx}"
            );

            // Cross-verify Metal -> fn-dsa-vrfy and fn-dsa-sign -> Metal.
            assert!(
                upstream_vk.verify(&ours_sig, &DOMAIN_NONE, &HASH_ID_ORIGINAL_FALCON, &message),
                "fn-dsa-vrfy rejected Metal Falcon-1024 sig: key {key_draw}, msg {msg_idx}"
            );
            assert_eq!(
                falcon::verify_1024_original(&pk, &message, &theirs_sig, &mut verify_scratch),
                Ok(()),
                "Metal rejected fn-dsa-sign Falcon-1024 sig: key {key_draw}, msg {msg_idx}"
            );

            // Streaming `HashToPoint` across chunk splits agrees with `verify_1024_point`.
            let nonce = <&[u8; NONCE_BYTES]>::try_from(&theirs_sig[1..41]).unwrap();
            let mut hasher = HashToPoint::new(nonce);
            let split = message.len() / 2;
            hasher.update(&message[..split]);
            hasher.update(&message[split..]);
            let mut point = [0_u16; DEGREE_1024];
            assert!(hasher.finish_1024(&mut point));
            assert_eq!(
                falcon::verify_1024_point(&pk, &point, &theirs_sig, &mut verify_scratch),
                Ok(()),
                "Metal verify_1024_point failed: key {key_draw}, msg {msg_idx}"
            );
        }
    }
}

#[test]
fn falcon_512_rejects_malformed_and_tampered_inputs_identically() {
    let mut random = SplitMix64::new(SEED ^ 4);
    let mut keygen_scratch = Box::new(KeygenScratch512::EMPTY);
    let mut sign_scratch = Box::new(SignScratch512::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch512::EMPTY);

    let key_seed = draw_array::<SEED_BYTES>(&mut random);
    let mut pk = [0_u8; PUBLIC_KEY_BYTES_512];
    let mut sk = SecretKey512::ZERO;
    falcon::keygen_512_from_seed(&key_seed, &mut keygen_scratch, &mut pk, &mut sk).unwrap();
    let upstream_vk = VerifyingKey512::decode(&pk).unwrap();

    let message = b"falcon-512 differential negative test payload";
    let entropy = draw_array::<48>(&mut random);
    let mut sig = [0_u8; SIGNATURE_BYTES_512];
    falcon::sign_512_original(&sk, message, &entropy, &mut sign_scratch, &mut sig).unwrap();

    assert_eq!(falcon::verify_512_original(&pk, message, &sig, &mut verify_scratch), Ok(()));
    assert!(upstream_vk.verify(&sig, &DOMAIN_NONE, &HASH_ID_ORIGINAL_FALCON, message));

    // Tampered signature header byte.
    for bad_header in [0x00_u8, 0x29, 0x30, 0x38, 0x3A, 0xFF] {
        let mut bad_sig = sig;
        bad_sig[0] = bad_header;
        assert!(falcon::verify_512_original(&pk, message, &bad_sig, &mut verify_scratch).is_err());
        assert!(!upstream_vk.verify(&bad_sig, &DOMAIN_NONE, &HASH_ID_ORIGINAL_FALCON, message));
    }

    // Mutated nonce, Golomb-Rice body, and trailing zero-padding byte.
    for offset in [1_usize, 20, 40, 41, 100, 300, SIGNATURE_BYTES_512 - 1] {
        let mut bad_sig = sig;
        bad_sig[offset] ^= 0x01;
        assert!(
            falcon::verify_512_original(&pk, message, &bad_sig, &mut verify_scratch).is_err(),
            "Metal accepted Falcon-512 sig mutation at offset {offset}"
        );
        assert!(
            !upstream_vk.verify(&bad_sig, &DOMAIN_NONE, &HASH_ID_ORIGINAL_FALCON, message),
            "fn-dsa-vrfy accepted Falcon-512 sig mutation at offset {offset}"
        );
    }

    // Wrong message (bit flip, appended byte, truncated).
    let mut flipped_msg = Vec::from(message.as_slice());
    flipped_msg[0] ^= 0x01;
    let mut extended_msg = Vec::from(message.as_slice());
    extended_msg.push(0);
    for bad_msg in [flipped_msg.as_slice(), extended_msg.as_slice(), &message[..message.len() - 1]]
    {
        assert!(falcon::verify_512_original(&pk, bad_msg, &sig, &mut verify_scratch).is_err());
        assert!(!upstream_vk.verify(&sig, &DOMAIN_NONE, &HASH_ID_ORIGINAL_FALCON, bad_msg));
    }

    // Noncanonical public key header and out-of-range 14-bit coefficient (>= 12289).
    for bad_header in [0x00_u8, 0x08, 0x0A, 0x19] {
        let mut bad_pk = pk;
        bad_pk[0] = bad_header;
        assert!(falcon::verify_512_original(&bad_pk, message, &sig, &mut verify_scratch).is_err());
        assert!(VerifyingKey512::decode(&bad_pk).is_none());
    }
    let mut noncanonical_pk = pk;
    noncanonical_pk[1] = 0xFF;
    noncanonical_pk[2] = 0xFC;
    assert!(
        falcon::verify_512_original(&noncanonical_pk, message, &sig, &mut verify_scratch).is_err()
    );
    assert!(VerifyingKey512::decode(&noncanonical_pk).is_none());
}

#[test]
fn falcon_1024_rejects_malformed_and_tampered_inputs_identically() {
    let mut random = SplitMix64::new(SEED ^ 5);
    let mut keygen_scratch = Box::new(KeygenScratch1024::EMPTY);
    let mut sign_scratch = Box::new(SignScratch1024::EMPTY);
    let mut verify_scratch = Box::new(VerifyScratch1024::EMPTY);

    let key_seed = draw_array::<SEED_BYTES>(&mut random);
    let mut pk = [0_u8; PUBLIC_KEY_BYTES_1024];
    let mut sk = SecretKey1024::ZERO;
    falcon::keygen_1024_from_seed(&key_seed, &mut keygen_scratch, &mut pk, &mut sk).unwrap();
    let upstream_vk = VerifyingKey1024::decode(&pk).unwrap();

    let message = b"falcon-1024 differential negative test payload";
    let entropy = draw_array::<48>(&mut random);
    let mut sig = [0_u8; SIGNATURE_BYTES_1024];
    falcon::sign_1024_original(&sk, message, &entropy, &mut sign_scratch, &mut sig).unwrap();

    assert_eq!(falcon::verify_1024_original(&pk, message, &sig, &mut verify_scratch), Ok(()));
    assert!(upstream_vk.verify(&sig, &DOMAIN_NONE, &HASH_ID_ORIGINAL_FALCON, message));

    // Tampered signature header byte.
    for bad_header in [0x00_u8, 0x2A, 0x30, 0x39, 0x3B, 0xFF] {
        let mut bad_sig = sig;
        bad_sig[0] = bad_header;
        assert!(falcon::verify_1024_original(&pk, message, &bad_sig, &mut verify_scratch).is_err());
        assert!(!upstream_vk.verify(&bad_sig, &DOMAIN_NONE, &HASH_ID_ORIGINAL_FALCON, message));
    }

    // Mutated nonce, Golomb-Rice body, and trailing zero-padding byte.
    for offset in [1_usize, 20, 40, 41, 100, 600, SIGNATURE_BYTES_1024 - 1] {
        let mut bad_sig = sig;
        bad_sig[offset] ^= 0x01;
        assert!(
            falcon::verify_1024_original(&pk, message, &bad_sig, &mut verify_scratch).is_err(),
            "Metal accepted Falcon-1024 sig mutation at offset {offset}"
        );
        assert!(
            !upstream_vk.verify(&bad_sig, &DOMAIN_NONE, &HASH_ID_ORIGINAL_FALCON, message),
            "fn-dsa-vrfy accepted Falcon-1024 sig mutation at offset {offset}"
        );
    }

    // Wrong message (bit flip, appended byte, truncated).
    let mut flipped_msg = Vec::from(message.as_slice());
    flipped_msg[0] ^= 0x01;
    let mut extended_msg = Vec::from(message.as_slice());
    extended_msg.push(0);
    for bad_msg in [flipped_msg.as_slice(), extended_msg.as_slice(), &message[..message.len() - 1]]
    {
        assert!(falcon::verify_1024_original(&pk, bad_msg, &sig, &mut verify_scratch).is_err());
        assert!(!upstream_vk.verify(&sig, &DOMAIN_NONE, &HASH_ID_ORIGINAL_FALCON, bad_msg));
    }

    // Noncanonical public key header and out-of-range 14-bit coefficient (>= 12289).
    for bad_header in [0x00_u8, 0x09, 0x0B, 0x1A] {
        let mut bad_pk = pk;
        bad_pk[0] = bad_header;
        assert!(falcon::verify_1024_original(&bad_pk, message, &sig, &mut verify_scratch).is_err());
        assert!(VerifyingKey1024::decode(&bad_pk).is_none());
    }
    let mut noncanonical_pk = pk;
    noncanonical_pk[1] = 0xFF;
    noncanonical_pk[2] = 0xFC;
    assert!(
        falcon::verify_1024_original(&noncanonical_pk, message, &sig, &mut verify_scratch).is_err()
    );
    assert!(VerifyingKey1024::decode(&noncanonical_pk).is_none());
}
