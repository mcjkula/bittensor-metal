//! Prime field `Fp` for NIST P-384 (`p = 2^384 - 2^128 - 2^96 + 2^32 - 1`) in Montgomery form.

use zeroize::Zeroize;

use crate::p384::limb;
use crate::wipe;

/// Field prime `p = 2^384 - 2^128 - 2^96 + 2^32 - 1` (little-endian limbs).
pub(crate) const MODULUS: [u64; limb::LIMBS] = [
    0x0000_0000_FFFF_FFFF,
    0xFFFF_FFFF_0000_0000,
    0xFFFF_FFFF_FFFF_FFFE,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
];

/// `-p^-1 mod 2^64`.
const P_INV: u64 = 0x0000_0001_0000_0001;

/// `R = 2^384 mod p` (Montgomery representation of `1`).
const MONT_ONE: [u64; limb::LIMBS] = [
    0xFFFF_FFFF_0000_0001,
    0x0000_0000_FFFF_FFFF,
    0x0000_0000_0000_0001,
    0x0000_0000_0000_0000,
    0x0000_0000_0000_0000,
    0x0000_0000_0000_0000,
];

/// `R^2 mod p` for entering Montgomery form.
const MONT_R2: [u64; limb::LIMBS] = [
    0xFFFF_FFFE_0000_0001,
    0x0000_0002_0000_0000,
    0xFFFF_FFFE_0000_0000,
    0x0000_0002_0000_0000,
    0x0000_0000_0000_0001,
    0x0000_0000_0000_0000,
];

/// Curve parameter `b` in Montgomery form (`y^2 = x^3 - 3x + b`).
pub(crate) const CURVE_B: Fp = Fp {
    limbs: [
        0x0811_8871_9D41_2DCC,
        0xF729_ADD8_7A4C_32EC,
        0x77F2_209B_1920_022E,
        0xE337_4BEE_9493_8AE2,
        0xB62B_21F4_1F02_2094,
        0xCD08_114B_604F_BFF9,
    ],
};

/// Generator `x` coordinate in Montgomery form.
pub(crate) const GENERATOR_X: Fp = Fp {
    limbs: [
        0x3DD0_7566_49C0_B528,
        0x20E3_78E2_A0D6_CE38,
        0x879C_3AFC_541B_4D6E,
        0x6454_8684_59A3_0EFF,
        0x812F_F723_614E_DE2B,
        0x4D3A_ADC2_299E_1513,
    ],
};

/// Generator `y` coordinate in Montgomery form.
pub(crate) const GENERATOR_Y: Fp = Fp {
    limbs: [
        0x2304_3DAD_4B03_A4FE,
        0xA1BF_A8BF_7BB4_A9AC,
        0x8BAD_E756_2E83_B050,
        0xC6C3_5219_68F4_FFD9,
        0xDD80_0226_3969_A840,
        0x2B78_ABC2_5A15_C5E9,
    ],
};

/// An element of `Fp` stored in Montgomery form (`a * 2^384 mod p`).
#[derive(Clone, Copy)]
pub(crate) struct Fp {
    /// Canonical 6-limb Montgomery residue in `[0, p - 1]`.
    limbs: [u64; limb::LIMBS],
}

impl Zeroize for Fp {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u64s(&mut self.limbs);
    }
}

impl Fp {
    /// Additive identity `0`.
    pub(crate) const ZERO: Self = Self { limbs: [0_u64; limb::LIMBS] };

    /// Multiplicative identity `1` (Montgomery `R`).
    pub(crate) const ONE: Self = Self { limbs: MONT_ONE };

    /// Decodes a canonical big-endian 48-byte integer (`< p`) into Montgomery form, returning
    /// `None` if the encoding is `>= p`.
    pub(crate) fn decode_strict(bytes: &[u8; limb::ENCODED_BYTES]) -> Option<Self> {
        let raw = limb::from_be_bytes(bytes);
        if !limb::lt(&raw, &MODULUS) {
            return None;
        }
        Some(Self { limbs: limb::mont_mul(&raw, &MONT_R2, &MODULUS, P_INV) })
    }

