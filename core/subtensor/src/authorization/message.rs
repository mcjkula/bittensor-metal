//! Hashed v1 arbitrary message envelope (`BTHMSG01`, 138 bytes).
//!
//! Spec: `bittensor-core::keys::hashed::{sign_hashed_message, verify_message}` (`b"BTHMSG01"`
//! magic, 34-byte descriptor, generation-0 public key, 64-byte signature over
//! `b"bittensor/hashed/v1/message" || SCALE((account_id, message))`).
//!
//! Signing requires `generation >= 1` so the generation-0 key is never exposed before being
//! retired on chain; signing always uses the generation-0 key rather than the active spending key.

use core::error::Error;
use core::fmt;

use bittensor_crypto::{ed25519, sr25519, ss58, wipe};
use bittensor_runtime::extrinsic;
use bittensor_scale::compact;

use crate::authorization::{MasterSeed, hashed, pq_descriptor};

/// Eight-byte magic header prefixing every Hashed v1 signed message envelope.
pub const MAGIC: &[u8; 8] = b"BTHMSG01";

/// Domain separator prefixing the signed message transcript.
pub const MESSAGE_DOMAIN: &[u8] = b"bittensor/hashed/v1/message";

/// Exact byte length of a `BTHMSG01` envelope: `magic(8) || descriptor(34) || pk(32) || sig(64)`.
pub const ENVELOPE_BYTES: usize = 138;

/// Byte offset of the 34-byte descriptor inside a `BTHMSG01` envelope.
const DESCRIPTOR_OFFSET: usize = MAGIC.len();

/// Byte offset of the 32-byte generation-0 public key inside a `BTHMSG01` envelope.
const PUBLIC_KEY_OFFSET: usize = DESCRIPTOR_OFFSET + hashed::DESCRIPTOR_BYTES;

/// Byte offset of the 64-byte signature inside a `BTHMSG01` envelope.
const SIGNATURE_OFFSET: usize = PUBLIC_KEY_OFFSET + hashed::PUBLIC_KEY_BYTES;

const _: () = assert!(
    ENVELOPE_BYTES
        == MAGIC.len()
            + hashed::DESCRIPTOR_BYTES
            + hashed::PUBLIC_KEY_BYTES
            + hashed::SIGNATURE_BYTES
        && SIGNATURE_OFFSET + hashed::SIGNATURE_BYTES == ENVELOPE_BYTES,
    "BTHMSG01 envelope layout is 138 bytes"
);

/// Reasons a `BTHMSG01` envelope fails structural parsing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnvelopeParseError {
    /// The embedded 34-byte Hashed v1 descriptor is invalid or unsupported.
    Descriptor(hashed::DescriptorError),
    /// The input slice does not have length [`ENVELOPE_BYTES`] (`138`).
    LengthMismatch,
    /// The leading 8 bytes do not equal [`MAGIC`] (`b"BTHMSG01"`).
    MagicMismatch,
}

impl From<hashed::DescriptorError> for EnvelopeParseError {
    fn from(source: hashed::DescriptorError) -> Self {
        Self::Descriptor(source)
    }
}

impl fmt::Display for EnvelopeParseError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Descriptor(_) => "BTHMSG01 envelope descriptor is invalid",
            Self::LengthMismatch => "BTHMSG01 envelope length is not 138 bytes",
            Self::MagicMismatch => "BTHMSG01 envelope magic header does not match",
        })
    }
}

impl Error for EnvelopeParseError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Descriptor(source) => Some(source),
            Self::LengthMismatch | Self::MagicMismatch => None,
        }
    }
}

/// Reasons the `BTHMSG01` signing transcript cannot be written into a caller buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PayloadWriteError {
    /// The message exceeds `u32::MAX` bytes or the encoded transcript length overflows.
    MessageTooLarge,
    /// The caller buffer is shorter than `required` bytes.
    OutputTooSmall {
        /// Exact byte length required for the encoded transcript.
        required: usize,
    },
}

impl fmt::Display for PayloadWriteError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::MessageTooLarge => {
                f.write_str("BTHMSG01 message length exceeds u32 bound or overflows")
            }
            Self::OutputTooSmall { required } => {
                write!(f, "BTHMSG01 payload buffer requires {required} bytes")
            }
        }
    }
}

impl Error for PayloadWriteError {}

