//! Original padded Falcon-512 and Falcon-1024 signatures (`HASH_ID_ORIGINAL_FALCON`, `fn-dsa 0.3.0`).
//!
//! All operations are `no_std`, allocation-free, panic-free, and use zero hardware floating-point
//! instructions or `libm` calls. Verification uses integer-only modulo-`12_289` radix-4 NTT in
//! `2,048` bytes (Falcon-512) or `4,096` bytes (Falcon-1024) of caller-owned scratch without
//! linking floating-point, signing, or key-generation tables.

use core::error::Error;
use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::falcon::fpr::Fpr;
use crate::falcon::fxp::Fxr;
use crate::falcon::keygen::KeygenWork;
use crate::falcon::sign::{SignFailure, SignParams, SignWork};
use crate::falcon::verify::VerifyFailure;
use crate::hash::keccak::{KeccakReader, RATE_256, Shake256};
use crate::wipe;

mod codec;
mod fft;
mod fpr;
mod fxp;
mod keygen;
mod mp31;
mod mq;
mod ntru;
mod prng;
mod sampler;
mod sign;
#[cfg(test)]
mod tests;
mod verify;
mod zint31;

/// Falcon ring modulus `q = 12_289`.
pub const MODULUS: u16 = 12_289;

/// Bytes of a Falcon signature nonce.
pub const NONCE_BYTES: usize = 40;

/// Bytes of a key-generation seed.
pub const SEED_BYTES: usize = 32;

/// Logarithmic polynomial degree for Falcon-512 (`2^9 = 512`).
pub const LOGN_512: u32 = 9;

/// Polynomial degree for Falcon-512.
pub const DEGREE_512: usize = 512;

/// Bytes of an encoded Falcon-512 public key (`0x09 || modq(h)`).
pub const PUBLIC_KEY_BYTES_512: usize = 897;

/// Bytes of an encoded Falcon-512 secret key (`0x59 || trim6(f) || trim6(g) || trim8(F)`).
pub const SECRET_KEY_BYTES_512: usize = 1_281;

/// Bytes of an encoded padded Falcon-512 signature (`0x39 || nonce[40] || comp(s2)`).
pub const SIGNATURE_BYTES_512: usize = 666;

/// Header byte of a Falcon-512 public key (`0x00 | 9`).
pub const PUBLIC_KEY_HEADER_512: u8 = 0x09;

/// Header byte of a Falcon-512 secret key (`0x50 | 9`).
pub const SECRET_KEY_HEADER_512: u8 = 0x59;

/// Header byte of a padded Falcon-512 signature (`0x30 | 9`).
pub const SIGNATURE_HEADER_512: u8 = 0x39;

/// Maximum squared L2 norm `||(s1, s2)||^2` accepted for Falcon-512.
pub const NORM_BOUND_512: u32 = 34_034_726;

/// Logarithmic polynomial degree for Falcon-1024 (`2^10 = 1_024`).
pub const LOGN_1024: u32 = 10;

/// Polynomial degree for Falcon-1024.
pub const DEGREE_1024: usize = 1_024;

/// Bytes of an encoded Falcon-1024 public key (`0x0A || modq(h)`).
pub const PUBLIC_KEY_BYTES_1024: usize = 1_793;

/// Bytes of an encoded Falcon-1024 secret key (`0x5A || trim5(f) || trim5(g) || trim8(F)`).
pub const SECRET_KEY_BYTES_1024: usize = 2_305;

/// Bytes of an encoded padded Falcon-1024 signature (`0x3A || nonce[40] || comp(s2)`).
pub const SIGNATURE_BYTES_1024: usize = 1_280;

/// Header byte of a Falcon-1024 public key (`0x00 | 10`).
pub const PUBLIC_KEY_HEADER_1024: u8 = 0x0A;

/// Header byte of a Falcon-1024 secret key (`0x50 | 10`).
pub const SECRET_KEY_HEADER_1024: u8 = 0x5A;

/// Header byte of a padded Falcon-1024 signature (`0x30 | 10`).
pub const SIGNATURE_HEADER_1024: u8 = 0x3A;

/// Maximum squared L2 norm `||(s1, s2)||^2` accepted for Falcon-1024.
pub const NORM_BOUND_1024: u32 = 70_265_242;

/// Words of stack below signing / public-key derivation frames cleared by [`bittensor_timing::wipe_stack`].
const SIGN_STACK_WORDS: usize = 768;

/// Words of stack below key-generation frames cleared by [`bittensor_timing::wipe_stack`].
const KEYGEN_STACK_WORDS: usize = 768;

