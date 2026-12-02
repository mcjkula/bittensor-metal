//! Reached null and overlap checks for `shield_transaction_*_encrypt` (39 remaining census rows)
//! and `shield_encrypted_transaction_*_in_place_encode` (30 remaining census rows).

use core::ptr::{self, NonNull};

use c::crypto::ecdsa::EcdsaSignature;
use c::crypto::ed25519::Ed25519Signature;
use c::crypto::sr25519::Sr25519Signature;
use c::shield::{ShieldEncryptedTransaction, seal};
use c::slice::{MutSlice, Scratch};
use c::status::Status;

use crate::export::shield::admission::{self, LiveEncrypted, LiveShield};
use crate::support::slots::{self, Ed25519Signer, Scheme, Slots};

/// Parameter indices checked for overlaps in `shield_transaction_*_encrypt`.
const ENCRYPT_MOVED: [usize; 3] = [0, 3, 4];

/// Parameter indices checked for overlaps in `shield_encrypted_transaction_*_in_place_encode`.
const FINAL_MOVED: [usize; 3] = [0, 2, 3];

/// Calls `shield_transaction_*_encrypt` for `scheme` with `pointers`.
fn call_encrypt(scheme: Scheme, pointers: &[*mut u8; 5]) -> Status {
    let transaction = NonNull::new(pointers[0].cast());
    let seed = NonNull::new(pointers[2].cast());
    let scratch = Scratch { ptr: pointers[3], len: admission::SHIELD_SCRATCH };
    let out_encrypted = NonNull::new(pointers[4].cast());
    match scheme {
        Scheme::Ed25519 => {
            // SAFETY: non-null pointers address live aligned slots with full extents.
            unsafe {
                seal::bittensor_metal_shield_transaction_ed25519_encrypt(
                    transaction,
                    NonNull::new(pointers[1].cast()),
                    seed,
                    scratch,
                    out_encrypted,
                )
            }
        }
        Scheme::Sr25519 => {
            // SAFETY: as above.
            unsafe {
                seal::bittensor_metal_shield_transaction_sr25519_encrypt(
                    transaction,
                    NonNull::new(pointers[1].cast()),
                    seed,
                    scratch,
                    out_encrypted,
                )
            }
        }
        Scheme::Ecdsa => {
            // SAFETY: as above.
            unsafe {
                seal::bittensor_metal_shield_transaction_ecdsa_encrypt(
                    transaction,
                    NonNull::new(pointers[1].cast()),
                    seed,
                    scratch,
                    out_encrypted,
                )
            }
        }
    }
}

/// Calls `shield_encrypted_transaction_*_in_place_encode` for `scheme` with `pointers`.
fn call_in_place(scheme: Scheme, pointers: &[*mut u8; 4], out_len: usize) -> Status {
    let transaction = NonNull::new(pointers[0].cast());
    let output = MutSlice { ptr: pointers[2], len: out_len };
    let out_written = NonNull::new(pointers[3].cast());
    match scheme {
        Scheme::Ed25519 => {
            // SAFETY: non-null pointers address live aligned slots with full extents.
            unsafe {
                seal::bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(
                    transaction,
                    NonNull::new(pointers[1].cast()),
                    output,
                    out_written,
                )
            }
        }
        Scheme::Sr25519 => {
            // SAFETY: as above.
            unsafe {
                seal::bittensor_metal_shield_encrypted_transaction_sr25519_in_place_encode(
                    transaction,
                    NonNull::new(pointers[1].cast()),
                    output,
                    out_written,
                )
            }
        }
        Scheme::Ecdsa => {
            // SAFETY: as above.
            unsafe {
                seal::bittensor_metal_shield_encrypted_transaction_ecdsa_in_place_encode(
                    transaction,
                    NonNull::new(pointers[1].cast()),
                    output,
                    out_written,
                )
            }
        }
    }
}

/// Checks all 17 null and overlap cases plus seed-on-transaction and disjoint control for one
/// `shield_transaction_*_encrypt` export.
#[track_caller]
fn check_encrypt(
    shield: &LiveShield,
    scheme: Scheme,
    signature_bytes: &[u8],
    expected_control: Status,
) {
    let stride = admission::SHIELD_SCRATCH.max(128);
    assert!(stride <= slots::HEADROOM);
    let slots = Slots::new(4, stride);
    slots.put_bytes(0, signature_bytes);
    slots.put_value(1, admission::ENCRYPT_SEED);
    let defaults =
        [shield.workspace().start(), slots.ptr(0), slots.ptr(1), slots.ptr(2), slots.ptr(3)];
    let before_slots = slots.snapshot();
    let before_shield = shield.workspace().snapshot();
    for null_arg in 0..5 {
        let mut pointers = defaults;
        pointers[null_arg] = ptr::null_mut();
        assert_eq!(
            call_encrypt(scheme, &pointers),
            Status::InvalidArgument,
            "{scheme:?} encrypt null {null_arg}"
        );
        slots.assert_unchanged(&before_slots, "encrypt null");
        shield.workspace().assert_unchanged(&before_shield, "encrypt null");
    }
    for moved in ENCRYPT_MOVED {
        for peer in 0..5 {
            if moved == peer {
                continue;
            }
            let mut pointers = defaults;
            pointers[moved] = defaults[peer];
            let expected =
                if moved == 0 { Status::InvalidArgument } else { Status::OverlappingRanges };
            assert_eq!(
                call_encrypt(scheme, &pointers),
                expected,
                "{scheme:?} encrypt overlap {moved} onto {peer}"
            );
            slots.assert_unchanged(&before_slots, "encrypt overlap");
            shield.workspace().assert_unchanged(&before_shield, "encrypt overlap");
        }
    }
    let mut seed_on_tx = defaults;
    seed_on_tx[2] = defaults[0];
    assert_eq!(call_encrypt(scheme, &seed_on_tx), Status::OverlappingRanges);
    slots.assert_unchanged(&before_slots, "encrypt seed onto transaction");
    shield.workspace().assert_unchanged(&before_shield, "encrypt seed onto transaction");
    assert_eq!(call_encrypt(scheme, &defaults), expected_control);
    if expected_control == Status::Ok {
        assert_eq!(
            slots.read_value::<Option<NonNull<ShieldEncryptedTransaction>>>(3),
            shield.workspace().handle()
        );
    }
}

