//! BIP-39 English mnemonics: entropy to words and back, the word list, standard BIP-39 seeds, and
//! Substrate's mini-secret of a mnemonic.
//!
//! Spec: BIP-39 with the English word list; Substrate's `substrate-bip39`, which seeds PBKDF2
//! with the entropy rather than the words. Words are lowercase ASCII separated by ASCII spaces;
//! empty segments are skipped and no Unicode normalization is applied, to the words or to the
//! password. Non-ASCII passphrases must be supplied in NFKD form. Words are looked up by a
//! variable-time binary search.

use core::cmp::Ordering;
use core::error::Error;
use core::fmt;

use zeroize::Zeroizing;

use crate::hash::{self, pbkdf2, sha2};
use crate::sr25519;
use crate::wipe::SecretBytes;

mod english;

/// Words in the English list.
pub const WORD_COUNT: u16 = 2048;

/// The bits of a word index: 11.
const WORD_INDEX_MASK: u16 = WORD_COUNT - 1;

/// Words in the longest mnemonic.
pub const MAX_WORDS: usize = 24;

/// Words in the shortest mnemonic.
const MIN_WORDS: usize = 12;

/// Words a mnemonic grows by from one valid length to the next.
const WORD_STEP: usize = 3;

/// Bytes of the longest English word.
const MAX_WORD_BYTES: usize = 8;

/// Bytes of the longest accepted mnemonic: every word of the longest length, single spaces
/// between.
pub const MAX_MNEMONIC_BYTES: usize = MAX_WORDS * MAX_WORD_BYTES + MAX_WORDS - 1;

/// Bytes of the most entropy BIP-39 encodes: 256 bits.
pub const MAX_ENTROPY_BYTES: usize = 32;

/// Bytes of a standard BIP-39 PBKDF2-HMAC-SHA-512 seed.
pub const SEED_BYTES: usize = sha2::SHA512_DIGEST_BYTES;

/// Bytes of the least entropy BIP-39 encodes: 128 bits.
const MIN_ENTROPY_BYTES: usize = 16;

/// Bits of the index each word encodes.
const WORD_BITS: usize = 11;

/// Bits of a byte.
const BYTE_BITS: usize = 8;

/// Selects the bit offset inside a byte.
const BYTE_BIT_MASK: u8 = 7;

/// Highest shift that places an 11-bit index inside a big-endian three-byte window.
const WINDOW_SHIFT_BASE: u32 = 13;

/// Bytes of the entropy and its checksum for the longest mnemonic: 264 bits.
const BIT_BUFFER_BYTES: usize = MAX_ENTROPY_BYTES + 1;

/// Bits of entropy per bit of checksum.
const ENTROPY_BITS_PER_CHECKSUM_BIT: usize = 32;

/// Bytes of entropy per bit of checksum.
const ENTROPY_BYTES_PER_CHECKSUM_BIT: usize = ENTROPY_BITS_PER_CHECKSUM_BIT / BYTE_BITS;

/// The separator between words.
const SEPARATOR: u8 = b' ';

/// The words of the list whose spelling starts with a prefix: indices `first..end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WordRange {
    /// The first index whose word has the prefix, or where such a word would sort.
    pub first: u16,
    /// One past the last index whose word has the prefix.
    pub end: u16,
}

/// Reasons a mnemonic decodes to no entropy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MnemonicError {
    /// The checksum bits do not match the entropy.
    ChecksumMismatch,
    /// The word count is not 12, 15, 18, 21 or 24.
    InvalidWordCount,
    /// The mnemonic exceeds [`MAX_MNEMONIC_BYTES`].
    TooLong,
    /// The mnemonic has more than [`MAX_WORDS`] words.
    TooManyWords,
    /// A word is not in the English list.
    UnknownWord,
}

impl fmt::Display for MnemonicError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::ChecksumMismatch => "BIP-39 mnemonic checksum does not match its entropy",
            Self::InvalidWordCount => "BIP-39 mnemonic word count is not 12, 15, 18, 21, or 24",
            Self::TooLong => "BIP-39 mnemonic exceeds maximum byte length",
            Self::TooManyWords => "BIP-39 mnemonic has more than 24 words",
            Self::UnknownWord => "BIP-39 mnemonic contains an unknown English word",
        })
    }
}

impl Error for MnemonicError {}

/// Reasons entropy encodes to no mnemonic.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntropyError {
    /// The entropy is not 16, 20, 24, 28 or 32 bytes.
    InvalidLength,
    /// The output is shorter than the mnemonic, which needs `required` bytes; the output is
    /// unchanged.
    OutputTooSmall {
        /// Bytes of the mnemonic.
        required: usize,
    },
}

