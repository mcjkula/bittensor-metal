//! sr25519: Schnorr signatures over ristretto255 with Merlin transcripts, and their hard and soft
//! hierarchical derivation, as schnorrkel and Substrate define them.
//!
//! Spec: schnorrkel 0.11 (`SigningContext`, `sign`, `verify`, `derived_key_simple`,
//! `hard_derive_mini_secret_key`) with the mini-secret expanded in Ed25519 mode, as sp-core uses
//! it. Soft derivation derives the child nonce through its own transcript; `docs/SAFETY.md`
//! records that divergence from schnorrkel.

use core::error::Error;
use core::fmt;

use bittensor_timing::DataIndependentTiming;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::curve25519::edwards::Edwards25519;
use crate::curve25519::ristretto::{Ristretto255, RistrettoDecodeError};
use crate::curve25519::scalar::CanonicalScalar;
use crate::hash::sha2::{SHA512_DIGEST_BYTES, Sha512};
use crate::merlin::{LengthError, Transcript};
use crate::wipe::{self, SecretBytes};

/// Bytes of a mini-secret.
pub const MINI_SECRET_BYTES: usize = 32;

/// Bytes of one part of a keypair: the secret scalar, the nonce or the public key.
pub const KEY_BYTES: usize = 32;

/// Parts of a keypair: secret scalar, nonce, then public key.
const KEYPAIR_PARTS: usize = 3;

/// Bytes of an encoded keypair: secret scalar, nonce, then public key.
pub const KEYPAIR_BYTES: usize = KEYPAIR_PARTS * KEY_BYTES;

/// Bytes of an encoded signature.
pub const SIGNATURE_BYTES: usize = 64;

/// Bytes of a chain code.
pub const CHAIN_CODE_BYTES: usize = 32;

/// Bytes of the caller randomness of one signature.
pub const ENTROPY_BYTES: usize = 32;

/// The bit of the last signature byte that marks a schnorrkel signature.
const SIGNATURE_MARKER: u8 = 0x80;

/// The bits of the last scalar byte below the marker.
const SCALAR_TOP_MASK: u8 = 0x7F;

/// The bit of the top expanded byte that Ed25519 clamping sets.
const CLAMP_HIGH_BIT: u8 = 0x40;

/// The bits a division by the cofactor 8 shifts out of each byte.
const COFACTOR_SHIFT: u32 = 3;

/// The bits of the next byte that enter a byte when the scalar is divided by the cofactor.
const COFACTOR_CARRY_SHIFT: u32 = u8::BITS - COFACTOR_SHIFT;

/// The label of every signing transcript.
const SIGNING_CONTEXT: &[u8; 14] = b"SigningContext";

/// The label of every derivation transcript.
const DERIVATION_CONTEXT: &[u8; 20] = b"SchnorrRistrettoHDKD";

/// Words of stack below [`Keypair::sign`]'s frame that its calls reach on the Cortex-M33,
/// cleared by [`bittensor_timing::wipe_stack`] on both success and early failure.
const SIGN_STACK_WORDS: usize = 304;

/// A compressed ristretto255 public key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PublicKey {
    /// The encoding.
    pub bytes: [u8; KEY_BYTES],
}

/// A schnorrkel signature: the encoded commitment R, then the scalar s with the marker bit set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Signature {
    /// The encoding.
    pub bytes: [u8; SIGNATURE_BYTES],
}

/// The signing context and the message of one signing or verification; both are borrowed for the
/// call only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SignInput<'call> {
    /// The domain separation of the signature, `b"substrate"` on Substrate chains.
    pub context: &'call [u8],
    /// The signed message.
    pub message: &'call [u8],
}

/// A keypair: the secret scalar, the secret nonce and the public key, each 32 bytes.
///
/// Every value holds a canonical scalar and the public key of that scalar; the zero keypair, the
/// scalar zero and the identity, is one. The parts are wiped on drop, and a keypair is built and
/// copied in its place, never moved out of it.
///
/// The one exception is a caller's encoded keypair that the C interface lends in place to
/// [`Keypair::sign`] for a transaction, which signs whatever bytes it holds.
#[clippy::has_significant_drop]
#[repr(transparent)]
pub struct Keypair {
    /// The secret scalar, the nonce and the public key.
    parts: [[u8; KEY_BYTES]; KEYPAIR_PARTS],
}

