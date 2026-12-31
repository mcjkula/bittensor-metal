//! FIPS 205 `SLH-DSA-SHAKE-128s` address (`ADRS`) and direct SHAKE256 tweakable hash primitives.

use zeroize::{Zeroize, Zeroizing};

use crate::hash::keccak::{self, Shake256};
use crate::wipe;

/// Security parameter `n` in bytes for `SLH-DSA-SHAKE-128s`.
pub(crate) const N: usize = 16;

/// Hypertree layers `d`.
pub(crate) const LAYERS: usize = 7;

/// Height `h'` of each XMSS subtree (`h / d = 63 / 7`).
pub(crate) const H_PRIME: usize = 9;

/// Height `h'` as `u32` shift amount (`9`).
pub(crate) const H_PRIME_BITS: u32 = 9;

/// Leaves per XMSS subtree (`2^9 = 512`).
pub(crate) const XMSS_LEAVES: u32 = 1 << H_PRIME_BITS;

/// Height `a` of each FORS Merkle tree.
pub(crate) const FORS_A: usize = 12;

/// Height `a` as `u32` shift amount (`12`).
pub(crate) const FORS_A_BITS: u32 = 12;

/// Leaves per FORS Merkle tree (`2^12 = 4,096`).
pub(crate) const FORS_LEAVES: u32 = 1 << FORS_A_BITS;

/// Number of FORS Merkle trees `k`.
pub(crate) const FORS_K: usize = 14;

/// Number of WOTS+ chains (`len = len1 + len2 = 32 + 3 = 35`), stored as one byte per digit.
pub(crate) const WOTS_DIGITS_BYTES: usize = 35;

/// Number of 32-bit words in an `ADRS` (`32 / 4 = 8`).
const ADRS_WORDS: usize = 8;

/// Starting Keccak lane index where `ADRS` is loaded after 16-byte `PK.seed`.
const ADRS_LANE_START: usize = 2;

/// Exclusive ending Keccak lane index of `ADRS` (`2 + 4 = 6`).
const ADRS_LANE_END: usize = 6;

/// Bytes of the `H_msg` digest (`m = 30`).
pub(crate) const DIGEST_BYTES: usize = 30;

/// Bytes of the FORS message digest `md` (`ceil(14 * 12 / 8) = 21`).
pub(crate) const FORS_MD_BYTES: usize = 21;

/// Bytes of `ADRS`.
const ADRS_BYTES: usize = 32;

/// SHAKE256 domain-separation suffix byte (`0x1F`).
const SHAKE_SUFFIX: u64 = 0x1F;

/// Final Keccak padding bit at the top of SHAKE256's 17th rate lane (`lane 16`).
const KECCAK_FINAL_BIT: u64 = 1_u64 << 63_u32;

/// SHAKE256 rate in 64-bit lanes (`136 / 8 = 17`).
const SHAKE256_RATE_LANES: usize = 17;

/// FIPS 205 Table 1 ADRS type: WOTS+ hash address (`0`).
pub(crate) const ADRS_WOTS_HASH: u32 = 0;

/// FIPS 205 Table 1 ADRS type: WOTS+ public key compression (`1`).
pub(crate) const ADRS_WOTS_PK: u32 = 1;

/// FIPS 205 Table 1 ADRS type: XMSS hash tree (`2`).
pub(crate) const ADRS_TREE: u32 = 2;

/// FIPS 205 Table 1 ADRS type: FORS tree (`3`).
pub(crate) const ADRS_FORS_TREE: u32 = 3;

/// FIPS 205 Table 1 ADRS type: FORS tree roots compression (`4`).
pub(crate) const ADRS_FORS_ROOTS: u32 = 4;

/// FIPS 205 Table 1 ADRS type: WOTS+ key generation (`5`).
pub(crate) const ADRS_WOTS_PRF: u32 = 5;

/// FIPS 205 Table 1 ADRS type: FORS key generation (`6`).
pub(crate) const ADRS_FORS_PRF: u32 = 6;

