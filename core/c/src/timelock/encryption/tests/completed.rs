//! Scratch erasure after successful encryption, decryption and pulse verification.

use vectors::foreign;

use super::*;

/// A drand quicknet pulse that verifies.
struct Pulse {
    key: DrandPublicKey,
    signature: DrandSignature,
    randomness: DrandRandomness,
    round: u64,
}

/// The bytes of the cell `field` of the row `valid_round_1000` of the quicknet table.
fn pulse_bytes<const N: usize>(field: &str) -> [u8; N] {
    let row = foreign::QUICKNET_VERIFY
        .rows()
        .find(|row| row.get("id").is_some_and(|id| id.as_str() == "valid_round_1000"))
        .expect("the table has the row");
    row.get(field).expect("the row has the field").parse_bytes().expect("the cell holds the bytes")
}

/// Whether the first `len` bytes of the storage of `buffers` are zero.
fn wiped(buffers: &Buffers, len: usize) -> bool {
    buffers.storage.iter().take(len / 8).all(|held| *held == 0)
}

/// The pulse of quicknet round 1000.
fn valid_pulse() -> Pulse {
    Pulse {
        key: DrandPublicKey { bytes: pulse_bytes("public_key") },
        signature: DrandSignature { bytes: pulse_bytes("signature") },
        randomness: DrandRandomness { bytes: pulse_bytes("randomness") },
        round: 1000,
    }
}

/// The ciphertext of `0x42 0x43` to the round of `pulse`.
fn sealed(pulse: &Pulse) -> [u8; 246] {
    let mut buffers = Buffers::filled();
    let call = buffers.pointers().lent(scratch::SCRATCH_BYTES, OUT_BYTES);
    let status = encrypt_with(&message(&pulse.key, pulse.round), &entropy(1, 1), &call);
    assert_eq!(status, Status::Ok);
    *buffers.output.first_chunk().expect("the output holds the ciphertext")
}

#[test]
fn encryption_erases_the_scratch_on_success() {
    let pulse = valid_pulse();
    let mut buffers = Buffers::drawn(5);
    let call = buffers.pointers().lent(scratch::SCRATCH_BYTES, OUT_BYTES);
    let status = encrypt_with(&message(&pulse.key, pulse.round), &entropy(1, 1), &call);
    assert_eq!(status, Status::Ok);
    assert_eq!(buffers.written, 246);
    assert!(wiped(&buffers, scratch::SCRATCH_BYTES));
    assert!(buffers.storage.iter().skip(scratch::SCRATCH_BYTES / 8).all(|word| *word != 0));
}

#[test]
fn decryption_erases_the_scratch_on_success() {
    let pulse = valid_pulse();
    let ciphertext = sealed(&pulse);
    let mut buffers = Buffers::drawn(25);
    let Lent { scratch, output, written } =
        buffers.pointers().lent(scratch::DECRYPT_SCRATCH_BYTES, OUT_BYTES);
    let drand_pulse = DrandPulse {
        public_key: pulse.key,
        signature: pulse.signature,
        round: pulse.round,
        randomness: pulse.randomness,
    };
    // SAFETY: every carrier is valid, and no two buffers overlap.
    let status = unsafe {
        bittensor_metal_timelock_decrypt(
            Some(NonNull::from(&drand_pulse)),
            lent(&ciphertext),
            scratch,
            output,
            written,
        )
    };
    assert_eq!(status, Status::Ok);
    assert_eq!((buffers.written, &buffers.output[..2]), (2, &[0x42, 0x43][..]));
    assert!(wiped(&buffers, scratch::DECRYPT_SCRATCH_BYTES));
}

#[test]
fn pulse_verification_erases_the_scratch_on_success() {
    let pulse = valid_pulse();
    let mut buffers = Buffers::drawn(35);
    let scratch = buffers.pointers().scratch(0, scratch::PULSE_SCRATCH_BYTES);
    // SAFETY: every carrier is valid, and no two buffers overlap.
    let status = unsafe {
        bittensor_metal_timelock_pulse_verify(
            Some(NonNull::from(&pulse.key)),
            Some(NonNull::from(&pulse.signature)),
            pulse.round,
            Some(NonNull::from(&pulse.randomness)),
            scratch,
        )
    };
    assert_eq!(status, Status::Ok);
    assert!(wiped(&buffers, scratch::PULSE_SCRATCH_BYTES));
}
