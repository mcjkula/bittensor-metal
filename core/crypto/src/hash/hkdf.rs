//! HKDF of RFC 5869 over HMAC-SHA-256 and HMAC-SHA-512.

use core::error::Error;
use core::{fmt, mem};

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::hash::hmac::{BlockHash, Hmac};
use crate::hash::sha2::{self, Sha256, Sha512};

/// Maximum number of output blocks RFC 5869 section 2.3 permits: 255.
pub const MAX_BLOCKS: usize = 255;

/// Maximum output bytes of [`HkdfSha256`]: `255 * 32`.
pub const SHA256_MAX_OUTPUT_BYTES: usize = MAX_BLOCKS * sha2::SHA256_DIGEST_BYTES;

/// Maximum output bytes of [`HkdfSha512`]: `255 * 64`.
pub const SHA512_MAX_OUTPUT_BYTES: usize = MAX_BLOCKS * sha2::SHA512_DIGEST_BYTES;

/// Words of stack below [`Hkdf::expand`] and [`Hkdf::derive`]'s frame cleared after derivation.
const EXPAND_STACK_WORDS: usize = 368;

/// HKDF-SHA-256 of RFC 5869.
pub type HkdfSha256 = Hkdf<Sha256>;

/// HKDF-SHA-512 of RFC 5869.
pub type HkdfSha512 = Hkdf<Sha512>;

/// Reasons [`Hkdf::expand`] or [`Hkdf::derive`] writes no output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HkdfError {
    /// The requested output length exceeds `255 * HashLen`; nothing is written.
    OutputTooLong,
}

impl fmt::Display for HkdfError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::OutputTooLong => f.write_str("HKDF output length exceeds 255 hash blocks"),
        }
    }
}

impl Error for HkdfError {}

/// An extracted RFC 5869 pseudorandom key (PRK) over `H`.
///
/// The key bytes are wiped on drop. The type is neither `Clone` nor `PartialEq`, and its `Debug`
/// output holds no byte of the key.
#[clippy::has_significant_drop]
pub struct Hkdf<H: BlockHash> {
    /// The extracted pseudorandom key.
    prk: H::Digest,
}

impl<H: BlockHash> Hkdf<H> {
    /// A zeroed PRK carrier, to be overwritten in place with [`Hkdf::extract_into`].
    pub const ZERO: Self = Self { prk: H::ZERO_DIGEST };

    /// Runs RFC 5869 `HKDF-Extract(salt, ikm)` and returns the PRK carrier.
    ///
    /// An empty `salt` is treated as `HashLen` zero bytes, per RFC 5869 section 2.2.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- generic callback or type parameter outside SMT subset
    #[inline(never)]
    #[must_use]
    pub fn extract(salt: &[u8], ikm: &[u8]) -> Self {
        let mut hkdf = Self::ZERO;
        hkdf.extract_into(salt, ikm);
        hkdf
    }

    // laws: unverified -- generic callback or type parameter outside SMT subset
    /// Constructs a carrier from an already extracted pseudorandom key `prk`.
    #[must_use]
    pub fn from_prk(prk: &H::Digest) -> Self {
        let mut hkdf = Self::ZERO;
        // reason: both arrays are `H::Digest` and therefore hold the same number of bytes.
        for (slot, byte) in hkdf.prk.as_mut().iter_mut().zip(prk.as_ref()) {
            *slot = *byte;
        }
        hkdf
    }

    /// Runs one-shot RFC 5869 `HKDF-Extract` followed by `HKDF-Expand` under one timing guard.
    ///
    /// Returns [`HkdfError::OutputTooLong`] without writing `output` when
    /// `output.len() > 255 * HashLen`.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- generic callback or type parameter outside SMT subset
    #[inline(never)]
    pub fn derive(
        salt: &[u8],
        ikm: &[u8],
        info: &[u8],
        output: &mut [u8],
    ) -> Result<(), HkdfError> {
        let hash_len = H::ZERO_DIGEST.as_ref().len();
        // reason: `MAX_BLOCKS` (255) times a hash digest length (at most 64) never overflows.
        if output.len() > MAX_BLOCKS.saturating_mul(hash_len) {
            return Err(HkdfError::OutputTooLong);
        }
        let _timing_guard = DataIndependentTiming::enable();
        {
            let mut prk = Zeroizing::new(H::ZERO_DIGEST);
            Hmac::<H>::mac_in_timing(ikm, salt, &mut prk);
            expand_in_timing::<H>(&prk, info, output);
        }
        bittensor_timing::wipe_stack::<EXPAND_STACK_WORDS>();
        Ok(())
    }

    // laws: unverified -- generic callback or type parameter outside SMT subset
    /// Exposes the extracted pseudorandom key to the one operation that needs its bytes.
    #[must_use]
    pub const fn expose_secret(&self) -> &H::Digest {
        &self.prk
    }

