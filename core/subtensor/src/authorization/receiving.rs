//! Self-contained, network-independent `tao_` and legacy `bth2_` receiving addresses for
//! rotating Hashed v1 and post-quantum descriptors.
//!
//! Spec: `bittensor-core::keys::receiving` (`tao_` 60-char Hashed v1, `tao_` 103-char and legacy
//! `bth2_` 104-char rotating post-quantum, RFC 4648 URL-safe Base64 without padding).

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::ss58;

use crate::authorization::hashed::{self, DescriptorError};
use crate::authorization::pq_descriptor::{self, PqDescriptor, PqDescriptorError};

/// Canonical receiving address prefix shared by Hashed v1 and rotating post-quantum descriptors.
pub const PREFIX: &[u8; 4] = b"tao_";

/// Legacy receiving address prefix still accepted when decoding rotating post-quantum addresses.
pub const LEGACY_PQ_PREFIX: &[u8; 5] = b"bth2_";

/// Domain separator for the 8-byte Hashed v1 receiving checksum.
pub const HASHED_RECEIVING_DOMAIN: &[u8] = b"bittensor/hashed/v1/receiving";

/// Domain separator for the 8-byte rotating post-quantum receiving checksum (ML-DSA-65 and Falcon).
pub const PQ_RECEIVING_DOMAIN: &[u8] = b"bittensor/ms/v2/receiving";

/// Bytes of the truncated BLAKE2b-256 receiving address checksum.
pub const CHECKSUM_BYTES: usize = 8;

/// Length in ASCII bytes of an encoded Hashed v1 `tao_` receiving address (`4 + 56`).
pub const HASHED_ADDRESS_BYTES: usize = 60;

/// Length in ASCII bytes of a canonical rotating post-quantum `tao_` receiving address (`4 + 99`).
pub const PQ_ADDRESS_BYTES: usize = 103;

/// Length in ASCII bytes of a legacy rotating post-quantum `bth2_` receiving address (`5 + 99`).
pub const LEGACY_PQ_ADDRESS_BYTES: usize = 104;

/// Raw bytes before Base64 encoding for Hashed v1 (`34 + 8`).
const HASHED_BODY_BYTES: usize = hashed::DESCRIPTOR_BYTES + CHECKSUM_BYTES;

/// Base64url characters for a 42-byte Hashed v1 body (`(42 / 3) * 4`).
const HASHED_ENCODED_BODY_BYTES: usize = 56;

/// Raw bytes before Base64 encoding for rotating post-quantum descriptors (`66 + 8`).
const PQ_BODY_BYTES: usize = pq_descriptor::DESCRIPTOR_BYTES + CHECKSUM_BYTES;

/// Base64url characters for a 74-byte post-quantum body (`24 * 4 + 3`).
const PQ_ENCODED_BODY_BYTES: usize = 99;

/// RFC 4648 URL-safe Base64 alphabet.
const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// Mask isolating a 6-bit Base64 digit.
const DIGIT_MASK: u8 = 0x3F;

/// Sentinel marking a non-Base64url byte.
const INVALID_DIGIT: u8 = 0xFF;

const _: () = assert!(
    HASHED_BODY_BYTES == 42
        && PQ_BODY_BYTES == 74
        && HASHED_ADDRESS_BYTES == PREFIX.len() + HASHED_ENCODED_BODY_BYTES
        && PQ_ADDRESS_BYTES == PREFIX.len() + PQ_ENCODED_BODY_BYTES
        && LEGACY_PQ_ADDRESS_BYTES == LEGACY_PQ_PREFIX.len() + PQ_ENCODED_BODY_BYTES,
    "receiving address lengths match Subtensor wire specification"
);

/// A rotating account descriptor carried inside a `tao_` or `bth2_` receiving address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReceivingDescriptor {
    /// A 34-byte Hashed v1 descriptor (`sr25519` or `Ed25519`).
    Hashed(hashed::Descriptor),
    /// A 66-byte rotating post-quantum descriptor (`4`, `6`, or `8`).
    Pq(PqDescriptor),
}

