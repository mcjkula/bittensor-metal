//! The field of integers modulo p = 2^255 - 19.
//!
//! On 64-bit targets an element uses five 51-bit `u64` limbs; on 32-bit targets it uses ten
//! alternating 26-bit and 25-bit `u32` limbs (`radix 2^25.5`). Both layouts occupy 40 bytes.
//!
//! A [`FieldElement`] is loose: a limb may exceed its nominal radix within the bounds
//! that each operation states, and [`FieldElement::encode`] gives the one
//! canonical encoding. The methods of [`FieldElement`] hold the
//! data-independent timing mode while they run; the crate-private
//! `arithmetic` module holds the same operations for a caller that holds
//! the mode already.

use core::slice;

use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroize;

pub(crate) mod arithmetic;
pub(crate) mod limbs32;
pub(crate) mod limbs64;

/// Target-specific byte encoding and zero check for Curve25519 field limbs.
pub(crate) trait FieldCodec: Copy {
    /// Decodes the low 255 bits of `bytes` into limbs.
    fn from_bytes(bytes: &[u8; ENCODED_BYTES]) -> Self;

    /// Returns the canonical little-endian encoding of `self`.
    fn encode(&self) -> [u8; ENCODED_BYTES];

    /// Returns the canonical little-endian 256-bit value below `p` as four 64-bit words.
    fn to_canonical_words(&self) -> [u64; CANONICAL_WORDS];

    /// Constructs limbs from four little-endian 64-bit words below `p`.
    fn from_canonical_words(words: &[u64; CANONICAL_WORDS]) -> Self;

    /// Returns whether `self` represents zero modulo `p`.
    fn is_zero(&self) -> bool;
}

/// Target-specific constant-time selection and swap for Curve25519 field limbs.
pub(crate) trait FieldSelect: Copy {
    /// Opaque selection mask matching the limb word width.
    type Mask: Copy;

    /// Builds an all-ones or all-zeros opaque mask from `choice`.
    fn mask_of(&self, choice: bittensor_timing::Choice) -> Self::Mask;

    /// Replaces `target` by `self` under a precomputed opaque `mask`.
    fn conditional_assign_masked(&self, mask: Self::Mask, target: &mut Self);

    /// Conditionally swaps `self` and `right` when `choice` is 1.
    fn conditional_swap(&mut self, right: &mut Self, choice: bittensor_timing::Choice);
}

/// Target-specific linear operations for Curve25519 field limbs.
pub(crate) trait FieldLinear: Copy {
    /// Writes the limb-wise sum of `self` and `right` into `output`.
    fn add_into(&self, right: &Self, output: &mut Self);

    /// Writes `self - right` through a bias multiple of `p` and weak reduction into `output`.
    fn sub_into(&self, right: &Self, output: &mut Self);

    /// Returns `-self` against the subtraction bias.
    fn neg(&self) -> Self;

    /// Runs one weak carry pass over `self` in place so chained public additions stay bounded.
    fn weak_carry_in_place(&mut self);
}

/// Target-specific multiplicative operations for Curve25519 field limbs.
pub(crate) trait FieldProduct: Copy {
    /// Returns the unnormalized product of `self` and `right`.
    fn multiply_limbs(&self, right: &Self) -> Self;

    /// Returns the unnormalized square of `self`.
    fn square_limbs(&self) -> Self;

    /// Returns twice `self` without reduction.
    fn double_limbs(&self) -> Self;
}

/// Bytes of an encoded field element.
pub const ENCODED_BYTES: usize = 32;

/// Little-endian 64-bit words of a canonical 256-bit field element.
pub(crate) const CANONICAL_WORDS: usize = 4;

/// Limbs of the portable radix-2^51 representation used in compile-time base-point tables.
pub(crate) const RADIX51_LIMB_COUNT: usize = 5;

const _: () = assert!(
    size_of::<FieldElement>() == RADIX51_LIMB_COUNT * size_of::<u64>(),
    "a field element occupies 40 bytes on both 32-bit and 64-bit targets",
);

const _: () = {
    let [first32, ..] = limbs32::from_radix51(&[1, 0, 0, 0, 0]);
    let [first64, ..] = limbs64::from_radix51(&[1, 0, 0, 0, 0]);
    assert!(first32 == 1 && first64 == 1, "both limb backends preserve the identity");
};

/// An element of the field of integers modulo 2^255 - 19, in five 51-bit `u64` limbs.
#[cfg(not(target_pointer_width = "32"))]
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FieldElement {
    /// The value is the sum of limb i times 2^(51 i), in loose form; [`FieldElement::encode`]
    /// gives the canonical encoding.
    pub limbs: [u64; RADIX51_LIMB_COUNT],
}

/// An element of the field of integers modulo 2^255 - 19, in ten radix-2^25.5 `u32` limbs.
#[cfg(target_pointer_width = "32")]
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct FieldElement {
    /// Alternating 26-bit (even) and 25-bit (odd) limbs in loose form; [`FieldElement::encode`]
    /// gives the canonical encoding.
    pub limbs: [u32; limbs32::LIMB_COUNT],
}

