//! SHA-256, SHA-384, and SHA-512 of FIPS 180-4.

use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroize;

use crate::hash::block::{self, Pending};
use crate::{cast, wipe};

mod rounds;
mod rounds32;
mod rounds_compact;

/// Bytes of a SHA-256 block.
pub const SHA256_BLOCK_BYTES: usize = 64;

/// Bytes of a SHA-256 digest.
pub const SHA256_DIGEST_BYTES: usize = 32;

/// Bytes of a SHA-384 block.
pub const SHA384_BLOCK_BYTES: usize = SHA512_BLOCK_BYTES;

/// Bytes of a SHA-384 digest.
pub const SHA384_DIGEST_BYTES: usize = 48;

/// Bytes of a SHA-512 block.
pub const SHA512_BLOCK_BYTES: usize = 128;

/// Bytes of a SHA-512 digest.
pub const SHA512_DIGEST_BYTES: usize = 64;

/// Bytes of the input of [`Sha512::hash32`]: an Ed25519 seed or an sr25519 mini secret.
pub const SEED_BYTES: usize = 32;

/// Words of the chaining value, and working variables of a round.
const CHAINING_WORDS: usize = 8;

/// Words of the message schedule that a block holds, and the size of its ring.
const SCHEDULE_WORDS: usize = block::WRAPPED_WORDS;

/// Keeps a position inside the ring of [`SCHEDULE_WORDS`] words.
const RING_MASK: usize = SCHEDULE_WORDS - 1;

/// Distance back to the ring word that the small sigma 0 reads: `round - 15` modulo 16.
const SIGMA0_DISTANCE: usize = SCHEDULE_WORDS - 15;

/// Distance back to the ring word that is added unchanged: `round - 7` modulo 16.
const ADDEND_DISTANCE: usize = SCHEDULE_WORDS - 7;

/// Distance back to the ring word that the small sigma 1 reads: `round - 2` modulo 16.
const SIGMA1_DISTANCE: usize = SCHEDULE_WORDS - 2;

/// Rounds of SHA-512 that one pass of its round loop holds.
const SHA512_ROUNDS_PER_GROUP: usize = 8;

/// The rotations of the big sigma 0 of SHA-256.
const SHA256_BIG_SIGMA0: [u32; 3] = [2, 13, 22];

/// The rotations of the big sigma 1 of SHA-256.
const SHA256_BIG_SIGMA1: [u32; 3] = [6, 11, 25];

/// The two rotations of the small sigma 0 of SHA-256.
const SHA256_SMALL_SIGMA0: [u32; 2] = [7, 18];

/// The shift of the small sigma 0 of SHA-256.
const SHA256_SMALL_SIGMA0_SHIFT: u32 = 3;

/// The two rotations of the small sigma 1 of SHA-256.
const SHA256_SMALL_SIGMA1: [u32; 2] = [17, 19];

/// The shift of the small sigma 1 of SHA-256.
const SHA256_SMALL_SIGMA1_SHIFT: u32 = 10;

/// The rotations of the big sigma 0 of SHA-512.
const SHA512_BIG_SIGMA0: [u32; 3] = [28, 34, 39];

/// The rotations of the big sigma 1 of SHA-512.
const SHA512_BIG_SIGMA1: [u32; 3] = [14, 18, 41];

/// The two rotations of the small sigma 0 of SHA-512.
const SHA512_SMALL_SIGMA0: [u32; 2] = [1, 8];

/// The shift of the small sigma 0 of SHA-512.
const SHA512_SMALL_SIGMA0_SHIFT: u32 = 7;

/// The two rotations of the small sigma 1 of SHA-512.
const SHA512_SMALL_SIGMA1: [u32; 2] = [19, 61];

/// The shift of the small sigma 1 of SHA-512.
const SHA512_SMALL_SIGMA1_SHIFT: u32 = 6;

/// Bits in a byte, the unit of the message length the padding records.
const BITS_PER_BYTE: u64 = 8;

/// The SHA-256 chaining value before any block.
const SHA256_INITIAL: [u32; CHAINING_WORDS] = [
    0x6A09_E667,
    0xBB67_AE85,
    0x3C6E_F372,
    0xA54F_F53A,
    0x510E_527F,
    0x9B05_688C,
    0x1F83_D9AB,
    0x5BE0_CD19,
];

/// The constant of each of the 64 SHA-256 rounds.
const SHA256_ROUND_CONSTANTS: [u32; 64] = [
    0x428A_2F98,
    0x7137_4491,
    0xB5C0_FBCF,
    0xE9B5_DBA5,
    0x3956_C25B,
    0x59F1_11F1,
    0x923F_82A4,
    0xAB1C_5ED5,
    0xD807_AA98,
    0x1283_5B01,
    0x2431_85BE,
    0x550C_7DC3,
    0x72BE_5D74,
    0x80DE_B1FE,
    0x9BDC_06A7,
    0xC19B_F174,
    0xE49B_69C1,
    0xEFBE_4786,
    0x0FC1_9DC6,
    0x240C_A1CC,
    0x2DE9_2C6F,
    0x4A74_84AA,
    0x5CB0_A9DC,
    0x76F9_88DA,
    0x983E_5152,
    0xA831_C66D,
    0xB003_27C8,
    0xBF59_7FC7,
    0xC6E0_0BF3,
    0xD5A7_9147,
    0x06CA_6351,
    0x1429_2967,
    0x27B7_0A85,
    0x2E1B_2138,
    0x4D2C_6DFC,
    0x5338_0D13,
    0x650A_7354,
    0x766A_0ABB,
    0x81C2_C92E,
    0x9272_2C85,
    0xA2BF_E8A1,
    0xA81A_664B,
    0xC24B_8B70,
    0xC76C_51A3,
    0xD192_E819,
    0xD699_0624,
    0xF40E_3585,
    0x106A_A070,
    0x19A4_C116,
    0x1E37_6C08,
    0x2748_774C,
    0x34B0_BCB5,
    0x391C_0CB3,
    0x4ED8_AA4A,
    0x5B9C_CA4F,
    0x682E_6FF3,
    0x748F_82EE,
    0x78A5_636F,
    0x84C8_7814,
    0x8CC7_0208,
    0x90BE_FFFA,
    0xA450_6CEB,
    0xBEF9_A3F7,
    0xC671_78F2,
];

