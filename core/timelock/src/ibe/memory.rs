//! The working memory of timelock encryption and decryption, lent phase by phase.
//!
//! The C interface lends one union-sized buffer that overlaps the scratch of all phases.
//! The traits lend the scratch of one phase at a time, so that an implementation may
//! hold every phase in the same bytes; the safe [`crate::ibe::Scratch`] and
//! [`crate::ibe::DecryptScratch`] overlap phases through `PhaseScratch`.

use bittensor_crypto::wipe::SecretBytes;
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::bls12_381::field::FrReductionScratch;
use crate::bls12_381::fp2::Fp2;
use crate::bls12_381::group::g2;
use crate::bls12_381::jacobian::ScalarScratch;
use crate::bls12_381::pairing;
use crate::{aes_gcm, cast, ibe};

/// Alignment of every overlapped timelock scratch buffer.
pub const SCRATCH_ALIGNMENT: usize = align_of::<u64>();

/// The larger of two lengths.
const fn max_len(left: usize, right: usize) -> usize {
    if left > right { left } else { right }
}

/// Rounds `len` up to a multiple of the power-of-two `align`.
const fn align_up(len: usize, align: usize) -> usize {
    let mask = align.saturating_sub(1);
    len.saturating_add(mask) & !mask
}

/// Bytes of the overlapped phase union: the largest phase scratch rounded up to
/// [`SCRATCH_ALIGNMENT`].
pub const PHASE_BYTES: usize = align_up(
    max_len(
        max_len(size_of::<pairing::SecretScratch>(), size_of::<ScalarScratch<Fp2>>()),
        max_len(size_of::<FrReductionScratch>(), size_of::<aes_gcm::Scratch>()),
    ),
    SCRATCH_ALIGNMENT,
);

/// Bytes of the projective U and encoded header union beside the phases, rounded up to
/// [`SCRATCH_ALIGNMENT`].
pub const HEADER_BYTES: usize =
    align_up(max_len(size_of::<g2::Projective>(), size_of::<EncodedHeader>()), SCRATCH_ALIGNMENT);

/// Bytes of the overlapped scratch for encryption.
pub const ENCRYPT_SCRATCH_BYTES: usize = PHASE_BYTES + HEADER_BYTES;

/// Bytes of the overlapped scratch for decryption.
pub const DECRYPT_SCRATCH_BYTES: usize = PHASE_BYTES;

/// Bytes of the overlapped scratch for pulse verification.
pub const PULSE_SCRATCH_BYTES: usize = PHASE_BYTES;

const _: () = assert!(
    size_of::<pairing::SecretScratch>() <= PHASE_BYTES
        && size_of::<ScalarScratch<Fp2>>() <= PHASE_BYTES
        && size_of::<FrReductionScratch>() <= PHASE_BYTES
        && size_of::<aes_gcm::Scratch>() <= PHASE_BYTES
        && size_of::<g2::Projective>() <= HEADER_BYTES
        && size_of::<EncodedHeader>() <= HEADER_BYTES
        && align_of::<pairing::SecretScratch>() <= SCRATCH_ALIGNMENT
        && align_of::<ScalarScratch<Fp2>>() <= SCRATCH_ALIGNMENT
        && align_of::<FrReductionScratch>() <= SCRATCH_ALIGNMENT
        && align_of::<aes_gcm::Scratch>() <= SCRATCH_ALIGNMENT
        && align_of::<g2::Projective>() <= SCRATCH_ALIGNMENT
        && align_of::<EncodedHeader>() <= SCRATCH_ALIGNMENT
        && PHASE_BYTES.is_multiple_of(SCRATCH_ALIGNMENT)
        && PHASE_BYTES.is_multiple_of(size_of::<u64>())
        && HEADER_BYTES.is_multiple_of(size_of::<u64>()),
    "every phase fits timelock scratch at SCRATCH_ALIGNMENT"
);

