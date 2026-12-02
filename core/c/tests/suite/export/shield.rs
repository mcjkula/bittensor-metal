//! The null and overlap cases of the exports in `c::shield`.

use core::ptr::NonNull;

use c::shield::{
    self, ShieldDecapsulationKey, ShieldEncapsulationKey, ShieldEncryptSeed, ShieldKeygenSeed,
};
use c::slice::{MutSlice, Scratch, Slice};
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation};

mod admission;
mod bind;
mod cursor;
mod seal;
mod view;

/// Bytes of the Shield scratch.
const SCRATCH: usize = shield::bittensor_metal_shield_scratch_len();

/// Bytes a ciphertext adds to its plaintext.
const OVERHEAD: usize = 1146;

/// The plaintext of the valid frames.
const PLAINTEXT: [u8; 16] = [7; 16];

/// Bytes of the ciphertext of [`PLAINTEXT`].
const CIPHERTEXT: usize = PLAINTEXT.len() + OVERHEAD;

/// The key pair of the valid frames.
fn key_pair() -> (ShieldEncapsulationKey, ShieldDecapsulationKey) {
    let seed = ShieldKeygenSeed { key_seed: [1; 32], rejection_seed: [2; 32] };
    let mut scratch = vec![0_u64; SCRATCH.div_ceil(8)];
    let mut encapsulation_key = ShieldEncapsulationKey { bytes: [0; 1184] };
    let mut decapsulation_key = ShieldDecapsulationKey { bytes: [0; 2400] };
    // SAFETY: every argument addresses a buffer of its type that outlives the call.
    let status = unsafe {
        shield::bittensor_metal_shield_keygen(
            Some(NonNull::from(&seed)),
            Scratch { ptr: scratch.as_mut_ptr().cast(), len: SCRATCH },
            Some(NonNull::from(&mut encapsulation_key)),
            Some(NonNull::from(&mut decapsulation_key)),
        )
    };
    assert_eq!(status, Status::Ok);
    (encapsulation_key, decapsulation_key)
}

/// The seed of the valid frames' encryption.
const fn encrypt_seed() -> ShieldEncryptSeed {
    ShieldEncryptSeed { encapsulation_seed: [3; 32], nonce: [4; 24] }
}

/// The ciphertext of [`PLAINTEXT`] under the valid frames' key.
fn ciphertext(encapsulation_key: &ShieldEncapsulationKey) -> Vec<u8> {
    let seed = encrypt_seed();
    let mut scratch = vec![0_u64; SCRATCH.div_ceil(8)];
    let mut output = vec![0_u8; CIPHERTEXT];
    let mut written = 0;
    // SAFETY: as in `key_pair`.
    let status = unsafe {
        shield::bittensor_metal_shield_encrypt(
            Some(NonNull::from(encapsulation_key)),
            Slice { ptr: PLAINTEXT.as_ptr(), len: PLAINTEXT.len() },
            Some(NonNull::from(&seed)),
            Scratch { ptr: scratch.as_mut_ptr().cast(), len: SCRATCH },
            MutSlice { ptr: output.as_mut_ptr(), len: output.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(status, Status::Ok);
    output
}

/// Calls `bittensor_metal_shield_keygen` in `case` on a valid frame: a seed and the scratch it
/// takes.
fn valid_shield_keygen(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(ShieldKeygenSeed { key_seed: [1; 32], rejection_seed: [2; 32] });
    frame.output(SCRATCH);
    frame.outputs::<ShieldEncapsulationKey>(1);
    frame.outputs::<ShieldDecapsulationKey>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            shield::bittensor_metal_shield_keygen(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

/// Calls `bittensor_metal_shield_encapsulation_key_validate` in `case` on a valid frame: a key
/// and the scratch it takes.
fn valid_shield_encapsulation_key_validate(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(key_pair().0);
    frame.output(SCRATCH);
    frame.observe(case, |arguments| {
        // SAFETY: as in `valid_shield_keygen`.
        unsafe {
            shield::bittensor_metal_shield_encapsulation_key_validate(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

/// Calls `bittensor_metal_shield_decapsulation_key_validate` in `case` on a valid frame: a key
/// and the scratch it takes.
fn valid_shield_decapsulation_key_validate(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(key_pair().1);
    frame.output(SCRATCH);
    frame.observe(case, |arguments| {
        // SAFETY: as in `valid_shield_keygen`.
        unsafe {
            shield::bittensor_metal_shield_decapsulation_key_validate(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

/// Calls `bittensor_metal_shield_encrypt` in `case` on a valid frame: a key, a plaintext, a seed,
/// the scratch and the out buffer they take.
fn valid_shield_encrypt(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(key_pair().0);
    frame.input(&PLAINTEXT);
    frame.value(encrypt_seed());
    frame.output(SCRATCH);
    frame.output(CIPHERTEXT);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: as in `valid_shield_keygen`.
        unsafe {
            shield::bittensor_metal_shield_encrypt(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
            )
        }
    })
}

/// Calls `bittensor_metal_shield_unshield` in `case` on a valid frame: a key, a ciphertext under
/// it, the scratch and the out buffer they take.
fn valid_shield_unshield(case: Case) -> Observation {
    let (encapsulation_key, decapsulation_key) = key_pair();
    let ciphertext = ciphertext(&encapsulation_key);
    let mut frame = Frame::EMPTY;
    frame.value(decapsulation_key);
    frame.input(&ciphertext);
    frame.output(SCRATCH);
    frame.output(ciphertext.len());
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: as in `valid_shield_keygen`.
        unsafe {
            shield::bittensor_metal_shield_unshield(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
            )
        }
    })
}

/// Calls `bittensor_metal_shield_ciphertext_size` in `case` on the zero frame.
fn shield_ciphertext_size(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_shield_ciphertext_size` touches caller memory only through its arguments, as every export
    // does, within a region of the frame, and the case names its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            shield::bittensor_metal_shield_ciphertext_size,
            &[1],
            case,
        )
    }
}

#[test]
fn shield_ciphertext_size_returns_invalid_argument_for_a_null_out_required() {
    assert_eq!(shield_ciphertext_size(Case::Null(1)), support::untouched(Status::InvalidArgument));
}

#[test]
fn valid_shield_keygen_cases() {
    support::assert_untouched(
        "valid_shield_keygen",
        valid_shield_keygen,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn shield_keygen_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_shield_keygen(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_shield_encapsulation_key_validate_cases() {
    support::assert_untouched(
        "valid_shield_encapsulation_key_validate",
        valid_shield_encapsulation_key_validate,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn shield_encapsulation_key_validate_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_shield_encapsulation_key_validate(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_shield_decapsulation_key_validate_cases() {
    support::assert_untouched(
        "valid_shield_decapsulation_key_validate",
        valid_shield_decapsulation_key_validate,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn shield_decapsulation_key_validate_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_shield_decapsulation_key_validate(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_shield_encrypt_cases() {
    support::assert_untouched(
        "valid_shield_encrypt",
        valid_shield_encrypt,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn shield_encrypt_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_shield_encrypt(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_shield_unshield_cases() {
    support::assert_untouched(
        "valid_shield_unshield",
        valid_shield_unshield,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 4 }, Status::OverlappingRanges),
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

#[test]
fn shield_unshield_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_shield_unshield(Case::Present).status(), Status::Ok);
}