    /// Runs RFC 5869 `HKDF-Expand(self, info, output.len())`, writing OKM into `output`.
    ///
    /// Returns [`HkdfError::OutputTooLong`] without writing `output` when
    /// `output.len() > 255 * HashLen`.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- generic callback or type parameter outside SMT subset
    #[inline(never)]
    pub fn expand(&self, info: &[u8], output: &mut [u8]) -> Result<(), HkdfError> {
        let hash_len = self.prk.as_ref().len();
        // reason: `MAX_BLOCKS` (255) times a hash digest length (at most 64) never overflows.
        if output.len() > MAX_BLOCKS.saturating_mul(hash_len) {
            return Err(HkdfError::OutputTooLong);
        }
        let _timing_guard = DataIndependentTiming::enable();
        expand_in_timing::<H>(&self.prk, info, output);
        bittensor_timing::wipe_stack::<EXPAND_STACK_WORDS>();
        Ok(())
    }

    /// Runs RFC 5869 `HKDF-Extract(salt, ikm)` in place into `self`.
    ///
    /// An empty `salt` is treated as `HashLen` zero bytes, per RFC 5869 section 2.2.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- generic callback or type parameter outside SMT subset
    #[inline(never)]
    pub fn extract_into(&mut self, salt: &[u8], ikm: &[u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        Hmac::<H>::mac_in_timing(ikm, salt, &mut self.prk);
        bittensor_timing::wipe_stack::<EXPAND_STACK_WORDS>();
    }
}

impl<H: BlockHash> Zeroize for Hkdf<H> {
    // laws: unverified -- generic callback or type parameter outside SMT subset
    fn zeroize(&mut self) {
        self.prk.zeroize();
    }
}

impl<H: BlockHash> Drop for Hkdf<H> {
    // laws: unverified -- generic callback or type parameter outside SMT subset
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl<H: BlockHash> ZeroizeOnDrop for Hkdf<H> {}

impl<H: BlockHash> fmt::Debug for Hkdf<H> {
    // laws: unverified -- generic callback or type parameter outside SMT subset
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Hkdf(<redacted>)")
    }
}

/// Feeds one RFC 5869 expansion block `T(counter)` into `mac`.
fn feed_expand_block<H: BlockHash>(
    mac: &mut Hmac<H>,
    counter: u8,
    info: &[u8],
    previous: &H::Digest,
) {
    if counter > 1 {
        mac.update_in_timing(previous.as_ref());
    }
    mac.update_in_timing(info);
    mac.update_in_timing(&[counter]);
}

/// Computes one non-final RFC 5869 expansion block `T(counter)` into `block` from a copy of
/// `keyed`.
// reason: out of line so the copy of `Hmac<H>` (432 bytes for SHA-512, 224 bytes for SHA-256)
// stays off the single-block expansion frame, where `keyed` is consumed in place.
#[inline(never)]
fn expand_copied_block<H: BlockHash>(
    keyed: &Hmac<H>,
    counter: u8,
    info: &[u8],
    block: &mut H::Digest,
) {
    keyed.mac_copy_in_timing(|mac, digest| feed_expand_block(mac, counter, info, digest), block);
}

/// Computes all expansion blocks before the final block, returning `(next_counter, final_slice)`.
fn expand_prefix_blocks<'remaining, H: BlockHash>(
    keyed: &Hmac<H>,
    info: &[u8],
    hash_len: usize,
    mut remaining: &'remaining mut [u8],
    block: &mut H::Digest,
) -> (u8, &'remaining mut [u8]) {
    let mut counter: u8 = 1;
    // Bound: `hash_len` is positive, so each pass advances `remaining` by `hash_len` bytes until
    // at most one block remains.
    while remaining.len() > hash_len {
        let Some((chunk, rest)) = mem::take(&mut remaining).split_at_mut_checked(hash_len) else {
            break;
        };
        expand_copied_block(keyed, counter, info, block);
        // reason: `chunk` holds `hash_len` bytes, matching `block`.
        for (slot, byte) in chunk.iter_mut().zip(block.as_ref()) {
            *slot = *byte;
        }
        // reason: callers cap output at 255 blocks, so `counter` stays within `1..=255`.
        counter = counter.saturating_add(1);
        remaining = rest;
    }
    (counter, remaining)
}

