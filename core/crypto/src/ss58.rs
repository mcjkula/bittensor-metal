//! SS58 addresses of 32-byte account identifiers: the network prefix in one or two bytes, the
//! account, and a two-byte BLAKE2b-512 checksum, written in base58 with the Bitcoin alphabet.
//!
//! Spec: the SS58 format of Substrate. Prefixes above 16,383 and the reserved prefixes 46 and 47
//! are rejected in both directions, and a two-byte prefix encoding of a value below 64 is not
//! canonical.

use core::error::Error;
use core::fmt;

use crate::cast;
use crate::hash::blake2b;

/// Bytes of an account identifier.
pub const ACCOUNT_ID_BYTES: usize = 32;

/// Bytes of the longest address: a two-byte prefix, the account and the checksum, in base58.
pub const MAX_ADDRESS_BYTES: usize = 50;

/// Bytes of the checksum.
const CHECKSUM_BYTES: usize = 2;

/// Bytes of the longest preimage: a two-byte prefix, the account and the checksum.
pub const MAX_PREIMAGE_BYTES: usize = 2 + ACCOUNT_ID_BYTES + CHECKSUM_BYTES;

/// Bytes of the shortest preimage: a one-byte prefix, the account and the checksum.
const MIN_PREIMAGE_BYTES: usize = 1 + ACCOUNT_ID_BYTES + CHECKSUM_BYTES;

/// The largest prefix, the largest value of 14 bits.
const MAX_PREFIX: u16 = 16_383;

/// The prefixes below this one take one byte.
const TWO_BYTE_PREFIX_START: u16 = 64;

/// The first byte above the two-byte prefix bytes.
const PREFIX_BYTE_END: u8 = 128;

/// The prefixes SS58 reserves.
const RESERVED_PREFIXES: [u16; 2] = [46, 47];

/// Bytes of a two-byte prefix.
const TWO_BYTE_PREFIX_BYTES: usize = 2;

/// The shift between the low six prefix bits and their place in the first byte.
const LOW_BITS_SHIFT: u32 = 2;

/// The shift between the two low prefix bits and their place in the second byte.
const HIGH_BITS_SHIFT: u32 = 6;

/// Bytes of the `BLAKE2b` digest whose front is the checksum.
const CHECKSUM_DIGEST_BYTES: usize = 64;

/// The bit that marks the first byte of a two-byte prefix.
const TWO_BYTE_MARK: u8 = 0b0100_0000;

/// The six bits of the low prefix byte that the first byte carries.
const LOW_SIX_BITS: u16 = 0x00FC;

/// The two low bits of the prefix that the second byte carries on top.
const LOW_TWO_BITS: u16 = 0b11;

/// The six low bits of the second byte, the upper prefix bits.
const SECOND_BYTE_UPPER: u8 = 0b0011_1111;

/// The text in front of the hashed preimage.
const HASH_PREFIX: &[u8] = b"SS58PRE";

/// The base58 digits, by value.
const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

/// Sentinel marking a non-base58 ASCII byte in [`DECODE_LUT`].
const INVALID_DIGIT: u8 = 0xFF;

/// ASCII lookup table mapping bytes `0..128` to their base58 digit value or [`INVALID_DIGIT`].
const DECODE_LUT: [u8; 128] = {
    let mut table = [INVALID_DIGIT; 128];
    let mut remaining: &[u8] = ALPHABET;
    let mut digit: u8 = 0;
    // Bound: each pass consumes one of the 58 alphabet bytes until `remaining` is empty.
    while let Some((&ch, rest)) = remaining.split_first() {
        let index = cast::widen_u32_to_usize(u32::from_le_bytes([ch, 0, 0, 0]));
        if let Some((_, [slot, ..])) = table.split_at_mut_checked(index) {
            *slot = digit;
        }
        digit = digit.wrapping_add(1);
        remaining = rest;
    }
    table
};

/// The digit of zero.
const ZERO_DIGIT: u8 = b'1';

/// The base of the digits.
const BASE: u32 = 58;

/// The digits produced per division: 58^5 is the largest power of 58 below 2^32.
const DIGITS_PER_DIVISION: usize = 5;

