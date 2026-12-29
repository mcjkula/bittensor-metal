//! K-PKE, the public-key encryption scheme inside ML-KEM: its keys, key generation from a seed,
//! encryption and decryption.

use bittensor_crypto::hash::keccak::Sha3_512;
use bittensor_crypto::wipe::{self, SecretBytes};
use bittensor_timing::Choice;
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::array;
use crate::kem::poly::{self, Poly};
use crate::kem::vector::{self, OutputScale, PolyVector, VectorCache};

/// Bytes of an encoded encryption key: the encoded vector, then the matrix seed.
pub(crate) const ENCRYPTION_KEY_BYTES: usize = vector::ENCODED_BYTES + poly::SEED_BYTES;

/// Bytes of an encoded decryption key: the encoded secret vector.
pub(crate) const DECRYPTION_KEY_BYTES: usize = vector::ENCODED_BYTES;

/// Bytes of a message.
pub(crate) const MESSAGE_BYTES: usize = poly::COMPRESSED_1_BYTES;

/// Bytes of a ciphertext: the vector compressed to `d_u` bits, then the polynomial compressed to
/// `d_v` bits.
pub(crate) const CIPHERTEXT_BYTES: usize = vector::COMPRESSED_BYTES + POLY_COMPRESSED_BYTES_V;

/// Bytes of the polynomial of a ciphertext, compressed to `d_v` bits.
const POLY_COMPRESSED_BYTES_V: usize = poly::COMPRESSED_4_BYTES;

/// Bytes of the expanded key-generation seed: the matrix seed, then the noise seed.
const EXPANDED_SEED_BYTES: usize = 64;

/// The nonce of the first noise polynomial of each step: the noise vector, then the error vector,
/// then the error polynomial.
const ERROR_NONCE: u8 = vector::RANK_BYTE;

/// The nonce of the error polynomial of an encryption: 2k.
const POLY_ERROR_NONCE: u8 = 2 * vector::RANK_BYTE;

const _: () = assert!(
    size_of::<EncryptionKey>() == poly::SEED_BYTES + size_of::<PolyVector>()
        && size_of::<DecryptionKey>() == size_of::<PolyVector>(),
    "the keys are their fields, with no padding"
);

/// Where streamed ciphertext bytes go during encryption or re-encryption.
enum EncryptSink<'output> {
    /// Write compressed rows directly into `output`.
    Write(&'output mut [u8; CIPHERTEXT_BYTES]),
    /// Compare compressed rows against `expected` without buffering the 1,088-byte ciphertext.
    Compare {
        /// Ciphertext to compare against.
        expected: &'output [u8; CIPHERTEXT_BYTES],
        /// Accumulated bitwise OR of XOR differences.
        diff: &'output mut u8,
    },
}

/// A K-PKE encryption key: the matrix seed and the transformed public vector.
#[repr(C)]
pub(crate) struct EncryptionKey {
    /// The seed rho that SHAKE128 expands into the matrix.
    matrix_seed: [u8; poly::SEED_BYTES],
    /// The public vector t, in the transform domain.
    public_vector: PolyVector,
}

/// A K-PKE decryption key: the transformed secret vector.
///
/// It is secret; it is wiped on drop.
#[clippy::has_significant_drop]
#[repr(C)]
pub(crate) struct DecryptionKey {
    /// The secret vector s, in the transform domain.
    secret_vector: PolyVector,
}

impl EncryptionKey {
    /// The zero key, to be written in its place.
    pub(crate) const ZERO: Self =
        Self { matrix_seed: [0; poly::SEED_BYTES], public_vector: PolyVector::ZERO };

    /// Writes into `ciphertext` the encryption of `message` under the randomness `seed`, using
    /// caller-provided `noise` storage so no 1,536-byte noise vector sits on the stack.
    pub(crate) fn encrypt(
        &self,
        message: &[u8; MESSAGE_BYTES],
        seed: &[u8; poly::SEED_BYTES],
        noise: &mut PolyVector,
        ciphertext: &mut [u8; CIPHERTEXT_BYTES],
    ) {
        self.encrypt_streamed(message, seed, noise, EncryptSink::Write(ciphertext));
    }

