//! Cryptography and EVM transaction signing benchmark fixtures and operations.

use bittensor_crypto::bip39;
use bittensor_crypto::ed25519::{self, Seed};
use bittensor_crypto::secp256k1::PrivateKey;
use bittensor_crypto::sr25519::{self, Keypair, SignInput, Signature};
use bittensor_evm::transaction::{self, Eip1559, Legacy, SignError, Transaction};
use zeroize::Zeroize as _;

use crate::error::BenchError;
use crate::measure;

/// Iterations per sample for signing and derivation benchmarks.
pub(crate) const SIGN_ITERATIONS: u64 = 8;

/// Iterations per sample for micro-operation benchmarks.
pub(crate) const MICRO_ITERATIONS: u64 = 64;

/// Bytes in an Ed25519 message used by signing benchmarks.
const MESSAGE_BYTES: usize = 32;

/// Bytes in a 128-bit BIP-39 entropy input.
const ENTROPY_BYTES: usize = 16;

/// Output buffer capacity for a 12-word BIP-39 mnemonic.
const MNEMONIC_BUFFER_BYTES: usize = 128;

/// Output buffer capacity for a signed EIP-1559 transaction.
const EIP1559_BUFFER_BYTES: usize = 512;

/// Fixed 12-word BIP-39 mnemonic benchmarked for mini-secret derivation.
const BENCH_MNEMONIC: &[u8] =
    b"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

/// Schnorrkel signing context used by Substrate transactions.
const SUBSTRATE_CONTEXT: &[u8] = b"substrate";

/// Chain ID of the EIP-1559 benchmark transaction.
const EIP1559_CHAIN_ID: u64 = 42;

/// Nonce of the EIP-1559 benchmark transaction.
const EIP1559_NONCE: u64 = 0x3FFF;

/// Max priority fee per gas of the EIP-1559 benchmark transaction.
const EIP1559_PRIORITY_FEE: u64 = 1_000_000_000;

/// Max fee per gas of the EIP-1559 benchmark transaction.
const EIP1559_MAX_FEE: u64 = 100_000_000_000;

/// Gas limit of the legacy and EIP-1559 benchmark transactions.
const MAX_TRANSACTION_GAS: u64 = 21_000;

/// Bit shift of the high bit in the EIP-1559 benchmark value (`1 << 200`).
const EIP1559_VALUE_HIGH_BYTE: usize = 25;

/// Low byte of the EIP-1559 benchmark value.
const EIP1559_VALUE_LOW: u64 = 7;

/// Calldata of the EIP-1559 benchmark transaction.
const EIP1559_DATA: [u8; 4] = [0xDE, 0xAD, 0xBE, 0xEF];

/// Empty canonical RLP access list.
const EMPTY_ACCESS_LIST_RLP: [u8; 1] = [0xC0];

/// Prepared inputs and reference outputs for crypto and EVM benchmarks.
#[clippy::has_significant_drop]
pub(crate) struct CryptoFixture {
    /// Ed25519 signing seed (`0x11` repeated).
    ed25519_seed: Seed,
    /// Reference Ed25519 signature checked on every iteration.
    ed25519_expected: [u8; ed25519::SIGNATURE_BYTES],
    /// sr25519 mini secret (`0x22` repeated).
    sr25519_mini_secret: [u8; sr25519::MINI_SECRET_BYTES],
    /// Expanded sr25519 keypair.
    sr25519_keypair: Keypair,
    /// Derivation chain code (`0x44` repeated).
    sr25519_chain_code: [u8; sr25519::CHAIN_CODE_BYTES],
    /// Fixed signing entropy (`0x33` repeated).
    sr25519_entropy: [u8; sr25519::ENTROPY_BYTES],
    /// Reference sr25519 signature used for verify and extrinsic benchmarks.
    sr25519_signature: Signature,
    /// secp256k1 private key (`1`).
    secp256k1_private: PrivateKey,
    /// Fixed 32-byte message (`0x42` repeated).
    message: [u8; MESSAGE_BYTES],
    /// Reference signed EIP-1559 transaction bytes.
    eip1559_expected: Vec<u8>,
}

impl Drop for CryptoFixture {
    fn drop(&mut self) {
        self.ed25519_seed.zeroize();
        self.sr25519_mini_secret.zeroize();
        self.sr25519_chain_code.zeroize();
        self.sr25519_entropy.zeroize();
        self.sr25519_signature.bytes.zeroize();
        self.secp256k1_private.zeroize();
    }
}

