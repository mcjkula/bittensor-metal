//! Timelock encryption to a drand quicknet round, in the ciphertext format of the `tle` crate.
//!
//! The `FullIdent` identity-based encryption of Boneh and Franklin over BLS12-381 carries a
//! 32-byte AES-256 key, and AES-256-GCM carries the message.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::sha2::{self, Sha256};
use bittensor_crypto::wipe::SecretBytes;
use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::bls12_381::field::{self, Fr, FrReductionScratch, InverseError};
use crate::bls12_381::fp2::Fp2;
use crate::bls12_381::group::{self, g1, g2};
use crate::bls12_381::jacobian::{CanonicalScalar, ScalarScratch};
use crate::bls12_381::{hash_to_g1, pairing};
use crate::ibe::memory::{DecryptMemory, EncodedHeader, EncryptMemory, PhaseScratch};
use crate::{aes_gcm, cast, quicknet};

pub mod memory;

/// The name of the symmetric cipher in the ciphertext.
const CIPHER_SUITE: &[u8; 8] = b"AES_GCM_";

/// Bytes of a length prefix.
const LENGTH_PREFIX: usize = size_of::<u64>();

/// Bytes of the masked `FullIdent` values sigma and the AES key.
const MASK_BYTES: usize = sha2::SHA256_DIGEST_BYTES;

/// Bytes of the ciphertext before the AES-GCM ciphertext: U, V and W with their prefixes, and
/// the prefixes of the body and of the combined ciphertext and tag.
const PREFIX_BYTES: usize =
    g2::COMPRESSED_BYTES + 2 * (LENGTH_PREFIX + MASK_BYTES) + 2 * LENGTH_PREFIX;

/// Bytes of the ciphertext after the AES-GCM ciphertext: the tag, the nonce and the cipher suite
/// with their prefixes.
const SUFFIX_BYTES: usize =
    aes_gcm::TAG_BYTES + LENGTH_PREFIX + aes_gcm::NONCE_BYTES + LENGTH_PREFIX + CIPHER_SUITE.len();

/// Bytes of the body beyond its message: the prefix of the combined ciphertext and tag, the tag,
/// and the nonce with its prefix.
const BODY_FIXED_BYTES: usize =
    LENGTH_PREFIX + aes_gcm::TAG_BYTES + LENGTH_PREFIX + aes_gcm::NONCE_BYTES;

/// Words of stack below [`encrypt`]'s frame that [`bittensor_timing::wipe_stack`] clears once the header
/// and the ciphertext are written or refused: on the Cortex-M33 they cover the deepest words the
/// pairing and GHASH leave, 2,472 bytes below the frame.
///
/// The wipe reaches no deeper: for 1,020 and 1,730 words, the compiler saved the caller's r4 and
/// r5 in the frame of this instance, which would copy two of the caller's registers to the stack.
const ENCRYPT_STACK_WORDS: usize = 700;

/// Words of stack below [`decrypt`]'s frame that [`bittensor_timing::wipe_stack`] clears once recovery and
/// decryption finish or fail, covering `open_verified`'s full pairing, scalar multiplication, and
/// GHASH call tree on Cortex-M33.
const DECRYPT_STACK_WORDS: usize = 800;

/// Bytes of a ciphertext beyond its message.
pub const OVERHEAD_BYTES: usize = PREFIX_BYTES + SUFFIX_BYTES;

/// The caller's `FullIdent` scalar, AES-256 key and nonce, borrowed where the caller keeps and
/// wipes them.
///
/// The scalar and the key must be unpredictable, and the nonce unique for the key. [`encrypt`]
/// rejects a scalar that reduces to zero modulo r and an all-zero key.
pub struct Entropy<'secret> {
    /// The scalar, little-endian; it is reduced modulo r.
    pub scalar_le: &'secret [u8; field::FR_BYTES],
    /// The AES-256 key.
    pub aes_key: &'secret [u8; MASK_BYTES],
    /// The AES-GCM nonce.
    pub nonce: &'secret [u8; aes_gcm::NONCE_BYTES],
}

/// The scratch of [`encrypt`].
#[clippy::has_significant_drop]
pub struct Scratch {
    /// The scratch of the current phase.
    phase: PhaseScratch,
    /// The projective point U = r G.
    projective: g2::Projective,
    /// The encoded U, V and W.
    encoded: EncodedHeader,
}

/// The scratch of [`decrypt`].
#[clippy::has_significant_drop]
pub struct DecryptScratch {
    /// The scratch of the current phase.
    phase: PhaseScratch,
}

/// Why a message has no ciphertext length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CiphertextLenError {
    /// The ciphertext would be longer than `usize::MAX` bytes.
    LengthOverflow,
    /// The message is longer than AES-GCM seals.
    MessageTooLong,
}

impl fmt::Display for CiphertextLenError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::LengthOverflow => "timelock ciphertext length overflows usize",
            Self::MessageTooLong => "timelock plaintext exceeds AES-GCM message length limit",
        })
    }
}

impl Error for CiphertextLenError {}

