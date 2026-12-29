//! The null cases of the exports in `bittensor_c::shield::view`, on the zero frame.

use bittensor_c::shield::view;
use bittensor_c::status::Status;

use crate::support::{self, Case};

#[test]
fn shield_transaction_inner_account_cases() {
    // SAFETY: `view::bt_shield_transaction_inner_account` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_inner_account",
            view::bt_shield_transaction_inner_account,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_account_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_account` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_account",
            view::bt_shield_transaction_outer_account,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_call_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_call` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_call",
            view::bt_shield_transaction_outer_call,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_encoded_header_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_encoded_header` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_encoded_header",
            view::bt_shield_transaction_outer_encoded_header,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_block_hash_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_block_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_block_hash",
            view::bt_shield_transaction_outer_block_hash,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_parent_hash_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_parent_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_parent_hash",
            view::bt_shield_transaction_outer_parent_hash,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_state_root_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_state_root` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_state_root",
            view::bt_shield_transaction_outer_state_root,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_extrinsics_root_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_extrinsics_root` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_extrinsics_root",
            view::bt_shield_transaction_outer_extrinsics_root,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_number_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_number` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_number",
            view::bt_shield_transaction_outer_number,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_period_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_period` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_period",
            view::bt_shield_transaction_outer_period,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_death_exclusive_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_death_exclusive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_death_exclusive",
            view::bt_shield_transaction_outer_death_exclusive,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_next_key_cases() {
    // SAFETY: `view::bt_shield_transaction_next_key` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_next_key",
            view::bt_shield_transaction_next_key,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_next_key_expires_at_cases() {
    // SAFETY: `view::bt_shield_transaction_next_key_expires_at` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_next_key_expires_at",
            view::bt_shield_transaction_next_key_expires_at,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_extension_count_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_extension_count` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_outer_extension_count",
            view::bt_shield_transaction_outer_extension_count,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_extension_cases() {
    // SAFETY: `view::bt_shield_transaction_outer_extension` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_outer_extension",
            view::bt_shield_transaction_outer_extension,
            &[2],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(2), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_inner_signing_message_encode_cases() {
    // SAFETY: `view::bt_shield_transaction_inner_signing_message_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_inner_signing_message_encode",
            view::bt_shield_transaction_inner_signing_message_encode,
            &[1, 2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
            ],
        );
    }
}
