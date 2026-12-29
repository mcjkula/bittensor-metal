//! `XChaCha20-Poly1305` against the authenticated part of the small Shield ciphertext of
//! `vectors::foreign`, and rejection checks: a changed tag or ciphertext writes nothing.

use bittensor_shield::aead::{self, DecryptError, EncryptError};
use bittensor_shield::kem::{self, Scratch};
use vectors::foreign;
use vectors::table::{Row, Table};

/// Bytes of a Shield ciphertext before the nonce: the key hash of 16 bytes, the length prefix of
/// the KEM ciphertext of 2, and the KEM ciphertext.
const NONCE_OFFSET: usize = 16 + 2 + kem::CIPHERTEXT_BYTES;

/// Bytes of a Shield ciphertext before the authenticated ciphertext.
const AEAD_OFFSET: usize = NONCE_OFFSET + aead::NONCE_BYTES;

/// The authenticated part of the small Shield ciphertext and the key that seals it.
struct SmallVector {
    /// The shared secret that the sequential ML-KEM key pair encapsulates under the seed `m`.
    key: [u8; aead::KEY_BYTES],
    /// The nonce.
    nonce: [u8; aead::NONCE_BYTES],
    /// The plaintext.
    plaintext: Vec<u8>,
    /// The ciphertext, without the tag.
    ciphertext: Vec<u8>,
    /// The tag.
    tag: [u8; aead::TAG_BYTES],
}

/// The bytes of the hex cell `field` of `row`.
fn bytes(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).expect("the table has the field");
    let mut output = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the cell holds hex bytes");
    output
}

/// The row of `table` whose id is `id`.
fn row(table: Table, id: &str) -> Row {
    table
        .rows()
        .find(|row| row.get("id").expect("the table has ids").as_str() == id)
        .expect("the row exists")
}

/// The fixed-length bytes of the hex cell `field` of `row`.
fn array<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    <[u8; N]>::try_from(bytes(row, field)).expect("the cell holds the length")
}

/// The small Shield ciphertext, cut at the offsets of its envelope.
fn small_vector() -> SmallVector {
    let keys = row(foreign::ML_KEM768, "sequential");
    let shield = row(foreign::SHIELD_CIPHERTEXTS, "small");
    let mut scratch = Scratch::EMPTY;
    let mut encapsulation_key = [0; kem::ENCAPSULATION_KEY_BYTES];
    let mut decapsulation_key = [0; kem::DECAPSULATION_KEY_BYTES];
    let key_seed = array(&keys, "d");
    let rejection_seed = array(&keys, "z");
    kem::keygen(
        &key_seed,
        &rejection_seed,
        &mut scratch,
        &mut encapsulation_key,
        &mut decapsulation_key,
    );
    let mut kem_ciphertext = [0; kem::CIPHERTEXT_BYTES];
    let mut key = [0; kem::SHARED_SECRET_BYTES];
    let encapsulation_seed = array(&shield, "m");
    kem::encapsulate(
        &encapsulation_key,
        &encapsulation_seed,
        &mut scratch,
        &mut kem_ciphertext,
        &mut key,
    )
    .unwrap();
    let wire = bytes(&shield, "ciphertext");
    let (head, sealed) = wire.split_at_checked(AEAD_OFFSET).unwrap();
    let (_, nonce_bytes) = head.split_at_checked(NONCE_OFFSET).unwrap();
    let nonce = array(&shield, "nonce");
    assert_eq!(nonce_bytes, nonce);
    let (ciphertext, tag) = sealed.split_last_chunk::<{ aead::TAG_BYTES }>().unwrap();
    SmallVector {
        key,
        nonce,
        plaintext: bytes(&shield, "plaintext"),
        ciphertext: Vec::from(ciphertext),
        tag: *tag,
    }
}

#[test]
fn encryption_matches_the_small_shield_ciphertext() {
    let SmallVector { key, nonce, plaintext, ciphertext: expected_ciphertext, tag: expected_tag } =
        small_vector();
    let mut ciphertext = vec![0; plaintext.len()];
    let mut tag = [0; aead::TAG_BYTES];
    aead::encrypt(&plaintext, &nonce, &key, &mut ciphertext, &mut tag).unwrap();
    assert_eq!(ciphertext, expected_ciphertext);
    assert_eq!(tag, expected_tag);
}