/// Why a message is not encrypted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncryptError {
    /// The public key is the point at infinity.
    InfinityPublicKey,
    /// The AES key is all zero.
    InvalidAesKey,
    /// Round 0 does not exist.
    InvalidRound,
    /// The scalar reduces to zero modulo r.
    InvalidScalar,
    /// The ciphertext would be longer than `usize::MAX` bytes.
    LengthOverflow,
    /// The message is longer than AES-GCM seals.
    MessageTooLong,
    /// The output is shorter than the ciphertext.
    OutputTooSmall {
        /// Bytes of the ciphertext.
        required: usize,
    },
    /// An inversion met zero, which no valid key gives.
    Pairing(InverseError),
    /// The public key does not decode to a point of G2.
    PublicKey(group::DecodeError),
}

impl From<InverseError> for EncryptError {
    fn from(source: InverseError) -> Self {
        Self::Pairing(source)
    }
}

impl From<group::DecodeError> for EncryptError {
    fn from(source: group::DecodeError) -> Self {
        Self::PublicKey(source)
    }
}

impl fmt::Display for EncryptError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InfinityPublicKey => f.write_str("timelock public key is the point at infinity"),
            Self::InvalidAesKey => f.write_str("timelock AES key is all zero"),
            Self::InvalidRound => f.write_str("drand quicknet round zero does not exist"),
            Self::InvalidScalar => {
                f.write_str("timelock encryption scalar reduces to zero modulo r")
            }
            Self::LengthOverflow => f.write_str("timelock ciphertext length overflows usize"),
            Self::MessageTooLong => {
                f.write_str("timelock plaintext exceeds AES-GCM message length limit")
            }
            Self::OutputTooSmall { required } => {
                write!(f, "timelock ciphertext output buffer requires {required} bytes")
            }
            Self::Pairing(_) => f.write_str("timelock pairing inversion failed"),
            Self::PublicKey(_) => f.write_str("timelock public key encoding is invalid"),
        }
    }
}

impl Error for EncryptError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Pairing(source) => Some(source),
            Self::PublicKey(source) => Some(source),
            Self::InfinityPublicKey
            | Self::InvalidAesKey
            | Self::InvalidRound
            | Self::InvalidScalar
            | Self::LengthOverflow
            | Self::MessageTooLong
            | Self::OutputTooSmall { required: _ } => None,
        }
    }
}

/// Why a ciphertext does not decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CiphertextError {
    /// The nonce is not 12 bytes long.
    InvalidNonceLength,
    /// V is not 32 bytes long.
    InvalidVLength,
    /// W is not 32 bytes long.
    InvalidWLength,
    /// A length prefix does not fit `usize`.
    LengthOverflow,
    /// The message is longer than AES-GCM opens.
    MessageTooLong,
    /// U does not decode to a point of G2.
    Point(group::DecodeError),
    /// The combined ciphertext is shorter than a tag.
    TagMissing,
    /// The ciphertext ends inside a field.
    UnexpectedEnd,
    /// The cipher suite is not AES-GCM.
    UnsupportedCipherSuite,
}

impl From<group::DecodeError> for CiphertextError {
    fn from(source: group::DecodeError) -> Self {
        Self::Point(source)
    }
}

impl fmt::Display for CiphertextError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidNonceLength => "timelock ciphertext nonce length is not 12 bytes",
            Self::InvalidVLength => "timelock ciphertext V field length is not 32 bytes",
            Self::InvalidWLength => "timelock ciphertext W field length is not 32 bytes",
            Self::LengthOverflow => "timelock ciphertext length prefix overflows usize",
            Self::MessageTooLong => "timelock ciphertext body exceeds AES-GCM message length limit",
            Self::Point(_) => "timelock ciphertext U point encoding is invalid",
            Self::TagMissing => "timelock ciphertext body is shorter than an authentication tag",
            Self::UnexpectedEnd => "timelock ciphertext ended before a field completed",
            Self::UnsupportedCipherSuite => "timelock ciphertext cipher suite is not AES-GCM",
        })
    }
}

impl Error for CiphertextError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Point(source) => Some(source),
            Self::InvalidNonceLength
            | Self::InvalidVLength
            | Self::InvalidWLength
            | Self::LengthOverflow
            | Self::MessageTooLong
            | Self::TagMissing
            | Self::UnexpectedEnd
            | Self::UnsupportedCipherSuite => None,
        }
    }
}

/// Why a ciphertext is not decrypted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecryptError {
    /// The ciphertext does not decode.
    Ciphertext(CiphertextError),
    /// U is not r G for the r that the recovered sigma and key give.
    FullIdentMismatch,
    /// The output is shorter than the message.
    OutputTooSmall {
        /// Bytes of the message.
        required: usize,
    },
    /// An inversion met zero, which no valid signature gives.
    Pairing(InverseError),
    /// The pulse does not verify.
    Pulse(quicknet::VerifyError),
    /// The tag does not authenticate the message.
    TagMismatch,
}

impl From<CiphertextError> for DecryptError {
    fn from(source: CiphertextError) -> Self {
        Self::Ciphertext(source)
    }
}

impl From<InverseError> for DecryptError {
    fn from(source: InverseError) -> Self {
        Self::Pairing(source)
    }
}

impl From<quicknet::VerifyError> for DecryptError {
    fn from(source: quicknet::VerifyError) -> Self {
        Self::Pulse(source)
    }
}

