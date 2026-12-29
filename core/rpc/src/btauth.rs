//! The `btauth/1` signing payload, HTTP headers, `BTHMSG01` envelope, and signature verification.
//!
//! Encoders run in two passes: `measure` validates the fields and counts the bytes, and the plan
//! it returns writes them. Decoders and verifiers borrow inputs and use caller-owned buffers.

use core::error::Error;
use core::{fmt, str};

use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::hash::{self, sha2};
use bittensor_crypto::{ed25519, sr25519, ss58, wipe};
use bittensor_scale::compact;

use crate::json::hex;
use crate::sink::Sink;
use crate::unicode_uppercase;

/// Bytes of a classical sr25519 or ed25519 signature.
pub const SIGNATURE_BYTES: usize = 64;

/// Bytes of a hashed v1 (`BTHMSG01`) signature envelope.
pub const HASHED_SIGNATURE_BYTES: usize = 138;

/// Bytes of a hashed v1 account descriptor (`version || scheme || initial_commitment`).
pub const HASHED_DESCRIPTOR_BYTES: usize = 34;

/// Bytes of an account identifier, public key, or hashed v1 key commitment.
pub const ACCOUNT_BYTES: usize = 32;

/// Base of decimal digits.
const DECIMAL_BASE: u64 = 10;

/// ASCII DEL byte, forbidden in HTTP header fields.
const ASCII_DEL: u8 = 0x7F;

/// Bytes of the `BTHMSG01` envelope magic prefix.
const HASHED_MAGIC_BYTES: usize = 8;

/// Magic prefix of every hashed v1 message signature envelope.
const HASHED_MESSAGE_MAGIC: &[u8; HASHED_MAGIC_BYTES] = b"BTHMSG01";

/// Protocol version byte of a hashed v1 descriptor.
const HASHED_VERSION: u8 = 1;

/// Wire scheme tag of hashed v1 sr25519 (`Scheme::Sr25519`).
const HASHED_WIRE_SR25519: u8 = 1;

/// Wire scheme tag of hashed v1 ed25519 (`Scheme::Ed25519`).
const HASHED_WIRE_ED25519: u8 = 3;

/// Crypto type code of ed25519.
const CRYPTO_TYPE_ED25519: u8 = 0;

/// Crypto type code of sr25519.
const CRYPTO_TYPE_SR25519: u8 = 1;

/// Crypto type code of hashed v1 sr25519.
const CRYPTO_TYPE_HASHED: u8 = 4;

/// Crypto type code of hashed v1 ed25519.
const CRYPTO_TYPE_HASHED_ED25519: u8 = 6;

/// Lowest post-quantum crypto type code (`ML-DSA-65` rotating).
const MIN_PQ_CRYPTO_TYPE: u8 = 7;

/// Highest post-quantum crypto type code (`Falcon-1024` rotating).
const MAX_PQ_CRYPTO_TYPE: u8 = 12;

/// Domain prefix for hashed v1 key commitments.
const HASHED_KEY_DOMAIN: &[u8] = b"bittensor/hashed/v1/key";

/// Domain prefix for hashed v1 permanent account identifiers.
const HASHED_ACCOUNT_DOMAIN: &[u8] = b"bittensor/hashed/v1/account";

/// Domain prefix for hashed v1 arbitrary message signing payloads.
const HASHED_MESSAGE_DOMAIN: &[u8] = b"bittensor/hashed/v1/message";

/// Substrate signing context used for sr25519 signatures.
const SR25519_CONTEXT: &[u8] = b"substrate";

/// Largest value representable as a SCALE `Compact<u32>` length in `usize`.
const MAX_COMPACT_U32_LEN: usize = 0xFFFF_FFFF;

/// Canonical and alias names of post-quantum schemes rejected by `btauth/1`.
const POST_QUANTUM_NAMES: [&[u8]; 11] = [
    b"mldsa65",
    b"ms",
    b"ml-dsa-65",
    b"mldsa",
    b"ml-dsa",
    b"falcon512",
    b"falcon-512",
    b"hashed-falcon512",
    b"falcon1024",
    b"falcon-1024",
    b"hashed-falcon1024",
];

const _: () = assert!(
    HASHED_MAGIC_BYTES + HASHED_DESCRIPTOR_BYTES + ACCOUNT_BYTES + SIGNATURE_BYTES
        == HASHED_SIGNATURE_BYTES,
    "BTHMSG01 envelope layout",
);

const _: () = assert!(2 + ACCOUNT_BYTES == HASHED_DESCRIPTOR_BYTES, "hashed descriptor layout");

/// Reasons a payload or a header set is not encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// An address is not SS58 text.
    InvalidAddress(ss58::DecodeError),
    /// The encoding is longer than `usize` counts.
    LengthOverflow,
    /// The method or the target is not UTF-8, or a legacy header uses a hashed scheme.
    MalformedLine,
    /// The output buffer is shorter than the encoded payload or headers.
    OutputTooSmall {
        /// Exact bytes the encoding needs.
        required: usize,
    },
    /// The method or the target holds a line feed or a carriage return.
    UnexpectedLineBreak,
}

impl From<ss58::DecodeError> for EncodeError {
    // laws: unverified -- wraps foreign error type from bittensor_crypto
    fn from(source: ss58::DecodeError) -> Self {
        Self::InvalidAddress(source)
    }
}

impl fmt::Display for EncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidAddress(_) => f.write_str("SS58 address is invalid"),
            Self::LengthOverflow => f.write_str("btauth/1 encoding length overflows usize"),
            Self::MalformedLine => f.write_str("btauth/1 line or scheme is malformed"),
            Self::OutputTooSmall { required } => {
                write!(f, "output buffer is smaller than the {required} required bytes")
            }
            Self::UnexpectedLineBreak => f.write_str("btauth/1 method or target has a line break"),
        }
    }
}

impl Error for EncodeError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidAddress(source) => Some(source),
            Self::LengthOverflow
            | Self::MalformedLine
            | Self::OutputTooSmall { required: _ }
            | Self::UnexpectedLineBreak => None,
        }
    }
}

/// Reasons a signature scheme identifier or name is rejected by `btauth/1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchemeError {
    /// The scheme identifier or name is not recognized.
    UnknownScheme,
    /// Post-quantum schemes (`ML-DSA-65`, `Falcon-512`, `Falcon-1024`) are unsupported in
    /// `btauth/1`.
    UnsupportedPostQuantum,
}

impl fmt::Display for SchemeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::UnknownScheme => "btauth/1 signature scheme is unknown",
            Self::UnsupportedPostQuantum => {
                "post-quantum signature scheme is unsupported in btauth/1"
            }
        })
    }
}

impl Error for SchemeError {}

/// Reasons [`decode_headers`] rejects a `btauth/1` HTTP header block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// A `btauth/1` header appears more than once.
    DuplicateHeader,
    /// An SS58 address header is not valid SS58 text.
    InvalidAddress(ss58::DecodeError),
    /// The `X-Bittensor-Crypto` header names an unknown or unsupported scheme.
    InvalidScheme(SchemeError),
    /// A header line lacks a colon or holds forbidden control bytes.
    MalformedHeader,
    /// The `X-Bittensor-Nonce` header is not an unsigned 64-bit decimal integer.
    MalformedNonce,
    /// The `X-Bittensor-Signature` header is not valid hexadecimal text.
    MalformedSignature,
    /// The required `X-Bittensor-Nonce` header is absent.
    MissingNonce,
    /// The required `X-Bittensor-Hotkey` header is absent.
    MissingSender,
    /// The required `X-Bittensor-Signature` header is absent.
    MissingSignature,
    /// The required `X-Bittensor-Version` header is absent.
    MissingVersion,
    /// The caller's signature output buffer is shorter than the decoded signature.
    OutputTooSmall,
    /// The decoded signature byte length does not match the declared scheme.
    SignatureLengthMismatch,
    /// The `X-Bittensor-Version` header is not `"1"`.
    UnsupportedVersion,
}

impl From<ss58::DecodeError> for DecodeError {
    // laws: unverified -- wraps foreign error type from bittensor_crypto
    fn from(source: ss58::DecodeError) -> Self {
        Self::InvalidAddress(source)
    }
}

impl From<SchemeError> for DecodeError {
    fn from(source: SchemeError) -> Self {
        Self::InvalidScheme(source)
    }
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::DuplicateHeader => "btauth/1 header appears more than once",
            Self::InvalidAddress(_) => "btauth/1 SS58 address header is invalid",
            Self::InvalidScheme(_) => "btauth/1 crypto header scheme is invalid",
            Self::MalformedHeader => "btauth/1 HTTP header line is malformed",
            Self::MalformedNonce => "btauth/1 nonce header is not a valid u64 decimal",
            Self::MalformedSignature => "btauth/1 signature header is not valid hex",
            Self::MissingNonce => "btauth/1 nonce header is missing",
            Self::MissingSender => "btauth/1 hotkey header is missing",
            Self::MissingSignature => "btauth/1 signature header is missing",
            Self::MissingVersion => "btauth/1 version header is missing",
            Self::OutputTooSmall => "signature output buffer is too small",
            Self::SignatureLengthMismatch => "decoded signature length does not match scheme",
            Self::UnsupportedVersion => "btauth/1 version header is unsupported",
        })
    }
}