impl fmt::Display for EntropyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidLength => {
                f.write_str("BIP-39 entropy length is not 16, 20, 24, 28, or 32 bytes")
            }
            Self::OutputTooSmall { required } => {
                write!(f, "mnemonic output buffer needs {required} bytes")
            }
        }
    }
}

impl Error for EntropyError {}

/// Reasons [`word`] names no word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordError {
    /// The index is not below [`WORD_COUNT`].
    InvalidIndex,
}

impl fmt::Display for WordError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidIndex => f.write_str("BIP-39 word index is outside the 2048-word list"),
        }
    }
}

impl Error for WordError {}

/// Reasons [`prefix_range`] gives no range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrefixError {
    /// A byte of the prefix is not a lowercase ASCII letter.
    InvalidCharacter,
}

impl fmt::Display for PrefixError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidCharacter => {
                f.write_str("BIP-39 word prefix contains a non-lowercase ASCII byte")
            }
        }
    }
}

impl Error for PrefixError {}

// laws: unverified -- wipes secret state through foreign zeroize crate
/// Decodes `mnemonic` into `output`: its entropy, then zeros, and returns the bytes of entropy.
/// Nothing is written on failure.
pub fn mnemonic_to_entropy(
    mnemonic: &[u8],
    output: &mut [u8; MAX_ENTROPY_BYTES],
) -> Result<usize, MnemonicError> {
    if mnemonic.len() > MAX_MNEMONIC_BYTES {
        return Err(MnemonicError::TooLong);
    }
    let mut bits = Zeroizing::new(SecretBytes::<BIT_BUFFER_BYTES>::ZERO);
    let mut words: usize = 0;
    for candidate in mnemonic.split(|byte| *byte == SEPARATOR).filter(|word| !word.is_empty()) {
        if words == MAX_WORDS {
            return Err(MnemonicError::TooManyWords);
        }
        let index = word_index(candidate).ok_or(MnemonicError::UnknownWord)?;
        write_index(words, index, bits.expose_secret_mut());
        // reason: the count is checked against 24 above, so it stays far below `usize::MAX`.
        words = words.saturating_add(1);
    }
    let Some(entropy_len) = entropy_len_of_words(words) else {
        return Err(MnemonicError::InvalidWordCount);
    };
    let bits = bits.expose_secret();
    let mut digest = Zeroizing::new(SecretBytes::<{ sha2::SHA256_DIGEST_BYTES }>::ZERO);
    hash::sha2_256(leading(bits, entropy_len), digest.expose_secret_mut());
    let checksum_bits = entropy_len / ENTROPY_BYTES_PER_CHECKSUM_BIT;
    let shift = shift_of(BYTE_BITS.saturating_sub(checksum_bits));
    let expected = digest.expose_secret().first().copied().unwrap_or(0).unbounded_shr(shift);
    let actual = bits.get(entropy_len).copied().unwrap_or(0).unbounded_shr(shift);
    if actual != expected {
        return Err(MnemonicError::ChecksumMismatch);
    }
    *output = [0; MAX_ENTROPY_BYTES];
    // reason: the entropy is at most 32 bytes, and the buffer holds its 33 bytes with the checksum.
    for (slot, byte) in output.iter_mut().zip(bits.iter()).take(entropy_len) {
        *slot = *byte;
    }
    Ok(entropy_len)
}

// laws: unverified -- wipes secret state through foreign zeroize crate
/// Derives into `output` Substrate's mini-secret of `mnemonic` and `password`.
///
/// The mini-secret is the first half of the PBKDF2 seed of the mnemonic's entropy. The password
/// bytes are taken as they are. Nothing is written on failure.
pub fn mnemonic_to_mini_secret(
    mnemonic: &[u8],
    password: &[u8],
    output: &mut [u8; sr25519::MINI_SECRET_BYTES],
) -> Result<(), MnemonicError> {
    let mut entropy = Zeroizing::new(SecretBytes::<MAX_ENTROPY_BYTES>::ZERO);
    let entropy_len = mnemonic_to_entropy(mnemonic, entropy.expose_secret_mut())?;
    let mut seed = Zeroizing::new(SecretBytes::<{ sha2::SHA512_DIGEST_BYTES }>::ZERO);
    pbkdf2::seed_from_entropy(
        leading(entropy.expose_secret(), entropy_len),
        password,
        seed.expose_secret_mut(),
    );
    // reason: the mini-secret is the first 32 bytes of the 64-byte seed.
    for (slot, byte) in output.iter_mut().zip(seed.expose_secret()) {
        *slot = *byte;
    }
    Ok(())
}

