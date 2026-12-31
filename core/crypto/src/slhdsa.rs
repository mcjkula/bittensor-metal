//! FIPS 205 `SLH-DSA-SHAKE-128s` stateless hash-based signatures (`n = 16`, `h = 63`, `d = 7`,
//! `a = 12`, `k = 14`, `w = 16`).
//!
//! All operations are `no_std`, allocation-free, recursion-free, panic-free, and run directly
//! over streaming SHAKE256 sponges without requiring a caller-allocated scratch buffer.

use core::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::wipe;

mod hash;
mod ops;
#[cfg(test)]
mod tests;
mod tree;

/// Bytes of one `SLH-DSA-SHAKE-128s` seed component (`SK.seed`, `SK.prf`, or `PK.seed`).
pub const SEED_PART_BYTES: usize = hash::N;

/// Bytes of a combined key-generation seed (`SK.seed || SK.prf || PK.seed = 48`).
pub const SEED_BYTES: usize = 3 * hash::N;

/// Bytes of per-signature hedging randomness `opt_rand` (`16`).
pub const RND_BYTES: usize = hash::N;

/// Bytes of an encoded `SLH-DSA-SHAKE-128s` public key (`PK.seed || PK.root = 32`).
pub const PUBLIC_KEY_BYTES: usize = 2 * hash::N;

/// Bytes of an encoded `SLH-DSA-SHAKE-128s` secret key (`SK.seed || SK.prf || PK.seed || PK.root`).
pub const SECRET_KEY_BYTES: usize = 4 * hash::N;

/// Bytes of an encoded `SLH-DSA-SHAKE-128s` signature (`R || SIG_FORS || SIG_HT = 7,856`).
pub const SIGNATURE_BYTES: usize =
    hash::N + tree::FORS_SIG_BYTES + hash::LAYERS * tree::XMSS_SIG_BYTES;

/// Maximum length in bytes of a FIPS 205 pure-mode context string (`255`).
pub const MAX_CONTEXT_BYTES: usize = 255;

const _: () = assert!(
    SEED_BYTES == 48
        && PUBLIC_KEY_BYTES == 32
        && SECRET_KEY_BYTES == 64
        && SIGNATURE_BYTES == 7_856,
    "SLH-DSA-SHAKE-128s sizes match FIPS 205 Table 2"
);

/// Reason `SLH-DSA-SHAKE-128s` signing rejected its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// Context exceeded FIPS 205's 255-byte pure-mode limit.
    ContextTooLong,
}

/// An encoded FIPS 205 `SLH-DSA-SHAKE-128s` public (verifying) key (`32` bytes).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct VerifyingKey {
    /// The 32-byte encoding `PK.seed || PK.root`.
    bytes: [u8; PUBLIC_KEY_BYTES],
}

const _: () = assert!(
    size_of::<VerifyingKey>() == PUBLIC_KEY_BYTES && align_of::<VerifyingKey>() == 1,
    "SLH-DSA VerifyingKey has the exact layout of its 32-byte encoding"
);

impl VerifyingKey {
    /// The all-zero verifying key, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0; PUBLIC_KEY_BYTES] };

    /// Constructs a verifying key from its 32-byte encoding.
    #[must_use]
    pub const fn from_bytes(bytes: &[u8; PUBLIC_KEY_BYTES]) -> Self {
        Self { bytes: *bytes }
    }

