//! Subtensor weights: the storage index of a subnet mechanism, the commit hash of commit-reveal,
//! and the clipping and quantization of a weight row before it is set.

use core::error::Error;
use core::fmt;
use core::num::NonZero;

use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::{hash, ss58, wipe};
use bittensor_scale::compact;
use bittensor_weights::{Uid, Weight};

/// Subtensor's `GLOBAL_MAX_SUBNET_COUNT`, the stride of the mechanism storage index. Metadata V16
/// does not carry it, so a change upstream needs a coordinated change here.
pub const MAX_SUBNETS: u16 = 4096;

/// Subtensor's `MAX_MECHANISM_COUNT_PER_SUBNET`.
pub const MAX_MECHANISMS_PER_SUBNET: u8 = 16;

/// Bytes of the scratch of [`derive()`]: one bit for each of the 65,536 uids.
pub const DERIVE_SCRATCH_BYTES: usize = 8192;

/// Uids that `u16` holds; a longer row repeats one.
const UID_COUNT: usize = 65_536;

/// The weight a row's largest entry quantizes to, `u16::MAX`, and the whole of a limit.
const WEIGHT_SCALE: u64 = 65_535;

/// [`WEIGHT_SCALE`] as `u32` for 32-bit reciprocal quantization.
const WEIGHT_SCALE_U32: u32 = 65_535;

/// Row length at or above which bulk zeroing beats sparse clearing of the 8 KiB UID bitmap.
const BULK_CLEAR_THRESHOLD: usize = 1024;

/// Row length at or above which reciprocal quantization beats direct 32-bit `div_ceil`.
const RECIPROCAL_QUANTIZE_THRESHOLD: usize = 16;

/// Values that one block of the commit hash encoding holds.
const VALUES_PER_BLOCK: usize = 16;

/// Uids whose bits one bitmap byte holds.
const UIDS_PER_BYTE: u16 = 8;

/// A subnet (Subtensor's `NetUid`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NetUid(u16);

impl NetUid {
    /// The subnet `value`.
    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    /// Returns the subnet's number.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

impl From<u16> for NetUid {
    fn from(value: u16) -> Self {
        Self(value)
    }
}

impl From<NetUid> for u16 {
    fn from(netuid: NetUid) -> Self {
        netuid.0
    }
}

/// The storage key of one mechanism of one subnet (Subtensor's `NetUidStorageIndex`): the
/// mechanism times [`MAX_SUBNETS`] plus the subnet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NetUidStorageIndex(u16);

impl NetUidStorageIndex {
    /// The storage index `value`.
    #[must_use]
    pub const fn new(value: u16) -> Self {
        Self(value)
    }

    /// Returns the index.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

impl From<u16> for NetUidStorageIndex {
    fn from(value: u16) -> Self {
        Self(value)
    }
}

impl From<NetUidStorageIndex> for u16 {
    fn from(index: NetUidStorageIndex) -> Self {
        index.0
    }
}

/// The effective limits a row is derived under, after the signer, root and subnet rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Constraint {
    /// Subtensor's `MaxWeightsLimit`: the largest share of one weight, out of `u16::MAX`.
    pub max_weight_limit: u16,
    /// Subtensor's `MinAllowedWeights`: the fewest entries a row holds.
    pub min_allowed_weights: u16,
}

/// Reasons [`mechanism_storage_index`] rejects a subnet and mechanism.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageIndexError {
    /// The mechanism is not below [`MAX_MECHANISMS_PER_SUBNET`].
    InvalidMechanism,
    /// The subnet is not below [`MAX_SUBNETS`].
    InvalidNetUid,
}

impl fmt::Display for StorageIndexError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidMechanism => "mechanism index exceeds the subnet mechanism limit",
            Self::InvalidNetUid => "subnet identifier exceeds the global subnet limit",
        })
    }
}

impl Error for StorageIndexError {}

/// Reasons [`commit_hash`] has no hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitHashError {
    /// There are not as many weights as uids (Subtensor's `WeightVecNotEqualSize`).
    CountMismatch,
    /// A sequence holds more than `u32::MAX` values, which SCALE cannot count.
    TooLong,
}

impl fmt::Display for CommitHashError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::CountMismatch => "weight count does not match uid count",
            Self::TooLong => "sequence length exceeds the SCALE u32 bound",
        })
    }
}

impl Error for CommitHashError {}

/// Reasons [`derive()`] writes no row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeriveError {
    /// There are not as many weights as uids (Subtensor's `WeightVecNotEqualSize`).
    CountMismatch,
    /// A uid appears twice (Subtensor's `DuplicateUids`).
    DuplicateUid,
    /// The nonzero weights, each at the limit, add up to less than the whole (Subtensor's
    /// `MaxWeightExceeded`).
    LimitTooSmall,
    /// An output holds fewer entries than the row.
    OutputTooSmall,
    /// The row holds more than `u32::MAX` entries.
    TooLong,
    /// The row holds fewer entries than `min_allowed_weights` (Subtensor's
    /// `WeightVecLengthIsLow`).
    TooShort,
}

impl fmt::Display for DeriveError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::CountMismatch => "weight count does not match uid count",
            Self::DuplicateUid => "weight row contains a duplicate uid",
            Self::LimitTooSmall => "maximum weight limit cannot cover all nonzero weights",
            Self::OutputTooSmall => "output slice is shorter than the weight row",
            Self::TooLong => "weight row length exceeds the u32 bound",
            Self::TooShort => "weight row has fewer entries than required",
        })
    }
}