/// Zeroized 25-lane Keccak state for secret single-block SHAKE256 evaluations.
struct SecretLanes {
    /// Raw Keccak-f[1600] lanes.
    lanes: [u64; keccak::LANES],
}

impl SecretLanes {
    /// An all-zero Keccak state.
    const ZERO: Self = Self { lanes: [0_u64; keccak::LANES] };
}

impl Zeroize for SecretLanes {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::u64s(&mut self.lanes);
    }
}

/// 32-byte FIPS 205 domain-separation address (`ADRS`) stored as eight big-endian 32-bit words.
#[derive(Clone, Copy)]
pub(crate) struct Adrs {
    /// Big-endian 32-bit words `0..8` matching FIPS 205 Section 4.2.
    words: [u32; ADRS_WORDS],
}

impl Adrs {
    /// The all-zero 32-byte address.
    pub(crate) const ZERO: Self = Self { words: [0_u32; ADRS_WORDS] };

    /// Returns the key-pair address (`word 5`).
    pub(crate) const fn key_pair(&self) -> u32 {
        self.words[5]
    }

    /// Serializes this address to its 32-byte big-endian wire encoding.
    pub(crate) const fn encode(&self) -> [u8; ADRS_BYTES] {
        let [a0, a1, a2, a3] = self.words[0].to_be_bytes();
        let [b0, b1, b2, b3] = self.words[1].to_be_bytes();
        let [c0, c1, c2, c3] = self.words[2].to_be_bytes();
        let [d0, d1, d2, d3] = self.words[3].to_be_bytes();
        let [e0, e1, e2, e3] = self.words[4].to_be_bytes();
        let [f0, f1, f2, f3] = self.words[5].to_be_bytes();
        let [g0, g1, g2, g3] = self.words[6].to_be_bytes();
        let [h0, h1, h2, h3] = self.words[7].to_be_bytes();
        [
            a0, a1, a2, a3, b0, b1, b2, b3, c0, c1, c2, c3, d0, d1, d2, d3, e0, e1, e2, e3, f0, f1,
            f2, f3, g0, g1, g2, g3, h0, h1, h2, h3,
        ]
    }

    /// Writes the hypertree layer address (`word 0`).
    pub(crate) const fn write_layer(&mut self, layer: u32) {
        self.words[0] = layer;
    }

    /// Writes the 96-bit tree address from a 64-bit index (`word 1 = 0`, `words 2..4 = tree`).
    pub(crate) const fn write_tree(&mut self, tree: u64) {
        let [b0, b1, b2, b3, b4, b5, b6, b7] = tree.to_be_bytes();
        self.words[1] = 0;
        self.words[2] = u32::from_be_bytes([b0, b1, b2, b3]);
        self.words[3] = u32::from_be_bytes([b4, b5, b6, b7]);
    }

    /// Writes the ADRS type (`word 4`) and clears words `5..8` (`setTypeAndClear`).
    pub(crate) const fn write_type_and_clear(&mut self, kind: u32) {
        self.words[4] = kind;
        self.words[5] = 0;
        self.words[6] = 0;
        self.words[7] = 0;
    }

    /// Writes the key-pair address (`word 5`).
    pub(crate) const fn write_key_pair(&mut self, key_pair: u32) {
        self.words[5] = key_pair;
    }

    /// Writes the WOTS+ chain address (`word 6`).
    pub(crate) const fn write_chain(&mut self, chain: u32) {
        self.words[6] = chain;
    }

    /// Writes the WOTS+ hash address (`word 7`).
    pub(crate) const fn write_hash(&mut self, hash: u32) {
        self.words[7] = hash;
    }

    /// Writes the Merkle tree height (`word 6`).
    pub(crate) const fn write_tree_height(&mut self, height: u32) {
        self.words[6] = height;
    }

    /// Writes the Merkle tree node index (`word 7`).
    pub(crate) const fn write_tree_index(&mut self, index: u32) {
        self.words[7] = index;
    }
}

