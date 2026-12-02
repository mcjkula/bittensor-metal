//! Lengths past the count SCALE holds, which a 64-bit caller can lend.

use super::*;

/// Past the count SCALE holds, so that every export rejects it before reading.
const TOO_LONG: usize = 1 << 32;

#[test]
fn lengths_past_u32_are_rejected_before_anything_is_read() {
    let backing = [MARKER_WORD; 4];
    let key = sequential().hotkey;
    let index = NetUidStorageIndex { value: 42 };
    let long_uids = UidSlice { ptr: backing.as_ptr().cast(), len: TOO_LONG };
    let long_values = WeightSlice { ptr: backing.as_ptr().cast(), len: TOO_LONG };
    let long_salt = U16Slice { ptr: backing.as_ptr(), len: TOO_LONG };
    let no_uids = UidSlice { ptr: ptr::null(), len: 0 };
    let no_values = WeightSlice { ptr: ptr::null(), len: 0 };
    let no_salt = U16Slice { ptr: ptr::null(), len: 0 };
    let cases = [
        (long_uids, long_values, no_salt),
        (long_uids, no_values, no_salt),
        (no_uids, no_values, long_salt),
    ];
    for (uids, values, salt) in cases {
        let mut output = [MARKER; hash::BLAKE2_256_BYTES];
        // SAFETY: the export rejects each length before it reads the elements.
        let status = unsafe {
            bittensor_metal_subtensor_weights_commit_hash(
                Some(NonNull::from(&key)),
                Some(NonNull::from(&index)),
                uids,
                values,
                salt,
                VERSION_KEY,
                Some(NonNull::from(&mut output)),
            )
        };
        assert_eq!(status, Status::InvalidArgument);
        assert_eq!(output, [MARKER; hash::BLAKE2_256_BYTES]);
    }
    let mut scratch = [MARKER; weights::DERIVE_SCRATCH_BYTES];
    let mut count: usize = 0x1234;
    let carriers = Carriers {
        uids: long_uids,
        values: long_values,
        constraint: ptr::from_ref(&OPEN),
        scratch: Scratch { ptr: scratch.as_mut_ptr(), len: weights::DERIVE_SCRATCH_BYTES },
        out_uids: UidMutSlice { ptr: ptr::null_mut(), len: 0 },
        out_values: WeightMutSlice { ptr: ptr::null_mut(), len: 0 },
        count: &raw mut count,
    };
    // SAFETY: the export rejects the lengths before it reads the elements.
    assert_eq!(unsafe { carriers.derive() }, Status::InvalidArgument);
    assert_eq!(count, 0x1234);
    assert_eq!(scratch, [MARKER; weights::DERIVE_SCRATCH_BYTES]);
}
