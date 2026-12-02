//! The null cases of the exports in `c::shield::cursor`, on the zero frame.

use c::shield::cursor;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn shield_transaction_outer_extension_value_cursor_init_cases() {
    // SAFETY: `cursor::bittensor_metal_shield_transaction_outer_extension_value_cursor_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_outer_extension_value_cursor_init",
            cursor::bittensor_metal_shield_transaction_outer_extension_value_cursor_init,
            &[2],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(2), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_implicit_value_cursor_init_cases() {
    // SAFETY: `cursor::bittensor_metal_shield_transaction_outer_implicit_value_cursor_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_outer_implicit_value_cursor_init",
            cursor::bittensor_metal_shield_transaction_outer_implicit_value_cursor_init,
            &[2],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(2), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_encrypted_transaction_outer_call_value_cursor_init_cases() {
    // SAFETY: `cursor::bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_encrypted_transaction_outer_call_value_cursor_init",
            cursor::bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_type_path_cursor_type_init_cases() {
    // SAFETY: `cursor::bittensor_metal_shield_transaction_outer_type_path_cursor_type_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_outer_type_path_cursor_type_init",
            cursor::bittensor_metal_shield_transaction_outer_type_path_cursor_type_init,
            &[2],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(2), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_encrypted_transaction_outer_call_type_path_cursor_type_init_cases() {
    // SAFETY: `cursor::bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_encrypted_transaction_outer_call_type_path_cursor_type_init",
            cursor::bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init,
            &[2],
            &[
        (Case::Null(0), Status::InvalidArgument),
        (Case::Null(2), Status::InvalidArgument),
        ],
        );
    }
}

#[test]
fn shield_transaction_type_path_cursor_next_cases() {
    // SAFETY: `cursor::bittensor_metal_shield_transaction_type_path_cursor_next` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_type_path_cursor_next",
            cursor::bittensor_metal_shield_transaction_type_path_cursor_next,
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
fn shield_transaction_value_cursor_next_cases() {
    // SAFETY: `cursor::bittensor_metal_shield_transaction_value_cursor_next` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_value_cursor_next",
            cursor::bittensor_metal_shield_transaction_value_cursor_next,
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
fn shield_transaction_value_cursor_next_many_cases() {
    // SAFETY: `cursor::bittensor_metal_shield_transaction_value_cursor_next_many` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "shield_transaction_value_cursor_next_many",
            cursor::bittensor_metal_shield_transaction_value_cursor_next_many,
            &[1, 2, 3],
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
fn shield_transaction_value_cursor_skip_cases() {
    // SAFETY: `cursor::bittensor_metal_shield_transaction_value_cursor_skip` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_transaction_value_cursor_skip",
            cursor::bittensor_metal_shield_transaction_value_cursor_skip,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}
