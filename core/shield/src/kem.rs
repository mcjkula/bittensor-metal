//! ML-KEM-768 of FIPS 203: key generation, encapsulation, decapsulation and key validation.
//!
//! Each operation works in a scratch space of the caller, and wipes it before it returns.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash::keccak::{Sha3_256, Sha3_512, Shake256};
use bittensor_crypto::wipe::{self, SecretBytes};
use bittensor_timing::{Choice, DataIndependentTiming};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::array;
use crate::kem::pke::{DecryptionKey, EncryptionKey};
use crate::kem::vector::PolyVector;

mod field;
mod pke;
mod poly;
mod vector;

/// Bytes of an encoded encapsulation key.
pub const ENCAPSULATION_KEY_BYTES: usize = pke::ENCRYPTION_KEY_BYTES;

/// Bytes of an encoded decapsulation key: the decryption key, the encapsulation key, the hash of
/// the encapsulation key and the implicit-rejection seed.
pub const DECAPSULATION_KEY_BYTES: usize =
    pke::DECRYPTION_KEY_BYTES + ENCAPSULATION_KEY_BYTES + HASH_BYTES + SHARED_SECRET_BYTES;

/// Offset of the encapsulation key inside an encoded decapsulation key.
pub const EMBEDDED_ENCAPSULATION_KEY_OFFSET: usize = pke::DECRYPTION_KEY_BYTES;

/// Bytes of a ciphertext.
pub const CIPHERTEXT_BYTES: usize = pke::CIPHERTEXT_BYTES;

/// Bytes of a shared secret.
pub const SHARED_SECRET_BYTES: usize = 32;

/// Bytes of a seed: the key seed `d`, the rejection seed `z` and the encapsulation seed `m` of
/// FIPS 203.
pub const SEED_BYTES: usize = poly::SEED_BYTES;

/// Bytes of the hash of an encapsulation key.
const HASH_BYTES: usize = 32;

/// Bytes of the hash that derives the shared secret and the encryption randomness.
const DERIVED_BYTES: usize = SHARED_SECRET_BYTES + SEED_BYTES;

/// Bytes of one word in [`select_shared_secret`].
const SELECT_WORD_BYTES: usize = size_of::<u32>();

/// Bytes of an encoded decapsulation key after its decryption key.
const PUBLIC_PART_BYTES: usize = DECAPSULATION_KEY_BYTES - pke::DECRYPTION_KEY_BYTES;

/// Bytes of an encoded decapsulation key after its encapsulation key.
const TRAILER_BYTES: usize = HASH_BYTES + SHARED_SECRET_BYTES;

/// Words of stack below [`DecapsulationKey::generate`]'s frame that its matrix expansion and
/// noise sampling reach on the Cortex-M33, which [`bittensor_timing::wipe_stack`] clears after the key is
/// written.
const GENERATE_STACK_WORDS: usize = 610;

/// Words of stack below [`DecapsulationKey::decapsulate`]'s frame that its streamed re-encryption
/// reaches on the Cortex-M33, which [`bittensor_timing::wipe_stack`] clears after the shared secret is
/// chosen.
const DECAPSULATE_STACK_WORDS: usize = 960;

/// Words of stack below [`encapsulate_decoded`]'s frame that its streamed encryption reaches on
/// the Cortex-M33, which [`bittensor_timing::wipe_stack`] clears after the ciphertext is written.
const ENCAPSULATE_STACK_WORDS: usize = 960;

const _: () = assert!(
    ENCAPSULATION_KEY_BYTES == 1184
        && DECAPSULATION_KEY_BYTES == 2400
        && CIPHERTEXT_BYTES == 1088
        && EMBEDDED_ENCAPSULATION_KEY_OFFSET == 1152,
    "the sizes of ML-KEM-768 in FIPS 203"
);

/// A decoded ML-KEM-768 decapsulation key.
///
/// It is secret, and is wiped on drop: the type is neither `Clone` nor `PartialEq`, and its
/// `Debug` output holds no part of it. Every bit pattern is a value, so a C caller's buffer can
/// hold one.
///
/// ```compile_fail,E0599
/// let key = bittensor_shield::kem::DecapsulationKey::EMPTY;
/// let copy = key.clone();
/// ```
///
/// ```compile_fail,E0369
/// let key = bittensor_shield::kem::DecapsulationKey::EMPTY;
/// let same = key == bittensor_shield::kem::DecapsulationKey::EMPTY;
/// ```
#[clippy::has_significant_drop]
#[repr(C)]
pub struct DecapsulationKey {
    /// The K-PKE decryption key.
    decryption_key: DecryptionKey,
    /// The K-PKE encryption key, which the encapsulation key encodes.
    encryption_key: EncryptionKey,
    /// The SHA3-256 hash of the encoded encapsulation key.
    encapsulation_key_hash: [u8; HASH_BYTES],
    /// The seed `z` of the implicit rejection.
    rejection_seed: [u8; SHARED_SECRET_BYTES],
}

