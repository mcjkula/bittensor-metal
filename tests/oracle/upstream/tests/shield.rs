//! `bittensor_shield::ciphertext` against the envelope Subtensor writes and reads: the `seal` of the
//! `bittensor-core` SDK and the `unshield` of `pallet-shield`, rebuilt from the crates they call,
//! ml-kem 0.2.3, chacha20poly1305 0.10.1 and twox-hash 2.1.5. The envelope is the key hash, the
//! KEM ciphertext's length as a little-endian u16, the KEM ciphertext, the nonce and the AEAD
//! ciphertext with its tag, with empty associated data.
//!
//! Under drawn key seeds, encapsulation seeds, nonces and plaintexts of every length from 0 to
//! 300 and at the limit, the ciphertext of `ciphertext::encrypt` is byte for byte upstream's seal
//! with its random number generator replaying the encapsulation seed and the nonce; upstream's
//! unshield opens it; `ciphertext::unshield` opens upstream's seal; and both reject each changed
//! byte of the KEM ciphertext, nonce, body and tag. Upstream reads the key hash only to pick the
//! key, which `unshield` checks against the key it is given.

use chacha20poly1305::aead::{Aead as _, KeyInit as _, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use core::hash::Hasher as _;
use ml_kem::kem::{Decapsulate as _, DecapsulationKey, EncapsulationKey};
use ml_kem::{
    B32, Ciphertext, EncapsulateDeterministic as _, EncodedSizeUser as _, KemCore as _, MlKem768,
    MlKem768Params,
};
use bittensor_shield::aead::NONCE_BYTES;
use bittensor_shield::ciphertext::{self, MAX_CIPHERTEXT_BYTES, OVERHEAD_BYTES, Scratch};
use bittensor_shield::kem::{DECAPSULATION_KEY_BYTES, ENCAPSULATION_KEY_BYTES, SEED_BYTES};
use testing::SplitMix64;
use twox_hash::XxHash64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x5348_4945_4C44_0007;

/// Bytes of the key hash.
const KEY_HASH_BYTES: usize = 16;

/// Bytes of the ML-KEM-768 ciphertext.
const KEM_BYTES: usize = 1088;

fn draw<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0; N];
    for chunk in bytes.chunks_mut(8) {
        let word = random.draw().to_le_bytes();
        chunk.copy_from_slice(&word[..chunk.len()]);
    }
    bytes
}

/// Substrate's `twox_128`, as the SDK writes it.
fn twox_128(data: &[u8]) -> [u8; KEY_HASH_BYTES] {
    let mut out = [0_u8; KEY_HASH_BYTES];
    for (seed, half) in out.chunks_mut(8).enumerate() {
        let mut hasher = XxHash64::with_seed(seed as u64);
        hasher.write(data);
        half.copy_from_slice(&hasher.finish().to_le_bytes());
    }
    out
}

/// The SDK's `seal` with the key hash, its random draws replayed from `m` and `nonce`.
fn upstream_seal(
    key: &[u8; ENCAPSULATION_KEY_BYTES],
    plaintext: &[u8],
    m: &[u8; SEED_BYTES],
    nonce: &[u8; NONCE_BYTES],
) -> Vec<u8> {
    let encoded = key.as_slice().try_into().unwrap();
    let public = EncapsulationKey::<MlKem768Params>::from_bytes(encoded);
    let (kem, secret) = public.encapsulate_deterministic(&B32::from(*m)).unwrap();
    let aead = XChaCha20Poly1305::new(secret.as_slice().into());
    let body =
        aead.encrypt(XNonce::from_slice(nonce), Payload { msg: plaintext, aad: &[] }).unwrap();
    let mut out = twox_128(key).to_vec();
    out.extend_from_slice(&(KEM_BYTES as u16).to_le_bytes());
    out.extend_from_slice(kem.as_slice());
    out.extend_from_slice(nonce);
    out.extend_from_slice(&body);
    out
}