/// `Fpr` elements required in [`SignScratch512`]: `9 * 512`.
const SIGN_FLR_512: usize = 9 * DEGREE_512;

/// `u16` elements required in [`SignScratch512`] and [`VerifyScratch512`]: `2 * 512`.
const WORK_U16_512: usize = 2 * DEGREE_512;

/// `i8` elements required in [`SignScratch512`] and [`KeygenScratch512`]: `4 * 512`.
const POLYS_512: usize = 4 * DEGREE_512;

/// `Fxr` elements required in [`KeygenScratch512`]: `5 * (512 / 2)`.
const KEYGEN_FXR_512: usize = 5 * (DEGREE_512 / 2);

/// `u32` elements required in [`KeygenScratch512`]: `6 * 512`.
const KEYGEN_U32_512: usize = 6 * DEGREE_512;

/// `Fpr` elements required in [`SignScratch1024`]: `9 * 1024`.
const SIGN_FLR_1024: usize = 9 * DEGREE_1024;

/// `u16` elements required in [`SignScratch1024`] and [`VerifyScratch1024`]: `2 * 1024`.
const WORK_U16_1024: usize = 2 * DEGREE_1024;

/// `i8` elements required in [`SignScratch1024`] and [`KeygenScratch1024`]: `4 * 1024`.
const POLYS_1024: usize = 4 * DEGREE_1024;

/// `Fxr` elements required in [`KeygenScratch1024`]: `5 * (1024 / 2)`.
const KEYGEN_FXR_1024: usize = 5 * (DEGREE_1024 / 2);

/// `u32` elements required in [`KeygenScratch1024`]: `6 * 1024`.
const KEYGEN_U32_1024: usize = 6 * DEGREE_1024;

const _: () = assert!(
    PUBLIC_KEY_BYTES_512 == 1 + (DEGREE_512 * 14) / 8
        && SECRET_KEY_BYTES_512 == 1 + (DEGREE_512 * (6 + 6 + 8)) / 8
        && PUBLIC_KEY_BYTES_1024 == 1 + (DEGREE_1024 * 14) / 8
        && SECRET_KEY_BYTES_1024 == 1 + (DEGREE_1024 * (5 + 5 + 8)) / 8,
    "Falcon-512 and Falcon-1024 wire sizes match fn-dsa 0.3.0"
);

/// Reasons a Falcon verification fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    /// The public key header or 14-bit coefficient encoding is noncanonical.
    InvalidPublicKey,
    /// The signature header, nonce, or padded Golomb-Rice encoding is noncanonical.
    InvalidSignature,
    /// The combined `(s1, s2)` squared L2 norm exceeds the Falcon bound.
    NormExceeded,
}

impl fmt::Display for VerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidPublicKey => "Falcon public key encoding is invalid",
            Self::InvalidSignature => "Falcon signature encoding is invalid",
            Self::NormExceeded => "Falcon signature norm exceeds the bound",
        })
    }
}

impl Error for VerifyError {}

/// Reasons Falcon signing fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// Rejection sampling reached its retry limit without producing a valid padded signature.
    AttemptLimitExceeded,
    /// The encoded secret key is malformed, non-invertible modulo `q`, or has out-of-range `G`.
    InvalidSecretKey,
    /// Post-sign signature verification self-check did not match.
    SelfCheckMismatch,
}

impl fmt::Display for SignError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::AttemptLimitExceeded => "Falcon signing exceeded its retry limit",
            Self::InvalidSecretKey => "Falcon secret key encoding is invalid",
            Self::SelfCheckMismatch => "Falcon post-sign verification self-check failed",
        })
    }
}

impl Error for SignError {}

/// Reasons Falcon key generation fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeygenError {
    /// Key generation reached its NTRU attempt limit without finding a valid short basis.
    AttemptLimitExceeded,
}

impl fmt::Display for KeygenError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AttemptLimitExceeded => {
                f.write_str("Falcon key generation exceeded its attempt limit")
            }
        }
    }
}

impl Error for KeygenError {}

/// Reasons a Falcon secret key is rejected during decoding or public-key derivation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SecretKeyError {
    /// The encoded secret key is malformed, non-invertible modulo `q`, or has out-of-range `G`.
    InvalidEncoding,
}

impl fmt::Display for SecretKeyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEncoding => f.write_str("Falcon secret key encoding is invalid"),
        }
    }
}

impl Error for SecretKeyError {}

/// An encoded Falcon-512 secret key (`1,281` bytes).
///
/// The key bytes are wiped on drop. The type is neither `Clone` nor `PartialEq`, and its `Debug`
/// output holds no key material.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct SecretKey512 {
    /// Wire encoding `0x59 || trim6(f) || trim6(g) || trim8(F)`.
    bytes: [u8; SECRET_KEY_BYTES_512],
}

