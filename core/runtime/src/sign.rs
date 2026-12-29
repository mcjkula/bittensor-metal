//! Signing a transaction with a secret key the caller lends, and checking a signature made
//! elsewhere against the account that signs.
//!
//! Spec: `sp_runtime::MultiSignature::verify` and `sp_io::crypto` for each scheme.

use core::error::Error;
use core::fmt;

use bittensor_crypto::ed25519::{self, Seed};
use bittensor_crypto::secp256k1::ecdsa::{self, RecoverError};
use bittensor_crypto::secp256k1::scalar::{self, Scalar};
use bittensor_crypto::secp256k1::{self, PrivateKey};
use bittensor_crypto::sr25519::{self, Keypair, SignInput};
use bittensor_crypto::wipe::{self, SecretBytes};
use bittensor_crypto::{hash, ss58};
use bittensor_metadata::decode::open::{Metadata, MetadataView};
use bittensor_metadata::value::{WalkError, walk};
use zeroize::Zeroizing;

use crate::encoding::{self, TagError};
use crate::extrinsic::{self, SigningScheme};
use crate::message::{self, Payload, SignedExtensions, SignedExtensionsError};
use crate::signed::{self, Lengths, MultiSignature, Signer, WriteError};

/// The recovery ids Ethereum offsets by 27, which `sp_io` accepts beside the bare ones.
const RECOVERY_ID_OFFSET: u8 = 27;

/// Reasons a transaction is not signed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError<E> {
    /// The metadata gives no tag for an account address.
    InvalidAddressTag(TagError),
    /// The call is not a value of the metadata's call type.
    InvalidCall(WalkError),
    /// The metadata gives no tag for the signature's scheme.
    InvalidSignatureTag(TagError),
    /// The extension or implicit values do not fit the metadata.
    InvalidSignedExtensions(SignedExtensionsError),
    /// The output is shorter than the extrinsic.
    OutputTooSmall {
        /// Bytes of the extrinsic.
        required: usize,
    },
    /// The key makes no signature.
    Sign(E),
    /// The payload's or the extrinsic's length overflows, or exceeds `u32::MAX`.
    TooLarge,
}

impl<E> From<WalkError> for SignError<E> {
    // laws: unverified -- wraps foreign bittensor_metadata error with generic parameter
    fn from(source: WalkError) -> Self {
        Self::InvalidCall(source)
    }
}

impl<E> From<SignedExtensionsError> for SignError<E> {
    // laws: unverified -- wraps extension error with foreign types and generic parameter
    fn from(source: SignedExtensionsError) -> Self {
        Self::InvalidSignedExtensions(source)
    }
}

impl<E> fmt::Display for SignError<E> {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidAddressTag(_) => {
                f.write_str("metadata gives no tag for an account address")
            }
            Self::InvalidCall(_) => {
                f.write_str("transaction call does not match the metadata call type")
            }
            Self::InvalidSignatureTag(_) => {
                f.write_str("metadata gives no tag for the signature scheme")
            }
            Self::InvalidSignedExtensions(_) => {
                f.write_str("transaction signed extensions do not fit the metadata")
            }
            Self::OutputTooSmall { required } => {
                write!(f, "signed extrinsic output buffer requires {required} bytes")
            }
            Self::Sign(_) => f.write_str("signing key failed to produce a signature"),
            Self::TooLarge => f.write_str("signed extrinsic length exceeds the encodable bound"),
        }
    }
}

impl<E: Error + 'static> Error for SignError<E> {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidAddressTag(source) | Self::InvalidSignatureTag(source) => Some(source),
            Self::InvalidCall(source) => Some(source),
            Self::InvalidSignedExtensions(source) => Some(source),
            Self::Sign(source) => Some(source),
            Self::OutputTooSmall { required: _ } | Self::TooLarge => None,
        }
    }
}