impl Error for DecodeError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidAddress(source) => Some(source),
            Self::InvalidScheme(source) => Some(source),
            Self::DuplicateHeader
            | Self::MalformedHeader
            | Self::MalformedNonce
            | Self::MalformedSignature
            | Self::MissingNonce
            | Self::MissingSender
            | Self::MissingSignature
            | Self::MissingVersion
            | Self::OutputTooSmall
            | Self::SignatureLengthMismatch
            | Self::UnsupportedVersion => None,
        }
    }
}

/// Reasons [`encode_hashed_envelope`] rejects a `BTHMSG01` envelope construction request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvelopeError {
    /// The generation-0 public key does not hash to `initial_commitment`.
    CommitmentMismatch,
    /// The initial commitment is all zeros.
    InvalidCommitment,
    /// Hashed message signing requires generation 0 to be retired on chain (`generation >= 1`).
    InvalidGeneration,
    /// Only hashed schemes (`Hashed` and `HashedEd25519`) use a `BTHMSG01` envelope.
    UnsupportedScheme,
}

impl fmt::Display for EnvelopeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::CommitmentMismatch => "generation-0 public key does not match initial commitment",
            Self::InvalidCommitment => "hashed account initial commitment is all zeros",
            Self::InvalidGeneration => "hashed message signing requires generation 1 or higher",
            Self::UnsupportedScheme => "signature scheme does not use a BTHMSG01 envelope",
        })
    }
}

impl Error for EnvelopeError {}

/// Reasons `btauth/1` signature or request verification fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    /// The hashed descriptor's derived account does not match the sender's account identifier.
    AccountMismatch,
    /// The generation-0 public key does not hash to the descriptor's initial commitment.
    CommitmentMismatch,
    /// The Ed25519 signature or public key is not well formed.
    InvalidEd25519(ed25519::VerifyError),
    /// The canonical signing payload could not be encoded.
    InvalidPayload(EncodeError),
    /// The sr25519 signature or public key is not well formed.
    InvalidSr25519(sr25519::VerifyError),
    /// The `BTHMSG01` envelope magic, scheme tag, or commitment is malformed.
    MalformedEnvelope,
    /// The `X-Bittensor-Receiver` header is absent when required or names another hotkey.
    ReceiverMismatch,
    /// The declared or supplied signature scheme does not match the caller-trusted scheme.
    SchemeMismatch,
    /// The caller's scratch buffer is shorter than verification requires.
    ScratchTooSmall,
    /// The cryptographic signature does not verify against the payload and public key.
    SignatureMismatch,
    /// The `BTHMSG01` descriptor version is not supported.
    UnsupportedEnvelopeVersion,
}

impl From<ed25519::VerifyError> for VerifyError {
    // laws: unverified -- wraps foreign error type from bittensor_crypto
    fn from(source: ed25519::VerifyError) -> Self {
        Self::InvalidEd25519(source)
    }
}

impl From<EncodeError> for VerifyError {
    // laws: unverified -- wraps EncodeError carrying foreign bittensor_crypto error type
    fn from(source: EncodeError) -> Self {
        Self::InvalidPayload(source)
    }
}

impl From<sr25519::VerifyError> for VerifyError {
    // laws: unverified -- wraps foreign error type from bittensor_crypto
    fn from(source: sr25519::VerifyError) -> Self {
        Self::InvalidSr25519(source)
    }
}

impl fmt::Display for VerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::AccountMismatch => "hashed descriptor account does not match sender",
            Self::CommitmentMismatch => {
                "generation-0 public key does not match descriptor commitment"
            }
            Self::InvalidEd25519(_) => "ed25519 signature or public key is malformed",
            Self::InvalidPayload(_) => "btauth/1 signing payload is invalid",
            Self::InvalidSr25519(_) => "sr25519 signature or public key is malformed",
            Self::MalformedEnvelope => "BTHMSG01 signature envelope is malformed",
            Self::ReceiverMismatch => "btauth/1 receiver header does not match policy",
            Self::SchemeMismatch => "signature scheme does not match expected scheme",
            Self::ScratchTooSmall => "scratch buffer is too small for verification",
            Self::SignatureMismatch => "btauth/1 signature does not verify",
            Self::UnsupportedEnvelopeVersion => "BTHMSG01 envelope version is unsupported",
        })
    }
}

impl Error for VerifyError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidEd25519(source) => Some(source),
            Self::InvalidPayload(source) => Some(source),
            Self::InvalidSr25519(source) => Some(source),
            Self::AccountMismatch
            | Self::CommitmentMismatch
            | Self::MalformedEnvelope
            | Self::ReceiverMismatch
            | Self::SchemeMismatch
            | Self::ScratchTooSmall
            | Self::SignatureMismatch
            | Self::UnsupportedEnvelopeVersion => None,
        }
    }
}

/// The scheme of the signature over a `btauth/1` payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureScheme {
    /// Schnorrkel signatures over Ristretto255 (`"sr25519"`, crypto type `1`).
    Sr25519,
    /// Ed25519 signatures (`"ed25519"`, crypto type `0`).
    Ed25519,
    /// Hashed v1 rotating sr25519 accounts (`"hashed"`, crypto type `4`).
    Hashed,
    /// Hashed v1 rotating ed25519 accounts (`"hashed-ed25519"`, crypto type `6`).
    HashedEd25519,
}

/// A `btauth/1` signature bound to its signature scheme.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Signature<'input> {
    /// A 64-byte Schnorrkel signature over Ristretto255.
    Sr25519(&'input [u8; SIGNATURE_BYTES]),
    /// A 64-byte Ed25519 signature.
    Ed25519(&'input [u8; SIGNATURE_BYTES]),
    /// A 138-byte `BTHMSG01` hashed sr25519 signature envelope.
    Hashed(&'input [u8; HASHED_SIGNATURE_BYTES]),
    /// A 138-byte `BTHMSG01` hashed ed25519 signature envelope.
    HashedEd25519(&'input [u8; HASHED_SIGNATURE_BYTES]),
}

/// The fields of one `btauth/1` signing payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Payload<'input> {
    /// The signature scheme.
    pub scheme: SignatureScheme,
    /// The HTTP method, written in uppercase.
    pub method: &'input [u8],
    /// The request target.
    pub target: &'input [u8],
    /// The request body, written as its SHA-256 digest.
    pub body: &'input [u8],
    /// The nonce, in nanoseconds.
    pub nonce_ns: u64,
    /// The SS58 address of the signer.
    pub sender: &'input [u8],
    /// The SS58 address of the receiver, when there is one.
    pub receiver: Option<&'input [u8]>,
}

/// The fields of the HTTP headers of one classical signed request.
///
/// For hashed schemes (`Hashed` and `HashedEd25519`), use [`SignedHeaders`] with [`Signature`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Headers<'input> {
    /// The classical signature scheme.
    pub scheme: SignatureScheme,
    /// The nonce, in nanoseconds.
    pub nonce_ns: u64,
    /// The SS58 address of the signer.
    pub sender: &'input [u8],
    /// The SS58 address of the receiver, when there is one.
    pub receiver: Option<&'input [u8]>,
    /// The 64-byte classical signature over the payload.
    pub signature: &'input [u8; SIGNATURE_BYTES],
}

/// The fields of the HTTP headers of one signed request, with the scheme bound to the signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SignedHeaders<'input> {
    /// The nonce, in nanoseconds.
    pub nonce_ns: u64,
    /// The SS58 address of the signer.
    pub sender: &'input [u8],
    /// The SS58 address of the receiver, when there is one.
    pub receiver: Option<&'input [u8]>,
    /// The typed signature over the payload.
    pub signature: Signature<'input>,
}

/// The decoded fields of one `btauth/1` HTTP header block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodedHeaders<'input, 'signature> {
    /// The nonce, in nanoseconds.
    pub nonce_ns: u64,
    /// The SS58 address of the signer (`X-Bittensor-Hotkey`).
    pub sender: &'input [u8],
    /// The SS58 address of the receiver (`X-Bittensor-Receiver`), when present.
    pub receiver: Option<&'input [u8]>,
    /// The decoded signature, bound to its declared scheme.
    pub signature: Signature<'signature>,
}

/// The validated fields of a 138-byte `BTHMSG01` hashed v1 signature envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HashedEnvelope<'input> {
    /// The hashed signature scheme (`Hashed` or `HashedEd25519`).
    pub scheme: SignatureScheme,
    /// The 34-byte descriptor (`version || scheme || initial_commitment`).
    pub descriptor: &'input [u8; HASHED_DESCRIPTOR_BYTES],
    /// The 32-byte initial commitment inside `descriptor`.
    pub initial_commitment: &'input [u8; ACCOUNT_BYTES],
    /// The 32-byte generation-0 public key bound to `initial_commitment`.
    pub public_key: &'input [u8; ACCOUNT_BYTES],
    /// The 64-byte signature over the domain-separated hashed message payload.
    pub signature: &'input [u8; SIGNATURE_BYTES],
}