/// The SHA-384 chaining value before any block (FIPS 180-4 Section 5.3.4).
const SHA384_INITIAL: [u64; CHAINING_WORDS] = [
    0xCBBB_9D5D_C105_9ED8,
    0x629A_292A_367C_D507,
    0x9159_015A_3070_DD17,
    0x152F_ECD8_F70E_5939,
    0x6733_2667_FFC0_0B31,
    0x8EB4_4A87_6858_1511,
    0xDB0C_2E0D_64F9_8FA7,
    0x47B5_481D_BEFA_4FA4,
];

/// The SHA-512 chaining value before any block, also shared with `BLAKE2b`.
pub(crate) const SHA512_INITIAL: [u64; CHAINING_WORDS] = [
    0x6A09_E667_F3BC_C908,
    0xBB67_AE85_84CA_A73B,
    0x3C6E_F372_FE94_F82B,
    0xA54F_F53A_5F1D_36F1,
    0x510E_527F_ADE6_82D1,
    0x9B05_688C_2B3E_6C1F,
    0x1F83_D9AB_FB41_BD6B,
    0x5BE0_CD19_137E_2179,
];

/// The constant of each of the 80 SHA-512 rounds, eight rounds to a group.
const SHA512_ROUND_CONSTANTS: [[u64; SHA512_ROUNDS_PER_GROUP]; 10] = [
    [
        0x428A_2F98_D728_AE22,
        0x7137_4491_23EF_65CD,
        0xB5C0_FBCF_EC4D_3B2F,
        0xE9B5_DBA5_8189_DBBC,
        0x3956_C25B_F348_B538,
        0x59F1_11F1_B605_D019,
        0x923F_82A4_AF19_4F9B,
        0xAB1C_5ED5_DA6D_8118,
    ],
    [
        0xD807_AA98_A303_0242,
        0x1283_5B01_4570_6FBE,
        0x2431_85BE_4EE4_B28C,
        0x550C_7DC3_D5FF_B4E2,
        0x72BE_5D74_F27B_896F,
        0x80DE_B1FE_3B16_96B1,
        0x9BDC_06A7_25C7_1235,
        0xC19B_F174_CF69_2694,
    ],
    [
        0xE49B_69C1_9EF1_4AD2,
        0xEFBE_4786_384F_25E3,
        0x0FC1_9DC6_8B8C_D5B5,
        0x240C_A1CC_77AC_9C65,
        0x2DE9_2C6F_592B_0275,
        0x4A74_84AA_6EA6_E483,
        0x5CB0_A9DC_BD41_FBD4,
        0x76F9_88DA_8311_53B5,
    ],
    [
        0x983E_5152_EE66_DFAB,
        0xA831_C66D_2DB4_3210,
        0xB003_27C8_98FB_213F,
        0xBF59_7FC7_BEEF_0EE4,
        0xC6E0_0BF3_3DA8_8FC2,
        0xD5A7_9147_930A_A725,
        0x06CA_6351_E003_826F,
        0x1429_2967_0A0E_6E70,
    ],
    [
        0x27B7_0A85_46D2_2FFC,
        0x2E1B_2138_5C26_C926,
        0x4D2C_6DFC_5AC4_2AED,
        0x5338_0D13_9D95_B3DF,
        0x650A_7354_8BAF_63DE,
        0x766A_0ABB_3C77_B2A8,
        0x81C2_C92E_47ED_AEE6,
        0x9272_2C85_1482_353B,
    ],
    [
        0xA2BF_E8A1_4CF1_0364,
        0xA81A_664B_BC42_3001,
        0xC24B_8B70_D0F8_9791,
        0xC76C_51A3_0654_BE30,
        0xD192_E819_D6EF_5218,
        0xD699_0624_5565_A910,
        0xF40E_3585_5771_202A,
        0x106A_A070_32BB_D1B8,
    ],
    [
        0x19A4_C116_B8D2_D0C8,
        0x1E37_6C08_5141_AB53,
        0x2748_774C_DF8E_EB99,
        0x34B0_BCB5_E19B_48A8,
        0x391C_0CB3_C5C9_5A63,
        0x4ED8_AA4A_E341_8ACB,
        0x5B9C_CA4F_7763_E373,
        0x682E_6FF3_D6B2_B8A3,
    ],
    [
        0x748F_82EE_5DEF_B2FC,
        0x78A5_636F_4317_2F60,
        0x84C8_7814_A1F0_AB72,
        0x8CC7_0208_1A64_39EC,
        0x90BE_FFFA_2363_1E28,
        0xA450_6CEB_DE82_BDE9,
        0xBEF9_A3F7_B2C6_7915,
        0xC671_78F2_E372_532B,
    ],
    [
        0xCA27_3ECE_EA26_619C,
        0xD186_B8C7_21C0_C207,
        0xEADA_7DD6_CDE0_EB1E,
        0xF57D_4F7F_EE6E_D178,
        0x06F0_67AA_7217_6FBA,
        0x0A63_7DC5_A2C8_98A6,
        0x113F_9804_BEF9_0DAE,
        0x1B71_0B35_131C_471B,
    ],
    [
        0x28DB_77F5_2304_7D84,
        0x32CA_AB7B_40C7_2493,
        0x3C9E_BE0A_15C9_BEBC,
        0x431D_67C4_9C10_0D4C,
        0x4CC5_D4BE_CB3E_42B6,
        0x597F_299C_FC65_7E2A,
        0x5FCB_6FAB_3AD6_FAEC,
        0x6C44_198C_4A47_5817,
    ],
];