/// Reasons a receiving address cannot be encoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// Fixed post-quantum profiles (`5`, `7`, `9`) use ordinary SS58 addresses only.
    FixedProfileUnsupported,
    /// The caller output slice is shorter than `required` bytes.
    OutputTooSmall {
        /// Exact ASCII byte length required for the receiving address.
        required: usize,
    },
}

impl fmt::Display for EncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::FixedProfileUnsupported => {
                f.write_str("fixed post-quantum profiles do not use receiving addresses")
            }
            Self::OutputTooSmall { required } => {
                write!(f, "receiving address output buffer requires {required} bytes")
            }
        }
    }
}

impl Error for EncodeError {}

/// Reasons a receiving address cannot be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The trailing 8-byte BLAKE2b-256 checksum does not match the descriptor.
    ChecksumMismatch,
    /// The decoded descriptor names a fixed post-quantum profile (`5`, `7`, `9`).
    FixedProfileUnsupported,
    /// The Base64url payload contains a character outside `A-Z`, `a-z`, `0-9`, `-`, `_`.
    InvalidEncoding,
    /// The decoded bytes do not form a valid Hashed v1 descriptor.
    InvalidHashedDescriptor(DescriptorError),
    /// The address length does not match 60, 103, or 104 bytes for its prefix.
    InvalidLength,
    /// The decoded bytes do not form a valid post-quantum descriptor.
    InvalidPqDescriptor(PqDescriptorError),
    /// The Base64url payload has non-zero unused trailing padding bits.
    NonCanonical,
    /// The address prefix is neither `tao_` nor (for rotating post-quantum) `bth2_`.
    UnsupportedPrefix,
}

impl From<DescriptorError> for DecodeError {
    fn from(source: DescriptorError) -> Self {
        Self::InvalidHashedDescriptor(source)
    }
}

impl From<PqDescriptorError> for DecodeError {
    fn from(source: PqDescriptorError) -> Self {
        Self::InvalidPqDescriptor(source)
    }
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::ChecksumMismatch => "receiving address checksum does not match descriptor",
            Self::FixedProfileUnsupported => {
                "receiving address cannot carry a fixed post-quantum profile"
            }
            Self::InvalidEncoding => "receiving address contains an invalid Base64url character",
            Self::InvalidHashedDescriptor(_) => "receiving address Hashed v1 descriptor is invalid",
            Self::InvalidLength => "receiving address length does not match its prefix",
            Self::InvalidPqDescriptor(_) => "receiving address post-quantum descriptor is invalid",
            Self::NonCanonical => "receiving address Base64url encoding has nonzero trailing bits",
            Self::UnsupportedPrefix => "receiving address prefix is neither tao_ nor bth2_",
        })
    }
}

impl Error for DecodeError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidHashedDescriptor(source) => Some(source),
            Self::InvalidPqDescriptor(source) => Some(source),
            Self::ChecksumMismatch
            | Self::FixedProfileUnsupported
            | Self::InvalidEncoding
            | Self::InvalidLength
            | Self::NonCanonical
            | Self::UnsupportedPrefix => None,
        }
    }
}

// laws: unverified -- hashes checksum via foreign BLAKE2b and Base64url encodes chunks
/// Encodes a validated Hashed v1 `descriptor` into a canonical 60-byte `tao_` ASCII address.
pub fn encode_hashed(descriptor: &hashed::Descriptor, output: &mut [u8; HASHED_ADDRESS_BYTES]) {
    let descriptor_bytes = descriptor.encode();
    let checksum = compute_checksum(HASHED_RECEIVING_DOMAIN, &descriptor_bytes);
    let mut body = [0_u8; HASHED_BODY_BYTES];
    if let Some((desc_slot, check_slot)) =
        body.split_first_chunk_mut::<{ hashed::DESCRIPTOR_BYTES }>()
    {
        *desc_slot = descriptor_bytes;
        pq_descriptor::copy_bytes(check_slot, &checksum);
    }
    if let Some((prefix_slot, encoded_slot)) = output.split_first_chunk_mut::<4>() {
        *prefix_slot = *PREFIX;
        encode_base64url_nopad(&body, encoded_slot);
    }
}