const _: () = assert!(
    size_of::<SecretKey512>() == SECRET_KEY_BYTES_512 && align_of::<SecretKey512>() == 1,
    "SecretKey512 has exact wire layout"
);

impl SecretKey512 {
    /// The all-zero secret key, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0; SECRET_KEY_BYTES_512] };

    /// Exposes the encoded `1,281`-byte Falcon-512 secret key.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; SECRET_KEY_BYTES_512] {
        &self.bytes
    }

    /// Copies `bytes` into this secret key in place.
    pub const fn fill(&mut self, bytes: &[u8; SECRET_KEY_BYTES_512]) {
        self.bytes = *bytes;
    }

    // laws: unverified -- lends mutable reference into internal secret storage
    /// Exposes the encoded `1,281`-byte Falcon-512 secret key mutably for in-place initialization.
    pub const fn expose_secret_mut(&mut self) -> &mut [u8; SECRET_KEY_BYTES_512] {
        &mut self.bytes
    }
}

impl Zeroize for SecretKey512 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for SecretKey512 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SecretKey512 {}

impl fmt::Debug for SecretKey512 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretKey512(<redacted>)")
    }
}

/// An encoded Falcon-1024 secret key (`2,305` bytes).
///
/// The key bytes are wiped on drop. The type is neither `Clone` nor `PartialEq`, and its `Debug`
/// output holds no key material.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct SecretKey1024 {
    /// Wire encoding `0x5A || trim5(f) || trim5(g) || trim8(F)`.
    bytes: [u8; SECRET_KEY_BYTES_1024],
}

const _: () = assert!(
    size_of::<SecretKey1024>() == SECRET_KEY_BYTES_1024 && align_of::<SecretKey1024>() == 1,
    "SecretKey1024 has exact wire layout"
);

impl SecretKey1024 {
    /// The all-zero secret key, to be overwritten in place.
    pub const ZERO: Self = Self { bytes: [0; SECRET_KEY_BYTES_1024] };

    /// Exposes the encoded `2,305`-byte Falcon-1024 secret key.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; SECRET_KEY_BYTES_1024] {
        &self.bytes
    }

    /// Copies `bytes` into this secret key in place.
    pub const fn fill(&mut self, bytes: &[u8; SECRET_KEY_BYTES_1024]) {
        self.bytes = *bytes;
    }

    // laws: unverified -- lends mutable reference into internal secret storage
    /// Exposes the encoded `2,305`-byte Falcon-1024 secret key mutably for in-place initialization.
    pub const fn expose_secret_mut(&mut self) -> &mut [u8; SECRET_KEY_BYTES_1024] {
        &mut self.bytes
    }
}

impl Zeroize for SecretKey1024 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.bytes);
    }
}

impl Drop for SecretKey1024 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SecretKey1024 {}

impl fmt::Debug for SecretKey1024 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretKey1024(<redacted>)")
    }
}

/// Caller-owned working memory for Falcon-512 verification: `2,048` bytes (`2 KiB`).
///
/// Operates exclusively on public inputs.
#[repr(C)]
pub struct VerifyScratch512 {
    /// Working polynomials `[h, s2]` modulo `q`.
    u16s: [u16; WORK_U16_512],
}

const _: () = assert!(
    size_of::<VerifyScratch512>() == 2_048 && align_of::<VerifyScratch512>() == align_of::<u16>(),
    "VerifyScratch512 is 2,048 bytes with no padding"
);

impl VerifyScratch512 {
    /// An empty zeroed verification scratch workspace.
    pub const EMPTY: Self = Self { u16s: [0; WORK_U16_512] };
}

impl Zeroize for VerifyScratch512 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe_u16s(&mut self.u16s);
    }
}

impl fmt::Debug for VerifyScratch512 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VerifyScratch512(..)")
    }
}

/// Caller-owned working memory for Falcon-1024 verification: `4,096` bytes (`4 KiB`).
///
/// Operates exclusively on public inputs.
#[repr(C)]
pub struct VerifyScratch1024 {
    /// Working polynomials `[h, s2]` modulo `q`.
    u16s: [u16; WORK_U16_1024],
}

const _: () = assert!(
    size_of::<VerifyScratch1024>() == 4_096 && align_of::<VerifyScratch1024>() == align_of::<u16>(),
    "VerifyScratch1024 is 4,096 bytes with no padding"
);

impl VerifyScratch1024 {
    /// An empty zeroed verification scratch workspace.
    pub const EMPTY: Self = Self { u16s: [0; WORK_U16_1024] };
}