/// Whether compression wipes its temporary schedule and working buffers before returning.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Scrub {
    /// Wipe temporary buffers for secret input.
    Wipe,
    /// Leave temporary buffers unwiped for public input.
    Keep,
}

/// The SHA-256 state of a message being hashed; `finalize` wipes it.
pub struct Sha256 {
    /// The chaining value.
    state: [u32; CHAINING_WORDS],
    /// Input that does not yet fill a block.
    pending: Pending<SHA256_BLOCK_BYTES>,
    /// Bytes of the message so far, modulo 2^64.
    message_len: u64,
}

/// The SHA-384 state of a message being hashed; `finalize` wipes it.
pub struct Sha384 {
    /// Shared SHA-512 compression state initialized with the SHA-384 IV.
    inner: Sha512,
}

/// The SHA-512 state of a message being hashed; `finalize` wipes it.
pub struct Sha512 {
    /// The chaining value.
    state: [u64; CHAINING_WORDS],
    /// Input that does not yet fill a block.
    pending: Pending<SHA512_BLOCK_BYTES>,
    /// Bytes of the message so far, modulo 2^128.
    message_len: u128,
}

impl Sha256 {
    /// The hash of no input yet.
    pub const EMPTY: Self = Self { state: SHA256_INITIAL, pending: Pending::EMPTY, message_len: 0 };

    /// Absorbs `input`; nothing of it is kept borrowed.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn update(&mut self, input: &[u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.update_in_timing(input);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Absorbs public `input` without changing processor timing mode.
    pub fn update_public(&mut self, input: &[u8]) {
        self.update_with(input, Scrub::Keep);
    }

    /// Writes the digest and wipes the state.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn finalize(&mut self, output: &mut [u8; SHA256_DIGEST_BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.finalize_in_timing(output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the digest of public input without changing processor timing mode or wiping.
    pub fn finalize_public(&mut self, output: &mut [u8; SHA256_DIGEST_BYTES]) {
        self.finalize_raw(Scrub::Keep, output);
    }

    /// Copies the state of `source` into this one, in place.
    pub(crate) const fn assign_state(&mut self, source: &Self) {
        self.state = source.state;
        self.pending.assign(&source.pending);
        self.message_len = source.message_len;
    }

    /// [`Sha256::update`] for a caller that holds the timing mode.
    pub(crate) fn update_in_timing(&mut self, input: &[u8]) {
        self.update_with(input, Scrub::Wipe);
    }

    /// [`Sha256::finalize`] for a caller that holds the timing mode.
    pub(crate) fn finalize_in_timing(&mut self, output: &mut [u8; SHA256_DIGEST_BYTES]) {
        self.finalize_raw(Scrub::Wipe, output);
        self.zeroize();
    }

    /// Absorbs `input`, wiping compression locals when `scrub` is [`Scrub::Wipe`].
    fn update_with(&mut self, input: &[u8], scrub: Scrub) {
        self.message_len = self.message_len.wrapping_add(cast::widen_usize_to_u64(input.len()));
        let state = &mut self.state;
        self.pending.absorb(input, |block| sha256_compress(block, state, scrub));
    }

    /// Pads, compresses the tail, and writes the big-endian digest without wiping `self`.
    fn finalize_raw(&mut self, scrub: Scrub, output: &mut [u8; SHA256_DIGEST_BYTES]) {
        let bits = self.message_len.wrapping_mul(BITS_PER_BYTE);
        let state = &mut self.state;
        self.pending
            .pad_with_length(bits.to_be_bytes(), |block| sha256_compress(block, state, scrub));
        let (words, _) = output.as_chunks_mut::<{ size_of::<u32>() }>();
        // reason: the digest holds one word per word of the chaining value, by their types.
        for (word, value) in words.iter_mut().zip(&self.state) {
            *word = value.to_be_bytes();
        }
    }
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the FIPS 180-4 SHA-256 digest of public `input` without enabling DIT or wiping state.
pub fn sha256_public(input: &[u8], output: &mut [u8; SHA256_DIGEST_BYTES]) {
    let mut state = Sha256::EMPTY;
    state.update_public(input);
    state.finalize_public(output);
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Zeroize for Sha256 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u32s(&mut self.state);
        self.pending.zeroize();
        self.message_len.zeroize();
    }
}

impl fmt::Debug for Sha256 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sha256(<redacted>)")
    }
}

impl Sha384 {
    /// The hash of no input yet.
    pub const EMPTY: Self = Self { inner: Sha512::from_prefix(&SHA384_INITIAL, 0) };

    /// Writes the digest of `input`.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn hash(input: &[u8], output: &mut [u8; SHA384_DIGEST_BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut digest = Self::EMPTY;
        digest.update_in_timing(input);
        digest.finalize_in_timing(output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the digest of public `input` without enabling DIT or wiping state.
    pub fn hash_public(input: &[u8], output: &mut [u8; SHA384_DIGEST_BYTES]) {
        let mut digest = Self::EMPTY;
        digest.update_public(input);
        digest.finalize_public(output);
    }

    /// Absorbs `input`; nothing of it is kept borrowed.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn update(&mut self, input: &[u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.update_in_timing(input);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Absorbs public `input` without changing processor timing mode.
    pub fn update_public(&mut self, input: &[u8]) {
        self.inner.update_public(input);
    }

    /// Writes the digest and wipes the state.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn finalize(&mut self, output: &mut [u8; SHA384_DIGEST_BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.finalize_in_timing(output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the digest of public input without changing processor timing mode or wiping.
    pub fn finalize_public(&mut self, output: &mut [u8; SHA384_DIGEST_BYTES]) {
        self.inner.finalize_state(Scrub::Keep);
        write_sha384_digest(self.inner.chaining_value(), output);
    }

    /// Copies the state of `source` into this one, in place.
    pub(crate) const fn assign_state(&mut self, source: &Self) {
        self.inner.assign_state(&source.inner);
    }

    /// [`Sha384::update`] for a caller that holds the timing mode.
    pub(crate) fn update_in_timing(&mut self, input: &[u8]) {
        self.inner.update_in_timing(input);
    }

    /// [`Sha384::finalize`] for a caller that holds the timing mode.
    pub(crate) fn finalize_in_timing(&mut self, output: &mut [u8; SHA384_DIGEST_BYTES]) {
        self.inner.finalize_state(Scrub::Wipe);
        write_sha384_digest(self.inner.chaining_value(), output);
        self.zeroize();
    }
}

impl Default for Sha384 {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Zeroize for Sha384 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.inner.zeroize();
    }
}