const _: () = assert!(
    size_of::<Keypair>() == KEYPAIR_BYTES && align_of::<Keypair>() == 1,
    "a keypair is its bytes, so a caller's may be lent in place",
);

impl Keypair {
    /// The zero keypair, to be overwritten in its place.
    pub const ZERO: Self = Self { parts: [[0; KEY_BYTES]; KEYPAIR_PARTS] };

    /// Expands `mini_secret` into the keypair encoding `encoding` in Ed25519 mode: SHA-512, the
    /// low half clamped and divided by the cofactor as the secret scalar, the high half as the
    /// nonce, and the public key of the scalar.
    ///
    /// The encoding is written in place so that no copy of the secret is left behind.
    // reason: barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn expand_into(mini_secret: &[u8; MINI_SECRET_BYTES], encoding: &mut [u8; KEYPAIR_BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        // The digest is written where its halves belong: the low half becomes the secret scalar
        // in place, and the high half is the nonce.
        if let Some(expanded) = encoding.first_chunk_mut::<SHA512_DIGEST_BYTES>() {
            Sha512::hash32(mini_secret, expanded);
        }
        let (parts, _) = encoding.as_chunks_mut::<KEY_BYTES>();
        let [secret, _, public] = parts else {
            unreachable!("the encoding holds the three parts of 32 bytes")
        };
        divide_clamped_by_cofactor(secret);
        // reason: the shift leaves the value below 2^252, below the group order, so the low 252
        // bits hold it whole.
        let mut scalar = CanonicalScalar::ZERO;
        CanonicalScalar::from_low_252_bits_into(secret, &mut scalar);
        encode_public_key(&scalar, public);
    }

    /// Validates the parts of a keypair in place: `secret` is a canonical scalar and `public`
    /// its public key. Returns the public key it validated.
    // reason: barrier so that no secret arithmetic of the caller moves past
    // the restoring of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn validate<'key>(
        secret: &[u8; KEY_BYTES],
        public: &'key [u8; KEY_BYTES],
    ) -> Result<&'key [u8; KEY_BYTES], KeypairError> {
        let _timing_guard = DataIndependentTiming::enable();
        let mut scalar = CanonicalScalar::ZERO;
        if !CanonicalScalar::decode_into(secret, &mut scalar) {
            return Err(KeypairError::NonCanonical);
        }
        let mut expected = Zeroizing::new(SecretBytes::<KEY_BYTES>::ZERO);
        encode_public_key(&scalar, expected.expose_secret_mut());
        if bittensor_timing::eql(expected.expose_secret(), public) {
            Ok(public)
        } else {
            Err(KeypairError::PublicKeyMismatch)
        }
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Validates an encoded 96-byte keypair in place and returns its 32-byte public key.
    pub fn public_key_from_bytes(
        bytes: &[u8; KEYPAIR_BYTES],
    ) -> Result<&[u8; KEY_BYTES], KeypairError> {
        let (parts, _) = bytes.as_chunks::<KEY_BYTES>();
        let [secret, _, public] = parts else {
            unreachable!("the encoding holds the three parts of 32 bytes")
        };
        Self::validate(secret, public)
    }

    /// Exposes the encoded keypair, part by part, to the one operation that needs its bytes.
    #[must_use]
    pub const fn expose_secret(&self) -> &[[u8; KEY_BYTES]; KEYPAIR_PARTS] {
        &self.parts
    }

    /// The public key, a copy of the public part.
    #[must_use]
    pub const fn public_key(&self) -> PublicKey {
        let [_, _, public] = &self.parts;
        PublicKey { bytes: *public }
    }

    /// Writes to `signature` the encoded signature of `signing` with the witness drawn from the
    /// nonce and the caller randomness `entropy`. Nothing is written on failure.
    // reason: barrier so that no secret arithmetic of the caller moves past the
    // restoring of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn sign(
        &self,
        signing: &SignInput<'_>,
        entropy: &[u8; ENTROPY_BYTES],
        signature: &mut [u8; SIGNATURE_BYTES],
    ) -> Result<(), SignError> {
        let _timing_guard = DataIndependentTiming::enable();
        let signed = self.sign_steps(signing, entropy, signature);
        bittensor_timing::wipe_stack::<SIGN_STACK_WORDS>();
        signed
    }

    /// Derives into `child` the hard child of chain code `chain_code`: a mini-secret drawn from the
    /// secret scalar, expanded.
    // reason: barrier so that no secret arithmetic of the caller moves past the
    // restoring of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn derive_hard(&self, chain_code: &[u8; CHAIN_CODE_BYTES], child: &mut Self) {
        let _timing_guard = DataIndependentTiming::enable();
        let [secret, _, _] = &self.parts;
        let mut seed = Zeroizing::new(SecretBytes::<MINI_SECRET_BYTES>::ZERO);
        hard_seed(secret, chain_code, seed.expose_secret_mut());
        child.expand(seed.expose_secret());
    }

    /// Derives into `child` the soft child of chain code `chain_code`, whose public key follows
    /// from the parent's public key, and into `child_chain_code` the chain code of its children.
    /// Nothing is written on failure.
    // reason: barrier so that no secret arithmetic of the caller moves past the
    // restoring of the timing mode.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn derive_soft(
        &self,
        chain_code: &[u8; CHAIN_CODE_BYTES],
        child: &mut Self,
        child_chain_code: &mut [u8; CHAIN_CODE_BYTES],
    ) -> Result<(), SoftDeriveError> {
        let _timing_guard = DataIndependentTiming::enable();
        let [secret, _, _] = &self.parts;
        let mut wide = Zeroizing::new(SecretBytes::<SHA512_DIGEST_BYTES>::ZERO);
        let mut next_nonce = Zeroizing::new(SecretBytes::<KEY_BYTES>::ZERO);
        let mut next_chain_code = Zeroizing::new([0_u8; CHAIN_CODE_BYTES]);
        soft_challenges(
            &self.parts,
            chain_code,
            wide.expose_secret_mut(),
            next_nonce.expose_secret_mut(),
            &mut next_chain_code,
        );
        let mut delta = CanonicalScalar::ZERO;
        CanonicalScalar::from_wide_bytes_into(wide.expose_secret(), &mut delta);
        let mut scalar = CanonicalScalar::ZERO;
        CanonicalScalar::add_into(secret, delta.expose_secret(), &mut scalar);
        let mut point = Zeroizing::new(Ristretto255::IDENTITY);
        if !Ristretto255::mul_base(&scalar, &mut point) {
            return Err(SoftDeriveError::UnexpectedIdentity);
        }
        *child_chain_code = *next_chain_code;
        let [child_secret, child_nonce, child_public] = &mut child.parts;
        *child_secret = *scalar.expose_secret();
        *child_nonce = *next_nonce.expose_secret();
        *child_public = point.encode();
        Ok(())
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Expands `mini_secret` into this keypair in Ed25519 mode, as [`Keypair::expand_into`].
    pub fn expand(&mut self, mini_secret: &[u8; MINI_SECRET_BYTES]) {
        if let Some(encoding) = self.parts.as_flattened_mut().first_chunk_mut::<KEYPAIR_BYTES>() {
            Self::expand_into(mini_secret, encoding);
        }
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Admits the encoded keypair `bytes` into this keypair: a canonical secret scalar, a nonce,
    /// and the public key of the scalar. The keypair is wiped on failure.
    ///
    /// The bytes are read once, into this keypair, and validated there.
    pub fn admit(&mut self, bytes: &[u8; KEYPAIR_BYTES]) -> Result<(), KeypairError> {
        let (parts, _) = bytes.as_chunks::<KEY_BYTES>();
        // reason: the encoding holds the three parts of 32 bytes.
        for (part, byte_part) in self.parts.iter_mut().zip(parts) {
            *part = *byte_part;
        }
        let [secret, _, public] = &self.parts;
        match Self::validate(secret, public) {
            Ok(_) => Ok(()),
            Err(failure) => {
                self.zeroize();
                Err(failure)
            }
        }
    }

    /// Copies `source` into this keypair, in place.
    pub const fn assign(&mut self, source: &Self) {
        self.parts = source.parts;
    }

    /// Core signing steps of [`Keypair::sign`] inside data-independent timing mode; all secret
    /// locals drop before [`Keypair::sign`] wipes the stack below its frame.
    fn sign_steps(
        &self,
        signing: &SignInput<'_>,
        entropy: &[u8; ENTROPY_BYTES],
        signature: &mut [u8; SIGNATURE_BYTES],
    ) -> Result<(), SignError> {
        let [secret, nonce, public] = &self.parts;
        let mut wide = Zeroizing::new(SecretBytes::<SHA512_DIGEST_BYTES>::ZERO);
        let mut witness_scalar = CanonicalScalar::ZERO;
        let commitment_bytes;
        // The block wipes the transcript where it lies: `drop` would move it and wipe only the
        // copy.
        {
            let mut transcript = Transcript::EMPTY;
            start_signing(signing, &mut transcript).map_err(SignError::TooLong)?;
            transcript.append_array(b"proto-name", b"Schnorr-sig");
            transcript.append_array(b"sign:pk", public);
            // The block wipes the nonce-keyed transcript where it lies, likewise.
            {
                let mut witness = Transcript::EMPTY;
                witness.assign(&transcript);
                witness.rekey_with_witness_array(b"signing", nonce);
                witness.finalize_rng(b"rng", entropy);
                witness.fill_array(wide.expose_secret_mut());
            }
            CanonicalScalar::from_wide_bytes_into(wide.expose_secret(), &mut witness_scalar);
            let mut commitment = Zeroizing::new(Ristretto255::IDENTITY);
            if !Ristretto255::mul_base(&witness_scalar, &mut commitment) {
                return Err(SignError::UnexpectedIdentity);
            }
            commitment_bytes = commitment.encode();
            transcript.append_array(b"sign:R", &commitment_bytes);
            transcript.challenge_array(b"sign:c", wide.expose_secret_mut());
        }
        let mut challenge = CanonicalScalar::ZERO;
        CanonicalScalar::from_wide_bytes_into(wide.expose_secret(), &mut challenge);
        let mut response = CanonicalScalar::ZERO;
        CanonicalScalar::mul_add_reduced_into(
            challenge.expose_secret(),
            secret,
            witness_scalar.expose_secret(),
            &mut response,
        );
        // Every failure lies above, so the signature is written only once it is made.
        let bytes = signature;
        // reason: the commitment and the response are 32 bytes each, together the signature.
        for (slot, byte) in
            bytes.iter_mut().zip(commitment_bytes.iter().chain(response.expose_secret()))
        {
            *slot = *byte;
        }
        let [.., last] = bytes;
        *last |= SIGNATURE_MARKER;
        if cfg!(target_arch = "aarch64") {
            // reason: hides the marked byte from the optimizer on AArch64 so that the store of
            // the response stays one sequence of plain stores.
            *last = bittensor_timing::opaque(*last);
        }
        Ok(())
    }
}

impl Zeroize for Keypair {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        wipe::bytes(self.parts.as_flattened_mut());
    }
}