/// Inputs for building a 138-byte `BTHMSG01` hashed v1 signature envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HashedEnvelopeInput<'input> {
    /// The hashed signature scheme (`Hashed` or `HashedEd25519`).
    pub scheme: SignatureScheme,
    /// The finalized on-chain generation of the account; must be at least `1`.
    pub generation: u64,
    /// The 32-byte initial commitment from the account's descriptor.
    pub initial_commitment: &'input [u8; ACCOUNT_BYTES],
    /// The 32-byte generation-0 public key.
    pub public_key: &'input [u8; ACCOUNT_BYTES],
    /// The 64-byte signature produced by the generation-0 key over the hashed message payload.
    pub signature: &'input [u8; SIGNATURE_BYTES],
}

/// How [`verify_request`] checks `X-Bittensor-Receiver` against the server's hotkey.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiverPolicy<'input> {
    /// Require `X-Bittensor-Receiver` to be present and equal to the server's SS58 hotkey.
    Required(&'input [u8]),
    /// Accept an absent `X-Bittensor-Receiver`, or one equal to the server's SS58 hotkey.
    Optional(&'input [u8]),
}

/// The trusted server-side inputs for verifying a `btauth/1` HTTP request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifyRequest<'input> {
    /// The caller-trusted signature scheme expected for the sender.
    pub expected_scheme: SignatureScheme,
    /// The HTTP method as received.
    pub method: &'input [u8],
    /// The request target (`path` plus optional `?query`) as received.
    pub target: &'input [u8],
    /// The raw request body bytes as received.
    pub body: &'input [u8],
    /// The policy binding `X-Bittensor-Receiver` to the server's hotkey.
    pub receiver_policy: ReceiverPolicy<'input>,
}

/// A validated payload and the exact length of its encoding.
#[derive(Debug, Clone, Copy)]
pub struct PayloadPlan<'plan, 'input> {
    /// The payload.
    payload: &'plan Payload<'input>,
    /// The method, validated as UTF-8.
    method: &'input str,
    /// Bytes of the encoding.
    len: usize,
}

/// Validated classical headers and the exact length of their encoding.
#[derive(Debug, Clone, Copy)]
pub struct HeadersPlan<'plan, 'input> {
    /// The headers.
    headers: &'plan Headers<'input>,
    /// The typed classical signature.
    signature: Signature<'input>,
    /// Bytes of the encoding.
    len: usize,
}

/// Validated signed headers and the exact length of their encoding.
#[derive(Debug, Clone, Copy)]
pub struct SignedHeadersPlan<'plan, 'input> {
    /// The headers.
    headers: &'plan SignedHeaders<'input>,
    /// Bytes of the encoding.
    len: usize,
}

/// Raw borrowed header values collected during one pass over an HTTP header block.
struct RawHeaderFields<'input> {
    /// Value of `X-Bittensor-Version`.
    version: Option<&'input [u8]>,
    /// Value of `X-Bittensor-Hotkey`.
    sender: Option<&'input [u8]>,
    /// Value of `X-Bittensor-Receiver`.
    receiver: Option<&'input [u8]>,
    /// Value of `X-Bittensor-Nonce`.
    nonce: Option<&'input [u8]>,
    /// Value of `X-Bittensor-Crypto`.
    crypto: Option<&'input [u8]>,
    /// Value of `X-Bittensor-Signature`.
    signature: Option<&'input [u8]>,
}

impl SignatureScheme {
    /// Maps a numeric crypto type code to a supported `btauth/1` scheme, rejecting post-quantum
    /// profiles (`7..=12`) with [`SchemeError::UnsupportedPostQuantum`].
    pub const fn parse_crypto_type(crypto_type: u8) -> Result<Self, SchemeError> {
        match crypto_type {
            CRYPTO_TYPE_ED25519 => Ok(Self::Ed25519),
            CRYPTO_TYPE_SR25519 => Ok(Self::Sr25519),
            CRYPTO_TYPE_HASHED => Ok(Self::Hashed),
            CRYPTO_TYPE_HASHED_ED25519 => Ok(Self::HashedEd25519),
            MIN_PQ_CRYPTO_TYPE..=MAX_PQ_CRYPTO_TYPE => Err(SchemeError::UnsupportedPostQuantum),
            _ => Err(SchemeError::UnknownScheme),
        }
    }

    // laws: unverified -- trims ASCII whitespace and scans scheme name bytes
    /// Parses an `X-Bittensor-Crypto` value (canonical name, short alias, or decimal code),
    /// rejecting post-quantum profiles with [`SchemeError::UnsupportedPostQuantum`].
    pub fn parse(text: &[u8]) -> Result<Self, SchemeError> {
        let trimmed = text.trim_ascii();
        if trimmed.is_empty() {
            return Err(SchemeError::UnknownScheme);
        }
        if trimmed.iter().all(u8::is_ascii_digit) {
            let code = parse_decimal_u8(trimmed).ok_or(SchemeError::UnknownScheme)?;
            return Self::parse_crypto_type(code);
        }
        if trimmed.eq_ignore_ascii_case(b"sr25519") || trimmed.eq_ignore_ascii_case(b"sr") {
            return Ok(Self::Sr25519);
        }
        if trimmed.eq_ignore_ascii_case(b"ed25519") || trimmed.eq_ignore_ascii_case(b"ed") {
            return Ok(Self::Ed25519);
        }
        if trimmed.eq_ignore_ascii_case(b"hashed") {
            return Ok(Self::Hashed);
        }
        if trimmed.eq_ignore_ascii_case(b"hashed-ed25519") {
            return Ok(Self::HashedEd25519);
        }
        if POST_QUANTUM_NAMES.iter().any(|name| trimmed.eq_ignore_ascii_case(name)) {
            return Err(SchemeError::UnsupportedPostQuantum);
        }
        Err(SchemeError::UnknownScheme)
    }

    /// The canonical lowercase name written into the payload and `X-Bittensor-Crypto`.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Sr25519 => "sr25519",
            Self::Ed25519 => "ed25519",
            Self::Hashed => "hashed",
            Self::HashedEd25519 => "hashed-ed25519",
        }
    }

    /// The Bittensor SDK numeric crypto type code of this scheme.
    #[must_use]
    pub const fn crypto_type(self) -> u8 {
        match self {
            Self::Ed25519 => CRYPTO_TYPE_ED25519,
            Self::Sr25519 => CRYPTO_TYPE_SR25519,
            Self::Hashed => CRYPTO_TYPE_HASHED,
            Self::HashedEd25519 => CRYPTO_TYPE_HASHED_ED25519,
        }
    }

    /// Exact byte length of a signature under this scheme (`64` for classical, `138` for hashed).
    #[must_use]
    pub const fn signature_len(self) -> usize {
        match self {
            Self::Sr25519 | Self::Ed25519 => SIGNATURE_BYTES,
            Self::Hashed | Self::HashedEd25519 => HASHED_SIGNATURE_BYTES,
        }
    }

    /// Whether `btauth/1` emits `X-Bittensor-Crypto` for this scheme (`false` only for `Sr25519`).
    #[must_use]
    pub const fn emits_crypto_header(self) -> bool {
        match self {
            Self::Sr25519 => false,
            Self::Ed25519 | Self::Hashed | Self::HashedEd25519 => true,
        }
    }

    /// Whether this scheme uses a 138-byte `BTHMSG01` hashed signature envelope.
    #[must_use]
    pub const fn is_hashed(self) -> bool {
        match self {
            Self::Sr25519 | Self::Ed25519 => false,
            Self::Hashed | Self::HashedEd25519 => true,
        }
    }

    /// The hashed v1 descriptor wire scheme byte, or `None` for classical schemes.
    const fn hashed_wire_tag(self) -> Option<u8> {
        match self {
            Self::Sr25519 | Self::Ed25519 => None,
            Self::Hashed => Some(HASHED_WIRE_SR25519),
            Self::HashedEd25519 => Some(HASHED_WIRE_ED25519),
        }
    }
}

impl<'input> Signature<'input> {
    // laws: unverified -- converts slice reference to fixed array via TryFrom
    /// Wraps `bytes` under `scheme` when `bytes.len()` matches `scheme.signature_len()`.
    #[must_use]
    pub fn decode(scheme: SignatureScheme, bytes: &'input [u8]) -> Option<Self> {
        match scheme {
            SignatureScheme::Sr25519 => {
                let exact = <&[u8; SIGNATURE_BYTES]>::try_from(bytes).ok()?;
                Some(Self::Sr25519(exact))
            }
            SignatureScheme::Ed25519 => {
                let exact = <&[u8; SIGNATURE_BYTES]>::try_from(bytes).ok()?;
                Some(Self::Ed25519(exact))
            }
            SignatureScheme::Hashed => {
                let exact = <&[u8; HASHED_SIGNATURE_BYTES]>::try_from(bytes).ok()?;
                Some(Self::Hashed(exact))
            }
            SignatureScheme::HashedEd25519 => {
                let exact = <&[u8; HASHED_SIGNATURE_BYTES]>::try_from(bytes).ok()?;
                Some(Self::HashedEd25519(exact))
            }
        }
    }

