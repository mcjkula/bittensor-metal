//! Every row of the hash tables of `vectors::crypto` and `vectors::regression` hashes to its
//! digest.

use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::hash::blake3::Blake3;
use bittensor_crypto::hash::hmac::HmacSha256;
use bittensor_crypto::hash::xxhash::{self, XxHash64};
use bittensor_crypto::hash::{self, keccak, sha2};
use vectors::regression;
use vectors::table::{Cell, Row, Table};

/// The modulus of the BLAKE3 test input: byte `i` is `i % 251`.
const BLAKE3_INPUT_MODULUS: usize = 251;

/// The first state of the xxHash sanity input generator.
const XXHASH_INPUT_SEED: u64 = 2_654_435_761;

/// The multiplier of the xxHash sanity input generator.
const XXHASH_INPUT_MULTIPLIER: u64 = 11_400_714_785_074_694_797;

/// The cell of `field` in `row`.
fn field(row: &Row, name: &str) -> Cell {
    row.get(name).expect("the table has the field")
}

/// The bytes of a hex cell.
fn bytes(cell: Cell) -> Vec<u8> {
    let mut output = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the table holds hex bytes");
    output
}

/// The fixed-length bytes of a hex cell.
fn digest<const N: usize>(cell: Cell) -> [u8; N] {
    cell.parse_bytes().expect("the table holds a digest of the length")
}

/// The input length of a row of a table indexed by length.
fn length(row: &Row) -> usize {
    let value = field(row, "length").parse_unsigned().expect("the length is unsigned");
    usize::try_from(value).expect("the length fits memory")
}

/// Asserts that every row of `table` with hex `input` maps to `digest` under `hash`.
fn assert_rows<const N: usize>(table: Table, hash: fn(&[u8], &mut [u8; N])) {
    assert!(table.rows().next().is_some(), "the table has rows");
    for row in table.rows() {
        let input = bytes(field(&row, "input"));
        let mut output = [0; N];
        hash(&input, &mut output);
        assert_eq!(output, digest::<N>(field(&row, "digest")), "{}", field(&row, "id").as_str());
    }
}

/// Asserts that every row of a regression `table`, whose input is text, maps to `expected`.
fn assert_text_rows<const N: usize>(table: Table, hash: fn(&[u8], &mut [u8; N])) {
    assert!(table.rows().next().is_some(), "the table has rows");
    for row in table.rows() {
        let mut output = [0; N];
        hash(field(&row, "input").as_str().as_bytes(), &mut output);
        assert_eq!(output, digest::<N>(field(&row, "expected")), "{}", field(&row, "id").as_str());
    }
}

#[test]
fn blake2b_rows_hash_to_every_digest_length() {
    for row in vectors::crypto::BLAKE2B.rows() {
        let input = bytes(field(&row, "input"));
        let mut digest_64 = [0; 8];
        let mut state = Blake2b::<8>::EMPTY;
        state.update(&input);
        state.finalize(&mut digest_64);
        assert_eq!(digest_64, digest::<8>(field(&row, "digest_64")));
        let mut digest_128 = [0; hash::BLAKE2_128_BYTES];
        hash::blake2_128(&input, &mut digest_128);
        assert_eq!(digest_128, digest::<16>(field(&row, "digest_128")));
        let mut digest_256 = [0; hash::BLAKE2_256_BYTES];
        hash::blake2_256(&input, &mut digest_256);
        assert_eq!(digest_256, digest::<32>(field(&row, "digest_256")));
    }
}

#[test]
fn blake3_rows_hash_their_generated_input() {
    for row in vectors::crypto::BLAKE3.rows() {
        let input: Vec<u8> = (0..length(&row))
            .map(|index| u8::try_from(index % BLAKE3_INPUT_MODULUS).expect("below 251"))
            .collect();
        let expected = digest::<32>(field(&row, "digest"));
        let mut output = [0; 32];
        hash::blake3(&input, &mut output);
        assert_eq!(output, expected);
        let mut state = Blake3::EMPTY;
        let (pieces, rest) = input.as_chunks::<97>();
        for piece in pieces {
            state.update(piece);
        }
        state.update(rest);
        state.finalize(&mut output);
        assert_eq!(output, expected);
    }
}

#[test]
fn hmac_sha256_rows_tag_their_input() {
    for row in vectors::crypto::HMAC_SHA256.rows() {
        let key = bytes(field(&row, "key"));
        let input = bytes(field(&row, "input"));
        let mut tag = [0; 32];
        HmacSha256::mac(&input, &key, &mut tag);
        assert_eq!(tag, digest::<32>(field(&row, "digest")), "{}", field(&row, "id").as_str());
    }
}

#[test]
fn keccak_256_rows_hash_to_their_digest() {
    assert_rows(vectors::crypto::KECCAK256, hash::keccak_256);
    assert_text_rows(regression::KECCAK256, hash::keccak_256);
}

#[test]
fn sha256_rows_hash_to_their_digest() {
    assert_rows(vectors::crypto::SHA256, hash::sha2_256);
    assert_text_rows(regression::SHA256, hash::sha2_256);
}

#[test]
fn sha3_256_rows_hash_to_their_digest() {
    assert_rows(vectors::crypto::SHA3_256, hash::sha3_256);
    assert_text_rows(regression::SHA3_256, hash::sha3_256);
}

#[test]
fn twox_128_rows_hash_to_their_digest() {
    assert_text_rows(regression::TWOX128, hash::twox_128);
}

#[test]
fn twox_256_rows_hash_to_their_digest() {
    assert_rows(vectors::crypto::TWOX256, hash::twox_256);
}

#[test]
fn xxhash64_rows_hash_the_sanity_input() {
    let mut generator = XXHASH_INPUT_SEED;
    let mut sanity = [0_u8; 2367];
    for byte in &mut sanity {
        *byte = generator.to_be_bytes()[0];
        generator = generator.wrapping_mul(XXHASH_INPUT_MULTIPLIER);
    }
    for row in vectors::crypto::XXHASH64.rows() {
        let input = sanity.get(..length(&row)).expect("the sanity input covers the row");
        let expected =
            u64::try_from(field(&row, "digest").parse_unsigned().expect("the digest is unsigned"))
                .expect("the digest fits 64 bits");
        assert_eq!(xxhash::digest(0, input), expected);
        let mut state = XxHash64::with_seed(0);
        let (pieces, rest) = input.as_chunks::<13>();
        for piece in pieces {
            state.update(piece);
        }
        state.update(rest);
        assert_eq!(state.finish(), expected);
    }
}

#[test]
fn the_keccak_digest_types_match_their_one_shot_forms() {
    let mut expected = [0; keccak::DIGEST_256_BYTES];
    hash::sha3_256(b"abc", &mut expected);
    let mut state = keccak::Sha3_256::EMPTY;
    state.update(b"ab");
    state.update(b"c");
    let mut output = [0; keccak::DIGEST_256_BYTES];
    state.finalize(&mut output);
    assert_eq!(output, expected);
    let mut sha256 = sha2::Sha256::EMPTY;
    sha256.update(b"abc");
    let mut digest_256 = [0; sha2::SHA256_DIGEST_BYTES];
    sha256.finalize(&mut digest_256);
    let mut one_shot = [0; sha2::SHA256_DIGEST_BYTES];
    hash::sha2_256(b"abc", &mut one_shot);
    assert_eq!(digest_256, one_shot);
}