    /// Encodes this field element to its canonical 48-byte big-endian representation.
    pub(crate) fn encode(&self) -> [u8; limb::ENCODED_BYTES] {
        let canonical = limb::mont_from(&self.limbs, &MODULUS, P_INV);
        limb::to_be_bytes(&canonical)
    }

    /// Returns whether the canonical representative is odd.
    pub(crate) fn is_odd(&self) -> bool {
        let canonical = limb::mont_from(&self.limbs, &MODULUS, P_INV);
        (canonical[0] & 1) == 1
    }

    /// Returns whether this element is zero, in constant time.
    pub(crate) fn is_zero(&self) -> bool {
        limb::is_zero(&self.limbs)
    }

    /// Constant-time equality.
    pub(crate) fn ct_eq(&self, other: &Self) -> bool {
        limb::ct_eq(&self.limbs, &other.limbs)
    }

    /// Constant-time select (`if_true` when `mask == u64::MAX`, `self` when `mask == 0`).
    pub(crate) const fn ct_select(&self, if_true: &Self, mask: u64) -> Self {
        Self { limbs: limb::ct_select(&self.limbs, &if_true.limbs, mask) }
    }

    /// Field addition `self + rhs`.
    #[inline]
    pub(crate) fn add(&self, rhs: &Self) -> Self {
        Self { limbs: limb::add_mod(&self.limbs, &rhs.limbs, &MODULUS) }
    }

    /// Field subtraction `self - rhs`.
    #[inline]
    pub(crate) fn sub(&self, rhs: &Self) -> Self {
        Self { limbs: limb::sub_mod(&self.limbs, &rhs.limbs, &MODULUS) }
    }

    /// Field doubling `self + self`.
    #[inline]
    pub(crate) fn double(&self) -> Self {
        self.add(self)
    }

    /// Field negation `-self`.
    #[inline]
    pub(crate) fn neg(&self) -> Self {
        Self { limbs: limb::neg_mod(&self.limbs, &MODULUS) }
    }

    /// Field multiplication `self * rhs`.
    #[inline]
    pub(crate) fn mul(&self, rhs: &Self) -> Self {
        Self { limbs: limb::mont_mul(&self.limbs, &rhs.limbs, &MODULUS, P_INV) }
    }

    /// Field squaring `self^2`.
    #[inline]
    pub(crate) fn sqr(&self) -> Self {
        self.mul(self)
    }

    /// Constant-time multiplicative inverse `self^(p - 2)` (returns `0` for `0`).
    pub(crate) fn invert(&self) -> Self {
        let (prefix, x30) = self.pow_p_prefix();
        prefix.sqr_n(94).mul(&x30).sqr_n(2).mul(self)
    }

    /// Constant-time candidate square root `self^((p + 1) / 4)`, returning `Some(root)` iff
    /// `root^2 == self`.
    pub(crate) fn sqrt(&self) -> Option<Self> {
        let (prefix, _) = self.pow_p_prefix();
        let candidate = prefix.sqr_n(64).mul(self).sqr_n(30);
        if candidate.sqr().ct_eq(self) { Some(candidate) } else { None }
    }

    /// Repeated squaring `self^(2^count)`.
    fn sqr_n(&self, count: u32) -> Self {
        let mut result = *self;
        for _ in 0..count {
            result = result.sqr();
        }
        result
    }

    /// Shared 288-bit exponentiation prefix for both `p - 2` and `(p + 1) / 4`, returning
    /// `(self^(2^288 - 2^32 - 1), self^(2^30 - 1))`.
    fn pow_p_prefix(&self) -> (Self, Self) {
        let x2 = self.sqr().mul(self);
        let x3 = x2.sqr().mul(self);
        let x6 = x3.sqr_n(3).mul(&x3);
        let x12 = x6.sqr_n(6).mul(&x6);
        let x15 = x12.sqr_n(3).mul(&x3);
        let x30 = x15.sqr_n(15).mul(&x15);
        let x32 = x30.sqr_n(2).mul(&x2);
        let x60 = x30.sqr_n(30).mul(&x30);
        let x120 = x60.sqr_n(60).mul(&x60);
        let x240 = x120.sqr_n(120).mul(&x120);
        let x255 = x240.sqr_n(15).mul(&x15);
        let prefix = x255.sqr_n(33).mul(&x32);
        (prefix, x30)
    }
}