/// Reasons a signature is not judged against an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyError {
    /// The ECDSA signature recovers no public key.
    InvalidEcdsaSignature(RecoverError),
    /// The Ed25519 signature or public key is not well formed.
    InvalidEd25519Signature(ed25519::VerifyError),
    /// r or s of the ECDSA signature is not below the group order.
    InvalidScalar(scalar::DecodeError),
    /// The sr25519 signature or public key is not well formed.
    InvalidSr25519Signature(sr25519::VerifyError),
}

impl From<RecoverError> for VerifyError {
    // laws: unverified -- wraps foreign bittensor_crypto verification error type
    fn from(source: RecoverError) -> Self {
        Self::InvalidEcdsaSignature(source)
    }
}

impl From<ed25519::VerifyError> for VerifyError {
    // laws: unverified -- wraps foreign bittensor_crypto verification error type
    fn from(source: ed25519::VerifyError) -> Self {
        Self::InvalidEd25519Signature(source)
    }
}

impl From<scalar::DecodeError> for VerifyError {
    // laws: unverified -- wraps foreign bittensor_crypto verification error type
    fn from(source: scalar::DecodeError) -> Self {
        Self::InvalidScalar(source)
    }
}

impl From<sr25519::VerifyError> for VerifyError {
    // laws: unverified -- wraps foreign bittensor_crypto verification error type
    fn from(source: sr25519::VerifyError) -> Self {
        Self::InvalidSr25519Signature(source)
    }
}

impl fmt::Display for VerifyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidEcdsaSignature(_) => "ECDSA signature recovers no public key",
            Self::InvalidEd25519Signature(_) => "Ed25519 signature or public key is invalid",
            Self::InvalidScalar(_) => "ECDSA signature scalar is not canonical",
            Self::InvalidSr25519Signature(_) => "sr25519 signature or public key is invalid",
        })
    }
}

impl Error for VerifyError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidEcdsaSignature(source) => Some(source),
            Self::InvalidEd25519Signature(source) => Some(source),
            Self::InvalidScalar(source) => Some(source),
            Self::InvalidSr25519Signature(source) => Some(source),
        }
    }
}

// laws: unverified -- validates payload against foreign metadata and signs via bittensor_crypto
/// Signs the transaction `payload` with `seed`, and writes the signed extrinsic to `output`.
///
/// The account is the seed's public key. Returns the extrinsic's length.
pub fn ed25519(
    metadata: &Metadata<'_>,
    payload: &Payload<'_>,
    seed: &Seed,
    output: &mut [u8],
) -> Result<usize, SignError<ed25519::SignError>> {
    ed25519_in_view(&metadata.view(), payload, seed, output)
}

// laws: unverified -- validates payload against foreign metadata and signs via bittensor_crypto
/// Signs the transaction `payload` with `seed` using a borrowed [`MetadataView`].
pub fn ed25519_in_view(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    seed: &Seed,
    output: &mut [u8],
) -> Result<usize, SignError<ed25519::SignError>> {
    ed25519_in_view_with(metadata, payload, seed, output.len(), |required| {
        output.get_mut(..required)
    })
}

// laws: unverified -- signs validated payload into generic buffer acquisition callback
/// Signs `payload` with `seed` using a borrowed [`MetadataView`] into a lazily acquired output.
///
/// Calls `acquire` only after validation, capacity check against `output_len`, and signing
/// succeed.
pub fn ed25519_in_view_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    seed: &Seed,
    output_len: usize,
    acquire: F,
) -> Result<usize, SignError<ed25519::SignError>> {
    transaction_with(
        metadata,
        payload,
        SigningScheme::Ed25519,
        |bytes: &[u8; ed25519::SIGNATURE_BYTES]| MultiSignature::Ed25519(bytes),
        |message, account, signature| ed25519_message(seed, message, account, signature),
        output_len,
        acquire,
    )
}