impl Drop for Keypair {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for Keypair {}

impl fmt::Debug for Keypair {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Keypair(<redacted>)")
    }
}

/// Reasons [`Keypair::admit`] rejects an encoded keypair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeypairError {
    /// The secret scalar is not below the group order.
    NonCanonical,
    /// The public key is not the public key of the secret scalar.
    PublicKeyMismatch,
}

impl fmt::Display for KeypairError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::NonCanonical => "sr25519 secret scalar is not below the group order",
            Self::PublicKeyMismatch => "sr25519 public key does not match the secret scalar",
        })
    }
}

impl Error for KeypairError {}

/// Reasons [`Keypair::sign`] makes no signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// The context or the message cannot be framed in the transcript.
    TooLong(LengthError),
    /// The witness scalar is zero, so the commitment is the identity.
    UnexpectedIdentity,
}

impl From<LengthError> for SignError {
    fn from(source: LengthError) -> Self {
        Self::TooLong(source)
    }
}

impl fmt::Display for SignError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::TooLong(_) => "sr25519 signing input exceeds transcript frame length",
            Self::UnexpectedIdentity => "sr25519 witness scalar produced the identity commitment",
        })
    }
}

impl Error for SignError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::TooLong(source) => Some(source),
            Self::UnexpectedIdentity => None,
        }
    }
}