/// Reasons `BTHMSG01` message signing fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageSignError {
    /// Generation 0 has not yet been retired on chain; signing refuses to expose its key.
    GenerationZeroNotRetired,
    /// The underlying classical signing operation rejected the witness or transcript.
    InvalidSignature,
    /// The message exceeds `u32::MAX` bytes or the transcript length overflows.
    MessageTooLarge,
    /// The caller scratch buffer is shorter than `required` bytes.
    ScratchTooSmall {
        /// Exact byte length required in `scratch`.
        required: usize,
    },
}

impl fmt::Display for MessageSignError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::GenerationZeroNotRetired => {
                f.write_str("BTHMSG01 signing requires generation zero to be retired")
            }
            Self::InvalidSignature => f.write_str("BTHMSG01 classical signing operation failed"),
            Self::MessageTooLarge => {
                f.write_str("BTHMSG01 message length exceeds u32 bound or overflows")
            }
            Self::ScratchTooSmall { required } => {
                write!(f, "BTHMSG01 signing scratch buffer requires {required} bytes")
            }
        }
    }
}

impl Error for MessageSignError {}

/// Reasons `BTHMSG01` message verification fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageVerifyError {
    /// The envelope descriptor does not derive `expected_account`.
    AccountMismatch,
    /// The envelope's generation-0 public key does not hash to the descriptor's commitment.
    CommitmentMismatch,
    /// The classical signature is malformed or does not verify over the message transcript.
    InvalidSignature,
    /// The message exceeds `u32::MAX` bytes or the transcript length overflows.
    MessageTooLarge,
    /// The envelope descriptor's scheme does not match the verifier's scheme.
    SchemeMismatch,
    /// The caller scratch buffer is shorter than `required` bytes.
    ScratchTooSmall {
        /// Exact byte length required in `scratch`.
        required: usize,
    },
}

impl fmt::Display for MessageVerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::AccountMismatch => {
                f.write_str("BTHMSG01 envelope descriptor disagrees with expected account")
            }
            Self::CommitmentMismatch => {
                f.write_str("BTHMSG01 generation zero public key disagrees with commitment")
            }
            Self::InvalidSignature => f.write_str("BTHMSG01 signature failed verification"),
            Self::MessageTooLarge => {
                f.write_str("BTHMSG01 message length exceeds u32 bound or overflows")
            }
            Self::SchemeMismatch => f.write_str("BTHMSG01 envelope scheme disagrees with verifier"),
            Self::ScratchTooSmall { required } => {
                write!(f, "BTHMSG01 verification scratch buffer requires {required} bytes")
            }
        }
    }
}

impl Error for MessageVerifyError {}

/// Zero-copy borrowed view over a structurally valid 138-byte `BTHMSG01` message envelope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EnvelopeRef<'bytes> {
    /// Complete 138-byte wire envelope.
    bytes: &'bytes [u8; ENVELOPE_BYTES],
    /// Validated Hashed v1 descriptor parsed from bytes `8..42`.
    descriptor: hashed::Descriptor,
}

impl<'bytes> EnvelopeRef<'bytes> {
    // laws: unverified -- splits fixed 138-byte wire envelope via split_first_chunk
    /// Parses a 138-byte `BTHMSG01` envelope without allocating.
    pub fn parse(bytes: &'bytes [u8]) -> Result<Self, EnvelopeParseError> {
        let Some((array, trailing)) = bytes.split_first_chunk::<ENVELOPE_BYTES>() else {
            return Err(EnvelopeParseError::LengthMismatch);
        };
        if !trailing.is_empty() {
            return Err(EnvelopeParseError::LengthMismatch);
        }
        let Some((magic, rest)) = array.split_first_chunk::<8>() else {
            return Err(EnvelopeParseError::LengthMismatch);
        };
        if magic != MAGIC {
            return Err(EnvelopeParseError::MagicMismatch);
        }
        let Some((descriptor_bytes, _)) = rest.split_first_chunk::<{ hashed::DESCRIPTOR_BYTES }>()
        else {
            return Err(EnvelopeParseError::LengthMismatch);
        };
        let descriptor =
            hashed::Descriptor::decode(descriptor_bytes).map_err(EnvelopeParseError::Descriptor)?;
        Ok(Self { bytes: array, descriptor })
    }

