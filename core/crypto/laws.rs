//! Universal laws for pure error conversions, small-order filtering, and secret/public key carriers.

use core::mem::ManuallyDrop;

use bittensor_crypto::bip39::MnemonicError;
use bittensor_crypto::curve25519::ristretto::RistrettoDecodeError;
use bittensor_crypto::curve25519::scalar::{self as curve25519_scalar, CanonicalScalar};
use bittensor_crypto::ed25519::{self, Seed};
use bittensor_crypto::falcon::{
    SECRET_KEY_BYTES_512, SECRET_KEY_BYTES_1024, SecretKey512, SecretKey1024,
};
use bittensor_crypto::merlin::LengthError;
use bittensor_crypto::mldsa::ml44;
use bittensor_crypto::mldsa::{self, SigningKey, VerifyingKey};
use bittensor_crypto::p384;
use bittensor_crypto::secp256k1::ecdsa;
use bittensor_crypto::secp256k1::group::CompressedDecodeError;
use bittensor_crypto::secp256k1::{self, PrivateKey};
use bittensor_crypto::slhdsa;
use bittensor_crypto::sr25519::{self, Keypair};
use bittensor_crypto::suri::{HardPathError, PathError, SeedUriError, UriError};
use bittensor_crypto::wipe::SecretBytes;

/// Error `From` impls across `sr25519`, `suri`, and `secp256k1::ecdsa` preserve their inner error.
pub fn error_from_impls_preserve_inner(
    length_err: LengthError,
    ristretto_err: RistrettoDecodeError,
    mnemonic_err: MnemonicError,
    path_err: PathError,
    hard_path_err: HardPathError,
    uri_err: UriError,
    compressed_err: CompressedDecodeError,
) {
    assert_eq!(sr25519::SignError::from(length_err), sr25519::SignError::TooLong(length_err));
    assert_eq!(
        sr25519::VerifyError::from(ristretto_err),
        sr25519::VerifyError::InvalidPublicKey(ristretto_err)
    );
    assert_eq!(sr25519::VerifyError::from(length_err), sr25519::VerifyError::TooLong(length_err));
    assert_eq!(UriError::from(mnemonic_err), UriError::InvalidMnemonic(mnemonic_err));
    assert_eq!(UriError::from(path_err), UriError::InvalidPath(path_err));
    assert_eq!(SeedUriError::from(hard_path_err), SeedUriError::InvalidPath(hard_path_err));
    assert_eq!(SeedUriError::from(uri_err), SeedUriError::InvalidRoot(uri_err));
    assert_eq!(
        ecdsa::VerifyError::from(compressed_err),
        ecdsa::VerifyError::InvalidPublicKey(compressed_err)
    );
}

/// `ed25519::is_small_order_encoding` ignores the top sign bit and partitions identity vs non-torsion bytes.
pub fn ed25519_small_order_encoding_ignores_sign_bit(bytes: [u8; ed25519::PUBLIC_KEY_BYTES]) {
    let mut flipped = bytes;
    let [.., last] = &mut flipped;
    *last ^= 0x80;
    assert_eq!(
        ed25519::is_small_order_encoding(&bytes),
        ed25519::is_small_order_encoding(&flipped)
    );
    assert!(ed25519::is_small_order_encoding(&[0_u8; ed25519::PUBLIC_KEY_BYTES]));
    assert!(!ed25519::is_small_order_encoding(&[1_u8; ed25519::PUBLIC_KEY_BYTES]));
}

/// `mldsa::VerifyingKey::fill` and `as_bytes` round-trip every public key encoding.
pub fn mldsa_verifying_key_fill_round_trips(bytes: [u8; mldsa::PUBLIC_KEY_BYTES]) {
    let mut key = VerifyingKey::ZERO;
    key.fill(&bytes);
    assert_eq!(*key.as_bytes(), bytes);
}

/// `mldsa::ml44::VerifyingKey::fill` and `as_bytes` round-trip every public key encoding.
pub fn mldsa44_verifying_key_fill_round_trips(bytes: [u8; ml44::PUBLIC_KEY_BYTES]) {
    let mut key = ml44::VerifyingKey::ZERO;
    key.fill(&bytes);
    assert_eq!(*key.as_bytes(), bytes);
}

/// `slhdsa::VerifyingKey` and `SigningKey` carriers round-trip all bytes cleanly.
pub fn slhdsa_keys_round_trip(
    public_bytes: [u8; slhdsa::PUBLIC_KEY_BYTES],
    secret_bytes: [u8; slhdsa::SECRET_KEY_BYTES],
    secret_key: &mut slhdsa::SigningKey,
) {
    let mut public_key = slhdsa::VerifyingKey::ZERO;
    public_key.fill(&public_bytes);
    assert_eq!(*public_key.as_bytes(), public_bytes);
    assert_eq!(slhdsa::VerifyingKey::from_bytes(&public_bytes), public_key);
    secret_key.fill(&secret_bytes);
    assert_eq!(*secret_key.expose_secret(), secret_bytes);
    assert_eq!(secret_key.verifying_key().as_bytes(), &secret_bytes[32..]);
}

