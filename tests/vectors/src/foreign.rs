//! Vectors of foreign implementations, from `foreign_vectors.json`.
//!
//! The tables cover AES-GCM, BLS12-381, ML-KEM-768, sr25519, timelock
//! encryption, Shield ciphertexts and weight commitments. The source keys
//! every value as `group.row.field`; a table whose rows have no `id` field
//! in the source has an `id` column holding the row key.

use crate::table::Table;

/// AES-256-GCM encryptions.
pub static AES256_GCM: Table = Table::from_text(include_str!("../foreign_vectors.aes_256_gcm.tsv"));

/// BLS12-381 base field sums, differences and products.
pub static BLS12_381_FP_BINARY: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fp_binary.tsv"));

/// BLS12-381 base field encodings and whether each is canonical.
pub static BLS12_381_FP_CANONICAL: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fp_canonical.tsv"));

/// BLS12-381 base field encodings of a wrong length.
pub static BLS12_381_FP_INVALID_LENGTH: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fp_invalid_length.tsv"));

/// BLS12-381 base field elements and their `sgn0`.
pub static BLS12_381_FP_SGN0: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fp_sgn0.tsv"));

/// BLS12-381 base field square roots.
pub static BLS12_381_FP_SQRT: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fp_sqrt.tsv"));

/// BLS12-381 base field negations, inversions and powers.
pub static BLS12_381_FP_UNARY: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fp_unary.tsv"));

/// BLS12-381 base field reductions of wide big-endian integers.
pub static BLS12_381_FP_WIDE_BE: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fp_wide_be.tsv"));

/// BLS12-381 scalar encodings of arkworks and whether each is canonical.
pub static BLS12_381_FR_ARK_CANONICAL: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fr_ark_canonical.tsv"));

/// BLS12-381 scalar sums, differences and products.
pub static BLS12_381_FR_BINARY: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fr_binary.tsv"));

/// BLS12-381 scalar encodings of a wrong length.
pub static BLS12_381_FR_INVALID_LENGTH: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fr_invalid_length.tsv"));

/// BLS12-381 scalar reductions of big-endian integers.
pub static BLS12_381_FR_REDUCE_BE: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fr_reduce_be.tsv"));

/// BLS12-381 scalar negations and inversions.
pub static BLS12_381_FR_UNARY: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_fr_unary.tsv"));

/// BLS12-381 G1 encodings and whether each decodes.
pub static BLS12_381_G1_DECODE: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_g1_decode.tsv"));

/// BLS12-381 G1 points with their encodings and properties.
pub static BLS12_381_G1_POINTS: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_g1_points.tsv"));

/// BLS12-381 G2 encodings and whether each decodes.
pub static BLS12_381_G2_DECODE: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_g2_decode.tsv"));

/// BLS12-381 G2 points with their encodings and properties.
pub static BLS12_381_G2_POINTS: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_g2_points.tsv"));

/// Parameters of the BLS12-381 G1 hash-to-curve suite of RFC 9380.
pub static BLS12_381_HASH_TO_CURVE_PARAMETERS: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_hash_to_curve_parameters.tsv"));

/// Messages hashed to BLS12-381 G1.
pub static BLS12_381_HASH_TO_G1: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_hash_to_g1.tsv"));

/// Messages hashed to BLS12-381 G1, with every intermediate value.
pub static BLS12_381_HASH_TO_G1_INTERMEDIATE: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_hash_to_g1_intermediate.tsv"));

/// BLS12-381 pairings of the generators.
pub static BLS12_381_PAIRING: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_pairing.tsv"));

/// Line coefficients of the prepared BLS12-381 G2 generator.
pub static BLS12_381_PAIRING_PREPARED: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_pairing_prepared.tsv"));

/// `expand_message_xmd` outputs of RFC 9380.
pub static BLS12_381_XMD: Table =
    Table::from_text(include_str!("../foreign_vectors.bls12_381_xmd.tsv"));

/// Ed25519 public keys of secret URIs.
pub static ED25519_SURI: Table =
    Table::from_text(include_str!("../foreign_vectors.ed25519_suri.tsv"));

