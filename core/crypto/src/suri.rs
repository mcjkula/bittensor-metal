//! Substrate secret URIs, as `sp-core` parses them, and the keys they derive.
//!
//! A URI is a phrase or a `0x` seed, a path of hard and soft junctions, and a password. It
//! derives an sr25519 keypair or an ed25519 seed; an ed25519 path takes hard junctions only, as
//! `sp-core`'s ed25519 has no soft derivation.
//!
//! Spec: `sp-core` `SecretUri` and `DeriveJunction`. A URI is `phrase path ///password`; an empty
//! phrase is the development phrase. A junction `//text` is hard and `/text` soft; its chain code
//! is the little-endian `u64` of a decimal text, else the SCALE encoding of the text when it fits
//! 32 bytes, else the BLAKE2b-256 of that encoding.

use core::error::Error;
use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::Zeroizing;

use crate::bip39::{self, MnemonicError};
use crate::ed25519::{self, Seed};
use crate::hash::blake2b::Blake2b;
use crate::prefixed;
use crate::sr25519::{CHAIN_CODE_BYTES, Keypair, MINI_SECRET_BYTES, SoftDeriveError};
use crate::wipe::{self, SecretBytes};

/// The phrase of a URI that names none: Substrate's development phrase.
pub const DEVELOPMENT_PHRASE: &[u8] =
    b"bottom drive obey lake curtain smoke basket hold race lonely fit walk";

/// The separator of junctions.
const SLASH: u8 = b'/';

/// The separator in front of the password.
const PASSWORD_SEPARATOR: [u8; 3] = *b"///";

/// The prefix of a hex seed phrase.
const HEX_PREFIX: &[u8] = b"0x";

/// The byte a password may not hold.
const NEWLINE: u8 = b'\n';

/// The sign a decimal junction may start with.
const PLUS: u8 = b'+';

/// The base of a decimal junction.
const DECIMAL_BASE: u64 = 10;

/// Hex digits of a seed.
const HEX_SEED_DIGITS: usize = 64;

/// Hex digits of one byte.
const DIGITS_PER_BYTE: usize = 2;

/// The bits of one hex digit.
const NIBBLE_BITS: u32 = 4;

/// The value of the hex digit `a`.
const HEX_TEN: u8 = 10;

/// All-ones validity mask returned when every decoded hex digit is valid.
const HEX_VALID_MASK: u8 = 0xFF;

/// Words of stack below [`derive_seed_path_into`]'s frame that [`bittensor_timing::wipe_stack`] clears
/// after the derivation: on the Cortex-M33 the seed words the calls leave lie within the first 20
/// bytes.
///
/// The wipe reaches no deeper, keeping a path refused at its first junction to 384 bytes of
/// stack (against 720 for the export).
const SEED_PATH_STACK_WORDS: usize = 40;

/// A junction of a derivation path: its chain code, and whether it is hard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Junction {
    /// A hard junction, `//text`.
    Hard([u8; CHAIN_CODE_BYTES]),
    /// A soft junction, `/text`.
    Soft([u8; CHAIN_CODE_BYTES]),
}

/// Reasons a junction text has no chain code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JunctionError {
    /// The text exceeds `u32::MAX` bytes, the longest SCALE sequence.
    TooLong,
}

impl fmt::Display for JunctionError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::TooLong => f.write_str("derivation junction text exceeds u32::MAX bytes"),
        }
    }
}

impl Error for JunctionError {}

/// Reasons a path derives no keypair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathError {
    /// The path does not start with `/`, or a junction is empty.
    MalformedJunction,
    /// A junction text exceeds `u32::MAX` bytes.
    TooLong,
    /// A soft junction gives a child whose public key is the identity.
    UnexpectedIdentity,
}

impl fmt::Display for PathError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::MalformedJunction => {
                "derivation path is missing a leading slash or has an empty junction"
            }
            Self::TooLong => "derivation junction text exceeds u32::MAX bytes",
            Self::UnexpectedIdentity => "soft derivation produced the identity public key",
        })
    }
}

impl Error for PathError {}

/// Reasons a junction of a path does not parse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ParseError {
    /// The path does not start with `/`, or a junction is empty.
    MalformedJunction,
    /// A junction text exceeds `u32::MAX` bytes.
    TooLong,
}

/// Reasons a path derives no ed25519 seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HardPathError {
    /// The path does not start with `/`, or a junction is empty.
    MalformedJunction,
    /// A junction text exceeds `u32::MAX` bytes.
    TooLong,
    /// A junction is soft, which ed25519 has no derivation for.
    UnexpectedSoftJunction,
}

