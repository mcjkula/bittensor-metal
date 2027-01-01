//! Canonical Substrate block header decoding, BLAKE2b-256 hashing, and digest cursor exports.
//!
//! Link-isolated from extrinsic construction, signing, and GRANDPA verification.

use core::ptr::{self, NonNull};

use bittensor_runtime::header::{self, DigestItem, DigestIter, Header};

use crate::crypto::ecdsa::H256;
use crate::range::{Extent, Separated};
use crate::slice::{self, Slice};
use crate::status::Status;
use crate::{admission, runtime};

/// `BT_RUNTIME_DIGEST_OTHER`.
pub const DIGEST_OTHER: u8 = 0;

/// `BT_RUNTIME_DIGEST_CONSENSUS`.
pub const DIGEST_CONSENSUS: u8 = 4;

/// `BT_RUNTIME_DIGEST_SEAL`.
pub const DIGEST_SEAL: u8 = 5;

/// `BT_RUNTIME_DIGEST_PRE_RUNTIME`.
pub const DIGEST_PRE_RUNTIME: u8 = 6;

/// `BT_RUNTIME_DIGEST_RUNTIME_ENVIRONMENT_UPDATED`.
pub const DIGEST_RUNTIME_ENVIRONMENT_UPDATED: u8 = 8;

/// Bytes of `BtRuntimeDigestCursor`.
pub const DIGEST_CURSOR_BYTES: usize = 40;

/// Words of `BtRuntimeDigestCursor`, preserving pointer provenance.
const DIGEST_CURSOR_WORDS: usize = DIGEST_CURSOR_BYTES / size_of::<*const ()>();

/// Tag marking an initialized digest cursor.
const DIGEST_CURSOR_TAG: usize = 0x4449_4743;

/// Decoded view of a canonical Substrate block header (`BtRuntimeHeaderView`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RuntimeHeaderView {
    /// Parent block hash.
    pub parent_hash: H256,
    /// State trie root.
    pub state_root: H256,
    /// Extrinsics trie root.
    pub extrinsics_root: H256,
    /// SCALE-encoded digest vector (length prefix plus items), borrowing the input header.
    pub digest_bytes: Slice,
    /// Byte offset of `digest_bytes` within the encoded header.
    pub digest_offset: usize,
    /// Number of digest items in `digest_bytes`.
    pub digest_count: usize,
    /// Block number.
    pub number: u32,
}

/// One decoded header digest item (`BtRuntimeDigestItem`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RuntimeDigestItem {
    /// Engine-specific or opaque payload bytes, borrowing the encoded header.
    pub data: Slice,
    /// Four-byte engine identifier (zeros for `Opaque` and `RuntimeEnvironmentUpdated`).
    pub engine_id: [u8; header::ENGINE_ID_BYTES],
    /// One of the `BT_RUNTIME_DIGEST_*` tags.
    pub kind: u8,
}

impl RuntimeDigestItem {
    /// Zeroed digest item written when a cursor is exhausted.
    const ZERO: Self = Self {
        data: Slice { ptr: ptr::null(), len: 0 },
        engine_id: [0; header::ENGINE_ID_BYTES],
        kind: 0,
    };
}

const _: () = assert!(
    size_of::<RuntimeHeaderView>()
        == (3 * header::HASH_BYTES
            + size_of::<Slice>()
            + 2 * size_of::<usize>()
            + size_of::<u32>())
        .next_multiple_of(align_of::<usize>())
        && align_of::<RuntimeHeaderView>() == align_of::<usize>()
        && size_of::<RuntimeDigestItem>()
            == (size_of::<Slice>() + header::ENGINE_ID_BYTES + 1)
                .next_multiple_of(align_of::<usize>())
        && align_of::<RuntimeDigestItem>() == align_of::<usize>(),
    "RuntimeHeaderView and RuntimeDigestItem keep their declared C ABI layouts",
);

/// Caller-owned copyable cursor over a validated header's digest items (`BtRuntimeDigestCursor`).
#[derive(Debug, Clone, Copy)]
#[repr(C, align(8))]
pub struct RuntimeDigestCursor {
    /// Opaque provenance-preserving storage.
    storage: [*const (); DIGEST_CURSOR_WORDS],
}