    /// Re-encrypts `message` under `seed` row by row and returns `Choice(1)` when the result does
    /// not match `expected`, using caller-provided `noise` storage and no 1,088-byte ciphertext
    /// buffer.
    pub(crate) fn encrypt_differs(
        &self,
        message: &[u8; MESSAGE_BYTES],
        seed: &[u8; poly::SEED_BYTES],
        noise: &mut PolyVector,
        expected: &[u8; CIPHERTEXT_BYTES],
    ) -> Choice {
        let mut diff: u8 = 0;
        self.encrypt_streamed(
            message,
            seed,
            noise,
            EncryptSink::Compare { expected, diff: &mut diff },
        );
        let observed = bittensor_timing::opaque(diff);
        let nonzero = (observed | observed.wrapping_neg()).wrapping_shr(u8::BITS - 1);
        Choice::from_low_bit(nonzero)
    }

    /// Writes the encoding of the key into `output`: the public vector, then the matrix seed.
    pub(crate) fn encode(&self, output: &mut [u8; ENCRYPTION_KEY_BYTES]) {
        if let Some((vector_bytes, seed_bytes)) =
            output.split_first_chunk_mut::<{ vector::ENCODED_BYTES }>()
            && let Some(seed_bytes) = seed_bytes.as_mut_array::<{ poly::SEED_BYTES }>()
        {
            self.public_vector.encode(vector_bytes);
            *seed_bytes = self.matrix_seed;
        }
    }

    /// Reads the key from its encoding, stopping at the first coefficient that is not below q.
    pub(crate) fn decode(
        &mut self,
        bytes: &[u8; ENCRYPTION_KEY_BYTES],
    ) -> Result<(), poly::DecodeError> {
        let (vector_bytes, seed_bytes) =
            array::split::<{ vector::ENCODED_BYTES }, { poly::SEED_BYTES }, ENCRYPTION_KEY_BYTES>(
                bytes,
            );
        self.public_vector.decode(vector_bytes)?;
        self.matrix_seed = *seed_bytes;
        Ok(())
    }

    /// Streams `u[0..3]` and `v` through one 512-byte [`Poly`] into `sink`.
    // reason: keeps the 512-byte polynomial streaming frame out of `encapsulate_decoded` and
    // `decapsulate` on Cortex-M33.
    #[inline(never)]
    fn encrypt_streamed(
        &self,
        message: &[u8; MESSAGE_BYTES],
        seed: &[u8; poly::SEED_BYTES],
        noise: &mut PolyVector,
        mut sink: EncryptSink<'_>,
    ) {
        noise.noise(seed, 0);
        noise.ntt();
        noise.barrett_reduce();
        let mut cache = VectorCache::ZERO;
        cache.fill_from(noise);
        let mut poly = Zeroizing::new(Poly::ZERO);
        for row in vector::COLUMNS {
            let positions = vector::COLUMNS.map(|column| [row, column]);
            noise.multiply_row_cached(
                &self.matrix_seed,
                positions,
                &cache,
                OutputScale::Standard,
                &mut poly,
            );
            poly.inverse_ntt();
            // reason: `ERROR_NONCE = 3` and `row <= 2`, so the nonce is in `3..=5`.
            poly.add_noise(seed, ERROR_NONCE.wrapping_add(row));
            poly.barrett_reduce();
            emit_u_row(&poly, usize::from(row), &mut sink);
        }
        self.public_vector.dot_cached(noise, &cache, &mut poly);
        poly.inverse_ntt();
        poly.add_decompressed_1(message);
        poly.add_noise(seed, POLY_ERROR_NONCE);
        poly.barrett_reduce();
        emit_v(&poly, &mut sink);
    }
}

impl Zeroize for EncryptionKey {
    // laws: unverified -- wipes K-PKE encryption key through foreign zeroize crate
    fn zeroize(&mut self) {
        wipe::bytes(&mut self.matrix_seed);
        self.public_vector.zeroize();
    }
}

impl DecryptionKey {
    /// The zero key, to be written in its place.
    pub(crate) const ZERO: Self = Self { secret_vector: PolyVector::ZERO };