/// The working memory of one ML-KEM-768 operation: the key it decodes.
///
/// Every operation of this module wipes it before it returns. It is laid out as the ML-KEM
/// part of `bt_shield_scratch_len()`, and every bit pattern is a value. It holds a
/// secret key, so it is neither `Clone` nor `PartialEq`, and its `Debug` output holds nothing.
///
/// ```compile_fail,E0599
/// let scratch = bittensor_shield::kem::Scratch::EMPTY;
/// let copy = scratch.clone();
/// ```
///
/// ```compile_fail,E0369
/// let scratch = bittensor_shield::kem::Scratch::EMPTY;
/// let same = scratch == bittensor_shield::kem::Scratch::EMPTY;
/// ```
///
/// No output of an operation can overlap one of its inputs, enforced at compile time:
///
/// ```compile_fail,E0502
/// use bittensor_shield::kem::{self, Scratch};
///
/// let mut scratch = Scratch::EMPTY;
/// let decapsulation_key = [0_u8; kem::DECAPSULATION_KEY_BYTES];
/// let mut ciphertext = [0_u8; kem::CIPHERTEXT_BYTES];
/// let shared: &mut [u8; kem::SHARED_SECRET_BYTES] =
///     (&mut ciphertext[..kem::SHARED_SECRET_BYTES]).try_into().unwrap();
/// let _ = kem::decapsulate(&decapsulation_key, &ciphertext, &mut scratch, shared);
/// ```
#[clippy::has_significant_drop]
#[repr(C)]
pub struct Scratch {
    /// The key of the operation: the whole decapsulation key, or only its encryption key and the
    /// hash of the encapsulation key.
    key: DecapsulationKey,
}

const _: () = assert!(
    size_of::<DecapsulationKey>()
        == size_of::<DecryptionKey>()
            + size_of::<EncryptionKey>()
            + HASH_BYTES
            + SHARED_SECRET_BYTES,
    "a decoded key is its fields, with no padding"
);

const _: () = assert!(
    size_of::<Scratch>() == 3168 && align_of::<Scratch>() == 2,
    "the scratch space matches the decoded decapsulation key layout"
);

/// Why an encapsulation key is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncapsulationKeyError {
    /// A coefficient of the encoded vector is not below q.
    NonCanonical,
}

impl fmt::Display for EncapsulationKeyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonCanonical => f.write_str("an encapsulation key coefficient is not below q"),
        }
    }
}

impl Error for EncapsulationKeyError {}

/// Why a decapsulation key is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecapsulationKeyError {
    /// The embedded hash is not the SHA3-256 hash of the embedded encapsulation key.
    HashMismatch,
    /// A coefficient of the decryption key is not below q.
    NonCanonical,
    /// A coefficient of the embedded encapsulation key is not below q.
    NonCanonicalEncapsulationKey,
}

impl fmt::Display for DecapsulationKeyError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::HashMismatch => "the embedded encapsulation key hash does not match the key",
            Self::NonCanonical => "a decapsulation key coefficient is not below q",
            Self::NonCanonicalEncapsulationKey => {
                "an embedded encapsulation key coefficient is not below q"
            }
        })
    }
}

impl Error for DecapsulationKeyError {}

impl DecapsulationKey {
    /// The zero key, to be written in its place.
    pub const EMPTY: Self = Self {
        decryption_key: DecryptionKey::ZERO,
        encryption_key: EncryptionKey::ZERO,
        encapsulation_key_hash: [0; HASH_BYTES],
        rejection_seed: [0; SHARED_SECRET_BYTES],
    };