    /// The scheme bound to this signature.
    #[must_use]
    pub const fn scheme(self) -> SignatureScheme {
        match self {
            Self::Sr25519(_) => SignatureScheme::Sr25519,
            Self::Ed25519(_) => SignatureScheme::Ed25519,
            Self::Hashed(_) => SignatureScheme::Hashed,
            Self::HashedEd25519(_) => SignatureScheme::HashedEd25519,
        }
    }

    /// The raw signature bytes (`64` bytes for classical, `138` bytes for `BTHMSG01`).
    #[must_use]
    pub const fn as_bytes(self) -> &'input [u8] {
        match self {
            Self::Sr25519(bytes) | Self::Ed25519(bytes) => bytes,
            Self::Hashed(bytes) | Self::HashedEd25519(bytes) => bytes,
        }
    }
}

impl<'input> Payload<'input> {
    // laws: unverified -- validates UTF-8 lines, SS58 addresses, and measures payload
    /// Validates the fields and counts the bytes of the payload.
    pub fn measure(&self) -> Result<PayloadPlan<'_, 'input>, EncodeError> {
        let (plan, _) = self.measure_with(address_prefix)?;
        Ok(plan)
    }

    // laws: unverified -- validates payload, hashes body, and slices mutable output
    /// Validates the fields, hashes the body, and writes the payload at the front of `output`,
    /// returning its length.
    ///
    /// Nothing is hashed or written when validation fails or `output` is too short.
    pub fn encode_into(&self, output: &mut [u8]) -> Result<usize, EncodeError> {
        let plan = self.measure()?;
        let required = plan.len();
        plan.write(output).ok_or(EncodeError::OutputTooSmall { required })
    }

    /// Validates the fields, counts the bytes of the payload, and returns the sender's account id.
    fn measure_returning_sender(
        &self,
    ) -> Result<(PayloadPlan<'_, 'input>, [u8; ACCOUNT_BYTES]), EncodeError> {
        self.measure_with(|sender| Ok(ss58::decode(sender)?.account_id))
    }

    /// Validates the fields with `validate_sender` and counts the bytes of the payload.
    fn measure_with<T, F: FnOnce(&[u8]) -> Result<T, EncodeError>>(
        &self,
        validate_sender: F,
    ) -> Result<(PayloadPlan<'_, 'input>, T), EncodeError> {
        let method = line(self.method)?;
        let _: &str = line(self.target)?;
        let sender = validate_sender(self.sender)?;
        if let Some(receiver) = self.receiver {
            let _: u16 = address_prefix(receiver)?;
        }
        let mut measure = Sink::measure();
        self.write_to(method, &[0; sha2::SHA256_DIGEST_BYTES], &mut measure);
        let len = measure.total().ok_or(EncodeError::LengthOverflow)?;
        Ok((PayloadPlan { payload: self, method, len }, sender))
    }

    /// Writes the eight lines of the payload.
    fn write_to(
        &self,
        method: &str,
        digest: &[u8; sha2::SHA256_DIGEST_BYTES],
        sink: &mut Sink<'_>,
    ) {
        sink.bytes(b"btauth/1\n");
        sink.bytes(self.scheme.name().as_bytes());
        sink.byte(b'\n');
        if method.is_ascii() {
            sink.ascii_uppercase(method.as_bytes());
        } else {
            for scalar in method.chars() {
                for &uppercase in unicode_uppercase::full_mapping(scalar).scalars() {
                    sink.char(uppercase);
                }
            }
        }
        sink.byte(b'\n');
        sink.bytes(self.target);
        sink.byte(b'\n');
        sink.hex(digest);
        sink.byte(b'\n');
        sink.decimal(self.nonce_ns);
        sink.byte(b'\n');
        sink.bytes(self.sender);
        sink.byte(b'\n');
        sink.bytes(self.receiver.unwrap_or(b"-"));
    }
}

impl PayloadPlan<'_, '_> {
    /// Bytes of the payload.
    #[must_use]
    pub const fn len(self) -> usize {
        self.len
    }

    /// Whether the payload is empty, which it never is.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    // laws: unverified -- slices mutable output buffer and hashes body via SHA-256
    /// Hashes the body and writes the payload at the front of `output`, and returns its length;
    /// returns `None` without hashing or writing when `output` is shorter than
    /// [`PayloadPlan::len`].
    pub fn write(self, output: &mut [u8]) -> Option<usize> {
        let exact = output.get_mut(..self.len)?;
        let mut digest = [0_u8; sha2::SHA256_DIGEST_BYTES];
        hash::sha2_256(self.payload.body, &mut digest);
        self.payload.write_to(self.method, &digest, &mut Sink::write(exact));
        wipe::bytes(&mut digest);
        Some(self.len)
    }
}

impl<'input> Headers<'input> {
    // laws: unverified -- validates SS58 addresses through bittensor_crypto and measures headers
    /// Validates the addresses and counts the bytes of the classical headers.
    pub fn measure(&self) -> Result<HeadersPlan<'_, 'input>, EncodeError> {
        let signature = match self.scheme {
            SignatureScheme::Sr25519 => Signature::Sr25519(self.signature),
            SignatureScheme::Ed25519 => Signature::Ed25519(self.signature),
            SignatureScheme::Hashed | SignatureScheme::HashedEd25519 => {
                return Err(EncodeError::MalformedLine);
            }
        };
        let len = measure_signed_headers(self.nonce_ns, self.sender, self.receiver, signature)?;
        Ok(HeadersPlan { headers: self, signature, len })
    }

    // laws: unverified -- validates addresses and writes classical headers into output slice
    /// Validates the addresses and writes the classical headers at the front of `output`,
    /// returning their length.
    ///
    /// Nothing is written when validation fails or `output` is too short.
    pub fn encode_into(&self, output: &mut [u8]) -> Result<usize, EncodeError> {
        let plan = self.measure()?;
        let required = plan.len();
        plan.write(output).ok_or(EncodeError::OutputTooSmall { required })
    }
}

impl HeadersPlan<'_, '_> {
    /// Bytes of the headers.
    #[must_use]
    pub const fn len(self) -> usize {
        self.len
    }

    /// Whether the headers are empty, which they never are.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    // laws: unverified -- slices mutable output buffer and writes classical headers
    /// Writes the headers at the front of `output` and returns their length, or returns `None`
    /// without writing when `output` is shorter than [`HeadersPlan::len`].
    pub fn write(self, output: &mut [u8]) -> Option<usize> {
        let exact = output.get_mut(..self.len)?;
        write_signed_headers(
            self.headers.nonce_ns,
            self.headers.sender,
            self.headers.receiver,
            self.signature,
            &mut Sink::write(exact),
        );
        Some(self.len)
    }
}

impl<'input> SignedHeaders<'input> {
    // laws: unverified -- validates SS58 addresses through bittensor_crypto and measures headers
    /// Validates the addresses and counts the bytes of the headers.
    pub fn measure(&self) -> Result<SignedHeadersPlan<'_, 'input>, EncodeError> {
        let len =
            measure_signed_headers(self.nonce_ns, self.sender, self.receiver, self.signature)?;
        Ok(SignedHeadersPlan { headers: self, len })
    }

    // laws: unverified -- validates addresses and writes signed headers into output slice
    /// Validates the addresses and writes the headers at the front of `output`, returning their
    /// length.
    ///
    /// Nothing is written when validation fails or `output` is too short.
    pub fn encode_into(&self, output: &mut [u8]) -> Result<usize, EncodeError> {
        let plan = self.measure()?;
        let required = plan.len();
        plan.write(output).ok_or(EncodeError::OutputTooSmall { required })
    }
}

impl SignedHeadersPlan<'_, '_> {
    /// Bytes of the headers.
    #[must_use]
    pub const fn len(self) -> usize {
        self.len
    }

    /// Whether the headers are empty, which they never are.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    // laws: unverified -- slices mutable output buffer and writes signed headers
    /// Writes the headers at the front of `output` and returns their length, or returns `None`
    /// without writing when `output` is shorter than [`SignedHeadersPlan::len`].
    pub fn write(self, output: &mut [u8]) -> Option<usize> {
        let exact = output.get_mut(..self.len)?;
        write_signed_headers(
            self.headers.nonce_ns,
            self.headers.sender,
            self.headers.receiver,
            self.headers.signature,
            &mut Sink::write(exact),
        );
        Some(self.len)
    }
}

impl DecodedHeaders<'_, '_> {
    /// The signature scheme declared by these headers.
    #[must_use]
    pub const fn scheme(&self) -> SignatureScheme {
        self.signature.scheme()
    }
}