impl fmt::Display for DecryptError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Ciphertext(_) => f.write_str("timelock ciphertext is malformed"),
            Self::FullIdentMismatch => f.write_str("timelock FullIdent U point check failed"),
            Self::OutputTooSmall { required } => {
                write!(f, "timelock plaintext output buffer requires {required} bytes")
            }
            Self::Pairing(_) => f.write_str("timelock pairing inversion failed"),
            Self::Pulse(_) => f.write_str("drand quicknet pulse verification failed"),
            Self::TagMismatch => {
                f.write_str("timelock AES-GCM authentication tag does not match ciphertext")
            }
        }
    }
}

impl Error for DecryptError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Ciphertext(source) => Some(source),
            Self::Pairing(source) => Some(source),
            Self::Pulse(source) => Some(source),
            Self::FullIdentMismatch | Self::OutputTooSmall { required: _ } | Self::TagMismatch => {
                None
            }
        }
    }
}

// laws: unverified -- derived Debug formats inner foreign SecretBytes field
/// The secrets of a header while it is built.
#[derive(Debug)]
struct HeaderScratch {
    /// The scalar r of H3.
    scalar: CanonicalScalar,
    /// sigma.
    sigma: SecretBytes<MASK_BYTES>,
    /// r times the public key, affine.
    public_key_times_r: g2::Point,
}

/// The parts of a ciphertext, borrowed from it.
#[derive(Debug)]
#[expect(clippy::min_ident_chars, reason = "u, v and w are the names of FullIdent")]
struct CiphertextView<'input> {
    /// U.
    u: g2::SubgroupPoint,
    /// V.
    v: &'input [u8; MASK_BYTES],
    /// W.
    w: &'input [u8; MASK_BYTES],
    /// The AES-GCM ciphertext.
    ciphertext: &'input [u8],
    /// The tag.
    tag: [u8; aes_gcm::TAG_BYTES],
    /// The nonce.
    nonce: [u8; aes_gcm::NONCE_BYTES],
}

/// The pulse that unlocks a ciphertext.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Pulse<'input> {
    /// The drand public key.
    pub public_key: &'input [u8; g2::COMPRESSED_BYTES],
    /// The compressed G1 signature.
    pub signature_bytes: &'input [u8; field::FP_BYTES],
    /// The round.
    pub round: u64,
    /// The randomness of the pulse.
    pub randomness: &'input [u8; sha2::SHA256_DIGEST_BYTES],
}

impl fmt::Debug for Entropy<'_> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Entropy(<redacted>)")
    }
}

impl Scratch {
    /// Scratch of zeros.
    pub const ZERO: Self = Self {
        phase: PhaseScratch::EMPTY,
        projective: g2::Projective { x: Fp2::ZERO, y: Fp2::ZERO, z: Fp2::ZERO },
        encoded: EncodedHeader::ZERO,
    };
}

impl Zeroize for Scratch {
    // laws: unverified -- wipes timelock scratch state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.phase.zeroize();
        self.projective.zeroize();
        self.encoded.zeroize();
    }
}

impl Drop for Scratch {
    // laws: unverified -- wipes timelock scratch state on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Scratch {}

impl fmt::Debug for Scratch {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Scratch(<redacted>)")
    }
}

impl DecryptMemory for Scratch {
    // laws: unverified -- switches phase scratch holding foreign SecretBytes and zeroize
    fn scalar(&mut self) -> &mut ScalarScratch<Fp2> {
        self.phase.scalar()
    }

    // laws: unverified -- switches phase scratch holding foreign SecretBytes and zeroize
    fn pairing(&mut self) -> &mut pairing::SecretScratch {
        self.phase.pairing()
    }

    // laws: unverified -- switches phase scratch holding foreign SecretBytes and zeroize
    fn aes_gcm(&mut self) -> &mut aes_gcm::Scratch {
        self.phase.aes_gcm()
    }
}

impl EncryptMemory for Scratch {
    // laws: unverified -- switches phase scratch holding foreign SecretBytes and zeroize
    fn reduction(&mut self) -> &mut FrReductionScratch {
        self.phase.reduction()
    }

    // laws: unverified -- switches phase scratch holding foreign SecretBytes and zeroize
    fn scalar_and_projective(&mut self) -> (&mut ScalarScratch<Fp2>, &mut g2::Projective) {
        (self.phase.scalar(), &mut self.projective)
    }

    // laws: unverified -- borrows encoded header holding foreign SecretBytes carrier
    fn encoded(&mut self) -> &mut EncodedHeader {
        &mut self.encoded
    }
}

impl DecryptScratch {
    /// Scratch of zeros.
    pub const ZERO: Self = Self { phase: PhaseScratch::EMPTY };
}

impl Zeroize for DecryptScratch {
    // laws: unverified -- wipes decryption phase scratch through foreign zeroize crate
    fn zeroize(&mut self) {
        self.phase.zeroize();
    }
}

impl Drop for DecryptScratch {
    // laws: unverified -- wipes decryption phase scratch on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for DecryptScratch {}

impl fmt::Debug for DecryptScratch {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptScratch(<redacted>)")
    }
}

impl DecryptMemory for DecryptScratch {
    // laws: unverified -- switches phase scratch via zeroize and slice flattening
    fn scalar(&mut self) -> &mut ScalarScratch<Fp2> {
        self.phase.scalar()
    }

    // laws: unverified -- switches phase scratch via zeroize and slice flattening
    fn pairing(&mut self) -> &mut pairing::SecretScratch {
        self.phase.pairing()
    }