// laws: unverified -- hashes checksum via foreign BLAKE2b and Base64url encodes chunks
/// Encodes a rotating post-quantum `descriptor` into a canonical 103-byte `tao_` ASCII address.
///
/// Rejects fixed post-quantum profiles (`5`, `7`, `9`) with
/// [`EncodeError::FixedProfileUnsupported`].
pub fn encode_pq(
    descriptor: &PqDescriptor,
    output: &mut [u8; PQ_ADDRESS_BYTES],
) -> Result<(), EncodeError> {
    if descriptor.profile().is_fixed() {
        return Err(EncodeError::FixedProfileUnsupported);
    }
    let descriptor_bytes = descriptor.encode();
    let checksum = compute_checksum(PQ_RECEIVING_DOMAIN, &descriptor_bytes);
    let mut body = [0_u8; PQ_BODY_BYTES];
    if let Some((desc_slot, check_slot)) =
        body.split_first_chunk_mut::<{ pq_descriptor::DESCRIPTOR_BYTES }>()
    {
        *desc_slot = descriptor_bytes;
        pq_descriptor::copy_bytes(check_slot, &checksum);
    }
    if let Some((prefix_slot, encoded_slot)) = output.split_first_chunk_mut::<4>() {
        *prefix_slot = *PREFIX;
        encode_base64url_nopad(&body, encoded_slot);
    }
    Ok(())
}

// laws: unverified -- splits mutable output via split_first_chunk_mut and encodes address
/// Encodes either a Hashed v1 or rotating post-quantum `descriptor` into `output` and returns
/// the number of ASCII bytes written (`60` or `103`).
pub fn encode(descriptor: &ReceivingDescriptor, output: &mut [u8]) -> Result<usize, EncodeError> {
    match descriptor {
        ReceivingDescriptor::Hashed(hashed_desc) => {
            let Some((slot, _)) = output.split_first_chunk_mut::<HASHED_ADDRESS_BYTES>() else {
                return Err(EncodeError::OutputTooSmall { required: HASHED_ADDRESS_BYTES });
            };
            encode_hashed(hashed_desc, slot);
            Ok(HASHED_ADDRESS_BYTES)
        }
        ReceivingDescriptor::Pq(pq_desc) => {
            if pq_desc.profile().is_fixed() {
                return Err(EncodeError::FixedProfileUnsupported);
            }
            let Some((slot, _)) = output.split_first_chunk_mut::<PQ_ADDRESS_BYTES>() else {
                return Err(EncodeError::OutputTooSmall { required: PQ_ADDRESS_BYTES });
            };
            encode_pq(pq_desc, slot)?;
            Ok(PQ_ADDRESS_BYTES)
        }
    }
}

// laws: unverified -- Base64url decodes chunks and verifies checksum via foreign BLAKE2b
/// Decodes a 60-byte `tao_` Hashed v1 receiving address into its validated [`hashed::Descriptor`].
pub fn decode_hashed(address: &[u8]) -> Result<hashed::Descriptor, DecodeError> {
    let Some(encoded) = address.strip_prefix(PREFIX) else {
        return Err(DecodeError::UnsupportedPrefix);
    };
    if encoded.len() != HASHED_ENCODED_BODY_BYTES {
        return Err(DecodeError::InvalidLength);
    }
    let mut body = [0_u8; HASHED_BODY_BYTES];
    decode_base64url_nopad(encoded, &mut body)?;
    let Some((descriptor_bytes, stored_checksum)) =
        body.split_first_chunk::<{ hashed::DESCRIPTOR_BYTES }>()
    else {
        return Err(DecodeError::InvalidLength);
    };
    let expected_checksum = compute_checksum(HASHED_RECEIVING_DOMAIN, descriptor_bytes);
    if stored_checksum != expected_checksum {
        return Err(DecodeError::ChecksumMismatch);
    }
    hashed::Descriptor::decode(descriptor_bytes).map_err(DecodeError::InvalidHashedDescriptor)
}