    /// Writes into `shared_secret` the secret that `ciphertext` encapsulates, or the implicit
    /// rejection of FIPS 203 when re-encryption does not give `ciphertext` back. The choice
    /// between the two takes no branch.
    // reason: timing barrier kept out of line so that no secret arithmetic of the caller moves
    // past restoring the timing mode.
    // laws: unverified -- decapsulates under bittensor_timing barrier and ML-KEM-768 arithmetic
    #[inline(never)]
    pub fn decapsulate(
        &self,
        ciphertext: &[u8; CIPHERTEXT_BYTES],
        shared_secret: &mut [u8; SHARED_SECRET_BYTES],
    ) {
        let _timing_guard = DataIndependentTiming::enable();
        // The block wipes each secret where it lies, before the timing mode is restored.
        {
            let mut message = Zeroizing::new(SecretBytes::<SEED_BYTES>::ZERO);
            self.decryption_key.decrypt(ciphertext, message.expose_secret_mut());
            let mut noise = Zeroizing::new(PolyVector::ZERO);
            finish_decapsulate(
                &self.encryption_key,
                &self.encapsulation_key_hash,
                &self.rejection_seed,
                message.expose_secret(),
                ciphertext,
                &mut noise,
                shared_secret,
            );
        }
        // The squeezes of the re-encryption noise and of the rejection leave their SHAKE256
        // blocks in the dead frames of the calls.
        bittensor_timing::wipe_stack::<DECAPSULATE_STACK_WORDS>();
    }

    /// Writes into `self` the key that FIPS 203 derives from the key seed `d` and the rejection seed `z`, and its
    /// encapsulation key into `encapsulation_key`.
    // reason: timing barrier kept out of line so that no secret arithmetic of the caller moves
    // past restoring the timing mode.
    // laws: unverified -- generates ML-KEM-768 key under bittensor_timing barrier and stack wipe
    #[inline(never)]
    pub fn generate(
        &mut self,
        key_seed: &[u8; SEED_BYTES],
        rejection_seed: &[u8; SEED_BYTES],
        encapsulation_key: &mut [u8; ENCAPSULATION_KEY_BYTES],
    ) {
        let _timing_guard = DataIndependentTiming::enable();
        pke::generate(key_seed, &mut self.encryption_key, &mut self.decryption_key);
        self.rejection_seed = *rejection_seed;
        self.encryption_key.encode(encapsulation_key);
        hash_encapsulation_key(encapsulation_key, &mut self.encapsulation_key_hash);
        // The squeezes of the noise leave the last SHAKE256 block of the noise seed in the dead
        // frames of the calls.
        bittensor_timing::wipe_stack::<GENERATE_STACK_WORDS>();
    }

    /// Decapsulates `ciphertext`, reusing the now-dead `self.decryption_key` storage as the
    /// `noise` scratch for re-encryption to save 1,536 bytes of stack on Cortex-M33.
    // reason: timing barrier kept out of line so that no secret arithmetic of the caller moves
    // past restoring the timing mode.
    #[inline(never)]
    fn decapsulate_reusing_secret(
        &mut self,
        ciphertext: &[u8; CIPHERTEXT_BYTES],
        shared_secret: &mut [u8; SHARED_SECRET_BYTES],
    ) {
        let _timing_guard = DataIndependentTiming::enable();
        // The block wipes each secret where it lies, before the timing mode is restored.
        {
            let mut message = Zeroizing::new(SecretBytes::<SEED_BYTES>::ZERO);
            self.decryption_key.decrypt(ciphertext, message.expose_secret_mut());
            finish_decapsulate(
                &self.encryption_key,
                &self.encapsulation_key_hash,
                &self.rejection_seed,
                message.expose_secret(),
                ciphertext,
                self.decryption_key.secret_vector_mut(),
                shared_secret,
            );
        }
        // The squeezes of the re-encryption noise and of the rejection leave their SHAKE256
        // blocks in the dead frames of the calls.
        bittensor_timing::wipe_stack::<DECAPSULATE_STACK_WORDS>();
    }

    /// Reads the key from `bytes`: the decryption key, then the encapsulation key, then their
    /// hash, checked against the hash of the encapsulation key, then the rejection seed.
    // reason: timing barrier kept out of line so that no secret arithmetic of the caller moves
    // past restoring the timing mode.
    #[inline(never)]
    fn decode(
        &mut self,
        bytes: &[u8; DECAPSULATION_KEY_BYTES],
    ) -> Result<(), DecapsulationKeyError> {
        let timing = DataIndependentTiming::enable();
        let decoded = self.decode_in_timing(bytes);
        drop(timing);
        decoded
    }

