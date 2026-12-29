//! `bittensor_shield::aead` against the `XChaCha20Poly1305` of chacha20poly1305 0.10.1 with empty associated
//! data: every message length from 0 to 300 under drawn keys and nonces, block-boundary message
//! lengths, every rejected tag, and drawn associated data, which upstream binds into a tag that
//! the shield, which takes none, rejects.

use chacha20poly1305::aead::{AeadInPlace as _, KeyInit as _};
use chacha20poly1305::{Tag, XChaCha20Poly1305, XNonce};
use bittensor_shield::aead::{self, DecryptError, KEY_BYTES, NONCE_BYTES, TAG_BYTES};
use testing::SplitMix64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x5843_4841_4348_4130;

/// The longest message of the sweep over every length.
const MAX_SWEPT: usize = 300;

/// Draws per message length.
const DRAWS_PER_LENGTH: usize = 4;

/// The longest drawn associated data.
const MAX_ASSOCIATED: u64 = 80;

fn draw_bytes(random: &mut SplitMix64, len: usize) -> Vec<u8> {
    (0..len).map(|_| random.draw() as u8).collect()
}

fn draw_array<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    draw_bytes(random, N).try_into().unwrap()
}

/// Upstream's ciphertext and tag of `plaintext` with `associated` data.
fn upstream_seal(
    key: &[u8; KEY_BYTES],
    nonce: &[u8; NONCE_BYTES],
    associated: &[u8],
    plaintext: &[u8],
) -> (Vec<u8>, [u8; TAG_BYTES]) {
    let cipher = XChaCha20Poly1305::new(key.into());
    let mut buffer = plaintext.to_vec();
    let tag = cipher
        .encrypt_in_place_detached(XNonce::from_slice(nonce), associated, &mut buffer)
        .unwrap();
    (buffer, tag.into())
}

/// The shield's ciphertext and tag of `plaintext`.
fn ours_seal(
    key: &[u8; KEY_BYTES],
    nonce: &[u8; NONCE_BYTES],
    plaintext: &[u8],
) -> (Vec<u8>, [u8; TAG_BYTES]) {
    let mut ciphertext = vec![0; plaintext.len()];
    let mut tag = [0; TAG_BYTES];
    aead::encrypt(plaintext, nonce, key, &mut ciphertext, &mut tag).unwrap();
    (ciphertext, tag)
}

/// Checks both directions of one message, and that both reject one changed tag bit.
fn check(
    random: &mut SplitMix64,
    key: &[u8; KEY_BYTES],
    nonce: &[u8; NONCE_BYTES],
    plaintext: &[u8],
) {
    let (ciphertext, tag) = ours_seal(key, nonce, plaintext);
    assert_eq!(
        (ciphertext.clone(), tag),
        upstream_seal(key, nonce, &[], plaintext),
        "length {}",
        plaintext.len()
    );
    let mut opened = vec![0xA5; plaintext.len()];
    aead::decrypt(&ciphertext, tag, nonce, key, &mut opened).unwrap();
    assert_eq!(opened, plaintext);
    let cipher = XChaCha20Poly1305::new(key.into());
    let mut buffer = ciphertext.clone();
    cipher
        .decrypt_in_place_detached(
            XNonce::from_slice(nonce),
            &[],
            &mut buffer,
            Tag::from_slice(&tag),
        )
        .unwrap();
    assert_eq!(buffer, plaintext);
    let bit = (random.draw() % (TAG_BYTES as u64 * 8)) as usize;
    let mut changed = tag;
    changed[bit / 8] ^= 1 << (bit % 8);
    let mut untouched = vec![0xA5; plaintext.len()];
    assert_eq!(
        aead::decrypt(&ciphertext, changed, nonce, key, &mut untouched),
        Err(DecryptError::TagMismatch)
    );
    assert!(untouched.iter().all(|byte| *byte == 0xA5));
    let mut buffer = ciphertext;
    assert!(
        cipher
            .decrypt_in_place_detached(
                XNonce::from_slice(nonce),
                &[],
                &mut buffer,
                Tag::from_slice(&changed)
            )
            .is_err()
    );
}

#[test]
fn every_length_to_300_agrees_with_upstream_in_both_directions() {
    let mut random = SplitMix64::new(SEED);
    for len in 0..=MAX_SWEPT {
        for _ in 0..DRAWS_PER_LENGTH {
            let key = draw_array(&mut random);
            let nonce = draw_array(&mut random);
            let plaintext = draw_bytes(&mut random, len);
            check(&mut random, &key, &nonce, &plaintext);
        }
    }
}

#[test]
fn block_boundary_lengths_agree_with_upstream() {
    let key = [0x3C; KEY_BYTES];
    let nonce = [0x57; NONCE_BYTES];
    let message: Vec<u8> = (0..65_usize).map(|index| (index * 17 + 3) as u8).collect();
    let mut random = SplitMix64::new(SEED ^ 1);
    for len in [0, 1, 15, 16, 17, 63, 64, 65] {
        check(&mut random, &key, &nonce, &message[..len]);
    }
}

#[test]
fn a_ciphertext_changed_anywhere_is_rejected_by_both() {
    let mut random = SplitMix64::new(SEED ^ 2);
    let key = draw_array(&mut random);
    let nonce = draw_array(&mut random);
    let plaintext = draw_bytes(&mut random, 130);
    let (ciphertext, tag) = ours_seal(&key, &nonce, &plaintext);
    let cipher = XChaCha20Poly1305::new((&key).into());
    for index in 0..ciphertext.len() {
        let mut changed = ciphertext.clone();
        changed[index] ^= 1 << (random.draw() % 8);
        let mut untouched = vec![0xA5; plaintext.len()];
        assert_eq!(
            aead::decrypt(&changed, tag, &nonce, &key, &mut untouched),
            Err(DecryptError::TagMismatch)
        );
        assert!(untouched.iter().all(|byte| *byte == 0xA5));
        assert!(
            cipher
                .decrypt_in_place_detached(
                    XNonce::from_slice(&nonce),
                    &[],
                    &mut changed,
                    Tag::from_slice(&tag)
                )
                .is_err()
        );
    }
}

#[test]
fn drawn_associated_data_gives_upstream_a_tag_the_shield_rejects() {
    let mut random = SplitMix64::new(SEED ^ 3);
    for _ in 0..300 {
        let key = draw_array(&mut random);
        let nonce = draw_array(&mut random);
        let len = (random.draw() % 200) as usize;
        let plaintext = draw_bytes(&mut random, len);
        let associated_len = 1 + (random.draw() % MAX_ASSOCIATED) as usize;
        let associated = draw_bytes(&mut random, associated_len);
        let (ciphertext, tag) = upstream_seal(&key, &nonce, &associated, &plaintext);
        let (ours_ciphertext, ours_tag) = ours_seal(&key, &nonce, &plaintext);
        assert_eq!(ciphertext, ours_ciphertext, "the keystream does not depend on associated data");
        assert_ne!(tag, ours_tag);
        let mut untouched = vec![0xA5; len];
        assert_eq!(
            aead::decrypt(&ciphertext, tag, &nonce, &key, &mut untouched),
            Err(DecryptError::TagMismatch)
        );
        assert!(untouched.iter().all(|byte| *byte == 0xA5));
    }
}
