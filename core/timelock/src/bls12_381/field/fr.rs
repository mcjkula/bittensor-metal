//! The scalar field Fr: its arithmetic, its encodings and its reductions.

use core::cmp::Ordering;

use bittensor_timing::{Choice, DataIndependentTiming};
use zeroize::{Zeroize, Zeroizing};

use crate::bls12_381::field::montgomery::{self, Limbs};
use crate::bls12_381::field::{
    self, DecodeError, Fr, FrReductionScratch, FromLimbsError, InverseError, ReduceError, reduction,
};
use crate::wipe;

impl Fr {
    /// The multiplicative identity.
    pub const ONE: Self = Self { limbs: *montgomery::FR_MODULUS.one() };
    /// The additive identity.
    pub const ZERO: Self = Self { limbs: [0; field::FR_LIMBS] };

    // laws: unverified -- compares and multiplies multi-limb Fr via slice iterators
    /// Returns the element of the integer whose little-endian limbs are `limbs`.
    pub fn try_from_limbs(limbs: &[u64; field::FR_LIMBS]) -> Result<Self, FromLimbsError> {
        if montgomery::compare(limbs, montgomery::FR_MODULUS.limbs()) != Ordering::Less {
            return Err(FromLimbsError::NonCanonical);
        }
        Ok(Self {
            limbs: montgomery::mul(limbs, montgomery::FR_MODULUS.r2(), &montgomery::FR_MODULUS),
        })
    }