    /// Writes into `message` the decryption of `ciphertext`.
    // reason: kept out of line so its 1.5 KB polynomial frame is popped before re-encryption
    // runs during decapsulation on Cortex-M33.
    #[inline(never)]
    pub(crate) fn decrypt(
        &self,
        ciphertext: &[u8; CIPHERTEXT_BYTES],
        message: &mut [u8; MESSAGE_BYTES],
    ) {
        let (vector_bytes, poly_bytes) = array::split::<
            { vector::COMPRESSED_BYTES },
            POLY_COMPRESSED_BYTES_V,
            CIPHERTEXT_BYTES,
        >(ciphertext);
        let mut residue = Zeroizing::new(Poly::ZERO);
        self.secret_vector.dot_decompressed_10(vector_bytes, &mut residue);
        residue.inverse_ntt();
        residue.subtract_from_decompressed_4(poly_bytes);
        residue.barrett_reduce();
        residue.compress_1(message);
    }

    /// Writes the encoding of the key into `output`.
    pub(crate) fn encode(&self, output: &mut [u8; DECRYPTION_KEY_BYTES]) {
        self.secret_vector.encode(output);
    }

    /// Borrows the secret vector storage so callers can reuse it as noise scratch once decryption
    /// has finished.
    pub(crate) const fn secret_vector_mut(&mut self) -> &mut PolyVector {
        &mut self.secret_vector
    }

    /// Reads the key from its encoding, stopping at the first coefficient that is not below q.
    pub(crate) fn decode(
        &mut self,
        bytes: &[u8; DECRYPTION_KEY_BYTES],
    ) -> Result<(), poly::DecodeError> {
        self.secret_vector.decode(bytes)
    }
}

impl Zeroize for DecryptionKey {
    // laws: unverified -- wipes K-PKE decryption key through foreign zeroize crate
    fn zeroize(&mut self) {
        self.secret_vector.zeroize();
    }
}

impl Drop for DecryptionKey {
    // laws: unverified -- wipes K-PKE decryption key on drop via zeroize
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for DecryptionKey {}

/// Writes into `encryption_key` and `decryption_key` the K-PKE key pair that SHA3-512 and the
/// noise expand from `seed`.
pub(crate) fn generate(
    seed: &[u8; poly::SEED_BYTES],
    encryption_key: &mut EncryptionKey,
    decryption_key: &mut DecryptionKey,
) {
    let mut expanded = Zeroizing::new(SecretBytes::<EXPANDED_SEED_BYTES>::ZERO);
    let mut hash = Sha3_512::EMPTY;
    hash.update(seed);
    hash.update(&[vector::RANK_BYTE]);
    hash.finalize(expanded.expose_secret_mut());
    let (matrix_seed, noise_seed) =
        array::split::<{ poly::SEED_BYTES }, { poly::SEED_BYTES }, EXPANDED_SEED_BYTES>(
            expanded.expose_secret(),
        );
    encryption_key.matrix_seed = *matrix_seed;
    let secret = &mut decryption_key.secret_vector;
    secret.noise(noise_seed, 0);
    secret.ntt();
    secret.normalize();
    let public = &mut encryption_key.public_vector;
    public.multiply_matrix_normal(matrix_seed, secret);
    let mut term = Zeroizing::new(Poly::ZERO);
    public.add_transformed_noise(noise_seed, ERROR_NONCE, &mut term);
    public.normalize();
}

/// Writes or compares one compressed row `row` of `u` into `sink`.
fn emit_u_row(poly: &Poly, row: usize, sink: &mut EncryptSink<'_>) {
    match sink {
        EncryptSink::Write(output) => {
            let (chunks, _) = output.as_chunks_mut::<{ vector::POLY_COMPRESSED_BYTES }>();
            if let Some(slot) = chunks.get_mut(row) {
                poly.compress_10(slot);
            }
        }
        EncryptSink::Compare { expected, diff } => {
            let (chunks, _) = expected.as_chunks::<{ vector::POLY_COMPRESSED_BYTES }>();
            if let Some(slot) = chunks.get(row) {
                **diff |= poly.compress_10_diff(slot);
            }
        }
    }
}

/// Writes or compares compressed `v` into `sink`.
fn emit_v(poly: &Poly, sink: &mut EncryptSink<'_>) {
    match sink {
        EncryptSink::Write(output) => {
            if let Some(slot) = output.last_chunk_mut::<POLY_COMPRESSED_BYTES_V>() {
                poly.compress_4(slot);
            }
        }
        EncryptSink::Compare { expected, diff } => {
            if let Some(slot) = expected.last_chunk::<POLY_COMPRESSED_BYTES_V>() {
                **diff |= poly.compress_4_diff(slot);
            }
        }
    }
}