impl CryptoFixture {
    /// Builds all keys and reference signatures for crypto and EVM benchmarks.
    pub(crate) fn prepare() -> Result<Self, BenchError> {
        let mut ed25519_seed = Seed::ZERO;
        ed25519_seed.fill(&[0x11_u8; ed25519::SEED_BYTES]);
        let message = [0x42_u8; MESSAGE_BYTES];
        let ed25519_expected =
            ed25519_seed.sign(&message).map_err(|_failed| BenchError::InvalidOperation)?.bytes;
        let sr25519_mini_secret = [0x22_u8; sr25519::MINI_SECRET_BYTES];
        let mut sr25519_keypair = Keypair::ZERO;
        sr25519_keypair.expand(&sr25519_mini_secret);
        let sr25519_chain_code = [0x44_u8; sr25519::CHAIN_CODE_BYTES];
        let sr25519_entropy = [0x33_u8; sr25519::ENTROPY_BYTES];
        let sign_input = SignInput { context: SUBSTRATE_CONTEXT, message: &message };
        let mut sig_bytes = [0_u8; sr25519::SIGNATURE_BYTES];
        sr25519_keypair
            .sign(&sign_input, &sr25519_entropy, &mut sig_bytes)
            .map_err(|_failed| BenchError::InvalidOperation)?;
        let sr25519_signature = Signature { bytes: sig_bytes };
        let mut key_bytes = [0_u8; bittensor_crypto::secp256k1::PRIVATE_KEY_BYTES];
        if let Some(last) = key_bytes.last_mut() {
            *last = 1;
        }
        let mut secp256k1_private = PrivateKey::ZERO;
        secp256k1_private.fill(&key_bytes);
        key_bytes.zeroize();
        let mut eip1559_buf = [0_u8; EIP1559_BUFFER_BYTES];
        let eip1559_len = sign_eip1559_once(&secp256k1_private, &mut eip1559_buf)?;
        let eip1559_expected =
            Vec::from(eip1559_buf.get(..eip1559_len).ok_or(BenchError::OutputMismatch)?);
        Ok(Self {
            ed25519_seed,
            ed25519_expected,
            sr25519_mini_secret,
            sr25519_keypair,
            sr25519_chain_code,
            sr25519_entropy,
            sr25519_signature,
            secp256k1_private,
            message,
            eip1559_expected,
        })
    }

    /// Length of the reference signed EIP-1559 transaction in bytes.
    pub(crate) const fn eip1559_len(&self) -> usize {
        self.eip1559_expected.len()
    }

    /// Reference sr25519 keypair shared with generated workflow benchmarks.
    pub(crate) const fn sr25519_keypair(&self) -> &Keypair {
        &self.sr25519_keypair
    }

    /// Fixed sr25519 signing entropy shared with generated workflow benchmarks.
    pub(crate) const fn sr25519_entropy(&self) -> &[u8; sr25519::ENTROPY_BYTES] {
        &self.sr25519_entropy
    }

    /// Reference sr25519 signature shared with generated workflow benchmarks.
    pub(crate) const fn sr25519_signature(&self) -> &Signature {
        &self.sr25519_signature
    }

    /// Runs `crypto.ed25519.sign`.
    pub(crate) fn ed25519_sign(&self) -> Result<u64, BenchError> {
        let mut checksum: u64 = 0;
        for _ in 0..SIGN_ITERATIONS {
            let signature = self
                .ed25519_seed
                .sign(measure::opaque(&self.message))
                .map_err(|_failed| BenchError::InvalidOperation)?;
            if signature.bytes != self.ed25519_expected {
                return Err(BenchError::OutputMismatch);
            }
            let first = signature.bytes.first().copied().ok_or(BenchError::OutputMismatch)?;
            checksum = checksum.wrapping_add(u64::from(first));
        }
        Ok(checksum)
    }

    /// Runs `crypto.sr25519.keypair_from_mini_secret`.
    pub(crate) fn sr25519_keypair_from_mini_secret(&self) -> Result<u64, BenchError> {
        let mut observation: u64 = 0;
        for _ in 0..SIGN_ITERATIONS {
            let mut encoding = [0_u8; sr25519::KEYPAIR_BYTES];
            Keypair::expand_into(measure::opaque(&self.sr25519_mini_secret), &mut encoding);
            let first = encoding.first().copied().ok_or(BenchError::OutputMismatch)?;
            let last = encoding.last().copied().ok_or(BenchError::OutputMismatch)?;
            observation = observation.wrapping_add(u64::from(first)).wrapping_add(u64::from(last));
            encoding.zeroize();
        }
        Ok(observation)
    }

