//! The one wipe of secret bytes, and the byte array that `Zeroizing` wipes through it.

use core::fmt;

use zeroize::Zeroize;

/// A byte array for secret bytes, which `Zeroizing` wipes through [`bytes`].
///
/// The type is neither `Clone` nor `PartialEq`, and its `Debug` output holds no byte of it.
pub struct SecretBytes<const N: usize> {
    /// The bytes.
    bytes: [u8; N],
}

impl<const N: usize> SecretBytes<N> {
    /// An array of zeros, to be written in its place.
    pub const ZERO: Self = Self { bytes: [0; N] };

    /// Returns the array of `bytes`.
    pub const fn new(bytes: [u8; N]) -> Self {
        Self { bytes }
    }

    /// Exposes the bytes to the one operation that reads them.
    pub const fn expose_secret(&self) -> &[u8; N] {
        &self.bytes
    }

    /// Initializes this array in place by calling `write` with its backing bytes.
    pub fn init_in_place<F: FnOnce(&mut [u8; N])>(&mut self, write: F) {
        write(&mut self.bytes);
    }

    /// Exposes the bytes to the one operation that writes them.
    pub const fn expose_secret_mut(&mut self) -> &mut [u8; N] {
        &mut self.bytes
    }
}

impl<const N: usize> Zeroize for SecretBytes<N> {
    fn zeroize(&mut self) {
        bytes(&mut self.bytes);
    }
}

impl<const N: usize> fmt::Debug for SecretBytes<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretBytes(<redacted>)")
    }
}

/// Wipes `bytes` with the dependency's wipe.
// reason: kept out of line so the wipe does not unroll into one store per byte at every caller;
// the Cortex-M33 `keys` signing closure measured 48,952 bytes of .text with this one loop and
// 56,974 without.
#[inline(never)]
pub fn bytes(bytes: &mut [u8]) {
    bytes.zeroize();
}

/// Wipes 32-bit `words` through one shared out-of-line loop.
// reason: barrier keeping fixed-array `Zeroize` impls from unrolling per-word volatile stores at
// every call site.
#[inline(never)]
pub(crate) fn u32s(words: &mut [u32]) {
    words.zeroize();
}

/// Wipes 64-bit `words` through one shared out-of-line loop.
// reason: barrier keeping fixed-array `Zeroize` impls from unrolling per-word volatile stores at
// every call site.
#[inline(never)]
pub(crate) fn u64s(words: &mut [u64]) {
    words.zeroize();
}

/// Wipes signed 32-bit `words` through one shared out-of-line loop.
// reason: barrier keeping fixed-array `Zeroize` impls from unrolling per-word volatile stores at
// every call site.
#[inline(never)]
pub(crate) fn i32s(words: &mut [i32]) {
    words.zeroize();
}

/// Wipes signed 64-bit `words` through one shared out-of-line loop.
// reason: barrier keeping fixed-array `Zeroize` impls from unrolling per-word volatile stores at
// every call site.
#[inline(never)]
pub(crate) fn i64s(words: &mut [i64]) {
    words.zeroize();
}