impl Zeroize for VerifyScratch1024 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe_u16s(&mut self.u16s);
    }
}

impl fmt::Debug for VerifyScratch1024 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VerifyScratch1024(..)")
    }
}

/// Caller-owned working memory for Falcon-512 signing and public-key derivation: `40,960` bytes
/// (`40 KiB`).
///
/// Holds secret basis polynomials and FFT intermediates, is wiped before returning and on drop, is
/// neither `Clone` nor `PartialEq`, and redacts its `Debug` representation.
#[clippy::has_significant_drop]
#[repr(C)]
pub struct SignScratch512 {
    /// Pure-integer IEEE-754 working polynomials (`9 * 512` elements).
    flr: [Fpr; SIGN_FLR_512],
    /// Integer modulo-`q` working polynomials (`2 * 512` elements).
    u16s: [u16; WORK_U16_512],
    /// Decoded secret basis polynomials `[f, g, F, G]` (`4 * 512` bytes).
    polys: [i8; POLYS_512],
}

const _: () = assert!(
    size_of::<SignScratch512>() == 40_960 && align_of::<SignScratch512>() == align_of::<u64>(),
    "SignScratch512 is 40,960 bytes with no padding"
);

impl SignScratch512 {
    /// An empty zeroed signing scratch workspace.
    pub const EMPTY: Self =
        Self { flr: filled_array(Fpr::ZERO), u16s: [0; WORK_U16_512], polys: [0; POLYS_512] };

    /// Borrows all three working areas disjointly.
    fn work(&mut self) -> SignWork<'_> {
        SignWork::new(&mut self.polys, &mut self.u16s, &mut self.flr)
    }
}

impl Zeroize for SignScratch512 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        wipe_fprs(&mut self.flr);
        wipe_u16s(&mut self.u16s);
        wipe_i8s(&mut self.polys);
    }
}

impl Drop for SignScratch512 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SignScratch512 {}

impl fmt::Debug for SignScratch512 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SignScratch512(<redacted>)")
    }
}

/// Caller-owned working memory for Falcon-1024 signing and public-key derivation: `81,920` bytes
/// (`80 KiB`).
///
/// Holds secret basis polynomials and FFT intermediates, is wiped before returning and on drop, is
/// neither `Clone` nor `PartialEq`, and redacts its `Debug` representation.
#[clippy::has_significant_drop]
#[repr(C)]
pub struct SignScratch1024 {
    /// Pure-integer IEEE-754 working polynomials (`9 * 1024` elements).
    flr: [Fpr; SIGN_FLR_1024],
    /// Integer modulo-`q` working polynomials (`2 * 1024` elements).
    u16s: [u16; WORK_U16_1024],
    /// Decoded secret basis polynomials `[f, g, F, G]` (`4 * 1024` bytes).
    polys: [i8; POLYS_1024],
}

const _: () = assert!(
    size_of::<SignScratch1024>() == 81_920 && align_of::<SignScratch1024>() == align_of::<u64>(),
    "SignScratch1024 is 81,920 bytes with no padding"
);

impl SignScratch1024 {
    /// An empty zeroed signing scratch workspace.
    pub const EMPTY: Self =
        Self { flr: filled_array(Fpr::ZERO), u16s: [0; WORK_U16_1024], polys: [0; POLYS_1024] };

    /// Borrows all three working areas disjointly.
    fn work(&mut self) -> SignWork<'_> {
        SignWork::new(&mut self.polys, &mut self.u16s, &mut self.flr)
    }
}

impl Zeroize for SignScratch1024 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        wipe_fprs(&mut self.flr);
        wipe_u16s(&mut self.u16s);
        wipe_i8s(&mut self.polys);
    }
}

impl Drop for SignScratch1024 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for SignScratch1024 {}

impl fmt::Debug for SignScratch1024 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SignScratch1024(<redacted>)")
    }
}

/// Caller-owned working memory for Falcon-512 key generation: `26,624` bytes (`26 KiB`).
///
/// Holds secret polynomials and NTRU solver intermediates, is wiped before returning and on drop,
/// is neither `Clone` nor `PartialEq`, and redacts its `Debug` representation.
#[clippy::has_significant_drop]
#[repr(C)]
pub struct KeygenScratch512 {
    /// Fixed-point 32.32 FFT working area (`5 * 256` elements).
    fxr: [Fxr; KEYGEN_FXR_512],
    /// RNS / CRT / Babai 31-bit working area (`6 * 512` elements).
    u32s: [u32; KEYGEN_U32_512],
    /// Modulo-`q` working polynomials (`2 * 512` elements).
    u16s: [u16; WORK_U16_512],
    /// Secret polynomials `[f, g, F, G]` (`4 * 512` bytes).
    polys: [i8; POLYS_512],
}

