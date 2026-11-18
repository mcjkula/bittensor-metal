//! Hash, address, SCALE, key, signing and runtime response vectors of
//! `vectors.zon`.

use crate::table::Table;

/// SCALE compact encodings at the boundaries of the single-byte mode.
pub static COMPACT: Table = Table::from_text(include_str!("../vectors.compact.tsv"));

/// Public keys of derivation paths applied to a key pair.
pub static DERIVE: Table = Table::from_text(include_str!("../vectors.derive.tsv"));

/// Derivation paths that a key pair rejects, with the status.
pub static DERIVE_REJECT: Table = Table::from_text(include_str!("../vectors.derive_reject.tsv"));

/// An Ed25519 signature.
pub static ED25519_SIGNATURE: Table = Table::from_text(include_str!("../vectors.ed25519_sig.tsv"));

/// Event records of `System.Events` storage.
pub static EVENT_RECORD: Table = Table::from_text(include_str!("../vectors.event_record.tsv"));

/// The EVM address of the secp256k1 generator.
pub static EVM_ADDRESS: Table = Table::from_text(include_str!("../vectors.evm_address.tsv"));

/// Keccak-256 digests of text.
pub static KECCAK256: Table = Table::from_text(include_str!("../vectors.keccak_256.tsv"));

/// Mini-secrets of a mnemonic with and without a password.
pub static MNEMONIC: Table = Table::from_text(include_str!("../vectors.mnemonic.tsv"));

/// Storage values and runtime API results of the pinned metadata.
pub static RUNTIME_DECODE: Table = Table::from_text(include_str!("../vectors.runtime_decode.tsv"));

/// SHA-256 digests of text.
pub static SHA256: Table = Table::from_text(include_str!("../vectors.sha256.tsv"));

/// SHA3-256 digests of text.
pub static SHA3_256: Table = Table::from_text(include_str!("../vectors.sha3_256.tsv"));

/// A signing payload and its signed extrinsic, captured from test.finney.
pub static SIGNING_PAYLOAD: Table =
    Table::from_text(include_str!("../vectors.signing_payload.tsv"));

/// Storage keys of `System.Account`.
pub static STORAGE_KEY: Table = Table::from_text(include_str!("../vectors.storage_key.tsv"));

/// Secret URIs of development accounts with their seeds and public keys.
pub static SURI: Table = Table::from_text(include_str!("../vectors.suri.tsv"));

/// Twox-128 storage prefixes of pallet and item names.
pub static TWOX128: Table = Table::from_text(include_str!("../vectors.twox_128.tsv"));