// laws: unverified -- wipes secret state through foreign zeroize crate
/// Derives into `output` the 64-byte standard BIP-39 seed of `mnemonic` and `passphrase`.
///
/// Validates `mnemonic` against the English word list and checksum, normalizes its words to
/// single-space-separated lowercase ASCII, and derives the seed via PBKDF2-HMAC-SHA-512 (2048
/// iterations) with salt `"mnemonic" || passphrase`. The passphrase bytes are taken as they are
/// without Unicode normalization. Nothing is written on failure.
pub fn standard_seed(
    mnemonic: &[u8],
    passphrase: &[u8],
    output: &mut [u8; SEED_BYTES],
) -> Result<(), MnemonicError> {
    {
        let mut entropy = Zeroizing::new(SecretBytes::<MAX_ENTROPY_BYTES>::ZERO);
        let _: usize = mnemonic_to_entropy(mnemonic, entropy.expose_secret_mut())?;
    }
    let mut normalized = Zeroizing::new(SecretBytes::<MAX_MNEMONIC_BYTES>::ZERO);
    let normalized_len = normalize_words(mnemonic, normalized.expose_secret_mut());
    pbkdf2::seed_from_entropy(
        leading(normalized.expose_secret(), normalized_len),
        passphrase,
        output,
    );
    Ok(())
}

/// The first checksum byte of `entropy` (SHA-256 byte 0), wiping the digest before returning.
fn checksum_byte(entropy: &[u8]) -> u8 {
    let mut digest = Zeroizing::new(SecretBytes::<{ sha2::SHA256_DIGEST_BYTES }>::ZERO);
    hash::sha2_256(entropy, digest.expose_secret_mut());
    let [first, ..] = *digest.expose_secret();
    first
}

// laws: unverified -- wipes secret state through foreign zeroize crate
/// Writes the mnemonic of `entropy` to the start of `output`, words separated by single spaces,
/// and returns its length.
pub fn entropy_to_mnemonic(entropy: &[u8], output: &mut [u8]) -> Result<usize, EntropyError> {
    entropy_to_mnemonic_with(entropy, output.len(), |offset, bytes| {
        let _: usize = put(bytes, offset, output);
    })
}

