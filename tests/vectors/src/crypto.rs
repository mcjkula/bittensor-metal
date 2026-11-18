//! Hash, MAC, signature, key derivation, curve and BIP-39 vectors, including the supplemental
//! Ristretto255 rejection and TwoX-256 tables.

use crate::table::Table;

/// `BLAKE2b` digests of 8, 16 and 32 bytes.
pub static BLAKE2B: Table = Table::from_text(include_str!("../crypto_vectors.blake2b.tsv"));

/// BLAKE3 digests of the official test inputs, by input length.
pub static BLAKE3: Table = Table::from_text(include_str!("../crypto_vectors.blake3.tsv"));

/// Curve25519 field elements at the boundaries of the prime, with their reductions.
pub static CURVE25519_FIELD: Table =
    Table::from_text(include_str!("../crypto_vectors.curve25519_field.tsv"));

/// Curve25519 scalars at the boundaries of the group order, with their reductions.
pub static CURVE25519_SCALAR: Table =
    Table::from_text(include_str!("../crypto_vectors.curve25519_scalar.tsv"));

/// Ed25519 keys and signatures of RFC 8032.
pub static ED25519: Table = Table::from_text(include_str!("../crypto_vectors.ed25519.tsv"));

/// Ed25519 public keys of hard-derived development accounts.
pub static ED25519_DERIVE: Table =
    Table::from_text(include_str!("../crypto_vectors.ed25519_derive.tsv"));

/// BIP-39 mnemonics of entropy, with the mini-secret of each.
pub static ENTROPY_TO_MNEMONIC: Table =
    Table::from_text(include_str!("../crypto_vectors.entropy_to_mnemonic.tsv"));

/// HMAC-SHA-256 tags of RFC 4231.
pub static HMAC_SHA256: Table = Table::from_text(include_str!("../crypto_vectors.hmac_sha256.tsv"));

/// Keccak-256 digests pinned by go-ethereum.
pub static KECCAK256: Table = Table::from_text(include_str!("../crypto_vectors.keccak_256.tsv"));

/// BIP-39 mnemonics read back to entropy, with the invalid ones.
pub static MNEMONIC_TO_ENTROPY: Table =
    Table::from_text(include_str!("../crypto_vectors.mnemonic_to_entropy.tsv"));

/// Encodings of small multiples of the Ristretto255 base point.
pub static RISTRETTO255: Table =
    Table::from_text(include_str!("../crypto_vectors.ristretto255.tsv"));

/// Ristretto255 encodings that decoding rejects, with the rejection.
pub static RISTRETTO255_INVALID: Table =
    Table::from_text(include_str!("../crypto_vectors.ristretto255_invalid.tsv"));

/// Ristretto255 encodings of RFC 9496 that decoding rejects, with the rejection.
pub static RISTRETTO255_INVALID_ADDITIONAL: Table =
    Table::from_text(include_str!("../crypto_vectors.ristretto255_invalid_additional.tsv"));

/// SHA-256 digests of FIPS 180-4.
pub static SHA256: Table = Table::from_text(include_str!("../crypto_vectors.sha256.tsv"));

/// SHA3-256 digests of the Keccak team's short-message KAT.
pub static SHA3_256: Table = Table::from_text(include_str!("../crypto_vectors.sha3_256.tsv"));

/// Sr25519 child public keys of hard and soft derivation.
pub static SR25519_DERIVE: Table =
    Table::from_text(include_str!("../crypto_vectors.sr25519_derive.tsv"));

/// Sr25519 public keys of mini-secrets.
pub static SR25519_PUBLIC: Table =
    Table::from_text(include_str!("../crypto_vectors.sr25519_public.tsv"));

/// Twox-256 digests of sp-crypto-hashing.
pub static TWOX256: Table = Table::from_text(include_str!("../crypto_vectors.twox_256.tsv"));

/// XXH64 digests with seed zero of the xxHash sanity inputs, by input length.
pub static XXHASH64: Table = Table::from_text(include_str!("../crypto_vectors.xxhash64.tsv"));
