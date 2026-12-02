//! The null and overlap cases of the exports in `c::timelock::encryption`.

use c::status::Status;
use c::timelock::{
    self, DrandPublicKey, DrandPulse, DrandRandomness, DrandSignature, EncryptionEntropy,
    encryption,
};

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation};

/// Calls `bittensor_metal_timelock_decrypt` in `case` on a valid frame: a pulse, a ciphertext and
/// the scratch it takes.
fn valid_timelock_decrypt(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(DrandPulse {
        public_key: DrandPublicKey { bytes: [0; 96] },
        signature: DrandSignature { bytes: [0; 48] },
        round: 1000,
        randomness: DrandRandomness { bytes: [0; 32] },
    });
    frame.input(&[0; 246]);
    frame.output(timelock::bittensor_metal_timelock_decrypt_scratch_len());
    frame.output(256);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encryption::bittensor_metal_timelock_decrypt(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
            )
        }
    })
}

#[test]
fn timelock_decrypt_returns_timelock_malformed_on_a_valid_frame() {
    assert_eq!(valid_timelock_decrypt(Case::Present).status(), Status::TimelockMalformed);
}

#[test]
fn timelock_decrypt_cases() {
    // SAFETY: `encryption::bittensor_metal_timelock_decrypt` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "timelock_decrypt",
            encryption::bittensor_metal_timelock_decrypt,
            &[2, 3, 4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn valid_timelock_decrypt_cases() {
    support::assert_untouched(
        "valid_timelock_decrypt",
        valid_timelock_decrypt,
        &[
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

/// Calls `bittensor_metal_timelock_encrypt` in `case` on a valid frame: a public key, a message and
/// the scratch it takes.
fn valid_timelock_encrypt(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(DrandPublicKey { bytes: [0; 96] });
    frame.input(&[0x42, 0x43]);
    frame.scalar();
    frame.value(EncryptionEntropy { scalar_le: [1; 32], aes_key: [1; 32], nonce: [1; 12] });
    frame.output(timelock::bittensor_metal_timelock_scratch_len());
    frame.output(256);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encryption::bittensor_metal_timelock_encrypt(
                arguments.get(0),
                arguments.get(1),
                1000,
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
                arguments.get(6),
            )
        }
    })
}

#[test]
fn timelock_encrypt_returns_timelock_malformed_on_a_valid_frame() {
    assert_eq!(valid_timelock_encrypt(Case::Present).status(), Status::TimelockMalformed);
}

#[test]
fn timelock_encrypt_cases() {
    // SAFETY: `encryption::bittensor_metal_timelock_encrypt` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _, _) -> _>(
            "timelock_encrypt",
            encryption::bittensor_metal_timelock_encrypt,
            &[4, 5, 6],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Null(5), Status::InvalidArgument),
                (Case::Null(6), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn valid_timelock_encrypt_cases() {
    support::assert_untouched(
        "valid_timelock_encrypt",
        valid_timelock_encrypt,
        &[
            (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_timelock_pulse_verify` in `case` on a valid frame: a pulse and the
/// scratch it takes.
fn valid_timelock_pulse_verify(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(DrandPublicKey { bytes: [0; 96] });
    frame.value(DrandSignature { bytes: [0; 48] });
    frame.scalar();
    frame.value(DrandRandomness { bytes: [0; 32] });
    frame.output(timelock::bittensor_metal_timelock_pulse_scratch_len());
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encryption::bittensor_metal_timelock_pulse_verify(
                arguments.get(0),
                arguments.get(1),
                1000,
                arguments.get(3),
                arguments.get(4),
            )
        }
    })
}

#[test]
fn timelock_pulse_verify_returns_timelock_malformed_on_a_valid_frame() {
    assert_eq!(valid_timelock_pulse_verify(Case::Present).status(), Status::TimelockMalformed);
}

#[test]
fn timelock_pulse_verify_cases() {
    // SAFETY: `encryption::bittensor_metal_timelock_pulse_verify` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "timelock_pulse_verify",
            encryption::bittensor_metal_timelock_pulse_verify,
            &[4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn valid_timelock_pulse_verify_cases() {
    support::assert_untouched(
        "valid_timelock_pulse_verify",
        valid_timelock_pulse_verify,
        &[
            (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
        ],
    );
}