// laws: unverified -- validates payload against foreign metadata and signs via bittensor_crypto
/// Signs the transaction `payload` with `keypair`, and writes the signed extrinsic to `output`.
///
/// The signing context is `substrate`, the witness is drawn with `entropy`, and the account is
/// the keypair's public key. The keypair is read as it is, unvalidated. Returns the extrinsic's
/// length.
pub fn sr25519(
    metadata: &Metadata<'_>,
    payload: &Payload<'_>,
    keypair: &Keypair,
    entropy: &[u8; sr25519::ENTROPY_BYTES],
    output: &mut [u8],
) -> Result<usize, SignError<sr25519::SignError>> {
    sr25519_in_view(&metadata.view(), payload, keypair, entropy, output)
}

// laws: unverified -- validates payload against foreign metadata and signs via bittensor_crypto
/// Signs the transaction `payload` with `keypair` using a borrowed [`MetadataView`].
pub fn sr25519_in_view(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    keypair: &Keypair,
    entropy: &[u8; sr25519::ENTROPY_BYTES],
    output: &mut [u8],
) -> Result<usize, SignError<sr25519::SignError>> {
    sr25519_in_view_with(metadata, payload, keypair, entropy, output.len(), |required| {
        output.get_mut(..required)
    })
}

// laws: unverified -- signs validated payload into generic buffer acquisition callback
/// Signs `payload` with `keypair` using a borrowed [`MetadataView`] into a lazily acquired output.
///
/// Calls `acquire` only after validation, capacity check against `output_len`, and signing
/// succeed.
pub fn sr25519_in_view_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    keypair: &Keypair,
    entropy: &[u8; sr25519::ENTROPY_BYTES],
    output_len: usize,
    acquire: F,
) -> Result<usize, SignError<sr25519::SignError>> {
    transaction_with(
        metadata,
        payload,
        SigningScheme::Sr25519,
        |bytes: &[u8; sr25519::SIGNATURE_BYTES]| MultiSignature::Sr25519(bytes),
        |message, account, signature| {
            sr25519_message(keypair, entropy, message, account, signature)
        },
        output_len,
        acquire,
    )
}

// laws: unverified -- validates payload against foreign metadata and signs via bittensor_crypto
/// Signs the transaction `payload` with `private_key`, and writes the signed extrinsic to
/// `output`.
///
/// The signed hash is the BLAKE2b-256 of the signing message, and the account the BLAKE2b-256 of
/// the compressed public key. Returns the extrinsic's length.
pub fn ecdsa(
    metadata: &Metadata<'_>,
    payload: &Payload<'_>,
    private_key: &PrivateKey,
    output: &mut [u8],
) -> Result<usize, SignError<ecdsa::SignError>> {
    ecdsa_in_view(&metadata.view(), payload, private_key, output)
}

// laws: unverified -- validates payload against foreign metadata and signs via bittensor_crypto
/// Signs the transaction `payload` with `private_key` using a borrowed [`MetadataView`].
pub fn ecdsa_in_view(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    private_key: &PrivateKey,
    output: &mut [u8],
) -> Result<usize, SignError<ecdsa::SignError>> {
    ecdsa_in_view_with(metadata, payload, private_key, output.len(), |required| {
        output.get_mut(..required)
    })
}

// laws: unverified -- signs validated payload into generic buffer acquisition callback
/// Signs `payload` with `private_key` using a borrowed [`MetadataView`] into a lazily acquired
/// output.
///
/// Calls `acquire` only after validation, capacity check against `output_len`, and signing
/// succeed.
pub fn ecdsa_in_view_with<'output, F: FnOnce(usize) -> Option<&'output mut [u8]>>(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    private_key: &PrivateKey,
    output_len: usize,
    acquire: F,
) -> Result<usize, SignError<ecdsa::SignError>> {
    transaction_with(
        metadata,
        payload,
        SigningScheme::Ecdsa,
        |bytes: &[u8; ecdsa::SIGNATURE_BYTES]| MultiSignature::Ecdsa(bytes),
        |message, account, signature| ecdsa_message(private_key, message, account, signature),
        output_len,
        acquire,
    )
}