impl fmt::Debug for Sha384 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sha384(<redacted>)")
    }
}

impl Sha512 {
    /// The hash of no input yet.
    pub const EMPTY: Self = Self { state: SHA512_INITIAL, pending: Pending::EMPTY, message_len: 0 };

    /// Writes the digest of `input`.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn hash(input: &[u8], output: &mut [u8; SHA512_DIGEST_BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut digest = Self::EMPTY;
        digest.update_in_timing(input);
        digest.finalize_in_timing(output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the digest of public `input` without enabling DIT or wiping state.
    pub fn hash_public(input: &[u8], output: &mut [u8; SHA512_DIGEST_BYTES]) {
        let mut digest = Self::EMPTY;
        digest.update_public(input);
        digest.finalize_public(output);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the digest of a 32-byte seed.
    pub fn hash32(input: &[u8; SEED_BYTES], output: &mut [u8; SHA512_DIGEST_BYTES]) {
        Self::hash(input, output);
    }

    /// Constructs a state positioned after `absorbed_bytes` full blocks with chaining value `state`.
    pub(crate) const fn from_prefix(state: &[u64; CHAINING_WORDS], absorbed_bytes: u128) -> Self {
        Self { state: *state, pending: Pending::EMPTY, message_len: absorbed_bytes }
    }

    /// The chaining value.
    pub(crate) const fn chaining_value(&self) -> &[u64; CHAINING_WORDS] {
        &self.state
    }

    /// Absorbs `input`; nothing of it is kept borrowed.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn update(&mut self, input: &[u8]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.update_in_timing(input);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Absorbs public `input` without changing processor timing mode.
    pub fn update_public(&mut self, input: &[u8]) {
        self.update_with(input, Scrub::Keep);
    }

    /// Writes the digest and wipes the state.
    // reason: timing barrier keeping secret arithmetic of the caller from moving past the restoring
    // of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn finalize(&mut self, output: &mut [u8; SHA512_DIGEST_BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        self.finalize_in_timing(output);
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Writes the digest of public input without changing processor timing mode or wiping.
    pub fn finalize_public(&mut self, output: &mut [u8; SHA512_DIGEST_BYTES]) {
        self.finalize_state(Scrub::Keep);
        write_sha512_digest(self.chaining_value(), output);
    }

    /// Copies the state of `source` into this one, in place.
    pub(crate) const fn assign_state(&mut self, source: &Self) {
        self.state = source.state;
        self.pending.assign(&source.pending);
        self.message_len = source.message_len;
    }

    /// [`Sha512::update`] for a caller that holds the timing mode.
    pub(crate) fn update_in_timing(&mut self, input: &[u8]) {
        self.update_with(input, Scrub::Wipe);
    }

    /// Pads and compresses the final block, returning the digest words.
    pub(crate) fn finalize_words(&mut self) -> [u64; CHAINING_WORDS] {
        self.finalize_state(Scrub::Wipe);
        self.state
    }

    /// [`Sha512::finalize`] for a caller that holds the timing mode.
    pub(crate) fn finalize_in_timing(&mut self, output: &mut [u8; SHA512_DIGEST_BYTES]) {
        self.finalize_state(Scrub::Wipe);
        write_sha512_digest(self.chaining_value(), output);
        self.zeroize();
    }

    /// Absorbs `input`, wiping compression locals when `scrub` is [`Scrub::Wipe`].
    fn update_with(&mut self, input: &[u8], scrub: Scrub) {
        self.message_len = self.message_len.wrapping_add(cast::widen_usize_to_u128(input.len()));
        let state = &mut self.state;
        self.pending.absorb(input, |block| sha512_compress(block, state, scrub));
    }

    /// Pads and compresses the final block, leaving the digest words in `self.state`.
    fn finalize_state(&mut self, scrub: Scrub) {
        let bits = self.message_len.wrapping_mul(u128::from(BITS_PER_BYTE));
        let state = &mut self.state;
        self.pending
            .pad_with_length(bits.to_be_bytes(), |block| sha512_compress(block, state, scrub));
    }
}

impl Default for Sha512 {
    fn default() -> Self {
        Self::EMPTY
    }
}

impl Zeroize for Sha512 {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u64s(&mut self.state);
        self.pending.zeroize();
        self.message_len.zeroize();
    }
}

impl fmt::Debug for Sha512 {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sha512(<redacted>)")
    }
}

