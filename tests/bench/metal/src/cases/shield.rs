//! ML-KEM-768 and Shield signed-extrinsic encryption benchmarks.

use bittensor_shield::{aead, ciphertext, kem};
use zeroize::Zeroize as _;

use crate::error::BenchError;
use crate::measure;

/// Iterations per sample for ML-KEM-768 benchmarks.
pub(crate) const KEM_ITERATIONS: u64 = 4;

/// Output buffer capacity for the encrypted Shield signed extrinsic.
const SHIELD_OUTPUT_BYTES: usize = 2_048;

/// Prepared keys, ciphertexts and heap-allocated scratch for ML-KEM-768 and Shield encryption.
#[clippy::has_significant_drop]
pub(crate) struct ShieldFixture {
    /// Deterministic keygen seed `d`.
    seed_d: [u8; kem::SEED_BYTES],
    /// Deterministic keygen seed `z`.
    seed_z: [u8; kem::SEED_BYTES],
    /// Deterministic encapsulation seed `m`.
    seed_m: [u8; kem::SEED_BYTES],
    /// Heap-allocated ML-KEM-768 scratch.
    kem_scratch: Box<kem::Scratch>,
    /// ML-KEM-768 encapsulation key.
    encapsulation_key: [u8; kem::ENCAPSULATION_KEY_BYTES],
    /// ML-KEM-768 decapsulation key.
    decapsulation_key: [u8; kem::DECAPSULATION_KEY_BYTES],
    /// ML-KEM-768 ciphertext.
    kem_ciphertext: [u8; kem::CIPHERTEXT_BYTES],
    /// ML-KEM-768 shared secret.
    shared_secret: [u8; kem::SHARED_SECRET_BYTES],
    /// Deterministic Shield encapsulation seed (`0x71` repeated).
    shield_seed: [u8; kem::SEED_BYTES],
    /// Deterministic Shield AEAD nonce (`0x82` repeated).
    shield_nonce: [u8; aead::NONCE_BYTES],
    /// Heap-allocated Shield ciphertext scratch.
    shield_scratch: Box<ciphertext::Scratch>,
    /// Pre-signed Subtensor extrinsic sealed by `workflow.shield.signed_extrinsic`.
    signed_extrinsic: Vec<u8>,
    /// Reusable ciphertext output buffer.
    shield_output: Vec<u8>,
    /// Measured Shield ciphertext length in bytes.
    shield_len: usize,
}

impl Drop for ShieldFixture {
    fn drop(&mut self) {
        self.seed_d.zeroize();
        self.seed_z.zeroize();
        self.seed_m.zeroize();
        self.kem_scratch.zeroize();
        self.decapsulation_key.zeroize();
        self.shared_secret.zeroize();
        self.shield_seed.zeroize();
        self.shield_nonce.zeroize();
        self.shield_scratch.zeroize();
    }
}