// laws: unverified -- generic callback or type parameter outside SMT subset
/// Formats the mnemonic of `entropy` into a caller sink of capacity `output_len` bytes, invoking
/// `write(offset, chunk)` only after confirming the full mnemonic fits.
pub fn entropy_to_mnemonic_with<F: FnMut(usize, &[u8])>(
    entropy: &[u8],
    output_len: usize,
    mut write: F,
) -> Result<usize, EntropyError> {
    let Some(words) = words_of_entropy_len(entropy.len()) else {
        return Err(EntropyError::InvalidLength);
    };
    let checksum = checksum_byte(entropy);
    let max_possible = words.saturating_mul(MAX_WORD_BYTES.saturating_add(1)).saturating_sub(1);
    if output_len < max_possible {
        let mut required = words.saturating_sub(1);
        let mut start: usize = 0;
        for _ in 0..words {
            required = required.saturating_add(word_len(read_index(entropy, checksum, start)));
            start = start.saturating_add(WORD_BITS);
        }
        if output_len < required {
            return Err(EntropyError::OutputTooSmall { required });
        }
    }
    let mut written: usize = 0;
    let mut start: usize = 0;
    for position in 0..words {
        if position != 0 {
            write(written, &[SEPARATOR]);
            // reason: a validated mnemonic is at most `MAX_MNEMONIC_BYTES` bytes.
            written = written.saturating_add(1);
        }
        let word = word_at(read_index(entropy, checksum, start));
        write(written, word);
        written = written.saturating_add(word.len());
        start = start.saturating_add(WORD_BITS);
    }
    Ok(written)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Returns the word at `index` of the English list.
pub fn word(index: u16) -> Result<&'static [u8], WordError> {
    if index >= WORD_COUNT {
        return Err(WordError::InvalidIndex);
    }
    Ok(word_at(index))
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Returns the indices of the words that start with `prefix`; an empty prefix gives every word.
pub fn prefix_range(prefix: &[u8]) -> Result<WordRange, PrefixError> {
    if !prefix.iter().all(u8::is_ascii_lowercase) {
        return Err(PrefixError::InvalidCharacter);
    }
    let Some(&first_letter) = prefix.first() else {
        return Ok(WordRange { first: 0, end: WORD_COUNT });
    };
    let [lower, upper] = letter_range(first_letter).ok_or(PrefixError::InvalidCharacter)?;
    let first = partition_point(lower, upper, |word| compare_words(word, prefix).is_lt());
    let end = partition_point(first, upper, |word| has_prefix(word, prefix));
    Ok(WordRange { first, end })
}

/// The index of `candidate` in the list, if it is a word.
fn word_index(candidate: &[u8]) -> Option<u16> {
    if candidate.len() > MAX_WORD_BYTES {
        return None;
    }
    let [mut low, mut high] = letter_range(*candidate.first()?)?;
    // Bound: each pass halves the interval `low..high` until `low == high` or the word matches.
    while low < high {
        // reason: the midpoint lies inside the remaining word indices.
        let middle = low.saturating_add(high.saturating_sub(low) >> 1_u32);
        match compare_words(word_at(middle), candidate) {
            Ordering::Less => low = middle.saturating_add(1),
            Ordering::Equal => return Some(middle),
            Ordering::Greater => high = middle,
        }
    }
    None
}

/// Lexicographic comparison of two short ASCII words without calling out to `memcmp`.
fn compare_words(left: &[u8], right: &[u8]) -> Ordering {
    // reason: only the shared prefix is compared here; the trailing length comparison breaks ties.
    for (&left_byte, &right_byte) in left.iter().zip(right) {
        if left_byte != right_byte {
            return left_byte.cmp(&right_byte);
        }
    }
    left.len().cmp(&right.len())
}

/// Whether `word` begins with `prefix`, checked byte by byte without calling out to `memcmp`.
fn has_prefix(word: &[u8], prefix: &[u8]) -> bool {
    if word.len() < prefix.len() {
        return false;
    }
    // reason: the guard above ensures `word` is at least as long as `prefix`, so every prefix byte
    // is compared.
    word.iter().zip(prefix).all(|(word_byte, prefix_byte)| word_byte == prefix_byte)
}

/// The word interval beginning with `letter`.
fn letter_range(letter: u8) -> Option<[u16; 2]> {
    let index = usize::from(letter.checked_sub(b'a')?);
    english::LETTER_STARTS.get(index..)?.first_chunk().copied()
}

/// The first index in `low..high` where `before` fails, for a predicate true on the initial part
/// of the interval.
fn partition_point<F: Fn(&[u8]) -> bool>(mut low: u16, mut high: u16, before: F) -> u16 {
    // Bound: each pass halves the interval `low..high` until `low == high`.
    while low < high {
        // reason: `high - low` is positive, and `low + (high - low) / 2` lies in `low..high`.
        let middle = low.saturating_add(high.saturating_sub(low) >> 1_u32);
        if before(word_at(middle)) {
            low = middle.saturating_add(1);
        } else {
            high = middle;
        }
    }
    low
}

/// The byte length of the word at `index`, which every caller keeps below [`WORD_COUNT`].
fn word_len(index: u16) -> usize {
    let position = usize::from(index & WORD_INDEX_MASK);
    let packed = english::LENGTHS.get(position >> 1_u32).copied().unwrap_or(0);
    let nibble = if (position & 1) == 0 { packed & 0x0F } else { packed >> 4_u32 };
    usize::from(nibble).saturating_add(english::MIN_WORD_LEN)
}

/// The word at `index`, which every caller keeps below [`WORD_COUNT`].
fn word_at(index: u16) -> &'static [u8] {
    let position = usize::from(index & WORD_INDEX_MASK);
    let checkpoint = position >> english::CHECKPOINT_SHIFT;
    let base_byte = (position & !english::CHECKPOINT_MASK) >> 1_u32;
    let target_byte = position >> 1_u32;
    let mut start = usize::from(english::CHECKPOINTS.get(checkpoint).copied().unwrap_or(0))
        .wrapping_add(target_byte.wrapping_sub(base_byte).wrapping_mul(2 * english::MIN_WORD_LEN));
    for &packed in english::LENGTHS.get(base_byte..target_byte).unwrap_or(&[]) {
        start = start
            .wrapping_add(usize::from(packed & 0x0F))
            .wrapping_add(usize::from(packed >> 4_u32));
    }
    let last_packed = english::LENGTHS.get(target_byte).copied().unwrap_or(0);
    let len = if (position & 1) == 0 {
        usize::from(last_packed & 0x0F).wrapping_add(english::MIN_WORD_LEN)
    } else {
        start =
            start.wrapping_add(usize::from(last_packed & 0x0F)).wrapping_add(english::MIN_WORD_LEN);
        usize::from(last_packed >> 4_u32).wrapping_add(english::MIN_WORD_LEN)
    };
    let end = start.wrapping_add(len);
    english::TEXT.get(start..end).unwrap_or(&[])
}

/// The first `len` bytes of `bytes`; every caller passes a length within the array.
fn leading<const N: usize>(bytes: &[u8; N], len: usize) -> &[u8] {
    bytes.get(..len).unwrap_or(&[])
}

/// The bytes of entropy of a mnemonic of `words` words, if the count is valid: 12 to 24 in steps
/// of three.
const fn entropy_len_of_words(words: usize) -> Option<usize> {
    if words < MIN_WORDS || words > MAX_WORDS || !words.is_multiple_of(WORD_STEP) {
        return None;
    }
    let total_bits = words.saturating_mul(WORD_BITS);
    let entropy_bits = total_bits.saturating_mul(ENTROPY_BITS_PER_CHECKSUM_BIT)
        / (ENTROPY_BITS_PER_CHECKSUM_BIT + 1);
    Some(entropy_bits / BYTE_BITS)
}

