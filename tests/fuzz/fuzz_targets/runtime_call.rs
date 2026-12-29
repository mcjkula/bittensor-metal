//! Calls over any input, walked node by node against the call type of the pinned metadata:
//! totality of every step.

#![no_main]

use bittensor_metadata::cursor::ValueCursor;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let metadata = fuzz::pinned_metadata();
    let mut cursor = ValueCursor::new(metadata, metadata.call_ty(), input);
    while let Ok(Some(_)) = cursor.next_node() {}
});
