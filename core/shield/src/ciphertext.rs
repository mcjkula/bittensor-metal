//! The Shield ciphertext of `pallet_shield`: the `TwoX128` hash of the encapsulation key, the
//! length and bytes of an ML-KEM-768 ciphertext, an `XChaCha20-Poly1305` nonce, and the sealed
//! message with its tag.
//!
//! Sealing encapsulates a shared secret to the key and encrypts the message under it;
//! unsealing checks the key hash before it decapsulates and authenticates. Each wipes the shared
//! secret once the message is encrypted or decrypted.

use core::fmt;

use crypto::{hash, wipe};
use zeroize::Zeroize;

use crate::aead::{self, DecryptError};
use crate::array;
use crate::kem::{self, DecapsulationKeyError, EncapsulationKeyError};

/// Bytes of the hash of the encapsulation key that starts a ciphertext.
pub const KEY_HASH_BYTES: usize = hash::TWOX_128_BYTES;

/// Bytes of the little-endian length of the ML-KEM ciphertext.
const KEM_LENGTH_BYTES: usize = 2;

/// Offset of the ML-KEM ciphertext's length.
const KEM_LENGTH_START: usize = KEY_HASH_BYTES;

/// Offset of the ML-KEM ciphertext.
const KEM_START: usize = KEM_LENGTH_START + KEM_LENGTH_BYTES;

/// Offset of the nonce, after the ML-KEM ciphertext.
const NONCE_START: usize = KEM_START + kem::CIPHERTEXT_BYTES;

/// Offset of the sealed message.
const SEALED_START: usize = NONCE_START + aead::NONCE_BYTES;

/// Bytes of a ciphertext beyond its message: the key hash, the ML-KEM ciphertext and its length,
/// the nonce and the tag.
pub const OVERHEAD_BYTES: usize = SEALED_START + aead::TAG_BYTES;

/// The longest `MevShield::store_encrypted` call ciphertext `pallet_shield` accepts
/// (`MaxEncryptedCallSize`, also the standard weight-tier threshold of `submit_encrypted`).
pub const MAX_CALL_BYTES: usize = 8_192;

/// The longest `MevShield::submit_encrypted` carrier ciphertext `pallet_shield` accepts
/// (`MaxEncryptedCarrier`).
pub const MAX_CIPHERTEXT_BYTES: usize = 32_768;

/// The ML-KEM ciphertext's length, as the ciphertext records it.
const KEM_LENGTH: [u8; KEM_LENGTH_BYTES] = 1088_u16.to_le_bytes();

const _: () = assert!(
    OVERHEAD_BYTES == 1146
        && kem::CIPHERTEXT_BYTES == 1088
        && MAX_CALL_BYTES == 8_192
        && MAX_CIPHERTEXT_BYTES == 32_768
        && MAX_CALL_BYTES > OVERHEAD_BYTES
        && MAX_CIPHERTEXT_BYTES > MAX_CALL_BYTES,
    "the envelope and limits of pallet_shield's ciphertext"
);

/// The working memory of sealing and unsealing: the ML-KEM scratch and the shared secret.
///
/// Every bit pattern is a value, so a C caller's buffer can hold one; it is laid out as the
/// header's `BITTENSOR_METAL_SHIELD_SCRATCH_BYTES`. It holds secrets, so it is neither `Clone`
/// nor `PartialEq`, and its `Debug` output holds nothing.
#[repr(C)]
pub struct Scratch {
    /// The scratch of the ML-KEM operation, which wipes it.
    kem: kem::Scratch,
    /// The shared secret the message is encrypted under.
    shared_secret: [u8; kem::SHARED_SECRET_BYTES],
}

const _: () = assert!(
    size_of::<Scratch>() == 3200 && align_of::<Scratch>() == 2,
    "the scratch of BITTENSOR_METAL_SHIELD_SCRATCH_BYTES and _ALIGNMENT"
);

/// Why a message's ciphertext has no size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SizeError {
    /// The size overflows a `usize`.
    LengthOverflow,
    /// The ciphertext would be longer than [`MAX_CIPHERTEXT_BYTES`].
    MessageTooLong,
}

/// Why a message is not sealed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncryptError {
    /// The encapsulation key is not canonical.
    InvalidKey(EncapsulationKeyError),
    /// The message has no ciphertext size.
    InvalidSize(SizeError),
    /// The output is shorter than the ciphertext.
    OutputTooSmall {
        /// Bytes of the ciphertext.
        required: usize,
    },
}