/// The words of a mnemonic of `len` bytes of entropy, if the length is valid: 16 to 32 bytes in
/// steps of four.
const fn words_of_entropy_len(len: usize) -> Option<usize> {
    if len < MIN_ENTROPY_BYTES
        || len > MAX_ENTROPY_BYTES
        || !len.is_multiple_of(ENTROPY_BYTES_PER_CHECKSUM_BIT)
    {
        return None;
    }
    let entropy_bits = len.saturating_mul(BYTE_BITS);
    let checksum_bits = len / ENTROPY_BYTES_PER_CHECKSUM_BIT;
    Some(entropy_bits.saturating_add(checksum_bits) / WORD_BITS)
}

/// Writes the 11 bits of `index`, most significant first, as the word at `word_position`.
fn write_index(word_position: usize, index: u16, bits: &mut [u8; BIT_BUFFER_BYTES]) {
    let start = word_position.saturating_mul(WORD_BITS);
    let [_, first, second, third] =
        u32::from(index).unbounded_shl(window_shift(start)).to_be_bytes();
    let Some(tail) = bits.get_mut(start / BYTE_BITS..) else { return };
    // reason: a word spans at most three bytes, and the final word spans two with a zero third.
    for (slot, byte) in tail.iter_mut().zip([first, second, third]) {
        *slot |= byte;
    }
}

/// Reads one 11-bit word at bit offset `start` from `entropy` followed by `checksum`.
fn read_index(entropy: &[u8], checksum: u8, start: usize) -> u16 {
    let Some(tail) = entropy.get(start / BYTE_BITS..) else { return 0 };
    let (first, second, third) = match tail {
        [first, second, third, ..] => (*first, *second, *third),
        [first, second] => (*first, *second, checksum),
        [first] => (*first, checksum, 0),
        [] => return 0,
    };
    let window = u32::from_be_bytes([0, first, second, third]);
    let [low, high, ..] = window.unbounded_shr(window_shift(start)).to_le_bytes();
    u16::from_le_bytes([low, high]) & WORD_INDEX_MASK
}

/// The shift that places an 11-bit index inside a big-endian three-byte window.
fn window_shift(start: usize) -> u32 {
    let [start_low, ..] = start.to_le_bytes();
    WINDOW_SHIFT_BASE.wrapping_sub(u32::from(start_low & BYTE_BIT_MASK))
}

/// A shift below the width of a word, as a shift amount.
fn shift_of(bits: usize) -> u32 {
    u32::try_from(bits).unwrap_or(u32::MAX)
}

/// Copies the non-empty space-separated words of a validated `mnemonic` into `output`, joined by
/// single ASCII spaces, and returns the written length.
fn normalize_words(mnemonic: &[u8], output: &mut [u8; MAX_MNEMONIC_BYTES]) -> usize {
    let mut written: usize = 0;
    for word in mnemonic.split(|byte| *byte == SEPARATOR).filter(|word| !word.is_empty()) {
        if written != 0 {
            if let Some(space) = output.get_mut(written) {
                *space = SEPARATOR;
            }
            // reason: a validated mnemonic is at most `MAX_MNEMONIC_BYTES` bytes.
            written = written.saturating_add(1);
        }
        written = put(word, written, output);
    }
    written
}

/// Copies `source` into `destination` at `at` and returns the position after it; the caller sized
/// the destination for every copy.
fn put(source: &[u8], at: usize, destination: &mut [u8]) -> usize {
    let end = at.saturating_add(source.len());
    if let Some(slots) = destination.get_mut(at..end) {
        // reason: the slots are cut to the length of the source.
        for (slot, byte) in slots.iter_mut().zip(source) {
            *slot = *byte;
        }
    }
    end
}

#[cfg(test)]
mod tests {
    use super::*;

    const ABANDON: &[u8] =
        b"abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                             abandon abandon about";

    const ABANDON_24: &[u8] =
        b"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
          abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
          abandon abandon abandon art";

    fn entropy_of(mnemonic: &[u8]) -> Result<[u8; MAX_ENTROPY_BYTES], MnemonicError> {
        let mut entropy = [0_u8; MAX_ENTROPY_BYTES];
        mnemonic_to_entropy(mnemonic, &mut entropy).map(|_| entropy)
    }

    fn entropy_len_of(mnemonic: &[u8]) -> usize {
        mnemonic_to_entropy(mnemonic, &mut [0; MAX_ENTROPY_BYTES]).unwrap()
    }

    fn mini_secret(mnemonic: &[u8], password: &[u8]) -> [u8; sr25519::MINI_SECRET_BYTES] {
        let mut output = [0_u8; sr25519::MINI_SECRET_BYTES];
        mnemonic_to_mini_secret(mnemonic, password, &mut output).unwrap();
        output
    }

