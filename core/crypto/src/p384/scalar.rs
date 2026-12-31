//! Scalar field `Fn` for NIST P-384 (group order `n`) in Montgomery form with constant-time
//! inversion, low-S normalization, and strict zeroization.

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::p384::limb;
use crate::wipe;

/// Group order `n` of NIST P-384 (little-endian limbs).
pub(crate) const ORDER: [u64; limb::LIMBS] = [
    0xECEC_196A_CCC5_2973,
    0x581A_0DB2_48B0_A77A,
    0xC763_4D81_F437_2DDF,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
];

/// `-n^-1 mod 2^64`.
const N_INV: u64 = 0x6ED4_6089_E88F_DC45;

/// `R = 2^384 mod n` (Montgomery representation of `1`).
const MONT_ONE: [u64; limb::LIMBS] = [
    0x1313_E695_333A_D68D,
    0xA7E5_F24D_B74F_5885,
    0x389C_B27E_0BC8_D220,
    0x0000_0000_0000_0000,
    0x0000_0000_0000_0000,
    0x0000_0000_0000_0000,
];

/// `R^2 mod n` for entering Montgomery form.
const MONT_R2: [u64; limb::LIMBS] = [
    0x2D31_9B24_19B4_09A9,
    0xFF3D_81E5_DF1A_A419,
    0xBC3E_483A_FCB8_2947,
    0xD40D_4917_4AAB_1CC5,
    0x3FB0_5B7A_2826_6895,
    0x0C84_EE01_2B39_BF21,
];

/// `(n - 1) / 2`: canonical low-S upper bound (`s` is low-S iff `1 <= s <= HALF_ORDER`).
const HALF_ORDER: [u64; limb::LIMBS] = [
    0x7676_0CB5_6662_94B9,
    0xAC0D_06D9_2458_53BD,
    0xE3B1_A6C0_FA1B_96EF,
    0xFFFF_FFFF_FFFF_FFFF,
    0xFFFF_FFFF_FFFF_FFFF,
    0x7FFF_FFFF_FFFF_FFFF,
];

/// Lower 192 bits of `n - 2` (three 64-bit limbs, high to low: `limb 2`, `limb 1`, `limb 0`).
const N_MINUS_2_LOW: [u64; 3] =
    [0xC763_4D81_F437_2DDF, 0x581A_0DB2_48B0_A77A, 0xECEC_196A_CCC5_2971];

/// Entries in a 4-bit constant-time exponentiation window table (`2^4 = 16`).
const WINDOW_TABLE_LEN: usize = 16;

/// Bits consumed per 4-bit exponentiation window step.
const WINDOW_BITS: u32 = 4;

/// Bit shift of the top 4-bit nibble in a 64-bit word.
const TOP_NIBBLE_SHIFT: u32 = 60;

/// A scalar in `[0, n - 1]` stored in Montgomery form (`s * 2^384 mod n`), wiped on drop.
#[clippy::has_significant_drop]
pub(crate) struct Scalar {
    /// Canonical 6-limb Montgomery residue in `[0, n - 1]`.
    limbs: [u64; limb::LIMBS],
}

impl Zeroize for Scalar {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u64s(&mut self.limbs);
    }
}

impl Drop for Scalar {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Scalar {}

impl Scalar {
    /// Zero scalar `0`.
    pub(crate) const ZERO: Self = Self { limbs: [0_u64; limb::LIMBS] };

    /// Unit scalar `1`.
    pub(crate) const ONE: Self = Self { limbs: MONT_ONE };

    /// Decodes a canonical 48-byte big-endian scalar strictly below `n`, rejecting `>= n`.
    pub(crate) fn decode_strict(bytes: &[u8; limb::ENCODED_BYTES]) -> Option<Self> {
        let raw = limb::from_be_bytes(bytes);
        if !limb::lt(&raw, &ORDER) {
            return None;
        }
        Some(Self { limbs: limb::mont_mul(&raw, &MONT_R2, &ORDER, N_INV) })
    }

    /// Decodes a nonzero canonical 48-byte big-endian scalar (`1 <= s < n`) directly into `output`.
    pub(crate) fn decode_nonzero_into(
        bytes: &[u8; limb::ENCODED_BYTES],
        output: &mut Self,
    ) -> bool {
        let raw = limb::from_be_bytes(bytes);
        if !limb::lt(&raw, &ORDER) || limb::is_zero(&raw) {
            output.zeroize();
            return false;
        }
        output.limbs = limb::mont_mul(&raw, &MONT_R2, &ORDER, N_INV);
        true
    }

    /// Reduces an arbitrary 48-byte big-endian integer modulo `n` (`< 2^384 < 2 * n`, so one
    /// constant-time conditional subtraction is exact).
    pub(crate) fn reduce_48(bytes: &[u8; limb::ENCODED_BYTES]) -> Self {
        let raw = limb::from_be_bytes(bytes);
        let reduced = limb::reduce_once(&raw, 0, &ORDER);
        Self { limbs: limb::mont_mul(&reduced, &MONT_R2, &ORDER, N_INV) }
    }

    /// Duplicates this scalar internally when an operation needs a working copy.
    pub(crate) const fn copy_value(&self) -> Self {
        Self { limbs: self.limbs }
    }

