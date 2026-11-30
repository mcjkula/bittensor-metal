extern crate alloc;

use alloc::vec::Vec;

use vectors::foreign;
use vectors::table::{Row, Table};

use super::*;

/// The byte every untouched output byte holds.
const UNTOUCHED: u8 = 0xCC;

/// The row `id` of `table`.
fn row(table: Table, id: &str) -> Row {
    table.rows().find(|row| row.get("id").unwrap().as_str() == id).unwrap()
}

/// The fixed-length bytes of the hex cell `field` of `row`.
fn bytes<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field).unwrap().parse_bytes().unwrap()
}

/// The bytes of the hex cell `field` of `row`.
fn cell(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).unwrap();
    let mut buffer = alloc::vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut buffer).unwrap();
    buffer
}

/// The decapsulation key of the sequential ML-KEM-768 vector.
fn decapsulation_key() -> [u8; kem::DECAPSULATION_KEY_BYTES] {
    bytes(&row(foreign::ML_KEM768, "sequential"), "dk")
}

/// The encapsulation key of the sequential ML-KEM-768 vector.
fn encapsulation_key() -> [u8; kem::ENCAPSULATION_KEY_BYTES] {
    bytes(&row(foreign::ML_KEM768, "sequential"), "ek")
}

/// The unsigned cell `field` of `row`.
fn unsigned(row: &Row, field: &str) -> usize {
    usize::try_from(row.get(field).unwrap().parse_unsigned().unwrap()).unwrap()
}

/// Requires unsealing `encoded` to fail with `expected`, writing nothing and leaving the shared
/// secret wiped.
fn expect_unshield_error(
    decapsulation_key: &[u8; kem::DECAPSULATION_KEY_BYTES],
    encoded: &[u8],
    expected: UnshieldError,
) {
    let mut scratch = Scratch::EMPTY;
    let mut output = alloc::vec![UNTOUCHED; MAX_CIPHERTEXT_BYTES];
    assert_eq!(unshield(decapsulation_key, encoded, &mut scratch, &mut output), Err(expected));
    assert!(output.iter().all(|&byte| byte == UNTOUCHED));
    assert_eq!(scratch.shared_secret, [0; kem::SHARED_SECRET_BYTES]);
}

#[test]
fn the_extent_owns_the_source_limit_and_the_xchacha20_bound() {
    assert_eq!(encoded_len(0), Ok(OVERHEAD_BYTES));
    assert_eq!(encoded_len(MAX_CALL_BYTES - OVERHEAD_BYTES), Ok(MAX_CALL_BYTES));
    assert_eq!(encoded_len(MAX_CALL_BYTES + 1 - OVERHEAD_BYTES), Ok(MAX_CALL_BYTES + 1));
    assert_eq!(encoded_len(16_383 - OVERHEAD_BYTES), Ok(16_383));
    assert_eq!(encoded_len(16_384 - OVERHEAD_BYTES), Ok(16_384));
    assert_eq!(encoded_len(MAX_CIPHERTEXT_BYTES - OVERHEAD_BYTES), Ok(MAX_CIPHERTEXT_BYTES));
    assert_eq!(
        encoded_len(MAX_CIPHERTEXT_BYTES + 1 - OVERHEAD_BYTES),
        Err(SizeError::MessageTooLong)
    );
    assert_eq!(encoded_len(64 * 1024), Err(SizeError::MessageTooLong));
    assert_eq!(encoded_len(usize::MAX - OVERHEAD_BYTES), Err(SizeError::MessageTooLong));
    assert_eq!(encoded_len(usize::MAX - OVERHEAD_BYTES + 1), Err(SizeError::LengthOverflow));
    assert_eq!(encoded_len(usize::MAX), Err(SizeError::LengthOverflow));
    let maximum = usize::try_from(aead::MAX_MESSAGE_BYTES).unwrap();
    for len in [maximum - 1, maximum, maximum + 1] {
        assert_eq!(encoded_len(len), Err(SizeError::MessageTooLong));
    }
}