impl Error for DeriveError {}

/// The count, sum and largest of the nonzero weights of a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Totals {
    /// Nonzero weights.
    nonzero: u64,
    /// Their sum.
    sum: u64,
    /// The largest weight.
    maximum: u16,
}

/// A weight row validated for uniqueness, minimum length and clipping feasibility, ready to
/// quantize and write without re-running bitmap validation.
#[derive(Debug, Clone, Copy)]
pub struct ValidatedWeights<'row> {
    /// Validated distinct uids.
    uids: &'row [Uid],
    /// Validated weights aligned with `uids`.
    values: &'row [Weight],
    /// Effective maximum weight share (`u64::from(constraint.max_weight_limit)`).
    limit: u64,
    /// Precomputed nonzero count, sum and maximum weight of `values`.
    totals: Totals,
}

impl<'row> ValidatedWeights<'row> {
    // laws: unverified -- validates slices of foreign bittensor_weights Uid and Weight
    /// Validates `uids` and `values` under `constraint` using the 8 KiB `scratch` bitmap.
    ///
    /// Rows of fewer than 1,024 entries write only the bytes their uids address; longer rows zero
    /// the full 8,192-byte scratch before marking.
    pub fn validate(
        uids: &'row [Uid],
        values: &'row [Weight],
        constraint: Constraint,
        scratch: &mut [u8; DERIVE_SCRATCH_BYTES],
    ) -> Result<Self, DeriveError> {
        if uids.len() != values.len() {
            return Err(DeriveError::CountMismatch);
        }
        if u32::try_from(uids.len()).is_err() {
            return Err(DeriveError::TooLong);
        }
        if uids.len() > UID_COUNT {
            return Err(DeriveError::DuplicateUid);
        }
        mark_each_once(uids, scratch)?;
        let totals = Totals::of(values);
        if uids.len() < usize::from(constraint.min_allowed_weights) {
            return Err(DeriveError::TooShort);
        }
        let limit = u64::from(constraint.max_weight_limit);
        // reason: at most 65,536 nonzero weights times u16::MAX, which does not wrap.
        if totals.nonzero != 0 && totals.nonzero.wrapping_mul(limit) < WEIGHT_SCALE {
            return Err(DeriveError::LimitTooSmall);
        }
        Ok(Self { uids, values, limit, totals })
    }

    // laws: unverified -- holds slices of foreign bittensor_weights Uid and Weight
    /// Returns the number of validated entries.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.uids.len()
    }

    // laws: unverified -- holds slices of foreign bittensor_weights Uid and Weight
    /// Returns whether the validated row has no entries.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.uids.is_empty()
    }

    // laws: unverified -- clips and quantizes foreign bittensor_weights slices in loops
    /// Clips and quantizes the validated row into the fronts of `output_uids` and `output_values`,
    /// returning the number of entries written.
    pub fn write(
        &self,
        output_uids: &mut [Uid],
        output_values: &mut [Weight],
    ) -> Result<usize, DeriveError> {
        let len = self.uids.len();
        let (Some(output_uids), Some(output_values)) =
            (output_uids.get_mut(..len), output_values.get_mut(..len))
        else {
            return Err(DeriveError::OutputTooSmall);
        };
        let cutoff = cutoff(self.values, self.limit, &self.totals);
        #[expect(
            clippy::disallowed_methods,
            reason = "both slices have length `len` checked above"
        )]
        output_uids.copy_from_slice(self.uids);
        match cutoff {
            0 => output_values.fill(Weight { value: 0 }),
            1 => {
                // reason: `output_values` was cut to the length of `self.values`.
                for (value, output_value) in self.values.iter().zip(output_values) {
                    *output_value = Weight { value: if value.value == 0 { 0 } else { u16::MAX } };
                }
            }
            divisor => {
                if self.values.len() >= RECIPROCAL_QUANTIZE_THRESHOLD {
                    quantize_reciprocal(divisor, self.values, output_values);
                } else if let Some(nonzero) = NonZero::new(u32::from(divisor)) {
                    // reason: `output_values` was cut to the length of `self.values`.
                    for (value, output_value) in self.values.iter().zip(output_values) {
                        let clipped = value.value.min(divisor);
                        let scaled = u32::from(clipped).wrapping_mul(WEIGHT_SCALE_U32);
                        let [low, high, ..] = scaled.div_ceil(nonzero.get()).to_le_bytes();
                        *output_value = Weight { value: u16::from_le_bytes([low, high]) };
                    }
                }
            }
        }
        Ok(len)
    }
}

impl Totals {
    /// The totals of `values`, which hold at most 65,536 weights.
    fn of(values: &[Weight]) -> Self {
        let mut nonzero: u32 = 0;
        let mut sum: u32 = 0;
        let mut maximum: u16 = 0;
        for weight in values {
            // reason: at most 65,536 weights of at most u16::MAX each, below 2^32.
            nonzero = nonzero.wrapping_add(u32::from(weight.value != 0));
            sum = sum.wrapping_add(u32::from(weight.value));
            maximum = maximum.max(weight.value);
        }
        Self { nonzero: u64::from(nonzero), sum: u64::from(sum), maximum }
    }
}