/// The working memory of [`crate::ibe::decrypt`].
///
/// Each method lends the scratch of one phase. No phase reads what another phase left, so an
/// implementation may lend every phase from the same bytes. Every type a method lends holds only
/// integers and arrays of integers, so any initialized bytes of its size are a value of it.
pub trait DecryptMemory: Zeroize {
    /// The scratch of a scalar multiplication in G2.
    fn scalar(&mut self) -> &mut ScalarScratch<Fp2>;
    /// The scratch of a pairing.
    fn pairing(&mut self) -> &mut pairing::SecretScratch;
    /// The scratch of AES-GCM.
    fn aes_gcm(&mut self) -> &mut aes_gcm::Scratch;
}

/// The working memory of [`crate::ibe::encrypt`].
///
/// It holds the phases of [`DecryptMemory`] and the reduction of the scalar, and beside them the
/// header, which holds U in projective coordinates until U is encoded and then the encoded U, V
/// and W. The header may share its bytes between the projective U and the encoding, and none of them
/// with a phase. Every type a method lends holds only integers and arrays of integers.
pub trait EncryptMemory: DecryptMemory {
    /// The scratch of a reduction of a scalar.
    fn reduction(&mut self) -> &mut FrReductionScratch;
    /// The scratch of a scalar multiplication in G2 and the projective U beside it.
    fn scalar_and_projective(&mut self) -> (&mut ScalarScratch<Fp2>, &mut g2::Projective);
    /// The encoded U, V and W.
    fn encoded(&mut self) -> &mut EncodedHeader;
}

/// U, V and W as the ciphertext encodes them.
#[clippy::has_significant_drop]
#[derive(Debug)]
#[expect(clippy::min_ident_chars, reason = "u, v and w are the names of FullIdent")]
pub struct EncodedHeader {
    /// The compressed point U.
    u: [u8; g2::COMPRESSED_BYTES],
    /// sigma masked with H2 of the pairing.
    v: SecretBytes<{ ibe::MASK_BYTES }>,
    /// The AES key masked with H4 of sigma.
    w: SecretBytes<{ ibe::MASK_BYTES }>,
}

// laws: unverified -- derived Debug formats inner unverified phase scratch variants
/// The mutually exclusive working memory of the timelock phases, overlapped in one enum so Rust
/// callers pay only for the largest phase instead of the sum of all four.
#[derive(Debug)]
pub(crate) enum PhaseScratch {
    /// The scratch of a reduction of a scalar.
    Reduction(FrReductionScratch),
    /// The scratch of a scalar multiplication in G2.
    Scalar(ScalarScratch<Fp2>),
    /// The scratch of a pairing.
    Pairing(pairing::SecretScratch),
    /// The scratch of AES-GCM.
    AesGcm(aes_gcm::Scratch),
}

impl EncodedHeader {
    /// A header of zeros.
    pub const ZERO: Self =
        Self { u: [0; g2::COMPRESSED_BYTES], v: SecretBytes::ZERO, w: SecretBytes::ZERO };

    /// Writes U, V and W with their prefixes, and the prefixes of the body and of the combined
    /// ciphertext and tag of a message of `plaintext_len` bytes.
    pub(crate) fn write_prefix(&self, plaintext_len: usize, prefix: &mut [u8; ibe::PREFIX_BYTES]) {
        let body_len = cast::widen_usize_to_u64(plaintext_len)
            .wrapping_add(cast::widen_usize_to_u64(ibe::BODY_FIXED_BYTES));
        let combined_len = cast::widen_usize_to_u64(plaintext_len)
            .wrapping_add(cast::widen_usize_to_u64(aes_gcm::TAG_BYTES));
        let mask_len = cast::widen_usize_to_u64(ibe::MASK_BYTES).to_le_bytes();
        let body_len_bytes = body_len.to_le_bytes();
        let combined_len_bytes = combined_len.to_le_bytes();
        let masks = self.u.iter().chain(&mask_len).chain(self.v.expose_secret()).chain(&mask_len);
        let fields =
            masks.chain(self.w.expose_secret()).chain(&body_len_bytes).chain(&combined_len_bytes);
        // reason: the fields are exactly the prefix, as its length is defined.
        for (byte, source) in prefix.iter_mut().zip(fields) {
            *byte = *source;
        }
    }

    /// Writes the encoded U.
    pub(crate) const fn put_u(&mut self, encoded: &[u8; g2::COMPRESSED_BYTES]) {
        self.u = *encoded;
    }