/// Loads `pk_seed` (16 bytes) and `adrs` (32 bytes) into lanes `0..6` of a zeroed Keccak state.
fn load_prefix(pk_seed: [u8; N], adrs: &Adrs, lanes: &mut [u64; keccak::LANES]) {
    let [p0, p1] = split_lanes_16(pk_seed);
    lanes[0] = p0;
    lanes[1] = p1;
    let adrs_bytes = adrs.encode();
    let (adrs_chunks, _) = adrs_bytes.as_chunks::<8>();
    // reason: `adrs_chunks` has 4 eight-byte words matching `lanes[2..6]`.
    for (slot, &word) in lanes[ADRS_LANE_START..ADRS_LANE_END].iter_mut().zip(adrs_chunks) {
        *slot = u64::from_le_bytes(word);
    }
}

/// Splits a 16-byte block into two little-endian `u64` Keccak lanes.
const fn split_lanes_16(bytes: [u8; N]) -> [u64; 2] {
    let [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15] = bytes;
    [
        u64::from_le_bytes([b0, b1, b2, b3, b4, b5, b6, b7]),
        u64::from_le_bytes([b8, b9, b10, b11, b12, b13, b14, b15]),
    ]
}

/// Extracts the first 16 bytes from lanes `0..2` of a permuted Keccak state.
const fn read_node_16(lanes: &[u64; keccak::LANES]) -> [u8; N] {
    let [b0, b1, b2, b3, b4, b5, b6, b7] = lanes[0].to_le_bytes();
    let [b8, b9, b10, b11, b12, b13, b14, b15] = lanes[1].to_le_bytes();
    [b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12, b13, b14, b15]
}

/// Evaluates `SHAKE256(pk_seed || adrs || block, 16)` under `permute_secret` (covers `PRF` and
/// secret-input `F`).
pub(crate) fn f_or_prf_secret(pk_seed: [u8; N], adrs: &Adrs, block: [u8; N]) -> [u8; N] {
    let mut state = Zeroizing::new(SecretLanes::ZERO);
    load_prefix(pk_seed, adrs, &mut state.lanes);
    let [m0, m1] = split_lanes_16(block);
    state.lanes[6] = m0;
    state.lanes[7] = m1;
    state.lanes[8] = SHAKE_SUFFIX;
    state.lanes[SHAKE256_RATE_LANES - 1] |= KECCAK_FINAL_BIT;
    keccak::permute_secret(&mut state.lanes);
    read_node_16(&state.lanes)
}

/// Evaluates `F(pk_seed, adrs, block) = SHAKE256(pk_seed || adrs || block, 16)` on public inputs.
pub(crate) fn f_public(pk_seed: [u8; N], adrs: &Adrs, block: [u8; N]) -> [u8; N] {
    let mut lanes = [0_u64; keccak::LANES];
    load_prefix(pk_seed, adrs, &mut lanes);
    let [m0, m1] = split_lanes_16(block);
    lanes[6] = m0;
    lanes[7] = m1;
    lanes[8] = SHAKE_SUFFIX;
    lanes[SHAKE256_RATE_LANES - 1] |= KECCAK_FINAL_BIT;
    keccak::permute_public(&mut lanes);
    read_node_16(&lanes)
}

/// Evaluates `H(pk_seed, adrs, left || right) = SHAKE256(pk_seed || adrs || left || right, 16)`
/// under `permute_secret`.
pub(crate) fn h_secret(pk_seed: [u8; N], adrs: &Adrs, left: [u8; N], right: [u8; N]) -> [u8; N] {
    let mut state = Zeroizing::new(SecretLanes::ZERO);
    load_prefix(pk_seed, adrs, &mut state.lanes);
    let [l0, l1] = split_lanes_16(left);
    let [r0, r1] = split_lanes_16(right);
    state.lanes[6] = l0;
    state.lanes[7] = l1;
    state.lanes[8] = r0;
    state.lanes[9] = r1;
    state.lanes[10] = SHAKE_SUFFIX;
    state.lanes[SHAKE256_RATE_LANES - 1] |= KECCAK_FINAL_BIT;
    keccak::permute_secret(&mut state.lanes);
    read_node_16(&state.lanes)
}