    /// Returns the canonical non-Montgomery 6-limb integer in `[0, n - 1]`.
    pub(crate) fn to_canonical_limbs(&self) -> [u64; limb::LIMBS] {
        limb::mont_from(&self.limbs, &ORDER, N_INV)
    }

    /// Encodes this scalar to 48 big-endian bytes into `output`.
    pub(crate) fn encode_into(&self, output: &mut [u8; limb::ENCODED_BYTES]) {
        let canonical = self.to_canonical_limbs();
        *output = limb::to_be_bytes(&canonical);
    }

    /// Returns whether this scalar is zero, in constant time.
    pub(crate) fn is_zero(&self) -> bool {
        limb::is_zero(&self.limbs)
    }

    /// Constant-time equality.
    pub(crate) fn ct_eq(&self, other: &Self) -> bool {
        limb::ct_eq(&self.limbs, &other.limbs)
    }

    /// Returns whether the canonical representative exceeds `(n - 1) / 2`.
    pub(crate) fn is_high(&self) -> bool {
        let canonical = self.to_canonical_limbs();
        !bittensor_timing::is_zero_u64(limb::gt_mask(&canonical, &HALF_ORDER))
    }

    /// Normalizes `self` into canonical low-S form (`<= (n - 1) / 2`) in constant time.
    pub(crate) fn to_low_s(&self) -> Self {
        let canonical = self.to_canonical_limbs();
        let high_mask = limb::gt_mask(&canonical, &HALF_ORDER);
        let negated = self.neg();
        Self { limbs: limb::ct_select(&self.limbs, &negated.limbs, high_mask) }
    }

    /// Constant-time addition `(self + rhs) mod n`.
    pub(crate) fn add(&self, rhs: &Self) -> Self {
        Self { limbs: limb::add_mod(&self.limbs, &rhs.limbs, &ORDER) }
    }

    /// Constant-time negation `-self mod n`.
    pub(crate) fn neg(&self) -> Self {
        Self { limbs: limb::neg_mod(&self.limbs, &ORDER) }
    }

    /// Constant-time multiplication `(self * rhs) mod n`.
    pub(crate) fn mul(&self, rhs: &Self) -> Self {
        Self { limbs: limb::mont_mul(&self.limbs, &rhs.limbs, &ORDER, N_INV) }
    }

    /// Constant-time squaring `self^2 mod n`.
    pub(crate) fn sqr(&self) -> Self {
        self.mul(self)
    }

    /// Constant-time multiplicative inverse `self^(n - 2) mod n` (returns `0` for `0`).
    pub(crate) fn invert(&self) -> Self {
        // Top 192 bits of `n - 2` are all 1 (`2^192 - 1`): 191 squarings + 7 multiplications.
        let x2 = self.sqr().mul(self);
        let x3 = x2.sqr().mul(self);
        let x6 = x3.sqr_n(3).mul(&x3);
        let x12 = x6.sqr_n(6).mul(&x6);
        let x24 = x12.sqr_n(12).mul(&x12);
        let x48 = x24.sqr_n(24).mul(&x24);
        let x96 = x48.sqr_n(48).mul(&x48);
        let mut result = x96.sqr_n(96).mul(&x96);

        // Precompute `[1, x, x^2, ..., x^15]` for 4-bit CT windowed exponentiation of low 192 bits.
        let mut table = [[0_u64; limb::LIMBS]; WINDOW_TABLE_LEN];
        let mut power = Self::ONE;
        for slot in &mut table {
            *slot = power.limbs;
            power = power.mul(self);
        }
        for &word in &N_MINUS_2_LOW {
            let mut shift = TOP_NIBBLE_SHIFT;
            // Bound: `shift` starts at 60 and steps down by `WINDOW_BITS` (4) to 0 (16 passes).
            loop {
                result = result.sqr_n(WINDOW_BITS);
                let [nibble_byte, ..] = (word.wrapping_shr(shift) & 0x0F).to_le_bytes();
                let factor = Self::ct_table_lookup(&table, nibble_byte);
                result = result.mul(&factor);
                if shift == 0 {
                    break;
                }
                shift = shift.wrapping_sub(WINDOW_BITS);
            }
        }
        for entry in &mut table {
            wipe::u64s(entry);
        }
        result
    }

    /// Repeated squaring `self^(2^count) mod n`.
    fn sqr_n(&self, count: u32) -> Self {
        let mut result = self.copy_value();
        for _ in 0..count {
            result = result.sqr();
        }
        result
    }

    /// Constant-time lookup into a 16-entry power table (`table[index]` for `index in 0..16`).
    fn ct_table_lookup(table: &[[u64; limb::LIMBS]; WINDOW_TABLE_LEN], index: u8) -> Self {
        let mut selected = [0_u64; limb::LIMBS];
        let target = u64::from(index);
        for (slot_idx, entry) in table.iter().enumerate() {
            let slot_u64 = u64::try_from(slot_idx).unwrap_or(0);
            let eq_mask = !limb::mask_from_nonzero(slot_u64 ^ target);
            selected = limb::ct_select(&selected, entry, eq_mask);
        }
        Self { limbs: selected }
    }
}