/// Compresses one block into the SHA-256 chaining value.
#[cfg(target_pointer_width = "64")]
fn sha256_compress(
    block: &[u8; SHA256_BLOCK_BYTES],
    state: &mut [u32; CHAINING_WORDS],
    scrub: Scrub,
) {
    let mut schedule = [0_u32; SCHEDULE_WORDS];
    let (chunks, _) = block.as_chunks::<{ size_of::<u32>() }>();
    // reason: a block holds `SCHEDULE_WORDS` words, by the types of both sides.
    for (slot, chunk) in schedule.iter_mut().zip(chunks) {
        *slot = u32::from_be_bytes(*chunk);
    }
    let mut work = *state;
    let (k_periods, _) = SHA256_ROUND_CONSTANTS.as_chunks::<SCHEDULE_WORDS>();
    if let Some((first_period, extended_periods)) = k_periods.split_first() {
        sha256_initial_period(first_period, &schedule, &mut work);
        for period in extended_periods {
            sha256_extended_period(period, &mut schedule, &mut work);
        }
    }
    // reason: both sides hold the eight words of the chaining value, by their types.
    for (state_word, work_word) in state.iter_mut().zip(work) {
        // reason: the barrier keeps each chaining word one stored value, so the optimizer cannot
        // fold the addition into the rounds of the next block.
        *state_word = bittensor_timing::opaque_u32(state_word.wrapping_add(work_word));
    }
    if scrub == Scrub::Wipe {
        wipe::u32s(&mut schedule);
    }
}

/// Runs the initial 16 SHA-256 rounds directly from the block words.
#[cfg(target_pointer_width = "64")]
const fn sha256_initial_period(
    constants: &[u32; SCHEDULE_WORDS],
    schedule: &[u32; SCHEDULE_WORDS],
    work: &mut [u32; CHAINING_WORDS],
) {
    let [k0, k1, k2, k3, k4, k5, k6, k7, k8, k9, k10, k11, k12, k13, k14, k15] = *constants;
    let [w0, w1, w2, w3, w4, w5, w6, w7, w8, w9, w10, w11, w12, w13, w14, w15] = *schedule;
    sha256_round_group(
        &[
            k0.wrapping_add(w0),
            k1.wrapping_add(w1),
            k2.wrapping_add(w2),
            k3.wrapping_add(w3),
            k4.wrapping_add(w4),
            k5.wrapping_add(w5),
            k6.wrapping_add(w6),
            k7.wrapping_add(w7),
        ],
        work,
    );
    sha256_round_group(
        &[
            k8.wrapping_add(w8),
            k9.wrapping_add(w9),
            k10.wrapping_add(w10),
            k11.wrapping_add(w11),
            k12.wrapping_add(w12),
            k13.wrapping_add(w13),
            k14.wrapping_add(w14),
            k15.wrapping_add(w15),
        ],
        work,
    );
}

/// Runs one extended 16-round SHA-256 period with compile-time constant schedule slots `0..16`.
#[cfg(target_pointer_width = "64")]
fn sha256_extended_period(
    constants: &[u32; SCHEDULE_WORDS],
    schedule: &mut [u32; SCHEDULE_WORDS],
    work: &mut [u32; CHAINING_WORDS],
) {
    let [k0, k1, k2, k3, k4, k5, k6, k7, k8, k9, k10, k11, k12, k13, k14, k15] = *constants;
    let w0 = sha256_schedule(0, schedule);
    let w1 = sha256_schedule(1, schedule);
    let w2 = sha256_schedule(2, schedule);
    let w3 = sha256_schedule(3, schedule);
    let w4 = sha256_schedule(4, schedule);
    let w5 = sha256_schedule(5, schedule);
    let w6 = sha256_schedule(6, schedule);
    let w7 = sha256_schedule(7, schedule);
    sha256_round_group(
        &[
            k0.wrapping_add(w0),
            k1.wrapping_add(w1),
            k2.wrapping_add(w2),
            k3.wrapping_add(w3),
            k4.wrapping_add(w4),
            k5.wrapping_add(w5),
            k6.wrapping_add(w6),
            k7.wrapping_add(w7),
        ],
        work,
    );
    let w8 = sha256_schedule(8, schedule);
    let w9 = sha256_schedule(9, schedule);
    let w10 = sha256_schedule(10, schedule);
    let w11 = sha256_schedule(11, schedule);
    let w12 = sha256_schedule(12, schedule);
    let w13 = sha256_schedule(13, schedule);
    let w14 = sha256_schedule(14, schedule);
    let w15 = sha256_schedule(15, schedule);
    sha256_round_group(
        &[
            k8.wrapping_add(w8),
            k9.wrapping_add(w9),
            k10.wrapping_add(w10),
            k11.wrapping_add(w11),
            k12.wrapping_add(w12),
            k13.wrapping_add(w13),
            k14.wrapping_add(w14),
            k15.wrapping_add(w15),
        ],
        work,
    );
}

/// Runs one SHA-256 round with statically assigned role references.
#[cfg(target_pointer_width = "64")]
const fn sha256_round(roles: [&mut u32; CHAINING_WORDS], addend: u32) {
    let [va, vb, vc, vd, ve, vf, vg, vh] = roles;
    let [e1, e2, e3] = SHA256_BIG_SIGMA1;
    let sum1 = ve.rotate_right(e1) ^ ve.rotate_right(e2) ^ ve.rotate_right(e3);
    let choice = *vg ^ (*ve & (*vf ^ *vg));
    *vh = vh.wrapping_add(sum1).wrapping_add(choice).wrapping_add(addend);
    *vd = vd.wrapping_add(*vh);
    let [a1, a2, a3] = SHA256_BIG_SIGMA0;
    let sum0 = va.rotate_right(a1) ^ va.rotate_right(a2) ^ va.rotate_right(a3);
    let majority = (*va & (*vb | *vc)) | (*vb & *vc);
    *vh = vh.wrapping_add(sum0).wrapping_add(majority);
}