/// Internal representation stored at the start of [`RuntimeDigestCursor`].
#[derive(Clone, Copy)]
#[repr(C)]
struct StoredDigestCursor {
    /// Complete lent header buffer checked for overlap on every cursor step.
    header_bytes: Slice,
    /// Byte offset of unread digest item bytes inside `header_bytes`.
    offset: usize,
    /// Remaining unread digest item count.
    remaining_count: usize,
    /// Tag validating this cursor was written by `bt_runtime_header_digest_cursor_init`.
    tag: usize,
}

const _: () = assert!(
    size_of::<RuntimeDigestCursor>() == DIGEST_CURSOR_BYTES
        && align_of::<RuntimeDigestCursor>() == 8
        && size_of::<StoredDigestCursor>() == 5 * size_of::<usize>()
        && size_of::<StoredDigestCursor>() <= DIGEST_CURSOR_BYTES
        && align_of::<StoredDigestCursor>() <= align_of::<RuntimeDigestCursor>(),
    "BtRuntimeDigestCursor fits its stored state with zero internal padding",
);

/// Decodes a canonical Substrate block header into `out_header`.
///
/// # Safety
///
/// `encoded` lends readable bytes; `out_header`, when not null and aligned, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_runtime_header_decode(
    encoded: Slice,
    out_header: Option<NonNull<RuntimeHeaderView>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { decode(encoded, out_header) })
}

/// Validates a canonical Substrate block header and writes its BLAKE2b-256 hash into `out_hash`.
///
/// # Safety
///
/// `encoded` lends readable bytes; `out_hash`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_runtime_header_hash(
    encoded: Slice,
    out_hash: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { hash(encoded, out_hash) })
}

/// Validates `encoded_header` and initializes `out_cursor` to iterate its digest items.
///
/// # Safety
///
/// `encoded_header` lends readable bytes that remain unchanged while `out_cursor` is stepped;
/// `out_cursor`, when not null and aligned, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_runtime_header_digest_cursor_init(
    encoded_header: Slice,
    out_cursor: Option<NonNull<RuntimeDigestCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { digest_cursor_init(encoded_header, out_cursor) })
}

/// Advances `*cursor` by one digest item, writing `out_item` and `*out_present` (`1` when an item
/// was decoded, `0` when exhausted).
///
/// # Safety
///
/// `cursor` was written by `bt_runtime_header_digest_cursor_init` and its header bytes stay alive;
/// `out_item` and `out_present`, when not null and aligned, are writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_runtime_digest_cursor_next(
    cursor: Option<NonNull<RuntimeDigestCursor>>,
    out_item: Option<NonNull<RuntimeDigestItem>>,
    out_present: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { digest_cursor_next(cursor, out_item, out_present) })
}

/// [`bt_runtime_header_decode`] with `?`.
///
/// # Safety
///
/// As [`bt_runtime_header_decode`].
unsafe fn decode(
    encoded: Slice,
    out_header: Option<NonNull<RuntimeHeaderView>>,
) -> Result<(), Status> {
    let output = slice::aligned(out_header).map_err(Status::pointer)?;
    let _: Separated = admission::separate([Extent::pointee(Some(output))], [encoded.extent()])?;
    // SAFETY: caller lends `encoded` readable for the call.
    let bytes = unsafe { admission::input(encoded) }?;
    let header = Header::decode(bytes).map_err(|_err| Status::RuntimeDecodeMalformed)?;
    let view = RuntimeHeaderView {
        parent_hash: H256 { bytes: *header.parent_hash() },
        state_root: H256 { bytes: *header.state_root() },
        extrinsics_root: H256 { bytes: *header.extrinsics_root() },
        digest_bytes: runtime::lent_bytes(header.digest_bytes()),
        digest_offset: header.digest_offset(),
        digest_count: header.digest_count(),
        number: header.number(),
    };
    // SAFETY: `output` is admitted, aligned, and separated from `encoded`.
    unsafe { admission::put(output, view) };
    Ok(())
}

/// [`bt_runtime_header_hash`] with `?`.
///
/// # Safety
///
/// As [`bt_runtime_header_hash`].
unsafe fn hash(encoded: Slice, out_hash: Option<NonNull<H256>>) -> Result<(), Status> {
    let output = admission::admitted(out_hash)?;
    let _: Separated = admission::separate([Extent::pointee(Some(output))], [encoded.extent()])?;
    // SAFETY: caller lends `encoded` readable for the call.
    let bytes = unsafe { admission::input(encoded) }?;
    let header = Header::decode(bytes).map_err(|_err| Status::RuntimeDecodeMalformed)?;
    let mut digest = [0_u8; header::HASH_BYTES];
    header.hash_into(&mut digest);
    // SAFETY: `output` is admitted and separated from `encoded`.
    unsafe { admission::put(output, H256 { bytes: digest }) };
    Ok(())
}