/// 58^5, the divisor of one round.
const BASE_POWER_U32: u32 = 656_356_768;

/// Exact Barrett reciprocal `ceil(2^92 / 58^5)` for division of any `x < 58^5 * 2^32`.
const BASE_POWER_RECIP: u128 = 0x68B2_C7AD_1A01_6AB5;

/// Right shift for [`BASE_POWER_RECIP`].
const BASE_POWER_RECIP_SHIFT: u32 = 92;

/// Exact Barrett reciprocal `ceil(2^37 / 58)` for division of any `group < 58^5`.
const BASE_RECIP: u64 = 0x8D3D_CB09;

/// Right shift for [`BASE_RECIP`].
const BASE_RECIP_SHIFT: u32 = 37;

/// Powers `58^k` for chunked decoding (`1..=10` on 64-bit, `1..=5` on 32-bit).
#[cfg(target_pointer_width = "64")]
const DECODE_POWERS: [u64; 10] = [
    58,
    3_364,
    195_112,
    11_316_496,
    656_356_768,
    38_068_692_544,
    2_207_984_167_552,
    128_063_081_718_016,
    7_427_658_739_644_928,
    430_804_206_899_405_824,
];

/// Powers `58^k` for chunked decoding on 32-bit targets.
#[cfg(not(target_pointer_width = "64"))]
const DECODE_POWERS: [u32; 5] = [58, 3_364, 195_112, 11_316_496, 656_356_768];

const _: () = assert!(BASE_POWER_U32 == BASE.pow(5), "BASE_POWER_U32 equals 58^5");

/// Bytes of one limb.
const LIMB_BYTES: usize = 4;

/// Limbs of the longest preimage.
const MAX_LIMBS: usize = MAX_PREIMAGE_BYTES.div_ceil(LIMB_BYTES);

/// The most digits the longest preimage encodes to before trimming: five digits carry more than
/// 29 bits.
const MAX_DIGITS: usize = (MAX_PREIMAGE_BYTES * 8 * DIGITS_PER_DIVISION).div_ceil(29);

/// Bits of a limb.
const LIMB_BITS: u32 = u32::BITS;

/// Bits of a byte.
const BYTE_BITS: u32 = u8::BITS;

/// Reasons an account identifier has no address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// The prefix exceeds 16,383 or is reserved.
    InvalidPrefix,
    /// The output is shorter than the address, which needs `required` bytes; the output is
    /// unchanged.
    OutputTooSmall {
        /// Bytes of the address.
        required: usize,
    },
}

impl fmt::Display for EncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidPrefix => f.write_str("SS58 network prefix is reserved or exceeds 16383"),
            Self::OutputTooSmall { required } => {
                write!(f, "SS58 output buffer needs {required} bytes")
            }
        }
    }
}

impl Error for EncodeError {}

/// Reasons an address decodes to no account identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The address is empty, too long, not base58, of the wrong length, not canonical, or its
    /// checksum does not match.
    InvalidAddress,
    /// The prefix is reserved, or its first byte names no prefix.
    InvalidPrefix,
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidAddress => "SS58 address encoding or checksum is invalid",
            Self::InvalidPrefix => "SS58 network prefix is reserved or malformed",
        })
    }
}

impl Error for DecodeError {}

/// The account identifier and the network prefix of an address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Decoded {
    /// The account identifier.
    pub account_id: [u8; ACCOUNT_ID_BYTES],
    /// The network prefix.
    pub prefix: u16,
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the address of `account_id` under `prefix` to the start of `address`, and returns its
/// length.
pub fn encode(
    account_id: &[u8; ACCOUNT_ID_BYTES],
    prefix: u16,
    address: &mut [u8],
) -> Result<usize, EncodeError> {
    let mut preimage = [0_u8; MAX_PREIMAGE_BYTES];
    let prefix_len = write_prefix(prefix, &mut preimage)?;
    let body_len = prefix_len.saturating_add(ACCOUNT_ID_BYTES);
    // reason: the prefix takes at most two of the 36 bytes, so the account fits behind it.
    for (slot, byte) in preimage.iter_mut().skip(prefix_len).zip(account_id) {
        *slot = *byte;
    }
    let checksum = checksum(preimage.get(..body_len).unwrap_or(&[]));
    // reason: the checksum fits behind the account, within the 36 bytes.
    for (slot, byte) in preimage.iter_mut().skip(body_len).zip(checksum) {
        *slot = byte;
    }
    let preimage_len = body_len.saturating_add(CHECKSUM_BYTES);
    encode_base58(preimage.get(..preimage_len).unwrap_or(&[]), address)
}