/// Evaluates `H(pk_seed, adrs, left || right)` on public inputs.
pub(crate) fn h_public(pk_seed: [u8; N], adrs: &Adrs, left: [u8; N], right: [u8; N]) -> [u8; N] {
    let mut lanes = [0_u64; keccak::LANES];
    load_prefix(pk_seed, adrs, &mut lanes);
    let [l0, l1] = split_lanes_16(left);
    let [r0, r1] = split_lanes_16(right);
    lanes[6] = l0;
    lanes[7] = l1;
    lanes[8] = r0;
    lanes[9] = r1;
    lanes[10] = SHAKE_SUFFIX;
    lanes[SHAKE256_RATE_LANES - 1] |= KECCAK_FINAL_BIT;
    keccak::permute_public(&mut lanes);
    read_node_16(&lanes)
}

/// Starts a streaming secret `T_l(pk_seed, adrs, ...)` SHAKE256 absorption.
pub(crate) fn t_init_secret(pk_seed: [u8; N], adrs: &Adrs) -> Zeroizing<Shake256> {
    let mut xof = Zeroizing::new(Shake256::EMPTY);
    xof.update(&pk_seed);
    xof.update(&adrs.encode());
    xof
}

/// Finalizes a streaming secret `T_l` absorption into a 16-byte root.
pub(crate) fn t_finish_secret(mut xof: Zeroizing<Shake256>) -> [u8; N] {
    let mut reader = Zeroizing::new(xof.reader());
    let mut output = [0_u8; N];
    reader.squeeze(&mut output);
    output
}

/// Starts a streaming public `T_l(pk_seed, adrs, ...)` SHAKE256 absorption.
pub(crate) fn t_init_public(pk_seed: [u8; N], adrs: &Adrs) -> Shake256 {
    let mut xof = Shake256::EMPTY;
    xof.update_public(&pk_seed);
    xof.update_public(&adrs.encode());
    xof
}

/// Finalizes a streaming public `T_l` absorption into a 16-byte root.
pub(crate) fn t_finish_public(mut xof: Shake256) -> [u8; N] {
    let mut reader = xof.reader_public();
    let mut output = [0_u8; N];
    reader.squeeze_public(&mut output);
    output
}

/// Evaluates FIPS 205 pure-mode `PRF_msg(sk_prf, opt_rand, [0x00, |ctx|] || ctx || parts)`.
pub(crate) fn prf_msg_parts(
    sk_prf: [u8; N],
    opt_rand: [u8; N],
    ctx_len_byte: u8,
    context: &[u8],
    message_parts: &[&[u8]],
) -> [u8; N] {
    let mut xof = Zeroizing::new(Shake256::EMPTY);
    xof.update(&sk_prf);
    xof.update(&opt_rand);
    xof.update(&[0_u8, ctx_len_byte]);
    xof.update(context);
    for part in message_parts {
        xof.update(part);
    }
    let mut reader = Zeroizing::new(xof.reader());
    let mut output = [0_u8; N];
    reader.squeeze(&mut output);
    output
}

/// Evaluates FIPS 205 pure-mode `H_msg(randomness, pk_seed, pk_root, [0x00, |ctx|] || ctx || parts)`.
pub(crate) fn h_msg_parts_public(
    randomness: [u8; N],
    pk_seed: [u8; N],
    pk_root: [u8; N],
    ctx_len_byte: u8,
    context: &[u8],
    message_parts: &[&[u8]],
) -> [u8; DIGEST_BYTES] {
    let mut xof = Shake256::EMPTY;
    xof.update_public(&randomness);
    xof.update_public(&pk_seed);
    xof.update_public(&pk_root);
    xof.update_public(&[0_u8, ctx_len_byte]);
    xof.update_public(context);
    for part in message_parts {
        xof.update_public(part);
    }
    let mut reader = xof.reader_public();
    let mut digest = [0_u8; DIGEST_BYTES];
    reader.squeeze_public(&mut digest);
    digest
}