    /// Borrows the 32-byte FIPS 205 encoding.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; PUBLIC_KEY_BYTES] {
        &self.bytes
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Verifies a FIPS 205 pure-mode `signature` over `context` and `message` under this key.
    #[must_use]
    pub fn verify(
        &self,
        context: &[u8],
        message: &[u8],
        signature: &[u8; SIGNATURE_BYTES],
    ) -> bool {
        ops::verify_parts_with_context(&self.bytes, context, &[message], signature)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Verifies a FIPS 205 pure-mode `signature` over `context` and concatenated `message_parts`.
    #[must_use]
    pub fn verify_parts(
        &self,
        context: &[u8],
        message_parts: &[&[u8]],
        signature: &[u8; SIGNATURE_BYTES],
    ) -> bool {
        ops::verify_parts_with_context(&self.bytes, context, message_parts, signature)
    }

    /// Copies `bytes` into this verifying key in place.
    pub const fn fill(&mut self, bytes: &[u8; PUBLIC_KEY_BYTES]) {
        self.bytes = *bytes;
    }
}

impl fmt::Debug for VerifyingKey {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SlhDsaVerifyingKey(..)")
    }
}

/// A FIPS 205 `SLH-DSA-SHAKE-128s` secret (signing) key (`64` bytes).
///
/// The key bytes are wiped on drop. The type is neither `Clone` nor `PartialEq`, and its `Debug`
/// output holds no key material.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct SigningKey {
    /// The 64-byte encoding `SK.seed || SK.prf || PK.seed || PK.root`.
    bytes: [u8; SECRET_KEY_BYTES],
}

const _: () = assert!(
    size_of::<SigningKey>() == SECRET_KEY_BYTES && align_of::<SigningKey>() == 1,
    "SLH-DSA SigningKey has the exact layout of its 64-byte encoding"
);

impl SigningKey {
    /// The all-zero signing key, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0; SECRET_KEY_BYTES] };

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Derives a key pair from a 48-byte `seed = SK.seed || SK.prf || PK.seed` directly into
    /// `output_public` and `output_secret`.
    pub fn generate_into(
        seed: &[u8; SEED_BYTES],
        output_public: &mut VerifyingKey,
        output_secret: &mut Self,
    ) {
        keygen_from_seed(seed, &mut output_public.bytes, &mut output_secret.bytes);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Derives a key pair from separate 16-byte `(sk_seed, sk_prf, pk_seed)` parts.
    pub fn generate_from_parts(
        sk_seed: [u8; SEED_PART_BYTES],
        sk_prf: [u8; SEED_PART_BYTES],
        pk_seed: [u8; SEED_PART_BYTES],
        output_public: &mut VerifyingKey,
        output_secret: &mut Self,
    ) {
        ops::keygen_from_parts(
            sk_seed,
            sk_prf,
            pk_seed,
            &mut output_public.bytes,
            &mut output_secret.bytes,
        );
    }

    /// Exposes the raw 64-byte FIPS 205 secret key encoding.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; SECRET_KEY_BYTES] {
        &self.bytes
    }