/// The storage index of mechanism `mecid` of subnet `netuid` (Subtensor's
/// `get_mechanism_storage_index`).
pub fn mechanism_storage_index(
    netuid: NetUid,
    mecid: u8,
) -> Result<NetUidStorageIndex, StorageIndexError> {
    if netuid.0 >= MAX_SUBNETS {
        return Err(StorageIndexError::InvalidNetUid);
    }
    if mecid >= MAX_MECHANISMS_PER_SUBNET {
        return Err(StorageIndexError::InvalidMechanism);
    }
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "at most 15 times 4,096 plus 4,095, which is u16::MAX"
    )]
    let index = u16::from(mecid) * MAX_SUBNETS + netuid.0;
    Ok(NetUidStorageIndex(index))
}

/// The subnet and the mechanism that `index` stores (Subtensor's `get_netuid_and_subid`).
#[must_use]
pub const fn split_mechanism_storage_index(index: NetUidStorageIndex) -> (NetUid, u8) {
    // reason: the quotient is at most 15, so its high byte is zero.
    let [mecid, _] = (index.0 / MAX_SUBNETS).to_le_bytes();
    (NetUid(index.0 % MAX_SUBNETS), mecid)
}

/// Whether an absorbed commit-hash sequence holds public data or secret salt.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sensitivity {
    /// Public weights or UIDs.
    Public,
    /// Secret commit-reveal salt; requires DIT updates and local block zeroization.
    Secret,
}

// laws: unverified -- hashes foreign bittensor_weights slices via foreign bittensor_crypto
/// The commit-reveal hash of a weight row (Subtensor's `get_commit_hash`): the BLAKE2b-256 hash of
/// the SCALE tuple of `hotkey`, `index`, `uids`, `values`, `salt` and `version_key`.
pub fn commit_hash(
    hotkey: &[u8; ss58::ACCOUNT_ID_BYTES],
    index: NetUidStorageIndex,
    uids: &[Uid],
    values: &[Weight],
    salt: &[u16],
    version_key: u64,
) -> Result<[u8; hash::BLAKE2_256_BYTES], CommitHashError> {
    let (Ok(uid_count), Ok(value_count), Ok(salt_count)) =
        (u32::try_from(uids.len()), u32::try_from(values.len()), u32::try_from(salt.len()))
    else {
        return Err(CommitHashError::TooLong);
    };
    if uid_count != value_count {
        return Err(CommitHashError::CountMismatch);
    }
    let mut state = Blake2b::<{ hash::BLAKE2_256_BYTES }>::EMPTY;
    state.update_public(hotkey);
    state.update_public(&index.0.to_le_bytes());
    let absorbed =
        absorb_sequence(&mut state, uid_count, uids, Sensitivity::Public, |uid| uid.value)
            .and_then(|()| {
                absorb_sequence(&mut state, value_count, values, Sensitivity::Public, |weight| {
                    weight.value
                })
            })
            .and_then(|()| {
                absorb_sequence(&mut state, salt_count, salt, Sensitivity::Secret, |value| *value)
            });
    if absorbed.is_none() {
        unreachable!("MAX_ENCODED_BYTES bytes hold the compact count, and a block every tail")
    }
    state.update(&version_key.to_le_bytes());
    let mut digest = [0; hash::BLAKE2_256_BYTES];
    state.finalize(&mut digest);
    Ok(digest)
}

/// Absorbs `bytes` into `state`, entering data-independent timing mode when `sensitivity` is
/// [`Sensitivity::Secret`].
fn absorb_bytes(
    state: &mut Blake2b<{ hash::BLAKE2_256_BYTES }>,
    sensitivity: Sensitivity,
    bytes: &[u8],
) {
    match sensitivity {
        Sensitivity::Public => state.update_public(bytes),
        Sensitivity::Secret => state.update(bytes),
    }
}

/// Absorbs the SCALE sequence of the `count` values of `values`, each read by `wire`, a block of
/// [`VALUES_PER_BLOCK`] at a time; `None` when the count or the tail does not fit its buffer.
fn absorb_sequence<T, F: Fn(&T) -> u16>(
    state: &mut Blake2b<{ hash::BLAKE2_256_BYTES }>,
    count: u32,
    values: &[T],
    sensitivity: Sensitivity,
    wire: F,
) -> Option<()> {
    let mut prefix = [0; compact::MAX_ENCODED_BYTES];
    let len = compact::encode_into(u128::from(count), &mut prefix).ok()?;
    let prefix_bytes = prefix.get(..len)?;
    absorb_bytes(state, sensitivity, prefix_bytes);
    let mut block = [[0_u8; 2]; VALUES_PER_BLOCK];
    let (chunks, tail) = values.as_chunks::<VALUES_PER_BLOCK>();
    for chunk in chunks {
        // reason: a chunk and the block both hold VALUES_PER_BLOCK values.
        for (pair, value) in block.iter_mut().zip(chunk) {
            *pair = wire(value).to_le_bytes();
        }
        absorb_bytes(state, sensitivity, block.as_flattened());
    }
    let written = if tail.is_empty() {
        Some(())
    } else {
        // reason: the tail holds fewer values than the block, and every one is written.
        for (pair, value) in block.iter_mut().zip(tail) {
            *pair = wire(value).to_le_bytes();
        }
        if let Some(pairs) = block.get(..tail.len()) {
            absorb_bytes(state, sensitivity, pairs.as_flattened());
            Some(())
        } else {
            None
        }
    };
    if sensitivity == Sensitivity::Secret {
        wipe::bytes(block.as_flattened_mut());
    }
    written
}

