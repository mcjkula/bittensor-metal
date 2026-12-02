//! Tests collections longer than SCALE counts over zeroed pages that are never read.

use alloc::alloc;
use core::alloc::Layout;
use core::slice;

use super::*;

/// Past the count SCALE holds.
const TOO_LONG: usize = 1 << 32;

#[test]
fn the_core_commit_hash_rejects_lengths_past_u32_before_reading_values() {
    let layout = Layout::array::<u16>(TOO_LONG).expect("8 GiB is a layout");
    // SAFETY: the layout is not zero-sized.
    let zeroed = NonNull::new(unsafe { alloc::alloc_zeroed(layout) })
        .expect("the host maps 8 GiB of zeroed pages lazily");
    // SAFETY: the allocation holds TOO_LONG zeroed u16 values.
    let backing = unsafe { slice::from_raw_parts(zeroed.cast::<u16>().as_ptr(), TOO_LONG) };
    // SAFETY: as above, and a uid is a `#[repr(C)]` wrapper of one u16.
    let uids = unsafe { slice::from_raw_parts(backing.as_ptr().cast::<Uid>(), TOO_LONG) };
    // SAFETY: as above, for a weight.
    let values = unsafe { slice::from_raw_parts(backing.as_ptr().cast::<Weight>(), TOO_LONG) };
    let key = [0; 32];
    let index = weights::NetUidStorageIndex::new(0);
    let cases: [(&[Uid], &[Weight], &[u16]); 4] =
        [(uids, &[], &[]), (&[], values, &[]), (uids, values, &[]), (&[], &[], backing)];
    for (long_uids, long_values, salt) in cases {
        assert_eq!(
            weights::commit_hash(&key, index, long_uids, long_values, salt, 0),
            Err(CommitHashError::TooLong)
        );
    }
    // SAFETY: the allocation came from `alloc_zeroed` with this layout, and no slice of it is
    // used after this point.
    unsafe { alloc::dealloc(zeroed.as_ptr(), layout) };
}
