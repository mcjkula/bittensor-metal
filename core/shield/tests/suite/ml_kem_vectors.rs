//! Every row of the ML-KEM-768 tables of `vectors::foreign` and malformed key rejections:
//! each class is named by its error, and no output is written on failure.

use shield::kem::{self, DecapsulationKey, DecapsulationKeyError, EncapsulationKeyError, Scratch};
use vectors::foreign;
use vectors::table::{Row, Table};

/// Bytes of the encoded vector at the start of an encapsulation key.
const VECTOR_BYTES: usize = kem::ENCAPSULATION_KEY_BYTES - kem::SEED_BYTES;

/// Offset of the embedded hash in a decapsulation key.
const HASH_OFFSET: usize = kem::EMBEDDED_ENCAPSULATION_KEY_OFFSET + kem::ENCAPSULATION_KEY_BYTES;

/// The fixed-length bytes of the hex cell `field` of `row`.
fn bytes<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field)
        .expect("the table has the field")
        .parse_bytes()
        .expect("the cell holds the length in hex")
}

/// The row of `table` whose id is `id`.
fn row(table: Table, id: &str) -> Row {
    table
        .rows()
        .find(|row| row.get("id").expect("the table has ids").as_str() == id)
        .expect("the row exists")
}

/// `key` with the change of the malformed row `id` applied.
fn malformed<const N: usize>(mut key: [u8; N], id: &str) -> [u8; N] {
    let row = row(foreign::ML_KEM768_MALFORMED, id);
    let offset = usize::try_from(row.get("offset").unwrap().parse_unsigned().unwrap()).unwrap();
    let replacement = row.get("replacement").unwrap();
    let end = offset.checked_add(replacement.byte_len()).unwrap();
    replacement.parse_bytes_into(&mut key[offset..end]).unwrap();
    key
}

/// `key` with the three bytes at `offset` set to 0xFF: two 12-bit fields of 4095.
fn saturated<const N: usize>(mut key: [u8; N], offset: usize) -> [u8; N] {
    key[offset..offset.checked_add(3).unwrap()].fill(0xFF);
    key
}

#[test]
fn keygen_encapsulate_and_decapsulate_match_every_vector() {
    for row in foreign::ML_KEM768.rows() {
        let mut scratch = Scratch::EMPTY;
        let mut encapsulation_key = [0; kem::ENCAPSULATION_KEY_BYTES];
        let mut decapsulation_key = [0; kem::DECAPSULATION_KEY_BYTES];
        kem::keygen(
            &bytes(&row, "d"),
            &bytes(&row, "z"),
            &mut scratch,
            &mut encapsulation_key,
            &mut decapsulation_key,
        );
        assert_eq!(encapsulation_key, bytes(&row, "ek"));
        assert_eq!(decapsulation_key, bytes(&row, "dk"));
        let mut ciphertext = [0; kem::CIPHERTEXT_BYTES];
        let mut shared_secret = [0; kem::SHARED_SECRET_BYTES];
        kem::encapsulate(
            &encapsulation_key,
            &bytes(&row, "m"),
            &mut scratch,
            &mut ciphertext,
            &mut shared_secret,
        )
        .unwrap();
        assert_eq!(ciphertext, bytes(&row, "ciphertext"));
        assert_eq!(shared_secret, bytes(&row, "shared_secret"));
        let mut decapsulated = [0; kem::SHARED_SECRET_BYTES];
        kem::decapsulate(&decapsulation_key, &ciphertext, &mut scratch, &mut decapsulated).unwrap();
        assert_eq!(decapsulated, bytes(&row, "shared_secret"));
    }
}

#[test]
fn decapsulation_of_a_wrong_ciphertext_returns_the_implicit_rejection_of_every_vector() {
    for row in foreign::ML_KEM768.rows() {
        let mut scratch = Scratch::EMPTY;
        let mut shared_secret = [0; kem::SHARED_SECRET_BYTES];
        let ciphertext = bytes(&row, "implicit_rejection.ciphertext");
        kem::decapsulate(&bytes(&row, "dk"), &ciphertext, &mut scratch, &mut shared_secret)
            .unwrap();
        assert_eq!(shared_secret, bytes(&row, "implicit_rejection.shared_secret"));
    }
}

#[test]
fn a_decoded_key_generates_and_decapsulates_as_the_byte_operations() {
    for row in foreign::ML_KEM768.rows() {
        let mut key = DecapsulationKey::EMPTY;
        let mut encapsulation_key = [0; kem::ENCAPSULATION_KEY_BYTES];
        key.generate(&bytes(&row, "d"), &bytes(&row, "z"), &mut encapsulation_key);
        assert_eq!(encapsulation_key, bytes(&row, "ek"));
        let mut shared_secret = [0; kem::SHARED_SECRET_BYTES];
        key.decapsulate(&bytes(&row, "ciphertext"), &mut shared_secret);
        assert_eq!(shared_secret, bytes(&row, "shared_secret"));
        key.decapsulate(&bytes(&row, "implicit_rejection.ciphertext"), &mut shared_secret);
        assert_eq!(shared_secret, bytes(&row, "implicit_rejection.shared_secret"));
    }
}

