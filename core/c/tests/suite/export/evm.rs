//! The null and overlap cases of the exports in `c::evm`.

use c::evm;
use c::scale::U256;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation};

mod transaction;

#[test]
fn evm_access_list_encode_cases() {
    // SAFETY: `evm::bittensor_metal_evm_access_list_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "evm_access_list_encode",
            evm::bittensor_metal_evm_access_list_encode,
            &[3, 4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn evm_account_id_from_h160_cases() {
    // SAFETY: `evm::bittensor_metal_evm_account_id_from_h160` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "evm_account_id_from_h160",
            evm::bittensor_metal_evm_account_id_from_h160,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn evm_association_message_hash_cases() {
    // SAFETY: `evm::bittensor_metal_evm_association_message_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "evm_association_message_hash",
            evm::bittensor_metal_evm_association_message_hash,
            &[2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn evm_association_recover_cases() {
    // SAFETY: `evm::bittensor_metal_evm_association_recover` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "evm_association_recover",
            evm::bittensor_metal_evm_association_recover,
            &[3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn evm_association_sign_cases() {
    // SAFETY: `evm::bittensor_metal_evm_association_sign` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "evm_association_sign",
            evm::bittensor_metal_evm_association_sign,
            &[3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn evm_h160_from_private_key_cases() {
    // SAFETY: `evm::bittensor_metal_evm_h160_from_private_key` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "evm_h160_from_private_key",
            evm::bittensor_metal_evm_h160_from_private_key,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn evm_h160_from_public_key_cases() {
    // SAFETY: `evm::bittensor_metal_evm_h160_from_public_key` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "evm_h160_from_public_key",
            evm::bittensor_metal_evm_h160_from_public_key,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

/// Calls `bittensor_metal_evm_u256_from_big_endian` in `case` on a valid frame: a 32-byte value.
fn valid_evm_u256_from_big_endian(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.input(&[1; 32]);
    frame.outputs::<U256>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe { evm::bittensor_metal_evm_u256_from_big_endian(arguments.get(0), arguments.get(1)) }
    })
}

#[test]
fn evm_u256_from_big_endian_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_evm_u256_from_big_endian(Case::Present).status(), Status::Ok);
}

#[test]
fn evm_u256_from_big_endian_cases() {
    // SAFETY: `evm::bittensor_metal_evm_u256_from_big_endian` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "evm_u256_from_big_endian",
            evm::bittensor_metal_evm_u256_from_big_endian,
            &[1],
            &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
        );
    }
}

#[test]
fn evm_u256_from_big_endian_returns_overlapping_ranges_when_out_value_le_overlaps_value_be() {
    assert_eq!(
        valid_evm_u256_from_big_endian(Case::Overlap { moved: 1, onto: 0 }),
        support::untouched(Status::OverlappingRanges)
    );
}