/// `ed25519::Seed::fill`, `assign`, and `expose_secret` copy seed bytes faithfully in place.
pub fn ed25519_seed_fill_and_assign_round_trip(
    seed: &mut Seed,
    copy: &mut Seed,
    bytes: [u8; ed25519::SEED_BYTES],
) {
    seed.fill(&bytes);
    assert_eq!(*seed.expose_secret(), bytes);
    copy.assign(seed);
    assert_eq!(*copy.expose_secret(), bytes);
}

/// `sr25519::Keypair::assign`, `expose_secret`, and `public_key` stay consistent across parts.
pub fn sr25519_keypair_assign_and_public_key_match_parts(
    source: &Keypair,
    target: &mut Keypair,
) {
    target.assign(source);
    let [_, _, source_public] = *source.expose_secret();
    assert_eq!(target.expose_secret(), source.expose_secret());
    assert_eq!(target.public_key().bytes, source_public);
    assert_eq!(target.public_key(), source.public_key());
}

/// `secp256k1::PrivateKey::fill` and `expose_secret` round-trip every 32-byte key buffer.
pub fn secp256k1_private_key_fill_round_trips(
    key: &mut PrivateKey,
    bytes: [u8; secp256k1::PRIVATE_KEY_BYTES],
) {
    key.fill(&bytes);
    assert_eq!(*key.expose_secret(), bytes);
}

/// `p384::PrivateKey::fill` and `expose_secret` round-trip every 48-byte key buffer.
pub fn p384_private_key_fill_round_trips(
    key: &mut p384::PrivateKey,
    bytes: [u8; p384::PRIVATE_KEY_BYTES],
) {
    key.fill(&bytes);
    assert_eq!(*key.expose_secret(), bytes);
}

/// `falcon::SecretKey512` and `SecretKey1024` `fill` and `expose_secret` round-trip all bytes.
pub fn falcon_secret_keys_fill_round_trip(
    key_512: &mut SecretKey512,
    bytes_512: [u8; SECRET_KEY_BYTES_512],
    key_1024: &mut SecretKey1024,
    bytes_1024: [u8; SECRET_KEY_BYTES_1024],
) {
    key_512.fill(&bytes_512);
    assert_eq!(*key_512.expose_secret(), bytes_512);
    key_1024.fill(&bytes_1024);
    assert_eq!(*key_1024.expose_secret(), bytes_1024);
}

/// Static zero `SecretBytes` carrier so laws observe `expose_secret` without invoking `Drop`.
static ZERO_SECRET_BYTES: SecretBytes<32> = SecretBytes::ZERO;

/// Static zero `CanonicalScalar` so laws observe `expose_secret` without invoking `Drop`.
static ZERO_CANONICAL_SCALAR: CanonicalScalar = CanonicalScalar::ZERO;

/// Static zero `SigningKey` so laws observe `expose_secret` without invoking `Drop`.
static ZERO_SIGNING_KEY: SigningKey = SigningKey::ZERO;

/// Static zero ML-DSA-44 `SigningKey` so laws observe `expose_secret` without invoking `Drop`.
static ZERO_ML44_SIGNING_KEY: ml44::SigningKey = ml44::SigningKey::ZERO;

/// Static zero SLH-DSA `SigningKey` so laws observe `expose_secret` without invoking `Drop`.
static ZERO_SLH_SIGNING_KEY: slhdsa::SigningKey = slhdsa::SigningKey::ZERO;

/// Static zero P-384 `PrivateKey` so laws observe `expose_secret` without invoking `Drop`.
static ZERO_P384_PRIVATE_KEY: p384::PrivateKey = p384::PrivateKey::ZERO;

/// Zero and constructed constants of `SecretBytes`, `CanonicalScalar`, and `SigningKey` expose exact bytes.
pub fn zero_secret_constants_expose_all_zero_bytes(bytes: [u8; 4]) {
    assert_eq!(*ZERO_SECRET_BYTES.expose_secret(), [0_u8; 32]);
    let constructed = ManuallyDrop::new(SecretBytes::new(bytes));
    assert_eq!(*constructed.expose_secret(), bytes);
    assert_eq!(*ZERO_CANONICAL_SCALAR.expose_secret(), [0_u8; curve25519_scalar::ENCODED_BYTES]);
    assert_eq!(*ZERO_SIGNING_KEY.expose_secret(), [0_u8; mldsa::SECRET_KEY_BYTES]);
    assert_eq!(*ZERO_ML44_SIGNING_KEY.expose_secret(), [0_u8; ml44::SECRET_KEY_BYTES]);
    assert_eq!(*ZERO_SLH_SIGNING_KEY.expose_secret(), [0_u8; slhdsa::SECRET_KEY_BYTES]);
    assert_eq!(*ZERO_P384_PRIVATE_KEY.expose_secret(), [0_u8; p384::PRIVATE_KEY_BYTES]);
}