    /// [`DecapsulationKey::decode`] for a caller that holds the timing mode.
    fn decode_in_timing(
        &mut self,
        bytes: &[u8; DECAPSULATION_KEY_BYTES],
    ) -> Result<(), DecapsulationKeyError> {
        let (secret, public) = array::split::<
            { pke::DECRYPTION_KEY_BYTES },
            PUBLIC_PART_BYTES,
            DECAPSULATION_KEY_BYTES,
        >(bytes);
        let (encapsulation_key, trailer) =
            array::split::<ENCAPSULATION_KEY_BYTES, TRAILER_BYTES, PUBLIC_PART_BYTES>(public);
        let (hash, rejection_seed) =
            array::split::<HASH_BYTES, SHARED_SECRET_BYTES, TRAILER_BYTES>(trailer);
        self.decryption_key
            .decode(secret)
            .map_err(|_noncanonical| DecapsulationKeyError::NonCanonical)?;
        let embedded = self.encryption_key.decode(encapsulation_key);
        embedded.map_err(|_noncanonical| DecapsulationKeyError::NonCanonicalEncapsulationKey)?;
        hash_encapsulation_key(encapsulation_key, &mut self.encapsulation_key_hash);
        if !bittensor_timing::eql(&self.encapsulation_key_hash, hash) {
            return Err(DecapsulationKeyError::HashMismatch);
        }
        self.rejection_seed = *rejection_seed;
        Ok(())
    }

    /// Reads into `self` only the encryption key of `encapsulation_key` and its hash, which
    /// encapsulation needs.
    fn decode_encapsulation_key(
        &mut self,
        encapsulation_key: &[u8; ENCAPSULATION_KEY_BYTES],
    ) -> Result<(), EncapsulationKeyError> {
        self.encryption_key
            .decode(encapsulation_key)
            .map_err(|_noncanonical| EncapsulationKeyError::NonCanonical)?;
        hash_encapsulation_key(encapsulation_key, &mut self.encapsulation_key_hash);
        Ok(())
    }
}

impl Zeroize for DecapsulationKey {
    // laws: unverified -- wipes ML-KEM decapsulation key through foreign zeroize crate
    fn zeroize(&mut self) {
        self.decryption_key.zeroize();
        self.encryption_key.zeroize();
        wipe::bytes(&mut self.encapsulation_key_hash);
        wipe::bytes(&mut self.rejection_seed);
    }
}

impl Drop for DecapsulationKey {
    // laws: unverified -- wipes ML-KEM decapsulation key on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for DecapsulationKey {}

impl fmt::Debug for DecapsulationKey {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecapsulationKey(<redacted>)")
    }
}

impl Scratch {
    /// Scratch space with nothing in it.
    pub const EMPTY: Self = Self { key: DecapsulationKey::EMPTY };
}

impl Zeroize for Scratch {
    // laws: unverified -- wipes ML-KEM scratch through foreign zeroize crate
    fn zeroize(&mut self) {
        self.key.zeroize();
    }
}