/// Reasons [`verify`] cannot judge a signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    /// The public key encodes no ristretto255 element.
    InvalidPublicKey(RistrettoDecodeError),
    /// The signature lacks the schnorrkel marker bit.
    MissingMarker,
    /// The scalar of the signature is not below the group order.
    NonCanonical,
    /// The context or the message cannot be framed in the transcript.
    TooLong(LengthError),
}

impl From<RistrettoDecodeError> for VerifyError {
    fn from(source: RistrettoDecodeError) -> Self {
        Self::InvalidPublicKey(source)
    }
}

impl From<LengthError> for VerifyError {
    fn from(source: LengthError) -> Self {
        Self::TooLong(source)
    }
}

impl fmt::Display for VerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidPublicKey(_) => "sr25519 public key is not a valid ristretto255 encoding",
            Self::MissingMarker => "sr25519 signature lacks the schnorrkel marker bit",
            Self::NonCanonical => "sr25519 signature scalar is not below the group order",
            Self::TooLong(_) => "sr25519 verification input exceeds transcript frame length",
        })
    }
}

impl Error for VerifyError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidPublicKey(source) => Some(source),
            Self::TooLong(source) => Some(source),
            Self::MissingMarker | Self::NonCanonical => None,
        }
    }
}

/// Reasons [`Keypair::derive_soft`] derives no child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoftDeriveError {
    /// The child scalar is zero, so the child public key is the identity.
    UnexpectedIdentity,
}