impl ShieldFixture {
    /// Initializes deterministic ML-KEM-768 keys and prepares the Shield extrinsic benchmark.
    pub(crate) fn try_new(signed_extrinsic: Vec<u8>) -> Result<Self, BenchError> {
        let mut fixture = Self {
            seed_d: [0x11_u8; kem::SEED_BYTES],
            seed_z: [0x22_u8; kem::SEED_BYTES],
            seed_m: [0x33_u8; kem::SEED_BYTES],
            kem_scratch: Box::new(kem::Scratch::EMPTY),
            encapsulation_key: [0_u8; kem::ENCAPSULATION_KEY_BYTES],
            decapsulation_key: [0_u8; kem::DECAPSULATION_KEY_BYTES],
            kem_ciphertext: [0_u8; kem::CIPHERTEXT_BYTES],
            shared_secret: [0_u8; kem::SHARED_SECRET_BYTES],
            shield_seed: [0x71_u8; kem::SEED_BYTES],
            shield_nonce: [0x82_u8; aead::NONCE_BYTES],
            shield_scratch: Box::new(ciphertext::Scratch::EMPTY),
            signed_extrinsic,
            shield_output: vec![0_u8; SHIELD_OUTPUT_BYTES],
            shield_len: 0,
        };
        kem::keygen(
            &fixture.seed_d,
            &fixture.seed_z,
            &mut fixture.kem_scratch,
            &mut fixture.encapsulation_key,
            &mut fixture.decapsulation_key,
        );
        kem::encapsulate(
            &fixture.encapsulation_key,
            &fixture.seed_m,
            &mut fixture.kem_scratch,
            &mut fixture.kem_ciphertext,
            &mut fixture.shared_secret,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        fixture.shield_len = fixture.encrypt_once()?;
        Ok(fixture)
    }

    /// Byte length of the sealed Shield extrinsic ciphertext.
    pub(crate) const fn shield_len(&self) -> usize {
        self.shield_len
    }

    /// Runs `shield.ml_kem_768.keygen`.
    pub(crate) fn kem_keygen(&mut self) -> Result<u64, BenchError> {
        let mut checksum: u64 = 0;
        for _ in 0..KEM_ITERATIONS {
            kem::keygen(
                measure::opaque(&self.seed_d),
                measure::opaque(&self.seed_z),
                &mut self.kem_scratch,
                &mut self.encapsulation_key,
                &mut self.decapsulation_key,
            );
            let first =
                self.encapsulation_key.first().copied().ok_or(BenchError::OutputMismatch)?;
            checksum = checksum.wrapping_add(u64::from(first));
        }
        Ok(checksum)
    }

    /// Runs `shield.ml_kem_768.encapsulate`.
    pub(crate) fn kem_encapsulate(&mut self) -> Result<u64, BenchError> {
        let mut checksum: u64 = 0;
        for _ in 0..KEM_ITERATIONS {
            kem::encapsulate(
                measure::opaque(&self.encapsulation_key),
                measure::opaque(&self.seed_m),
                &mut self.kem_scratch,
                &mut self.kem_ciphertext,
                &mut self.shared_secret,
            )
            .map_err(|_failed| BenchError::InvalidOperation)?;
            let ct0 = self.kem_ciphertext.first().copied().ok_or(BenchError::OutputMismatch)?;
            let ss0 = self.shared_secret.first().copied().ok_or(BenchError::OutputMismatch)?;
            checksum = checksum.wrapping_add(u64::from(ct0)).wrapping_add(u64::from(ss0));
        }
        Ok(checksum)
    }

    /// Runs `shield.ml_kem_768.decapsulate`.
    pub(crate) fn kem_decapsulate(&mut self) -> Result<u64, BenchError> {
        let mut checksum: u64 = 0;
        for _ in 0..KEM_ITERATIONS {
            kem::decapsulate(
                measure::opaque(&self.decapsulation_key),
                measure::opaque(&self.kem_ciphertext),
                &mut self.kem_scratch,
                &mut self.shared_secret,
            )
            .map_err(|_failed| BenchError::InvalidOperation)?;
            let ss0 = self.shared_secret.first().copied().ok_or(BenchError::OutputMismatch)?;
            checksum = checksum.wrapping_add(u64::from(ss0));
        }
        Ok(checksum)
    }

    /// Runs `workflow.shield.signed_extrinsic`.
    pub(crate) fn shield_signed_extrinsic(&mut self) -> Result<u64, BenchError> {
        let written = self.encrypt_once()?;
        let output = self.shield_output.get(..written).ok_or(BenchError::OutputMismatch)?;
        Ok(measure::observe_bytes(output))
    }

    /// Encrypts the signed extrinsic into `shield_output` and returns the written byte length.
    fn encrypt_once(&mut self) -> Result<usize, BenchError> {
        ciphertext::encrypt(
            measure::opaque(&self.encapsulation_key),
            measure::opaque(self.signed_extrinsic.as_slice()),
            measure::opaque(&self.shield_seed),
            measure::opaque(&self.shield_nonce),
            &mut self.shield_scratch,
            &mut self.shield_output,
        )
        .map_err(|_failed| BenchError::InvalidOperation)
    }
}
