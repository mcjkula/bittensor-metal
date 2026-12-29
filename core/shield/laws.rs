//! Universal laws for Shield ciphertext length bounds and local error conversions.

use bittensor_shield::ciphertext::{
    self, EncryptError, MAX_CALL_BYTES, MAX_CIPHERTEXT_BYTES, OVERHEAD_BYTES, SizeError,
    UnshieldError,
};
use bittensor_shield::kem::{DecapsulationKeyError, EncapsulationKeyError};

/// `ciphertext::encoded_len` adds `OVERHEAD_BYTES` within `MAX_CIPHERTEXT_BYTES` and partitions
/// overflow and oversized plaintexts across all `usize` inputs.
pub fn ciphertext_encoded_len_partitions_valid_oversized_and_overflow(plaintext_len: usize) {
    assert!(OVERHEAD_BYTES < MAX_CALL_BYTES);
    assert!(MAX_CALL_BYTES < MAX_CIPHERTEXT_BYTES);
    match ciphertext::encoded_len(plaintext_len) {
        Ok(total) => {
            assert!(plaintext_len <= MAX_CIPHERTEXT_BYTES - OVERHEAD_BYTES);
            assert_eq!(total, OVERHEAD_BYTES + plaintext_len);
            assert!((OVERHEAD_BYTES..=MAX_CIPHERTEXT_BYTES).contains(&total));
        }
        Err(SizeError::LengthOverflow) => {
            assert!(plaintext_len > usize::MAX - OVERHEAD_BYTES);
        }
        Err(SizeError::MessageTooLong) => {
            assert!(plaintext_len > MAX_CIPHERTEXT_BYTES - OVERHEAD_BYTES);
            assert!(plaintext_len <= usize::MAX - OVERHEAD_BYTES);
        }
    }
}

/// Local Shield ciphertext error `From` impls preserve their wrapped inner error unchanged.
pub fn ciphertext_error_from_impls_preserve_inner(
    encapsulation_err: EncapsulationKeyError,
    size_err: SizeError,
    decapsulation_err: DecapsulationKeyError,
) {
    assert_eq!(EncryptError::from(encapsulation_err), EncryptError::InvalidKey(encapsulation_err));
    assert_eq!(EncryptError::from(size_err), EncryptError::InvalidSize(size_err));
    assert_eq!(
        UnshieldError::from(decapsulation_err),
        UnshieldError::InvalidKey(decapsulation_err)
    );
}
