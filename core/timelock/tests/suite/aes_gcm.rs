//! AES-256-GCM against the `aes_256_gcm` table of `vectors::foreign`, plus tamper rejection
//! tests: a changed tag or ciphertext writes nothing.

use core::{array, iter};

use bittensor_timelock::aes_gcm::{self, OpenError, Scratch, SealError};
use testing::SplitMix64;
use vectors::foreign;
use vectors::table::Row;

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

/// The ciphertext and tag of `plaintext` under `key` and `nonce`.
fn seal(
    key: &[u8; aes_gcm::KEY_BYTES],
    nonce: [u8; aes_gcm::NONCE_BYTES],
    plaintext: &[u8],
) -> (Vec<u8>, [u8; aes_gcm::TAG_BYTES]) {
    let mut scratch = Scratch::EMPTY;
    let mut ciphertext = vec![0xA5; plaintext.len()];
    let tag = aes_gcm::seal(plaintext, nonce, key, &mut scratch, &mut ciphertext).unwrap();
    (ciphertext, tag)
}

#[test]
fn sealing_matches_every_row_of_the_foreign_table() {
    let mut rows = 0_usize;
    for row in foreign::AES256_GCM.rows() {
        assert!(bytes(&row, "aad").is_empty(), "{}", id(&row));
        let plaintext = bytes(&row, "plaintext");
        let (ciphertext, tag) = seal(&array(&row, "key"), array(&row, "nonce"), &plaintext);
        assert_eq!(ciphertext, bytes(&row, "ciphertext"), "{}", id(&row));
        assert_eq!(tag, array::<{ aes_gcm::TAG_BYTES }>(&row, "tag"), "{}", id(&row));
        assert_eq!([ciphertext, Vec::from(tag)].concat(), bytes(&row, "combined"), "{}", id(&row));
        rows += 1;
    }
    assert_eq!(rows, 3_usize);
}

#[test]
fn opening_recovers_the_plaintext_of_every_row_of_the_foreign_table() {
    let mut scratch = Scratch::EMPTY;
    for row in foreign::AES256_GCM.rows() {
        let ciphertext = bytes(&row, "ciphertext");
        let mut plaintext = vec![0xA5; ciphertext.len()];
        aes_gcm::open(
            &ciphertext,
            array(&row, "tag"),
            array(&row, "nonce"),
            &array(&row, "key"),
            &mut scratch,
            &mut plaintext,
        )
        .unwrap();
        assert_eq!(plaintext, bytes(&row, "plaintext"), "{}", id(&row));
    }
}

#[test]
fn a_changed_tag_of_the_32_byte_row_writes_nothing() {
    let mut scratch = Scratch::EMPTY;
    let row =
        foreign::AES256_GCM.rows().find(|row| id(row) == "message_32").expect("the row exists");
    let ciphertext = bytes(&row, "ciphertext");
    let mut tag: [u8; aes_gcm::TAG_BYTES] = array(&row, "tag");
    tag[0] ^= 1;
    let mut output = [0xA5_u8; 32];
    assert_eq!(
        aes_gcm::open(
            &ciphertext,
            tag,
            array(&row, "nonce"),
            &array(&row, "key"),
            &mut scratch,
            &mut output
        ),
        Err(OpenError::TagMismatch)
    );
    assert_eq!(output, [0xA5; 32]);
}

#[test]
fn every_changed_ciphertext_and_tag_byte_is_rejected_and_writes_nothing() {
    let mut scratch = Scratch::EMPTY;
    let key = [0x11; aes_gcm::KEY_BYTES];
    let nonce = [0x22; aes_gcm::NONCE_BYTES];
    let plaintext = [0x33; 64];
    let (ciphertext, tag) = seal(&key, nonce, &plaintext);
    let mut recovered = [0_u8; 64];
    aes_gcm::open(&ciphertext, tag, nonce, &key, &mut scratch, &mut recovered).unwrap();
    assert_eq!(recovered, plaintext);
    for index in 0..ciphertext.len() {
        let mut changed = ciphertext.clone();
        changed[index] ^= 1;
        let mut untouched = [0xA5_u8; 64];
        assert_eq!(
            aes_gcm::open(&changed, tag, nonce, &key, &mut scratch, &mut untouched),
            Err(OpenError::TagMismatch),
            "byte {index}"
        );
        assert_eq!(untouched, [0xA5; 64]);
    }
    for index in 0..aes_gcm::TAG_BYTES {
        let mut changed = tag;
        changed[index] ^= 1;
        let mut untouched = [0xA5_u8; 64];
        assert_eq!(
            aes_gcm::open(&ciphertext, changed, nonce, &key, &mut scratch, &mut untouched),
            Err(OpenError::TagMismatch),
            "tag byte {index}"
        );
        assert_eq!(untouched, [0xA5; 64]);
    }
}

#[test]
fn a_ciphertext_buffer_of_another_length_is_rejected_unwritten() {
    let mut scratch = Scratch::EMPTY;
    let mut ciphertext = [0xA5_u8; 15];
    assert_eq!(
        aes_gcm::seal(
            &[0; 16],
            [0; aes_gcm::NONCE_BYTES],
            &[0; aes_gcm::KEY_BYTES],
            &mut scratch,
            &mut ciphertext
        ),
        Err(SealError::LengthMismatch { plaintext: 16, ciphertext: 15 })
    );
    assert_eq!(ciphertext, [0xA5; 15]);
}

#[test]
fn a_plaintext_buffer_of_another_length_is_rejected_unwritten() {
    let mut scratch = Scratch::EMPTY;
    let (ciphertext, tag) = seal(&[7; aes_gcm::KEY_BYTES], [9; aes_gcm::NONCE_BYTES], &[1; 16]);
    let mut plaintext = [0xA5_u8; 17];
    assert_eq!(
        aes_gcm::open(
            &ciphertext,
            tag,
            [9; aes_gcm::NONCE_BYTES],
            &[7; aes_gcm::KEY_BYTES],
            &mut scratch,
            &mut plaintext
        ),
        Err(OpenError::LengthMismatch { ciphertext: 16, plaintext: 17 })
    );
    assert_eq!(plaintext, [0xA5; 17]);
}

#[test]
fn drawn_messages_open_to_their_plaintext() {
    let mut scratch = Scratch::EMPTY;
    let mut random = SplitMix64::new(0x4145_5347_434D_3031);
    for len in [0, 1, 15, 16, 17, 31, 32, 33, 63, 64, 65, 255, 256, 257, 1000] {
        let key: [u8; aes_gcm::KEY_BYTES] = array::from_fn(|_| random.draw().to_le_bytes()[0]);
        let nonce: [u8; aes_gcm::NONCE_BYTES] = array::from_fn(|_| random.draw().to_le_bytes()[0]);
        let plaintext: Vec<u8> =
            iter::repeat_with(|| random.draw().to_le_bytes()[0]).take(len).collect();
        let (ciphertext, tag) = seal(&key, nonce, &plaintext);
        let mut recovered = vec![0xA5; len];
        aes_gcm::open(&ciphertext, tag, nonce, &key, &mut scratch, &mut recovered).unwrap();
        assert_eq!(recovered, plaintext, "length {len}");
    }
}