    // laws: unverified -- switches phase scratch via zeroize and slice flattening
    fn aes_gcm(&mut self) -> &mut aes_gcm::Scratch {
        self.phase.aes_gcm()
    }
}

impl HeaderScratch {
    /// Scratch of zeros.
    const ZERO: Self = Self {
        scalar: CanonicalScalar::ZERO,
        sigma: SecretBytes::ZERO,
        public_key_times_r: g2::Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: false },
    };
}

impl Zeroize for HeaderScratch {
    // laws: unverified -- wipes header secrets through foreign zeroize crate
    fn zeroize(&mut self) {
        self.scalar.zeroize();
        self.sigma.zeroize();
        self.public_key_times_r.zeroize();
    }
}

/// Returns the length of the ciphertext of a message of `plaintext_len` bytes.
pub const fn ciphertext_len(plaintext_len: usize) -> Result<usize, CiphertextLenError> {
    let Some(len) = plaintext_len.checked_add(OVERHEAD_BYTES) else {
        return Err(CiphertextLenError::LengthOverflow);
    };
    match aes_gcm::validate_message_length(plaintext_len) {
        Ok(_) => Ok(len),
        Err(aes_gcm::MessageLengthError::MessageTooLong) => Err(CiphertextLenError::MessageTooLong),
    }
}

// laws: unverified -- generic EncryptMemory parameter and FullIdent cryptographic pipeline
/// Encrypts `plaintext` to `round` under the drand public key into the start of `output`, and
/// returns the length of the ciphertext. The scratch is wiped whether or not it succeeds.
pub fn encrypt<M: EncryptMemory>(
    public_key: &[u8; g2::COMPRESSED_BYTES],
    plaintext: &[u8],
    round: u64,
    entropy: &Entropy<'_>,
    scratch: &mut M,
    output: &mut [u8],
) -> Result<usize, EncryptError> {
    encrypt_with(
        public_key,
        plaintext,
        round,
        entropy,
        output.len(),
        |len| output.get_mut(..len),
        scratch,
    )
}

// laws: unverified -- generic EncryptMemory and callback parameters under timing barrier
/// Encrypts `plaintext` to `round` into a lazily acquired output buffer.
///
/// Calls `output` only after all validation, capacity checks against `output_len`, and header
/// sealing succeed. The scratch is wiped whether or not it succeeds.
// reason: barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
#[inline(never)]
pub fn encrypt_with<'output, M: EncryptMemory, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    public_key: &[u8; g2::COMPRESSED_BYTES],
    plaintext: &[u8],
    round: u64,
    entropy: &Entropy<'_>,
    output_len: usize,
    output: F,
    scratch: &mut M,
) -> Result<usize, EncryptError> {
    let _timing_guard = DataIndependentTiming::enable();
    let result =
        encrypt_in_timing(public_key, plaintext, round, entropy, output_len, output, scratch);
    scratch.zeroize();
    result
}

/// [`encrypt_with`] for a caller that holds the timing mode.
fn encrypt_in_timing<'output, M: EncryptMemory, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    public_key: &[u8; g2::COMPRESSED_BYTES],
    plaintext: &[u8],
    round: u64,
    entropy: &Entropy<'_>,
    output_len: usize,
    output: F,
    scratch: &mut M,
) -> Result<usize, EncryptError> {
    let len = ciphertext_len(plaintext.len()).map_err(|error| match error {
        CiphertextLenError::LengthOverflow => EncryptError::LengthOverflow,
        CiphertextLenError::MessageTooLong => EncryptError::MessageTooLong,
    })?;
    if bittensor_timing::eql(entropy.aes_key, &[0; MASK_BYTES]) {
        return Err(EncryptError::InvalidAesKey);
    }
    let required = EncryptError::OutputTooSmall { required: len };
    if output_len < len {
        return Err(required);
    }
    let identity_digest = quicknet::round_identity(round)
        .map_err(|quicknet::RoundError::InvalidRound| EncryptError::InvalidRound)?;
    let decoded = g2::decode_compressed(public_key);
    // reason: the key is borrowed where it was decoded; a moved key is a second copy on the stack,
    // 656 against 464 bytes at the peak of a refused encryption.
    let decoded_key = match &decoded {
        Ok(key) => key,
        Err(error) => return Err(EncryptError::PublicKey(*error)),
    };
    if decoded_key.point().infinity {
        return Err(EncryptError::InfinityPublicKey);
    }
    let sealed = match finish_header(&identity_digest, entropy, decoded_key, scratch) {
        Ok(()) => match output(len) {
            Some(ciphertext) if ciphertext.len() == len => {
                write_ciphertext(plaintext, entropy, scratch, ciphertext)
            }
            Some(_) | None => Err(required),
        },
        Err(failure) => Err(failure),
    };
    // The field products of the pairing and the GHASH multiplications leave words of the
    // pairing and of H in the dead frames of the calls, on a late refusal as on success. The
    // refusals above compute nothing secret, and are not wiped.
    bittensor_timing::wipe_stack::<ENCRYPT_STACK_WORDS>();
    sealed
}