impl fmt::Display for SoftDeriveError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnexpectedIdentity => {
                f.write_str("sr25519 soft-derived child public key is the identity")
            }
        }
    }
}

impl Error for SoftDeriveError {}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Verifies `signature` on `signing` under `public_key`, accepting points as schnorrkel does.
///
/// A well-formed signature that does not verify gives `Ok(false)`. The signature and the public key are public;
/// the context and the message may be confidential.
pub fn verify(
    signature: &Signature,
    public_key: &PublicKey,
    signing: &SignInput<'_>,
) -> Result<bool, VerifyError> {
    let (halves, _) = signature.bytes.as_chunks::<KEY_BYTES>();
    let mut commitment = [0_u8; KEY_BYTES];
    let mut response = [0_u8; KEY_BYTES];
    // reason: the signature holds two halves of 32 bytes, the commitment and the response.
    for (slot, half) in [&mut commitment, &mut response].into_iter().zip(halves) {
        *slot = *half;
    }
    let [.., last] = &mut response;
    if *last & SIGNATURE_MARKER == 0 {
        return Err(VerifyError::MissingMarker);
    }
    *last &= SCALAR_TOP_MASK;
    let mut response_scalar = CanonicalScalar::ZERO;
    if !CanonicalScalar::decode_into(&response, &mut response_scalar) {
        return Err(VerifyError::NonCanonical);
    }
    let negated =
        Ristretto255::decode(&public_key.bytes).map_err(VerifyError::InvalidPublicKey)?.point.neg();
    let mut challenge = CanonicalScalar::ZERO;
    verification_challenge_into(public_key, &commitment, signing, &mut challenge)
        .map_err(VerifyError::TooLong)?;
    let computed = Ristretto255 {
        point: Edwards25519::mul_double_base_vartime(&response_scalar, &negated, &challenge),
    };
    Ok(computed.encode() == commitment)
}

/// Writes the challenge scalar of a signature with `commitment` on `signing` under `public_key`
/// into `output`.
// reason: barrier so that the transcript's frame is released before the double-base
// multiplication: sr25519 verification peaks at 4,344 bytes of stack on Cortex-M33 with it and
// 4,472 without, for 80 bytes of code.
#[inline(never)]
fn verification_challenge_into(
    public_key: &PublicKey,
    commitment: &[u8; KEY_BYTES],
    signing: &SignInput<'_>,
    output: &mut CanonicalScalar,
) -> Result<(), LengthError> {
    let mut wide = Zeroizing::new(SecretBytes::<SHA512_DIGEST_BYTES>::ZERO);
    // The block wipes the transcript where it lies: `drop` would move it and wipe only the copy.
    {
        let mut transcript = Transcript::EMPTY;
        start_signing(signing, &mut transcript)?;
        transcript.append_array(b"proto-name", b"Schnorr-sig");
        transcript.append_array(b"sign:pk", &public_key.bytes);
        transcript.append_array(b"sign:R", commitment);
        transcript.challenge_array(b"sign:c", wide.expose_secret_mut());
    }
    CanonicalScalar::from_wide_bytes_into(wide.expose_secret(), output);
    Ok(())
}

/// Writes to `public` the encoded public key of the secret scalar `scalar`.
// reason: out of line, so that the point is no part of the frame of a rejected keypair: on
// Cortex-M33 the KAT's signature with a non-canonical secret takes 312 bytes of stack with it and
// 472 without, and every accepted keypair at most 56 more, within the frame it adds.
#[inline(never)]
fn encode_public_key(scalar: &CanonicalScalar, public: &mut [u8; KEY_BYTES]) {
    let point = Zeroizing::new(Ristretto255 { point: Edwards25519::mul_base(scalar) });
    *public = point.encode();
}