// laws: unverified -- validates and writes foreign bittensor_weights slices via loops
/// Clips and quantizes the row of `uids` and `values` under `constraint` into the fronts of
/// `output_uids` and `output_values`, keeping the order of the uids and every zero weight.
///
/// The largest weight becomes `u16::MAX`; when it would exceed the limit's share of the sum, the
/// weights are first clipped at the largest cutoff that meets the limit. The signer, root, subnet
/// size and uid membership rules are the caller's, and are not inferred here. `scratch` holds one
/// bit per uid; rows of fewer than 1,024 entries write only the bytes their uids address, and
/// longer rows zero the full 8,192-byte scratch before marking. Nothing else is written on failure.
pub fn derive(
    uids: &[Uid],
    values: &[Weight],
    constraint: Constraint,
    scratch: &mut [u8; DERIVE_SCRATCH_BYTES],
    output_uids: &mut [Uid],
    output_values: &mut [Weight],
) -> Result<(), DeriveError> {
    let validated = ValidatedWeights::validate(uids, values, constraint, scratch)?;
    let _: usize = validated.write(output_uids, output_values)?;
    Ok(())
}

/// Clears the bitmap bytes that `uids` address, then sets one bit per uid.
fn mark_each_once(
    uids: &[Uid],
    bitmap: &mut [u8; DERIVE_SCRATCH_BYTES],
) -> Result<(), DeriveError> {
    if uids.len() >= BULK_CLEAR_THRESHOLD {
        bitmap.fill(0);
    } else {
        for uid in uids {
            *bitmap_byte(bitmap, *uid) = 0;
        }
    }
    for uid in uids {
        let byte = bitmap_byte(bitmap, *uid);
        // reason: the shift masks the uid to its low three bits (bit index within the byte).
        let bit = 1_u8.wrapping_shl(u32::from(uid.value));
        if *byte & bit != 0 {
            return Err(DeriveError::DuplicateUid);
        }
        *byte |= bit;
    }
    Ok(())
}

/// The bitmap byte that holds the bit of `uid`.
fn bitmap_byte(bitmap: &mut [u8; DERIVE_SCRATCH_BYTES], uid: Uid) -> &mut u8 {
    let Some(byte) = bitmap.get_mut(usize::from(uid.value / UIDS_PER_BYTE)) else {
        unreachable!("a uid over eight is below the 8,192 bytes of the bitmap")
    };
    byte
}

/// The largest cutoff at which the weights of `values`, clipped, meet `limit`: the largest
/// weight when it already meets the limit, else found by bisection between 1 and that weight.
fn cutoff(values: &[Weight], limit: u64, totals: &Totals) -> u16 {
    // reason: u16::MAX times a sum below 2^32 does not wrap.
    if u64::from(totals.maximum) * WEIGHT_SCALE <= limit.wrapping_mul(totals.sum) {
        return totals.maximum;
    }
    let mut low: u16 = 1;
    let mut high = totals.maximum;
    // Bound: each pass halves the `low..=high` interval in at most 16 steps until `low == high`.
    while low < high {
        // reason: low is below high, so the span does not wrap and the middle is at most high.
        let middle = low.wrapping_add(high.wrapping_sub(low).div_ceil(2));
        let mut clipped: u32 = 0;
        for weight in values {
            // reason: at most 65,536 weights of at most u16::MAX each, below 2^32.
            clipped = clipped.wrapping_add(u32::from(weight.value.min(middle)));
        }
        // reason: u16::MAX times a sum below 2^32 does not wrap.
        if u64::from(middle) * WEIGHT_SCALE <= limit.wrapping_mul(u64::from(clipped)) {
            low = middle;
        } else {
            // reason: the middle is above low, which is at least 1.
            high = middle.wrapping_sub(1);
        }
    }
    low
}

/// Quantizes a row of at least [`RECIPROCAL_QUANTIZE_THRESHOLD`] weights using [`Quantizer`].
// reason: keeps `Quantizer::new`'s 64-bit reciprocal setup off short rows' stack on Cortex-M33.
#[inline(never)]
fn quantize_reciprocal(divisor: u16, values: &[Weight], output_values: &mut [Weight]) {
    let quantizer = Quantizer::new(divisor);
    // reason: `output_values` was cut to the length of `values`.
    for (value, output_value) in values.iter().zip(output_values) {
        *output_value = Weight { value: quantizer.quantize(value.value) };
    }
}

/// Exact 32-bit Granlund-Montgomery reciprocal divider for `ceil(min(v, cutoff) * 65535 / cutoff)`.
///
/// For any `cutoff` in `2..=65535`, `s = (cutoff - 1).bit_width()` lies in `1..=16` and
/// `m_full = ceil(2^(32 + s) / cutoff)` lies in `2^32..2^33`. Writing `m_full = 2^32 + m_lo`
/// gives `floor(x / cutoff) == (t + ((x - t) >> 1)) >> (s - 1)` with `t = (x * m_lo) >> 32` for
/// every `x < 2^32`; and `min(v, cutoff) * 65535 + cutoff - 1 <= 65535 * 65536 - 1 < 2^32`.
#[derive(Debug, Clone, Copy)]
struct Quantizer {
    /// Clipping threshold, at least 2.
    cutoff: u16,
    /// `cutoff - 1`, added before floor division to round up.
    round_up: u32,
    /// Low 32 bits of `ceil(2^(32 + s) / cutoff) - 2^32`.
    multiplier_lo: u32,
    /// Post-average shift `s - 1`, in `0..=15`.
    shift: u32,
}