    #[test]
    fn word_index_boundaries() {
        assert_eq!(word_index(b"abandon"), Some(0));
        assert_eq!(word_index(b"zoo"), Some(WORD_COUNT - 1));
        assert_eq!(word_index(b""), None);
        assert_eq!(word_index(b"zzzz"), None);
        assert_eq!(word_index(b"zoo\0"), None);
    }

    #[test]
    fn the_word_list_is_strictly_sorted_and_whole() {
        let mut previous: &[u8] = b"";
        for index in 0..WORD_COUNT {
            let current = word(index).unwrap();
            assert!(previous < current, "{index}");
            assert!((3..=MAX_WORD_BYTES).contains(&current.len()), "{index}");
            assert!(current.iter().all(u8::is_ascii_lowercase), "{index}");
            assert_eq!(word_index(current), Some(index));
            previous = current;
        }
    }

    #[test]
    fn english_word_query() {
        assert_eq!(word(0), Ok(&b"abandon"[..]));
        assert_eq!(word(WORD_COUNT - 1), Ok(&b"zoo"[..]));
        assert_eq!(word(WORD_COUNT), Err(WordError::InvalidIndex));
        assert_eq!(word(u16::MAX), Err(WordError::InvalidIndex));
        assert_eq!(prefix_range(b""), Ok(WordRange { first: 0, end: WORD_COUNT }));
        assert_eq!(prefix_range(b"abandon"), Ok(WordRange { first: 0, end: 1 }));
        assert_eq!(prefix_range(b"aa"), Ok(WordRange { first: 0, end: 0 }));
        assert_eq!(prefix_range(b"abanx"), Ok(WordRange { first: 1, end: 1 }));
        assert_eq!(prefix_range(b"zzzz"), Ok(WordRange { first: WORD_COUNT, end: WORD_COUNT }));
        for invalid in [&b"Ab"[..], b"a1", b"a-"] {
            assert_eq!(prefix_range(invalid), Err(PrefixError::InvalidCharacter));
        }
        let matching = prefix_range(b"act").unwrap();
        assert!(matching.first < matching.end);
        for index in matching.first..matching.end {
            assert!(word(index).unwrap().starts_with(b"act"));
        }
    }

    #[test]
    fn entropy_checksum() {
        assert_eq!(entropy_of(ABANDON), Ok([0; MAX_ENTROPY_BYTES]));
        assert_eq!(entropy_len_of(ABANDON), 16);
        let twelve_abandons = b"abandon abandon abandon abandon abandon abandon abandon abandon \
                                abandon abandon abandon abandon";
        assert_eq!(entropy_of(twelve_abandons).err(), Some(MnemonicError::ChecksumMismatch));
    }

    #[test]
    fn entropy_to_mnemonic_round_trip() {
        let entropy = [0_u8; 16];
        let mut phrase = [0_u8; 128];
        let written = entropy_to_mnemonic(&entropy, &mut phrase).unwrap();
        let mnemonic = phrase.get(..written).unwrap();
        assert_eq!(mnemonic, ABANDON);
        assert_eq!(entropy_len_of(mnemonic), 16);
        assert_eq!(entropy_of(mnemonic), Ok([0; MAX_ENTROPY_BYTES]));
        let mut short = [0xA5_u8; 8];
        assert_eq!(
            entropy_to_mnemonic(&entropy, &mut short),
            Err(EntropyError::OutputTooSmall { required: written })
        );
        assert_eq!(short, [0xA5; 8]);
        assert_eq!(
            entropy_to_mnemonic(entropy.get(..15).unwrap(), &mut phrase),
            Err(EntropyError::InvalidLength)
        );
        assert_eq!(entropy_to_mnemonic(&entropy, &mut phrase[..written]), Ok(written));
    }

    #[test]
    fn decode_failures_give_their_reason() {
        let unknown = b"abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                        abandon abandon unknown";
        assert_eq!(entropy_of(unknown).err(), Some(MnemonicError::ChecksumMismatch));
        let misspelled =
            b"abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                           abandon abandon abouts";
        assert_eq!(entropy_of(misspelled).err(), Some(MnemonicError::UnknownWord));
        let ability = [&b"ability"[..]; 25].join(&b' ');
        assert_eq!(entropy_of(&ability).err(), Some(MnemonicError::TooManyWords));
        let mut oversized = [b' '; MAX_MNEMONIC_BYTES + 1];
        let longest = b"abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                        abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                        abandon abandon abandon abandon abandon art";
        // reason: the longest mnemonic is shorter than the oversized buffer.
        for (slot, byte) in oversized.iter_mut().zip(longest) {
            *slot = *byte;
        }
        assert_eq!(entropy_of(&oversized).err(), Some(MnemonicError::TooLong));
        assert_eq!(entropy_of(&oversized[..MAX_MNEMONIC_BYTES]).map(|_| ()), Ok(()));
        assert_eq!(entropy_of(b"abandon about").err(), Some(MnemonicError::InvalidWordCount));
        assert_eq!(entropy_of(b"").err(), Some(MnemonicError::InvalidWordCount));
    }