/// Decodes `address` to its account identifier and network prefix.
// reason: with the JSON-RPC request and btauth/1 encoders as further callers, keeping this out
// of line pushed `bt_crypto_ss58_decode` to 936 bytes of stack on Cortex-M33;
// inlined, it peaks at 880.
// laws: unverified -- iterates or splits byte slices via core::slice
#[inline]
pub fn decode(address: &[u8]) -> Result<Decoded, DecodeError> {
    let mut buffer = [0_u8; MAX_PREIMAGE_BYTES];
    let preimage = decode_base58(address, &mut buffer)?;
    if preimage.len() < MIN_PREIMAGE_BYTES {
        return Err(DecodeError::InvalidAddress);
    }
    let Some(&[first, second]) = preimage.first_chunk() else {
        return Err(DecodeError::InvalidAddress);
    };
    let (prefix, prefix_len) = decode_prefix(first, second)?;
    let body_len = prefix_len.saturating_add(ACCOUNT_ID_BYTES);
    if preimage.len() != body_len.saturating_add(CHECKSUM_BYTES) {
        return Err(DecodeError::InvalidAddress);
    }
    let Some((body, stored)) = preimage.split_at_checked(body_len) else {
        return Err(DecodeError::InvalidAddress);
    };
    if stored != checksum(body) {
        return Err(DecodeError::InvalidAddress);
    }
    let mut account_id = [0_u8; ACCOUNT_ID_BYTES];
    // reason: the body is the prefix and the 32 bytes of the account.
    for (slot, byte) in account_id.iter_mut().zip(body.iter().skip(prefix_len)) {
        *slot = *byte;
    }
    Ok(Decoded { account_id, prefix })
}

/// The checksum of a preimage body: the first two bytes of its salted BLAKE2b-512.
fn checksum(body: &[u8]) -> [u8; CHECKSUM_BYTES] {
    let mut output = [0_u8; CHECKSUM_BYTES];
    blake2b::Blake2b::<CHECKSUM_DIGEST_BYTES>::hash_parts_prefix_public(
        &[HASH_PREFIX, body],
        &mut output,
    );
    output
}

/// Whether SS58 reserves `prefix`.
fn reserved(prefix: u16) -> bool {
    RESERVED_PREFIXES.contains(&prefix)
}

/// Writes the encoding of `prefix` to the front of `preimage` and returns its length.
fn write_prefix(
    prefix: u16,
    preimage: &mut [u8; MAX_PREIMAGE_BYTES],
) -> Result<usize, EncodeError> {
    if prefix > MAX_PREFIX || reserved(prefix) {
        return Err(EncodeError::InvalidPrefix);
    }
    let [first, second, ..] = preimage;
    if prefix < TWO_BYTE_PREFIX_START {
        *first = low_byte(prefix);
        return Ok(1);
    }
    *first = low_byte((prefix & LOW_SIX_BITS) >> LOW_BITS_SHIFT) | TWO_BYTE_MARK;
    *second = low_byte(prefix >> BYTE_BITS) | (low_byte(prefix & LOW_TWO_BITS) << HIGH_BITS_SHIFT);
    Ok(TWO_BYTE_PREFIX_BYTES)
}