// laws: unverified -- splits HTTP header lines, validates SS58, and decodes hex signature
/// Decodes a `btauth/1` HTTP header block and writes the decoded signature bytes into
/// `signature_output`.
///
/// Header lines may end with `\r\n` or `\n`, and header names are matched case-insensitively.
/// Nothing is written to `signature_output` on any error.
pub fn decode_headers<'input, 'signature>(
    input: &'input [u8],
    signature_output: &'signature mut [u8],
) -> Result<DecodedHeaders<'input, 'signature>, DecodeError> {
    let mut fields = RawHeaderFields {
        version: None,
        sender: None,
        receiver: None,
        nonce: None,
        crypto: None,
        signature: None,
    };
    let mut rest = input;
    // Bound: every pass splits at `\n` or consumes the final unterminated slice.
    while !rest.is_empty() {
        let header_line = match rest.iter().position(|&byte| byte == b'\n') {
            Some(newline) => {
                let (before_lf, after_lf) =
                    rest.split_at_checked(newline).ok_or(DecodeError::MalformedHeader)?;
                rest = after_lf.strip_prefix(b"\n").unwrap_or(&[]);
                before_lf.strip_suffix(b"\r").unwrap_or(before_lf)
            }
            None => {
                let last = rest;
                rest = &[];
                last
            }
        };
        let (name, value) = parse_header_line(header_line)?;
        record_header_field(&mut fields, name, value)?;
    }
    let version = fields.version.ok_or(DecodeError::MissingVersion)?;
    if version != b"1" {
        return Err(DecodeError::UnsupportedVersion);
    }
    let sender = fields.sender.ok_or(DecodeError::MissingSender)?;
    let _: u16 = ss58::decode(sender)?.prefix;
    if let Some(receiver) = fields.receiver {
        let _: u16 = ss58::decode(receiver)?.prefix;
    }
    let raw_nonce = fields.nonce.ok_or(DecodeError::MissingNonce)?;
    let nonce_ns = parse_decimal_u64(raw_nonce).ok_or(DecodeError::MalformedNonce)?;
    let scheme = match fields.crypto {
        Some(value) => SignatureScheme::parse(value)?,
        None => SignatureScheme::Sr25519,
    };
    let raw_signature = fields.signature.ok_or(DecodeError::MissingSignature)?;
    let decoded_len = hex::decoded_len(raw_signature).ok_or(DecodeError::MalformedSignature)?;
    let digits = hex::digits(raw_signature);
    if !hex::all_valid(digits) {
        return Err(DecodeError::MalformedSignature);
    }
    if decoded_len != scheme.signature_len() {
        return Err(DecodeError::SignatureLengthMismatch);
    }
    let signature = decode_signature_into(scheme, digits, signature_output)?;
    Ok(DecodedHeaders { nonce_ns, sender, receiver: fields.receiver, signature })
}

// laws: unverified -- hashes key commitment through bittensor_crypto::hash::blake2b
/// Computes the 32-byte hashed v1 key commitment of `public_key` under `scheme`, or returns `None`
/// for classical schemes.
#[must_use]
pub fn hashed_key_commitment(
    scheme: SignatureScheme,
    public_key: &[u8; ACCOUNT_BYTES],
) -> Option<[u8; ACCOUNT_BYTES]> {
    let wire_tag = scheme.hashed_wire_tag()?;
    let mut commitment = [0_u8; ACCOUNT_BYTES];
    Blake2b::<ACCOUNT_BYTES>::hash_parts_public(
        &[HASHED_KEY_DOMAIN, &[HASHED_VERSION, wire_tag], public_key],
        &mut commitment,
    );
    Some(commitment)
}

// laws: unverified -- hashes descriptor account id through bittensor_crypto::hash::blake2b
/// Computes the 32-byte permanent account identifier of a 34-byte hashed v1 `descriptor`.
#[must_use]
pub fn hashed_account_id(descriptor: &[u8; HASHED_DESCRIPTOR_BYTES]) -> [u8; ACCOUNT_BYTES] {
    let mut account = [0_u8; ACCOUNT_BYTES];
    Blake2b::<ACCOUNT_BYTES>::hash_parts_public(&[HASHED_ACCOUNT_DOMAIN, descriptor], &mut account);
    account
}

// laws: unverified -- delegates compact length to bittensor_scale::compact::byte_len
/// Exact byte length of the domain-separated `BTHMSG01` message payload for a message of
/// `message_len` bytes, or `None` when `message_len` exceeds `u32::MAX` or the total overflows.
#[must_use]
pub const fn hashed_message_payload_len(message_len: usize) -> Option<usize> {
    if message_len > MAX_COMPACT_U32_LEN {
        return None;
    }
    let [first, second, third, fourth, ..] = message_len.to_le_bytes();
    let compact_len = compact::byte_len(u128::from_le_bytes([
        first, second, third, fourth, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ]));
    let prefix_len = HASHED_MESSAGE_DOMAIN.len() + ACCOUNT_BYTES;
    let Some(header_len) = prefix_len.checked_add(compact_len) else { return None };
    header_len.checked_add(message_len)
}

// laws: unverified -- slices mutable output buffer and encodes compact length prefix
/// Writes `b"bittensor/hashed/v1/message" || account || Compact<u32>(message.len()) || message`
/// at the front of `output` and returns its length, or returns `None` without writing on overflow
/// or a short buffer.
pub fn encode_hashed_message_payload(
    account: &[u8; ACCOUNT_BYTES],
    message: &[u8],
    output: &mut [u8],
) -> Option<usize> {
    let needed = hashed_message_payload_len(message.len())?;
    let exact = output.get_mut(..needed)?;
    let length = u32::try_from(message.len()).ok()?;
    let mut sink = Sink::write(exact);
    write_hashed_message_prefix(account, length, &mut sink);
    sink.bytes(message);
    Some(needed)
}

// laws: unverified -- hashes commitment and account id through bittensor_crypto::hash::blake2b
/// Encodes a 138-byte `BTHMSG01` hashed v1 signature envelope into `output` and returns the
/// permanent 32-byte account identifier bound to the descriptor.
///
/// Rejects `generation == 0` (generation 0 must be retired on chain before exposing its public
/// key in off-chain message signatures) and verifies that `public_key` hashes to
/// `initial_commitment`. Nothing is written to `output` on error.
pub fn encode_hashed_envelope(
    input: &HashedEnvelopeInput<'_>,
    output: &mut [u8; HASHED_SIGNATURE_BYTES],
) -> Result<[u8; ACCOUNT_BYTES], EnvelopeError> {
    let wire_tag = input.scheme.hashed_wire_tag().ok_or(EnvelopeError::UnsupportedScheme)?;
    if input.generation == 0 {
        return Err(EnvelopeError::InvalidGeneration);
    }
    if *input.initial_commitment == [0_u8; ACCOUNT_BYTES] {
        return Err(EnvelopeError::InvalidCommitment);
    }
    let expected_commitment = hashed_key_commitment(input.scheme, input.public_key)
        .ok_or(EnvelopeError::UnsupportedScheme)?;
    if expected_commitment != *input.initial_commitment {
        return Err(EnvelopeError::CommitmentMismatch);
    }
    let mut descriptor = [0_u8; HASHED_DESCRIPTOR_BYTES];
    if let Some((prefix, rest)) = descriptor.split_first_chunk_mut::<2>() {
        *prefix = [HASHED_VERSION, wire_tag];
        if let Some((commitment_slot, _)) = rest.split_first_chunk_mut::<ACCOUNT_BYTES>() {
            *commitment_slot = *input.initial_commitment;
        }
    }
    let account = hashed_account_id(&descriptor);
    let mut sink = Sink::write(output);
    sink.bytes(HASHED_MESSAGE_MAGIC);
    sink.bytes(&descriptor);
    sink.bytes(input.public_key);
    sink.bytes(input.signature);
    Ok(account)
}

// laws: unverified -- splits envelope chunks and verifies BLAKE2b commitments
/// Parses and validates the descriptor, account binding, and key commitment of a 138-byte
/// `BTHMSG01` envelope against `expected_scheme` and `expected_account`.
pub fn parse_hashed_envelope<'input>(
    envelope: &'input [u8; HASHED_SIGNATURE_BYTES],
    expected_scheme: SignatureScheme,
    expected_account: &[u8; ACCOUNT_BYTES],
) -> Result<HashedEnvelope<'input>, VerifyError> {
    let expected_tag = expected_scheme.hashed_wire_tag().ok_or(VerifyError::SchemeMismatch)?;
    let Some((magic, rest)) = envelope.split_first_chunk::<HASHED_MAGIC_BYTES>() else {
        return Err(VerifyError::MalformedEnvelope);
    };
    if magic != HASHED_MESSAGE_MAGIC {
        return Err(VerifyError::MalformedEnvelope);
    }
    let Some((descriptor, rest)) = rest.split_first_chunk::<HASHED_DESCRIPTOR_BYTES>() else {
        return Err(VerifyError::MalformedEnvelope);
    };
    let Some((public_key, rest)) = rest.split_first_chunk::<ACCOUNT_BYTES>() else {
        return Err(VerifyError::MalformedEnvelope);
    };
    let Some((signature, _)) = rest.split_first_chunk::<SIGNATURE_BYTES>() else {
        return Err(VerifyError::MalformedEnvelope);
    };
    let Some((&[version, wire_tag], commitment_tail)) = descriptor.split_first_chunk::<2>() else {
        return Err(VerifyError::MalformedEnvelope);
    };
    if version != HASHED_VERSION {
        return Err(VerifyError::UnsupportedEnvelopeVersion);
    }
    if wire_tag != HASHED_WIRE_SR25519 && wire_tag != HASHED_WIRE_ED25519 {
        return Err(VerifyError::MalformedEnvelope);
    }
    if wire_tag != expected_tag {
        return Err(VerifyError::SchemeMismatch);
    }
    let Some((initial_commitment, _)) = commitment_tail.split_first_chunk::<ACCOUNT_BYTES>() else {
        return Err(VerifyError::MalformedEnvelope);
    };
    if *initial_commitment == [0_u8; ACCOUNT_BYTES] {
        return Err(VerifyError::MalformedEnvelope);
    }
    if hashed_account_id(descriptor) != *expected_account {
        return Err(VerifyError::AccountMismatch);
    }
    let computed_commitment =
        hashed_key_commitment(expected_scheme, public_key).ok_or(VerifyError::SchemeMismatch)?;
    if computed_commitment != *initial_commitment {
        return Err(VerifyError::CommitmentMismatch);
    }
    Ok(HashedEnvelope {
        scheme: expected_scheme,
        descriptor,
        initial_commitment,
        public_key,
        signature,
    })
}

