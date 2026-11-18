//! secp256k1, ECDSA, RLP, Ethereum transaction and EVM key association
//! vectors of `evm_vectors.zon`.

use crate::table::Table;

/// EVM key association messages and their signatures.
pub static ASSOCIATION: Table =
    Table::from_text(include_str!("../evm_vectors.association_kat.tsv"));

/// secp256k1 ECDSA signatures with their nonces, keys and addresses.
pub static ECDSA: Table = Table::from_text(include_str!("../evm_vectors.ecdsa_kat.tsv"));

/// secp256k1 field arithmetic results.
pub static FIELD: Table = Table::from_text(include_str!("../evm_vectors.field_kat.tsv"));

/// secp256k1 multiples of the generator.
pub static GROUP: Table = Table::from_text(include_str!("../evm_vectors.group_kat.tsv"));

/// Ethereum addresses of secp256k1 public keys, with their account ids.
pub static H160: Table = Table::from_text(include_str!("../evm_vectors.h160_kat.tsv"));

/// Tools that produced each table of the EVM vectors.
pub static PRODUCER: Table = Table::from_text(include_str!("../evm_vectors.producer.tsv"));

/// RFC 6979 nonces of secp256k1 signatures.
pub static RFC6979: Table = Table::from_text(include_str!("../evm_vectors.rfc6979_kat.tsv"));

/// RLP encodings of byte strings and lists.
pub static RLP: Table = Table::from_text(include_str!("../evm_vectors.rlp_kat.tsv"));

/// secp256k1 scalar arithmetic results.
pub static SCALAR: Table = Table::from_text(include_str!("../evm_vectors.scalar_kat.tsv"));

/// Signed Ethereum transactions of each type.
pub static TRANSACTION: Table = Table::from_text(include_str!("../evm_vectors.tx_kat.tsv"));
