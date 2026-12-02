//! The weights payload exports, and the mirrors of the header's uid and weight slices.

use core::ptr::{self, NonNull};

use timelock::weights_tlock::{self, DecodeError, EncodeError, LengthError};
use weight_types::{Uid, Weight};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::range::Extent;
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

/// Uids a caller lends (`BittensorMetalUidSlice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct UidSlice {
    /// The first uid; null when `len` is zero.
    pub ptr: *const Uid,
    /// The number of uids.
    pub len: usize,
}

/// Room for uids a caller lends (`BittensorMetalUidMutSlice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct UidMutSlice {
    /// The first slot; null when `len` is zero.
    pub ptr: *mut Uid,
    /// The number of slots.
    pub len: usize,
}

/// Weights a caller lends (`BittensorMetalWeightSlice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct WeightSlice {
    /// The first weight; null when `len` is zero.
    pub ptr: *const Weight,
    /// The number of weights.
    pub len: usize,
}

/// Room for weights a caller lends (`BittensorMetalWeightMutSlice`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct WeightMutSlice {
    /// The first slot; null when `len` is zero.
    pub ptr: *mut Weight,
    /// The number of slots.
    pub len: usize,
}

const _: () = assert!(
    size_of::<UidSlice>() == 2 * size_of::<usize>()
        && align_of::<UidSlice>() == align_of::<usize>()
        && size_of::<UidMutSlice>() == 2 * size_of::<usize>()
        && align_of::<UidMutSlice>() == align_of::<usize>()
        && size_of::<WeightSlice>() == 2 * size_of::<usize>()
        && align_of::<WeightSlice>() == align_of::<usize>()
        && size_of::<WeightMutSlice>() == 2 * size_of::<usize>()
        && align_of::<WeightMutSlice>() == align_of::<usize>(),
    "uid and weight slices cross as a pointer and a length"
);

/// The inputs of one encoding, as the export receives them.
#[derive(Clone, Copy)]
struct Encoding {
    /// The hotkey.
    hotkey: Option<NonNull<AccountId32>>,
    /// The uids.
    uids: UidSlice,
    /// The weights.
    values: WeightSlice,
    /// The version key.
    version_key: u64,
}

/// The out-parameters of one decoding.
#[derive(Clone, Copy)]
struct Decoded {
    /// The hotkey.
    hotkey: Option<NonNull<*const AccountId32>>,
    /// The number of uids.
    uid_count: Option<NonNull<usize>>,
    /// The number of weights.
    value_count: Option<NonNull<usize>>,
    /// The version key.
    version_key: Option<NonNull<u64>>,
}

/// Encodes the weights payload of `hotkey`, `uids`, `values` and `version_key`.
///
/// The payload goes to the start of `out` and its length to `out_written`; on a short `out` only
/// `out_written` changes, to the length of the payload.
///
/// # Safety
///
/// `hotkey`, when not null, is valid for a read; `uids` and `values` describe readable caller
/// memory; `out` describes writable caller memory; `out_written`, when not null, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_timelock_weights_payload_encode(
    hotkey: Option<NonNull<AccountId32>>,
    uids: UidSlice,
    values: WeightSlice,
    version_key: u64,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode(&Encoding { hotkey, uids, values, version_key }, output, output_written)
    })
}

/// [`bittensor_metal_timelock_weights_payload_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_timelock_weights_payload_encode`].
unsafe fn encode(
    call: &Encoding,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let Encoding { hotkey, uids, values, version_key } = *call;
    let written = admission::admitted(out_written)?;
    let hotkey = admission::admitted(hotkey)?;
    admission::admitted_elements(uids.ptr, uids.len)?;
    admission::admitted_elements(values.ptr, values.len)?;
    let _: Option<_> = output.extent().range().map_err(Status::extent)?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(written))],
        [
            Extent::pointee(Some(hotkey)),
            Extent::elements(uids.ptr, uids.len),
            Extent::elements(values.ptr, values.len),
        ],
    )?;
    // SAFETY: the uids are admitted, and the caller guarantees they are readable for the call.
    let uids = unsafe { admission::admitted_slice(uids.ptr, uids.len) }?;
    // SAFETY: as above, for the weights.
    let values = unsafe { admission::admitted_slice(values.ptr, values.len) }?;
    // SAFETY: the pointer is admitted, the carrier needs no alignment, and the caller guarantees
    // the read; nothing writes it during the call.
    let AccountId32 { bytes: key } = unsafe { hotkey.as_ref() };
    let required = match weights_tlock::encode_into(key, uids, values, version_key, &mut []) {
        Ok(len) => len,
        Err(EncodeError::InvalidLength(LengthError::CountMismatch { uids: _, values: _ })) => {
            return Err(Status::SubtensorWeightVecNotEqualSize);
        }
        Err(EncodeError::InvalidLength(LengthError::TooLong)) => {
            return Err(Status::InvalidArgument);
        }
        Err(EncodeError::OutputTooSmall { required }) => required,
    };
    if output.len < required {
        // SAFETY: the pointer is admitted, separated from the other buffers, and the caller
        // guarantees it is valid for a write.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the caller guarantees `out` is valid and exclusively lent for the call, and holds
    // `required` bytes.
    let payload = unsafe { admission::output_zeroed(output, required, separated) }?;
    let len = weights_tlock::encode_into(key, uids, values, version_key, payload)
        .map_err(|_failure| Status::OutputTooSmall)?;
    // SAFETY: as above.
    unsafe { admission::put(written, len) };
    Ok(())
}