/// The prefix and its length that the first two preimage bytes encode.
fn decode_prefix(first: u8, second: u8) -> Result<(u16, usize), DecodeError> {
    let decoded = if u16::from(first) < TWO_BYTE_PREFIX_START {
        (u16::from(first), 1)
    } else if first < PREFIX_BYTE_END {
        let lower = (first << LOW_BITS_SHIFT) | (second >> HIGH_BITS_SHIFT);
        let upper = second & SECOND_BYTE_UPPER;
        let prefix = u16::from(lower) | (u16::from(upper) << BYTE_BITS);
        if prefix < TWO_BYTE_PREFIX_START {
            return Err(DecodeError::InvalidAddress);
        }
        (prefix, TWO_BYTE_PREFIX_BYTES)
    } else {
        return Err(DecodeError::InvalidPrefix);
    };
    let (prefix, _) = decoded;
    if reserved(prefix) {
        return Err(DecodeError::InvalidPrefix);
    }
    Ok(decoded)
}

/// The low byte of `value`.
const fn low_byte(value: u16) -> u8 {
    let [low, _] = value.to_le_bytes();
    low
}

/// Writes the base58 text of `preimage` to the front of `address` and returns its length.
// reason: separates `limbs`/`digits` from `checksum`'s 208-byte `Blake2b<64>` state in
// `ss58::encode` on Cortex-M33 so peak stack stays within budget.
#[inline(never)]
fn encode_base58(preimage: &[u8], address: &mut [u8]) -> Result<usize, EncodeError> {
    let mut limbs = [0_u32; MAX_LIMBS];
    let (head, words) = preimage.as_rchunks::<LIMB_BYTES>();
    let mut limb_slots = limbs.iter_mut();
    // reason: a preimage of at most 36 bytes has at most nine limbs.
    for (word, limb) in words.iter().rev().zip(limb_slots.by_ref()) {
        *limb = u32::from_be_bytes(*word);
    }
    if !head.is_empty() {
        let mut high: u32 = 0;
        for byte in head {
            high = (high << BYTE_BITS) | u32::from(*byte);
        }
        if let Some(limb) = limb_slots.next() {
            *limb = high;
        }
    }
    let mut digits = [0_u8; MAX_DIGITS];
    let mut digits_len: usize = 0;
    let mut active = shrink_active(&limbs, MAX_LIMBS);
    // Bound: each pass divides the active 32-bit limbs by 58^5 until every limb reaches zero.
    while active != 0 {
        let mut remainder: u32 = 0;
        for limb in limbs.iter_mut().take(active).rev() {
            let old_limb = *limb;
            let value = (u64::from(remainder) << LIMB_BITS) | u64::from(old_limb);
            let q32 = cast::truncate_u64_to_u32(cast::truncate_u128_to_u64(
                u128::from(value).wrapping_mul(BASE_POWER_RECIP) >> BASE_POWER_RECIP_SHIFT,
            ));
            *limb = q32;
            remainder = old_limb.wrapping_sub(q32.wrapping_mul(BASE_POWER_U32));
        }
        let mut group = remainder;
        for _ in 0..DIGITS_PER_DIVISION {
            let next_group = cast::truncate_u64_to_u32(
                u64::from(group).wrapping_mul(BASE_RECIP) >> BASE_RECIP_SHIFT,
            );
            let digit = group.wrapping_sub(next_group.wrapping_mul(BASE));
            if let Some(slot) = digits.get_mut(digits_len) {
                let [low, ..] = digit.to_le_bytes();
                *slot = low;
            }
            digits_len = digits_len.saturating_add(1);
            group = next_group;
        }
        active = shrink_active(&limbs, active);
    }
    // Bound: each pass decrements `digits_len` by one until a nonzero digit or length one.
    while digits_len > 1 && digits.get(digits_len.saturating_sub(1)) == Some(&0) {
        digits_len = digits_len.saturating_sub(1);
    }
    let leading_zeros = preimage.iter().take_while(|byte| **byte == 0).count();
    let required = leading_zeros.saturating_add(digits_len);
    let Some(target) = address.get_mut(..required) else {
        return Err(EncodeError::OutputTooSmall { required });
    };
    let (ones, text) = target.split_at_mut_checked(leading_zeros).unwrap_or((&mut [], &mut []));
    ones.fill(ZERO_DIGIT);
    // reason: the text is cut to the digit count, and every digit is below 58.
    for (slot, digit) in text.iter_mut().zip(digits.iter().take(digits_len).rev()) {
        *slot = ALPHABET.get(usize::from(*digit)).copied().unwrap_or(ZERO_DIGIT);
    }
    Ok(required)
}