    // laws: unverified -- decodes little-endian Fr bytes via slice array conversion
    /// Returns the element whose canonical little-endian encoding is `bytes`.
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        let encoded: &[u8; field::FR_BYTES] = bytes.as_array().ok_or(DecodeError::InvalidLength)?;
        let mut limbs = [0_u64; field::FR_LIMBS];
        let (words, _) = encoded.as_chunks::<{ size_of::<u64>() }>();
        // reason: the encoding holds one little-endian word per limb, the lowest first.
        for (limb, word) in limbs.iter_mut().zip(words) {
            *limb = u64::from_le_bytes(*word);
        }
        Self::try_from_limbs(&limbs)
            .map_err(|FromLimbsError::NonCanonical| DecodeError::NonCanonical)
    }

    // laws: unverified -- reduces wide bytes using foreign zeroize and timing crates
    /// Returns the element of the big-endian integer `bytes`, reduced modulo r.
    pub fn reduce_be(bytes: &[u8]) -> Result<Self, ReduceError> {
        let mut scratch = Zeroizing::new(FrReductionScratch::ZERO);
        let mut output = Self::ZERO;
        Self::reduce_be_into(bytes, &mut scratch, &mut output)?;
        Ok(output)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the element of the secret big-endian integer `bytes`, reduced modulo r, into
    /// `output`. Nothing is written on failure.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    pub fn reduce_be_into(
        bytes: &[u8],
        scratch: &mut FrReductionScratch,
        output: &mut Self,
    ) -> Result<(), ReduceError> {
        if bytes.len() > reduction::MAX_WIDE_BYTES {
            return Err(ReduceError::TooLong);
        }
        let _timing_guard = DataIndependentTiming::enable();
        output.limbs = reduction::reduce_wide(bytes, &montgomery::FR_MODULUS, scratch);
        Ok(())
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the canonical encoding of the secret 32-byte big-endian integer `bytes`, reduced
    /// modulo r, into `output`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    pub fn reduce_be_to_bytes(
        bytes: &[u8; field::FR_BYTES],
        scratch: &mut FrReductionScratch,
        output: &mut [u8; field::FR_BYTES],
    ) {
        let _timing_guard = DataIndependentTiming::enable();
        let limbs = reduction::reduce_canonical_bytes(bytes, &montgomery::FR_MODULUS, scratch);
        *output = field::le_bytes(limbs);
    }

    /// Writes the canonical encoding of a secret 32-byte big-endian integer `bytes` reduced modulo
    /// r into `output` using only 32 bytes of working state on the stack (no 256-byte wide
    /// scratch).
    // reason: keeps H3 reduction stack to 32 bytes in `ibe::check_u` without changing
    // `DecryptMemory`.
    #[inline(never)]
    pub(crate) fn reduce_canonical_be(
        bytes: &[u8; field::FR_BYTES],
        output: &mut [u8; field::FR_BYTES],
    ) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut limbs = Zeroizing::new(Limbs::new([0_u64; field::FR_LIMBS]));
        let (chunks, _) = bytes.as_chunks::<{ size_of::<u64>() }>();
        // reason: 32 bytes hold four big-endian `u64` words, highest first.
        for (slot, chunk) in limbs.words_mut().iter_mut().zip(chunks.iter().rev()) {
            let mut word: u64 = 0;
            for &byte in chunk {
                word = (word << u8::BITS) | u64::from(bittensor_timing::opaque(byte));
            }
            *slot = word;
        }
        for _ in 0..montgomery::FR_MODULUS.canonical_reductions() {
            *limbs.words_mut() =
                montgomery::conditional_subtract(limbs.words(), &montgomery::FR_MODULUS);
        }
        *output = field::le_bytes(limbs.words());
    }

    // laws: unverified -- selects limbs using foreign bittensor_timing Choice
    /// Returns `selected` when `choice` is 1 and `other` when it is 0, with no branch.
    #[must_use]
    pub fn select(choice: Choice, selected: &Self, other: &Self) -> Self {
        Self { limbs: bittensor_timing::select(selected.limbs, other.limbs, choice) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the canonical little-endian encoding of the element.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn encode(&self) -> [u8; field::FR_BYTES] {
        let _timing_guard = DataIndependentTiming::enable();
        let canonical = Zeroizing::new(Limbs::new(montgomery::mul(
            &self.limbs,
            &field::FR_CANONICAL_ONE,
            &montgomery::FR_MODULUS,
        )));
        field::le_bytes(canonical.words())
    }

    // laws: unverified -- compares multi-limb Montgomery arrays via slice iterators
    /// Returns whether two elements are equal, after reading every limb of both.
    #[must_use]
    pub fn eql(&self, other: &Self) -> bool {
        montgomery::equal_flag(&self.limbs, &other.limbs) == 1
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns whether the element is zero.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn is_zero(&self) -> bool {
        let _timing_guard = DataIndependentTiming::enable();
        montgomery::zero_flag(&self.limbs) != 0
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self + other`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn add(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self { limbs: montgomery::add(&self.limbs, &other.limbs, &montgomery::FR_MODULUS) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self - other`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn sub(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self { limbs: montgomery::sub(&self.limbs, &other.limbs, &montgomery::FR_MODULUS) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `-self`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn neg(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        Self { limbs: montgomery::sub(&[0; field::FR_LIMBS], &self.limbs, &montgomery::FR_MODULUS) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `self * other`.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    #[must_use]
    pub fn mul(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        self.mul_in_timing(other)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the inverse of a public element.
    pub fn inverse(&self) -> Result<Self, InverseError> {
        if self.is_zero() {
            return Err(InverseError::NotInvertible);
        }
        Ok(self.pow_public(&field::FR_INVERSE_EXPONENT))
    }

    /// [`Fr::mul`] for a caller that holds the timing mode.
    fn mul_in_timing(&self, other: &Self) -> Self {
        Self { limbs: montgomery::mul(&self.limbs, &other.limbs, &montgomery::FR_MODULUS) }
    }

    /// Returns `self^exponent` for a public nonzero exponent, by squaring and multiplying from
    /// the top bit.
    // reason: kept out of line as a barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    #[inline(never)]
    fn pow_public(&self, exponent: &[u64; field::FR_LIMBS]) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut product = Zeroizing::new(Self::ONE);
        let mut started = false;
        for &word in exponent.iter().rev() {
            for shift in (0..u64::BITS).rev() {
                let bit = (word.wrapping_shr(shift) & 1) == 1;
                if !started && !bit {
                    continue;
                }
                if !started {
                    *product = *self;
                    started = true;
                    continue;
                }
                *product = product.mul_in_timing(&product);
                if bit {
                    *product = product.mul_in_timing(self);
                }
            }
        }
        *product
    }
}

impl Zeroize for Fr {
    // laws: unverified -- wipes Fr limbs through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::words(&mut self.limbs);
    }
}