impl Drop for Scratch {
    // laws: unverified -- wipes ML-KEM scratch on drop via zeroize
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

/// Checks that `encapsulation_key` is a canonical encoding and returns it.
// laws: unverified -- validates 384 three-byte ML-KEM coefficient triples via slice chunks
pub fn validate_encapsulation_key(
    encapsulation_key: &[u8; ENCAPSULATION_KEY_BYTES],
) -> Result<&[u8; ENCAPSULATION_KEY_BYTES], EncapsulationKeyError> {
    let (vector_bytes, _) =
        array::split::<{ vector::ENCODED_BYTES }, SEED_BYTES, ENCAPSULATION_KEY_BYTES>(
            encapsulation_key,
        );
    if vector::is_canonical(vector_bytes) {
        Ok(encapsulation_key)
    } else {
        Err(EncapsulationKeyError::NonCanonical)
    }
}

/// Checks that `decapsulation_key` is a canonical encoding whose embedded hash matches its
/// encapsulation key, and returns it.
// laws: unverified -- validates ML-KEM decapsulation key under bittensor_timing barrier
pub fn validate_decapsulation_key(
    decapsulation_key: &[u8; DECAPSULATION_KEY_BYTES],
) -> Result<&[u8; DECAPSULATION_KEY_BYTES], DecapsulationKeyError> {
    match check_decapsulation_key(decapsulation_key) {
        None => Ok(decapsulation_key),
        Some(failure) => Err(failure),
    }
}

/// Returns the first validation failure of `bytes`, or `None` when canonical and hash-consistent.
// reason: timing barrier kept out of line so that no secret arithmetic of the caller moves past
// restoring the timing mode.
#[inline(never)]
fn check_decapsulation_key(bytes: &[u8; DECAPSULATION_KEY_BYTES]) -> Option<DecapsulationKeyError> {
    let timing = DataIndependentTiming::enable();
    let error = check_decapsulation_key_in_timing(bytes);
    drop(timing);
    error
}

/// [`check_decapsulation_key`] for a caller that holds the timing mode.
fn check_decapsulation_key_in_timing(
    bytes: &[u8; DECAPSULATION_KEY_BYTES],
) -> Option<DecapsulationKeyError> {
    let (secret, public) =
        array::split::<{ pke::DECRYPTION_KEY_BYTES }, PUBLIC_PART_BYTES, DECAPSULATION_KEY_BYTES>(
            bytes,
        );
    let (encapsulation_key, trailer) =
        array::split::<ENCAPSULATION_KEY_BYTES, TRAILER_BYTES, PUBLIC_PART_BYTES>(public);
    let (hash, _) = array::split::<HASH_BYTES, SHARED_SECRET_BYTES, TRAILER_BYTES>(trailer);
    let (public_vector, _) =
        array::split::<{ vector::ENCODED_BYTES }, SEED_BYTES, ENCAPSULATION_KEY_BYTES>(
            encapsulation_key,
        );
    if !vector::is_canonical(secret) {
        return Some(DecapsulationKeyError::NonCanonical);
    }
    if !vector::is_canonical(public_vector) {
        return Some(DecapsulationKeyError::NonCanonicalEncapsulationKey);
    }
    let mut expected_hash = [0_u8; HASH_BYTES];
    hash_encapsulation_key(encapsulation_key, &mut expected_hash);
    if !bittensor_timing::eql(&expected_hash, hash) {
        return Some(DecapsulationKeyError::HashMismatch);
    }
    None
}

/// Writes the key pair that FIPS 203 derives from the key seed `d` and the rejection seed `z` into
/// `output_encapsulation_key` and `output_decapsulation_key`, and wipes `scratch`.
// laws: unverified -- generates ML-KEM-768 key pair under bittensor_timing barrier and zeroize
pub fn keygen(
    key_seed: &[u8; SEED_BYTES],
    rejection_seed: &[u8; SEED_BYTES],
    scratch: &mut Scratch,
    output_encapsulation_key: &mut [u8; ENCAPSULATION_KEY_BYTES],
    output_decapsulation_key: &mut [u8; DECAPSULATION_KEY_BYTES],
) {
    scratch.key.generate(key_seed, rejection_seed, output_encapsulation_key);
    write_decapsulation_key(&scratch.key, output_encapsulation_key, output_decapsulation_key);
    scratch.zeroize();
}

/// Encapsulates a shared secret to `encapsulation_key` under the encapsulation seed `m`.
///
/// Writes the ciphertext into `output_ciphertext` and the secret into `output_shared_secret`, and
/// wipes `scratch`. Nothing is written on failure.
// laws: unverified -- encapsulates ML-KEM-768 shared secret under bittensor_timing barrier and zeroize
pub fn encapsulate(
    encapsulation_key: &[u8; ENCAPSULATION_KEY_BYTES],
    encapsulation_seed: &[u8; SEED_BYTES],
    scratch: &mut Scratch,
    output_ciphertext: &mut [u8; CIPHERTEXT_BYTES],
    output_shared_secret: &mut [u8; SHARED_SECRET_BYTES],
) -> Result<(), EncapsulationKeyError> {
    let encapsulated = encapsulate_in(
        encapsulation_key,
        encapsulation_seed,
        &mut scratch.key,
        output_ciphertext,
        output_shared_secret,
    );
    scratch.zeroize();
    encapsulated
}

/// Decapsulates `ciphertext` with `decapsulation_key`: writes the shared secret, or its implicit
/// rejection, into `output_shared_secret`, and wipes `scratch`. Nothing is written on failure.
// laws: unverified -- decapsulates ML-KEM-768 ciphertext under bittensor_timing barrier and zeroize
pub fn decapsulate(
    decapsulation_key: &[u8; DECAPSULATION_KEY_BYTES],
    ciphertext: &[u8; CIPHERTEXT_BYTES],
    scratch: &mut Scratch,
    output_shared_secret: &mut [u8; SHARED_SECRET_BYTES],
) -> Result<(), DecapsulationKeyError> {
    let decoded = scratch.key.decode(decapsulation_key);
    if decoded.is_ok() {
        scratch.key.decapsulate_reusing_secret(ciphertext, output_shared_secret);
    }
    scratch.zeroize();
    decoded
}

/// Decodes `encapsulation_key` into the encryption key and hash of `key`, then encapsulates,
/// reusing the unused `decryption_key` storage for the encryption noise vector.
fn encapsulate_in(
    encapsulation_key: &[u8; ENCAPSULATION_KEY_BYTES],
    encapsulation_seed: &[u8; SEED_BYTES],
    key: &mut DecapsulationKey,
    ciphertext: &mut [u8; CIPHERTEXT_BYTES],
    shared_secret: &mut [u8; SHARED_SECRET_BYTES],
) -> Result<(), EncapsulationKeyError> {
    key.decode_encapsulation_key(encapsulation_key)?;
    encapsulate_decoded(
        &key.encryption_key,
        &key.encapsulation_key_hash,
        encapsulation_seed,
        key.decryption_key.secret_vector_mut(),
        ciphertext,
        shared_secret,
    );
    Ok(())
}

/// Encapsulates under the decoded `encryption_key`, whose encoding hashes to `hash`, using
/// caller-provided `noise` storage.
// reason: timing barrier kept out of line so that no secret arithmetic of the caller moves past
// restoring the timing mode.
#[inline(never)]
fn encapsulate_decoded(
    encryption_key: &EncryptionKey,
    hash: &[u8; HASH_BYTES],
    encapsulation_seed: &[u8; SEED_BYTES],
    noise: &mut PolyVector,
    ciphertext: &mut [u8; CIPHERTEXT_BYTES],
    shared_secret: &mut [u8; SHARED_SECRET_BYTES],
) {
    let _timing_guard = DataIndependentTiming::enable();
    // The block wipes the derived secrets where they lie, before the timing mode is restored.
    {
        let mut derived = Zeroizing::new(SecretBytes::<DERIVED_BYTES>::ZERO);
        derive(encapsulation_seed, hash, derived.expose_secret_mut());
        let (key, randomness) =
            array::split::<SHARED_SECRET_BYTES, SEED_BYTES, DERIVED_BYTES>(derived.expose_secret());
        encryption_key.encrypt(encapsulation_seed, randomness, noise, ciphertext);
        *shared_secret = *key;
    }
    // The squeezes of the encryption noise leave the last SHAKE256 block of the randomness in
    // the dead frames of the calls.
    bittensor_timing::wipe_stack::<ENCAPSULATE_STACK_WORDS>();
}

/// Completes Fujisaki-Okamoto decapsulation from the decrypted `message` using caller-owned
/// `noise` storage, writing either the derived key or the implicit rejection into `shared_secret`.
fn finish_decapsulate(
    encryption_key: &EncryptionKey,
    encapsulation_key_hash: &[u8; HASH_BYTES],
    rejection_seed: &[u8; SHARED_SECRET_BYTES],
    message: &[u8; SEED_BYTES],
    ciphertext: &[u8; CIPHERTEXT_BYTES],
    noise: &mut PolyVector,
    shared_secret: &mut [u8; SHARED_SECRET_BYTES],
) {
    let mut derived = Zeroizing::new(SecretBytes::<DERIVED_BYTES>::ZERO);
    derive(message, encapsulation_key_hash, derived.expose_secret_mut());
    let (key, randomness) =
        array::split::<SHARED_SECRET_BYTES, SEED_BYTES, DERIVED_BYTES>(derived.expose_secret());
    let rejected = encryption_key.encrypt_differs(message, randomness, noise, ciphertext);
    let mut rejection = Zeroizing::new(SecretBytes::<SHARED_SECRET_BYTES>::ZERO);
    squeeze_rejection(rejection_seed, ciphertext, rejection.expose_secret_mut());
    select_shared_secret(rejection.expose_secret(), key, rejected, shared_secret);
}

/// Writes `SHA3-256(encapsulation_key)` into `output` in its own frame so the 344-byte Keccak
/// state never enlarges caller frames on Cortex-M33.
// reason: stack-frame barrier isolating the 344-byte public SHA3-256 state from
// `DecapsulationKey::generate` and callers on Cortex-M33.
#[inline(never)]
fn hash_encapsulation_key(
    encapsulation_key: &[u8; ENCAPSULATION_KEY_BYTES],
    output: &mut [u8; HASH_BYTES],
) {
    Sha3_256::hash_public(encapsulation_key, output);
}

/// Computes `SHAKE256(rejection_seed || ciphertext)` into `output` in its own frame so its
/// Keccak state never overlaps with encryption's stack frame.
// reason: isolates the 216-byte SHAKE256 state from `decapsulate_reusing_secret`'s frame on
// Cortex-M33.
#[inline(never)]
fn squeeze_rejection(
    rejection_seed: &[u8; SHARED_SECRET_BYTES],
    ciphertext: &[u8; CIPHERTEXT_BYTES],
    output: &mut [u8; SHARED_SECRET_BYTES],
) {
    let mut expander = Shake256::EMPTY;
    expander.update(rejection_seed);
    expander.update(ciphertext);
    let mut reader = Zeroizing::new(expander.reader());
    reader.squeeze(output);
}

/// Writes the encoding of `key`, whose encapsulation key encodes as `encapsulation_key`, into
/// `output`.
// reason: timing barrier kept out of line so that no secret arithmetic of the caller moves past
// restoring the timing mode.
#[inline(never)]
fn write_decapsulation_key(
    key: &DecapsulationKey,
    encapsulation_key: &[u8; ENCAPSULATION_KEY_BYTES],
    output: &mut [u8; DECAPSULATION_KEY_BYTES],
) {
    let _timing_guard = DataIndependentTiming::enable();
    if let Some((secret, public)) = output.split_first_chunk_mut::<{ pke::DECRYPTION_KEY_BYTES }>()
        && let Some((embedded, trailer)) = public.split_first_chunk_mut::<ENCAPSULATION_KEY_BYTES>()
        && let Some((hash, rejection_seed)) = trailer.split_first_chunk_mut::<HASH_BYTES>()
        && let Some(rejection_seed) = rejection_seed.as_mut_array::<SHARED_SECRET_BYTES>()
    {
        key.decryption_key.encode(secret);
        *embedded = *encapsulation_key;
        *hash = key.encapsulation_key_hash;
        *rejection_seed = key.rejection_seed;
    }
}

/// Writes SHA3-512 of `seed` and `hash` into `output`: the shared secret, then the randomness
/// of the encryption.
fn derive(seed: &[u8; SEED_BYTES], hash: &[u8; HASH_BYTES], output: &mut [u8; DERIVED_BYTES]) {
    let mut state = Sha3_512::EMPTY;
    state.update(seed);
    state.update(hash);
    state.finalize(output);
}

/// Writes `rejection` into `shared_secret` when `rejected` is 1 and `key` when it is 0.
// reason: timing barrier kept out of line so that the optimizer cannot see the choice and turn
// the select back into a branch.
#[inline(never)]
fn select_shared_secret(
    rejection: &[u8; SHARED_SECRET_BYTES],
    key: &[u8; SHARED_SECRET_BYTES],
    rejected: Choice,
    shared_secret: &mut [u8; SHARED_SECRET_BYTES],
) {
    let mask = u32::from(bittensor_timing::opaque(rejected.get())).wrapping_neg();
    let (output_words, _) = shared_secret.as_chunks_mut::<SELECT_WORD_BYTES>();
    let (rejection_words, _) = rejection.as_chunks::<SELECT_WORD_BYTES>();
    let (key_words, _) = key.as_chunks::<SELECT_WORD_BYTES>();
    // reason: all three arrays hold `SHARED_SECRET_BYTES` bytes, eight 32-bit words each.
    for ((output_word, rejection_word), key_word) in
        output_words.iter_mut().zip(rejection_words).zip(key_words)
    {
        let key_value = u32::from_le_bytes(*key_word);
        let rejection_value = u32::from_le_bytes(*rejection_word);
        *output_word = (key_value ^ (mask & (key_value ^ rejection_value))).to_le_bytes();
    }
}

#[cfg(test)]
mod tests {
    use vectors::foreign;
    use vectors::table::Row;