    /// Writes V, sigma masked with `v_mask`, and W, the AES key masked with `w_mask`.
    pub(crate) fn mask(
        &mut self,
        sigma: &[u8; ibe::MASK_BYTES],
        v_mask: &[u8; ibe::MASK_BYTES],
        aes_key: &[u8; ibe::MASK_BYTES],
        w_mask: &[u8; ibe::MASK_BYTES],
    ) {
        ibe::xor32(sigma, v_mask, self.v.expose_secret_mut());
        ibe::xor32(aes_key, w_mask, self.w.expose_secret_mut());
    }
}

impl Zeroize for EncodedHeader {
    // laws: unverified -- wipes encoded header secrets through foreign zeroize crate
    fn zeroize(&mut self) {
        self.u.zeroize();
        self.v.zeroize();
        self.w.zeroize();
    }
}

impl Drop for EncodedHeader {
    // laws: unverified -- wipes encoded header secrets on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for EncodedHeader {}

impl PhaseScratch {
    /// Scratch of zeros.
    pub(crate) const EMPTY: Self = Self::Reduction(FrReductionScratch::ZERO);

    /// The scratch of a reduction of a scalar.
    pub(crate) fn reduction(&mut self) -> &mut FrReductionScratch {
        if !matches!(self, Self::Reduction(_)) {
            self.zeroize();
            *self = Self::Reduction(FrReductionScratch::ZERO);
        }
        // Bound: `*self` is `Self::Reduction`, so the first iteration always returns.
        loop {
            if let Self::Reduction(scratch) = self {
                return scratch;
            }
        }
    }
}

impl Zeroize for PhaseScratch {
    // laws: unverified -- wipes active phase scratch through foreign zeroize crate
    fn zeroize(&mut self) {
        match self {
            Self::Reduction(scratch) => scratch.zeroize(),
            Self::Scalar(scratch) => scratch.zeroize(),
            Self::Pairing(scratch) => scratch.zeroize(),
            Self::AesGcm(scratch) => scratch.zeroize(),
        }
    }
}

impl DecryptMemory for PhaseScratch {
    // laws: unverified -- switches phase scratch by zeroizing previous variant
    fn scalar(&mut self) -> &mut ScalarScratch<Fp2> {
        if !matches!(self, Self::Scalar(_)) {
            self.zeroize();
            *self = Self::Scalar(ScalarScratch::ZERO);
        }
        // Bound: `*self` is `Self::Scalar`, so the first iteration always returns.
        loop {
            if let Self::Scalar(scratch) = self {
                return scratch;
            }
        }
    }

    // laws: unverified -- switches phase scratch by zeroizing previous variant
    fn pairing(&mut self) -> &mut pairing::SecretScratch {
        if !matches!(self, Self::Pairing(_)) {
            self.zeroize();
            *self = Self::Pairing(pairing::SecretScratch::ZERO);
        }
        // Bound: `*self` is `Self::Pairing`, so the first iteration always returns.
        loop {
            if let Self::Pairing(scratch) = self {
                return scratch;
            }
        }
    }

    // laws: unverified -- switches phase scratch by zeroizing previous variant
    fn aes_gcm(&mut self) -> &mut aes_gcm::Scratch {
        if !matches!(self, Self::AesGcm(_)) {
            self.zeroize();
            *self = Self::AesGcm(aes_gcm::Scratch::EMPTY);
        }
        // Bound: `*self` is `Self::AesGcm`, so the first iteration always returns.
        loop {
            if let Self::AesGcm(scratch) = self {
                return scratch;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scratch_sizes_match_reduced_phase_footprint() {
        assert_eq!(size_of::<pairing::SecretScratch>(), 5_264);
        assert_eq!(size_of::<ScalarScratch<Fp2>>(), 5_200);
        assert_eq!(PHASE_BYTES, 5_264);
        assert_eq!(ENCRYPT_SCRATCH_BYTES, 5_552);
        assert_eq!(DECRYPT_SCRATCH_BYTES, 5_264);
        assert_eq!(PULSE_SCRATCH_BYTES, 5_264);
    }
}