/// [`bt_runtime_header_digest_cursor_init`] with `?`.
///
/// # Safety
///
/// As [`bt_runtime_header_digest_cursor_init`].
unsafe fn digest_cursor_init(
    encoded_header: Slice,
    out_cursor: Option<NonNull<RuntimeDigestCursor>>,
) -> Result<(), Status> {
    let output = slice::aligned(out_cursor).map_err(Status::pointer)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [encoded_header.extent()])?;
    // SAFETY: caller lends `encoded_header` readable for the call.
    let bytes = unsafe { admission::input(encoded_header) }?;
    let header = Header::decode(bytes).map_err(|_err| Status::RuntimeDecodeMalformed)?;
    let iter = header.digests();
    let offset = bytes
        .len()
        .checked_sub(iter.remaining_bytes().len())
        .ok_or(Status::RuntimeDecodeMalformed)?;
    let stored = StoredDigestCursor {
        header_bytes: runtime::lent_bytes(bytes),
        offset,
        remaining_count: iter.remaining(),
        tag: DIGEST_CURSOR_TAG,
    };
    // SAFETY: `output` is admitted, aligned to 8, and separated from `encoded_header`.
    unsafe { output.as_ptr().write_bytes(0, 1) };
    // SAFETY: `StoredDigestCursor` has zero internal padding and fits within `RuntimeDigestCursor`.
    unsafe { output.as_ptr().cast::<StoredDigestCursor>().write(stored) };
    Ok(())
}

/// [`bt_runtime_digest_cursor_next`] with `?`.
///
/// # Safety
///
/// As [`bt_runtime_digest_cursor_next`].
unsafe fn digest_cursor_next(
    cursor: Option<NonNull<RuntimeDigestCursor>>,
    out_item: Option<NonNull<RuntimeDigestItem>>,
    out_present: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let cursor = slice::aligned(cursor).map_err(Status::pointer)?;
    let out_item = slice::aligned(out_item).map_err(Status::pointer)?;
    let out_present = admission::admitted(out_present)?;
    let writable = [
        Extent::pointee(Some(cursor)),
        Extent::pointee(Some(out_item)),
        Extent::pointee(Some(out_present)),
    ];
    let separated = admission::validate_writable(&writable)?;
    // SAFETY: `cursor` is admitted and aligned to 8.
    let stored = unsafe { cursor.as_ptr().cast::<StoredDigestCursor>().read() };
    if stored.tag != DIGEST_CURSOR_TAG {
        return Err(Status::InvalidArgument);
    }
    let Separated { .. } =
        admission::check_one_borrowed(&writable, stored.header_bytes.extent(), separated)?;
    // SAFETY: caller keeps header bytes readable while cursor is stepped.
    let header_bytes = unsafe { admission::input(stored.header_bytes) }?;
    let remaining_bytes = header_bytes.get(stored.offset..).ok_or(Status::InvalidArgument)?;
    let next = DigestIter::decode_next(stored.remaining_count, remaining_bytes)
        .map_err(|_err| Status::RuntimeDecodeMalformed)?;
    match next {
        Some(step) => {
            let next_offset = header_bytes
                .len()
                .checked_sub(step.remaining_bytes.len())
                .ok_or(Status::RuntimeDecodeMalformed)?;
            let updated = StoredDigestCursor {
                header_bytes: stored.header_bytes,
                offset: next_offset,
                remaining_count: step.remaining_count,
                tag: DIGEST_CURSOR_TAG,
            };
            let item = to_c_digest_item(&step.item);
            // SAFETY: `cursor` is admitted, aligned, and separated.
            unsafe { cursor.as_ptr().cast::<StoredDigestCursor>().write(updated) };
            // SAFETY: `out_item` is admitted, aligned, and separated.
            unsafe { admission::put(out_item, item) };
            // SAFETY: `out_present` is admitted and separated.
            unsafe { admission::put(out_present, runtime::TRUE) };
        }
        None => {
            // SAFETY: `out_item` is admitted, aligned, and separated.
            unsafe { admission::put(out_item, RuntimeDigestItem::ZERO) };
            // SAFETY: `out_present` is admitted and separated.
            unsafe { admission::put(out_present, runtime::FALSE) };
        }
    }
    Ok(())
}