/// Expands `prk` and `info` into `output` (already checked against `255 * HashLen`) for a caller
/// holding the timing mode.
fn expand_in_timing<H: BlockHash>(prk: &H::Digest, info: &[u8], output: &mut [u8]) {
    let hash_len = prk.as_ref().len();
    if output.is_empty() || hash_len == 0 {
        return;
    }
    let mut block = Zeroizing::new(H::ZERO_DIGEST);
    let mut final_slice = output;
    Hmac::<H>::mac_with_in_timing(
        prk.as_ref(),
        |keyed, digest| {
            let (counter, tail) =
                expand_prefix_blocks(keyed, info, hash_len, mem::take(&mut final_slice), digest);
            final_slice = tail;
            feed_expand_block(keyed, counter, info, digest);
        },
        &mut block,
    );
    // reason: `final_slice` holds at most `hash_len` bytes, so it bounds the copy.
    for (slot, byte) in final_slice.iter_mut().zip(block.as_ref()) {
        *slot = *byte;
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::{format, vec};
    use core::{array, str};

    use super::*;
    use crate::sr25519::Keypair;

    fn hex<const N: usize>(text: &str) -> [u8; N] {
        let mut bytes = [0_u8; N];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        assert_eq!(pairs.len(), N);
        // reason: the length of the hex text is asserted to hold two digits per byte.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }

    #[test]
    fn rfc_5869_sha256_test_case_1() {
        let ikm = [0x0B_u8; 22];
        let salt: [u8; 13] = hex("000102030405060708090a0b0c");
        let info: [u8; 10] = hex("f0f1f2f3f4f5f6f7f8f9");
        let expected_prk: [u8; 32] =
            hex("077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5");
        let expected_okm: [u8; 42] = hex(
            "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865",
        );

        let hkdf = HkdfSha256::extract(&salt, &ikm);
        assert_eq!(*hkdf.expose_secret(), expected_prk);
        let mut okm = [0_u8; 42];
        assert_eq!(hkdf.expand(&info, &mut okm), Ok(()));
        assert_eq!(okm, expected_okm);
        drop(hkdf);

        let mut derived = [0_u8; 42];
        assert_eq!(HkdfSha256::derive(&salt, &ikm, &info, &mut derived), Ok(()));
        assert_eq!(derived, expected_okm);
    }

    #[test]
    fn rfc_5869_sha256_test_case_2() {
        let ikm: [u8; 80] = array::from_fn(|index| index.to_le_bytes()[0]);
        let salt: [u8; 80] = array::from_fn(|index| 0x60_u8.wrapping_add(index.to_le_bytes()[0]));
        let info: [u8; 80] = array::from_fn(|index| 0xB0_u8.wrapping_add(index.to_le_bytes()[0]));
        let expected_prk: [u8; 32] =
            hex("06a6b88c5853361a06104c9ceb35b45cef760014904671014a193f40c15fc244");
        let expected_okm: [u8; 82] =
            hex("b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c\
             59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71\
             cc30c58179ec3e87c14c01d5c1f3434f1d87");

        let hkdf = HkdfSha256::extract(&salt, &ikm);
        assert_eq!(*hkdf.expose_secret(), expected_prk);
        let mut okm = [0_u8; 82];
        assert_eq!(hkdf.expand(&info, &mut okm), Ok(()));
        assert_eq!(okm, expected_okm);
        drop(hkdf);

        let mut derived = [0_u8; 82];
        assert_eq!(HkdfSha256::derive(&salt, &ikm, &info, &mut derived), Ok(()));
        assert_eq!(derived, expected_okm);
    }

    #[test]
    fn rfc_5869_sha256_test_case_3() {
        let ikm = [0x0B_u8; 22];
        let expected_prk: [u8; 32] =
            hex("19ef24a32c717b167f33a91d6f648bdf96596776afdb6377ac434c1c293ccb04");
        let expected_okm: [u8; 42] = hex(
            "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8",
        );

        let mut hkdf = HkdfSha256::ZERO;
        hkdf.extract_into(&[], &ikm);
        assert_eq!(*hkdf.expose_secret(), expected_prk);
        let mut okm = [0_u8; 42];
        assert_eq!(hkdf.expand(&[], &mut okm), Ok(()));
        assert_eq!(okm, expected_okm);
        drop(hkdf);

        let mut derived = [0_u8; 42];
        assert_eq!(HkdfSha256::derive(&[], &ikm, &[], &mut derived), Ok(()));
        assert_eq!(derived, expected_okm);
    }

    #[test]
    fn upstream_hkdf_sha256_hashed_v1_derivation_vectors() {
        let salt = b"bittensor/hashed/v1/derive";
        let master_seed = [0x03_u8; 32];
        let cases: [(u64, &str); 2] = [
            (0, "4220dab7c75d2b0a2088639dc3d314d22f82493cfc86a0efa36e194bc5443612"),
            (872, "18885ee3441c25bd1c0ac0986959fcf33169ec2a6300e7a7a4572010463a7366"),
        ];

        for (generation, expected_pk_hex) in cases {
            let [b0, b1, b2, b3, b4, b5, b6, b7] = generation.to_le_bytes();
            let info = [1_u8, 1, b0, b1, b2, b3, b4, b5, b6, b7];
            let mut derived_seed = [0_u8; 32];
            assert_eq!(HkdfSha256::derive(salt, &master_seed, &info, &mut derived_seed), Ok(()));
            let mut keypair = Keypair::ZERO;
            keypair.expand(&derived_seed);
            assert_eq!(keypair.public_key().bytes, hex::<32>(expected_pk_hex));
            drop(keypair);
        }
    }

    #[test]
    fn upstream_hkdf_sha512_mldsa_derivation_vectors() {
        let salt = b"bittensor/ms/v2/derive";
        let ikm = [0x07_u8; 32];
        let cases: [(&str, &str); 3] = [
            (
                "0204000000000000000000",
                "ee5932d8d7f72ace8a35e6a7adaf0ddc3f247fb361e4a5002653af9fbc30675d",
            ),
            (
                "0204002900000000000000",
                "226f863895c02488668a98d3bddf3796368b9616de8cea8143c65a9ee92ca379",
            ),
            (
                "0205000000000000000000",
                "753832bab3583b97195c3878523e70d03a5695675a62c6527a004ef1957cb736",
            ),
        ];

        let hkdf = HkdfSha512::extract(salt, &ikm);
        for (info_hex, expected_hex) in cases {
            let info: [u8; 11] = hex(info_hex);
            let expected: [u8; 32] = hex(expected_hex);
            let mut expanded = [0_u8; 32];
            assert_eq!(hkdf.expand(&info, &mut expanded), Ok(()));
            assert_eq!(expanded, expected);
            let mut derived = [0_u8; 32];
            assert_eq!(HkdfSha512::derive(salt, &ikm, &info, &mut derived), Ok(()));
            assert_eq!(derived, expected);
        }
        drop(hkdf);
    }

    #[test]
    fn output_length_bounds_and_from_prk() {
        let hkdf_256 = HkdfSha256::extract(b"salt", b"ikm");
        let rebuilt = HkdfSha256::from_prk(hkdf_256.expose_secret());
        let mut from_extracted = [0_u8; 48];
        let mut from_rebuilt = [0_u8; 48];
        assert_eq!(hkdf_256.expand(b"info", &mut from_extracted), Ok(()));
        assert_eq!(rebuilt.expand(b"info", &mut from_rebuilt), Ok(()));
        assert_eq!(from_extracted, from_rebuilt);
        assert_eq!(hkdf_256.expand(b"info", &mut []), Ok(()));
        assert_eq!(HkdfSha256::derive(b"salt", b"ikm", b"info", &mut []), Ok(()));

        let mut max_256 = vec![0_u8; SHA256_MAX_OUTPUT_BYTES];
        assert_eq!(hkdf_256.expand(b"max", &mut max_256), Ok(()));
        let mut over_256 = vec![0xA5_u8; SHA256_MAX_OUTPUT_BYTES + 1];
        assert_eq!(hkdf_256.expand(b"over", &mut over_256), Err(HkdfError::OutputTooLong));
        assert!(over_256.iter().all(|byte| *byte == 0xA5));
        assert_eq!(
            HkdfSha256::derive(b"salt", b"ikm", b"over", &mut over_256),
            Err(HkdfError::OutputTooLong)
        );
        assert!(over_256.iter().all(|byte| *byte == 0xA5));
        drop(hkdf_256);
        drop(rebuilt);

        let hkdf_512 = HkdfSha512::extract(b"salt", b"ikm");
        let mut max_512 = vec![0_u8; SHA512_MAX_OUTPUT_BYTES];
        assert_eq!(hkdf_512.expand(b"max", &mut max_512), Ok(()));
        let mut over_512 = vec![0x5A_u8; SHA512_MAX_OUTPUT_BYTES + 1];
        assert_eq!(hkdf_512.expand(b"over", &mut over_512), Err(HkdfError::OutputTooLong));
        assert!(over_512.iter().all(|byte| *byte == 0x5A));
        assert_eq!(
            HkdfSha512::derive(b"salt", b"ikm", b"over", &mut over_512),
            Err(HkdfError::OutputTooLong)
        );
        assert!(over_512.iter().all(|byte| *byte == 0x5A));
        drop(hkdf_512);
    }

    #[test]
    fn zeroize_and_redacted_debug() {
        let mut hkdf = HkdfSha256::extract(b"salt", b"ikm");
        assert_eq!(format!("{hkdf:?}"), "Hkdf(<redacted>)");
        hkdf.zeroize();
        assert_eq!(*hkdf.expose_secret(), [0_u8; sha2::SHA256_DIGEST_BYTES]);
    }
}