#[test]
fn the_wire_parser_matches_the_pinned_upstream_envelope() {
    let mut encoded = [0xDD_u8; OVERHEAD_BYTES - aead::TAG_BYTES + 64];
    encoded[..KEY_HASH_BYTES].fill(0xCC);
    *encoded[KEM_LENGTH_START..].first_chunk_mut().unwrap() = KEM_LENGTH;
    encoded[KEM_START..NONCE_START].fill(0xAA);
    encoded[NONCE_START..SEALED_START].fill(0xBB);
    let parsed = decode(&encoded).unwrap();
    assert_eq!(parsed.key_hash, &[0xCC; KEY_HASH_BYTES]);
    assert_eq!(parsed.kem_ciphertext, &[0xAA; kem::CIPHERTEXT_BYTES]);
    assert_eq!(parsed.nonce, &[0xBB; aead::NONCE_BYTES]);
    assert_eq!(parsed.sealed, &[0xDD; 64 - aead::TAG_BYTES]);
    assert_eq!(parsed.tag, [0xDD; aead::TAG_BYTES]);
}

#[test]
fn every_vector_seals_and_unseals_byte_for_byte() {
    let mut scratch = Scratch::EMPTY;
    let mut output = alloc::vec![UNTOUCHED; MAX_CIPHERTEXT_BYTES];
    let mut opened = alloc::vec![UNTOUCHED; MAX_CIPHERTEXT_BYTES];
    for vector in foreign::SHIELD_CIPHERTEXTS.rows() {
        let expected = cell(&vector, "ciphertext");
        let len = expected.len();
        let plaintext = if vector.get("plaintext").unwrap().is_null() {
            alloc::vec![0x42_u8; len - OVERHEAD_BYTES]
        } else {
            cell(&vector, "plaintext")
        };
        let plaintext_len = plaintext.len();
        output.fill(UNTOUCHED);
        let sealed = encrypt(
            &encapsulation_key(),
            &plaintext,
            &bytes(&vector, "m"),
            &bytes(&vector, "nonce"),
            &mut scratch,
            &mut output,
        );
        assert_eq!(sealed, Ok(len));
        assert_eq!(&output[..len], expected.as_slice());
        assert_eq!(scratch.shared_secret, [0; kem::SHARED_SECRET_BYTES]);
        opened.fill(UNTOUCHED);
        let unsealed = unshield(&decapsulation_key(), &expected, &mut scratch, &mut opened);
        assert_eq!(unsealed, Ok(plaintext_len));
        assert_eq!(&opened[..plaintext_len], plaintext.as_slice());
        assert_eq!(scratch.shared_secret, [0; kem::SHARED_SECRET_BYTES]);
    }
}