/// Runs eight SHA-256 rounds, rotating roles statically across registers.
#[cfg(target_pointer_width = "64")]
const fn sha256_round_group(addends: &[u32; CHAINING_WORDS], work: &mut [u32; CHAINING_WORDS]) {
    let [a0, a1, a2, a3, a4, a5, a6, a7] = *addends;
    let [v0, v1, v2, v3, v4, v5, v6, v7] = work;
    sha256_round(
        [&mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4, &mut *v5, &mut *v6, &mut *v7],
        a0,
    );
    sha256_round(
        [&mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4, &mut *v5, &mut *v6],
        a1,
    );
    sha256_round(
        [&mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4, &mut *v5],
        a2,
    );
    sha256_round(
        [&mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3, &mut *v4],
        a3,
    );
    sha256_round(
        [&mut *v4, &mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2, &mut *v3],
        a4,
    );
    sha256_round(
        [&mut *v3, &mut *v4, &mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1, &mut *v2],
        a5,
    );
    sha256_round(
        [&mut *v2, &mut *v3, &mut *v4, &mut *v5, &mut *v6, &mut *v7, &mut *v0, &mut *v1],
        a6,
    );
    sha256_round([v1, v2, v3, v4, v5, v6, v7, v0], a7);
}

/// Compresses one block into the SHA-256 chaining value on 32-bit targets, wiping the temporary
/// schedule unconditionally so no `scrub` argument occupies a register across the 64-round loop.
#[cfg(not(target_pointer_width = "64"))]
#[inline]
fn sha256_compress(
    block: &[u8; SHA256_BLOCK_BYTES],
    state: &mut [u32; CHAINING_WORDS],
    _scrub: Scrub,
) {
    sha256_compress_32(block, state);
}

/// Compresses one block into the SHA-256 chaining value on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
fn sha256_compress_32(block: &[u8; SHA256_BLOCK_BYTES], state: &mut [u32; CHAINING_WORDS]) {
    let mut schedule = [0_u32; SCHEDULE_WORDS];
    let (chunks, _) = block.as_chunks::<{ size_of::<u32>() }>();
    // reason: a block holds `SCHEDULE_WORDS` words, by the types of both sides.
    for (slot, chunk) in schedule.iter_mut().zip(chunks) {
        *slot = u32::from_be_bytes(*chunk);
    }
    let mut work = *state;
    // reason: one loop avoids duplicating `sha256_round_at` across two loops on 32-bit.
    for (round, constant) in (0_usize..).zip(&SHA256_ROUND_CONSTANTS) {
        let message = if round < SCHEDULE_WORDS {
            block::wrapped(&schedule, round)
        } else {
            sha256_schedule(round, &mut schedule)
        };
        sha256_round_at(round, constant.wrapping_add(message), &mut work);
    }
    // reason: both sides hold the eight words of the chaining value, by their types.
    for (state_word, work_word) in state.iter_mut().zip(work) {
        // reason: the barrier keeps each chaining word one stored value, so the optimizer cannot
        // fold the addition into the rounds of the next block.
        *state_word = bittensor_timing::opaque_u32(state_word.wrapping_add(work_word));
    }
    wipe::u32s(&mut schedule);
}

/// Runs `round` over the working variables `work` with `addend`, the round constant plus the
/// message word; the roles `a` to `h` move over the variables by index.
// reason: moving the roles by index rather than the eight variables takes the frame of
// `sha256_compress` on Cortex-M33 from 188 to 136 bytes, for 48 bytes of code.
#[cfg(not(target_pointer_width = "64"))]
fn sha256_round_at(round: usize, addend: u32, work: &mut [u32; CHAINING_WORDS]) {
    let mut roles = [0_u32; CHAINING_WORDS];
    // reason: both arrays hold the eight working variables.
    for (offset, role) in (0_usize..).zip(roles.iter_mut()) {
        *role = rounds_compact::role_value(work, offset, round);
    }
    let [va, vb, vc, vd, ve, vf, vg, vh] = roles;
    let [e1, e2, e3] = SHA256_BIG_SIGMA1;
    let sum1 = ve.rotate_right(e1) ^ ve.rotate_right(e2) ^ ve.rotate_right(e3);
    let choice = vg ^ (ve & (vf ^ vg));
    let first = vh.wrapping_add(sum1).wrapping_add(choice).wrapping_add(addend);
    let [a1, a2, a3] = SHA256_BIG_SIGMA0;
    let sum0 = va.rotate_right(a1) ^ va.rotate_right(a2) ^ va.rotate_right(a3);
    let majority = (va & (vb | vc)) | (vb & vc);
    rounds_compact::store_role(rounds_compact::ROLE_D, round, vd.wrapping_add(first), work);
    rounds_compact::store_role(
        rounds_compact::ROLE_H,
        round,
        first.wrapping_add(sum0).wrapping_add(majority),
        work,
    );
}

/// Extends the SHA-256 message schedule in its ring to `round`, and returns the new word.
fn sha256_schedule(round: usize, words: &mut [u32; SCHEDULE_WORDS]) -> u32 {
    let sigma0_word = block::wrapped(words, round.wrapping_add(SIGMA0_DISTANCE));
    let sigma1_word = block::wrapped(words, round.wrapping_add(SIGMA1_DISTANCE));
    let [r1, r2] = SHA256_SMALL_SIGMA0;
    let sigma0 = sigma0_word.rotate_right(r1)
        ^ sigma0_word.rotate_right(r2)
        ^ (sigma0_word >> SHA256_SMALL_SIGMA0_SHIFT);
    let [r3, r4] = SHA256_SMALL_SIGMA1;
    let sigma1 = sigma1_word.rotate_right(r3)
        ^ sigma1_word.rotate_right(r4)
        ^ (sigma1_word >> SHA256_SMALL_SIGMA1_SHIFT);
    let addend = block::wrapped(words, round.wrapping_add(ADDEND_DISTANCE));
    let word =
        block::wrapped(words, round).wrapping_add(sigma0).wrapping_add(addend).wrapping_add(sigma1);
    if let Some(slot) = words.get_mut(round & RING_MASK) {
        *slot = word;
    }
    word
}