/// Why a ciphertext is not unsealed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnshieldError {
    /// The ciphertext is shorter than [`OVERHEAD_BYTES`].
    CiphertextTooShort,
    /// The recorded ML-KEM ciphertext length is not 1,088.
    InvalidKemLength,
    /// The decapsulation key is not valid.
    InvalidKey(DecapsulationKeyError),
    /// The key hash is not the hash of the decapsulation key's encapsulation key.
    KeyHashMismatch,
    /// The ciphertext is longer than [`MAX_CIPHERTEXT_BYTES`].
    MessageTooLong,
    /// The output is shorter than the message.
    OutputTooSmall {
        /// Bytes of the message.
        required: usize,
    },
    /// The tag does not authenticate the sealed message.
    TagMismatch,
}

/// A ciphertext's parts, borrowed from its bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shielded<'bytes> {
    /// The hash of the encapsulation key.
    key_hash: &'bytes [u8; KEY_HASH_BYTES],
    /// The ML-KEM ciphertext.
    kem_ciphertext: &'bytes [u8; kem::CIPHERTEXT_BYTES],
    /// The nonce.
    nonce: &'bytes [u8; aead::NONCE_BYTES],
    /// The sealed message.
    sealed: &'bytes [u8],
    /// The tag.
    tag: [u8; aead::TAG_BYTES],
}

impl Scratch {
    /// Scratch with nothing in it.
    pub const EMPTY: Self =
        Self { kem: kem::Scratch::EMPTY, shared_secret: [0; kem::SHARED_SECRET_BYTES] };

    /// The ML-KEM part, which every ML-KEM operation wipes.
    pub const fn kem(&mut self) -> &mut kem::Scratch {
        &mut self.kem
    }
}

impl Zeroize for Scratch {
    fn zeroize(&mut self) {
        self.kem.zeroize();
        wipe::bytes(&mut self.shared_secret);
    }
}

impl fmt::Debug for Scratch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Scratch(<redacted>)")
    }
}

/// Returns the bytes of the ciphertext of a `plaintext_len`-byte message.
pub const fn encoded_len(plaintext_len: usize) -> Result<usize, SizeError> {
    let Some(len) = OVERHEAD_BYTES.checked_add(plaintext_len) else {
        return Err(SizeError::LengthOverflow);
    };
    if len > MAX_CIPHERTEXT_BYTES {
        return Err(SizeError::MessageTooLong);
    }
    Ok(len)
}

/// Seals `plaintext` to `encapsulation_key` into the front of `output`, and returns the
/// ciphertext's length.
///
/// The encapsulation seed and `nonce` determine the ciphertext. The ML-KEM scratch is wiped,
/// and the shared secret is wiped once the message is encrypted. Nothing is written on failure.
pub fn encrypt(
    encapsulation_key: &[u8; kem::ENCAPSULATION_KEY_BYTES],
    plaintext: &[u8],
    encapsulation_seed: &[u8; kem::SEED_BYTES],
    nonce: &[u8; aead::NONCE_BYTES],
    scratch: &mut Scratch,
    output: &mut [u8],
) -> Result<usize, EncryptError> {
    let required = encoded_len(plaintext.len()).map_err(EncryptError::InvalidSize)?;
    let too_small = EncryptError::OutputTooSmall { required };
    let ciphertext = output.get_mut(..required).ok_or(too_small)?;
    let (key_hash, rest) = ciphertext.split_first_chunk_mut::<KEY_HASH_BYTES>().ok_or(too_small)?;
    let (kem_length, rest) = rest.split_first_chunk_mut::<KEM_LENGTH_BYTES>().ok_or(too_small)?;
    let (kem_ciphertext, rest) =
        rest.split_first_chunk_mut::<{ kem::CIPHERTEXT_BYTES }>().ok_or(too_small)?;
    let (nonce_out, rest) =
        rest.split_first_chunk_mut::<{ aead::NONCE_BYTES }>().ok_or(too_small)?;
    let (body, tag) = rest.split_last_chunk_mut::<{ aead::TAG_BYTES }>().ok_or(too_small)?;
    kem::encapsulate(
        encapsulation_key,
        encapsulation_seed,
        &mut scratch.kem,
        kem_ciphertext,
        &mut scratch.shared_secret,
    )
    .map_err(EncryptError::InvalidKey)?;
    let sealed = aead::encrypt(plaintext, nonce, &scratch.shared_secret, body, tag);
    wipe::bytes(&mut scratch.shared_secret);
    sealed.map_err(|_unsealed| EncryptError::InvalidSize(SizeError::MessageTooLong))?;
    hash::twox_128(encapsulation_key, key_hash);
    *kem_length = KEM_LENGTH;
    *nonce_out = *nonce;
    Ok(required)
}