/// Shrinks `active` monotonically past any leading zero limbs.
fn shrink_active(limbs: &[u32; MAX_LIMBS], mut active: usize) -> usize {
    // Bound: each pass decrements `active` by one until a nonzero limb or zero.
    while active != 0 && limbs.get(active.wrapping_sub(1)) == Some(&0) {
        active = active.wrapping_sub(1);
    }
    active
}

/// Looks up one base58 ASCII character in `O(1)` via [`DECODE_LUT`].
fn decode_digit(byte: u8) -> Option<u8> {
    let value = *DECODE_LUT.get(usize::from(byte))?;
    if value == INVALID_DIGIT { None } else { Some(value) }
}

/// Decodes the base58 text `address` into the back of `preimage` and returns the decoded bytes:
/// a big-endian number grown from the last byte, then a zero byte for each leading `1`.
fn decode_base58<'buffer>(
    address: &[u8],
    preimage: &'buffer mut [u8; MAX_PREIMAGE_BYTES],
) -> Result<&'buffer [u8], DecodeError> {
    if address.is_empty() || address.len() > MAX_ADDRESS_BYTES {
        return Err(DecodeError::InvalidAddress);
    }
    let leading_ones = address.iter().take_while(|character| **character == ZERO_DIGIT).count();
    let tail = address.get(leading_ones..).unwrap_or(&[]);
    let start =
        if tail.is_empty() { MAX_PREIMAGE_BYTES } else { decode_nonzero_base58(tail, preimage)? };
    if leading_ones > start {
        return Err(DecodeError::InvalidAddress);
    }
    let final_start = start.saturating_sub(leading_ones);
    for byte in preimage.iter_mut().skip(final_start).take(leading_ones) {
        *byte = 0;
    }
    preimage.get(final_start..).ok_or(DecodeError::InvalidAddress)
}

/// Base58 digits per 64-bit decode chunk (`58^10 < 2^64`).
#[cfg(target_pointer_width = "64")]
const DECODE_CHUNK_DIGITS_64: usize = 10;

/// 64-bit words holding a 36-byte preimage (`5 * 8 = 40` bytes).
#[cfg(target_pointer_width = "64")]
const DECODE_WORDS_64: usize = 5;

/// Decodes a non-empty base58 string with no leading `'1'`s in radix-`58^10` chunks into the back
/// of `preimage`, returning the index of the first nonzero byte.
#[cfg(target_pointer_width = "64")]
fn decode_nonzero_base58(
    tail: &[u8],
    preimage: &mut [u8; MAX_PREIMAGE_BYTES],
) -> Result<usize, DecodeError> {
    let mut words = [0_u64; DECODE_WORDS_64];
    let (full_chunks, remainder) = tail.as_chunks::<DECODE_CHUNK_DIGITS_64>();
    for chunk in full_chunks.iter().map(AsRef::as_ref).chain([remainder]) {
        if chunk.is_empty() {
            continue;
        }
        let mut chunk_val: u64 = 0;
        for &ch in chunk {
            let digit = decode_digit(ch).ok_or(DecodeError::InvalidAddress)?;
            chunk_val = chunk_val.wrapping_mul(u64::from(BASE)).wrapping_add(u64::from(digit));
        }
        let mult = u128::from(*DECODE_POWERS.get(chunk.len().saturating_sub(1)).unwrap_or(&1));
        let mut carry = u128::from(chunk_val);
        for word in &mut words {
            let total = u128::from(*word).wrapping_mul(mult).wrapping_add(carry);
            *word = cast::truncate_u128_to_u64(total);
            carry = total >> u64::BITS;
        }
        if carry != 0 {
            return Err(DecodeError::InvalidAddress);
        }
    }
    // 5 words = 40 bytes; top 4 bytes must be zero so the value fits 36 bytes.
    let [w0, w1, w2, w3, w4] = words;
    if (w4 >> u32::BITS) != 0 {
        return Err(DecodeError::InvalidAddress);
    }
    let top4 = cast::truncate_u64_to_u32(w4).to_be_bytes();
    let (head, rest) =
        preimage.split_at_mut_checked(LIMB_BYTES).ok_or(DecodeError::InvalidAddress)?;
    // reason: `head` and `top4` both have length 4.
    for (slot, byte) in head.iter_mut().zip(top4) {
        *slot = byte;
    }
    let (word_chunks, _) = rest.as_chunks_mut::<{ size_of::<u64>() }>();
    // reason: 32 bytes hold the four 64-bit big-endian words w3..w0.
    for (slot, word) in word_chunks.iter_mut().zip([w3, w2, w1, w0]) {
        *slot = word.to_be_bytes();
    }
    Ok(preimage.iter().position(|byte| *byte != 0).unwrap_or(MAX_PREIMAGE_BYTES))
}

