//! Substrate extrinsics: the signing message and payload, transaction extensions, bare,
//! general and signed extrinsics, signing, and a cursor over an encoded extrinsic.
//!
//! Spec: `sp_runtime::generic::UncheckedExtrinsic` versions 4 and 5 and `SignedPayload`.

use crypto::{ed25519, secp256k1, sr25519, ss58};

pub mod cursor;
pub mod encoding;
pub mod era;
pub mod extensions;
pub mod message;
pub mod sign;
pub mod signed;

/// The longest payload signed as it is; a longer one is signed through its BLAKE2b-256.
pub const MAX_SIGNING_MESSAGE_BYTES: usize = 256;

/// The longest signing payload accepted by unshortened streaming schemes (16 MiB).
pub const MAX_UNSHORTENED_PAYLOAD_BYTES: usize = 16 * 1024 * 1024;

/// The schnorrkel signing context of Substrate transactions.
pub const SUBSTRATE: &[u8] = b"substrate";

/// The first path segment of `MultiAddress` and `MultiSignature`.
pub const SP_RUNTIME: &[u8] = b"sp_runtime";

/// Bytes of a `MultiAddress::Id`: the variant tag and an account id.
pub const ACCOUNT_ID_ADDRESS_BYTES: usize = 1 + ss58::ACCOUNT_ID_BYTES;

/// The signature scheme of a signed extrinsic, a variant of `MultiSignature`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigningScheme {
    /// An RFC 8032 Ed25519 signature.
    Ed25519,
    /// A schnorrkel signature over ristretto255.
    Sr25519,
    /// A recoverable secp256k1 ECDSA signature.
    Ecdsa,
}

impl SigningScheme {
    /// Bytes of a signature of the scheme.
    #[must_use]
    pub const fn signature_bytes(self) -> usize {
        match self {
            Self::Ed25519 => ed25519::SIGNATURE_BYTES,
            Self::Sr25519 => sr25519::SIGNATURE_BYTES,
            Self::Ecdsa => secp256k1::ecdsa::SIGNATURE_BYTES,
        }
    }

    /// Bytes of a `MultiSignature` of the scheme: the variant tag and the signature.
    #[must_use]
    pub const fn multi_signature_bytes(self) -> usize {
        match self {
            Self::Ed25519 => 1 + ed25519::SIGNATURE_BYTES,
            Self::Sr25519 => 1 + sr25519::SIGNATURE_BYTES,
            Self::Ecdsa => 1 + secp256k1::ecdsa::SIGNATURE_BYTES,
        }
    }
}

/// Copies the concatenated `parts` to the front of `output`, and returns their length, or `None`
/// when `output` is shorter; then a prefix of the parts may be written.
pub(crate) fn concatenate(parts: &[&[u8]], output: &mut [u8]) -> Option<usize> {
    let available = output.len();
    let mut rest = output;
    for part in parts {
        let (head, tail) = rest.split_at_mut_checked(part.len())?;
        #[expect(clippy::disallowed_methods, reason = "the head was cut to the part's length")]
        head.copy_from_slice(part);
        rest = tail;
    }
    available.checked_sub(rest.len())
}