/// Unseals `encoded` with `decapsulation_key` into `output`, and returns the message's length.
/// `scratch` is wiped. Nothing is written on failure.
pub fn unshield(
    decapsulation_key: &[u8; kem::DECAPSULATION_KEY_BYTES],
    encoded: &[u8],
    scratch: &mut Scratch,
    output: &mut [u8],
) -> Result<usize, UnshieldError> {
    unshield_with(
        decapsulation_key,
        encoded,
        output.len(),
        |required| output.get_mut(..required),
        scratch,
    )
}

/// Unseals `encoded` with `decapsulation_key` into a lazily acquired output buffer.
///
/// Calls `output` only after capacity, decapsulation, and tag verification succeed. `scratch` is
/// wiped, and nothing is acquired or written on failure.
pub fn unshield_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    decapsulation_key: &[u8; kem::DECAPSULATION_KEY_BYTES],
    encoded: &[u8],
    output_len: usize,
    output: F,
    scratch: &mut Scratch,
) -> Result<usize, UnshieldError> {
    let shielded = decode(encoded)?;
    let mut expected = [0_u8; KEY_HASH_BYTES];
    hash::twox_128(embedded_encapsulation_key(decapsulation_key), &mut expected);
    if !timing::eql(&expected, shielded.key_hash) {
        return Err(UnshieldError::KeyHashMismatch);
    }
    let required = shielded.sealed.len();
    if output_len < required {
        return Err(UnshieldError::OutputTooSmall { required });
    }
    kem::decapsulate(
        decapsulation_key,
        shielded.kem_ciphertext,
        &mut scratch.kem,
        &mut scratch.shared_secret,
    )
    .map_err(UnshieldError::InvalidKey)?;
    let opened = aead::decrypt_with(
        shielded.sealed,
        shielded.tag,
        shielded.nonce,
        &scratch.shared_secret,
        required,
        output,
    );
    wipe::bytes(&mut scratch.shared_secret);
    match opened {
        Ok(()) => Ok(required),
        Err(DecryptError::TagMismatch) => Err(UnshieldError::TagMismatch),
        Err(
            DecryptError::LengthMismatch { ciphertext: _, plaintext: _ }
            | DecryptError::MessageTooLong,
        ) => Err(UnshieldError::MessageTooLong),
    }
}

/// Splits a shielded ciphertext into its envelope fields.
fn decode(encoded: &[u8]) -> Result<Shielded<'_>, UnshieldError> {
    if encoded.len() < OVERHEAD_BYTES {
        return Err(UnshieldError::CiphertextTooShort);
    }
    let (key_hash, rest) =
        encoded.split_first_chunk::<KEY_HASH_BYTES>().ok_or(UnshieldError::CiphertextTooShort)?;
    let (kem_length, rest) =
        rest.split_first_chunk::<KEM_LENGTH_BYTES>().ok_or(UnshieldError::CiphertextTooShort)?;
    if *kem_length != KEM_LENGTH {
        return Err(UnshieldError::InvalidKemLength);
    }
    if encoded.len() > MAX_CIPHERTEXT_BYTES {
        return Err(UnshieldError::MessageTooLong);
    }
    let (kem_ciphertext, rest) = rest
        .split_first_chunk::<{ kem::CIPHERTEXT_BYTES }>()
        .ok_or(UnshieldError::CiphertextTooShort)?;
    let (nonce, rest) = rest
        .split_first_chunk::<{ aead::NONCE_BYTES }>()
        .ok_or(UnshieldError::CiphertextTooShort)?;
    let (sealed, tag) =
        rest.split_last_chunk::<{ aead::TAG_BYTES }>().ok_or(UnshieldError::CiphertextTooShort)?;
    Ok(Shielded { key_hash, kem_ciphertext, nonce, sealed, tag: *tag })
}

/// The encapsulation key a decapsulation key embeds.
fn embedded_encapsulation_key(
    decapsulation_key: &[u8; kem::DECAPSULATION_KEY_BYTES],
) -> &[u8; kem::ENCAPSULATION_KEY_BYTES] {
    let (_, public) = array::split::<
        { kem::EMBEDDED_ENCAPSULATION_KEY_OFFSET },
        { kem::DECAPSULATION_KEY_BYTES - kem::EMBEDDED_ENCAPSULATION_KEY_OFFSET },
        { kem::DECAPSULATION_KEY_BYTES },
    >(decapsulation_key);
    let (key, _) = array::split::<
        { kem::ENCAPSULATION_KEY_BYTES },
        {
            kem::DECAPSULATION_KEY_BYTES
                - kem::EMBEDDED_ENCAPSULATION_KEY_OFFSET
                - kem::ENCAPSULATION_KEY_BYTES
        },
        { kem::DECAPSULATION_KEY_BYTES - kem::EMBEDDED_ENCAPSULATION_KEY_OFFSET },
    >(public);
    key
}

#[cfg(test)]
mod tests;