// laws: unverified -- signs message bytes through foreign bittensor_crypto key type
/// Writes the account and signature of an Ed25519 signing message.
pub fn ed25519_message(
    seed: &Seed,
    message: &[u8],
    account: &mut [u8; ss58::ACCOUNT_ID_BYTES],
    signature: &mut [u8; ed25519::SIGNATURE_BYTES],
) -> Result<(), ed25519::SignError> {
    let mut signed = seed.sign_with_public_key(message)?;
    *account = signed.public_key.bytes;
    *signature = signed.signature.bytes;
    wipe::bytes(&mut signed.signature.bytes);
    Ok(())
}

// laws: unverified -- signs message bytes through foreign bittensor_crypto key type
/// Writes the account and signature of an sr25519 signing message in the Substrate context.
pub fn sr25519_message(
    keypair: &Keypair,
    entropy: &[u8; sr25519::ENTROPY_BYTES],
    message: &[u8],
    account: &mut [u8; ss58::ACCOUNT_ID_BYTES],
    signature: &mut [u8; sr25519::SIGNATURE_BYTES],
) -> Result<(), sr25519::SignError> {
    keypair.sign(&SignInput { context: extrinsic::SUBSTRATE, message }, entropy, signature)?;
    *account = keypair.public_key().bytes;
    Ok(())
}

// laws: unverified -- signs message bytes through foreign bittensor_crypto key type
/// Writes the account and recoverable ECDSA signature of a signing message.
pub fn ecdsa_message(
    private_key: &PrivateKey,
    message: &[u8],
    account: &mut [u8; ss58::ACCOUNT_ID_BYTES],
    signature: &mut [u8; ecdsa::SIGNATURE_BYTES],
) -> Result<(), ecdsa::SignError> {
    let mut message_hash = Zeroizing::new(SecretBytes::<{ hash::BLAKE2_256_BYTES }>::ZERO);
    hash::blake2_256(message, message_hash.expose_secret_mut());
    let mut signed = secp256k1::sign_with_public_key(private_key, message_hash.expose_secret())?;
    hash::blake2_256(&signed.public_key, account);
    *signature = signed.signature.encode();
    wipe::bytes(&mut signed.public_key);
    Ok(())
}

// laws: unverified -- verifies signature bytes through foreign bittensor_crypto primitive
/// Returns whether `signature` signs `message` for `account_id`.
///
/// The account is the public key for Ed25519 and sr25519, and for ECDSA the account of the
/// recovered key, whose recovery id may be offset by 27.
pub fn verify_constructed_signature(
    account_id: &[u8; ss58::ACCOUNT_ID_BYTES],
    signature: MultiSignature<'_>,
    message: &[u8],
) -> Result<bool, VerifyError> {
    match signature {
        MultiSignature::Ed25519(bytes) => verify_ed25519(account_id, bytes, message),
        MultiSignature::Sr25519(bytes) => verify_sr25519(account_id, bytes, message),
        MultiSignature::Ecdsa(bytes) => verify_ecdsa(account_id, bytes, message),
    }
}

// laws: unverified -- verifies signature bytes through foreign bittensor_crypto primitive
/// Returns whether the Ed25519 `signature` signs `message` for `account_id`, its public key.
pub fn verify_ed25519(
    account_id: &[u8; ss58::ACCOUNT_ID_BYTES],
    signature: &[u8; ed25519::SIGNATURE_BYTES],
    message: &[u8],
) -> Result<bool, VerifyError> {
    Ok(ed25519::verify(
        &ed25519::Signature { bytes: *signature },
        &ed25519::PublicKey { bytes: *account_id },
        message,
    )?)
}

// laws: unverified -- verifies signature bytes through foreign bittensor_crypto primitive
/// Returns whether the sr25519 `signature` signs `message` in the Substrate context for
/// `account_id`, its public key.
pub fn verify_sr25519(
    account_id: &[u8; ss58::ACCOUNT_ID_BYTES],
    signature: &[u8; sr25519::SIGNATURE_BYTES],
    message: &[u8],
) -> Result<bool, VerifyError> {
    Ok(sr25519::verify(
        &sr25519::Signature { bytes: *signature },
        &sr25519::PublicKey { bytes: *account_id },
        &SignInput { context: extrinsic::SUBSTRATE, message },
    )?)
}