impl fmt::Display for HardPathError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::MalformedJunction => {
                "derivation path is missing a leading slash or has an empty junction"
            }
            Self::TooLong => "derivation junction text exceeds u32::MAX bytes",
            Self::UnexpectedSoftJunction => "Ed25519 derivation path contains a soft junction",
        })
    }
}

impl Error for HardPathError {}

/// Reasons a secret URI derives no ed25519 seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedUriError {
    /// The path derives no seed.
    InvalidPath(HardPathError),
    /// The URI gives no root secret.
    InvalidRoot(UriError),
}

impl From<HardPathError> for SeedUriError {
    fn from(source: HardPathError) -> Self {
        Self::InvalidPath(source)
    }
}

impl From<UriError> for SeedUriError {
    fn from(source: UriError) -> Self {
        Self::InvalidRoot(source)
    }
}

impl fmt::Display for SeedUriError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidPath(_) => "secret URI hard derivation path is invalid",
            Self::InvalidRoot(_) => "secret URI root secret is invalid",
        })
    }
}

impl Error for SeedUriError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidPath(source) => Some(source),
            Self::InvalidRoot(source) => Some(source),
        }
    }
}

/// Reasons a secret URI derives no keypair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UriError {
    /// The `0x` seed holds a byte that is not a hex digit.
    InvalidHex,
    /// The phrase is not a valid mnemonic.
    InvalidMnemonic(MnemonicError),
    /// The password holds a newline.
    InvalidPassword,
    /// The path derives no keypair.
    InvalidPath(PathError),
    /// The URI is empty.
    MissingPhrase,
}

impl From<MnemonicError> for UriError {
    fn from(source: MnemonicError) -> Self {
        Self::InvalidMnemonic(source)
    }
}

impl From<PathError> for UriError {
    fn from(source: PathError) -> Self {
        Self::InvalidPath(source)
    }
}

impl fmt::Display for UriError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidHex => "secret URI hex seed contains a non-hex byte",
            Self::InvalidMnemonic(_) => "secret URI mnemonic phrase is invalid",
            Self::InvalidPassword => "secret URI password contains a newline",
            Self::InvalidPath(_) => "secret URI derivation path is invalid",
            Self::MissingPhrase => "secret URI is empty",
        })
    }
}

impl Error for UriError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidMnemonic(source) => Some(source),
            Self::InvalidPath(source) => Some(source),
            Self::InvalidHex | Self::InvalidPassword | Self::MissingPhrase => None,
        }
    }
}

/// The junctions of a path, parsed one by one as they are taken; the first failure ends them.
#[derive(Debug, Clone)]
struct Junctions<S> {
    /// The texts between slashes after the leading one, until a junction fails.
    segments: Option<S>,
    /// Whether the text before the first slash was empty, as a path needs.
    rooted: bool,
}

impl<'path, S: Iterator<Item = &'path [u8]>> Iterator for Junctions<S> {
    type Item = Result<Junction, ParseError>;

    // laws: unverified -- generic callback or type parameter outside SMT subset
    fn next(&mut self) -> Option<Self::Item> {
        let segments = self.segments.as_mut()?;
        let junction = if self.rooted {
            let segment = segments.next()?;
            junction_of(segment, segments)
        } else {
            Err(ParseError::MalformedJunction)
        };
        if junction.is_err() {
            self.segments = None;
        }
        Some(junction)
    }
}

/// The junctions of `path`, parsed one by one as they are taken; the first failure ends them.
pub(crate) fn junctions(path: &[u8]) -> impl Iterator<Item = Result<Junction, ParseError>> {
    let mut segments = path.split(|byte| *byte == SLASH);
    let rooted = segments.next().is_some_and(<[u8]>::is_empty);
    Junctions { segments: Some(segments), rooted }
}

