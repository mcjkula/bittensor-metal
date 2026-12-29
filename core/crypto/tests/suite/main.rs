//! The hashes, Curve25519, ed25519 and secp256k1 against the vector tables, inline KATs, and
//! arithmetic on wide integers that shares no code with the crate.

use bittensor_timing as _;

#[cfg(test)]
mod conformance;
#[cfg(test)]
mod curve25519_vectors;
#[cfg(test)]
mod ed25519_vectors;
#[cfg(test)]
mod hash_vectors;
#[cfg(test)]
mod hex;
#[cfg(test)]
mod mnemonic_vectors;
#[cfg(test)]
mod secp256k1_vectors;
#[cfg(test)]
mod seed_vectors;
#[cfg(test)]
mod sr25519_vectors;
#[cfg(test)]
mod vectors_agree;
#[cfg(test)]
mod wide;
#[cfg(test)]
mod wide_arithmetic;
