//! The null cases of the exports in `bittensor_c::shield::cursor`, on the zero frame.

use bittensor_c::shield::cursor;
use bittensor_c::status::Status;

use crate::support::{self, Case};

#[test]
fn shield_transaction_outer_extension_value_cursor_init_cases() {
    // SAFETY: `cursor::bt_shield_transaction_outer_extension_value_cursor_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_outer_extension_value_cursor_init",
            cursor::bt_shield_transaction_outer_extension_value_cursor_init,
            &[2],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(2), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_implicit_value_cursor_init_cases() {
    // SAFETY: `cursor::bt_shield_transaction_outer_implicit_value_cursor_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_outer_implicit_value_cursor_init",
            cursor::bt_shield_transaction_outer_implicit_value_cursor_init,
            &[2],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(2), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_encrypted_transaction_outer_call_value_cursor_init_cases() {
    // SAFETY: `cursor::bt_shield_encrypted_transaction_outer_call_value_cursor_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "shield_encrypted_transaction_outer_call_value_cursor_init",
            cursor::bt_shield_encrypted_transaction_outer_call_value_cursor_init,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_transaction_outer_type_path_cursor_type_init_cases() {
    // SAFETY: `cursor::bt_shield_transaction_outer_type_path_cursor_type_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_transaction_outer_type_path_cursor_type_init",
            cursor::bt_shield_transaction_outer_type_path_cursor_type_init,
            &[2],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(2), Status::InvalidArgument)],
        );
    }
}

#[test]
fn shield_encrypted_transaction_outer_call_type_path_cursor_type_init_cases() {
    // SAFETY: `cursor::bt_shield_encrypted_transaction_outer_call_type_path_cursor_type_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "shield_encrypted_transaction_outer_call_type_path_cursor_type_init",
            cursor::bt_shield_encrypted_transaction_outer_call_type_path_cursor_type_init,
            &[2],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(2), Status::InvalidArgument)],
        );
    }
}
