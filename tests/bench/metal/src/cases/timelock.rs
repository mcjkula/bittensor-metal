//! Timelock encryption, decryption and weights-payload encoding benchmarks.

use bittensor_timelock::ibe::{self, DecryptScratch, Entropy, Scratch};
use bittensor_timelock::weights_tlock;
use bittensor_weights::{Uid, Weight};
use vectors::foreign;
use zeroize::Zeroize as _;

use crate::error::BenchError;
use crate::{measure, vector};

/// Iterations per sample for `timelock.weights_payload.representative`.
pub(crate) const WEIGHTS_PAYLOAD_ITERATIONS: u64 = 64;

/// Maximum weight pair count benchmarked for `workflow.weights.timelock_788`.
const MAX_WEIGHT_PAIRS: usize = 788;

/// Drand Quicknet round used for timelock encryption benchmarks.
const TIMELOCK_ROUND: u64 = 1_000;

/// Weight payload version key used by both weights payload benchmarks.
const WEIGHTS_VERSION_KEY: u64 = 7;

/// Representative weight pair count (`3` uids / `3` values).
const REPRESENTATIVE_PAIRS: usize = 3;

/// Multiplier generating distinct synthetic weight values.
const WEIGHT_STEP: usize = 17;

/// Bytes in a BLS12-381 compressed G2 public key.
const G2_PUBLIC_KEY_BYTES: usize = 96;

/// Bytes in a BLS12-381 compressed G1 signature.
const G1_SIGNATURE_BYTES: usize = 48;

/// Bytes in drand randomness and 32-byte plaintext.
const DIGEST_BYTES: usize = 32;

/// Bytes in a 32-byte hotkey.
const HOTKEY_BYTES: usize = 32;

/// Bytes in an AES-GCM nonce.
const NONCE_BYTES: usize = 12;

/// Exact encoded byte length of the 788-pair weights payload (`1+32 + 2*(2+788*2) + 8`).
pub(crate) const PAYLOAD_LEN_788: usize = 3_197;

/// Prepared inputs and heap-allocated scratch for timelock decrypt, encrypt and weights payload cases.
#[clippy::has_significant_drop]
pub(crate) struct TimelockFixture {
    /// Quicknet public key for decryption.
    decrypt_public_key: [u8; G2_PUBLIC_KEY_BYTES],
    /// Quicknet round signature for decryption.
    decrypt_signature: [u8; G1_SIGNATURE_BYTES],
    /// Quicknet round randomness for decryption.
    decrypt_randomness: [u8; DIGEST_BYTES],
    /// Quicknet round for decryption.
    decrypt_round: u64,
    /// Valid ciphertext to decrypt.
    decrypt_ciphertext: Vec<u8>,
    /// Expected 32-byte plaintext.
    decrypt_expected: [u8; DIGEST_BYTES],
    /// Reusable decryption output buffer.
    decrypt_output: [u8; DIGEST_BYTES],
    /// Heap-allocated decryption scratch.
    decrypt_scratch: Box<DecryptScratch>,
    /// Hotkey for weights payload encoding.
    hotkey: [u8; HOTKEY_BYTES],
    /// 788 synthetic UIDs.
    uids: Vec<Uid>,
    /// 788 synthetic weights.
    values: Vec<Weight>,
    /// Public key for 788-pair timelock encryption.
    encrypt_public_key: [u8; G2_PUBLIC_KEY_BYTES],
    /// Fixed scalar entropy (`1` little-endian).
    scalar_le: [u8; DIGEST_BYTES],
    /// Fixed AES key entropy (`0x55` repeated).
    aes_key: [u8; DIGEST_BYTES],
    /// Fixed nonce entropy (`0x66` repeated).
    nonce: [u8; NONCE_BYTES],
    /// Heap-allocated encryption scratch.
    encrypt_scratch: Box<Scratch>,
    /// Pre-encoded 788-pair weights payload.
    payload: Vec<u8>,
    /// Reusable ciphertext output buffer.
    ciphertext_output: Vec<u8>,
    /// Measured ciphertext length for the 788-pair payload.
    ciphertext_len: usize,
}

impl Drop for TimelockFixture {
    fn drop(&mut self) {
        self.decrypt_output.zeroize();
        self.decrypt_scratch.zeroize();
        self.scalar_le.zeroize();
        self.aes_key.zeroize();
        self.nonce.zeroize();
        self.encrypt_scratch.zeroize();
    }
}