    #[test]
    fn decode_failures_preserve_caller_entropy() {
        let ability = [&b"ability"[..]; 25].join(&b' ');
        let oversized = [b' '; MAX_MNEMONIC_BYTES + 1];
        let failing = [
            &b"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
               abandon abouts"[..],
            b"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon \
              abandon abandon",
            &ability,
            &oversized,
        ];
        for mnemonic in failing {
            let mut entropy = [0xA5_u8; MAX_ENTROPY_BYTES];
            let _: MnemonicError = mnemonic_to_entropy(mnemonic, &mut entropy).unwrap_err();
            assert_eq!(entropy, [0xA5; MAX_ENTROPY_BYTES]);
        }
    }

    #[test]
    fn separator_and_normalization_grammar() {
        let padded = [&b" "[..], ABANDON, b"  "].concat();
        let doubled = b"abandon  abandon abandon abandon abandon abandon abandon abandon abandon \
                        abandon abandon about";
        for phrase in [&padded[..], doubled] {
            assert_eq!(entropy_of(phrase), Ok([0; MAX_ENTROPY_BYTES]));
        }
        let rest = b"abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                     abandon about";
        for first in [
            &b"abandon\t"[..],
            b"abandon\n",
            b"abandon\xC2\xA0",
            "\u{ff41}\u{ff42}\u{ff41}\u{ff4e}\u{ff44}\u{ff4f}\u{ff4e} ".as_bytes(),
        ] {
            let phrase = [first, rest].concat();
            assert_eq!(entropy_of(&phrase).err(), Some(MnemonicError::UnknownWord));
        }
        let upper = b"abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                      abandon abandon ABOUT";
        assert_eq!(entropy_of(upper).err(), Some(MnemonicError::UnknownWord));
    }

    #[test]
    fn substrate_mnemonic_seed() {
        let development = b"bottom drive obey lake curtain smoke basket hold race lonely fit walk";
        assert_eq!(
            mini_secret(development, b""),
            [
                0xFA, 0xC7, 0x95, 0x9D, 0xBF, 0xE7, 0x2F, 0x05, 0x2E, 0x5A, 0x0C, 0x3C, 0x8D, 0x65,
                0x30, 0xF2, 0x02, 0xB0, 0x2F, 0xD8, 0xF9, 0xF5, 0xCA, 0x35, 0x80, 0xEC, 0x8D, 0xEB,
                0x77, 0x97, 0x47, 0x9E,
            ]
        );
        assert_eq!(
            mini_secret(development, b"Substrate"),
            [
                0x25, 0x48, 0x67, 0xD4, 0xC1, 0x78, 0x65, 0x89, 0xC2, 0x48, 0x51, 0xDD, 0xE5, 0xD2,
                0x9E, 0x02, 0x7F, 0x36, 0x10, 0x15, 0x41, 0xED, 0x4E, 0x82, 0x51, 0x67, 0x25, 0x49,
                0xD1, 0xF8, 0xFE, 0x2C,
            ]
        );
    }

    #[test]
    fn password_bytes_are_not_unicode_normalized() {
        assert_eq!(
            mini_secret(ABANDON, "\u{e9}".as_bytes()),
            [
                0xF9, 0x1C, 0x35, 0x81, 0x23, 0x53, 0x0F, 0xCF, 0x0C, 0x52, 0x49, 0x6D, 0xF2, 0x26,
                0xA8, 0x40, 0x7D, 0x5D, 0x64, 0xC7, 0x58, 0xCB, 0x76, 0x6B, 0x48, 0x02, 0xA7, 0x2D,
                0x4C, 0x64, 0xF8, 0x73,
            ]
        );
        assert_eq!(
            mini_secret(ABANDON, "e\u{301}".as_bytes()),
            [
                0xD3, 0xCA, 0xEC, 0xD0, 0xB3, 0x04, 0xD3, 0x98, 0x46, 0xD7, 0xAA, 0x3E, 0x44, 0xA1,
                0xA7, 0xB8, 0x1C, 0x6B, 0xB0, 0xEA, 0x22, 0xC0, 0x3D, 0x6C, 0x1D, 0x9D, 0x82, 0x1E,
                0x02, 0x3A, 0x97, 0x7C,
            ]
        );
    }

