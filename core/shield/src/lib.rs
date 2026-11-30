//! MEV Shield encryption: ML-KEM-768 and `XChaCha20-Poly1305` transactions.

#![no_std]
#![forbid(unsafe_code)]

pub mod aead;
mod array;
mod cast;
pub mod ciphertext;
pub mod kem;
pub mod proof;
pub mod transaction;