impl TimelockFixture {
    /// Loads foreign vectors and prepares all timelock benchmark buffers.
    pub(crate) fn prepare() -> Result<Self, BenchError> {
        let quicknet = vector::row_by_id(foreign::QUICKNET_VERIFY, "valid_round_1000")?;
        let tle = vector::row_by_id(foreign::TLE_CIPHERTEXT, "zero_t_message_32")?;
        let fullident = vector::row_by_id(foreign::FULLIDENT_COMPONENTS, "zero")?;

        let decrypt_public_key = vector::parse_array(vector::cell(&quicknet, "public_key")?)?;
        let decrypt_signature = vector::parse_array(vector::cell(&quicknet, "signature")?)?;
        let decrypt_randomness = vector::parse_array(vector::cell(&quicknet, "randomness")?)?;
        let decrypt_round = vector::parse_u64(vector::cell(&tle, "round")?)?;
        let decrypt_expected = vector::parse_array(vector::cell(&tle, "plaintext")?)?;
        let decrypt_ciphertext = vector::parse_vec(vector::cell(&tle, "ciphertext_ark")?)?;
        let encrypt_public_key = vector::parse_array(vector::cell(&fullident, "public_key")?)?;

        let mut uids = Vec::with_capacity(MAX_WEIGHT_PAIRS);
        let mut values = Vec::with_capacity(MAX_WEIGHT_PAIRS);
        for index in 0..MAX_WEIGHT_PAIRS {
            let uid = u16::try_from(index & usize::from(u16::MAX)).unwrap_or(0);
            let weight =
                u16::try_from(index.wrapping_mul(WEIGHT_STEP) & usize::from(u16::MAX)).unwrap_or(0);
            uids.push(Uid { value: uid });
            values.push(Weight { value: weight });
        }

        let hotkey = [0x44_u8; HOTKEY_BYTES];
        let payload_len = weights_tlock::byte_len(MAX_WEIGHT_PAIRS, MAX_WEIGHT_PAIRS)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let mut payload = vec![0_u8; payload_len];
        let written =
            weights_tlock::encode_into(&hotkey, &uids, &values, WEIGHTS_VERSION_KEY, &mut payload)
                .map_err(|_failed| BenchError::InvalidOperation)?;
        if written != PAYLOAD_LEN_788 {
            return Err(BenchError::OutputMismatch);
        }
        payload.truncate(written);
        let max_ciphertext =
            ibe::ciphertext_len(payload.len()).map_err(|_failed| BenchError::InvalidOperation)?;
        let mut scalar_le = [0_u8; DIGEST_BYTES];
        if let Some(first) = scalar_le.first_mut() {
            *first = 1;
        }
        let mut fixture = Self {
            decrypt_public_key,
            decrypt_signature,
            decrypt_randomness,
            decrypt_round,
            decrypt_ciphertext,
            decrypt_expected,
            decrypt_output: [0_u8; DIGEST_BYTES],
            decrypt_scratch: Box::new(DecryptScratch::ZERO),
            hotkey,
            uids,
            values,
            encrypt_public_key,
            scalar_le,
            aes_key: [0x55_u8; DIGEST_BYTES],
            nonce: [0x66_u8; NONCE_BYTES],
            encrypt_scratch: Box::new(Scratch::ZERO),
            payload,
            ciphertext_output: vec![0_u8; max_ciphertext],
            ciphertext_len: 0,
        };
        fixture.ciphertext_len = fixture.encrypt_once()?;
        Ok(fixture)
    }

    /// Expected observation checksum for `timelock.decrypt_fullident_32`.
    pub(crate) fn decrypt_expected_observation(&self) -> u64 {
        measure::observe_bytes(&self.decrypt_expected)
    }

    /// Byte length of the 788-pair timelock ciphertext.
    pub(crate) const fn ciphertext_len(&self) -> usize {
        self.ciphertext_len
    }

    /// Runs `timelock.weights_payload.representative`.
    pub(crate) fn weights_payload_representative(&self) -> Result<u64, BenchError> {
        let size = weights_tlock::byte_len(REPRESENTATIVE_PAIRS, REPRESENTATIVE_PAIRS)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let mut payload = vec![0_u8; size];
        let uids = self.uids.get(..REPRESENTATIVE_PAIRS).ok_or(BenchError::InvalidFixture)?;
        let values = self.values.get(..REPRESENTATIVE_PAIRS).ok_or(BenchError::InvalidFixture)?;
        let mut checksum: u64 = 0;
        for _ in 0..WEIGHTS_PAYLOAD_ITERATIONS {
            let written = weights_tlock::encode_into(
                measure::opaque(&self.hotkey),
                measure::opaque(uids),
                measure::opaque(values),
                WEIGHTS_VERSION_KEY,
                &mut payload,
            )
            .map_err(|_failed| BenchError::InvalidOperation)?;
            let slice = payload.get(..written).ok_or(BenchError::OutputMismatch)?;
            checksum = checksum.wrapping_add(measure::observe_bytes(slice));
        }
        Ok(checksum)
    }

    /// Runs `timelock.decrypt_fullident_32`.
    pub(crate) fn decrypt_fullident_32(&mut self) -> Result<u64, BenchError> {
        let written = ibe::decrypt(
            measure::opaque(&self.decrypt_public_key),
            measure::opaque(&self.decrypt_signature),
            measure::opaque(self.decrypt_round),
            measure::opaque(&self.decrypt_randomness),
            measure::opaque(self.decrypt_ciphertext.as_slice()),
            &mut *self.decrypt_scratch,
            &mut self.decrypt_output,
        )
        .map_err(|_failed| BenchError::InvalidOperation)?;
        if written != self.decrypt_expected.len() || self.decrypt_output != self.decrypt_expected {
            return Err(BenchError::OutputMismatch);
        }
        Ok(measure::observe_bytes(&self.decrypt_output))
    }

    /// Runs `workflow.weights.timelock_788`.
    pub(crate) fn timelock_788(&mut self) -> Result<u64, BenchError> {
        let written = self.encrypt_once()?;
        let output = self.ciphertext_output.get(..written).ok_or(BenchError::OutputMismatch)?;
        Ok(measure::observe_bytes(output))
    }

    /// Encrypts the 788-pair payload into `ciphertext_output` and returns its byte length.
    fn encrypt_once(&mut self) -> Result<usize, BenchError> {
        let entropy =
            Entropy { scalar_le: &self.scalar_le, aes_key: &self.aes_key, nonce: &self.nonce };
        ibe::encrypt(
            measure::opaque(&self.encrypt_public_key),
            measure::opaque(self.payload.as_slice()),
            TIMELOCK_ROUND,
            measure::opaque(&entropy),
            &mut *self.encrypt_scratch,
            &mut self.ciphertext_output,
        )
        .map_err(|_failed| BenchError::InvalidOperation)
    }
}