const _: () = assert!(
    size_of::<KeygenScratch512>() == 26_624 && align_of::<KeygenScratch512>() == align_of::<u64>(),
    "KeygenScratch512 is 26,624 bytes with no padding"
);

impl KeygenScratch512 {
    /// An empty zeroed key-generation scratch workspace.
    pub const EMPTY: Self = Self {
        fxr: [Fxr::ZERO; KEYGEN_FXR_512],
        u32s: [0; KEYGEN_U32_512],
        u16s: [0; WORK_U16_512],
        polys: [0; POLYS_512],
    };

    /// Borrows all four working areas disjointly.
    fn work(&mut self) -> KeygenWork<'_> {
        KeygenWork::new(&mut self.polys, &mut self.u16s, &mut self.u32s, &mut self.fxr)
    }
}

impl Zeroize for KeygenScratch512 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        wipe_fxrs(&mut self.fxr);
        wipe::u32s(&mut self.u32s);
        wipe_u16s(&mut self.u16s);
        wipe_i8s(&mut self.polys);
    }
}

impl Drop for KeygenScratch512 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for KeygenScratch512 {}

impl fmt::Debug for KeygenScratch512 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KeygenScratch512(<redacted>)")
    }
}

/// Caller-owned working memory for Falcon-1024 key generation: `53,248` bytes (`52 KiB`).
///
/// Holds secret polynomials and NTRU solver intermediates, is wiped before returning and on drop,
/// is neither `Clone` nor `PartialEq`, and redacts its `Debug` representation.
#[clippy::has_significant_drop]
#[repr(C)]
pub struct KeygenScratch1024 {
    /// Fixed-point 32.32 FFT working area (`5 * 512` elements).
    fxr: [Fxr; KEYGEN_FXR_1024],
    /// RNS / CRT / Babai 31-bit working area (`6 * 1024` elements).
    u32s: [u32; KEYGEN_U32_1024],
    /// Modulo-`q` working polynomials (`2 * 1024` elements).
    u16s: [u16; WORK_U16_1024],
    /// Secret polynomials `[f, g, F, G]` (`4 * 1024` bytes).
    polys: [i8; POLYS_1024],
}

const _: () = assert!(
    size_of::<KeygenScratch1024>() == 53_248
        && align_of::<KeygenScratch1024>() == align_of::<u64>(),
    "KeygenScratch1024 is 53,248 bytes with no padding"
);

impl KeygenScratch1024 {
    /// An empty zeroed key-generation scratch workspace.
    pub const EMPTY: Self = Self {
        fxr: filled_array(Fxr::ZERO),
        u32s: filled_array(0),
        u16s: [0; WORK_U16_1024],
        polys: [0; POLYS_1024],
    };

    /// Borrows all four working areas disjointly.
    fn work(&mut self) -> KeygenWork<'_> {
        KeygenWork::new(&mut self.polys, &mut self.u16s, &mut self.u32s, &mut self.fxr)
    }
}

impl Zeroize for KeygenScratch1024 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        wipe_fxrs(&mut self.fxr);
        wipe::u32s(&mut self.u32s);
        wipe_u16s(&mut self.u16s);
        wipe_i8s(&mut self.polys);
    }
}

impl Drop for KeygenScratch1024 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for KeygenScratch1024 {}

impl fmt::Debug for KeygenScratch1024 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KeygenScratch1024(<redacted>)")
    }
}

/// Streaming `HASH_ID_ORIGINAL_FALCON` `hash_to_point` hasher absorbing `nonce[40] || message`.
pub struct HashToPoint {
    /// Underlying SHAKE256 sponge.
    sponge: Shake256,
}