    /// Borrows the complete 138-byte wire envelope.
    #[must_use]
    pub const fn as_bytes(&self) -> &'bytes [u8; ENVELOPE_BYTES] {
        self.bytes
    }

    /// Returns the validated Hashed v1 descriptor carried by this envelope.
    #[must_use]
    pub const fn descriptor(&self) -> hashed::Descriptor {
        self.descriptor
    }

    // laws: unverified -- borrows fixed public-key chunk via split_at_checked
    /// Borrows the 32-byte generation-0 public key carried by this envelope.
    #[must_use]
    pub fn public_key(&self) -> &'bytes [u8; hashed::PUBLIC_KEY_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(PUBLIC_KEY_OFFSET) else {
            unreachable!("offset 42 lies within a 138-byte BTHMSG01 envelope")
        };
        let Some((public_key, _)) = rest.split_first_chunk::<{ hashed::PUBLIC_KEY_BYTES }>() else {
            unreachable!("public key is 32 bytes at offset 42")
        };
        public_key
    }

    // laws: unverified -- borrows fixed signature chunk via split_at_checked
    /// Borrows the 64-byte signature carried by this envelope.
    #[must_use]
    pub fn signature(&self) -> &'bytes [u8; hashed::SIGNATURE_BYTES] {
        let Some((_, rest)) = self.bytes.split_at_checked(SIGNATURE_OFFSET) else {
            unreachable!("offset 74 lies within a 138-byte BTHMSG01 envelope")
        };
        let Some((signature, _)) = rest.split_first_chunk::<{ hashed::SIGNATURE_BYTES }>() else {
            unreachable!("signature is 64 bytes at offset 74")
        };
        signature
    }
}

// laws: unverified -- computes SCALE compact prefix length via foreign bittensor_scale
/// Returns the exact byte length of the `BTHMSG01` signing transcript for a message of
/// `message_len` bytes, or `None` when `message_len` exceeds `u32::MAX` or the sum overflows.
#[must_use]
pub fn payload_len(message_len: usize) -> Option<usize> {
    let narrow = u32::try_from(message_len).ok()?;
    let prefix_len = compact::byte_len(u128::from(narrow));
    MESSAGE_DOMAIN
        .len()
        .checked_add(ss58::ACCOUNT_ID_BYTES)?
        .checked_add(prefix_len)?
        .checked_add(message_len)
}

// laws: unverified -- encodes SCALE compact prefix and writes transcript slices via foreign scale
/// Writes `b"bittensor/hashed/v1/message" || account || SCALE_compact(message.len()) || message`
/// into `output` and returns the bytes written.
pub fn write_payload(
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    message: &[u8],
    output: &mut [u8],
) -> Result<usize, PayloadWriteError> {
    let required = payload_len(message.len()).ok_or(PayloadWriteError::MessageTooLarge)?;
    let Some((target, _)) = output.split_at_mut_checked(required) else {
        return Err(PayloadWriteError::OutputTooSmall { required });
    };
    let Some((domain_slot, rest)) = target.split_at_mut_checked(MESSAGE_DOMAIN.len()) else {
        return Err(PayloadWriteError::OutputTooSmall { required });
    };
    pq_descriptor::copy_bytes(domain_slot, MESSAGE_DOMAIN);
    let Some((account_slot, rest)) = rest.split_first_chunk_mut::<{ ss58::ACCOUNT_ID_BYTES }>()
    else {
        return Err(PayloadWriteError::OutputTooSmall { required });
    };
    *account_slot = *account;
    let Ok(message_len_u32) = u32::try_from(message.len()) else {
        return Err(PayloadWriteError::MessageTooLarge);
    };
    let Ok(compact_len) = compact::encode_into(u128::from(message_len_u32), rest) else {
        return Err(PayloadWriteError::OutputTooSmall { required });
    };
    let Some((_, msg_slot)) = rest.split_at_mut_checked(compact_len) else {
        return Err(PayloadWriteError::OutputTooSmall { required });
    };
    pq_descriptor::copy_bytes(msg_slot, message);
    Ok(required)
}