/// The junction that starts with `segment`: a soft junction when it holds text, else a hard one
/// whose text is the next segment.
fn junction_of<'path, S: Iterator<Item = &'path [u8]>>(
    segment: &'path [u8],
    segments: &mut S,
) -> Result<Junction, ParseError> {
    let (text, hard) =
        if segment.is_empty() { (segments.next().unwrap_or(&[]), true) } else { (segment, false) };
    if text.is_empty() {
        return Err(ParseError::MalformedJunction);
    }
    match junction_chain_code(text) {
        Ok(chain_code) if hard => Ok(Junction::Hard(chain_code)),
        Ok(chain_code) => Ok(Junction::Soft(chain_code)),
        Err(JunctionError::TooLong) => Err(ParseError::TooLong),
    }
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Returns the chain code of the junction text `text`.
pub fn junction_chain_code(text: &[u8]) -> Result<[u8; CHAIN_CODE_BYTES], JunctionError> {
    let mut chain_code = [0_u8; CHAIN_CODE_BYTES];
    junction_chain_code_into(text, &mut chain_code)?;
    Ok(chain_code)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes to `chain_code` the chain code of the junction text `text`, as
/// [`junction_chain_code`]. Nothing is written on failure.
pub fn junction_chain_code_into(
    text: &[u8],
    chain_code: &mut [u8; CHAIN_CODE_BYTES],
) -> Result<(), JunctionError> {
    let Ok(text_len) = u32::try_from(text.len()) else { return Err(JunctionError::TooLong) };
    if let Some(number) = parse_u64(text) {
        *chain_code = [0; CHAIN_CODE_BYTES];
        if let Some((slot, _)) = chain_code.split_first_chunk_mut() {
            *slot = number.to_le_bytes();
        }
        return Ok(());
    }
    if text.len() < CHAIN_CODE_BYTES {
        *chain_code = [0; CHAIN_CODE_BYTES];
        let [prefix, body @ ..] = chain_code;
        *prefix = low_byte(text.len()) << 2_u32;
        // reason: `text.len() < CHAIN_CODE_BYTES == 32`, so `text` fits in the 31-byte `body`.
        for (slot, byte) in body.iter_mut().zip(text) {
            *slot = *byte;
        }
        return Ok(());
    }
    hash_long_junction(text_len, text, chain_code);
    Ok(())
}

/// Hashes a SCALE-prefixed long junction text (`>= 32` bytes) under one timing guard.
// reason: timing barrier keeping secret junction hashing from moving past the restoring of the
// timing mode.
#[inline(never)]
fn hash_long_junction(text_len: u32, text: &[u8], chain_code: &mut [u8; CHAIN_CODE_BYTES]) {
    let _timing_guard = DataIndependentTiming::enable();
    let mut hash = Blake2b::<CHAIN_CODE_BYTES>::EMPTY;
    prefixed::absorb_u32_in_timing(text_len, &mut hash);
    hash.update_in_timing(text);
    hash.finalize_in_timing(chain_code);
}

/// The low byte of `value`.
const fn low_byte(value: usize) -> u8 {
    let [low, ..] = value.to_le_bytes();
    low
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Writes the root mini-secret of `uri` to `mini_secret` and returns the path behind its phrase.
/// A failure that reaches the phrase leaves `mini_secret` zero; an earlier one leaves it as it was.
pub fn root<'uri>(
    uri: &'uri [u8],
    mini_secret: &mut [u8; MINI_SECRET_BYTES],
) -> Result<&'uri [u8], UriError> {
    if uri.is_empty() {
        return Err(UriError::MissingPhrase);
    }
    let (head, tail) = uri
        .iter()
        .position(|byte| *byte == SLASH)
        .and_then(|first_slash| uri.split_at_checked(first_slash))
        .unwrap_or((uri, &[]));
    let (path, password) = find(tail, &PASSWORD_SEPARATOR)
        .and_then(|start| tail.split_at_checked(start))
        .and_then(|(path, rest)| without_separator(path, rest))
        .unwrap_or((tail, &[]));
    if password.contains(&NEWLINE) {
        return Err(UriError::InvalidPassword);
    }
    let phrase = if head.is_empty() { DEVELOPMENT_PHRASE } else { head };
    let decoded = match hex_seed(phrase) {
        Some(digits) => decode_hex_seed(digits, mini_secret),
        None => bip39::mnemonic_to_mini_secret(phrase, password, mini_secret)
            .map_err(UriError::InvalidMnemonic),
    };
    if decoded.is_err() {
        wipe::bytes(mini_secret);
    }
    decoded.map(|()| path)
}

// laws: unverified -- wipes secret state through foreign zeroize crate
/// Derives into `keypair` the keypair of the secret URI `uri`. Nothing is written on failure.
pub fn keypair_from_uri(uri: &[u8], keypair: &mut Keypair) -> Result<(), UriError> {
    let mut parent = Keypair::ZERO;
    derive_from_root(uri, &mut parent, keypair)
}

/// Expands into `parent` the mini-secret of the root of `uri`, and derives from it into `keypair`
/// the path after the root.
fn derive_from_root(
    uri: &[u8],
    parent: &mut Keypair,
    keypair: &mut Keypair,
) -> Result<(), UriError> {
    let mut mini_secret = Zeroizing::new(SecretBytes::<MINI_SECRET_BYTES>::ZERO);
    let path = root(uri, mini_secret.expose_secret_mut())?;
    if path.is_empty() {
        keypair.expand(mini_secret.expose_secret());
        return Ok(());
    }
    parent.expand(mini_secret.expose_secret());
    derive_path(parent, path, keypair).map_err(UriError::InvalidPath)
}

// laws: unverified -- wipes secret state through foreign zeroize crate
/// Derives into `child` the junctions of `path` from `parent`, left to right; each failure is
/// reported when its junction is reached, and nothing is written on failure.
pub fn derive_path(parent: &Keypair, path: &[u8], child: &mut Keypair) -> Result<(), PathError> {
    if path.is_empty() {
        child.assign(parent);
        return Ok(());
    }
    let mut current = Keypair::ZERO;
    derive_junctions(parent, path, &mut current)?;
    child.assign(&current);
    Ok(())
}

/// Derives into `current` the junctions of `path` from `parent`, as [`derive_path`].
fn derive_junctions(parent: &Keypair, path: &[u8], current: &mut Keypair) -> Result<(), PathError> {
    let mut next = Keypair::ZERO;
    let mut next_chain_code = Zeroizing::new(SecretBytes::<CHAIN_CODE_BYTES>::ZERO);
    current.assign(parent);
    for junction in junctions(path) {
        let mut parsed = junction.map_err(path_error)?;
        match &mut parsed {
            Junction::Hard(chain_code) => {
                current.derive_hard(chain_code, &mut next);
                wipe::bytes(chain_code);
            }
            Junction::Soft(chain_code) => {
                let outcome = current
                    .derive_soft(chain_code, &mut next, next_chain_code.expose_secret_mut())
                    .map_err(|SoftDeriveError::UnexpectedIdentity| PathError::UnexpectedIdentity);
                wipe::bytes(chain_code);
                outcome?;
            }
        }
        current.assign(&next);
    }
    Ok(())
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Derives into `seed` the ed25519 seed of the secret URI `uri`: the root mini-secret taken as
/// the seed, then the hard junctions of its path. Nothing is written on failure.
pub fn seed_from_uri(uri: &[u8], seed: &mut Seed) -> Result<(), SeedUriError> {
    let mut parent = Seed::ZERO;
    seed_from_root(uri, &mut parent, seed)
}

/// Takes into `parent` the mini-secret of the root of `uri`, and derives from it into `seed`
/// the path after the root.
fn seed_from_root(uri: &[u8], parent: &mut Seed, seed: &mut Seed) -> Result<(), SeedUriError> {
    let path = root(uri, parent.expose_secret_mut()).map_err(SeedUriError::InvalidRoot)?;
    derive_seed_path(parent, path, seed).map_err(SeedUriError::InvalidPath)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Derives into `child` the hard junctions of `path` from the ed25519 seed `parent`, left to
/// right; each failure is reported when its junction is reached, and nothing is written on
/// failure.
pub fn derive_seed_path(parent: &Seed, path: &[u8], child: &mut Seed) -> Result<(), HardPathError> {
    derive_seed_path_into(parent.expose_secret(), path, child.expose_secret_mut())
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Derives into the seed bytes `child` the hard junctions of `path` from the seed bytes
/// `parent`, as [`derive_seed_path`]. Nothing is written on failure.
///
/// The seeds are read and written where they lie, so that no copy of either is left behind.
pub fn derive_seed_path_into(
    parent: &[u8; ed25519::SEED_BYTES],
    path: &[u8],
    child: &mut [u8; ed25519::SEED_BYTES],
) -> Result<(), HardPathError> {
    // The block wipes the running seed where it lies: `drop` would move it and wipe only the
    // copy.
    let derived = {
        let mut current = Seed::ZERO;
        let derived = derive_hard_junctions(parent, path, &mut current);
        if derived.is_ok() {
            *child = *current.expose_secret();
        }
        derived
    };
    // The register saves of the junction parser and of the seed wipes leave words of the
    // running seed in the dead frames of the calls, on a refused junction as on success: the
    // parent is copied before the first junction is read.
    bittensor_timing::wipe_stack::<SEED_PATH_STACK_WORDS>();
    derived
}

/// Derives into `current` the hard junctions of `path` from `parent`, as [`derive_seed_path`].
fn derive_hard_junctions(
    parent: &[u8; ed25519::SEED_BYTES],
    path: &[u8],
    current: &mut Seed,
) -> Result<(), HardPathError> {
    let mut next = Seed::ZERO;
    current.fill(parent);
    for junction in junctions(path) {
        let mut parsed = junction.map_err(hard_path_error)?;
        match &mut parsed {
            Junction::Hard(chain_code) => {
                current.derive_hard(chain_code, &mut next);
                wipe::bytes(chain_code);
            }
            Junction::Soft(chain_code) => {
                wipe::bytes(chain_code);
                return Err(HardPathError::UnexpectedSoftJunction);
            }
        }
        current.assign(&next);
    }
    Ok(())
}

/// The sr25519 path error of a junction that does not parse.
const fn path_error(failure: ParseError) -> PathError {
    match failure {
        ParseError::MalformedJunction => PathError::MalformedJunction,
        ParseError::TooLong => PathError::TooLong,
    }
}

/// The ed25519 path error of a junction that does not parse.
const fn hard_path_error(failure: ParseError) -> HardPathError {
    match failure {
        ParseError::MalformedJunction => HardPathError::MalformedJunction,
        ParseError::TooLong => HardPathError::TooLong,
    }
}

/// The path and the password of a tail split at its password separator, which the password side
/// starts with.
fn without_separator<'uri>(path: &'uri [u8], rest: &'uri [u8]) -> Option<(&'uri [u8], &'uri [u8])> {
    Some((path, rest.strip_prefix(&PASSWORD_SEPARATOR)?))
}

/// The position of the first `needle` in `haystack`.
fn find<const N: usize>(haystack: &[u8], needle: &[u8; N]) -> Option<usize> {
    haystack.array_windows::<N>().position(|window| window == needle)
}

/// The 64 digits of a `0x` seed phrase, if the phrase is one: `0x` and exactly 64 bytes.
fn hex_seed(phrase: &[u8]) -> Option<&[u8; HEX_SEED_DIGITS]> {
    <&[u8; HEX_SEED_DIGITS]>::try_from(phrase.strip_prefix(HEX_PREFIX)?).ok()
}

/// Decodes the 64 hex digits of a seed, of either case, into `seed` in constant time; a failure
/// leaves `seed` written for the caller to wipe.
// reason: timing barrier keeping secret hex decoding from moving past the restoring of the
// timing mode.
#[inline(never)]
fn decode_hex_seed(
    digits: &[u8; HEX_SEED_DIGITS],
    seed: &mut [u8; MINI_SECRET_BYTES],
) -> Result<(), UriError> {
    let _timing_guard = DataIndependentTiming::enable();
    let mut valid: u8 = HEX_VALID_MASK;
    let (pairs, _) = digits.as_chunks::<DIGITS_PER_BYTE>();
    // reason: 64 digits are the 32 pairs of the seed's bytes.
    for (slot, &[high, low]) in seed.iter_mut().zip(pairs) {
        let (high_nibble, high_ok) = hex_nibble(high);
        let (low_nibble, low_ok) = hex_nibble(low);
        valid &= high_ok & low_ok;
        *slot = (high_nibble << NIBBLE_BITS) | low_nibble;
    }
    if bittensor_timing::opaque(valid) == HEX_VALID_MASK {
        Ok(())
    } else {
        Err(UriError::InvalidHex)
    }
}

/// Returns `0xFF` when `diff < bound` and `0x00` otherwise, without branching.
const fn ct_lt_mask(diff: u8, bound: u8) -> u8 {
    let wide = u16::from_le_bytes([diff, 0]).wrapping_sub(u16::from_le_bytes([bound, 0]));
    let [_, high] = wide.to_le_bytes();
    high
}

/// Branchlessly decodes one ASCII hex digit into `(value, valid_mask)`, with `valid_mask == 0xFF`
/// for valid hex digits and `0x00` otherwise.
const fn hex_nibble(digit: u8) -> (u8, u8) {
    let dec = digit.wrapping_sub(b'0');
    let dec_mask = ct_lt_mask(dec, 10);
    let lower = digit.wrapping_sub(b'a');
    let lower_mask = ct_lt_mask(lower, 6);
    let upper = digit.wrapping_sub(b'A');
    let upper_mask = ct_lt_mask(upper, 6);
    let value = (dec & dec_mask)
        | (lower.wrapping_add(HEX_TEN) & lower_mask)
        | (upper.wrapping_add(HEX_TEN) & upper_mask);
    let valid = dec_mask | lower_mask | upper_mask;
    (value, valid)
}

/// The value of a decimal junction: digits after an optional `+`, within `u64`.
fn parse_u64(text: &[u8]) -> Option<u64> {
    let digits = text.strip_prefix(&[PLUS]).unwrap_or(text);
    if digits.is_empty() {
        return None;
    }
    let mut value: u64 = 0;
    for digit in digits {
        if !digit.is_ascii_digit() {
            return None;
        }
        value =
            value.checked_mul(DECIMAL_BASE)?.checked_add(u64::from(digit.wrapping_sub(b'0')))?;
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEX_ONES: &[u8] = b"0x1111111111111111111111111111111111111111111111111111111111111111";

    fn public(uri: &[u8]) -> Result<[u8; 32], UriError> {
        let mut keypair = Keypair::ZERO;
        keypair_from_uri(uri, &mut keypair)?;
        Ok(keypair.public_key().bytes)
    }

    fn root_secret(uri: &[u8]) -> Result<[u8; MINI_SECRET_BYTES], UriError> {
        let mut mini_secret = [0_u8; MINI_SECRET_BYTES];
        root(uri, &mut mini_secret).map(|_| mini_secret)
    }

    fn path_of(uri: &[u8]) -> &[u8] {
        root(uri, &mut [0; MINI_SECRET_BYTES]).unwrap()
    }

    fn derived(parent: &Keypair, path: &[u8]) -> Result<[u8; 32], PathError> {
        let mut child = Keypair::ZERO;
        derive_path(parent, path, &mut child)?;
        Ok(child.public_key().bytes)
    }

    /// `prefix`, then zeros, as a chain code.
    fn padded(prefix: &[u8]) -> [u8; 32] {
        let mut chain_code = [0_u8; 32];
        // reason: every prefix in the tests is shorter than a chain code.
        for (slot, byte) in chain_code.iter_mut().zip(prefix) {
            *slot = *byte;
        }
        chain_code
    }

    fn seed_public(uri: &[u8]) -> Result<[u8; 32], SeedUriError> {
        let mut seed = Seed::ZERO;
        seed_from_uri(uri, &mut seed)?;
        Ok(seed.public_key().bytes)
    }

    fn seed_bytes(uri: &[u8]) -> Result<[u8; 32], SeedUriError> {
        let mut seed = Seed::ZERO;
        seed_from_uri(uri, &mut seed)?;
        Ok(*seed.expose_secret())
    }

    #[test]
    fn ed25519_phrase_whitespace_and_password_newline_match_sp_core() {
        let alice = [DEVELOPMENT_PHRASE, b"//Alice"].concat();
        let expected = seed_bytes(&alice).unwrap();
        for spaces in 1..9 {
            let padding = [b' '; 8];
            let uri = [DEVELOPMENT_PHRASE, padding.get(..spaces).unwrap(), b"//Alice"].concat();
            assert_eq!(seed_bytes(&uri), Ok(expected), "{spaces}");
        }
        let doubled =
            b"bottom  drive obey lake curtain smoke basket hold race lonely fit walk//Alice";
        assert_eq!(seed_bytes(doubled), Ok(expected));
        let letters = b"abcdefghijklmnop";
        for suffix_len in 0..16 {
            let uri = [DEVELOPMENT_PHRASE, b"///password\n", &letters[..suffix_len]].concat();
            assert_eq!(
                seed_bytes(&uri),
                Err(SeedUriError::InvalidRoot(UriError::InvalidPassword)),
                "{suffix_len}"
            );
        }
    }

    #[test]
    fn ed25519_hex_phrase_trailing_spaces_are_rejected_atomically() {
        assert_eq!(seed_bytes(HEX_ONES), Ok([0x11; 32]));
        assert_eq!(seed_bytes(&[HEX_ONES, b"///password"].concat()), Ok([0x11; 32]));
        for suffix in [&b" "[..], b"   //Alice", b" ///password"] {
            let mut seed = Seed::ZERO;
            seed.fill(&[0xA5; 32]);
            let failure = seed_from_uri(&[HEX_ONES, suffix].concat(), &mut seed);
            assert!(
                matches!(failure, Err(SeedUriError::InvalidRoot(UriError::InvalidMnemonic(_)))),
                "{suffix:?}"
            );
            assert_eq!(seed.expose_secret(), &[0xA5; 32]);
        }
    }

    #[test]
    fn ed25519_paths_take_hard_junctions_only() {
        let mut parent = Seed::ZERO;
        parent.fill(&[1; 32]);
        let mut expected = Seed::ZERO;
        parent.derive_hard(&junction_chain_code(b"Alice").unwrap(), &mut expected);
        let mut child = Seed::ZERO;
        assert_eq!(derive_seed_path(&parent, b"//Alice", &mut child), Ok(()));
        assert_eq!(child.expose_secret(), expected.expose_secret());
        drop(expected);
        child.fill(&[0xA5; 32]);
        for (path, failure) in [
            (&b"/soft"[..], HardPathError::UnexpectedSoftJunction),
            (b"//Alice/soft//x/", HardPathError::UnexpectedSoftJunction),
            (b"//", HardPathError::MalformedJunction),
            (b"//a//", HardPathError::MalformedJunction),
            (b"Alice", HardPathError::MalformedJunction),
        ] {
            assert_eq!(derive_seed_path(&parent, path, &mut child), Err(failure), "{path:?}");
            assert_eq!(child.expose_secret(), &[0xA5; 32]);
        }
        assert_eq!(derive_seed_path(&parent, b"", &mut child), Ok(()));
        drop(parent);
        assert_eq!(child.expose_secret(), &[1; 32]);
        drop(child);
        assert_eq!(
            seed_public(b"/soft"),
            Err(SeedUriError::InvalidPath(HardPathError::UnexpectedSoftJunction))
        );
        assert_eq!(seed_public(b""), Err(SeedUriError::InvalidRoot(UriError::MissingPhrase)));
    }

    #[test]
    fn phrase_whitespace_and_password_newline_match_sp_core() {
        let alice = [DEVELOPMENT_PHRASE, b"//Alice"].concat();
        let expected = public(&alice).unwrap();
        for spaces in 1..9 {
            let padding = [b' '; 8];
            let uri = [DEVELOPMENT_PHRASE, padding.get(..spaces).unwrap(), b"//Alice"].concat();
            assert_eq!(public(&uri), Ok(expected), "{spaces}");
        }
        let doubled =
            b"bottom  drive obey lake curtain smoke basket hold race lonely fit walk//Alice";
        assert_eq!(public(doubled), Ok(expected));
        let letters = b"abcdefghijklmnop";
        for suffix_len in 0..16 {
            let uri = [DEVELOPMENT_PHRASE, b"///password\n", &letters[..suffix_len]].concat();
            assert_eq!(public(&uri).err(), Some(UriError::InvalidPassword), "{suffix_len}");
        }
    }

    #[test]
    fn chain_code_matches_substrate_junction_encoding() {
        assert_eq!(junction_chain_code(b"Alice"), Ok(padded(b"\x14Alice")));
        assert_eq!(junction_chain_code(b"0"), Ok([0; 32]));
        assert_eq!(junction_chain_code(b"+1"), Ok(padded(&[1])));
        assert_eq!(junction_chain_code(b"18446744073709551615"), Ok(padded(&[0xFF; 8])));
        assert_eq!(
            junction_chain_code(b"18446744073709551616"),
            Ok(padded(b"\x5018446744073709551616"))
        );
        let long = b"this-junction-is-deliberately-longer-than-thirty-two-bytes";
        let mut hash = Blake2b::<32>::EMPTY;
        hash.update(&[u8::try_from(long.len() * 4).unwrap()]);
        hash.update(long);
        let mut expected = [0_u8; 32];
        hash.finalize(&mut expected);
        assert_eq!(junction_chain_code(long), Ok(expected));
    }

    #[test]
    fn decimal_junction_parsing_matches_substrate() {
        assert_eq!(parse_u64(b"+0"), Some(0));
        assert_eq!(parse_u64(b"007"), Some(7));
        for text in [&b""[..], b"+", b"-0", b"_1", b"1_0", b" 1", b"1 ", b"18446744073709551616"] {
            assert_eq!(parse_u64(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_raw_seed_requires_the_0x_prefix() {
        let raw = [b'0'; 64];
        assert_eq!(root_secret(&[&b"0x"[..], &raw].concat()), Ok([0; MINI_SECRET_BYTES]));
        assert_eq!(public(&raw).err(), Some(UriError::InvalidMnemonic(MnemonicError::UnknownWord)));
    }

    #[test]
    fn hex_seeds_of_either_case_decode() {
        let lower = [&b"0x"[..], &[b'a'; 64]].concat();
        let upper = [&b"0x"[..], &[b'A'; 64]].concat();
        assert_eq!(root_secret(&lower), Ok([0xAA; 32]));
        assert_eq!(root_secret(&upper), Ok([0xAA; 32]));
        let mut invalid = [&b"0x"[..], &[b'1'; 64]].concat();
        if let Some(last) = invalid.last_mut() {
            *last = b'g';
        }
        assert_eq!(root_secret(&invalid).err(), Some(UriError::InvalidHex));
    }

    #[test]
    fn empty_junctions_and_uris_are_rejected() {
        assert_eq!(public(b"").err(), Some(UriError::MissingPhrase));
        assert_eq!(public(b"//").err(), Some(UriError::InvalidPath(PathError::MalformedJunction)));
        assert_eq!(
            public(b"//Alice/").err(),
            Some(UriError::InvalidPath(PathError::MalformedJunction))
        );
        let mut parent = Keypair::ZERO;
        parent.expand(&[1; 32]);
        for path in [&b"/soft///hard"[..], b"soft", b"/", b"x//Alice"] {
            assert_eq!(derived(&parent, path), Err(PathError::MalformedJunction));
        }
        assert_eq!(derived(&parent, b""), Ok(parent.public_key().bytes));
    }

    #[test]
    fn a_failure_at_the_phrase_wipes_the_root_secret() {
        let mut bad_hex = [&b"0x"[..], &[b'1'; 62]].concat();
        bad_hex.extend_from_slice(b"gg");
        let twelve = b"abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                       abandon abandon abandon";
        for uri in [&bad_hex[..], twelve] {
            let mut mini_secret = [0xA5_u8; MINI_SECRET_BYTES];
            let _: UriError = root(uri, &mut mini_secret).unwrap_err();
            assert_eq!(mini_secret, [0; MINI_SECRET_BYTES]);
        }
        let mut untouched = [0xA5_u8; MINI_SECRET_BYTES];
        assert_eq!(root(b"", &mut untouched), Err(UriError::MissingPhrase));
        assert_eq!(untouched, [0xA5; MINI_SECRET_BYTES]);
    }

    #[test]
    fn hex_phrase_trailing_spaces_are_rejected() {
        let expected = public(HEX_ONES).unwrap();
        assert_eq!(public(&[HEX_ONES, b"///password"].concat()), Ok(expected));
        assert_eq!(root_secret(HEX_ONES), Ok([0x11; 32]));
        for suffix in [&b" "[..], b"   //Alice", b" ///password"] {
            assert!(
                matches!(public(&[HEX_ONES, suffix].concat()), Err(UriError::InvalidMnemonic(_))),
                "{suffix:?}"
            );
        }
    }

    #[test]
    fn rejected_root_secrets_are_errors() {
        let mut short_hex = [&b"0x"[..], &[b'0'; 62]].concat();
        short_hex.extend_from_slice(b"gg");
        assert_eq!(root_secret(&short_hex).err(), Some(UriError::InvalidHex));
        let twelve = b"abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                       abandon abandon abandon";
        assert_eq!(
            root_secret(twelve).err(),
            Some(UriError::InvalidMnemonic(MnemonicError::ChecksumMismatch))
        );
    }

    #[test]
    fn a_path_is_the_text_behind_the_phrase() {
        let uri = [DEVELOPMENT_PHRASE, b"//Alice/0///secret"].concat();
        assert_eq!(path_of(&uri), b"//Alice/0");
        assert_eq!(path_of(b"//Alice"), b"//Alice");
        assert_eq!(path_of(b"///pass"), b"");
        let expected = [
            Ok(Junction::Hard(junction_chain_code(b"Alice").unwrap())),
            Ok(Junction::Soft([0; 32])),
        ];
        assert!(junctions(b"//Alice/0").eq(expected));
        let failing = [
            Ok(Junction::Soft(junction_chain_code(b"a").unwrap())),
            Err(ParseError::MalformedJunction),
        ];
        assert!(junctions(b"/a//").eq(failing));
    }

    #[test]
    fn branchless_hex_nibble_covers_all_bytes_and_junction_boundaries() {
        for byte in 0..=u8::MAX {
            let expected = match byte {
                b'0'..=b'9' => (byte - b'0', 0xFF),
                b'a'..=b'f' => (byte - b'a' + 10, 0xFF),
                b'A'..=b'F' => (byte - b'A' + 10, 0xFF),
                _ => (0, 0x00),
            };
            assert_eq!(hex_nibble(byte), expected, "byte {byte:#x}");
        }
        let exact_31 = [b'x'; 31];
        let mut expected_31 = [0_u8; 32];
        expected_31[0] = 31_u8 << 2_u32;
        // reason: `expected_31[1..]` and `exact_31` both hold 31 bytes.
        for (slot, byte) in expected_31.iter_mut().skip(1).zip(&exact_31) {
            *slot = *byte;
        }
        assert_eq!(junction_chain_code(&exact_31), Ok(expected_31));

        let exact_32 = [b'x'; 32];
        let mut expected_32 = [0_u8; 32];
        let mut hash = Blake2b::<32>::EMPTY;
        hash.update_public(&[32_u8 << 2_u32]);
        hash.update_public(&exact_32);
        hash.finalize_public(&mut expected_32);
        assert_eq!(junction_chain_code(&exact_32), Ok(expected_32));
    }
}