    /// Extracts the public verifying key (`PK.seed || PK.root`) embedded in this secret key.
    #[must_use]
    pub fn verifying_key(&self) -> VerifyingKey {
        match self.bytes.split_first_chunk::<PUBLIC_KEY_BYTES>() {
            Some((_, tail)) => match tail.first_chunk::<PUBLIC_KEY_BYTES>() {
                Some(&bytes) => VerifyingKey { bytes },
                None => VerifyingKey::ZERO,
            },
            None => VerifyingKey::ZERO,
        }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Signs `message` deterministically (`opt_rand = PK.seed`) under pure-mode `context`.
    pub fn sign_deterministic(
        &self,
        context: &[u8],
        message: &[u8],
        output_signature: &mut [u8; SIGNATURE_BYTES],
    ) -> Result<(), SignError> {
        ops::sign_parts_with_opt_rand(&self.bytes, context, &[message], None, output_signature)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Signs concatenated `message_parts` deterministically under pure-mode `context`.
    pub fn sign_deterministic_parts(
        &self,
        context: &[u8],
        message_parts: &[&[u8]],
        output_signature: &mut [u8; SIGNATURE_BYTES],
    ) -> Result<(), SignError> {
        ops::sign_parts_with_opt_rand(&self.bytes, context, message_parts, None, output_signature)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Signs `message` under pure-mode `context` with caller-supplied 16-byte hedging `opt_rand`.
    pub fn sign_hedged(
        &self,
        context: &[u8],
        message: &[u8],
        opt_rand: [u8; RND_BYTES],
        output_signature: &mut [u8; SIGNATURE_BYTES],
    ) -> Result<(), SignError> {
        ops::sign_parts_with_opt_rand(
            &self.bytes,
            context,
            &[message],
            Some(&opt_rand),
            output_signature,
        )
    }

    /// Copies a 64-byte encoded secret key into this carrier in place.
    pub const fn fill(&mut self, bytes: &[u8; SECRET_KEY_BYTES]) {
        self.bytes = *bytes;
    }
}

impl Zeroize for SigningKey {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for SigningKey {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SigningKey {}

impl fmt::Debug for SigningKey {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SlhDsaSigningKey(<redacted>)")
    }
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Derives an `SLH-DSA-SHAKE-128s` key pair from a 48-byte `seed = SK.seed || SK.prf || PK.seed`.
pub fn keygen_from_seed(
    seed: &[u8; SEED_BYTES],
    output_public: &mut [u8; PUBLIC_KEY_BYTES],
    output_secret: &mut [u8; SECRET_KEY_BYTES],
) {
    let Some((&sk_seed, rest)) = seed.split_first_chunk::<SEED_PART_BYTES>() else { return };
    let Some((&sk_prf, rest)) = rest.split_first_chunk::<SEED_PART_BYTES>() else { return };
    let Some((&pk_seed, _)) = rest.split_first_chunk::<SEED_PART_BYTES>() else { return };
    ops::keygen_from_parts(sk_seed, sk_prf, pk_seed, output_public, output_secret);
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Derives an `SLH-DSA-SHAKE-128s` key pair from separate 16-byte `(sk_seed, sk_prf, pk_seed)`.
pub fn keygen_from_parts(
    sk_seed: [u8; SEED_PART_BYTES],
    sk_prf: [u8; SEED_PART_BYTES],
    pk_seed: [u8; SEED_PART_BYTES],
    output_public: &mut [u8; PUBLIC_KEY_BYTES],
    output_secret: &mut [u8; SECRET_KEY_BYTES],
) {
    ops::keygen_from_parts(sk_seed, sk_prf, pk_seed, output_public, output_secret);
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Signs `message` deterministically (`opt_rand = PK.seed`) under FIPS 205 pure-mode `context`.
pub fn sign_deterministic(
    secret_key: &[u8; SECRET_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    ops::sign_parts_with_opt_rand(secret_key, context, &[message], None, output_signature)
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Signs `message` under FIPS 205 pure-mode `context` with caller-supplied 16-byte `opt_rand`.
pub fn sign_hedged(
    secret_key: &[u8; SECRET_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    opt_rand: [u8; RND_BYTES],
    output_signature: &mut [u8; SIGNATURE_BYTES],
) -> Result<(), SignError> {
    ops::sign_parts_with_opt_rand(
        secret_key,
        context,
        &[message],
        Some(&opt_rand),
        output_signature,
    )
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Verifies a FIPS 205 pure-mode `SLH-DSA-SHAKE-128s` signature over `context` and `message`.
#[must_use]
pub fn verify(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    context: &[u8],
    message: &[u8],
    signature: &[u8; SIGNATURE_BYTES],
) -> bool {
    ops::verify_parts_with_context(public_key, context, &[message], signature)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Verifies a FIPS 205 pure-mode `SLH-DSA-SHAKE-128s` signature over concatenated `message_parts`.
#[must_use]
pub fn verify_parts(
    public_key: &[u8; PUBLIC_KEY_BYTES],
    context: &[u8],
    message_parts: &[&[u8]],
    signature: &[u8; SIGNATURE_BYTES],
) -> bool {
    ops::verify_parts_with_context(public_key, context, message_parts, signature)
}