/// Writes U, V and W into the scratch.
// reason: compiles 1 copy of header sealing as a barrier for unknown operands.
#[inline(never)]
fn finish_header<M: EncryptMemory>(
    identity_digest: &[u8; sha2::SHA256_DIGEST_BYTES],
    entropy: &Entropy<'_>,
    public_key: &g2::SubgroupPoint,
    scratch: &mut M,
) -> Result<(), EncryptError> {
    let mut state = Zeroizing::new(HeaderScratch::ZERO);
    derive_header_scalar(entropy, scratch, &mut state)?;
    multiply_header_points(public_key, scratch, &mut state)?;
    let message_on_curve = hash_to_g1::hash(identity_digest, quicknet::DST);
    let pairing_scratch = scratch.pairing();
    pairing::pair_secret(message_on_curve.point(), &state.public_key_times_r, pairing_scratch)?;
    let mut v_mask = Zeroizing::new(SecretBytes::<MASK_BYTES>::ZERO);
    h2(pairing_scratch, v_mask.expose_secret_mut());
    let mut w_mask = Zeroizing::new(SecretBytes::<MASK_BYTES>::ZERO);
    sha256(state.sigma.expose_secret(), w_mask.expose_secret_mut());
    scratch.encoded().mask(
        state.sigma.expose_secret(),
        v_mask.expose_secret(),
        entropy.aes_key,
        w_mask.expose_secret(),
    );
    Ok(())
}

/// Writes sigma and the scalar r of H3 into the header scratch.
// reason: compiles 1 copy of scalar derivation as a barrier for unknown operands.
#[inline(never)]
fn derive_header_scalar<M: EncryptMemory>(
    entropy: &Entropy<'_>,
    scratch: &mut M,
    output: &mut HeaderScratch,
) -> Result<(), EncryptError> {
    let mut scalar_be = Zeroizing::new(SecretBytes::<{ field::FR_BYTES }>::ZERO);
    // reason: both arrays hold the bytes of one scalar.
    for (byte, source) in
        scalar_be.expose_secret_mut().iter_mut().zip(entropy.scalar_le.iter().rev())
    {
        *byte = *source;
    }
    let mut reduced_scalar_le = Zeroizing::new(SecretBytes::<{ field::FR_BYTES }>::ZERO);
    Fr::reduce_be_to_bytes(
        scalar_be.expose_secret(),
        scratch.reduction(),
        reduced_scalar_le.expose_secret_mut(),
    );
    if bittensor_timing::eql(reduced_scalar_le.expose_secret(), &[0; field::FR_BYTES]) {
        return Err(EncryptError::InvalidScalar);
    }
    sha256(reduced_scalar_le.expose_secret(), output.sigma.expose_secret_mut());
    h3(output.sigma.expose_secret(), entropy.aes_key, output.scalar.expose_secret_mut());
    Ok(())
}

/// Writes U = r G into the scratch and r times the public key into the header scratch.
// reason: compiles 1 copy of header multiplication as a barrier for unknown operands.
#[inline(never)]
fn multiply_header_points<M: EncryptMemory>(
    public_key: &g2::SubgroupPoint,
    scratch: &mut M,
    output: &mut HeaderScratch,
) -> Result<(), InverseError> {
    let (scalar_scratch, projective) = scratch.scalar_and_projective();
    let mut public_key_projective = Zeroizing::new(g2::Projective::INFINITY);
    g2::mul_scalar_projective_secret(
        public_key,
        &output.scalar,
        scalar_scratch,
        &mut public_key_projective,
    )?;
    g2::Projective::mul_scalar_projective_comb_secret(
        &g2::GENERATOR_COMB,
        &output.scalar,
        scalar_scratch,
        projective,
    );
    let mut u_affine = g2::Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: true };
    g2::Projective::to_affine_pair_secret(
        projective,
        &public_key_projective,
        scalar_scratch,
        &mut u_affine,
        &mut output.public_key_times_r,
    )?;
    scratch.encoded().put_u(&g2::encode_compressed(&u_affine));
    Ok(())
}

/// Writes the ciphertext of the header in the scratch and of `plaintext` into `output`, which is
/// exactly as long as the ciphertext.
// reason: compiles 1 copy of ciphertext sealing as a barrier for unknown operands.
#[inline(never)]
fn write_ciphertext<M: EncryptMemory>(
    plaintext: &[u8],
    entropy: &Entropy<'_>,
    scratch: &mut M,
    output: &mut [u8],
) -> Result<usize, EncryptError> {
    let len = output.len();
    let required = EncryptError::OutputTooSmall { required: len };
    let (prefix, rest) = output.split_first_chunk_mut::<PREFIX_BYTES>().ok_or(required)?;
    let (ciphertext, suffix) = rest.split_last_chunk_mut::<SUFFIX_BYTES>().ok_or(required)?;
    scratch.encoded().write_prefix(plaintext.len(), prefix);
    let tag =
        aes_gcm::seal(plaintext, *entropy.nonce, entropy.aes_key, scratch.aes_gcm(), ciphertext)
            .map_err(|error| match error {
                aes_gcm::SealError::MessageTooLong => EncryptError::MessageTooLong,
                aes_gcm::SealError::LengthMismatch { plaintext: _, ciphertext: _ } => required,
            })?;
    write_suffix(tag, *entropy.nonce, suffix);
    Ok(len)
}