    use super::*;

    /// The fixed-length bytes of the hex cell `field` of `row`.
    fn bytes<const N: usize>(row: &Row, field: &str) -> [u8; N] {
        row.get(field).unwrap().parse_bytes().unwrap()
    }

    /// Returns whether every byte of `scratch` is zero. The scratch space only ever holds
    /// coefficients in [0, q), whose 12-bit encoding is zero exactly when they are.
    fn is_wiped(scratch: &Scratch) -> bool {
        let key = &scratch.key;
        let mut decryption_key = [0xFF; pke::DECRYPTION_KEY_BYTES];
        key.decryption_key.encode(&mut decryption_key);
        let mut encryption_key = [0xFF; pke::ENCRYPTION_KEY_BYTES];
        key.encryption_key.encode(&mut encryption_key);
        let trailer_is_zero = key.encapsulation_key_hash == [0; HASH_BYTES]
            && key.rejection_seed == [0; SHARED_SECRET_BYTES];
        let keys_are_zero = decryption_key == [0; pke::DECRYPTION_KEY_BYTES]
            && encryption_key == [0; pke::ENCRYPTION_KEY_BYTES];
        keys_are_zero && trailer_is_zero
    }

    #[test]
    fn every_operation_wipes_the_scratch_space() {
        for row in foreign::ML_KEM768.rows() {
            let mut scratch = Scratch::EMPTY;
            let mut encapsulation_key = [0; ENCAPSULATION_KEY_BYTES];
            let mut decapsulation_key = [0; DECAPSULATION_KEY_BYTES];
            keygen(
                &bytes(&row, "d"),
                &bytes(&row, "z"),
                &mut scratch,
                &mut encapsulation_key,
                &mut decapsulation_key,
            );
            assert!(is_wiped(&scratch));
            let mut ciphertext = [0; CIPHERTEXT_BYTES];
            let mut shared_secret = [0; SHARED_SECRET_BYTES];
            encapsulate(
                &encapsulation_key,
                &bytes(&row, "m"),
                &mut scratch,
                &mut ciphertext,
                &mut shared_secret,
            )
            .unwrap();
            assert!(is_wiped(&scratch));
            decapsulate(&decapsulation_key, &ciphertext, &mut scratch, &mut shared_secret).unwrap();
            assert!(is_wiped(&scratch));
            let rejected = bytes(&row, "implicit_rejection.ciphertext");
            decapsulate(&decapsulation_key, &rejected, &mut scratch, &mut shared_secret).unwrap();
            assert!(is_wiped(&scratch));
            assert_eq!(validate_encapsulation_key(&encapsulation_key), Ok(&encapsulation_key));
            assert_eq!(validate_decapsulation_key(&decapsulation_key), Ok(&decapsulation_key));
        }
    }