// laws: unverified -- Base64url decodes chunks and verifies checksum via foreign BLAKE2b
/// Decodes a 103-byte `tao_` or legacy 104-byte `bth2_` rotating post-quantum receiving address
/// into its validated [`PqDescriptor`].
pub fn decode_pq(address: &[u8]) -> Result<PqDescriptor, DecodeError> {
    let encoded = if let Some(rest) = address.strip_prefix(PREFIX) {
        rest
    } else if let Some(rest) = address.strip_prefix(LEGACY_PQ_PREFIX) {
        rest
    } else {
        return Err(DecodeError::UnsupportedPrefix);
    };
    if encoded.len() != PQ_ENCODED_BODY_BYTES {
        return Err(DecodeError::InvalidLength);
    }
    let mut body = [0_u8; PQ_BODY_BYTES];
    decode_base64url_nopad(encoded, &mut body)?;
    let Some((descriptor_bytes, stored_checksum)) =
        body.split_first_chunk::<{ pq_descriptor::DESCRIPTOR_BYTES }>()
    else {
        return Err(DecodeError::InvalidLength);
    };
    let expected_checksum = compute_checksum(PQ_RECEIVING_DOMAIN, descriptor_bytes);
    if stored_checksum != expected_checksum {
        return Err(DecodeError::ChecksumMismatch);
    }
    let descriptor =
        PqDescriptor::decode(descriptor_bytes).map_err(DecodeError::InvalidPqDescriptor)?;
    if descriptor.profile().is_fixed() {
        return Err(DecodeError::FixedProfileUnsupported);
    }
    Ok(descriptor)
}

// laws: unverified -- checks slice prefixes via starts_with and delegates Base64url decoding
/// Decodes any supported `tao_` (Hashed v1 or rotating post-quantum) or legacy `bth2_` (rotating
/// post-quantum) receiving address.
pub fn decode(address: &[u8]) -> Result<ReceivingDescriptor, DecodeError> {
    if address.starts_with(LEGACY_PQ_PREFIX)
        || (address.starts_with(PREFIX) && address.len() == PQ_ADDRESS_BYTES)
    {
        return decode_pq(address).map(ReceivingDescriptor::Pq);
    }
    decode_hashed(address).map(ReceivingDescriptor::Hashed)
}

/// Computes the 8-byte truncated BLAKE2b-256 checksum over `domain || descriptor`.
fn compute_checksum(domain: &[u8], descriptor: &[u8]) -> [u8; CHECKSUM_BYTES] {
    let mut digest = [0_u8; ss58::ACCOUNT_ID_BYTES];
    Blake2b::<{ ss58::ACCOUNT_ID_BYTES }>::hash_parts_public(&[domain, descriptor], &mut digest);
    let Some((prefix, _)) = digest.split_first_chunk::<CHECKSUM_BYTES>() else {
        unreachable!("a 32-byte digest begins with 8 checksum bytes")
    };
    *prefix
}

/// Maps a 6-bit value (`0..64`) to its RFC 4648 URL-safe Base64 ASCII character.
fn encode_digit(value: u8) -> u8 {
    let index = crate::cast::widen_u8_to_usize(value & DIGIT_MASK);
    let Some(&byte) = ALPHABET.get(index) else {
        unreachable!("a 6-bit value indexes into the 64-byte alphabet")
    };
    byte
}