/// Compresses one block into the SHA-512 chaining value.
fn sha512_compress(
    block: &[u8; SHA512_BLOCK_BYTES],
    state: &mut [u64; CHAINING_WORDS],
    scrub: Scrub,
) {
    let mut words = [0_u64; SCHEDULE_WORDS];
    let (chunks, _) = block.as_chunks::<{ size_of::<u64>() }>();
    // reason: a block holds `SCHEDULE_WORDS` words, by the types of both sides.
    for (word, chunk) in words.iter_mut().zip(chunks) {
        *word = u64::from_be_bytes(*chunk);
    }
    sha512_compress_words_with(&mut words, state, scrub);
    if scrub == Scrub::Wipe {
        wipe::u64s(&mut words);
    }
}

/// Compresses one block into `state`, wiping temporary compression state before returning.
pub(crate) fn sha512_compress_block_in_timing(
    block: &[u8; SHA512_BLOCK_BYTES],
    state: &mut [u64; CHAINING_WORDS],
) {
    sha512_compress(block, state, Scrub::Wipe);
}

/// Compresses one pre-loaded 16-word message schedule into the SHA-512 chaining value.
pub(crate) fn sha512_compress_words(
    words: &mut [u64; SCHEDULE_WORDS],
    state: &mut [u64; CHAINING_WORDS],
) {
    sha512_compress_words_with(words, state, Scrub::Wipe);
}

/// Compresses one pre-loaded 16-word message schedule into `state`, wiping temporary working
/// state when `scrub` is [`Scrub::Wipe`].
fn sha512_compress_words_with(
    words: &mut [u64; SCHEDULE_WORDS],
    state: &mut [u64; CHAINING_WORDS],
    scrub: Scrub,
) {
    // The 32-bit split-word schedule folds directly into `state` without a duplicate 64-byte
    // `work` buffer; on 64-bit targets the unrolled rounds are faster and compact rounds smaller.
    if cfg!(target_pointer_width = "32") {
        rounds32::rounds(words, state, scrub);
        return;
    }
    let mut work = *state;
    if cfg!(target_os = "none") {
        rounds_compact::rounds(words, &mut work);
    } else {
        rounds::rounds(words, &mut work);
    }
    // reason: both sides hold the eight words of the chaining value, by their types.
    for (state_word, work_word) in state.iter_mut().zip(work) {
        // reason: as in SHA-256, the barrier keeps each chaining word one stored value.
        *state_word = bittensor_timing::opaque_u64(state_word.wrapping_add(work_word));
    }
    if cfg!(target_os = "none") && scrub == Scrub::Wipe {
        wipe::u64s(&mut work);
    }
}

/// One SHA-512 round, whose `addend` is the round constant plus the message word. The roles `a` to `h` rotate over the working variables from round to
/// round, so that no value moves.
const fn sha512_round(roles: [&mut u64; CHAINING_WORDS], addend: u64) {
    let [va, vb, vc, vd, ve, vf, vg, vh] = roles;
    let [e1, e2, e3] = SHA512_BIG_SIGMA1;
    let sum1 = ve.rotate_right(e1) ^ ve.rotate_right(e2) ^ ve.rotate_right(e3);
    let choice = *vg ^ (*ve & (*vf ^ *vg));
    *vh = vh.wrapping_add(sum1).wrapping_add(choice).wrapping_add(addend);
    *vd = vd.wrapping_add(*vh);
    let [a1, a2, a3] = SHA512_BIG_SIGMA0;
    let sum0 = va.rotate_right(a1) ^ va.rotate_right(a2) ^ va.rotate_right(a3);
    let majority = (*va & (*vb | *vc)) | (*vb & *vc);
    *vh = vh.wrapping_add(sum0).wrapping_add(majority);
}

/// Extends the SHA-512 message schedule in its ring at `round` and returns the new word.
fn sha512_extend(round: usize, words: &mut [u64; SCHEDULE_WORDS]) -> u64 {
    let sigma0_word = ring_word(words, round.wrapping_add(SIGMA0_DISTANCE));
    let sigma1_word = ring_word(words, round.wrapping_add(SIGMA1_DISTANCE));
    let [r1, r2] = SHA512_SMALL_SIGMA0;
    let sigma0 = sigma0_word.rotate_right(r1)
        ^ sigma0_word.rotate_right(r2)
        ^ (sigma0_word >> SHA512_SMALL_SIGMA0_SHIFT);
    let [r3, r4] = SHA512_SMALL_SIGMA1;
    let sigma1 = sigma1_word.rotate_right(r3)
        ^ sigma1_word.rotate_right(r4)
        ^ (sigma1_word >> SHA512_SMALL_SIGMA1_SHIFT);
    let addend = ring_word(words, round.wrapping_add(ADDEND_DISTANCE));
    let word =
        ring_word(words, round).wrapping_add(sigma0).wrapping_add(addend).wrapping_add(sigma1);
    if let Some(slot) = words.get_mut(round & RING_MASK) {
        *slot = word;
    }
    word
}

/// The schedule word at `position` of the ring.
fn ring_word(words: &[u64; SCHEDULE_WORDS], position: usize) -> u64 {
    block::wrapped(words, position)
}

/// Writes the leading 6 words of the SHA-384 chaining value as the 48-byte digest.
// reason: one out-of-line copy serves every 48-byte SHA-384 digest caller, keeping callers small.
#[inline(never)]
fn write_sha384_digest(state: &[u64; CHAINING_WORDS], output: &mut [u8; SHA384_DIGEST_BYTES]) {
    let (words, _) = output.as_chunks_mut::<{ size_of::<u64>() }>();
    // reason: 48 bytes hold 6 big-endian 64-bit words, the leading 6 of 8 chaining words.
    for (word, value) in words.iter_mut().zip(state) {
        *word = value.to_be_bytes();
    }
}