/// Writes the tag, the nonce and the cipher suite with their prefixes.
fn write_suffix(
    tag: [u8; aes_gcm::TAG_BYTES],
    nonce: [u8; aes_gcm::NONCE_BYTES],
    suffix: &mut [u8; SUFFIX_BYTES],
) {
    let nonce_len = cast::widen_usize_to_u64(aes_gcm::NONCE_BYTES).to_le_bytes();
    let suite_len = cast::widen_usize_to_u64(CIPHER_SUITE.len()).to_le_bytes();
    let fields = tag.iter().chain(&nonce_len).chain(&nonce).chain(&suite_len).chain(CIPHER_SUITE);
    // reason: the fields are exactly the suffix, as its length is defined.
    for (byte, source) in suffix.iter_mut().zip(fields) {
        *byte = *source;
    }
}

// laws: unverified -- generic DecryptMemory parameter and FullIdent decryption pipeline
/// Decrypts a ciphertext with the pulse of `round` into the start of `output`, and returns the
/// length of the message.
///
/// The pulse is verified, the AES key is recovered with its signature, the `FullIdent` relation is
/// checked, and the message is opened. The scratch is wiped whether or not it succeeds.
pub fn decrypt<M: DecryptMemory>(
    public_key: &[u8; g2::COMPRESSED_BYTES],
    signature_bytes: &[u8; field::FP_BYTES],
    round: u64,
    randomness: &[u8; sha2::SHA256_DIGEST_BYTES],
    ciphertext_bytes: &[u8],
    scratch: &mut M,
    output: &mut [u8],
) -> Result<usize, DecryptError> {
    let pulse = Pulse { public_key, signature_bytes, round, randomness };
    decrypt_with(&pulse, ciphertext_bytes, output.len(), |len| output.get_mut(..len), scratch)
}

// laws: unverified -- generic DecryptMemory and callback parameters under timing barrier
/// Decrypts a ciphertext with `pulse` into a lazily acquired output buffer.
///
/// Calls `output` only after capacity, pulse verification, `FullIdent` verification, and AES-GCM
/// tag verification succeed. The scratch is wiped whether or not it succeeds.
// reason: barrier so that no secret arithmetic of the caller moves past the
// restoring of the timing mode.
#[inline(never)]
pub fn decrypt_with<'output, M: DecryptMemory, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    pulse: &Pulse<'_>,
    ciphertext_bytes: &[u8],
    output_len: usize,
    output: F,
    scratch: &mut M,
) -> Result<usize, DecryptError> {
    let _timing_guard = DataIndependentTiming::enable();
    let result = decrypt_in_timing(pulse, ciphertext_bytes, output_len, output, scratch);
    scratch.zeroize();
    result
}

/// [`decrypt_with`] for a caller that holds the timing mode.
fn decrypt_in_timing<'output, M: DecryptMemory, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    pulse: &Pulse<'_>,
    ciphertext_bytes: &[u8],
    output_len: usize,
    output: F,
    scratch: &mut M,
) -> Result<usize, DecryptError> {
    let ciphertext = decode_ciphertext(ciphertext_bytes)?;
    let required = ciphertext.ciphertext.len();
    if output_len < required {
        return Err(DecryptError::OutputTooSmall { required });
    }
    let signature = verify_pulse(pulse, scratch.pairing())?;
    let opened = open_verified(&signature, &ciphertext, output, scratch);
    // The field products of the pairing, the scalar multiplication and GHASH leave words of the
    // recovered secrets in the dead frames of the calls, on a late refusal as on success. The
    // refusals above compute nothing secret, and are not wiped.
    bittensor_timing::wipe_stack::<DECRYPT_STACK_WORDS>();
    opened
}

/// Verifies the public drand pulse and returns its decoded G1 signature.
// reason: acts as a stack barrier so pulse verification stays out of decrypt's 800-word wipe.
#[inline(never)]
fn verify_pulse(
    pulse: &Pulse<'_>,
    scratch: &mut pairing::SecretScratch,
) -> Result<g1::SubgroupPoint, DecryptError> {
    quicknet::verify(
        pulse.public_key,
        pulse.signature_bytes,
        pulse.round,
        pulse.randomness,
        scratch,
    )
    .map_err(DecryptError::Pulse)
}

/// Recovers sigma and the AES key from a verified pulse signature, checks U, and opens the
/// message into the buffer `output` returns after tag verification succeeds.
// reason: barrier so that the recovered-secret frames lie below `decrypt_in_timing`, where the
// stack wipe reaches them.
#[inline(never)]
fn open_verified<'output, M: DecryptMemory, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    signature: &g1::SubgroupPoint,
    ciphertext: &CiphertextView<'_>,
    output: F,
    scratch: &mut M,
) -> Result<usize, DecryptError> {
    let pairing_scratch = scratch.pairing();
    pairing::pair_secret(signature.point(), ciphertext.u.point(), pairing_scratch)?;
    let mut v_mask = Zeroizing::new(SecretBytes::<MASK_BYTES>::ZERO);
    h2(pairing_scratch, v_mask.expose_secret_mut());
    let mut sigma = Zeroizing::new(SecretBytes::<MASK_BYTES>::ZERO);
    xor32(ciphertext.v, v_mask.expose_secret(), sigma.expose_secret_mut());
    let mut w_mask = Zeroizing::new(SecretBytes::<MASK_BYTES>::ZERO);
    sha256(sigma.expose_secret(), w_mask.expose_secret_mut());
    let mut aes_key = Zeroizing::new(SecretBytes::<MASK_BYTES>::ZERO);
    xor32(ciphertext.w, w_mask.expose_secret(), aes_key.expose_secret_mut());
    check_u(&sigma, &aes_key, &ciphertext.u, scratch)?;
    let required = ciphertext.ciphertext.len();
    aes_gcm::open_with(
        ciphertext.ciphertext,
        ciphertext.tag,
        ciphertext.nonce,
        aes_key.expose_secret(),
        required,
        output,
        scratch.aes_gcm(),
    )
    .map_err(|error| match error {
        aes_gcm::OpenError::TagMismatch => DecryptError::TagMismatch,
        aes_gcm::OpenError::MessageTooLong => {
            DecryptError::Ciphertext(CiphertextError::MessageTooLong)
        }
        aes_gcm::OpenError::LengthMismatch { ciphertext: needed, plaintext: _ } => {
            DecryptError::OutputTooSmall { required: needed }
        }
    })?;
    Ok(required)
}