#[test]
fn decryption_recovers_the_small_shield_plaintext() {
    let SmallVector { key, nonce, plaintext: expected_plaintext, ciphertext, tag } = small_vector();
    let mut plaintext = vec![0xA5; ciphertext.len()];
    aead::decrypt(&ciphertext, tag, &nonce, &key, &mut plaintext).unwrap();
    assert_eq!(plaintext, expected_plaintext);
}

#[test]
fn a_rejected_tag_leaves_the_plaintext_buffer_untouched() {
    let key = [0x3C; aead::KEY_BYTES];
    let nonce = [0x57; aead::NONCE_BYTES];
    let plaintext: Vec<u8> =
        (0..65_u8).map(|index| index.wrapping_mul(37).wrapping_add(11)).collect();
    let mut ciphertext = vec![0; plaintext.len()];
    let mut tag = [0; aead::TAG_BYTES];
    aead::encrypt(&plaintext, &nonce, &key, &mut ciphertext, &mut tag).unwrap();
    let mut changed_tag = tag;
    changed_tag[3] ^= 1;
    let mut output = ciphertext.clone();
    assert_eq!(
        aead::decrypt(&ciphertext, changed_tag, &nonce, &key, &mut output),
        Err(DecryptError::TagMismatch)
    );
    assert_eq!(output, ciphertext);
    aead::decrypt(&ciphertext, tag, &nonce, &key, &mut output).unwrap();
    assert_eq!(output, plaintext);
}

#[test]
fn every_changed_bit_of_the_tag_or_the_ciphertext_is_rejected() {
    let SmallVector { key, nonce, plaintext: _, ciphertext, tag } = small_vector();
    for index in 0..aead::TAG_BYTES {
        for bit in 0..u8::BITS {
            let mut changed = tag;
            changed[index] ^= 1_u8.checked_shl(bit).unwrap();
            check_tag_rejected(&ciphertext, changed, &nonce, &key);
        }
    }
    for index in 0..ciphertext.len() {
        let mut changed = ciphertext.clone();
        changed[index] ^= 0x80;
        check_tag_rejected(&changed, tag, &nonce, &key);
    }
}

/// Checks that `ciphertext` and `tag` are rejected and that nothing is written.
fn check_tag_rejected(
    ciphertext: &[u8],
    tag: [u8; aead::TAG_BYTES],
    nonce: &[u8; aead::NONCE_BYTES],
    key: &[u8; aead::KEY_BYTES],
) {
    let mut output = vec![0xA5; ciphertext.len()];
    assert_eq!(
        aead::decrypt(ciphertext, tag, nonce, key, &mut output),
        Err(DecryptError::TagMismatch)
    );
    assert!(output.iter().all(|byte| *byte == 0xA5));
}

#[test]
fn a_buffer_of_another_length_is_rejected_and_nothing_is_written() {
    let key = [0x3C; aead::KEY_BYTES];
    let nonce = [0x57; aead::NONCE_BYTES];
    let mut ciphertext = [0xCC; 4];
    let mut tag = [0xCC; aead::TAG_BYTES];
    assert_eq!(
        aead::encrypt(&[1, 2, 3], &nonce, &key, &mut ciphertext, &mut tag),
        Err(EncryptError::LengthMismatch { plaintext: 3, ciphertext: 4 })
    );
    assert_eq!((ciphertext, tag), ([0xCC; 4], [0xCC; aead::TAG_BYTES]));
    let mut plaintext = [0xCC; 2];
    assert_eq!(
        aead::decrypt(&[1, 2, 3], tag, &nonce, &key, &mut plaintext),
        Err(DecryptError::LengthMismatch { ciphertext: 3, plaintext: 2 })
    );
    assert_eq!(plaintext, [0xCC; 2]);
}

#[test]
fn every_aead_error_names_its_condition() {
    assert_eq!(
        format!("{}", EncryptError::LengthMismatch { plaintext: 3, ciphertext: 4 }),
        "the ciphertext buffer holds 4 bytes for a plaintext of 3"
    );
    assert_eq!(
        format!("{}", EncryptError::MessageTooLong),
        "the plaintext exceeds the XChaCha20 counter"
    );
    assert_eq!(
        format!("{}", DecryptError::LengthMismatch { ciphertext: 3, plaintext: 2 }),
        "the plaintext buffer holds 2 bytes for a ciphertext of 3"
    );
    assert_eq!(
        format!("{}", DecryptError::MessageTooLong),
        "the ciphertext exceeds the XChaCha20 counter"
    );
    assert_eq!(
        format!("{}", DecryptError::TagMismatch),
        "the tag does not authenticate the ciphertext"
    );
}