// laws: unverified -- signs BTHMSG01 transcript with foreign bittensor_crypto sr25519
/// Signs `message` into a 138-byte `BTHMSG01` envelope using Hashed v1 `sr25519` generation 0.
///
/// Refuses with [`MessageSignError::GenerationZeroNotRetired`] when `generation == 0`.
pub fn sign_sr25519(
    master: &MasterSeed,
    generation: u64,
    message: &[u8],
    entropy: &[u8; sr25519::ENTROPY_BYTES],
    scratch: &mut [u8],
    output: &mut [u8; ENVELOPE_BYTES],
) -> Result<(), MessageSignError> {
    if generation == 0 {
        return Err(MessageSignError::GenerationZeroNotRetired);
    }
    let required = payload_len(message.len()).ok_or(MessageSignError::MessageTooLarge)?;
    if scratch.len() < required {
        return Err(MessageSignError::ScratchTooSmall { required });
    }
    let mut gen0_keypair = sr25519::Keypair::ZERO;
    hashed::derive_sr25519_keypair(master, 0, &mut gen0_keypair);
    let public_key = gen0_keypair.public_key().bytes;
    let descriptor = hashed::descriptor_of(hashed::HashedScheme::Sr25519, &public_key);
    let account = descriptor.account_id();
    let written = write_payload_for_sign(&account, message, scratch)?;
    let mut signature = [0_u8; hashed::SIGNATURE_BYTES];
    let signed = {
        let Some(transcript) = scratch.get(..written) else {
            return Err(MessageSignError::ScratchTooSmall { required: written });
        };
        let input = sr25519::SignInput { context: extrinsic::SUBSTRATE, message: transcript };
        gen0_keypair.sign(&input, entropy, &mut signature)
    };
    if let Some(used) = scratch.get_mut(..written) {
        wipe::bytes(used);
    }
    if signed.is_err() {
        wipe::bytes(output);
        return Err(MessageSignError::InvalidSignature);
    }
    write_envelope(&descriptor, &public_key, &signature, output);
    Ok(())
}

// laws: unverified -- signs BTHMSG01 transcript with foreign bittensor_crypto Ed25519
/// Signs `message` into a 138-byte `BTHMSG01` envelope using Hashed v1 `Ed25519` generation 0.
///
/// Refuses with [`MessageSignError::GenerationZeroNotRetired`] when `generation == 0`.
pub fn sign_ed25519(
    master: &MasterSeed,
    generation: u64,
    message: &[u8],
    scratch: &mut [u8],
    output: &mut [u8; ENVELOPE_BYTES],
) -> Result<(), MessageSignError> {
    if generation == 0 {
        return Err(MessageSignError::GenerationZeroNotRetired);
    }
    let required = payload_len(message.len()).ok_or(MessageSignError::MessageTooLarge)?;
    if scratch.len() < required {
        return Err(MessageSignError::ScratchTooSmall { required });
    }
    let mut gen0_seed = ed25519::Seed::ZERO;
    hashed::derive_ed25519_seed(master, 0, &mut gen0_seed);
    let public_key = gen0_seed.public_key().bytes;
    let descriptor = hashed::descriptor_of(hashed::HashedScheme::Ed25519, &public_key);
    let account = descriptor.account_id();
    let written = write_payload_for_sign(&account, message, scratch)?;
    let signed = {
        let Some(transcript) = scratch.get(..written) else {
            return Err(MessageSignError::ScratchTooSmall { required: written });
        };
        gen0_seed.sign(transcript)
    };
    if let Some(used) = scratch.get_mut(..written) {
        wipe::bytes(used);
    }
    let Ok(signature) = signed else {
        wipe::bytes(output);
        return Err(MessageSignError::InvalidSignature);
    };
    write_envelope(&descriptor, &public_key, &signature.bytes, output);
    Ok(())
}

// laws: unverified -- verifies BTHMSG01 transcript with foreign bittensor_crypto sr25519
/// Verifies a `BTHMSG01` `sr25519` message envelope against `expected_account` and `message`.
pub fn verify_sr25519(
    envelope: &EnvelopeRef<'_>,
    expected_account: &[u8; ss58::ACCOUNT_ID_BYTES],
    message: &[u8],
    scratch: &mut [u8],
) -> Result<(), MessageVerifyError> {
    let _: hashed::Descriptor =
        verify_envelope_header(envelope, hashed::HashedScheme::Sr25519, expected_account)?;
    let written = write_payload_for_verify(expected_account, message, scratch)?;
    let verified = {
        let Some(transcript) = scratch.get(..written) else {
            return Err(MessageVerifyError::ScratchTooSmall { required: written });
        };
        let input = sr25519::SignInput { context: extrinsic::SUBSTRATE, message: transcript };
        sr25519::verify(
            &sr25519::Signature { bytes: *envelope.signature() },
            &sr25519::PublicKey { bytes: *envelope.public_key() },
            &input,
        )
    };
    if let Some(used) = scratch.get_mut(..written) {
        wipe::bytes(used);
    }
    if matches!(verified, Ok(true)) { Ok(()) } else { Err(MessageVerifyError::InvalidSignature) }
}