/// Checks that U is r G for the r of H3 of sigma and the AES key.
// reason: kept out of line so its projective point, affine point, and scalar locals are popped
// before `aes_gcm::open` executes (-700 B M33 stack).
#[inline(never)]
#[expect(clippy::min_ident_chars, reason = "u is the name of FullIdent")]
fn check_u<M: DecryptMemory>(
    sigma: &SecretBytes<MASK_BYTES>,
    aes_key: &SecretBytes<MASK_BYTES>,
    u: &g2::SubgroupPoint,
    scratch: &mut M,
) -> Result<(), DecryptError> {
    let mut scalar = Zeroizing::new(CanonicalScalar::ZERO);
    h3(sigma.expose_secret(), aes_key.expose_secret(), scalar.expose_secret_mut());
    let scalar_scratch = scratch.scalar();
    let mut projective = Zeroizing::new(g2::Projective::INFINITY);
    g2::Projective::mul_scalar_projective_comb_secret(
        &g2::GENERATOR_COMB,
        &scalar,
        scalar_scratch,
        &mut projective,
    );
    let mut u_check = Zeroizing::new(g2::Point { x: Fp2::ZERO, y: Fp2::ZERO, infinity: true });
    g2::Projective::to_affine_secret(&projective, scalar_scratch, &mut u_check)?;
    let MatchedU = validate_g2_equal(g2_equal_secret(&u_check, u.point()))?;
    Ok(())
}

/// Writes H2 of the value of the last pairing: the SHA-256 digest of its arkworks encoding.
fn h2(scratch: &mut pairing::SecretScratch, output: &mut [u8; MASK_BYTES]) {
    let (value, fp12_scratch) = scratch.value_and_fp12();
    let mut state = Sha256::EMPTY;
    value.absorb_ark(fp12_scratch, &mut state);
    state.finalize(output);
}

/// Writes the SHA-256 digest of `input` into `output`.
fn sha256(input: &[u8], output: &mut [u8; sha2::SHA256_DIGEST_BYTES]) {
    let mut state = Sha256::EMPTY;
    state.update(input);
    state.finalize(output);
}

/// Writes H3 of `a` and `b`: their SHA-256 digest, read as a big-endian integer and reduced
/// modulo r, as 32 little-endian bytes.
#[expect(clippy::min_ident_chars, reason = "a and b are the two inputs of H3")]
fn h3(a: &[u8; MASK_BYTES], b: &[u8; MASK_BYTES], output: &mut [u8; field::FR_BYTES]) {
    let mut digest_bytes = Zeroizing::new(SecretBytes::<{ sha2::SHA256_DIGEST_BYTES }>::ZERO);
    let mut state = Sha256::EMPTY;
    state.update(a);
    state.update(b);
    state.finalize(digest_bytes.expose_secret_mut());
    Fr::reduce_canonical_be(digest_bytes.expose_secret(), output);
}

/// Returns the parts of a ciphertext.
#[expect(clippy::min_ident_chars, reason = "u, v and w are the names of FullIdent")]
fn decode_ciphertext(input: &[u8]) -> Result<CiphertextView<'_>, CiphertextError> {
    let (u_bytes, mut rest) = input
        .split_first_chunk::<{ g2::COMPRESSED_BYTES }>()
        .ok_or(CiphertextError::UnexpectedEnd)?;
    let u = g2::decode_compressed(u_bytes)?;
    let v_bytes = decode_vec(&mut rest)?;
    let v = <&[u8; MASK_BYTES]>::try_from(v_bytes)
        .map_err(|_length| CiphertextError::InvalidVLength)?;
    let w_bytes = decode_vec(&mut rest)?;
    let w = <&[u8; MASK_BYTES]>::try_from(w_bytes)
        .map_err(|_length| CiphertextError::InvalidWLength)?;
    let mut body = decode_vec(&mut rest)?;
    let combined = decode_vec(&mut body)?;
    let (ciphertext, tag) =
        combined.split_last_chunk::<{ aes_gcm::TAG_BYTES }>().ok_or(CiphertextError::TagMissing)?;
    let nonce_bytes = decode_vec(&mut body)?;
    let nonce = <[u8; aes_gcm::NONCE_BYTES]>::try_from(nonce_bytes)
        .map_err(|_length| CiphertextError::InvalidNonceLength)?;
    if aes_gcm::validate_message_length(ciphertext.len()).is_err() {
        return Err(CiphertextError::MessageTooLong);
    }
    let suite = decode_vec(&mut rest)?;
    if suite != CIPHER_SUITE {
        return Err(CiphertextError::UnsupportedCipherSuite);
    }
    Ok(CiphertextView { u, v, w, ciphertext, tag: *tag, nonce })
}