/// Checks all 13 null and overlap cases and the reached-check disjoint control for one
/// `shield_encrypted_transaction_*_in_place_encode` export.
#[track_caller]
fn check_in_place(
    encrypted: &LiveEncrypted,
    scheme: Scheme,
    signature_bytes: &[u8],
    expected_control: Status,
) {
    let out_len = encrypted.measurement().final_extrinsic_max;
    let stride = out_len.max(admission::SHIELD_SCRATCH);
    assert!(stride <= slots::HEADROOM);
    let slots = Slots::new(3, stride);
    slots.put_bytes(0, signature_bytes);
    let defaults = [encrypted.workspace().start(), slots.ptr(0), slots.ptr(1), slots.ptr(2)];
    let before_slots = slots.snapshot();
    let before_tx = encrypted.workspace().snapshot();
    for null_arg in 0..4 {
        let mut pointers = defaults;
        pointers[null_arg] = ptr::null_mut();
        assert_eq!(
            call_in_place(scheme, &pointers, out_len),
            Status::InvalidArgument,
            "{scheme:?} in_place null {null_arg}"
        );
        slots.assert_unchanged(&before_slots, "in_place null");
        encrypted.workspace().assert_unchanged(&before_tx, "in_place null");
    }
    for moved in FINAL_MOVED {
        for peer in 0..4 {
            if moved == peer {
                continue;
            }
            let mut pointers = defaults;
            pointers[moved] = defaults[peer];
            let expected =
                if moved == 0 { Status::InvalidArgument } else { Status::OverlappingRanges };
            assert_eq!(
                call_in_place(scheme, &pointers, out_len),
                expected,
                "{scheme:?} in_place overlap {moved} onto {peer}"
            );
            slots.assert_unchanged(&before_slots, "in_place overlap");
            encrypted.workspace().assert_unchanged(&before_tx, "in_place overlap");
        }
    }
    assert_eq!(call_in_place(scheme, &defaults, out_len), expected_control);
    if expected_control == Status::Ok {
        let written = slots.read_value::<usize>(2);
        assert!(written > 0 && written <= out_len);
    }
}

/// Checks all three `shield_transaction_*_encrypt` exports on `shield` and seals it with
/// Ed25519, returning the live [`LiveEncrypted`] handle.
#[track_caller]
pub(crate) fn check_encrypt_all(signer: &Ed25519Signer, shield: LiveShield) -> LiveEncrypted {
    let malformed_sr25519 = Sr25519Signature { bytes: [0x5A; 64] };
    check_encrypt(
        &shield,
        Scheme::Sr25519,
        &malformed_sr25519.bytes,
        Status::CryptoVerificationFailed,
    );
    let malformed_ecdsa = EcdsaSignature { bytes: [0x5A; 65] };
    check_encrypt(&shield, Scheme::Ecdsa, &malformed_ecdsa.bytes, Status::CryptoVerificationFailed);
    let inner_message = shield.inner_signing_message();
    let ed25519_sig: Ed25519Signature = signer.sign(&inner_message);
    check_encrypt(&shield, Scheme::Ed25519, &ed25519_sig.bytes, Status::Ok);
    LiveEncrypted { shield }
}

/// Checks all three `shield_encrypted_transaction_*_in_place_encode` exports on `encrypted`,
/// consuming it with the valid Ed25519 outer signature.
#[track_caller]
pub(crate) fn check_in_place_all(signer: &Ed25519Signer, encrypted: &LiveEncrypted) {
    let malformed_sr25519 = Sr25519Signature { bytes: [0x5A; 64] };
    check_in_place(
        encrypted,
        Scheme::Sr25519,
        &malformed_sr25519.bytes,
        Status::CryptoVerificationFailed,
    );
    let malformed_ecdsa = EcdsaSignature { bytes: [0x5A; 65] };
    check_in_place(
        encrypted,
        Scheme::Ecdsa,
        &malformed_ecdsa.bytes,
        Status::CryptoVerificationFailed,
    );
    let outer_message = encrypted.outer_signing_message();
    let ed25519_sig: Ed25519Signature = signer.sign(&outer_message);
    check_in_place(encrypted, Scheme::Ed25519, &ed25519_sig.bytes, Status::Ok);
}