#[test]
fn validation_accepts_every_vector_key() {
    for row in foreign::ML_KEM768.rows() {
        let mut scratch = Scratch::EMPTY;
        assert_eq!(kem::validate_encapsulation_key(&bytes(&row, "ek"), &mut scratch), Ok(()));
        assert_eq!(kem::validate_decapsulation_key(&bytes(&row, "dk"), &mut scratch), Ok(()));
    }
}

#[test]
fn a_noncanonical_encapsulation_key_is_rejected_and_nothing_is_written() {
    let sequential = row(foreign::ML_KEM768, "sequential");
    let key = malformed(
        bytes::<{ kem::ENCAPSULATION_KEY_BYTES }>(&sequential, "ek"),
        "enc_key_noncanonical",
    );
    let mut scratch = Scratch::EMPTY;
    assert_eq!(
        kem::validate_encapsulation_key(&key, &mut scratch),
        Err(EncapsulationKeyError::NonCanonical)
    );
    let mut ciphertext = [0xCC; kem::CIPHERTEXT_BYTES];
    let mut shared_secret = [0xCC; kem::SHARED_SECRET_BYTES];
    assert_eq!(
        kem::encapsulate(
            &key,
            &[0; kem::SEED_BYTES],
            &mut scratch,
            &mut ciphertext,
            &mut shared_secret
        ),
        Err(EncapsulationKeyError::NonCanonical)
    );
    assert_eq!(
        (ciphertext, shared_secret),
        ([0xCC; kem::CIPHERTEXT_BYTES], [0xCC; kem::SHARED_SECRET_BYTES])
    );
}

#[test]
fn every_malformed_decapsulation_key_class_is_named_and_nothing_is_written() {
    let sequential = row(foreign::ML_KEM768, "sequential");
    let valid = bytes::<{ kem::DECAPSULATION_KEY_BYTES }>(&sequential, "dk");
    let ciphertext = [0; kem::CIPHERTEXT_BYTES];
    for (id, expected) in [
        ("dec_key_noncanonical_pke", DecapsulationKeyError::NonCanonical),
        ("dec_key_noncanonical_embedded_ek", DecapsulationKeyError::NonCanonicalEncapsulationKey),
        ("dec_key_hpk_mismatch", DecapsulationKeyError::HashMismatch),
    ] {
        let key = malformed(valid, id);
        let mut scratch = Scratch::EMPTY;
        assert_eq!(kem::validate_decapsulation_key(&key, &mut scratch), Err(expected), "{id}");
        let mut shared_secret = [0xCC; kem::SHARED_SECRET_BYTES];
        assert_eq!(
            kem::decapsulate(&key, &ciphertext, &mut scratch, &mut shared_secret),
            Err(expected),
            "{id}"
        );
        assert_eq!(shared_secret, [0xCC; kem::SHARED_SECRET_BYTES], "{id}");
    }
}

#[test]
fn every_flipped_hash_bit_is_a_hash_mismatch() {
    let valid =
        bytes::<{ kem::DECAPSULATION_KEY_BYTES }>(&row(foreign::ML_KEM768, "sequential"), "dk");
    for index in HASH_OFFSET..HASH_OFFSET + 32 {
        let mut key = valid;
        key[index] ^= 1;
        let mut scratch = Scratch::EMPTY;
        assert_eq!(
            kem::validate_decapsulation_key(&key, &mut scratch),
            Err(DecapsulationKeyError::HashMismatch),
            "{index}"
        );
        let mut shared_secret = [0xCC; kem::SHARED_SECRET_BYTES];
        assert_eq!(
            kem::decapsulate(&key, &[0; kem::CIPHERTEXT_BYTES], &mut scratch, &mut shared_secret),
            Err(DecapsulationKeyError::HashMismatch)
        );
        assert_eq!(shared_secret, [0xCC; kem::SHARED_SECRET_BYTES]);
    }
}