/// Draws into `seed` the mini-secret of the hard child of the secret scalar `secret` at
/// `chain_code`.
// reason: out of line, so that the transcript's frame is released before the expansion runs:
// on Cortex-M33 the sr25519 keypair of a URI and a path peak 216 bytes of stack lower with it,
// for 72 bytes of code.
#[inline(never)]
fn hard_seed(
    secret: &[u8; KEY_BYTES],
    chain_code: &[u8; CHAIN_CODE_BYTES],
    seed: &mut [u8; MINI_SECRET_BYTES],
) {
    let mut transcript = Transcript::EMPTY;
    start_derivation(chain_code, &mut transcript);
    transcript.append_array(b"secret-key", secret);
    transcript.challenge_array(b"HDKD-hard", seed);
}

/// Draws the challenges of a soft derivation from the public key and the nonce of the parent's
/// `parts` and its `chain_code`: into `wide` the scalar delta, into `next_nonce` the child nonce
/// and into `next_chain_code` the child chain code.
// reason: out of line, so that the frames of both transcripts are released before the child's
// public key is computed: on Cortex-M33 the KAT's soft and path derivations take 2,280 and 2,600
// bytes of stack with it and 2,512 and 2,832 without, for 64 bytes of code.
#[inline(never)]
fn soft_challenges(
    parts: &[[u8; KEY_BYTES]; KEYPAIR_PARTS],
    chain_code: &[u8; CHAIN_CODE_BYTES],
    wide: &mut [u8; SHA512_DIGEST_BYTES],
    next_nonce: &mut [u8; KEY_BYTES],
    next_chain_code: &mut [u8; CHAIN_CODE_BYTES],
) {
    let [_, nonce, public] = parts;
    let mut transcript = Transcript::EMPTY;
    start_derivation(chain_code, &mut transcript);
    transcript.append_array(b"public-key", public);
    transcript.challenge_array(b"HDKD-scalar", wide);
    // The block wipes the transcript that absorbed the nonce where it lies: `drop` would move it
    // and wipe only the copy.
    {
        let mut nonce_transcript = Transcript::EMPTY;
        nonce_transcript.start(DERIVATION_CONTEXT);
        nonce_transcript.append_array(b"sign-bytes", b"");
        nonce_transcript.append_array(b"old-nonce", nonce);
        nonce_transcript.challenge_array(b"HDKD-nonce", next_nonce);
    }
    transcript.challenge_array(b"HDKD-chaincode", next_chain_code);
}

/// Starts the signing transcript of `signing` in place: the context, then the message.
fn start_signing(signing: &SignInput<'_>, transcript: &mut Transcript) -> Result<(), LengthError> {
    transcript.start(SIGNING_CONTEXT);
    transcript.append_message(b"", signing.context)?;
    transcript.append_message(b"sign-bytes", signing.message)
}

/// Starts the derivation transcript of `chain_code` in place, under an empty signing message.
fn start_derivation(chain_code: &[u8; CHAIN_CODE_BYTES], transcript: &mut Transcript) {
    transcript.start(DERIVATION_CONTEXT);
    transcript.append_array(b"sign-bytes", b"");
    transcript.append_array(b"chain-code", chain_code);
}

