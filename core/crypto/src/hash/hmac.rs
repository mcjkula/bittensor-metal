//! HMAC of RFC 2104 over SHA-256, SHA-384, and SHA-512.

use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, Zeroizing};

use crate::hash::sha2::{self, Sha256, Sha384, Sha512};

/// The byte that masks each key byte for the inner hash.
const INNER_PAD: u8 = 0x36;

/// The byte that masks each key byte for the outer hash.
const OUTER_PAD: u8 = 0x5C;

/// HMAC-SHA-256.
pub type HmacSha256 = Hmac<Sha256>;

/// HMAC-SHA-384.
pub type HmacSha384 = Hmac<Sha384>;

/// HMAC-SHA-512.
pub type HmacSha512 = Hmac<Sha512>;

/// A hash that HMAC is defined over: one that absorbs whole blocks and has a fixed digest.
///
/// The methods run without changing the timing mode: their callers in this crate hold
/// [`DataIndependentTiming`] already.
pub trait BlockHash: Zeroize + Sized {
    /// One input block, all zero in [`BlockHash::ZERO_BLOCK`].
    type Block: AsRef<[u8]> + AsMut<[u8]> + Zeroize;
    /// The digest, all zero in [`BlockHash::ZERO_DIGEST`].
    type Digest: AsRef<[u8]> + AsMut<[u8]> + Zeroize;

    /// The hash of no input yet.
    const EMPTY: Self;
    /// A block of zero bytes.
    const ZERO_BLOCK: Self::Block;
    /// A digest of zero bytes.
    const ZERO_DIGEST: Self::Digest;

    /// Absorbs `input`.
    fn absorb(&mut self, input: &[u8]);

    /// Writes the digest and wipes the state.
    fn finish(&mut self, output: &mut Self::Digest);

    /// Copies the state of `source` into this one, in place.
    fn assign(&mut self, source: &Self);
}

/// The keyed HMAC state of a message being authenticated; `finalize` wipes it.
pub struct Hmac<H> {
    /// The outer hash, which has absorbed the key masked with the outer pad.
    outer: H,
    /// The inner hash, which has absorbed the key masked with the inner pad and the message.
    inner: H,
}

impl BlockHash for Sha256 {
    type Block = [u8; sha2::SHA256_BLOCK_BYTES];
    type Digest = [u8; sha2::SHA256_DIGEST_BYTES];

    const EMPTY: Self = Self::EMPTY;
    const ZERO_BLOCK: Self::Block = [0; sha2::SHA256_BLOCK_BYTES];
    const ZERO_DIGEST: Self::Digest = [0; sha2::SHA256_DIGEST_BYTES];

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn absorb(&mut self, input: &[u8]) {
        self.update_in_timing(input);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn finish(&mut self, output: &mut Self::Digest) {
        self.finalize_in_timing(output);
    }

    fn assign(&mut self, source: &Self) {
        self.assign_state(source);
    }
}

impl BlockHash for Sha384 {
    type Block = [u8; sha2::SHA384_BLOCK_BYTES];
    type Digest = [u8; sha2::SHA384_DIGEST_BYTES];

    const EMPTY: Self = Self::EMPTY;
    const ZERO_BLOCK: Self::Block = [0; sha2::SHA384_BLOCK_BYTES];
    const ZERO_DIGEST: Self::Digest = [0; sha2::SHA384_DIGEST_BYTES];

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn absorb(&mut self, input: &[u8]) {
        self.update_in_timing(input);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn finish(&mut self, output: &mut Self::Digest) {
        self.finalize_in_timing(output);
    }

    fn assign(&mut self, source: &Self) {
        self.assign_state(source);
    }
}

impl BlockHash for Sha512 {
    type Block = [u8; sha2::SHA512_BLOCK_BYTES];
    type Digest = [u8; sha2::SHA512_DIGEST_BYTES];

    const EMPTY: Self = Self::EMPTY;
    const ZERO_BLOCK: Self::Block = [0; sha2::SHA512_BLOCK_BYTES];
    const ZERO_DIGEST: Self::Digest = [0; sha2::SHA512_DIGEST_BYTES];

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn absorb(&mut self, input: &[u8]) {
        self.update_in_timing(input);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn finish(&mut self, output: &mut Self::Digest) {
        self.finalize_in_timing(output);
    }

    fn assign(&mut self, source: &Self) {
        self.assign_state(source);
    }
}

impl<H: BlockHash> Hmac<H> {
    // laws: unverified -- generic callback or type parameter outside SMT subset
    /// Keys a state with `key`, which is not kept borrowed, and lends it to `use_state`; the
    /// state is wiped when `use_state` returns.
    ///
    /// The state is keyed where it lives and only lent, so no copy of it is left behind
    /// (SECRET-4).
    pub fn with_key<R, F: FnOnce(&mut Self) -> R>(key: &[u8], use_state: F) -> R {
        let mut keyed = Zeroizing::new(Self::unkeyed());
        keyed.key(key);
        use_state(&mut keyed)
    }

