//! Storage values over any input, walked node by node against the value type of `System::Number`
//! in the pinned metadata: totality of every step.

#![no_main]

use bittensor_metadata::cursor::ValueCursor;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let metadata = fuzz::pinned_metadata();
    let number = metadata.storage_value_type(b"System", b"Number").expect("System::Number exists");
    let mut cursor = ValueCursor::new(metadata, number, input);
    while let Ok(Some(_)) = cursor.next_node() {}
});