#[test]
fn call_and_carrier_boundaries_round_trip_with_reused_buffers() {
    let ek = encapsulation_key();
    let dk = decapsulation_key();
    let mut scratch = Scratch::EMPTY;
    let mut sealed_buf = alloc::vec![UNTOUCHED; MAX_CIPHERTEXT_BYTES];
    let mut opened_buf = alloc::vec![UNTOUCHED; MAX_CIPHERTEXT_BYTES];

    for (index, target_ciphertext_len) in [
        MAX_CALL_BYTES,
        MAX_CALL_BYTES + 1,
        16_383,
        16_384,
        MAX_CIPHERTEXT_BYTES - 1,
        MAX_CIPHERTEXT_BYTES,
    ]
    .into_iter()
    .enumerate()
    {
        let plaintext_len = target_ciphertext_len - OVERHEAD_BYTES;
        let fill = u8::try_from(index + 1).unwrap();
        let mut plaintext = alloc::vec![fill; plaintext_len];
        plaintext[0] = 0xA1;
        plaintext[plaintext_len - 1] = 0x5E;
        let seed = [fill; kem::SEED_BYTES];
        let nonce = [fill.wrapping_add(0x40); aead::NONCE_BYTES];

        let sealed_len = encrypt(&ek, &plaintext, &seed, &nonce, &mut scratch, &mut sealed_buf);
        assert_eq!(sealed_len, Ok(target_ciphertext_len));
        assert_eq!(scratch.shared_secret, [0; kem::SHARED_SECRET_BYTES]);

        let unsealed_len =
            unshield(&dk, &sealed_buf[..target_ciphertext_len], &mut scratch, &mut opened_buf);
        assert_eq!(unsealed_len, Ok(plaintext_len));
        assert_eq!(&opened_buf[..plaintext_len], plaintext.as_slice());
        assert_eq!(scratch.shared_secret, [0; kem::SHARED_SECRET_BYTES]);
    }

    let oversized_plaintext = alloc::vec![0x42_u8; MAX_CIPHERTEXT_BYTES + 1 - OVERHEAD_BYTES];
    sealed_buf.fill(UNTOUCHED);
    assert_eq!(
        encrypt(
            &ek,
            &oversized_plaintext,
            &[0x11; kem::SEED_BYTES],
            &[0x22; aead::NONCE_BYTES],
            &mut scratch,
            &mut sealed_buf,
        ),
        Err(EncryptError::InvalidSize(SizeError::MessageTooLong))
    );
    assert!(sealed_buf.iter().all(|&byte| byte == UNTOUCHED));

    let max_plaintext = alloc::vec![0x77_u8; MAX_CIPHERTEXT_BYTES - OVERHEAD_BYTES];
    assert_eq!(
        encrypt(
            &ek,
            &max_plaintext,
            &[0x11; kem::SEED_BYTES],
            &[0x22; aead::NONCE_BYTES],
            &mut scratch,
            &mut sealed_buf[..MAX_CIPHERTEXT_BYTES - 1],
        ),
        Err(EncryptError::OutputTooSmall { required: MAX_CIPHERTEXT_BYTES })
    );
    assert!(sealed_buf.iter().all(|&byte| byte == UNTOUCHED));
}

#[test]
fn a_short_output_learns_the_length_and_holds_nothing() {
    let encoded = cell(&row(foreign::SHIELD_CIPHERTEXTS, "small"), "ciphertext");
    let len = encoded.len();
    let required = len - OVERHEAD_BYTES;
    let mut scratch = Scratch::EMPTY;
    let mut output = alloc::vec![UNTOUCHED; MAX_CIPHERTEXT_BYTES];
    let short = &mut output[..required - 1];
    let unsealed = unshield(&decapsulation_key(), &encoded, &mut scratch, short);
    assert_eq!(unsealed, Err(UnshieldError::OutputTooSmall { required }));
    assert!(output.iter().all(|&byte| byte == UNTOUCHED));
    let sealed = encrypt(
        &encapsulation_key(),
        &[0; 1],
        &[0; kem::SEED_BYTES],
        &[0; aead::NONCE_BYTES],
        &mut scratch,
        &mut output[..OVERHEAD_BYTES],
    );
    assert_eq!(sealed, Err(EncryptError::OutputTooSmall { required: OVERHEAD_BYTES + 1 }));
    assert!(output.iter().all(|&byte| byte == UNTOUCHED));
}

#[test]
fn a_noncanonical_key_seals_nothing() {
    let patch = row(foreign::ML_KEM768_MALFORMED, "enc_key_noncanonical");
    let mut key = encapsulation_key();
    let replacement = bytes::<3>(&patch, "replacement");
    let at = unsigned(&patch, "offset");
    *key[at..].first_chunk_mut().unwrap() = replacement;
    let mut scratch = Scratch::EMPTY;
    let mut output = alloc::vec![UNTOUCHED; MAX_CIPHERTEXT_BYTES];
    let sealed = encrypt(
        &key,
        &[1, 2, 3],
        &[0; kem::SEED_BYTES],
        &[0; aead::NONCE_BYTES],
        &mut scratch,
        &mut output,
    );
    assert_eq!(sealed, Err(EncryptError::InvalidKey(EncapsulationKeyError::NonCanonical)));
    assert!(output.iter().all(|&byte| byte == UNTOUCHED));
}

