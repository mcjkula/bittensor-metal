//! ML-KEM-768 against the FIPS 203 vectors of `vectors::foreign`, and `XChaCha20-Poly1305`
//! against the Shield AEAD vectors.

use crypto as _;
use testing as _;
use timing as _;
use zeroize as _;

#[cfg(test)]
mod aead_vectors;
#[cfg(test)]
mod ml_kem_vectors;
