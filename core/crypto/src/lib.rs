//! Hashes, curves, signatures, mnemonics and account identifiers.

#![no_std]
#![forbid(unsafe_code)]

pub mod account_ids;
pub mod bip39;
mod cast;
pub mod curve25519;
pub mod ed25519;
pub mod falcon;
pub mod hash;
pub mod merlin;
pub mod mldsa;
pub mod p384;
mod prefixed;
mod safegcd;
pub mod secp256k1;
pub mod slhdsa;
pub mod sr25519;
pub mod ss58;
mod strobe;
pub mod suri;
pub mod wipe;