// laws: unverified -- verifies signature bytes through foreign bittensor_crypto primitive
/// Returns whether the ECDSA `signature` of `message` recovers the key of `account_id`, whose
/// recovery id may be offset by 27.
pub fn verify_ecdsa(
    account_id: &[u8; ss58::ACCOUNT_ID_BYTES],
    signature: &[u8; ecdsa::SIGNATURE_BYTES],
    message: &[u8],
) -> Result<bool, VerifyError> {
    let mut r_bytes = [0_u8; scalar::ENCODED_BYTES];
    let mut s_bytes = [0_u8; scalar::ENCODED_BYTES];
    // reason: the signature is r, then s, then the recovery id.
    for (slot, byte) in r_bytes.iter_mut().chain(&mut s_bytes).zip(signature) {
        *slot = *byte;
    }
    let [.., recovery_byte] = *signature;
    let r_scalar = Scalar::decode(&r_bytes)?;
    let s_scalar = Scalar::decode(&s_bytes)?;
    let mut message_hash = Zeroizing::new(SecretBytes::<{ hash::BLAKE2_256_BYTES }>::ZERO);
    hash::blake2_256(message, message_hash.expose_secret_mut());
    let recovery_id = if recovery_byte >= RECOVERY_ID_OFFSET {
        recovery_byte.wrapping_sub(RECOVERY_ID_OFFSET)
    } else {
        recovery_byte
    };
    let public_key = Zeroizing::new(ecdsa::recover(
        message_hash.expose_secret(),
        &r_scalar,
        &s_scalar,
        recovery_id,
    )?);
    let compressed = Zeroizing::new(SecretBytes::new(public_key.to_compressed()));
    let mut recovered = Zeroizing::new(SecretBytes::<{ ss58::ACCOUNT_ID_BYTES }>::ZERO);
    hash::blake2_256(compressed.expose_secret(), recovered.expose_secret_mut());
    Ok(recovered.expose_secret() == account_id)
}

/// Signs `payload` with the signature that `sign` writes for the signing message, of `scheme`,
/// and writes the signed extrinsic into the buffer `acquire` returns after signing succeeds.
fn transaction_with<
    'output,
    const N: usize,
    E,
    F: FnOnce(&[u8], &mut [u8; ss58::ACCOUNT_ID_BYTES], &mut [u8; N]) -> Result<(), E>,
    A: FnOnce(usize) -> Option<&'output mut [u8]>,
