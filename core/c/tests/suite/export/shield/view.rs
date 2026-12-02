//! The null cases of the exports in `c::shield::view`, on the zero frame.

use c::shield::view;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn shield_transaction_inner_account_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_inner_account` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_inner_account",
            view::bittensor_metal_shield_transaction_inner_account,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_account_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_account` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_account",
            view::bittensor_metal_shield_transaction_outer_account,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_call_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_call` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_call",
            view::bittensor_metal_shield_transaction_outer_call,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_encoded_header_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_encoded_header` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_encoded_header",
            view::bittensor_metal_shield_transaction_outer_encoded_header,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_block_hash_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_block_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_block_hash",
            view::bittensor_metal_shield_transaction_outer_block_hash,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_parent_hash_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_parent_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_parent_hash",
            view::bittensor_metal_shield_transaction_outer_parent_hash,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_state_root_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_state_root` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_state_root",
            view::bittensor_metal_shield_transaction_outer_state_root,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_extrinsics_root_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_extrinsics_root` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_extrinsics_root",
            view::bittensor_metal_shield_transaction_outer_extrinsics_root,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_number_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_number` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_number",
            view::bittensor_metal_shield_transaction_outer_number,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_period_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_period` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_period",
            view::bittensor_metal_shield_transaction_outer_period,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_death_exclusive_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_death_exclusive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_death_exclusive",
            view::bittensor_metal_shield_transaction_outer_death_exclusive,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_next_key_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_next_key` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_next_key",
            view::bittensor_metal_shield_transaction_next_key,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_next_key_expires_at_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_next_key_expires_at` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_next_key_expires_at",
            view::bittensor_metal_shield_transaction_next_key_expires_at,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_extension_count_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_extension_count` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_extension_count",
            view::bittensor_metal_shield_transaction_outer_extension_count,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_extension_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_outer_extension` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_outer_extension",
            view::bittensor_metal_shield_transaction_outer_extension,
            &[2],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(2), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_inner_signing_message_encode_cases() {
    // SAFETY: `view::bittensor_metal_shield_transaction_inner_signing_message_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_inner_signing_message_encode",
            view::bittensor_metal_shield_transaction_inner_signing_message_encode,
            &[1, 2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
            ],
        );
    }
}
