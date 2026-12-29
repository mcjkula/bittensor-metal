//! The null cases of the exports in `bittensor_c::shield::seal`, on the zero frame.

use bittensor_c::shield::seal;
use bittensor_c::status::Status;

use crate::support::{self, Case};

#[test]
fn shield_proof_encode_cases() {
    // SAFETY: `seal::bt_shield_proof_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _, _) -> _>(
            "shield_proof_encode",
            seal::bt_shield_proof_encode,
            &[2, 3, 4, 5, 6],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Null(5), Status::InvalidArgument),
                (Case::Null(6), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn shield_transaction_ed25519_encrypt_cases() {
    // SAFETY: `seal::bt_shield_transaction_ed25519_encrypt` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "shield_transaction_ed25519_encrypt",
            seal::bt_shield_transaction_ed25519_encrypt,
            &[3, 4],
            &[
                (Case::Null(0), Status::InsufficientScratch),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn shield_transaction_sr25519_encrypt_cases() {
    // SAFETY: `seal::bt_shield_transaction_sr25519_encrypt` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "shield_transaction_sr25519_encrypt",
            seal::bt_shield_transaction_sr25519_encrypt,
            &[3, 4],
            &[
                (Case::Null(0), Status::InsufficientScratch),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn shield_transaction_ecdsa_encrypt_cases() {
    // SAFETY: `seal::bt_shield_transaction_ecdsa_encrypt` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "shield_transaction_ecdsa_encrypt",
            seal::bt_shield_transaction_ecdsa_encrypt,
            &[3, 4],
            &[
                (Case::Null(0), Status::InsufficientScratch),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn shield_encrypted_transaction_outer_signing_message_encode_cases() {
    // SAFETY: `seal::bt_shield_encrypted_transaction_outer_signing_message_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_encrypted_transaction_outer_signing_message_encode",
            seal::bt_shield_encrypted_transaction_outer_signing_message_encode,
            &[1, 2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn shield_encrypted_transaction_ed25519_in_place_encode_cases() {
    // SAFETY: `seal::bt_shield_encrypted_transaction_ed25519_in_place_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "shield_encrypted_transaction_ed25519_in_place_encode",
            seal::bt_shield_encrypted_transaction_ed25519_in_place_encode,
            &[2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn shield_encrypted_transaction_sr25519_in_place_encode_cases() {
    // SAFETY: `seal::bt_shield_encrypted_transaction_sr25519_in_place_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "shield_encrypted_transaction_sr25519_in_place_encode",
            seal::bt_shield_encrypted_transaction_sr25519_in_place_encode,
            &[2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn shield_encrypted_transaction_ecdsa_in_place_encode_cases() {
    // SAFETY: `seal::bt_shield_encrypted_transaction_ecdsa_in_place_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "shield_encrypted_transaction_ecdsa_in_place_encode",
            seal::bt_shield_encrypted_transaction_ecdsa_in_place_encode,
            &[2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
            ],
        );
    }
}