// laws: unverified -- delegates hashed payload length to bittensor_scale::compact::byte_len
/// Bytes of scratch [`verify_payload_signature`] requires for `scheme` and `payload_len`.
#[must_use]
pub const fn verify_payload_scratch_len(
    scheme: SignatureScheme,
    payload_len: usize,
) -> Option<usize> {
    match scheme {
        SignatureScheme::Sr25519 | SignatureScheme::Ed25519 => Some(0),
        SignatureScheme::Hashed | SignatureScheme::HashedEd25519 => {
            hashed_message_payload_len(payload_len)
        }
    }
}

// laws: unverified -- verifies cryptographic signature via bittensor_crypto and wipes scratch
/// Verifies `signature` over an encoded `btauth/1` `payload` for `sender_account` under the
/// caller-trusted `expected_scheme`.
///
/// Classical schemes use zero bytes of `scratch`; hashed schemes write the `BTHMSG01` message
/// payload into `scratch` and wipe it before returning. Nothing is written on
/// [`VerifyError::ScratchTooSmall`].
pub fn verify_payload_signature(
    expected_scheme: SignatureScheme,
    sender_account: &[u8; ACCOUNT_BYTES],
    payload: &[u8],
    signature: Signature<'_>,
    scratch: &mut [u8],
) -> Result<(), VerifyError> {
    if signature.scheme() != expected_scheme {
        return Err(VerifyError::SchemeMismatch);
    }
    match signature {
        Signature::Sr25519(sig_bytes) => {
            verify_classical_bytes(SignatureScheme::Sr25519, sender_account, sig_bytes, payload)
        }
        Signature::Ed25519(sig_bytes) => {
            verify_classical_bytes(SignatureScheme::Ed25519, sender_account, sig_bytes, payload)
        }
        Signature::Hashed(envelope) | Signature::HashedEd25519(envelope) => {
            let parsed = parse_hashed_envelope(envelope, expected_scheme, sender_account)?;
            let needed = hashed_message_payload_len(payload.len())
                .ok_or(VerifyError::InvalidPayload(EncodeError::LengthOverflow))?;
            let exact = scratch.get_mut(..needed).ok_or(VerifyError::ScratchTooSmall)?;
            let Some(written) = encode_hashed_message_payload(sender_account, payload, exact)
            else {
                return Err(VerifyError::ScratchTooSmall);
            };
            let result =
                exact.get(..written).ok_or(VerifyError::ScratchTooSmall).and_then(|message| {
                    verify_classical_bytes(
                        expected_scheme,
                        parsed.public_key,
                        parsed.signature,
                        message,
                    )
                });
            wipe::bytes(exact);
            result
        }
    }
}

// laws: unverified -- checks receiver slices and measures payload through bittensor_crypto
/// Exact bytes of scratch [`verify_request`] requires for `request` and `headers`.
pub fn verify_request_scratch_len(
    request: &VerifyRequest<'_>,
    headers: &DecodedHeaders<'_, '_>,
) -> Result<usize, VerifyError> {
    let payload = verified_payload(request, headers)?;
    let plan = payload.measure()?;
    if request.expected_scheme.is_hashed() {
        hashed_message_payload_len(plan.len())
            .ok_or(VerifyError::InvalidPayload(EncodeError::LengthOverflow))
    } else {
        Ok(plan.len())
    }
}

// laws: unverified -- rebuilds payload in scratch, verifies via bittensor_crypto, and wipes
/// Verifies `headers` against `request`, rebuilding the canonical `btauth/1` payload in `scratch`
/// under the caller-trusted `request.expected_scheme` and wiping `scratch` before returning.
///
/// Nothing is written to `scratch` when validation fails before payload assembly or when `scratch`
/// is shorter than [`verify_request_scratch_len`].
pub fn verify_request(
    request: &VerifyRequest<'_>,
    headers: &DecodedHeaders<'_, '_>,
    scratch: &mut [u8],
) -> Result<(), VerifyError> {
    let payload = verified_payload(request, headers)?;
    let (plan, sender_account) = payload.measure_returning_sender()?;
    match headers.signature {
        Signature::Sr25519(sig_bytes) | Signature::Ed25519(sig_bytes) => {
            let exact = scratch.get_mut(..plan.len()).ok_or(VerifyError::ScratchTooSmall)?;
            let Some(written) = plan.write(exact) else {
                return Err(VerifyError::ScratchTooSmall);
            };
            let result =
                exact.get(..written).ok_or(VerifyError::ScratchTooSmall).and_then(|message| {
                    verify_classical_bytes(
                        request.expected_scheme,
                        &sender_account,
                        sig_bytes,
                        message,
                    )
                });
            wipe::bytes(exact);
            result
        }
        Signature::Hashed(envelope) | Signature::HashedEd25519(envelope) => verify_hashed_request(
            request.expected_scheme,
            &sender_account,
            &plan,
            envelope,
            scratch,
        ),
    }
}

/// Checks `request`'s expected scheme and receiver policy against `headers` and constructs the
/// canonical [`Payload`].
fn verified_payload<'input>(
    request: &VerifyRequest<'input>,
    headers: &DecodedHeaders<'input, '_>,
) -> Result<Payload<'input>, VerifyError> {
    if headers.signature.scheme() != request.expected_scheme {
        return Err(VerifyError::SchemeMismatch);
    }
    check_receiver_policy(&request.receiver_policy, headers.receiver)?;
    Ok(Payload {
        scheme: request.expected_scheme,
        method: request.method,
        target: request.target,
        body: request.body,
        nonce_ns: headers.nonce_ns,
        sender: headers.sender,
        receiver: headers.receiver,
    })
}

/// Validates `sender` and optional `receiver` and counts the bytes of the signed headers.
fn measure_signed_headers(
    nonce_ns: u64,
    sender: &[u8],
    receiver: Option<&[u8]>,
    signature: Signature<'_>,
) -> Result<usize, EncodeError> {
    let _: u16 = address_prefix(sender)?;
    if let Some(receiver) = receiver {
        let _: u16 = address_prefix(receiver)?;
    }
    let mut measure = Sink::measure();
    write_signed_headers(nonce_ns, sender, receiver, signature, &mut measure);
    measure.total().ok_or(EncodeError::LengthOverflow)
}

/// Writes the `btauth/1` HTTP header lines for `signature` into `sink`.
fn write_signed_headers(
    nonce_ns: u64,
    sender: &[u8],
    receiver: Option<&[u8]>,
    signature: Signature<'_>,
    sink: &mut Sink<'_>,
) {
    sink.bytes(b"X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: ");
    sink.bytes(sender);
    if let Some(receiver) = receiver {
        sink.bytes(b"\r\nX-Bittensor-Receiver: ");
        sink.bytes(receiver);
    }
    sink.bytes(b"\r\nX-Bittensor-Nonce: ");
    sink.decimal(nonce_ns);
    let scheme = signature.scheme();
    if scheme.emits_crypto_header() {
        sink.bytes(b"\r\nX-Bittensor-Crypto: ");
        sink.bytes(scheme.name().as_bytes());
    }
    sink.bytes(b"\r\nX-Bittensor-Signature: 0x");
    sink.hex(signature.as_bytes());
}

/// Writes `HASHED_MESSAGE_DOMAIN || account || Compact<u32>(message_len)` into `sink`.
fn write_hashed_message_prefix(
    account: &[u8; ACCOUNT_BYTES],
    message_len: u32,
    sink: &mut Sink<'_>,
) {
    let mut compact = [0_u8; compact::MAX_ENCODED_BYTES];
    if let Ok(compact_len) = compact::encode_into(u128::from(message_len), &mut compact) {
        sink.bytes(HASHED_MESSAGE_DOMAIN);
        sink.bytes(account);
        sink.bytes(compact.get(..compact_len).unwrap_or(&[]));
    }
}