/// Returns the next length-prefixed field of `input` and advances past it.
fn decode_vec<'input>(input: &mut &'input [u8]) -> Result<&'input [u8], CiphertextError> {
    let (prefix, rest) =
        input.split_first_chunk::<LENGTH_PREFIX>().ok_or(CiphertextError::UnexpectedEnd)?;
    let len = usize::try_from(u64::from_le_bytes(*prefix))
        .map_err(|_overflow| CiphertextError::LengthOverflow)?;
    let (value, rest) = rest.split_at_checked(len).ok_or(CiphertextError::UnexpectedEnd)?;
    *input = rest;
    Ok(value)
}

/// Writes `a ^ b` into `output`.
// reason: acts as a barrier so each byte is read as an unknown operand.
#[inline(never)]
#[expect(clippy::min_ident_chars, reason = "a and b are the two operands")]
fn xor32(a: &[u8; MASK_BYTES], b: &[u8; MASK_BYTES], output: &mut [u8; MASK_BYTES]) {
    // reason: the three arrays hold `MASK_BYTES` bytes by their types.
    for ((byte, left), right) in output.iter_mut().zip(a).zip(b) {
        *byte = bittensor_timing::opaque(*left) ^ bittensor_timing::opaque(*right);
    }
}

/// Returns 1 when two affine points have the same Montgomery limbs and infinity flag, and 0
/// otherwise, after reading all of both.
// reason: acts as a barrier so each limb is read as an unknown operand.
#[inline(never)]
#[expect(clippy::min_ident_chars, reason = "a and b are the two points")]
fn g2_equal_secret(a: &g2::Point, b: &g2::Point) -> u64 {
    let mut difference: u64 = 0;
    // reason: both lists name the four coordinates of a point in one order.
    for (left, right) in
        [&a.x.c0, &a.x.c1, &a.y.c0, &a.y.c1].into_iter().zip([&b.x.c0, &b.x.c1, &b.y.c0, &b.y.c1])
    {
        // reason: every coordinate holds `FP_LIMBS` limbs by its type.
        for (left_limb, right_limb) in left.montgomery_limbs().iter().zip(right.montgomery_limbs())
        {
            difference |= bittensor_timing::opaque_u64(*left_limb)
                ^ bittensor_timing::opaque_u64(*right_limb);
        }
    }
    difference |= u64::from(u8::from(a.infinity) ^ u8::from(b.infinity));
    let observed = bittensor_timing::opaque_u64(difference);
    // reason: bit 63 of `x | -x` is 1 iff `x != 0`, without a branch.
    ((observed | observed.wrapping_neg()) >> 63_u32) ^ 1
}

/// Zero-sized witness that the recomputed `FullIdent` `U` matched the ciphertext's `U`.
struct MatchedU;

/// Returns [`MatchedU`] when `equal` is 1.
// reason: acts as a barrier so the flag is read as an unknown operand.
#[inline(never)]
fn validate_g2_equal(equal: u64) -> Result<MatchedU, DecryptError> {
    if bittensor_timing::opaque_u64(equal) != 1 {
        return Err(DecryptError::FullIdentMismatch);
    }
    Ok(MatchedU)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;

    use vectors::foreign;
    use vectors::table::Row;

    use super::*;

    /// The fixed-length bytes of the hex cell `field_name` of `row`.
    fn array<const N: usize>(row: &Row, field_name: &str) -> [u8; N] {
        row.get(field_name)
            .expect("the table has the field")
            .parse_bytes()
            .expect("the cell holds the length")
    }

    #[test]
    fn h3_matches_the_foreign_table() {
        for row in foreign::FULLIDENT_H3.rows() {
            let mut scalar = [0_u8; field::FR_BYTES];
            h3(&array(&row, "a"), &array(&row, "b"), &mut scalar);
            assert_eq!(scalar, array::<{ field::FR_BYTES }>(&row, "scalar_ark_le"));
        }
    }

    #[test]
    fn h3_of_sigma_and_the_key_is_the_r_of_the_foreign_entropy() {
        for row in foreign::FULLIDENT_ENTROPY.rows() {
            let mut scalar = [0_u8; field::FR_BYTES];
            h3(&array(&row, "sigma"), &array(&row, "aes_key"), &mut scalar);
            assert_eq!(scalar, array::<{ field::FR_BYTES }>(&row, "r_ark_le"));
        }
    }

    #[test]
    fn decoding_a_length_prefix_beyond_the_input_is_truncated() {
        let input = [0xFF_u8; LENGTH_PREFIX];
        let mut rest = input.as_slice();
        assert_eq!(decode_vec(&mut rest), Err(CiphertextError::UnexpectedEnd));
        let mut short = [0_u8; 7].as_slice();
        assert_eq!(decode_vec(&mut short), Err(CiphertextError::UnexpectedEnd));
    }

    #[test]
    fn secret_scratch_debug_outputs_are_redacted() {
        assert_eq!(format!("{:?}", Scratch::ZERO), "Scratch(<redacted>)");
        assert_eq!(format!("{:?}", DecryptScratch::ZERO), "DecryptScratch(<redacted>)");
    }
}