#[test]
fn a_noncanonical_coefficient_is_named_before_a_hash_mismatch() {
    let valid =
        bytes::<{ kem::DECAPSULATION_KEY_BYTES }>(&row(foreign::ML_KEM768, "sequential"), "dk");
    for (offset, expected) in [
        (0, DecapsulationKeyError::NonCanonical),
        (
            kem::EMBEDDED_ENCAPSULATION_KEY_OFFSET,
            DecapsulationKeyError::NonCanonicalEncapsulationKey,
        ),
    ] {
        let mut key = saturated(valid, offset);
        key[HASH_OFFSET] ^= 1;
        let mut scratch = Scratch::EMPTY;
        assert_eq!(kem::validate_decapsulation_key(&key, &mut scratch), Err(expected));
        let mut shared_secret = [0xCC; kem::SHARED_SECRET_BYTES];
        assert_eq!(
            kem::decapsulate(&key, &[0; kem::CIPHERTEXT_BYTES], &mut scratch, &mut shared_secret),
            Err(expected)
        );
        assert_eq!(shared_secret, [0xCC; kem::SHARED_SECRET_BYTES]);
    }
}

/// The key pair generated from seeds 0x17 and 0x31 for failure-atomicity tests.
fn generated_keys() -> ([u8; kem::ENCAPSULATION_KEY_BYTES], [u8; kem::DECAPSULATION_KEY_BYTES]) {
    let mut scratch = Scratch::EMPTY;
    let mut encapsulation_key = [0; kem::ENCAPSULATION_KEY_BYTES];
    let mut decapsulation_key = [0; kem::DECAPSULATION_KEY_BYTES];
    kem::keygen(
        &[0x17; kem::SEED_BYTES],
        &[0x31; kem::SEED_BYTES],
        &mut scratch,
        &mut encapsulation_key,
        &mut decapsulation_key,
    );
    (encapsulation_key, decapsulation_key)
}

#[test]
fn a_noncanonical_decapsulation_key_at_either_end_of_either_vector_writes_nothing() {
    let (_, decapsulation_key) = generated_keys();
    let mut scratch = Scratch::EMPTY;
    let decryption_key_bytes = kem::EMBEDDED_ENCAPSULATION_KEY_OFFSET;
    for (offset, expected) in [
        (0, DecapsulationKeyError::NonCanonical),
        (decryption_key_bytes - 3, DecapsulationKeyError::NonCanonical),
        (decryption_key_bytes, DecapsulationKeyError::NonCanonicalEncapsulationKey),
        (
            decryption_key_bytes + VECTOR_BYTES - 3,
            DecapsulationKeyError::NonCanonicalEncapsulationKey,
        ),
    ] {
        let key = saturated(decapsulation_key, offset);
        let mut shared_secret = [0xCC; kem::SHARED_SECRET_BYTES];
        assert_eq!(
            kem::decapsulate(&key, &[0; kem::CIPHERTEXT_BYTES], &mut scratch, &mut shared_secret),
            Err(expected),
            "{offset}"
        );
        assert_eq!(shared_secret, [0xCC; kem::SHARED_SECRET_BYTES]);
    }
    let both = saturated(saturated(decapsulation_key, 0), decryption_key_bytes);
    assert_eq!(
        kem::validate_decapsulation_key(&both, &mut scratch),
        Err(DecapsulationKeyError::NonCanonical)
    );
}

#[test]
fn a_noncanonical_encapsulation_key_at_either_end_writes_nothing() {
    let (encapsulation_key, _) = generated_keys();
    let mut scratch = Scratch::EMPTY;
    for offset in [0, VECTOR_BYTES - 3] {
        let key = saturated(encapsulation_key, offset);
        let mut ciphertext = [0xCC; kem::CIPHERTEXT_BYTES];
        let mut shared_secret = [0xCC; kem::SHARED_SECRET_BYTES];
        assert_eq!(
            kem::encapsulate(
                &key,
                &[0x5A; kem::SEED_BYTES],
                &mut scratch,
                &mut ciphertext,
                &mut shared_secret
            ),
            Err(EncapsulationKeyError::NonCanonical),
            "{offset}"
        );
        assert_eq!(
            (ciphertext, shared_secret),
            ([0xCC; kem::CIPHERTEXT_BYTES], [0xCC; kem::SHARED_SECRET_BYTES])
        );
    }
}

#[test]
fn the_secret_types_print_no_part_of_themselves() {
    assert_eq!(format!("{:?}", DecapsulationKey::EMPTY), "DecapsulationKey(<redacted>)");
    assert_eq!(format!("{:?}", Scratch::EMPTY), "Scratch(<redacted>)");
}

#[test]
fn every_key_error_names_its_condition() {
    assert_eq!(
        format!("{}", EncapsulationKeyError::NonCanonical),
        "an encapsulation key coefficient is not below q"
    );
    assert_eq!(
        format!("{}", DecapsulationKeyError::HashMismatch),
        "the embedded encapsulation key hash does not match the key"
    );
    assert_eq!(
        format!("{}", DecapsulationKeyError::NonCanonical),
        "a decapsulation key coefficient is not below q"
    );
    assert_eq!(
        format!("{}", DecapsulationKeyError::NonCanonicalEncapsulationKey),
        "an embedded encapsulation key coefficient is not below q"
    );
}