/// Maps an ASCII byte to its 6-bit RFC 4648 URL-safe Base64 digit or [`INVALID_DIGIT`].
const fn decode_digit(byte: u8) -> u8 {
    match byte {
        b'A'..=b'Z' => byte - b'A',
        b'a'..=b'z' => byte - b'a' + 26,
        b'0'..=b'9' => byte - b'0' + 52,
        b'-' => 62,
        b'_' => 63,
        _ => INVALID_DIGIT,
    }
}

/// Encodes `input` as canonical RFC 4648 URL-safe Base64 without padding into `output`.
///
/// Handles both 0-byte remainder (`42 -> 56`) and 2-byte remainder (`74 -> 99`).
fn encode_base64url_nopad(input: &[u8], output: &mut [u8]) {
    let (input_chunks, input_remainder) = input.as_chunks::<3>();
    let (output_chunks, output_remainder) = output.as_chunks_mut::<4>();
    // reason: callers pass exact `(42, 56)` or `(74, 99)` pairs so full chunks match 1:1.
    for (&[byte0, byte1, byte2], target) in input_chunks.iter().zip(output_chunks.iter_mut()) {
        *target = [
            encode_digit(byte0 >> 2_u32),
            encode_digit(((byte0 & 0x03) << 4_u32) | (byte1 >> 4_u32)),
            encode_digit(((byte1 & 0x0F) << 2_u32) | (byte2 >> 6_u32)),
            encode_digit(byte2 & DIGIT_MASK),
        ];
    }
    if let (&[byte0, byte1], Some((tail, _))) =
        (input_remainder, output_remainder.split_first_chunk_mut::<3>())
    {
        *tail = [
            encode_digit(byte0 >> 2_u32),
            encode_digit(((byte0 & 0x03) << 4_u32) | (byte1 >> 4_u32)),
            encode_digit((byte1 & 0x0F) << 2_u32),
        ];
    }
}

/// Decodes canonical RFC 4648 URL-safe Base64 without padding from `input` into `output`.
///
/// Rejects invalid characters and non-zero unused trailing bits.
fn decode_base64url_nopad(input: &[u8], output: &mut [u8]) -> Result<(), DecodeError> {
    let (input_chunks, input_remainder) = input.as_chunks::<4>();
    let (output_chunks, output_remainder) = output.as_chunks_mut::<3>();
    if input_chunks.len() != output_chunks.len() {
        return Err(DecodeError::InvalidLength);
    }
    // reason: chunk counts are checked equal above.
    for (&[char0, char1, char2, char3], target) in input_chunks.iter().zip(output_chunks.iter_mut())
    {
        let digit0 = decode_digit(char0);
        let digit1 = decode_digit(char1);
        let digit2 = decode_digit(char2);
        let digit3 = decode_digit(char3);
        if (digit0 | digit1 | digit2 | digit3) == INVALID_DIGIT {
            return Err(DecodeError::InvalidEncoding);
        }
        *target = [
            (digit0 << 2_u32) | (digit1 >> 4_u32),
            (digit1 << 4_u32) | (digit2 >> 2_u32),
            (digit2 << 6_u32) | digit3,
        ];
    }
    match (input_remainder, output_remainder) {
        ([], []) => Ok(()),
        (&[char0, char1, char2], [out0, out1]) => {
            let digit0 = decode_digit(char0);
            let digit1 = decode_digit(char1);
            let digit2 = decode_digit(char2);
            if (digit0 | digit1 | digit2) == INVALID_DIGIT {
                return Err(DecodeError::InvalidEncoding);
            }
            if (digit2 & 0x03) != 0 {
                return Err(DecodeError::NonCanonical);
            }
            *out0 = (digit0 << 2_u32) | (digit1 >> 4_u32);
            *out1 = (digit1 << 4_u32) | (digit2 >> 2_u32);
            Ok(())
        }
        _ => Err(DecodeError::InvalidLength),
    }
}