/// The pallet's `unshield` after its parse of the envelope.
fn upstream_unshield(key: &[u8; DECAPSULATION_KEY_BYTES], envelope: &[u8]) -> Option<Vec<u8>> {
    let rest = envelope.get(KEY_HASH_BYTES..)?;
    let (length, rest) = rest.split_at_checked(2)?;
    let kem_len = usize::from(u16::from_le_bytes(length.try_into().ok()?));
    let (kem, rest) = rest.split_at_checked(kem_len)?;
    let (nonce, body) = rest.split_at_checked(NONCE_BYTES)?;
    let secret_key =
        DecapsulationKey::<MlKem768Params>::from_bytes(key.as_slice().try_into().ok()?);
    let ciphertext = Ciphertext::<MlKem768>::try_from(kem).ok()?;
    let secret = secret_key.decapsulate(&ciphertext).ok()?;
    let aead = XChaCha20Poly1305::new(secret.as_slice().into());
    aead.decrypt(XNonce::from_slice(nonce), Payload { msg: body, aad: &[] }).ok()
}

/// A key pair upstream derives from drawn seeds.
fn key_pair(
    random: &mut SplitMix64,
) -> ([u8; ENCAPSULATION_KEY_BYTES], [u8; DECAPSULATION_KEY_BYTES]) {
    let d = B32::from(draw::<SEED_BYTES>(random));
    let z = B32::from(draw::<SEED_BYTES>(random));
    let (secret, public) = MlKem768::generate_deterministic(&d, &z);
    (
        public.as_bytes().as_slice().try_into().unwrap(),
        secret.as_bytes().as_slice().try_into().unwrap(),
    )
}

fn sealed(
    key: &[u8; ENCAPSULATION_KEY_BYTES],
    plaintext: &[u8],
    m: &[u8; SEED_BYTES],
    nonce: &[u8; NONCE_BYTES],
) -> Vec<u8> {
    let mut scratch = Scratch::EMPTY;
    let mut out = vec![0_u8; plaintext.len() + OVERHEAD_BYTES];
    let len = ciphertext::encrypt(key, plaintext, m, nonce, &mut scratch, &mut out).unwrap();
    out.truncate(len);
    out
}

fn opened(key: &[u8; DECAPSULATION_KEY_BYTES], envelope: &[u8]) -> Option<Vec<u8>> {
    let mut scratch = Scratch::EMPTY;
    let mut out = vec![0_u8; envelope.len()];
    let len = ciphertext::unshield(key, envelope, &mut scratch, &mut out).ok()?;
    out.truncate(len);
    Some(out)
}

#[test]
fn seals_match_upstream_and_open_both_ways() {
    let mut random = SplitMix64::new(SEED);
    let lengths = (0..=300).chain([
        1000,
        4096,
        MAX_CIPHERTEXT_BYTES - OVERHEAD_BYTES - 1,
        MAX_CIPHERTEXT_BYTES - OVERHEAD_BYTES,
    ]);
    for len in lengths {
        let (public, secret) = key_pair(&mut random);
        let m = draw::<SEED_BYTES>(&mut random);
        let nonce = draw::<NONCE_BYTES>(&mut random);
        let plaintext: Vec<u8> = (0..len).map(|_| random.draw() as u8).collect();
        let ours = sealed(&public, &plaintext, &m, &nonce);
        let theirs = upstream_seal(&public, &plaintext, &m, &nonce);
        assert_eq!(ours, theirs, "the seal of {len} bytes");
        assert_eq!(
            upstream_unshield(&secret, &ours).as_deref(),
            Some(plaintext.as_slice()),
            "upstream opens {len} bytes"
        );
        assert_eq!(
            opened(&secret, &theirs).as_deref(),
            Some(plaintext.as_slice()),
            "unshield opens {len} bytes"
        );
    }
}

#[test]
fn both_reject_every_changed_byte_after_the_key_hash() {
    let mut random = SplitMix64::new(SEED ^ 1);
    let (public, secret) = key_pair(&mut random);
    let plaintext: Vec<u8> = (0..40).map(|_| random.draw() as u8).collect();
    let envelope = upstream_seal(&public, &plaintext, &draw(&mut random), &draw(&mut random));
    for at in KEY_HASH_BYTES + 2..envelope.len() {
        let mut changed = envelope.clone();
        changed[at] ^= 1 << (random.draw() % 8);
        assert_eq!(upstream_unshield(&secret, &changed), None, "upstream rejects byte {at}");
        assert_eq!(opened(&secret, &changed), None, "unshield rejects byte {at}");
    }
    let (_, other) = key_pair(&mut random);
    assert_eq!(upstream_unshield(&other, &envelope), None, "upstream rejects another key");
    assert_eq!(opened(&other, &envelope), None, "unshield rejects another key");
}