/// The format version of the foreign vectors.
pub static FORMAT: Table = Table::from_text(include_str!("../foreign_vectors.tsv"));

/// Intermediate values of a timelock `FullIdent` encryption.
pub static FULLIDENT_COMPONENTS: Table =
    Table::from_text(include_str!("../foreign_vectors.fullident_components.tsv"));

/// Timelock `FullIdent` scalars and keys derived from entropy.
pub static FULLIDENT_ENTROPY: Table =
    Table::from_text(include_str!("../foreign_vectors.fullident_entropy.tsv"));

/// Outputs of the timelock `FullIdent` hash `H2`.
pub static FULLIDENT_H2: Table =
    Table::from_text(include_str!("../foreign_vectors.fullident_h2.tsv"));

/// Outputs of the timelock `FullIdent` hash `H3`.
pub static FULLIDENT_H3: Table =
    Table::from_text(include_str!("../foreign_vectors.fullident_h3.tsv"));

/// Outputs of the timelock `FullIdent` hash `H4`.
pub static FULLIDENT_H4: Table =
    Table::from_text(include_str!("../foreign_vectors.fullident_h4.tsv"));

/// A timelock `FullIdent` encryption with a nonzero scalar.
pub static FULLIDENT_NONZERO_SCALAR: Table =
    Table::from_text(include_str!("../foreign_vectors.fullident_nonzero_scalar.tsv"));

/// ML-KEM-768 key pairs, encapsulations and implicit rejections.
pub static ML_KEM768: Table = Table::from_text(include_str!("../foreign_vectors.ml_kem_768.tsv"));

/// Patches that make ML-KEM-768 keys malformed.
pub static ML_KEM768_MALFORMED: Table =
    Table::from_text(include_str!("../foreign_vectors.ml_kem_768_malformed.tsv"));

/// Versions and revisions of the producers of the foreign vectors.
pub static PRODUCERS: Table = Table::from_text(include_str!("../foreign_vectors.producers.tsv"));

/// Messages that drand quicknet signs for a round.
pub static QUICKNET_ROUND_MESSAGE: Table =
    Table::from_text(include_str!("../foreign_vectors.quicknet_round_message.tsv"));

/// drand quicknet beacons and whether each verifies.
pub static QUICKNET_VERIFY: Table =
    Table::from_text(include_str!("../foreign_vectors.quicknet_verify.tsv"));

/// Shield ciphertexts of the small and the largest plaintext.
pub static SHIELD_CIPHERTEXTS: Table =
    Table::from_text(include_str!("../foreign_vectors.shield_ciphertexts.tsv"));

/// Changes that make a Shield ciphertext malformed.
pub static SHIELD_CIPHERTEXT_MALFORMED: Table =
    Table::from_text(include_str!("../foreign_vectors.shield_ciphertext_malformed.tsv"));

/// Sr25519 signatures with caller entropy.
pub static SR25519_SIGN: Table =
    Table::from_text(include_str!("../foreign_vectors.sr25519_sign.tsv"));

/// Sr25519 soft derivations with a raw chain code.
pub static SR25519_SOFT_DERIVE: Table =
    Table::from_text(include_str!("../foreign_vectors.sr25519_soft_derive.tsv"));

/// Timelock ciphertexts with their parts.
pub static TLE_CIPHERTEXT: Table =
    Table::from_text(include_str!("../foreign_vectors.tle_ciphertext.tsv"));

/// Weight commit hashes of `Pallet::get_commit_hash`.
pub static WEIGHTS_COMMIT_HASH: Table =
    Table::from_text(include_str!("../foreign_vectors.weights_commit_hash.tsv"));

/// Timelocked weight payloads that decoding rejects.
pub static WEIGHTS_TLOCK_DECODE: Table =
    Table::from_text(include_str!("../foreign_vectors.weights_tlock_decode.tsv"));

/// Timelocked weight payloads with their ciphertext.
pub static WEIGHTS_TLOCK_PAYLOAD: Table =
    Table::from_text(include_str!("../foreign_vectors.weights_tlock_payload.tsv"));