    /// Runs `crypto.sr25519.derive_hard`.
    pub(crate) fn sr25519_derive_hard(&self) -> Result<u64, BenchError> {
        let mut observation: u64 = 0;
        for _ in 0..SIGN_ITERATIONS {
            let mut child = Keypair::ZERO;
            self.sr25519_keypair.derive_hard(measure::opaque(&self.sr25519_chain_code), &mut child);
            observation = observation.wrapping_add(observe_keypair(&child)?);
        }
        Ok(observation)
    }

    /// Runs `crypto.sr25519.derive_soft`.
    pub(crate) fn sr25519_derive_soft(&self) -> Result<u64, BenchError> {
        let mut observation: u64 = 0;
        for _ in 0..SIGN_ITERATIONS {
            let mut child = Keypair::ZERO;
            let mut next_chain_code = [0_u8; sr25519::CHAIN_CODE_BYTES];
            self.sr25519_keypair
                .derive_soft(
                    measure::opaque(&self.sr25519_chain_code),
                    &mut child,
                    &mut next_chain_code,
                )
                .map_err(|_failed| BenchError::InvalidOperation)?;
            observation = observation.wrapping_add(observe_keypair(&child)?);
            next_chain_code.zeroize();
        }
        Ok(observation)
    }

    /// Runs `crypto.sr25519.sign`.
    pub(crate) fn sr25519_sign(&self) -> Result<u64, BenchError> {
        let mut checksum: u64 = 0;
        let input = SignInput { context: SUBSTRATE_CONTEXT, message: &self.message };
        for _ in 0..SIGN_ITERATIONS {
            let mut signature = [0_u8; sr25519::SIGNATURE_BYTES];
            self.sr25519_keypair
                .sign(
                    measure::opaque(&input),
                    measure::opaque(&self.sr25519_entropy),
                    &mut signature,
                )
                .map_err(|_failed| BenchError::InvalidOperation)?;
            let first = signature.first().copied().ok_or(BenchError::OutputMismatch)?;
            checksum = checksum.wrapping_add(u64::from(first));
        }
        Ok(checksum)
    }

    /// Runs `crypto.sr25519.verify`.
    pub(crate) fn sr25519_verify(&self) -> Result<u64, BenchError> {
        let public_key = self.sr25519_keypair.public_key();
        let input = SignInput { context: SUBSTRATE_CONTEXT, message: &self.message };
        for _ in 0..SIGN_ITERATIONS {
            let valid = sr25519::verify(
                measure::opaque(&self.sr25519_signature),
                measure::opaque(&public_key),
                measure::opaque(&input),
            )
            .map_err(|_failed| BenchError::InvalidOperation)?;
            if !valid {
                return Err(BenchError::OutputMismatch);
            }
        }
        Ok(SIGN_ITERATIONS)
    }

    /// Runs `crypto.bip39.entropy_to_mnemonic`.
    pub(crate) fn bip39_encode(&self) -> Result<u64, BenchError> {
        let entropy = self.message.get(..ENTROPY_BYTES).ok_or(BenchError::InvalidFixture)?;
        let mut output = [0_u8; MNEMONIC_BUFFER_BYTES];
        let mut checksum: u64 = 0;
        let mut last_written: usize = 0;
        for _ in 0..MICRO_ITERATIONS {
            let written = bip39::entropy_to_mnemonic(measure::opaque(entropy), &mut output)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            last_written = written;
            checksum = checksum.wrapping_add(u64::try_from(written).unwrap_or(u64::MAX));
        }
        let first = output.first().copied().ok_or(BenchError::OutputMismatch)?;
        let end_index = last_written.checked_sub(1).ok_or(BenchError::OutputMismatch)?;
        let last = output.get(end_index).copied().ok_or(BenchError::OutputMismatch)?;
        output.zeroize();
        Ok(checksum.wrapping_add(u64::from(first)).wrapping_add(u64::from(last)))
    }