    /// Writes the tag of `input` under `key`.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- generic callback or type parameter outside SMT subset
    #[inline(never)]
    pub fn mac(input: &[u8], key: &[u8], output: &mut H::Digest) {
        let _timing_guard = DataIndependentTiming::enable();
        Self::mac_in_timing(input, key, output);
    }

    /// [`Hmac::mac`] for a caller that already holds the timing mode.
    pub(crate) fn mac_in_timing(input: &[u8], key: &[u8], output: &mut H::Digest) {
        let mut keyed = Self::unkeyed();
        keyed.key_in_timing(key);
        keyed.update_in_timing(input);
        keyed.finalize_in_timing(output);
    }

    /// Keys a state with `key`, lets `feed` run against it and `output`, writes the final tag to
    /// `output`, and wipes the state through [`Hmac::finalize_in_timing`] without a second wipe.
    pub(crate) fn mac_with_in_timing<F: FnOnce(&mut Self, &mut H::Digest)>(
        key: &[u8],
        feed: F,
        output: &mut H::Digest,
    ) {
        let mut keyed = Self::unkeyed();
        keyed.key_in_timing(key);
        feed(&mut keyed, output);
        keyed.finalize_in_timing(output);
    }

    /// [`Hmac::with_key`] for a caller that already holds the timing mode.
    // reason: keeps sequential `Hmac` states disjoint on stack frames such as `rfc6979::Generator::init`,
    // saving 360 B peak stack on Cortex-M33.
    #[inline(never)]
    pub(crate) fn with_key_in_timing<R, F: FnOnce(&mut Self) -> R>(key: &[u8], use_state: F) -> R {
        let mut keyed = Zeroizing::new(Self::unkeyed());
        keyed.key_in_timing(key);
        use_state(&mut keyed)
    }

    /// Lends a copy of this keyed state to `use_copy`, which consumes it; the copy is wiped when
    /// `use_copy` returns. A second message under one key needs no second keying.
    pub(crate) fn with_copy<R, F: FnOnce(&mut Self) -> R>(&self, use_copy: F) -> R {
        let mut copy = Zeroizing::new(Self::unkeyed());
        copy.outer.assign(&self.outer);
        copy.inner.assign(&self.inner);
        use_copy(&mut copy)
    }

    /// Copies this keyed state, lets `feed` run against the copy and `output`, writes the tag to
    /// `output`, and wipes the copy through [`Hmac::finalize_in_timing`] without a second wipe.
    pub(crate) fn mac_copy_in_timing<F: FnOnce(&mut Self, &mut H::Digest)>(
        &self,
        feed: F,
        output: &mut H::Digest,
    ) {
        let mut copy = Self::unkeyed();
        copy.outer.assign(&self.outer);
        copy.inner.assign(&self.inner);
        feed(&mut copy, output);
        copy.finalize_in_timing(output);
    }