/// Verifies a hashed `btauth/1` request in one scratch buffer: `prefix || payload`.
fn verify_hashed_request(
    expected_scheme: SignatureScheme,
    sender_account: &[u8; ACCOUNT_BYTES],
    plan: &PayloadPlan<'_, '_>,
    envelope: &[u8; HASHED_SIGNATURE_BYTES],
    scratch: &mut [u8],
) -> Result<(), VerifyError> {
    let parsed = parse_hashed_envelope(envelope, expected_scheme, sender_account)?;
    let payload_len = plan.len();
    let length_u32 = u32::try_from(payload_len)
        .map_err(|_overflow| VerifyError::InvalidPayload(EncodeError::LengthOverflow))?;
    let total_len = hashed_message_payload_len(payload_len)
        .ok_or(VerifyError::InvalidPayload(EncodeError::LengthOverflow))?;
    let prefix_len = total_len
        .checked_sub(payload_len)
        .ok_or(VerifyError::InvalidPayload(EncodeError::LengthOverflow))?;
    let exact = scratch.get_mut(..total_len).ok_or(VerifyError::ScratchTooSmall)?;
    let Some((prefix_dst, payload_dst)) = exact.split_at_mut_checked(prefix_len) else {
        return Err(VerifyError::ScratchTooSmall);
    };
    write_hashed_message_prefix(sender_account, length_u32, &mut Sink::write(prefix_dst));
    let wrote_payload = plan.write(payload_dst).is_some();
    let result = if wrote_payload {
        verify_classical_bytes(expected_scheme, parsed.public_key, parsed.signature, exact)
    } else {
        Err(VerifyError::ScratchTooSmall)
    };
    wipe::bytes(exact);
    result
}

/// Verifies a 64-byte sr25519 or ed25519 signature over `message`.
fn verify_classical_bytes(
    scheme: SignatureScheme,
    public_key: &[u8; ACCOUNT_BYTES],
    signature: &[u8; SIGNATURE_BYTES],
    message: &[u8],
) -> Result<(), VerifyError> {
    match scheme {
        SignatureScheme::Sr25519 | SignatureScheme::Hashed => {
            let valid = sr25519::verify(
                &sr25519::Signature { bytes: *signature },
                &sr25519::PublicKey { bytes: *public_key },
                &sr25519::SignInput { context: SR25519_CONTEXT, message },
            )?;
            if valid { Ok(()) } else { Err(VerifyError::SignatureMismatch) }
        }
        SignatureScheme::Ed25519 | SignatureScheme::HashedEd25519 => {
            let valid = ed25519::verify(
                &ed25519::Signature { bytes: *signature },
                &ed25519::PublicKey { bytes: *public_key },
                message,
            )?;
            if valid { Ok(()) } else { Err(VerifyError::SignatureMismatch) }
        }
    }
}

/// Checks `actual` against `policy`.
fn check_receiver_policy(
    policy: &ReceiverPolicy<'_>,
    actual: Option<&[u8]>,
) -> Result<(), VerifyError> {
    match *policy {
        ReceiverPolicy::Required(expected) => {
            if actual == Some(expected) {
                Ok(())
            } else {
                Err(VerifyError::ReceiverMismatch)
            }
        }
        ReceiverPolicy::Optional(expected) => {
            if let Some(receiver) = actual
                && receiver != expected
            {
                return Err(VerifyError::ReceiverMismatch);
            }
            Ok(())
        }
    }
}

/// Parses one header line `Name: Value`, rejecting missing colons, empty names, and control bytes.
fn parse_header_line(header_line: &[u8]) -> Result<(&[u8], &[u8]), DecodeError> {
    if has_forbidden_control_byte(header_line) {
        return Err(DecodeError::MalformedHeader);
    }
    let colon =
        header_line.iter().position(|&byte| byte == b':').ok_or(DecodeError::MalformedHeader)?;
    let (name, rest) = header_line.split_at_checked(colon).ok_or(DecodeError::MalformedHeader)?;
    let value = rest.strip_prefix(b":").ok_or(DecodeError::MalformedHeader)?;
    if name.is_empty() || name.iter().any(|&byte| byte == b' ' || byte == b'\t') {
        return Err(DecodeError::MalformedHeader);
    }
    Ok((name, value.trim_ascii()))
}

/// Returns whether `bytes` contains any control byte other than horizontal tab (`\t`).
fn has_forbidden_control_byte(bytes: &[u8]) -> bool {
    bytes.iter().any(|&byte| (byte < b' ' && byte != b'\t') || byte == ASCII_DEL)
}

/// Stores one recognized `X-Bittensor-*` header value into `fields`, rejecting duplicates.
fn record_header_field<'input>(
    fields: &mut RawHeaderFields<'input>,
    name: &[u8],
    value: &'input [u8],
) -> Result<(), DecodeError> {
    let slot = if name.eq_ignore_ascii_case(b"X-Bittensor-Version") {
        &mut fields.version
    } else if name.eq_ignore_ascii_case(b"X-Bittensor-Hotkey") {
        &mut fields.sender
    } else if name.eq_ignore_ascii_case(b"X-Bittensor-Receiver") {
        &mut fields.receiver
    } else if name.eq_ignore_ascii_case(b"X-Bittensor-Nonce") {
        &mut fields.nonce
    } else if name.eq_ignore_ascii_case(b"X-Bittensor-Crypto") {
        &mut fields.crypto
    } else if name.eq_ignore_ascii_case(b"X-Bittensor-Signature") {
        &mut fields.signature
    } else {
        return Ok(());
    };
    if slot.is_some() {
        return Err(DecodeError::DuplicateHeader);
    }
    *slot = Some(value);
    Ok(())
}

/// Writes validated hex `digits` of exact length for `scheme` into `output`.
fn decode_signature_into<'output>(
    scheme: SignatureScheme,
    digits: &[u8],
    output: &'output mut [u8],
) -> Result<Signature<'output>, DecodeError> {
    let target = output.get_mut(..scheme.signature_len()).ok_or(DecodeError::OutputTooSmall)?;
    hex::decode_valid(digits, target);
    Signature::decode(scheme, target).ok_or(DecodeError::OutputTooSmall)
}

/// Parses a non-empty ASCII decimal `u64` with no sign or whitespace.
fn parse_decimal_u64(text: &[u8]) -> Option<u64> {
    if text.is_empty() {
        return None;
    }
    let mut value: u64 = 0;
    for &byte in text {
        if !byte.is_ascii_digit() {
            return None;
        }
        let digit = u64::from(byte.wrapping_sub(b'0'));
        value = value.checked_mul(DECIMAL_BASE)?.checked_add(digit)?;
    }
    Some(value)
}

/// Parses a non-empty ASCII decimal `u8` with no sign or whitespace.
fn parse_decimal_u8(text: &[u8]) -> Option<u8> {
    u8::try_from(parse_decimal_u64(text)?).ok()
}

/// `text` as one line of UTF-8.
fn line(text: &[u8]) -> Result<&str, EncodeError> {
    let decoded = str::from_utf8(text).map_err(|_invalid| EncodeError::MalformedLine)?;
    if decoded.contains(['\n', '\r']) {
        return Err(EncodeError::UnexpectedLineBreak);
    }
    Ok(decoded)
}