    /// Runs `crypto.bip39.mnemonic_to_mini_secret`.
    pub(crate) fn bip39_mini_secret(&self) -> Result<u64, BenchError> {
        let _ = self;
        let mut checksum: u64 = 0;
        for _ in 0..MICRO_ITERATIONS {
            let mut secret = [0_u8; sr25519::MINI_SECRET_BYTES];
            bip39::mnemonic_to_mini_secret(measure::opaque(BENCH_MNEMONIC), b"", &mut secret)
                .map_err(|_failed| BenchError::InvalidOperation)?;
            let first = secret.first().copied().ok_or(BenchError::OutputMismatch)?;
            let last = secret.last().copied().ok_or(BenchError::OutputMismatch)?;
            checksum = checksum.wrapping_add(u64::from(first)).wrapping_add(u64::from(last));
            secret.zeroize();
        }
        Ok(checksum)
    }

    /// Runs `evm.sign_size_probe`.
    pub(crate) fn evm_sign_size_probe(&self) -> Result<u64, BenchError> {
        let legacy = Transaction::Legacy(Legacy {
            chain_id: 1,
            nonce_le: wide_u64(0),
            gas_price_le: wide_u64(1),
            gas_limit_le: wide_u64(MAX_TRANSACTION_GAS),
            to: None,
            value_le: wide_u64(0),
            data: &[],
        });
        let mut checksum: u64 = 0;
        for _ in 0..SIGN_ITERATIONS {
            let mut empty = [];
            match transaction::sign(measure::opaque(&legacy), &self.secp256k1_private, &mut empty) {
                Err(SignError::OutputTooSmall { required }) => {
                    checksum = checksum.wrapping_add(u64::try_from(required).unwrap_or(u64::MAX));
                }
                Ok(_) | Err(_) => return Err(BenchError::InvalidOperation),
            }
        }
        Ok(checksum)
    }

    /// Runs `workflow.evm.eip1559_sign`.
    pub(crate) fn eip1559_sign(&self) -> Result<u64, BenchError> {
        let mut output = [0_u8; EIP1559_BUFFER_BYTES];
        let mut combined: u64 = 0;
        for _ in 0..MICRO_ITERATIONS {
            let written = sign_eip1559_once(&self.secp256k1_private, &mut output)?;
            let signed = output.get(..written).ok_or(BenchError::OutputMismatch)?;
            if signed != self.eip1559_expected.as_slice() {
                return Err(BenchError::OutputMismatch);
            }
            combined = combined.wrapping_add(measure::observe_bytes(signed));
        }
        Ok(combined)
    }
}

/// Observes the first private byte and last public byte of an sr25519 keypair.
fn observe_keypair(keypair: &Keypair) -> Result<u64, BenchError> {
    let parts = keypair.expose_secret();
    let first =
        parts.first().and_then(|part| part.first()).copied().ok_or(BenchError::OutputMismatch)?;
    let last =
        parts.last().and_then(|part| part.last()).copied().ok_or(BenchError::OutputMismatch)?;
    Ok(u64::from(first).wrapping_add(u64::from(last)))
}

/// Signs the fixed EIP-1559 benchmark transaction into `output` and returns its byte length.
fn sign_eip1559_once(private_key: &PrivateKey, output: &mut [u8]) -> Result<usize, BenchError> {
    let mut value = wide_u64(EIP1559_VALUE_LOW);
    if let Some(slot) = value.get_mut(EIP1559_VALUE_HIGH_BYTE) {
        *slot = 1;
    }
    let tx = Transaction::Eip1559(Eip1559 {
        chain_id: EIP1559_CHAIN_ID,
        nonce_le: wide_u64(EIP1559_NONCE),
        max_priority_fee_per_gas_le: wide_u64(EIP1559_PRIORITY_FEE),
        max_fee_per_gas_le: wide_u64(EIP1559_MAX_FEE),
        gas_limit_le: wide_u64(MAX_TRANSACTION_GAS),
        to: Some([0x11_u8; bittensor_evm::h160::ADDRESS_BYTES]),
        value_le: value,
        data: &EIP1559_DATA,
        access_list_rlp: &EMPTY_ACCESS_LIST_RLP,
    });
    transaction::sign(measure::opaque(&tx), private_key, output)
        .map_err(|_failed| BenchError::InvalidOperation)
}

/// Converts `value` into a 256-bit little-endian quantity.
fn wide_u64(value: u64) -> [u8; transaction::QUANTITY_BYTES] {
    let mut bytes = [0_u8; transaction::QUANTITY_BYTES];
    let le = value.to_le_bytes();
    if let Some((head, _)) = bytes.split_first_chunk_mut::<8>() {
        *head = le;
    }
    bytes
}