impl Quantizer {
    /// Precomputes the exact reciprocal parameters for `cutoff >= 2`.
    fn new(cutoff: u16) -> Self {
        let divisor = u64::from(cutoff);
        let round_up = u32::from(cutoff.wrapping_sub(1));
        let width = round_up.bit_width();
        let shift = width.saturating_sub(1);
        let Some(nonzero) = NonZero::new(divisor) else {
            return Self { cutoff, round_up: 0, multiplier_lo: 0, shift: 0 };
        };
        let power = 1_u64.wrapping_shl(u32::BITS.wrapping_add(width));
        let full = power.div_ceil(nonzero.get());
        let [b0, b1, b2, b3, ..] = full.wrapping_sub(1_u64 << u32::BITS).to_le_bytes();
        let multiplier_lo = u32::from_le_bytes([b0, b1, b2, b3]);
        Self { cutoff, round_up, multiplier_lo, shift }
    }

    /// `value` clipped at `cutoff`, scaled so that `cutoff` becomes `u16::MAX`, rounded up.
    fn quantize(self, value: u16) -> u16 {
        let clipped = value.min(self.cutoff);
        let numerator =
            u32::from(clipped).wrapping_mul(WEIGHT_SCALE_U32).wrapping_add(self.round_up);
        let product = u64::from(numerator).wrapping_mul(u64::from(self.multiplier_lo));
        let [_, _, _, _, b4, b5, b6, b7] = product.to_le_bytes();
        let high = u32::from_le_bytes([b4, b5, b6, b7]);
        let quotient =
            high.wrapping_add(numerator.wrapping_sub(high) >> 1_u32).wrapping_shr(self.shift);
        let [low, hi, ..] = quotient.to_le_bytes();
        u16::from_le_bytes([low, hi])
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_scale::sequence;
    use testing::SplitMix64;

    use super::*;

    const MARKER: u16 = 0xA5A5;
    /// The seed of the drawn rows; a failure replays from it.
    const SEED: u64 = 0xD2A3_39E1_743B_928D;
    /// Rows the drawn test derives.
    const DRAWS: usize = 4096;
    /// The longest drawn row.
    const DRAWN_UIDS: u16 = 64;

    /// The outputs of one derivation, filled with the marker.
    struct Outputs {
        uids: Vec<Uid>,
        values: Vec<Weight>,
    }

    /// One row of a derivation table: uids, weights, limits and the weights derived.
    struct Row {
        uids: &'static [u16],
        values: &'static [u16],
        constraint: Constraint,
        expected: &'static [u16],
    }

    impl Outputs {
        fn new(len: usize) -> Self {
            Self {
                uids: alloc::vec![Uid { value: MARKER }; len],
                values: alloc::vec![Weight { value: MARKER }; len],
            }
        }

        fn untouched(&self) -> bool {
            self.uids.iter().all(|uid| uid.value == MARKER)
                && self.values.iter().all(|weight| weight.value == MARKER)
        }

        fn run(
            &mut self,
            uids: &[Uid],
            values: &[Weight],
            constraint: Constraint,
        ) -> Result<(), DeriveError> {
            let mut scratch = [0_u8; DERIVE_SCRATCH_BYTES];
            derive(uids, values, constraint, &mut scratch, &mut self.uids, &mut self.values)
        }
    }

    fn uids_of(values: &[u16]) -> Vec<Uid> {
        values.iter().map(|value| Uid { value: *value }).collect()
    }

    fn weights_of(values: &[u16]) -> Vec<Weight> {
        values.iter().map(|value| Weight { value: *value }).collect()
    }

    const fn limits(max_weight_limit: u16, min_allowed_weights: u16) -> Constraint {
        Constraint { max_weight_limit, min_allowed_weights }
    }

    /// The low 16 bits of the next draw.
    fn draw_u16(random: &mut SplitMix64) -> u16 {
        let [low, high, ..] = random.draw().to_le_bytes();
        u16::from_le_bytes([low, high])
    }

    /// Appends the SCALE sequence of `values`, encoded by the `scale` sequence encoder.
    fn append_sequence(tuple: &mut Vec<u8>, values: impl ExactSizeIterator<Item = u16>) {
        let len = sequence::byte_len::<u16>(values.len()).expect("the sequence fits");
        let mut encoded = alloc::vec![0; len];
        assert_eq!(sequence::encode_into(values, &mut encoded), Ok(len));
        tuple.extend_from_slice(&encoded);
    }

    /// The BLAKE2b-256 hash of the SCALE tuple the commit hash covers.
    fn tuple_hash(
        hotkey: &[u8; ss58::ACCOUNT_ID_BYTES],
        index: NetUidStorageIndex,
        uids: &[Uid],
        values: &[Weight],
        salt: &[u16],
        version_key: u64,
    ) -> [u8; hash::BLAKE2_256_BYTES] {
        let mut tuple = Vec::from(*hotkey);
        tuple.extend_from_slice(&index.get().to_le_bytes());
        append_sequence(&mut tuple, uids.iter().map(|uid| uid.value));
        append_sequence(&mut tuple, values.iter().map(|weight| weight.value));
        append_sequence(&mut tuple, salt.iter().copied());
        tuple.extend_from_slice(&version_key.to_le_bytes());
        let mut digest = [0; hash::BLAKE2_256_BYTES];
        hash::blake2_256(&tuple, &mut digest);
        digest
    }

    #[test]
    fn the_storage_index_round_trips_across_the_accepted_domain() {
        assert_eq!(
            mechanism_storage_index(NetUid::new(4096), 0),
            Err(StorageIndexError::InvalidNetUid)
        );
        assert_eq!(
            mechanism_storage_index(NetUid::new(0), 16),
            Err(StorageIndexError::InvalidMechanism)
        );
        assert_eq!(
            mechanism_storage_index(NetUid::new(4095), 15).map(NetUidStorageIndex::get),
            Ok(65_535)
        );
        for netuid in 0..MAX_SUBNETS {
            for mecid in 0..MAX_MECHANISMS_PER_SUBNET {
                let index = mechanism_storage_index(NetUid::new(netuid), mecid);
                let index = index.expect("the pair is in the domain");
                assert_eq!(split_mechanism_storage_index(index), (NetUid::new(netuid), mecid));
            }
        }
    }

    #[test]
    fn every_storage_index_splits_into_an_accepted_pair() {
        for value in 0..=u16::MAX {
            let (netuid, mecid) = split_mechanism_storage_index(NetUidStorageIndex::new(value));
            assert_eq!(
                mechanism_storage_index(netuid, mecid).map(NetUidStorageIndex::get),
                Ok(value)
            );
        }
    }

    #[test]
    fn the_commit_hash_matches_the_tuple_at_compact_length_boundaries() {
        let hotkey = [0x5A; ss58::ACCOUNT_ID_BYTES];
        let index = mechanism_storage_index(NetUid::new(42), 2).expect("the pair is accepted");
        assert_ne!(index.get(), 42);
        for len in [64_usize, 16_384] {
            let positions: Vec<u16> = (0..=u16::MAX).take(len).collect();
            let uids = uids_of(&positions);
            let spread: Vec<u16> =
                positions.iter().map(|position| position.wrapping_mul(257)).collect();
            let values = weights_of(&spread);
            let expected = tuple_hash(&hotkey, index, &uids, &values, &[], 7);
            assert_eq!(commit_hash(&hotkey, index, &uids, &values, &[], 7), Ok(expected));
        }
    }

    #[test]
    fn the_commit_hash_rejects_mismatched_uid_and_weight_counts() {
        let hotkey = [0; ss58::ACCOUNT_ID_BYTES];
        let index = NetUidStorageIndex::new(0);
        assert_eq!(
            commit_hash(&hotkey, index, &[Uid { value: 0 }], &[], &[], 0),
            Err(CommitHashError::CountMismatch)
        );
    }

    #[test]
    fn the_salt_follows_the_weights_in_the_commit_hash() {
        let hotkey = [0x11; ss58::ACCOUNT_ID_BYTES];
        let index = NetUidStorageIndex::new(42);
        let uids = uids_of(&[1, 257, 65_535]);
        let values = weights_of(&[0, 32_768, 65_535]);
        let salt: Vec<u16> = (0..17).map(|value| value * 3_001).collect();
        let expected = tuple_hash(&hotkey, index, &uids, &values, &salt, 9);
        assert_eq!(commit_hash(&hotkey, index, &uids, &values, &salt, 9), Ok(expected));
    }

    #[test]
    fn derivation_clips_quantizes_and_rejects_unfulfillable_rows() {
        let uids = uids_of(&[10, 11, 12]);
        let values = weights_of(&[100, 20, 10]);
        let rows = [
            Row {
                uids: &[10, 11, 12],
                values: &[100, 20, 10],
                constraint: limits(32_768, 3),
                expected: &[65_535, 43_690, 21_845],
            },
            Row {
                uids: &[10, 11, 12],
                values: &[100, 21, 10],
                constraint: limits(32_768, 3),
                expected: &[65_535, 44_395, 21_141],
            },
            Row {
                uids: &[10, 11, 12],
                values: &[100, 20, 10],
                constraint: limits(32_767, 3),
                expected: &[65_535, 45_197, 22_599],
            },
        ];
        for row in rows {
            let mut outputs = Outputs::new(3);
            let row_uids = uids_of(row.uids);
            assert_eq!(outputs.run(&row_uids, &weights_of(row.values), row.constraint), Ok(()));
            assert_eq!(outputs.uids, row_uids);
            assert_eq!(outputs.values, weights_of(row.expected));
        }
        let mut short = Outputs::new(2);
        assert_eq!(short.run(&uids, &values, limits(32_768, 3)), Err(DeriveError::OutputTooSmall));
        assert!(short.untouched());
        let mut outputs = Outputs::new(3);
        assert_eq!(outputs.run(&uids, &values, limits(20_000, 3)), Err(DeriveError::LimitTooSmall));
        assert_eq!(
            outputs.run(&uids, &weights_of(&[1, 0, 0]), limits(u16::MAX, 4)),
            Err(DeriveError::TooShort)
        );
        assert_eq!(
            outputs.run(&uids_of(&[1, 1]), &weights_of(&[1, 1]), limits(u16::MAX, 1)),
            Err(DeriveError::DuplicateUid)
        );
        assert!(outputs.untouched());
    }

    #[test]
    fn derivation_keeps_zeros_and_empty_rows() {
        let rows = [
            Row { uids: &[], values: &[], constraint: limits(0, 0), expected: &[] },
            Row {
                uids: &[1, 2, 65_535],
                values: &[0, 0, 0],
                constraint: limits(0, 0),
                expected: &[0, 0, 0],
            },
            Row {
                uids: &[1, 2, 3],
                values: &[9, 0, 0],
                constraint: limits(65_535, 2),
                expected: &[65_535, 0, 0],
            },
            Row { uids: &[7], values: &[17], constraint: limits(65_535, 0), expected: &[65_535] },
        ];
        for row in rows {
            let mut outputs = Outputs::new(3);
            let row_uids = uids_of(row.uids);
            let len = row_uids.len();
            assert_eq!(outputs.run(&row_uids, &weights_of(row.values), row.constraint), Ok(()));
            assert_eq!(outputs.uids[..len], row_uids);
            assert_eq!(outputs.values[..len], weights_of(row.expected));
            assert!(outputs.uids[len..].iter().all(|uid| uid.value == MARKER));
            assert!(outputs.values[len..].iter().all(|weight| weight.value == MARKER));
        }
    }

    #[test]
    fn derivation_keeps_the_exact_two_weight_limit_boundary() {
        let uids = uids_of(&[0, 65_535]);
        let values = weights_of(&[1, 1]);
        let mut outputs = Outputs::new(2);
        assert_eq!(outputs.run(&uids, &values, limits(32_767, 2)), Err(DeriveError::LimitTooSmall));
        assert!(outputs.untouched());
        assert_eq!(outputs.run(&uids, &values, limits(32_768, 2)), Ok(()));
        assert_eq!(outputs.uids, uids);
        assert_eq!(outputs.values, weights_of(&[65_535, 65_535]));
    }

    #[test]
    fn derivation_writes_only_the_bitmap_bytes_its_uids_address() {
        let mut scratch = [0xFF_u8; DERIVE_SCRATCH_BYTES];
        let uids = uids_of(&[65_535, 0, 7, 8]);
        let values = weights_of(&[1; 4]);
        let mut outputs = Outputs::new(4);
        let constraint = limits(65_535, 4);
        let first = derive(
            &uids,
            &values,
            constraint,
            &mut scratch,
            &mut outputs.uids,
            &mut outputs.values,
        );
        assert_eq!(first, Ok(()));
        assert_eq!(outputs.uids, uids);
        assert_eq!((scratch[0], scratch[1], scratch[DERIVE_SCRATCH_BYTES - 1]), (0x81, 1, 0x80));
        assert!(scratch[2..DERIVE_SCRATCH_BYTES - 1].iter().all(|byte| *byte == 0xFF));
        let before = (outputs.uids.clone(), outputs.values.clone());
        let repeated = uids_of(&[0, 1, 0, 65_535]);
        let refused = derive(
            &repeated,
            &values,
            constraint,
            &mut scratch,
            &mut outputs.uids,
            &mut outputs.values,
        );
        assert_eq!(refused, Err(DeriveError::DuplicateUid));
        assert_eq!((outputs.uids.clone(), outputs.values.clone()), before);
        let again = derive(
            &uids,
            &values,
            constraint,
            &mut scratch,
            &mut outputs.uids,
            &mut outputs.values,
        );
        assert_eq!(again, Ok(()));
        assert_eq!(outputs.uids, uids);
    }

    #[test]
    fn derivation_admits_every_uid_and_rejects_the_pigeonhole_excess() {
        let every: Vec<u16> = (0..=u16::MAX).chain([0]).collect();
        let uids = uids_of(&every);
        let values = weights_of(&alloc::vec![1; UID_COUNT + 1]);
        let mut outputs = Outputs::new(UID_COUNT);
        assert_eq!(
            outputs.run(&uids[..UID_COUNT], &values[..UID_COUNT], limits(65_535, 65_535)),
            Ok(())
        );
        assert_eq!(outputs.uids, uids[..UID_COUNT]);
        assert!(outputs.values.iter().all(|weight| weight.value == 65_535));
        for len in [32_768, 32_769, 65_534] {
            assert_eq!(
                outputs.run(&uids[..len], &values[..len], limits(1, 0)),
                Err(DeriveError::LimitTooSmall)
            );
        }
        assert_eq!(outputs.uids, uids[..UID_COUNT]);
        let mut scratch = [0x5A_u8; DERIVE_SCRATCH_BYTES];
        let excess = derive(&uids, &values, limits(65_535, 0), &mut scratch, &mut [], &mut []);
        assert_eq!(excess, Err(DeriveError::DuplicateUid));
        assert!(scratch.iter().all(|byte| *byte == 0x5A));
        let uneven =
            derive(&uids, &values[..UID_COUNT], limits(65_535, 0), &mut scratch, &mut [], &mut []);
        assert_eq!(uneven, Err(DeriveError::CountMismatch));
    }

    #[test]
    fn a_short_output_fails_only_once_the_row_is_accepted() {
        let uids = uids_of(&[1, 2, 3]);
        let values = weights_of(&[9, 0, 0]);
        let mut scratch = [0_u8; DERIVE_SCRATCH_BYTES];
        let mut outputs = Outputs::new(3);
        let short = derive(
            &uids,
            &values,
            limits(65_535, 2),
            &mut scratch,
            &mut outputs.uids[..2],
            &mut outputs.values,
        );
        assert_eq!(short, Err(DeriveError::OutputTooSmall));
        assert!(outputs.untouched());
        assert_eq!(outputs.run(&uids, &values, limits(32_768, 2)), Err(DeriveError::LimitTooSmall));
        assert!(outputs.untouched());
    }

    #[test]
    fn quantizer_matches_exact_ceil_division_across_all_cutoffs() {
        let reference = |value: u16, cutoff: u16| -> u16 {
            let scaled = u64::from(value.min(cutoff)) * WEIGHT_SCALE;
            u16::try_from(scaled.div_ceil(u64::from(cutoff))).unwrap()
        };
        for cutoff in 2..=u16::MAX {
            let quantizer = Quantizer::new(cutoff);
            for value in [
                0,
                1,
                2,
                cutoff / 3,
                cutoff / 2,
                cutoff.saturating_sub(2),
                cutoff.saturating_sub(1),
                cutoff,
                cutoff.saturating_add(1),
                u16::MAX,
            ] {
                assert_eq!(quantizer.quantize(value), reference(value, cutoff), "{value}/{cutoff}");
            }
        }
        for cutoff in [2_u16, 3, 5, 7, 17, 255, 256, 257, 32_767, 32_768, 32_769, 65_534, 65_535] {
            let quantizer = Quantizer::new(cutoff);
            for value in 0..=u16::MAX {
                assert_eq!(quantizer.quantize(value), reference(value, cutoff), "{value}/{cutoff}");
            }
        }
    }

    #[test]
    fn derivation_meets_the_exact_rational_limit_on_drawn_rows() {
        let mut random = SplitMix64::new(SEED);
        let uids: Vec<Uid> = (0..DRAWN_UIDS).map(|value| Uid { value }).collect();
        for iteration in 0..DRAWS {
            let drawn = random.draw() % u64::from(DRAWN_UIDS);
            let count = usize::try_from(drawn).expect("below 64") + 1;
            let mut values = Vec::new();
            for index in 0..count {
                let zero = iteration % 17 == 0 || index % 7 == 0;
                values.push(Weight { value: if zero { 0 } else { draw_u16(&mut random) } });
            }
            let positives = values.iter().filter(|weight| weight.value != 0).count();
            let positives = u64::try_from(positives).expect("at most 64");
            let min_allowed_weights = u16::try_from(count).expect("at most 64");
            let constraint = limits(draw_u16(&mut random), min_allowed_weights);
            let limit = u64::from(constraint.max_weight_limit);
            let mut outputs = Outputs::new(usize::from(DRAWN_UIDS));
            match outputs.run(&uids[..count], &values, constraint) {
                Ok(()) => {
                    assert_eq!(outputs.uids[..count], uids[..count]);
                    let derived = &outputs.values[..count];
                    let mut sum = 0_u64;
                    // reason: both hold `count` weights.
                    for (before, after) in values.iter().zip(derived) {
                        assert!(before.value != 0 || after.value == 0);
                        sum += u64::from(after.value);
                    }
                    let maximum = derived.iter().map(|weight| weight.value).max().unwrap_or(0);
                    assert_eq!(maximum, if positives == 0 { 0 } else { 65_535 });
                    assert!(u64::from(maximum) * 65_535 <= limit * sum);
                }
                Err(failure) => {
                    assert_eq!(failure, DeriveError::LimitTooSmall);
                    assert!(positives != 0 && positives * limit < 65_535);
                    assert!(outputs.untouched());
                }
            }
        }
    }

    #[test]
    fn validated_weights_separates_validation_from_writing() {
        let uids = uids_of(&[10, 11, 12]);
        let values = weights_of(&[100, 20, 10]);
        let mut scratch = [0xFF_u8; DERIVE_SCRATCH_BYTES];
        let validated =
            ValidatedWeights::validate(&uids, &values, limits(32_768, 3), &mut scratch).unwrap();
        assert_eq!(validated.len(), 3);
        assert!(!validated.is_empty());

        let mut short = Outputs::new(2);
        assert_eq!(
            validated.write(&mut short.uids, &mut short.values),
            Err(DeriveError::OutputTooSmall)
        );
        assert!(short.untouched());

        let mut full = Outputs::new(4);
        assert_eq!(validated.write(&mut full.uids, &mut full.values), Ok(3));
        assert_eq!(full.uids[..3], uids);
        assert_eq!(full.values[..3], weights_of(&[65_535, 43_690, 21_845]));
        assert_eq!(full.uids[3].value, MARKER);
        assert_eq!(full.values[3].value, MARKER);

        let empty = ValidatedWeights::validate(&[], &[], limits(0, 0), &mut scratch).unwrap();
        assert_eq!(empty.len(), 0);
        assert!(empty.is_empty());
        assert_eq!(empty.write(&mut [], &mut []), Ok(0));
    }
}