impl HashToPoint {
    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Initializes a `hash_to_point` stream with the 40-byte signature `nonce`.
    #[must_use]
    pub fn new(nonce: &[u8; NONCE_BYTES]) -> Self {
        let mut sponge = Shake256::EMPTY;
        sponge.update_public(nonce);
        Self { sponge }
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Absorbs a chunk of `message` bytes.
    pub fn update(&mut self, bytes: &[u8]) {
        self.sponge.update_public(bytes);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Finishes hashing into a Falcon-512 challenge polynomial `point` (`512` elements in
    /// `[0, 12_288]`).
    #[must_use]
    pub fn finish_512(&mut self, point: &mut [u16; DEGREE_512]) -> bool {
        let mut reader = self.sponge.reader_public();
        verify::finish_hash_to_point(&mut reader, point)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Finishes hashing into a Falcon-1024 challenge polynomial `point` (`1,024` elements in
    /// `[0, 12_288]`).
    #[must_use]
    pub fn finish_1024(&mut self, point: &mut [u16; DEGREE_1024]) -> bool {
        let mut reader = self.sponge.reader_public();
        verify::finish_hash_to_point(&mut reader, point)
    }
}

impl fmt::Debug for HashToPoint {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HashToPoint(..)")
    }
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Verifies an original padded Falcon-512 signature (`HASH_ID_ORIGINAL_FALCON`) over `message`.
///
/// Runs purely in integer arithmetic modulo `12_289` using `2,048` bytes of `scratch`.
pub fn verify_512_original(
    public_key: &[u8; PUBLIC_KEY_BYTES_512],
    message: &[u8],
    signature: &[u8; SIGNATURE_BYTES_512],
    scratch: &mut VerifyScratch512,
) -> Result<(), VerifyError> {
    map_verify_result(verify::original_core(
        LOGN_512,
        NORM_BOUND_512,
        public_key,
        message,
        signature,
        &mut scratch.u16s,
    ))
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Verifies an original padded Falcon-1024 signature (`HASH_ID_ORIGINAL_FALCON`) over `message`.
///
/// Runs purely in integer arithmetic modulo `12_289` using `4,096` bytes of `scratch`.
pub fn verify_1024_original(
    public_key: &[u8; PUBLIC_KEY_BYTES_1024],
    message: &[u8],
    signature: &[u8; SIGNATURE_BYTES_1024],
    scratch: &mut VerifyScratch1024,
) -> Result<(), VerifyError> {
    map_verify_result(verify::original_core(
        LOGN_1024,
        NORM_BOUND_1024,
        public_key,
        message,
        signature,
        &mut scratch.u16s,
    ))
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Verifies an original padded Falcon-512 signature against a precomputed `point` produced by
/// [`HashToPoint::finish_512`].
pub fn verify_512_point(
    public_key: &[u8; PUBLIC_KEY_BYTES_512],
    point: &[u16; DEGREE_512],
    signature: &[u8; SIGNATURE_BYTES_512],
    scratch: &mut VerifyScratch512,
) -> Result<(), VerifyError> {
    map_verify_result(verify::point_core(
        LOGN_512,
        NORM_BOUND_512,
        public_key,
        point,
        signature,
        &mut scratch.u16s,
    ))
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Verifies an original padded Falcon-1024 signature against a precomputed `point` produced by
/// [`HashToPoint::finish_1024`].
pub fn verify_1024_point(
    public_key: &[u8; PUBLIC_KEY_BYTES_1024],
    point: &[u16; DEGREE_1024],
    signature: &[u8; SIGNATURE_BYTES_1024],
    scratch: &mut VerifyScratch1024,
) -> Result<(), VerifyError> {
    map_verify_result(verify::point_core(
        LOGN_1024,
        NORM_BOUND_1024,
        public_key,
        point,
        signature,
        &mut scratch.u16s,
    ))
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Validates `secret_key` and derives the corresponding Falcon-512 public key into `output_public`.
///
/// Wipes `scratch` and dead stack frames before returning.
// reason: timing barrier keeping secret arithmetic from moving past the restoring of DIT.
#[inline(never)]
pub fn public_key_512(
    secret_key: &SecretKey512,
    scratch: &mut SignScratch512,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_512],
) -> Result<(), SecretKeyError> {
    let _timing_guard = DataIndependentTiming::enable();
    let ok = sign::decode_secret_key(
        LOGN_512,
        secret_key.expose_secret(),
        &mut scratch.polys,
        &mut scratch.u16s,
        Some(output_public),
    );
    scratch.zeroize();
    bittensor_timing::wipe_stack::<SIGN_STACK_WORDS>();
    if ok {
        Ok(())
    } else {
        wipe::bytes(output_public);
        Err(SecretKeyError::InvalidEncoding)
    }
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Validates `secret_key` and derives the corresponding Falcon-1024 public key into
/// `output_public`.
///
/// Wipes `scratch` and dead stack frames before returning.
// reason: timing barrier keeping secret arithmetic from moving past the restoring of DIT.
#[inline(never)]
pub fn public_key_1024(
    secret_key: &SecretKey1024,
    scratch: &mut SignScratch1024,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_1024],
) -> Result<(), SecretKeyError> {
    let _timing_guard = DataIndependentTiming::enable();
    let ok = sign::decode_secret_key(
        LOGN_1024,
        secret_key.expose_secret(),
        &mut scratch.polys,
        &mut scratch.u16s,
        Some(output_public),
    );
    scratch.zeroize();
    bittensor_timing::wipe_stack::<SIGN_STACK_WORDS>();
    if ok {
        Ok(())
    } else {
        wipe::bytes(output_public);
        Err(SecretKeyError::InvalidEncoding)
    }
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Signs `message` with Falcon-512 (`HASH_ID_ORIGINAL_FALCON`) from a caller-supplied `stream`.
///
/// Draws the 40-byte nonce once and 56-byte sampler seeds per retry (bit-exact with
/// `fn-dsa-sign 0.3.0`), followed by a mandatory verification self-check.
// reason: timing barrier keeping secret arithmetic from moving past the restoring of DIT.
#[inline(never)]
pub fn sign_512_from_stream(
    secret_key: &SecretKey512,
    message: &[u8],
    stream: &mut KeccakReader<RATE_256>,
    scratch: &mut SignScratch512,
    output_signature: &mut [u8; SIGNATURE_BYTES_512],
) -> Result<(), SignError> {
    let _timing_guard = DataIndependentTiming::enable();
    let params = SignParams::new(LOGN_512, NORM_BOUND_512);
    let mut work = scratch.work();
    let outcome = sign::original_core(
        params,
        secret_key.expose_secret(),
        message,
        stream,
        output_signature,
        &mut work,
    );
    scratch.zeroize();
    bittensor_timing::wipe_stack::<SIGN_STACK_WORDS>();
    finish_sign_result(outcome, output_signature)
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Signs `message` with Falcon-1024 (`HASH_ID_ORIGINAL_FALCON`) from a caller-supplied `stream`.
///
/// Draws the 40-byte nonce once and 56-byte sampler seeds per retry (bit-exact with
/// `fn-dsa-sign 0.3.0`), followed by a mandatory verification self-check.
// reason: timing barrier keeping secret arithmetic from moving past the restoring of DIT.
#[inline(never)]
pub fn sign_1024_from_stream(
    secret_key: &SecretKey1024,
    message: &[u8],
    stream: &mut KeccakReader<RATE_256>,
    scratch: &mut SignScratch1024,
    output_signature: &mut [u8; SIGNATURE_BYTES_1024],
) -> Result<(), SignError> {
    let _timing_guard = DataIndependentTiming::enable();
    let params = SignParams::new(LOGN_1024, NORM_BOUND_1024);
    let mut work = scratch.work();
    let outcome = sign::original_core(
        params,
        secret_key.expose_secret(),
        message,
        stream,
        output_signature,
        &mut work,
    );
    scratch.zeroize();
    bittensor_timing::wipe_stack::<SIGN_STACK_WORDS>();
    finish_sign_result(outcome, output_signature)
}

// laws: unverified -- wipes secret state through foreign zeroize crate
/// Signs `message` with Falcon-512 (`HASH_ID_ORIGINAL_FALCON`) by expanding `entropy` through
/// `SHAKE256` into the `fn-dsa-sign 0.3.0` signing stream.
pub fn sign_512_original(
    secret_key: &SecretKey512,
    message: &[u8],
    entropy: &[u8],
    scratch: &mut SignScratch512,
    output_signature: &mut [u8; SIGNATURE_BYTES_512],
) -> Result<(), SignError> {
    let mut sponge = Zeroizing::new(Shake256::EMPTY);
    sponge.update(entropy);
    let mut stream = Zeroizing::new(sponge.reader());
    sign_512_from_stream(secret_key, message, &mut stream, scratch, output_signature)
}

// laws: unverified -- wipes secret state through foreign zeroize crate
/// Signs `message` with Falcon-1024 (`HASH_ID_ORIGINAL_FALCON`) by expanding `entropy` through
/// `SHAKE256` into the `fn-dsa-sign 0.3.0` signing stream.
pub fn sign_1024_original(
    secret_key: &SecretKey1024,
    message: &[u8],
    entropy: &[u8],
    scratch: &mut SignScratch1024,
    output_signature: &mut [u8; SIGNATURE_BYTES_1024],
) -> Result<(), SignError> {
    let mut sponge = Zeroizing::new(Shake256::EMPTY);
    sponge.update(entropy);
    let mut stream = Zeroizing::new(sponge.reader());
    sign_1024_from_stream(secret_key, message, &mut stream, scratch, output_signature)
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Derives a deterministic Falcon-512 key pair from `seed` (bit-exact with `fn-dsa-kgen 0.3.0`,
/// `no_avx2`, single-lane `SHAKE256_PRNG`).
///
/// Wipes `scratch` and dead stack frames before returning.
// reason: timing barrier keeping secret arithmetic from moving past the restoring of DIT.
#[inline(never)]
pub fn keygen_512_from_seed(
    seed: &[u8; SEED_BYTES],
    scratch: &mut KeygenScratch512,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_512],
    output_secret: &mut SecretKey512,
) -> Result<(), KeygenError> {
    let _timing_guard = DataIndependentTiming::enable();
    let mut work = scratch.work();
    let ok = keygen::from_seed_core(
        LOGN_512,
        seed,
        output_secret.expose_secret_mut(),
        output_public,
        &mut work,
    );
    scratch.zeroize();
    bittensor_timing::wipe_stack::<KEYGEN_STACK_WORDS>();
    if ok {
        Ok(())
    } else {
        output_secret.zeroize();
        wipe::bytes(output_public);
        Err(KeygenError::AttemptLimitExceeded)
    }
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Derives a deterministic Falcon-1024 key pair from `seed` (bit-exact with `fn-dsa-kgen 0.3.0`,
/// `no_avx2`, single-lane `SHAKE256_PRNG`).
///
/// Wipes `scratch` and dead stack frames before returning.
// reason: timing barrier keeping secret arithmetic from moving past the restoring of DIT.
#[inline(never)]
pub fn keygen_1024_from_seed(
    seed: &[u8; SEED_BYTES],
    scratch: &mut KeygenScratch1024,
    output_public: &mut [u8; PUBLIC_KEY_BYTES_1024],
    output_secret: &mut SecretKey1024,
) -> Result<(), KeygenError> {
    let _timing_guard = DataIndependentTiming::enable();
    let mut work = scratch.work();
    let ok = keygen::from_seed_core(
        LOGN_1024,
        seed,
        output_secret.expose_secret_mut(),
        output_public,
        &mut work,
    );
    scratch.zeroize();
    bittensor_timing::wipe_stack::<KEYGEN_STACK_WORDS>();
    if ok {
        Ok(())
    } else {
        output_secret.zeroize();
        wipe::bytes(output_public);
        Err(KeygenError::AttemptLimitExceeded)
    }
}

/// Returns a constant array initialized with `value` for caller-owned scratch constants.
const fn filled_array<T: Copy, const N: usize>(value: T) -> [T; N] {
    [value; N]
}

/// Maps internal verification failures to the public [`VerifyError`] type.
const fn map_verify_result(outcome: Result<(), VerifyFailure>) -> Result<(), VerifyError> {
    match outcome {
        Ok(()) => Ok(()),
        Err(VerifyFailure::InvalidPublicKey) => Err(VerifyError::InvalidPublicKey),
        Err(VerifyFailure::InvalidSignature) => Err(VerifyError::InvalidSignature),
        Err(VerifyFailure::NormExceeded) => Err(VerifyError::NormExceeded),
    }
}

/// Maps internal signing failures to [`SignError`], wiping `output_signature` on failure.
fn finish_sign_result(
    outcome: Result<(), SignFailure>,
    output_signature: &mut [u8],
) -> Result<(), SignError> {
    match outcome {
        Ok(()) => Ok(()),
        Err(failure) => {
            wipe::bytes(output_signature);
            Err(match failure {
                SignFailure::AttemptLimitExceeded => SignError::AttemptLimitExceeded,
                SignFailure::InvalidSecretKey => SignError::InvalidSecretKey,
                SignFailure::SelfCheckMismatch => SignError::SelfCheckMismatch,
            })
        }
    }
}

/// Wipes `u16` scratch elements through one shared out-of-line loop.
// reason: barrier keeping fixed-array `Zeroize` impls from unrolling volatile stores at every call
// site.
#[inline(never)]
fn wipe_u16s(elements: &mut [u16]) {
    elements.zeroize();
}

/// Wipes `i8` scratch elements through one shared out-of-line loop.
// reason: barrier keeping fixed-array `Zeroize` impls from unrolling volatile stores at every call
// site.
#[inline(never)]
fn wipe_i8s(elements: &mut [i8]) {
    elements.zeroize();
}

/// Wipes [`Fpr`] scratch elements through one shared out-of-line loop.
// reason: barrier keeping fixed-array `Zeroize` impls from unrolling volatile stores at every call
// site.
#[inline(never)]
fn wipe_fprs(elements: &mut [Fpr]) {
    for element in elements {
        element.zeroize();
    }
}

/// Wipes [`Fxr`] scratch elements through one shared out-of-line loop.
// reason: barrier keeping fixed-array `Zeroize` impls from unrolling volatile stores at every call
// site.
#[inline(never)]
fn wipe_fxrs(elements: &mut [Fxr]) {
    for element in elements {
        element.zeroize();
    }
}