// laws: unverified -- verifies BTHMSG01 transcript with foreign bittensor_crypto Ed25519
/// Verifies a `BTHMSG01` `Ed25519` message envelope against `expected_account` and `message`.
pub fn verify_ed25519(
    envelope: &EnvelopeRef<'_>,
    expected_account: &[u8; ss58::ACCOUNT_ID_BYTES],
    message: &[u8],
    scratch: &mut [u8],
) -> Result<(), MessageVerifyError> {
    let _: hashed::Descriptor =
        verify_envelope_header(envelope, hashed::HashedScheme::Ed25519, expected_account)?;
    let written = write_payload_for_verify(expected_account, message, scratch)?;
    let verified = {
        let Some(transcript) = scratch.get(..written) else {
            return Err(MessageVerifyError::ScratchTooSmall { required: written });
        };
        ed25519::verify(
            &ed25519::Signature { bytes: *envelope.signature() },
            &ed25519::PublicKey { bytes: *envelope.public_key() },
            transcript,
        )
    };
    if let Some(used) = scratch.get_mut(..written) {
        wipe::bytes(used);
    }
    if matches!(verified, Ok(true)) { Ok(()) } else { Err(MessageVerifyError::InvalidSignature) }
}

/// Validates envelope scheme, account binding, and generation-0 key commitment, returning the
/// verified descriptor.
fn verify_envelope_header(
    envelope: &EnvelopeRef<'_>,
    expected_scheme: hashed::HashedScheme,
    expected_account: &[u8; ss58::ACCOUNT_ID_BYTES],
) -> Result<hashed::Descriptor, MessageVerifyError> {
    let descriptor = envelope.descriptor();
    if descriptor.scheme() != expected_scheme {
        return Err(MessageVerifyError::SchemeMismatch);
    }
    if descriptor.account_id() != *expected_account {
        return Err(MessageVerifyError::AccountMismatch);
    }
    let commitment = hashed::key_commitment(expected_scheme, envelope.public_key());
    if commitment != *descriptor.initial_commitment() {
        return Err(MessageVerifyError::CommitmentMismatch);
    }
    Ok(descriptor)
}

/// Maps [`write_payload`] errors into [`MessageSignError`].
fn write_payload_for_sign(
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    message: &[u8],
    scratch: &mut [u8],
) -> Result<usize, MessageSignError> {
    write_payload(account, message, scratch).map_err(|failure| match failure {
        PayloadWriteError::MessageTooLarge => MessageSignError::MessageTooLarge,
        PayloadWriteError::OutputTooSmall { required } => {
            MessageSignError::ScratchTooSmall { required }
        }
    })
}

/// Maps [`write_payload`] errors into [`MessageVerifyError`].
fn write_payload_for_verify(
    account: &[u8; ss58::ACCOUNT_ID_BYTES],
    message: &[u8],
    scratch: &mut [u8],
) -> Result<usize, MessageVerifyError> {
    write_payload(account, message, scratch).map_err(|failure| match failure {
        PayloadWriteError::MessageTooLarge => MessageVerifyError::MessageTooLarge,
        PayloadWriteError::OutputTooSmall { required } => {
            MessageVerifyError::ScratchTooSmall { required }
        }
    })
}

/// Writes the canonical 138-byte `BTHMSG01` envelope fields into `output`.
fn write_envelope(
    descriptor: &hashed::Descriptor,
    public_key: &[u8; hashed::PUBLIC_KEY_BYTES],
    signature: &[u8; hashed::SIGNATURE_BYTES],
    output: &mut [u8; ENVELOPE_BYTES],
) {
    if let Some((magic_slot, rest)) = output.split_first_chunk_mut::<8>()
        && let Some((desc_slot, rest)) =
            rest.split_first_chunk_mut::<{ hashed::DESCRIPTOR_BYTES }>()
        && let Some((pk_slot, sig_slot)) =
            rest.split_first_chunk_mut::<{ hashed::PUBLIC_KEY_BYTES }>()
    {
        *magic_slot = *MAGIC;
        *desc_slot = descriptor.encode();
        *pk_slot = *public_key;
        pq_descriptor::copy_bytes(sig_slot, signature);
    }
}