/// Decodes a non-empty base58 string with no leading `'1'`s in radix-`58^5` chunks into the back
/// of `preimage`, returning the index of the first nonzero byte.
#[cfg(not(target_pointer_width = "64"))]
fn decode_nonzero_base58(
    tail: &[u8],
    preimage: &mut [u8; MAX_PREIMAGE_BYTES],
) -> Result<usize, DecodeError> {
    let mut words = [0_u32; MAX_LIMBS];
    let (full_chunks, remainder) = tail.as_chunks::<DIGITS_PER_DIVISION>();
    for chunk in full_chunks.iter().map(AsRef::as_ref).chain([remainder]) {
        if chunk.is_empty() {
            continue;
        }
        let mut chunk_val: u32 = 0;
        for &ch in chunk {
            let digit = decode_digit(ch).ok_or(DecodeError::InvalidAddress)?;
            chunk_val = chunk_val.wrapping_mul(BASE).wrapping_add(u32::from(digit));
        }
        let mult = u64::from(*DECODE_POWERS.get(chunk.len().saturating_sub(1)).unwrap_or(&1));
        let mut carry = u64::from(chunk_val);
        for word in &mut words {
            let total = u64::from(*word).wrapping_mul(mult).wrapping_add(carry);
            *word = cast::truncate_u64_to_u32(total);
            carry = total >> u32::BITS;
        }
        if carry != 0 {
            return Err(DecodeError::InvalidAddress);
        }
    }
    let (word_chunks, _) = preimage.as_chunks_mut::<LIMB_BYTES>();
    // reason: 36 bytes hold all nine 32-bit limbs, most significant first.
    for (slot, word) in word_chunks.iter_mut().zip(words.iter().rev()) {
        *slot = word.to_be_bytes();
    }
    Ok(preimage.iter().position(|byte| *byte != 0).unwrap_or(MAX_PREIMAGE_BYTES))
}

#[cfg(test)]
mod tests {
    use core::str;

    use super::*;

    const ALICE: [u8; 32] = [
        0xD4, 0x35, 0x93, 0xC7, 0x15, 0xFD, 0xD3, 0x1C, 0x61, 0x14, 0x1A, 0xBD, 0x04, 0xA9, 0x9F,
        0xD6, 0x82, 0x2C, 0x85, 0x58, 0x85, 0x4C, 0xCD, 0xE3, 0x9A, 0x56, 0x84, 0xE7, 0xA5, 0x6D,
        0xA2, 0x7D,
    ];

    /// A vector of Polkadot API: a prefix, a hex account and its address.
    struct Vector {
        prefix: u16,
        account: &'static str,
        address: &'static [u8],
    }