impl FieldElement {
    /// Edwards25519's curve constant d = -121665/121666.
    pub const EDWARDS_D: Self = Self::from_radix51(&[
        929_955_233_495_203,
        466_365_720_129_213,
        1_662_059_464_998_953,
        2_033_849_074_728_123,
        1_442_794_654_840_575,
    ]);
    /// Twice [`FieldElement::EDWARDS_D`], weakly reduced.
    pub const EDWARDS_D2: Self = Self::from_radix51(&[
        1_859_910_466_990_425,
        932_731_440_258_426,
        1_072_319_116_312_658,
        1_815_898_335_770_999,
        633_789_495_995_903,
    ]);
    /// The multiplicative identity.
    pub const ONE: Self = Self::from_radix51(&[1, 0, 0, 0, 0]);
    /// The inverse of the square root of a - d, where a = -1.
    pub const SQRT_A_MINUS_D: Self = Self::from_radix51(&[
        278_908_739_862_762,
        821_645_201_101_625,
        8_113_234_426_968,
        1_777_959_178_193_151,
        2_118_520_810_568_447,
    ]);
    /// The square root of -1 whose canonical encoding is even.
    pub const SQRT_M1: Self = Self::from_radix51(&[
        1_718_705_420_411_056,
        234_908_883_556_509,
        2_233_514_472_574_048,
        2_117_202_627_021_982,
        765_476_049_583_133,
    ]);
    /// The additive identity.
    pub const ZERO: Self = Self::from_radix51(&[0, 0, 0, 0, 0]);

    /// Constructs a field element from five 51-bit limbs at compile time.
    #[cfg(target_pointer_width = "32")]
    pub(crate) const fn from_radix51(limbs: &[u64; RADIX51_LIMB_COUNT]) -> Self {
        Self { limbs: limbs32::from_radix51(limbs) }
    }

    /// Constructs a field element from five 51-bit limbs at compile time.
    #[cfg(not(target_pointer_width = "32"))]
    pub(crate) const fn from_radix51(limbs: &[u64; RADIX51_LIMB_COUNT]) -> Self {
        Self { limbs: limbs64::from_radix51(limbs) }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the value of the low 255 bits of `bytes`, little-endian.
    ///
    /// The top bit is ignored, and a value of p or more is accepted;
    /// [`FieldElement::decode`] rejects both.
    #[must_use]
    pub fn from_bytes(bytes: &[u8; ENCODED_BYTES]) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        arithmetic::from_bytes(bytes)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the element whose canonical encoding is `bytes`, or `None`
    /// when the top bit is set or the value is p or more.
    #[must_use]
    pub fn decode(bytes: &[u8; ENCODED_BYTES]) -> Option<Self> {
        let _timing_guard = DataIndependentTiming::enable();
        if arithmetic::is_canonical(bytes) { Some(arithmetic::from_bytes(bytes)) } else { None }
    }

    /// Wipes `elements` with the out-of-line word wiper in one pass.
    // reason: barrier so the word wiper runs out of line for both 40-byte elements and scratch
    // slices without calling per-element wipes inside point formulas.
    #[inline(never)]
    #[cfg(not(target_pointer_width = "32"))]
    pub(crate) fn wipe_slice(elements: &mut [Self]) {
        for element in elements {
            crate::wipe::u64s(&mut element.limbs);
        }
    }

    /// Wipes `elements` with the out-of-line word wiper in one pass.
    // reason: barrier so the word wiper runs out of line for both 40-byte elements and scratch
    // slices without calling per-element wipes inside point formulas.
    #[inline(never)]
    #[cfg(target_pointer_width = "32")]
    pub(crate) fn wipe_slice(elements: &mut [Self]) {
        for element in elements {
            crate::wipe::u32s(&mut element.limbs);
        }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the canonical encoding: the value below p, little-endian.
    #[must_use]
    pub fn encode(&self) -> [u8; ENCODED_BYTES] {
        let _timing_guard = DataIndependentTiming::enable();
        arithmetic::encode(self)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the weakly reduced sum of `self` and `other`.
    #[must_use]
    pub fn add(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut output = arithmetic::add(self, other);
        output.limbs.weak_carry_in_place();
        output
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the difference, through a bias multiple of p and a weak reduction.
    #[must_use]
    pub fn sub(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        arithmetic::sub(self, other)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the additive inverse, against the bias that
    /// [`FieldElement::sub`] uses.
    #[must_use]
    pub fn neg(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        arithmetic::neg(self)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the product of operands within the backend's limb bound.
    #[must_use]
    pub fn mul(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        arithmetic::mul(self, other)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the square of an operand within the backend's limb bound.
    #[must_use]
    pub fn square(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        arithmetic::square(self)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the multiplicative inverse, or zero for zero.
    #[must_use]
    pub fn invert(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        arithmetic::invert(self)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the element raised to (p - 5) / 8 = 2^252 - 3.
    #[must_use]
    pub fn pow_p58(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        arithmetic::pow_p58(self)
    }
}

impl Zeroize for FieldElement {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        Self::wipe_slice(slice::from_mut(self));
    }
}

/// A contiguous set of temporary field elements wiped in one pass.
pub(crate) struct FieldScratch<const N: usize> {
    /// The temporary elements.
    elements: [FieldElement; N],
}

impl<const N: usize> FieldScratch<N> {
    /// All-zero temporaries.
    pub(crate) const ZERO: Self = Self { elements: [FieldElement::ZERO; N] };

    /// Returns mutable access to the temporary elements.
    pub(crate) const fn elements_mut(&mut self) -> &mut [FieldElement; N] {
        &mut self.elements
    }
}

impl<const N: usize> Zeroize for FieldScratch<N> {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        FieldElement::wipe_slice(&mut self.elements);
    }
}