    #[test]
    fn standard_seed_matches_upstream_24_word_vectors() {
        let mut trezor_seed = [0_u8; SEED_BYTES];
        assert_eq!(standard_seed(ABANDON_24, b"TREZOR", &mut trezor_seed), Ok(()));
        assert_eq!(
            trezor_seed,
            [
                0xBD, 0xA8, 0x54, 0x46, 0xC6, 0x84, 0x13, 0x70, 0x70, 0x90, 0xA5, 0x20, 0x22, 0xED,
                0xD2, 0x6A, 0x1C, 0x94, 0x62, 0x29, 0x50, 0x29, 0xF2, 0xE6, 0x0C, 0xD7, 0xC4, 0xF2,
                0xBB, 0xD3, 0x09, 0x71, 0x70, 0xAF, 0x7A, 0x4D, 0x73, 0x24, 0x5C, 0xAF, 0xA9, 0xC3,
                0xCC, 0xA8, 0xD5, 0x61, 0xA7, 0xC3, 0xDE, 0x6F, 0x5D, 0x4A, 0x10, 0xBE, 0x8E, 0xD2,
                0xA5, 0xE6, 0x08, 0xD6, 0x8F, 0x92, 0xFC, 0xC8,
            ]
        );

        let mut empty_seed = [0_u8; SEED_BYTES];
        assert_eq!(standard_seed(ABANDON_24, b"", &mut empty_seed), Ok(()));
        assert_eq!(
            empty_seed,
            [
                0x40, 0x8B, 0x28, 0x5C, 0x12, 0x38, 0x36, 0x00, 0x4F, 0x4B, 0x88, 0x42, 0xC8, 0x93,
                0x24, 0xC1, 0xF0, 0x13, 0x82, 0x45, 0x0C, 0x0D, 0x43, 0x9A, 0xF3, 0x45, 0xBA, 0x7F,
                0xC4, 0x9A, 0xCF, 0x70, 0x54, 0x89, 0xC6, 0xFC, 0x77, 0xDB, 0xD4, 0xE3, 0xDC, 0x1D,
                0xD8, 0xCC, 0x6B, 0xC9, 0xF0, 0x43, 0xDB, 0x8A, 0xDA, 0x1E, 0x24, 0x3C, 0x4A, 0x0E,
                0xAF, 0xB2, 0x90, 0xD3, 0x99, 0x48, 0x08, 0x40,
            ]
        );

        let padded = [&b"  "[..], ABANDON_24, b" "].concat();
        let mut padded_seed = [0_u8; SEED_BYTES];
        assert_eq!(standard_seed(&padded, b"TREZOR", &mut padded_seed), Ok(()));
        assert_eq!(padded_seed, trezor_seed);

        let mut twelve_seed = [0_u8; SEED_BYTES];
        assert_eq!(standard_seed(ABANDON, b"TREZOR", &mut twelve_seed), Ok(()));
        assert_eq!(
            twelve_seed,
            [
                0xC5, 0x52, 0x57, 0xC3, 0x60, 0xC0, 0x7C, 0x72, 0x02, 0x9A, 0xEB, 0xC1, 0xB5, 0x3C,
                0x05, 0xED, 0x03, 0x62, 0xAD, 0xA3, 0x8E, 0xAD, 0x3E, 0x3E, 0x9E, 0xFA, 0x37, 0x08,
                0xE5, 0x34, 0x95, 0x53, 0x1F, 0x09, 0xA6, 0x98, 0x75, 0x99, 0xD1, 0x82, 0x64, 0xC1,
                0xE1, 0xC9, 0x2F, 0x2C, 0xF1, 0x41, 0x63, 0x0C, 0x7A, 0x3C, 0x4A, 0xB7, 0xC8, 0x1B,
                0x2F, 0x00, 0x16, 0x98, 0xE7, 0x46, 0x3B, 0x04,
            ]
        );

        for entropy_len in [20_usize, 24, 28] {
            let entropy = [0x42_u8; MAX_ENTROPY_BYTES];
            let mut phrase = [0_u8; MAX_MNEMONIC_BYTES];
            let written = entropy_to_mnemonic(&entropy[..entropy_len], &mut phrase).unwrap();
            let mut seed = [0_u8; SEED_BYTES];
            assert_eq!(standard_seed(&phrase[..written], b"", &mut seed), Ok(()));
            assert_ne!(seed, [0_u8; SEED_BYTES]);
        }

        let mut untouched = [0xA5_u8; SEED_BYTES];
        assert_eq!(
            standard_seed(b"abandon about", b"", &mut untouched),
            Err(MnemonicError::InvalidWordCount)
        );
        assert_eq!(untouched, [0xA5; SEED_BYTES]);
        let bad_checksum = b"abandon abandon abandon abandon abandon abandon abandon abandon \
                             abandon abandon abandon abandon";
        assert_eq!(
            standard_seed(bad_checksum, b"", &mut untouched),
            Err(MnemonicError::ChecksumMismatch)
        );
        assert_eq!(untouched, [0xA5; SEED_BYTES]);
    }
}