    /// Absorbs `input`; nothing of it is kept borrowed.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- generic callback or type parameter outside SMT subset
    #[inline(never)]
    pub fn update(&mut self, input: &[u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.update_in_timing(input);
    }

    /// [`Hmac::update`] for a caller that holds the timing mode.
    pub(crate) fn update_in_timing(&mut self, input: &[u8]) {
        self.inner.absorb(input);
    }

    /// Writes the tag and wipes the state.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- generic callback or type parameter outside SMT subset
    #[inline(never)]
    pub fn finalize(&mut self, output: &mut H::Digest) {
        let _timing_guard = DataIndependentTiming::enable();
        self.finalize_in_timing(output);
    }

    /// [`Hmac::finalize`] for a caller that holds the timing mode.
    pub(crate) fn finalize_in_timing(&mut self, output: &mut H::Digest) {
        let mut inner_digest = Zeroizing::new(H::ZERO_DIGEST);
        self.inner.finish(&mut inner_digest);
        self.outer.absorb(inner_digest.as_ref());
        self.outer.finish(output);
    }

    /// Constructs an unkeyed state.
    const fn unkeyed() -> Self {
        Self { outer: H::EMPTY, inner: H::EMPTY }
    }

    /// Keys an unkeyed state with `key` in place.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    #[inline(never)]
    fn key(&mut self, key: &[u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.key_in_timing(key);
    }

    /// Keys an unkeyed state in place, for a caller that holds the timing mode.
    fn key_in_timing(&mut self, key: &[u8]) {
        // One wiped block holds the key, then the inner pad, then the outer pad.
        let mut key_block = Zeroizing::new(H::ZERO_BLOCK);
        let block_len = key_block.as_ref().len();
        if key.len() > block_len {
            hash_key::<H>(key, key_block.as_mut());
        } else {
            // reason: the key is at most one block here, so the key bounds the copy.
            for (slot, byte) in key_block.as_mut().iter_mut().zip(key) {
                *slot = *byte;
            }
        }
        xor_pad(INNER_PAD, key_block.as_mut());
        self.inner.absorb(key_block.as_ref());
        xor_pad(INNER_PAD ^ OUTER_PAD, key_block.as_mut());
        self.outer.absorb(key_block.as_ref());
    }
}

impl<H: Zeroize> Zeroize for Hmac<H> {
    // laws: unverified -- generic callback or type parameter outside SMT subset
    fn zeroize(&mut self) {
        self.inner.zeroize();
        self.outer.zeroize();
    }
}

impl<H> fmt::Debug for Hmac<H> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Hmac(<redacted>)")
    }
}

/// Writes the digest of the long `key` to the front of `key_block`, as RFC 2104 keys with it.
// reason: out of line, so that the hash state of a long key is no part of the keying frame that
// every short key runs through: on Cortex-M33 the KAT's mnemonic seed takes 1,200 bytes of stack
// with it and 1,480 without.
#[inline(never)]
fn hash_key<H: BlockHash>(key: &[u8], key_block: &mut [u8]) {
    let mut digest = Zeroizing::new(H::ZERO_DIGEST);
    let mut hashed = H::EMPTY;
    hashed.absorb(key);
    hashed.finish(&mut digest);
    // reason: a digest is shorter than a block, so the digest bounds the copy.
    for (slot, byte) in key_block.iter_mut().zip(digest.as_ref()) {
        *slot = *byte;
    }
}

/// XORs every byte of `block` with `pad`.
// reason: one loop for both pads of every hash: inlined, it unrolled at each site and the
// Cortex-M33 KAT link took 1,984 more bytes of code.
#[inline(never)]
fn xor_pad(pad: u8, block: &mut [u8]) {
    for byte in block {
        *byte ^= pad;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finalize_wipes_both_hashes() {
        let mut state = HmacSha512 { outer: Sha512::EMPTY, inner: Sha512::EMPTY };
        state.key(b"key");
        state.update(b"secret");
        let mut tag = [0; sha2::SHA512_DIGEST_BYTES];
        state.finalize(&mut tag);
        assert_eq!(*state.inner.chaining_value(), [0; 8]);
        assert_eq!(*state.outer.chaining_value(), [0; 8]);
    }

    #[test]
    fn zeroize_wipes_a_keyed_state() {
        let mut state = HmacSha512 { outer: Sha512::EMPTY, inner: Sha512::EMPTY };
        state.key(&[0xAA; sha2::SHA512_BLOCK_BYTES + 1]);
        state.update(&[0x37; sha2::SHA512_DIGEST_BYTES + 3]);
        state.zeroize();
        assert_eq!(*state.inner.chaining_value(), [0; 8]);
        assert_eq!(*state.outer.chaining_value(), [0; 8]);
    }

    #[test]
    fn hmac_sha384_matches_rfc_4231_test_cases() {
        let mut tag = [0; sha2::SHA384_DIGEST_BYTES];
        HmacSha384::mac(b"Hi There", &[0x0B; 20], &mut tag);
        assert_eq!(
            tag,
            [
                0xAF, 0xD0, 0x39, 0x44, 0xD8, 0x48, 0x95, 0x62, 0x6B, 0x08, 0x25, 0xF4, 0xAB, 0x46,
                0x90, 0x7F, 0x15, 0xF9, 0xDA, 0xDB, 0xE4, 0x10, 0x1E, 0xC6, 0x82, 0xAA, 0x03, 0x4C,
                0x7C, 0xEB, 0xC5, 0x9C, 0xFA, 0xEA, 0x9E, 0xA9, 0x07, 0x6E, 0xDE, 0x7F, 0x4A, 0xF1,
                0x52, 0xE8, 0xB2, 0xFA, 0x9C, 0xB6,
            ]
        );
        HmacSha384::mac(b"what do ya want for nothing?", b"Jefe", &mut tag);
        assert_eq!(
            tag,
            [
                0xAF, 0x45, 0xD2, 0xE3, 0x76, 0x48, 0x40, 0x31, 0x61, 0x7F, 0x78, 0xD2, 0xB5, 0x8A,
                0x6B, 0x1B, 0x9C, 0x7E, 0xF4, 0x64, 0xF5, 0xA0, 0x1B, 0x47, 0xE4, 0x2E, 0xC3, 0x73,
                0x63, 0x22, 0x44, 0x5E, 0x8E, 0x22, 0x40, 0xCA, 0x5E, 0x69, 0xE2, 0xC7, 0x8B, 0x32,
                0x39, 0xEC, 0xFA, 0xB2, 0x16, 0x49,
            ]
        );
    }
}