/// Clamps `secret`, the low half of an expanded mini-secret, as Ed25519 clamps its top byte, and
/// divides it by the cofactor 8, in place.
fn divide_clamped_by_cofactor(secret: &mut [u8; KEY_BYTES]) {
    let [.., top] = secret;
    *top = (*top & SCALAR_TOP_MASK) | CLAMP_HIGH_BIT;
    // From the top byte down, each byte takes the low bits of the original byte above it.
    let mut above: u8 = 0;
    for byte in secret.iter_mut().rev() {
        let original = *byte;
        *byte = (original >> COFACTOR_SHIFT) | (above << COFACTOR_CARRY_SHIFT);
        above = original;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIGNING: SignInput<'static> = SignInput { context: b"test", message: b"hello" };

    fn keypair(fill: u8) -> Keypair {
        let mut keypair = Keypair::ZERO;
        keypair.expand(&[fill; MINI_SECRET_BYTES]);
        keypair
    }

    fn admitted(bytes: &[u8; KEYPAIR_BYTES]) -> Result<(), KeypairError> {
        let mut keypair = Keypair::ZERO;
        keypair.admit(bytes)
    }

    fn encoded(keypair: &Keypair) -> [u8; KEYPAIR_BYTES] {
        let mut bytes = [0_u8; KEYPAIR_BYTES];
        // reason: the flattened parts are the 96 bytes of the encoding.
        for (slot, byte) in bytes.iter_mut().zip(keypair.expose_secret().as_flattened()) {
            *slot = *byte;
        }
        bytes
    }

    fn signature(keypair: &Keypair) -> Signature {
        let mut signature = Signature { bytes: [0; SIGNATURE_BYTES] };
        keypair.sign(&SIGNING, &[2; ENTROPY_BYTES], &mut signature.bytes).unwrap();
        signature
    }

    #[test]
    fn an_expanded_secret_is_below_2_pow_252() {
        for fill in 0..=u8::MAX {
            let [secret, _, _] = *keypair(fill).expose_secret();
            let [.., top] = secret;
            assert!(top < 0x10, "{fill}");
        }
    }

    #[test]
    fn a_signature_verifies_and_carries_the_marker() {
        let owner = keypair(1);
        let signed = signature(&owner);
        let [.., last] = signed.bytes;
        assert_eq!(last & SIGNATURE_MARKER, SIGNATURE_MARKER);
        assert_eq!(verify(&signed, &owner.public_key(), &SIGNING), Ok(true));
        let other = SignInput { context: b"test", message: b"hellp" };
        assert_eq!(verify(&signed, &owner.public_key(), &other), Ok(false));
    }

    #[test]
    fn malformed_verifier_inputs_are_errors() {
        let owner = keypair(1);
        let mut signed = signature(&owner);
        let owner_public = owner.public_key();
        drop(owner);
        let mut public = owner_public;
        let [first, ..] = &mut public.bytes;
        *first |= 1;
        assert_eq!(
            verify(&signed, &public, &SIGNING),
            Err(VerifyError::InvalidPublicKey(RistrettoDecodeError::NonCanonical))
        );
        public.bytes = [0; KEY_BYTES];
        assert_eq!(verify(&signed, &public, &SIGNING), Ok(false));
        public = owner_public;
        let [leading, ..] = &mut signed.bytes;
        *leading |= 1;
        assert_eq!(verify(&signed, &public, &SIGNING), Ok(false));
    }

    #[test]
    fn a_public_key_of_no_element_is_an_invalid_encoding() {
        let signed = signature(&keypair(1));
        let mut public = PublicKey { bytes: [0; KEY_BYTES] };
        // The canonical, even field element 2 encodes no ristretto255 element.
        let [first, ..] = &mut public.bytes;
        *first = 2;
        assert_eq!(
            verify(&signed, &public, &SIGNING),
            Err(VerifyError::InvalidPublicKey(RistrettoDecodeError::InvalidEncoding))
        );
    }

    #[test]
    fn a_signature_without_the_marker_is_rejected() {
        let owner = keypair(1);
        let mut signed = signature(&owner);
        let [.., last] = &mut signed.bytes;
        *last &= SCALAR_TOP_MASK;
        assert_eq!(verify(&signed, &owner.public_key(), &SIGNING), Err(VerifyError::MissingMarker));
    }

    #[test]
    fn a_signature_scalar_above_the_order_is_rejected() {
        let owner = keypair(1);
        let mut signed = signature(&owner);
        for byte in signed.bytes.iter_mut().skip(KEY_BYTES) {
            *byte = 0xFF;
        }
        assert_eq!(verify(&signed, &owner.public_key(), &SIGNING), Err(VerifyError::NonCanonical));
    }

    #[test]
    fn soft_derivation_gives_a_nonzero_nonce() {
        let mut child = Keypair::ZERO;
        let mut chain_code = [0_u8; CHAIN_CODE_BYTES];
        keypair(1).derive_soft(&[2; CHAIN_CODE_BYTES], &mut child, &mut chain_code).unwrap();
        let encoding = encoded(&child);
        drop(child);
        assert_ne!(encoding.get(KEY_BYTES..2 * KEY_BYTES), Some(&[0; KEY_BYTES][..]));
        assert_ne!(chain_code, [0; CHAIN_CODE_BYTES]);
        assert_eq!(admitted(&encoding), Ok(()));
    }

    #[test]
    fn hard_derivation_gives_a_valid_keypair_apart_from_the_parent() {
        let parent = keypair(1);
        let mut child = Keypair::ZERO;
        parent.derive_hard(&[2; CHAIN_CODE_BYTES], &mut child);
        assert_eq!(admitted(&encoded(&child)), Ok(()));
        assert_ne!(child.public_key(), parent.public_key());
    }

    #[test]
    fn signing_preserves_borrowed_keypair_fields() {
        let owner = keypair(1);
        let before = encoded(&owner);
        let [_, nonce, public] = *owner.expose_secret();
        let signing = SignInput { context: &nonce, message: &public };
        let entropy = [2; ENTROPY_BYTES];
        let mut signed = Signature { bytes: [0; SIGNATURE_BYTES] };
        owner.sign(&signing, &entropy, &mut signed.bytes).unwrap();
        assert_eq!(encoded(&owner), before);
        assert_eq!(entropy, [2; ENTROPY_BYTES]);
        assert_eq!(verify(&signed, &owner.public_key(), &signing), Ok(true));
    }

    #[test]
    fn raw_keypair_validation_admits_only_matching_constructed_state() {
        let alice = encoded(&keypair(1));
        let bob = encoded(&keypair(2));
        assert_eq!(admitted(&alice), Ok(()));
        assert_eq!(admitted(&bob), Ok(()));
        let mut changed = alice;
        // reason: both encodings are 96 bytes.
        for (slot, byte) in changed.iter_mut().zip(bob).skip(2 * KEY_BYTES) {
            *slot = byte;
        }
        assert_eq!(admitted(&changed), Err(KeypairError::PublicKeyMismatch));
        changed = alice;
        for slot in changed.iter_mut().take(KEY_BYTES) {
            *slot = 0xFF;
        }
        assert_eq!(admitted(&changed), Err(KeypairError::NonCanonical));
        for slot in changed.iter_mut().take(KEY_BYTES) {
            *slot = 0;
        }
        for slot in changed.iter_mut().skip(2 * KEY_BYTES) {
            *slot = 0;
        }
        assert_eq!(admitted(&changed), Ok(()));
        changed = alice;
        for slot in changed.iter_mut().skip(KEY_BYTES).take(KEY_BYTES) {
            *slot = 0;
        }
        assert_eq!(admitted(&changed), Ok(()));
    }

    #[test]
    fn verification_follows_schnorrkel_identity_and_equation_acceptance() {
        let public = PublicKey { bytes: [0; KEY_BYTES] };
        let mut signed = Signature { bytes: [0; SIGNATURE_BYTES] };
        let basepoint = [
            0xE2, 0xF2, 0xAE, 0x0A, 0x6A, 0xBC, 0x4E, 0x71, 0xA8, 0x84, 0xA9, 0x61, 0xC5, 0x00,
            0x51, 0x5F, 0x58, 0xE3, 0x0B, 0x6A, 0xA5, 0x82, 0xDD, 0x8D, 0xB6, 0xA6, 0x59, 0x45,
            0xE0, 0x8D, 0x2D, 0x76,
        ];
        let mut response = [0_u8; KEY_BYTES];
        let [low, .., high] = &mut response;
        *low = 1;
        *high = SIGNATURE_MARKER;
        // reason: the two halves of 32 bytes fill the 64-byte signature.
        for (slot, byte) in signed.bytes.iter_mut().zip(basepoint.iter().chain(&response)) {
            *slot = *byte;
        }
        let signing = SignInput { context: b"substrate", message: b"identity equation" };
        assert_eq!(verify(&signed, &public, &signing), Ok(true));
        let mut twice = signed;
        if let Some(response_low) = twice.bytes.get_mut(KEY_BYTES) {
            *response_low = 2;
        }
        assert_eq!(verify(&twice, &public, &signing), Ok(false));
        let [first, ..] = &mut signed.bytes;
        *first |= 1;
        assert_eq!(verify(&signed, &public, &signing), Ok(false));
    }

    #[test]
    fn zeroize_clears_every_byte_of_a_keypair() {
        assert!(core::mem::needs_drop::<Keypair>());
        let mut keypair = Keypair::ZERO;
        keypair.expand(&[0x5A; MINI_SECRET_BYTES]);
        assert_ne!(keypair.expose_secret(), &[[0; KEY_BYTES]; KEYPAIR_PARTS]);
        keypair.zeroize();
        assert_eq!(keypair.expose_secret(), &[[0; KEY_BYTES]; KEYPAIR_PARTS]);
    }
}