/// Converts a core [`DigestItem`] into its C ABI [`RuntimeDigestItem`] carrier.
const fn to_c_digest_item(item: &DigestItem<'_>) -> RuntimeDigestItem {
    match *item {
        DigestItem::Opaque(data) => RuntimeDigestItem {
            data: runtime::lent_bytes(data),
            engine_id: [0; header::ENGINE_ID_BYTES],
            kind: DIGEST_OTHER,
        },
        DigestItem::Consensus { engine_id, data } => {
            RuntimeDigestItem { data: runtime::lent_bytes(data), engine_id, kind: DIGEST_CONSENSUS }
        }
        DigestItem::Seal { engine_id, data } => {
            RuntimeDigestItem { data: runtime::lent_bytes(data), engine_id, kind: DIGEST_SEAL }
        }
        DigestItem::PreRuntime { engine_id, data } => RuntimeDigestItem {
            data: runtime::lent_bytes(data),
            engine_id,
            kind: DIGEST_PRE_RUNTIME,
        },
        DigestItem::RuntimeEnvironmentUpdated => RuntimeDigestItem {
            data: Slice { ptr: ptr::null(), len: 0 },
            engine_id: [0; header::ENGINE_ID_BYTES],
            kind: DIGEST_RUNTIME_ENVIRONMENT_UPDATED,
        },
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::mem;

    use super::*;

    fn sample_header() -> Vec<u8> {
        let mut encoded = Vec::new();
        encoded.extend_from_slice(&[0x11; 32]);
        encoded.push(42 << 2);
        encoded.extend_from_slice(&[0x22; 32]);
        encoded.extend_from_slice(&[0x33; 32]);
        encoded.push(2 << 2);
        encoded.push(4);
        encoded.extend_from_slice(b"FRNK");
        encoded.push(3 << 2);
        encoded.extend_from_slice(b"abc");
        encoded.push(8);
        encoded
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn header_decode_hash_and_digest_cursor_round_trip() {
        let encoded = sample_header();
        let slice = Slice { ptr: encoded.as_ptr(), len: encoded.len() };

        let mut view_uninit = mem::MaybeUninit::<RuntimeHeaderView>::uninit();
        // SAFETY: disjoint buffers.
        let decode_status =
            unsafe { bt_runtime_header_decode(slice, NonNull::new(view_uninit.as_mut_ptr())) };
        assert_eq!(decode_status, Status::Ok);
        // SAFETY: initialized on Ok.
        let view = unsafe { view_uninit.assume_init() };
        assert_eq!(view.parent_hash.bytes, [0x11; 32]);
        assert_eq!(view.state_root.bytes, [0x22; 32]);
        assert_eq!(view.extrinsics_root.bytes, [0x33; 32]);
        assert_eq!(view.number, 42);
        assert_eq!(view.digest_count, 2);

        let mut hash_uninit = mem::MaybeUninit::<H256>::uninit();
        // SAFETY: disjoint buffers.
        let hash_status =
            unsafe { bt_runtime_header_hash(slice, NonNull::new(hash_uninit.as_mut_ptr())) };
        assert_eq!(hash_status, Status::Ok);
        // SAFETY: initialized on Ok.
        let got_hash = unsafe { hash_uninit.assume_init() };
        let expected_hash = Header::decode(&encoded).unwrap().hash();
        assert_eq!(got_hash.bytes, expected_hash);

        let mut cursor_uninit = mem::MaybeUninit::<RuntimeDigestCursor>::uninit();
        // SAFETY: disjoint buffers.
        let init_status = unsafe {
            bt_runtime_header_digest_cursor_init(slice, NonNull::new(cursor_uninit.as_mut_ptr()))
        };
        assert_eq!(init_status, Status::Ok);
        // SAFETY: initialized on Ok (every byte initialized, copyable by value).
        let mut cursor = unsafe { cursor_uninit.assume_init() };
        let copied = cursor;

        let mut item_uninit = mem::MaybeUninit::<RuntimeDigestItem>::uninit();
        let mut present = 0_u8;
        // SAFETY: cursor initialized above, outputs disjoint.
        let step1 = unsafe {
            bt_runtime_digest_cursor_next(
                Some(NonNull::from(&mut cursor)),
                NonNull::new(item_uninit.as_mut_ptr()),
                Some(NonNull::from(&mut present)),
            )
        };
        assert_eq!(step1, Status::Ok);
        assert_eq!(present, runtime::TRUE);
        // SAFETY: initialized on Ok.
        let first = unsafe { item_uninit.assume_init() };
        assert_eq!(first.kind, DIGEST_CONSENSUS);
        assert_eq!(first.engine_id, *b"FRNK");
        // SAFETY: borrows `encoded`.
        let first_data = unsafe { core::slice::from_raw_parts(first.data.ptr, first.data.len) };
        assert_eq!(first_data, b"abc");

        // SAFETY: advancing to item 2 then exhaustion works on copied cursor too.
        let step2 = unsafe {
            bt_runtime_digest_cursor_next(
                Some(NonNull::from(&mut cursor)),
                NonNull::new(item_uninit.as_mut_ptr()),
                Some(NonNull::from(&mut present)),
            )
        };
        assert_eq!(step2, Status::Ok);
        assert_eq!(present, runtime::TRUE);
        // SAFETY: initialized on Ok.
        let second = unsafe { item_uninit.assume_init() };
        assert_eq!(second.kind, DIGEST_RUNTIME_ENVIRONMENT_UPDATED);

        // SAFETY: cursor now exhausted.
        let done = unsafe {
            bt_runtime_digest_cursor_next(
                Some(NonNull::from(&mut cursor)),
                NonNull::new(item_uninit.as_mut_ptr()),
                Some(NonNull::from(&mut present)),
            )
        };
        assert_eq!(done, Status::Ok);
        assert_eq!(present, runtime::FALSE);

        let mut copy_cursor = copied;
        // SAFETY: value-copied cursor starts cleanly from item 1.
        let copied_step = unsafe {
            bt_runtime_digest_cursor_next(
                Some(NonNull::from(&mut copy_cursor)),
                NonNull::new(item_uninit.as_mut_ptr()),
                Some(NonNull::from(&mut present)),
            )
        };
        assert_eq!(copied_step, Status::Ok);
        assert_eq!(present, runtime::TRUE);
        // SAFETY: initialized on Ok.
        let copied_first = unsafe { item_uninit.assume_init() };
        assert_eq!(copied_first.kind, DIGEST_CONSENSUS);

        let mut mutable_header = sample_header();
        let mut overlap_cursor = mem::MaybeUninit::<RuntimeDigestCursor>::uninit();
        // SAFETY: disjoint buffers.
        let init_overlap = unsafe {
            bt_runtime_header_digest_cursor_init(
                Slice { ptr: mutable_header.as_ptr(), len: mutable_header.len() },
                NonNull::new(overlap_cursor.as_mut_ptr()),
            )
        };
        assert_eq!(init_overlap, Status::Ok);
        // SAFETY: initialized on Ok.
        let mut overlap_cursor = unsafe { overlap_cursor.assume_init() };
        // SAFETY: first step succeeds.
        let first_overlap = unsafe {
            bt_runtime_digest_cursor_next(
                Some(NonNull::from(&mut overlap_cursor)),
                NonNull::new(item_uninit.as_mut_ptr()),
                Some(NonNull::from(&mut present)),
            )
        };
        assert_eq!(first_overlap, Status::Ok);
        let earlier_payload_ptr = NonNull::new(mutable_header.as_mut_ptr().wrapping_add(105));
        let earlier_before = mutable_header[105];
        // SAFETY: second step rejects `out_present` aliasing an earlier digest byte.
        let overlap_status = unsafe {
            bt_runtime_digest_cursor_next(
                Some(NonNull::from(&mut overlap_cursor)),
                NonNull::new(item_uninit.as_mut_ptr()),
                earlier_payload_ptr,
            )
        };
        assert_eq!(overlap_status, Status::OverlappingRanges);
        assert_eq!(mutable_header[105], earlier_before);
    }

    #[test]
    fn digest_cursor_rejects_untagged_cursor() {
        let mut bogus = RuntimeDigestCursor { storage: [ptr::null(); DIGEST_CURSOR_WORDS] };
        let mut item = RuntimeDigestItem::ZERO;
        let mut present = 9_u8;
        // SAFETY: invalid tag must be rejected before reading remaining bytes.
        let status = unsafe {
            bt_runtime_digest_cursor_next(
                Some(NonNull::from(&mut bogus)),
                Some(NonNull::from(&mut item)),
                Some(NonNull::from(&mut present)),
            )
        };
        assert_eq!(status, Status::InvalidArgument);
        assert_eq!(present, 9);
    }
}