/// Decodes the weights payload `payload`.
///
/// Its uids go into `out_uids`, its weights into `out_values`, their numbers into
/// `out_uid_count` and `out_value_count`, its version key into `out_version_key`, and into
/// `out_hotkey` its hotkey inside `payload`, or null for the legacy form. On short outputs only
/// the two counts change, to the numbers of uids and weights.
///
/// # Safety
///
/// `payload` describes readable caller memory; `out_uids` and `out_values` describe writable
/// caller memory; every other out-parameter, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_timelock_weights_payload_decode(
    payload: Slice,
    output_hotkey: Option<NonNull<*const AccountId32>>,
    output_uids: UidMutSlice,
    output_values: WeightMutSlice,
    output_uid_count: Option<NonNull<usize>>,
    output_value_count: Option<NonNull<usize>>,
    output_version_key: Option<NonNull<u64>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        decode(
            payload,
            output_uids,
            output_values,
            &Decoded {
                hotkey: output_hotkey,
                uid_count: output_uid_count,
                value_count: output_value_count,
                version_key: output_version_key,
            },
        )
    })
}

/// [`bittensor_metal_timelock_weights_payload_decode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_timelock_weights_payload_decode`].
unsafe fn decode(
    payload: Slice,
    out_uids: UidMutSlice,
    out_values: WeightMutSlice,
    decoded: &Decoded,
) -> Result<(), Status> {
    let hotkey = admission::admitted(decoded.hotkey)?;
    let uid_count = admission::admitted(decoded.uid_count)?;
    let value_count = admission::admitted(decoded.value_count)?;
    let version_key = admission::admitted(decoded.version_key)?;
    let separated = admission::separate(
        [
            Extent::pointee(Some(hotkey)),
            Extent::elements(out_uids.ptr.cast_const(), out_uids.len),
            Extent::elements(out_values.ptr.cast_const(), out_values.len),
            Extent::pointee(Some(uid_count)),
            Extent::pointee(Some(value_count)),
            Extent::pointee(Some(version_key)),
        ],
        [payload.extent()],
    )?;
    // SAFETY: the caller guarantees `payload` is valid for the call.
    let bytes = unsafe { admission::input(payload) }?;
    admission::admitted_elements(out_uids.ptr.cast_const(), out_uids.len)?;
    admission::admitted_elements(out_values.ptr.cast_const(), out_values.len)?;
    let (uids_needed, values_needed) = match weights_tlock::decode(bytes, &mut [], &mut []) {
        Ok(read) => (read.uids.len(), read.values.len()),
        Err(DecodeError::OutputTooSmall { uid_count: uids_needed, value_count: values_needed }) => {
            (uids_needed, values_needed)
        }
        Err(
            DecodeError::MalformedUids(_)
            | DecodeError::MalformedValues(_)
            | DecodeError::UnexpectedEnd
            | DecodeError::UnexpectedTrailingBytes,
        ) => return Err(Status::TimelockMalformed),
    };
    if out_uids.len < uids_needed || out_values.len < values_needed {
        // SAFETY: the pointers are admitted, separated from the other buffers, and the caller
        // guarantees they are valid for a write.
        unsafe { admission::put(uid_count, uids_needed) };
        // SAFETY: as above.
        unsafe { admission::put(value_count, values_needed) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the slots are admitted and separated, the caller guarantees they are writable, and
    // zero is a valid `Uid`.
    let uids =
        unsafe { admission::zeroed_mut_slice(out_uids.ptr, out_uids.len, uids_needed, separated) }?;
    // SAFETY: as above, for `Weight`.
    let values = unsafe {
        admission::zeroed_mut_slice(out_values.ptr, out_values.len, values_needed, separated)
    }?;
    let read =
        weights_tlock::decode(bytes, uids, values).map_err(|_failure| Status::TimelockMalformed)?;
    let key = match read.hotkey {
        Some(key) => ptr::from_ref(key).cast::<AccountId32>(),
        None => ptr::null(),
    };
    // SAFETY: the pointers are admitted, separated from the other buffers, and the caller
    // guarantees they are valid for a write.
    unsafe { admission::put(hotkey, key) };
    // SAFETY: as above.
    unsafe { admission::put(uid_count, read.uids.len()) };
    // SAFETY: as above.
    unsafe { admission::put(value_count, read.values.len()) };
    // SAFETY: as above.
    unsafe { admission::put(version_key, read.version_key) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use vectors::foreign;
    use vectors::table::Table;

    use super::*;

    const MARKER: u8 = 0xA5;
    const UNTOUCHED: usize = 0xA5A5;
    /// The length of the `current` payload of the foreign table.
    const PAYLOAD_BYTES: usize = 55;
    const VERSION_KEY: u64 = 72_623_859_790_382_856;
    const UIDS: [Uid; 3] = [Uid { value: 1 }, Uid { value: 257 }, Uid { value: 65535 }];
    const VALUES: [Weight; 3] =
        [Weight { value: 0 }, Weight { value: 32768 }, Weight { value: 65535 }];
    /// Uneven weights conformance fixture: one uid, two weights.
    static UNEVEN: [u8; 49] = [
        0x80, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
        0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x11,
        0x11, 0x11, 0x11, 0x04, 0x07, 0x00, 0x08, 0x09, 0x00, 0x0B, 0x00, 0x08, 0x07, 0x06, 0x05,
        0x04, 0x03, 0x02, 0x01,
    ];

    /// One encoding that admission or the core rejects.
    struct Rejected {
        hotkey: Option<NonNull<AccountId32>>,
        elements: Elements,
        expected: Status,
    }

    /// The uids and weights of one encoding.
    #[derive(Clone, Copy)]
    struct Elements {
        uids: UidSlice,
        values: WeightSlice,
    }

    /// The uid slots of one decoding that admission rejects.
    struct Refused {
        uids: UidMutSlice,
        expected: Status,
    }

    /// What one decoding left in its out-parameters.
    struct Outputs {
        hotkey: *const AccountId32,
        uids: [Uid; 4],
        values: [Weight; 4],
        uid_count: usize,
        value_count: usize,
        version_key: u64,
    }

    fn table_bytes<const N: usize>(table: Table, wanted: &str, field: &str) -> [u8; N] {
        let row = table
            .rows()
            .find(|row| row.get("id").is_some_and(|id| id.as_str() == wanted))
            .expect("the table has the row");
        row.get(field)
            .expect("the row has the field")
            .parse_bytes()
            .expect("the cell holds the bytes")
    }

    fn hotkey() -> AccountId32 {
        AccountId32 { bytes: table_bytes(foreign::WEIGHTS_TLOCK_PAYLOAD, "current", "hotkey") }
    }

    fn encode_with(
        hotkey: Option<NonNull<AccountId32>>,
        elements: &Elements,
        output: MutSlice,
        written: &mut usize,
    ) -> Status {
        let Elements { uids, values } = *elements;
        // SAFETY: every carrier is valid or null, and the test chooses which buffers overlap.
        unsafe {
            bittensor_metal_timelock_weights_payload_encode(
                hotkey,
                uids,
                values,
                VERSION_KEY,
                output,
                Some(NonNull::from(written)),
            )
        }
    }

    fn vector_elements() -> Elements {
        Elements {
            uids: UidSlice { ptr: UIDS.as_ptr(), len: 3 },
            values: WeightSlice { ptr: VALUES.as_ptr(), len: 3 },
        }
    }

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    fn decode_into(payload: Slice, uid_room: usize, value_room: usize) -> (Status, Outputs) {
        let mut outputs = Outputs {
            hotkey: ptr::without_provenance(1),
            uids: [Uid { value: 0xA5A5 }; 4],
            values: [Weight { value: 0xA5A5 }; 4],
            uid_count: UNTOUCHED,
            value_count: UNTOUCHED,
            version_key: 0xC7C7,
        };
        let uids = UidMutSlice { ptr: outputs.uids.as_mut_ptr(), len: uid_room };
        let values = WeightMutSlice { ptr: outputs.values.as_mut_ptr(), len: value_room };
        // SAFETY: every carrier is valid and distinct.
        let status = unsafe {
            bittensor_metal_timelock_weights_payload_decode(
                payload,
                Some(NonNull::from(&mut outputs.hotkey)),
                uids,
                values,
                Some(NonNull::from(&mut outputs.uid_count)),
                Some(NonNull::from(&mut outputs.value_count)),
                Some(NonNull::from(&mut outputs.version_key)),
            )
        };
        (status, outputs)
    }

    #[test]
    fn the_foreign_payload_encodes_and_a_short_output_reports_its_length() {
        let expected: [u8; PAYLOAD_BYTES] =
            table_bytes(foreign::WEIGHTS_TLOCK_PAYLOAD, "current", "scale");
        let key = hotkey();
        let mut output = [MARKER; 64];
        let mut written = UNTOUCHED;
        let room = MutSlice { ptr: output.as_mut_ptr(), len: 64 };
        assert_eq!(
            encode_with(Some(NonNull::from(&key)), &vector_elements(), room, &mut written),
            Status::Ok
        );
        assert_eq!(written, PAYLOAD_BYTES);
        assert_eq!(output[..PAYLOAD_BYTES], expected);
        let mut short = [MARKER; PAYLOAD_BYTES - 1];
        let short_room = MutSlice { ptr: short.as_mut_ptr(), len: short.len() };
        let mut required = UNTOUCHED;
        assert_eq!(
            encode_with(Some(NonNull::from(&key)), &vector_elements(), short_room, &mut required),
            Status::OutputTooSmall
        );
        assert_eq!(required, PAYLOAD_BYTES);
        assert_eq!(short, [MARKER; PAYLOAD_BYTES - 1]);
    }

    #[test]
    fn encoding_rejects_uneven_null_misaligned_and_overlapping_inputs() {
        let key = hotkey();
        let mut storage = [0_u16; 40];
        let base = storage.as_mut_ptr().cast::<u8>();
        let output = MutSlice { ptr: base, len: 64 };
        let Elements { uids, values } = vector_elements();
        let key_at = Some(NonNull::from(&key));
        let uneven = Elements { uids, values: WeightSlice { ptr: VALUES.as_ptr(), len: 2 } };
        let null_uids = Elements { uids: UidSlice { ptr: ptr::null(), len: 1 }, values };
        let misaligned = Elements {
            uids: UidSlice { ptr: base.wrapping_add(65).cast_const().cast(), len: 1 },
            values,
        };
        let overlapping = Elements {
            uids: UidSlice { ptr: base.wrapping_add(62).cast_const().cast(), len: 2 },
            values,
        };
        let none = Elements {
            uids: UidSlice { ptr: ptr::null(), len: 0 },
            values: WeightSlice { ptr: ptr::null(), len: 0 },
        };
        let cases = [
            Rejected {
                hotkey: key_at,
                elements: uneven,
                expected: Status::SubtensorWeightVecNotEqualSize,
            },
            Rejected { hotkey: key_at, elements: null_uids, expected: Status::InvalidArgument },
            Rejected { hotkey: key_at, elements: misaligned, expected: Status::MisalignedBuffer },
            Rejected { hotkey: key_at, elements: overlapping, expected: Status::OverlappingRanges },
            Rejected {
                hotkey: None,
                elements: vector_elements(),
                expected: Status::InvalidArgument,
            },
            Rejected {
                hotkey: NonNull::new(base.wrapping_add(32).cast()),
                elements: none,
                expected: Status::OverlappingRanges,
            },
        ];
        for case in cases {
            let mut written = UNTOUCHED;
            let before = storage;
            assert_eq!(
                encode_with(case.hotkey, &case.elements, output, &mut written),
                case.expected
            );
            assert_eq!(storage, before);
            assert_eq!(written, UNTOUCHED);
        }
    }

    #[test]
    fn decoding_reports_independent_required_counts() {
        let (short_status, short) = decode_into(lent(&UNEVEN), 0, 0);
        assert_eq!(short_status, Status::OutputTooSmall);
        assert_eq!((short.uid_count, short.value_count), (1, 2));
        assert_eq!(short.hotkey, ptr::without_provenance(1));
        assert_eq!(short.version_key, 0xC7C7);
        assert_eq!(short.uids, [Uid { value: 0xA5A5 }; 4]);
        let (status, outputs) = decode_into(lent(&UNEVEN), 1, 2);
        assert_eq!(status, Status::Ok);
        assert_eq!(outputs.uids[..2], [Uid { value: 7 }, Uid { value: 0xA5A5 }]);
        assert_eq!(
            outputs.values[..3],
            [Weight { value: 9 }, Weight { value: 11 }, Weight { value: 0xA5A5 }]
        );
        assert_eq!(outputs.version_key, 0x0102_0304_0506_0708);
        assert_eq!(outputs.hotkey, ptr::from_ref(&UNEVEN[1]).cast());
    }

    #[test]
    fn the_foreign_payloads_decode_with_and_without_a_hotkey() {
        let current: [u8; PAYLOAD_BYTES] =
            table_bytes(foreign::WEIGHTS_TLOCK_PAYLOAD, "current", "scale");
        let (status, outputs) = decode_into(lent(&current), 4, 4);
        assert_eq!(status, Status::Ok);
        assert_eq!(
            (outputs.uid_count, outputs.value_count, outputs.version_key),
            (3, 3, VERSION_KEY)
        );
        assert_eq!(outputs.uids[..3], UIDS);
        assert_eq!(outputs.values[..3], VALUES);
        assert_eq!(outputs.hotkey, ptr::from_ref(&current[1]).cast());
        let (legacy_status, legacy) = decode_into(lent(&current[33..]), 4, 4);
        assert_eq!(legacy_status, Status::Ok);
        assert!(legacy.hotkey.is_null());
        assert_eq!(legacy.uids[..3], UIDS);
    }

    #[test]
    fn malformed_payloads_change_nothing() {
        let current: [u8; PAYLOAD_BYTES] =
            table_bytes(foreign::WEIGHTS_TLOCK_PAYLOAD, "current", "scale");
        let extended: [u8; PAYLOAD_BYTES + 1] =
            table_bytes(foreign::WEIGHTS_TLOCK_DECODE, "current_trailing_byte", "scale");
        for payload in [&current[..PAYLOAD_BYTES - 1], &extended[..], &current[..1], &[]] {
            let (status, outputs) = decode_into(lent(payload), 4, 4);
            assert_eq!(status, Status::TimelockMalformed);
            assert_eq!(
                (outputs.uid_count, outputs.value_count, outputs.version_key),
                (UNTOUCHED, UNTOUCHED, 0xC7C7)
            );
            assert_eq!(outputs.uids, [Uid { value: 0xA5A5 }; 4]);
        }
    }

    #[test]
    fn decoding_rejects_overlapping_and_misaligned_outputs() {
        let mut storage = [0x5A5A_u16; 40];
        let before = storage;
        let base = storage.as_mut_ptr().cast::<u8>();
        let mut hotkey: *const AccountId32 = ptr::null();
        let mut count = UNTOUCHED;
        let mut value_count = UNTOUCHED;
        let mut version_key = 0xC7C7_u64;
        let payload = Slice { ptr: base.cast_const(), len: 64 };
        let cases = [
            Refused {
                uids: UidMutSlice { ptr: base.wrapping_add(32).cast(), len: 4 },
                expected: Status::OverlappingRanges,
            },
            Refused {
                uids: UidMutSlice { ptr: base.wrapping_add(65).cast(), len: 1 },
                expected: Status::MisalignedBuffer,
            },
            Refused {
                uids: UidMutSlice { ptr: ptr::null_mut(), len: 1 },
                expected: Status::InvalidArgument,
            },
        ];
        for case in cases {
            // SAFETY: every carrier is valid or null, and the test chooses which buffers overlap.
            let status = unsafe {
                bittensor_metal_timelock_weights_payload_decode(
                    payload,
                    Some(NonNull::from(&mut hotkey)),
                    case.uids,
                    WeightMutSlice { ptr: ptr::null_mut(), len: 0 },
                    Some(NonNull::from(&mut count)),
                    Some(NonNull::from(&mut value_count)),
                    Some(NonNull::from(&mut version_key)),
                )
            };
            assert_eq!(status, case.expected);
        }
        assert_eq!(storage, before);
        assert!(hotkey.is_null());
        assert_eq!((count, value_count, version_key), (UNTOUCHED, UNTOUCHED, 0xC7C7));
    }
}