    #[test]
    fn a_failed_operation_wipes_the_scratch_space() {
        let row = foreign::ML_KEM768.rows().next().unwrap();
        let mut scratch = Scratch::EMPTY;
        let mut ciphertext = [0; CIPHERTEXT_BYTES];
        let mut shared_secret = [0; SHARED_SECRET_BYTES];
        let mut encapsulation_key = bytes::<ENCAPSULATION_KEY_BYTES>(&row, "ek");
        if let Some(last) =
            encapsulation_key.get_mut(..vector::ENCODED_BYTES).and_then(<[u8]>::last_chunk_mut::<3>)
        {
            *last = [0xFF; 3];
        }
        assert_eq!(
            encapsulate(
                &encapsulation_key,
                &[0; SEED_BYTES],
                &mut scratch,
                &mut ciphertext,
                &mut shared_secret
            ),
            Err(EncapsulationKeyError::NonCanonical)
        );
        assert!(is_wiped(&scratch));
        let valid = bytes::<DECAPSULATION_KEY_BYTES>(&row, "dk");
        for (offset, expected) in [
            (pke::DECRYPTION_KEY_BYTES - 3, DecapsulationKeyError::NonCanonical),
            (
                DECAPSULATION_KEY_BYTES - TRAILER_BYTES - SEED_BYTES - 3,
                DecapsulationKeyError::NonCanonicalEncapsulationKey,
            ),
            (DECAPSULATION_KEY_BYTES - TRAILER_BYTES, DecapsulationKeyError::HashMismatch),
        ] {
            let mut malformed = valid;
            malformed[offset..offset + 3].fill(0xFF);
            assert_eq!(
                decapsulate(&malformed, &ciphertext, &mut scratch, &mut shared_secret),
                Err(expected)
            );
            assert!(is_wiped(&scratch), "{expected:?}");
        }
    }

    #[test]
    fn the_scratch_space_has_expected_size_and_alignment() {
        assert_eq!((size_of::<Scratch>(), align_of::<Scratch>()), (3168, 2));
    }

    #[test]
    fn decapsulation_key_has_drop_and_zeroize_wipes_every_field() {
        assert!(core::mem::needs_drop::<DecapsulationKey>());
        assert!(core::mem::needs_drop::<Scratch>());
        let row = foreign::ML_KEM768.rows().next().unwrap();
        let mut scratch = Scratch::EMPTY;
        let mut encapsulation_key = [0; ENCAPSULATION_KEY_BYTES];
        scratch.key.generate(&bytes(&row, "d"), &bytes(&row, "z"), &mut encapsulation_key);
        assert!(!is_wiped(&scratch));
        scratch.key.zeroize();
        assert!(is_wiped(&scratch));
    }
}