#[test]
fn malformations_and_every_authenticated_mutation_withhold_plaintext() {
    let key = decapsulation_key();
    let base = cell(&row(foreign::SHIELD_CIPHERTEXTS, "small"), "ciphertext");
    let len = base.len();
    for truncated in [15, 17, SEALED_START - 1, OVERHEAD_BYTES - 1] {
        expect_unshield_error(&key, &base[..truncated], UnshieldError::CiphertextTooShort);
    }
    for (id, expected) in [
        ("wrong_key_hash", UnshieldError::KeyHashMismatch),
        ("corrupt_kem_ciphertext", UnshieldError::TagMismatch),
        ("wrong_nonce", UnshieldError::TagMismatch),
        ("wrong_tag", UnshieldError::TagMismatch),
    ] {
        let patch = row(foreign::SHIELD_CIPHERTEXT_MALFORMED, id);
        let mut mutated = base.clone();
        mutated[unsigned(&patch, "offset")] ^= u8::try_from(unsigned(&patch, "xor")).unwrap();
        expect_unshield_error(&key, &mutated, expected);
    }
    for at in SEALED_START..len {
        let mut mutated = base.clone();
        mutated[at] ^= 1;
        expect_unshield_error(&key, &mutated, UnshieldError::TagMismatch);
    }
    for id in ["kem_length_short", "kem_length_long", "kem_length_claim_overflow"] {
        let replacement = bytes::<KEM_LENGTH_BYTES>(
            &row(foreign::SHIELD_CIPHERTEXT_MALFORMED, id),
            "replacement",
        );
        let mut mutated = base.clone();
        *mutated[KEM_LENGTH_START..].first_chunk_mut().unwrap() = replacement;
        expect_unshield_error(&key, &mutated, UnshieldError::InvalidKemLength);
    }
    let mut trailing = base.clone();
    trailing.push(0);
    expect_unshield_error(&key, &trailing, UnshieldError::TagMismatch);
    let mut hash_mismatch = key;
    hash_mismatch
        [unsigned(&row(foreign::ML_KEM768_MALFORMED, "dec_key_hpk_mismatch"), "offset")] ^= 1;
    expect_unshield_error(
        &hash_mismatch,
        &base,
        UnshieldError::InvalidKey(DecapsulationKeyError::HashMismatch),
    );
    let patch = row(foreign::ML_KEM768_MALFORMED, "dec_key_noncanonical_embedded_ek");
    let replacement = bytes::<3>(&patch, "replacement");
    let at = unsigned(&patch, "offset");
    let mut embedded = key;
    *embedded[at..].first_chunk_mut().unwrap() = replacement;
    expect_unshield_error(&embedded, &base, UnshieldError::KeyHashMismatch);
}

#[test]
fn an_authentic_oversized_wire_is_rejected_before_key_use() {
    let key = decapsulation_key();
    let exact_call = cell(&row(foreign::SHIELD_CIPHERTEXTS, "exact_max"), "ciphertext");
    assert_eq!(exact_call.len(), MAX_CALL_BYTES);
    let parsed = decode(&exact_call).unwrap();
    let mut scratch = Scratch::EMPTY;
    let mut shared_secret = [0_u8; kem::SHARED_SECRET_BYTES];
    kem::decapsulate(&key, parsed.kem_ciphertext, &mut scratch.kem, &mut shared_secret).unwrap();
    let nonce = *parsed.nonce;
    let plaintext = alloc::vec![0x42_u8; MAX_CIPHERTEXT_BYTES + 1 - OVERHEAD_BYTES];
    let mut wire = alloc::vec![0_u8; MAX_CIPHERTEXT_BYTES + 1];
    for (slot, &byte) in wire[..SEALED_START].iter_mut().zip(&exact_call[..SEALED_START]) {
        *slot = byte;
    }
    let (body, tag) = wire[SEALED_START..].split_at_mut_checked(plaintext.len()).unwrap();
    let tag = tag.first_chunk_mut::<{ aead::TAG_BYTES }>().unwrap();
    aead::encrypt(&plaintext, &nonce, &shared_secret, body, tag).unwrap();
    expect_unshield_error(&key, &wire, UnshieldError::MessageTooLong);
    wire[KEM_LENGTH_START] ^= 1;
    expect_unshield_error(&key, &wire, UnshieldError::InvalidKemLength);
}