/// Writes the SHA-512 chaining value as the digest.
// reason: one out-of-line copy serves every 64-byte SHA-512 digest caller, keeping callers small.
#[inline(never)]
pub(crate) fn write_sha512_digest(
    state: &[u64; CHAINING_WORDS],
    output: &mut [u8; SHA512_DIGEST_BYTES],
) {
    let (words, _) = output.as_chunks_mut::<{ size_of::<u64>() }>();
    // reason: the digest holds one word per word of the chaining value, by their types.
    for (word, value) in words.iter_mut().zip(state) {
        *word = value.to_be_bytes();
    }
}

#[cfg(test)]
mod tests {
    use core::{array, slice};

    use super::*;

    #[test]
    fn finalize_wipes_the_state() {
        let mut sha256 = Sha256::EMPTY;
        sha256.update(b"secret");
        sha256.finalize(&mut [0; SHA256_DIGEST_BYTES]);
        assert_eq!(sha256.state, [0; CHAINING_WORDS]);
        assert_eq!(sha256.pending.input(), []);
        assert_eq!(sha256.message_len, 0);

        let mut sha384 = Sha384::EMPTY;
        sha384.update(b"secret");
        sha384.finalize(&mut [0; SHA384_DIGEST_BYTES]);
        assert_eq!(sha384.inner.state, [0; CHAINING_WORDS]);
        assert_eq!(sha384.inner.pending.input(), []);
        assert_eq!(sha384.inner.message_len, 0);

        let mut sha512 = Sha512::EMPTY;
        sha512.update(b"secret");
        sha512.finalize(&mut [0; SHA512_DIGEST_BYTES]);
        assert_eq!(sha512.state, [0; CHAINING_WORDS]);
        assert_eq!(sha512.pending.input(), []);
        assert_eq!(sha512.message_len, 0);
    }

    #[test]
    fn sha384_matches_fips_180_4_known_answers() {
        let vectors: [(&[u8], [u8; SHA384_DIGEST_BYTES]); 3] = [
            (
                b"",
                [
                    0x38, 0xB0, 0x60, 0xA7, 0x51, 0xAC, 0x96, 0x38, 0x4C, 0xD9, 0x32, 0x7E, 0xB1,
                    0xB1, 0xE3, 0x6A, 0x21, 0xFD, 0xB7, 0x11, 0x14, 0xBE, 0x07, 0x43, 0x4C, 0x0C,
                    0xC7, 0xBF, 0x63, 0xF6, 0xE1, 0xDA, 0x27, 0x4E, 0xDE, 0xBF, 0xE7, 0x6F, 0x65,
                    0xFB, 0xD5, 0x1A, 0xD2, 0xF1, 0x48, 0x98, 0xB9, 0x5B,
                ],
            ),
            (
                b"abc",
                [
                    0xCB, 0x00, 0x75, 0x3F, 0x45, 0xA3, 0x5E, 0x8B, 0xB5, 0xA0, 0x3D, 0x69, 0x9A,
                    0xC6, 0x50, 0x07, 0x27, 0x2C, 0x32, 0xAB, 0x0E, 0xDE, 0xD1, 0x63, 0x1A, 0x8B,
                    0x60, 0x5A, 0x43, 0xFF, 0x5B, 0xED, 0x80, 0x86, 0x07, 0x2B, 0xA1, 0xE7, 0xCC,
                    0x23, 0x58, 0xBA, 0xEC, 0xA1, 0x34, 0xC8, 0x25, 0xA7,
                ],
            ),
            (
                b"abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmnoijklmnopjklmnopqklmnopqrlmnopqrsmnopqrstnopqrstu",
                [
                    0x09, 0x33, 0x0C, 0x33, 0xF7, 0x11, 0x47, 0xE8, 0x3D, 0x19, 0x2F, 0xC7, 0x82,
                    0xCD, 0x1B, 0x47, 0x53, 0x11, 0x1B, 0x17, 0x3B, 0x3B, 0x05, 0xD2, 0x2F, 0xA0,
                    0x80, 0x86, 0xE3, 0xB0, 0xF7, 0x12, 0xFC, 0xC7, 0xC7, 0x1A, 0x55, 0x7E, 0x2D,
                    0xB9, 0x66, 0xC3, 0xE9, 0xFA, 0x91, 0x74, 0x60, 0x39,
                ],
            ),
        ];
        for (input, expected) in vectors {
            let mut digest = [0; SHA384_DIGEST_BYTES];
            Sha384::hash(input, &mut digest);
            assert_eq!(digest, expected);
            let mut public = [0; SHA384_DIGEST_BYTES];
            Sha384::hash_public(input, &mut public);
            assert_eq!(public, expected);
        }
    }

    #[test]
    fn hash32_matches_the_streaming_digest() {
        let seed: [u8; SEED_BYTES] = array::from_fn(|index| index.to_le_bytes()[0]);
        let mut expected = [0; SHA512_DIGEST_BYTES];
        let mut state = Sha512::EMPTY;
        state.update(&seed);
        state.finalize(&mut expected);
        let mut digest = [0; SHA512_DIGEST_BYTES];
        Sha512::hash32(&seed, &mut digest);
        assert_eq!(digest, expected);
    }

    #[test]
    fn the_padding_spills_into_a_block_of_its_own_exactly_when_the_length_does_not_fit() {
        for len in 0..=(2 * SHA512_BLOCK_BYTES) {
            let input = [0x61; 2 * SHA512_BLOCK_BYTES];
            let mut whole = [0; SHA512_DIGEST_BYTES];
            Sha512::hash(&input[..len], &mut whole);
            let mut state = Sha512::EMPTY;
            for byte in &input[..len] {
                state.update(slice::from_ref(byte));
            }
            let mut bytewise = [0; SHA512_DIGEST_BYTES];
            state.finalize(&mut bytewise);
            assert_eq!(whole, bytewise, "length {len}");
        }
    }
}