>(
    metadata: &MetadataView<'_, '_>,
    payload: &Payload<'_>,
    scheme: SigningScheme,
    multi_signature: fn(&[u8; N]) -> MultiSignature<'_>,
    sign: F,
    output_len: usize,
    acquire: A,
) -> Result<usize, SignError<E>> {
    let signed = SignedExtensions::validate_in_view(metadata, payload.extension, payload.implicit)?;
    walk::validate(metadata, metadata.call_ty(), payload.call)?;
    let validated = signed.payload(payload.call);
    let address_tag =
        encoding::address_tag_in_view(metadata).map_err(SignError::InvalidAddressTag)?;
    let signature_tag = encoding::signature_tag_in_view(metadata, scheme)
        .map_err(SignError::InvalidSignatureTag)?;
    let lengths = Lengths::signed(scheme, validated.extension.len(), validated.call.len())
        .ok_or(SignError::TooLarge)?;
    if output_len < lengths.output() {
        return Err(SignError::OutputTooSmall { required: lengths.output() });
    }
    let mut message = Zeroizing::new(SecretBytes::<{ extrinsic::MAX_SIGNING_MESSAGE_BYTES }>::ZERO);
    let signed_message = message::write_transaction_fixed(&validated, message.expose_secret_mut())
        .ok_or(SignError::TooLarge)?;
    let mut account_id = Zeroizing::new(SecretBytes::<{ ss58::ACCOUNT_ID_BYTES }>::ZERO);
    let mut signature = Zeroizing::new(SecretBytes::<N>::ZERO);
    sign(signed_message, account_id.expose_secret_mut(), signature.expose_secret_mut())
        .map_err(SignError::Sign)?;
    let Some(output) = acquire(lengths.output()) else {
        return Err(SignError::OutputTooSmall { required: lengths.output() });
    };
    let signer = Signer {
        address_tag,
        account_id: account_id.expose_secret(),
        signature_tag,
        signature: multi_signature(signature.expose_secret()),
    };
    signed::write(lengths, &signer, validated.extension, validated.call, output)
        .map_err(|WriteError::OutputTooSmall { required }| SignError::OutputTooSmall { required })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex32(text: &str) -> [u8; 32] {
        let mut bytes = [0_u8; 32];
        let (pairs, _) = text.as_bytes().as_chunks::<2>();
        // reason: the hex text holds the 32 pairs.
        for (slot, pair) in bytes.iter_mut().zip(pairs) {
            *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        bytes
    }

    #[test]
    fn ecdsa_recovery_byte_follows_sp_io_normalization() {
        let message = b"Bittensor Metal runtime recovery normalization";
        let accounts = [
            "87445d506d21c91618341ea68d933894fc133023cd8c6b430bb83ac2406e6ec3",
            "6964c835bbeeb5d7c4a1ff481bdf8eb694c84f2586576ed2a755c494e815967f",
            "98993262e2f0fcb8f365b1f20ccb99f9b2545cb21595c816dfb1c52d4705953f",
            "1ca99f85af4f2fa791e40afe9cae16ae2a949bef8f59290c4c31c57eaa8adafd",
        ];
        let mut signature = [0_u8; ecdsa::SIGNATURE_BYTES];
        signature[31] = 2;
        signature[63] = 1;
        for (recovery_id, encoded) in (0_u8..).zip(accounts) {
            let mut account = hex32(encoded);
            for byte in [recovery_id, recovery_id + 27] {
                signature[64] = byte;
                let multi = MultiSignature::Ecdsa(&signature);
                assert_eq!(verify_constructed_signature(&account, multi, message), Ok(true));
                account[0] ^= 1;
                assert_eq!(verify_constructed_signature(&account, multi, message), Ok(false));
                account[0] ^= 1;
            }
        }
        let account = [0_u8; 32];
        for byte in [4, 26, 31, 255] {
            signature[64] = byte;
            assert_eq!(
                verify_constructed_signature(&account, MultiSignature::Ecdsa(&signature), message),
                Err(VerifyError::InvalidEcdsaSignature(RecoverError::InvalidSignature))
            );
        }
    }

    #[test]
    fn verification_reports_each_malformed_signature() {
        let account = [0_u8; 32];
        let mut ecdsa_signature = [0xFF_u8; ecdsa::SIGNATURE_BYTES];
        assert_eq!(
            verify_constructed_signature(&account, MultiSignature::Ecdsa(&ecdsa_signature), b""),
            Err(VerifyError::InvalidScalar(scalar::DecodeError::NonCanonical))
        );
        ecdsa_signature[..32].fill(0);
        ecdsa_signature[31] = 1;
        assert_eq!(
            verify_constructed_signature(&account, MultiSignature::Ecdsa(&ecdsa_signature), b""),
            Err(VerifyError::InvalidScalar(scalar::DecodeError::NonCanonical))
        );
        let ed25519_signature = [0xFF_u8; ed25519::SIGNATURE_BYTES];
        assert_eq!(
            verify_constructed_signature(
                &account,
                MultiSignature::Ed25519(&ed25519_signature),
                b""
            ),
            Err(VerifyError::InvalidEd25519Signature(ed25519::VerifyError::NonCanonical))
        );
        let sr25519_signature = [0_u8; sr25519::SIGNATURE_BYTES];
        assert_eq!(
            verify_constructed_signature(
                &account,
                MultiSignature::Sr25519(&sr25519_signature),
                b""
            ),
            Err(VerifyError::InvalidSr25519Signature(sr25519::VerifyError::MissingMarker))
        );
    }
}