/// The network prefix of the SS58 address `text`.
// Only the prefix leaves: returning the account as well pushed the headers encoders to 1,048 bytes
// of stack on Cortex-M33 once the decode was inlined.
fn address_prefix(text: &[u8]) -> Result<u16, EncodeError> {
    let decoded = ss58::decode(text)?;
    Ok(decoded.prefix)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;

    /// An SS58 address the tests sign with.
    const SENDER: &[u8] = b"5FA9nQDVg267DEd8m1ZypXLBnvN7SFxYwV7ndqSYGiN9TTpu";

    /// An SS58 address the tests send to.
    const RECEIVER: &[u8] = b"5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty";

    /// The encoding of `payload`.
    fn payload_text(payload: &Payload<'_>) -> Vec<u8> {
        let plan = payload.measure().unwrap();
        let mut output = [0_u8; 512];
        assert_eq!(plan.write(&mut output), Some(plan.len()));
        Vec::from(&output[..plan.len()])
    }

    /// A payload of `method` and `target` from [`SENDER`].
    const fn payload<'input>(method: &'input [u8], target: &'input [u8]) -> Payload<'input> {
        Payload {
            scheme: SignatureScheme::Sr25519,
            method,
            target,
            body: b"",
            nonce_ns: 0,
            sender: SENDER,
            receiver: None,
        }
    }

    #[test]
    fn payload_and_headers_reproduce_the_normative_format() {
        let full = Payload {
            scheme: SignatureScheme::Ed25519,
            method: b"post",
            target: b"/generate?stream=false",
            body: br#"{"prompt": "hello"}"#,
            nonce_ns: 1_752_076_800_000_000_000,
            sender: SENDER,
            receiver: Some(RECEIVER),
        };
        let mut expected = Vec::new();
        expected.extend_from_slice(b"btauth/1\ned25519\nPOST\n/generate?stream=false\n");
        expected.extend_from_slice(
            b"341c57448e531310fbbe83f44cea2a5e838bd9e8a6b82b269f01d0dbbc23c3cc\n",
        );
        expected.extend_from_slice(b"1752076800000000000\n");
        expected.extend_from_slice(SENDER);
        expected.push(b'\n');
        expected.extend_from_slice(RECEIVER);
        assert_eq!(payload_text(&full), expected);
        let signature = [0x5A_u8; SIGNATURE_BYTES];
        let headers = Headers {
            scheme: SignatureScheme::Sr25519,
            nonce_ns: 7,
            sender: SENDER,
            receiver: None,
            signature: &signature,
        };
        let plan = headers.measure().unwrap();
        let mut output = [0_u8; 512];
        assert_eq!(plan.write(&mut output), Some(plan.len()));
        let mut prefix = Vec::new();
        prefix.extend_from_slice(b"X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: ");
        prefix.extend_from_slice(SENDER);
        prefix.extend_from_slice(b"\r\nX-Bittensor-Nonce: 7\r\nX-Bittensor-Signature: 0x");
        assert_eq!(plan.len(), prefix.len() + 128);
        assert_eq!(&output[..prefix.len()], &prefix[..]);
        for (index, &byte) in output[prefix.len()..plan.len()].iter().enumerate() {
            assert_eq!(byte, if index % 2 == 0 { b'5' } else { b'a' });
        }
    }

    #[test]
    fn headers_name_the_receiver_and_the_ed25519_scheme() {
        let signature = [0x01_u8; SIGNATURE_BYTES];
        let headers = Headers {
            scheme: SignatureScheme::Ed25519,
            nonce_ns: u64::MAX,
            sender: SENDER,
            receiver: Some(RECEIVER),
            signature: &signature,
        };
        let plan = headers.measure().unwrap();
        let mut output = [0xA5_u8; 512];
        let mut short = [0xA5_u8; 512];
        assert_eq!(plan.write(&mut short[..plan.len() - 1]), None);
        assert_eq!(short, [0xA5; 512]);
        assert_eq!(plan.write(&mut output), Some(plan.len()));
        let mut expected = Vec::new();
        expected.extend_from_slice(b"X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: ");
        expected.extend_from_slice(SENDER);
        expected.extend_from_slice(b"\r\nX-Bittensor-Receiver: ");
        expected.extend_from_slice(RECEIVER);
        expected.extend_from_slice(b"\r\nX-Bittensor-Nonce: 18446744073709551615");
        expected.extend_from_slice(b"\r\nX-Bittensor-Crypto: ed25519\r\nX-Bittensor-Signature: 0x");
        expected.extend_from_slice(&b"01".repeat(SIGNATURE_BYTES));
        assert_eq!(&output[..plan.len()], &expected[..]);
    }

    #[test]
    fn legacy_headers_reject_hashed_schemes() {
        let signature = [0x01_u8; SIGNATURE_BYTES];
        for scheme in [SignatureScheme::Hashed, SignatureScheme::HashedEd25519] {
            let headers = Headers {
                scheme,
                nonce_ns: 1,
                sender: SENDER,
                receiver: None,
                signature: &signature,
            };
            assert_eq!(headers.measure().unwrap_err(), EncodeError::MalformedLine);
        }
    }

    #[test]
    fn method_uses_python_unicode_uppercase() {
        let method = "stra\u{df}e\u{390}\u{10428}";
        let text = payload_text(&payload(method.as_bytes(), b"/"));
        let start = b"btauth/1\nsr25519\n".len();
        let end = start + text[start..].iter().position(|&byte| byte == b'\n').unwrap();
        assert_eq!(&text[start..end], "STRASSE\u{399}\u{308}\u{301}\u{10400}".as_bytes());
    }

    #[test]
    fn short_output_is_neither_hashed_nor_written() {
        let plan_source = payload(b"get", b"/");
        let plan = plan_source.measure().unwrap();
        let mut output = [0xA5_u8; 256];
        for capacity in 0..plan.len() {
            assert_eq!(plan.write(&mut output[..capacity]), None);
            assert_eq!(output, [0xA5; 256]);
            assert_eq!(
                plan_source.encode_into(&mut output[..capacity]),
                Err(EncodeError::OutputTooSmall { required: plan.len() })
            );
            assert_eq!(output, [0xA5; 256]);
        }
        assert_eq!(plan_source.encode_into(&mut output), Ok(plan.len()));
        assert!(!plan.is_empty());

        let signature = [0x5A_u8; SIGNATURE_BYTES];
        let headers = Headers {
            scheme: SignatureScheme::Sr25519,
            nonce_ns: 7,
            sender: SENDER,
            receiver: None,
            signature: &signature,
        };
        let headers_len = headers.measure().unwrap().len();
        let mut short = [0xA5_u8; 32];
        assert_eq!(
            headers.encode_into(&mut short),
            Err(EncodeError::OutputTooSmall { required: headers_len })
        );
        assert_eq!(short, [0xA5; 32]);
        let mut full = [0_u8; 512];
        assert_eq!(headers.encode_into(&mut full), Ok(headers_len));

        let signed = SignedHeaders {
            nonce_ns: 7,
            sender: SENDER,
            receiver: None,
            signature: Signature::Sr25519(&signature),
        };
        assert_eq!(
            signed.encode_into(&mut short),
            Err(EncodeError::OutputTooSmall { required: headers_len })
        );
        assert_eq!(short, [0xA5; 32]);
        let mut full_signed = [0_u8; 512];
        assert_eq!(signed.encode_into(&mut full_signed), Ok(headers_len));
        assert_eq!(&full[..headers_len], &full_signed[..headers_len]);
    }

    #[test]
    fn lines_and_addresses_reject_breaks_and_invalid_utf8() {
        let breaks: [&[u8]; 2] = [b"po\nst", b"post\r"];
        let malformed: [&[u8]; 5] = [b"\xFF", b"\xC0\x80", b"\xED\xA0\x80", b"\xE2\x82", b"\x80"];
        for line_text in breaks {
            assert_eq!(
                payload(line_text, b"/").measure().unwrap_err(),
                EncodeError::UnexpectedLineBreak
            );
            assert_eq!(
                payload(b"post", line_text).measure().unwrap_err(),
                EncodeError::UnexpectedLineBreak
            );
        }
        for line_text in malformed {
            assert_eq!(payload(line_text, b"/").measure().unwrap_err(), EncodeError::MalformedLine);
            assert_eq!(
                payload(b"post", line_text).measure().unwrap_err(),
                EncodeError::MalformedLine
            );
        }
        let signature = [0_u8; SIGNATURE_BYTES];
        let invalid_addresses: [&[u8]; 3] = [
            b"5FA9nQDVg267DEd8m1ZypXLBnvN7SFxYwV7ndqSYGiN9TTpu\n",
            b"\r5FA9nQDVg267DEd8m1ZypXLBnvN7SFxYwV7ndqSYGiN9TTpu",
            b"5FA9nQDVg267DEd8m1ZypXLBnvN7SFxYwV7ndqSYGiN9TTp\xC3\xA9",
        ];
        for text in invalid_addresses {
            let from_text = Payload {
                scheme: SignatureScheme::Sr25519,
                method: b"post",
                target: b"/",
                body: b"",
                nonce_ns: 0,
                sender: text,
                receiver: None,
            };
            assert!(matches!(from_text.measure(), Err(EncodeError::InvalidAddress(_))));
            let to_text = Payload {
                scheme: SignatureScheme::Sr25519,
                method: b"post",
                target: b"/",
                body: b"",
                nonce_ns: 0,
                sender: SENDER,
                receiver: Some(text),
            };
            assert!(matches!(to_text.measure(), Err(EncodeError::InvalidAddress(_))));
            let headers_from = Headers {
                scheme: SignatureScheme::Sr25519,
                nonce_ns: 0,
                sender: text,
                receiver: None,
                signature: &signature,
            };
            assert!(matches!(headers_from.measure(), Err(EncodeError::InvalidAddress(_))));
            let headers_to = Headers {
                scheme: SignatureScheme::Sr25519,
                nonce_ns: 0,
                sender: SENDER,
                receiver: Some(text),
                signature: &signature,
            };
            assert!(matches!(headers_to.measure(), Err(EncodeError::InvalidAddress(_))));
        }
    }

    #[test]
    fn compact_u32_prefix_matches_scale_boundaries() {
        let account = [0x11_u8; ACCOUNT_BYTES];
        let prefix_base = HASHED_MESSAGE_DOMAIN.len() + ACCOUNT_BYTES;
        let cases: [(u32, &[u8]); 8] = [
            (0, &[0x00]),
            (0x3F, &[0xFC]),
            (0x40, &[0x01, 0x01]),
            (0x3FFF, &[0xFD, 0xFF]),
            (0x4000, &[0x02, 0x00, 0x01, 0x00]),
            (0x3FFF_FFFF, &[0xFE, 0xFF, 0xFF, 0xFF]),
            (0x4000_0000, &[0x03, 0x00, 0x00, 0x00, 0x40]),
            (u32::MAX, &[0x03, 0xFF, 0xFF, 0xFF, 0xFF]),
        ];
        for (value, expected) in cases {
            let expected_len = prefix_base.checked_add(expected.len()).unwrap();
            let mut buffer = [0_u8; 64];
            let mut sink = Sink::write(&mut buffer[..expected_len]);
            write_hashed_message_prefix(&account, value, &mut sink);
            assert_eq!(sink.total(), Some(expected_len));
            assert_eq!(&buffer[prefix_base..expected_len], expected);
            if let Ok(value_usize) = usize::try_from(value) {
                assert_eq!(
                    hashed_message_payload_len(value_usize),
                    expected_len.checked_add(value_usize)
                );
            }
        }
    }
}