    fn hex32(text: &str) -> [u8; 32] {
        let mut bytes = [0_u8; 32];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        // reason: the hex text holds the 32 pairs of the account.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }

    fn encoded(account_id: &[u8; 32], prefix: u16) -> ([u8; MAX_ADDRESS_BYTES], usize) {
        let mut address = [0_u8; MAX_ADDRESS_BYTES];
        let len = encode(account_id, prefix, &mut address).unwrap();
        (address, len)
    }

    #[test]
    fn base58_preserves_an_all_zero_preimage() {
        let mut address = [0xA5_u8; MAX_ADDRESS_BYTES];
        let required = encode_base58(&[0; MAX_PREIMAGE_BYTES], &mut address).unwrap();
        assert_eq!(required, MAX_PREIMAGE_BYTES);
        assert_eq!(address.get(..required), Some(&[b'1'; MAX_PREIMAGE_BYTES][..]));
        assert_eq!(address.get(required..), Some(&[0xA5; MAX_ADDRESS_BYTES - 36][..]));
    }

    #[test]
    fn decode_base58_preserves_all_one_and_leading_one_inputs() {
        let mut preimage = [0xA5; MAX_PREIMAGE_BYTES];
        assert_eq!(decode_base58(b"1", &mut preimage), Ok(&[0][..]));
        preimage = [0xA5; MAX_PREIMAGE_BYTES];
        assert_eq!(decode_base58(b"11", &mut preimage), Ok(&[0, 0][..]));
        preimage = [0xA5; MAX_PREIMAGE_BYTES];
        assert_eq!(
            decode_base58(&[b'1'; MIN_PREIMAGE_BYTES], &mut preimage),
            Ok(&[0; MIN_PREIMAGE_BYTES][..])
        );
        preimage = [0xA5; MAX_PREIMAGE_BYTES];
        assert_eq!(
            decode_base58(&[b'1'; MAX_PREIMAGE_BYTES], &mut preimage),
            Ok(&[0; MAX_PREIMAGE_BYTES][..])
        );
        preimage = [0xA5; MAX_PREIMAGE_BYTES];
        assert_eq!(decode_base58(b"12", &mut preimage), Ok(&[0, 1][..]));
        preimage = [0xA5; MAX_PREIMAGE_BYTES];
        assert_eq!(
            decode_base58(&[b'1'; MAX_PREIMAGE_BYTES + 1], &mut preimage),
            Err(DecodeError::InvalidAddress)
        );
    }

    #[test]
    fn leading_one_ss58_addresses_round_trip() {
        let mut leading_zeros = [0; ACCOUNT_ID_BYTES];
        leading_zeros[ACCOUNT_ID_BYTES - 1] = 1;
        for account_id in [[0; ACCOUNT_ID_BYTES], leading_zeros] {
            let (address, len) = encoded(&account_id, 0);
            let text = address.get(..len).unwrap();
            assert_eq!(text.first(), Some(&b'1'));
            assert_eq!(decode(text), Ok(Decoded { account_id, prefix: 0 }));
        }
    }

    #[test]
    fn alice_matches_substrate() {
        let (address, len) = encoded(&ALICE, 42);
        let text = address.get(..len).unwrap();
        assert_eq!(text, b"5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY");
        assert_eq!(decode(text), Ok(Decoded { account_id: ALICE, prefix: 42 }));
    }

    #[test]
    fn polkadot_api_boundary_vectors_match() {
        let cases = [
            Vector {
                prefix: 0,
                account: "115aa3ec357ec71059a2eb347dc60f58a1ea337cc50e57a0e9327bc40d569fe8",
                address: b"1Pkjupgf72VeKwSb9nqFQXx52ciAvwZViGLhmsww8MSWGXQ",
            },
            Vector {
                prefix: 42,
                account: "3a8ed6326ae6be62eabe96d23a468e421aceb652ea269ee22a1ef6b25a064e82",
                address: b"5DPV4mjU6xntVexeqS6XdY6vhrPq9zBAjJsZr9afLzd38ni4",
            },
            Vector {
                prefix: 63,
                account: "63b6c170ef5285d47b1e3998f74a0d2c538651201f4295a44b0e69a8875afd1c",
                address: b"7KrJKGCb6Fh1zktVjmP6pnv9hUcnSGWCT8BW3KKjVQcXTGQb",
            },
            Vector {
                prefix: 64,
                account: "8cf250122c3aa89aec42e0022cbaa89a6cf210124cba889acc620022ccba88da",
                address: b"cEYm1SrZjXv8TrZwiVqJQtagtSGxFcL3FSJ63ukDAXvFKxA55",
            },
            Vector {
                prefix: 16_383,
                account: "b5ca2f0c092653d85d9287e451ce6bf005fa7ffc79f683e86dc25714011e5bc0",
                address: b"yNZSRVB2yYnhx5EVAQwBtGpyAQ4esHw2iEmHdpkRdjYZVYhh3",
            },
        ];
        for Vector { prefix, account, address: expected } in cases {
            let account_id = hex32(account);
            let (address, len) = encoded(&account_id, prefix);
            assert_eq!(address.get(..len), Some(expected), "{prefix}");
            assert_eq!(decode(expected), Ok(Decoded { account_id, prefix }), "{prefix}");
        }
    }

    #[test]
    fn every_accepted_prefix_round_trips() {
        let account_id = [0xA5; 32];
        for prefix in 0..=MAX_PREFIX {
            let mut address = [0_u8; MAX_ADDRESS_BYTES];
            let encoded = encode(&account_id, prefix, &mut address);
            if reserved(prefix) {
                assert_eq!(encoded, Err(EncodeError::InvalidPrefix));
                continue;
            }
            let len = encoded.unwrap();
            let decoded = decode(address.get(..len).unwrap());
            assert_eq!(decoded, Ok(Decoded { account_id, prefix }), "{prefix}");
        }
        for prefix in [MAX_PREFIX + 1, u16::MAX] {
            assert_eq!(encode(&account_id, prefix, &mut [0; 50]), Err(EncodeError::InvalidPrefix));
        }
    }

    #[test]
    fn a_short_output_is_left_unchanged() {
        let mut short = [0xA5_u8; 47];
        assert_eq!(
            encode(&ALICE, 42, &mut short),
            Err(EncodeError::OutputTooSmall { required: 48 })
        );
        assert_eq!(short, [0xA5; 47]);
        assert_eq!(encode(&ALICE, 42, &mut [0; 48]), Ok(48));
    }

    #[test]
    fn a_two_byte_encoding_of_a_one_byte_prefix_is_rejected() {
        let mut preimage = [0_u8; MAX_PREIMAGE_BYTES];
        preimage[0] = TWO_BYTE_MARK;
        let [first, second] = checksum(&preimage[..34]);
        preimage[34] = first;
        preimage[35] = second;
        let mut address = [0_u8; MAX_ADDRESS_BYTES];
        let len = encode_base58(&preimage, &mut address).unwrap();
        assert_eq!(decode(&address[..len]), Err(DecodeError::InvalidAddress));
    }

    #[test]
    fn malformed_addresses_are_rejected() {
        let (address, len) = encoded(&ALICE, 42);
        let text = &address[..len];
        assert_eq!(decode(b""), Err(DecodeError::InvalidAddress));
        assert_eq!(decode(&[b'2'; 51]), Err(DecodeError::InvalidAddress));
        assert_eq!(decode(b"0OIl"), Err(DecodeError::InvalidAddress));
        assert_eq!(decode(&text[..len - 1]), Err(DecodeError::InvalidAddress));
        let mut flipped = address;
        flipped[len - 1] = if flipped[len - 1] == b'Y' { b'Z' } else { b'Y' };
        assert_eq!(decode(&flipped[..len]), Err(DecodeError::InvalidAddress));
        assert_eq!(decode(&[b'z'; 50]), Err(DecodeError::InvalidAddress));
        assert_eq!(decode(&[b'1'; 37]), Err(DecodeError::InvalidAddress));
    }

    #[test]
    fn reserved_and_unknown_prefixes_are_rejected_when_decoding() {
        for first in [46_u8, 47, 128, 255] {
            let mut preimage = [0x11_u8; MIN_PREIMAGE_BYTES];
            preimage[0] = first;
            let [low, high] = checksum(&preimage[..33]);
            preimage[33] = low;
            preimage[34] = high;
            let mut address = [0_u8; MAX_ADDRESS_BYTES];
            let len = encode_base58(&preimage, &mut address).unwrap();
            assert_eq!(decode(&address[..len]), Err(DecodeError::InvalidPrefix), "{first}");
        }
    }
}
