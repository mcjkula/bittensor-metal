//! Metadata V15 and V16 frames over any input: totality of the workspace count and of the
//! opening, and an opened metadata resolves the type its last byte picks.

#![no_main]

use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::registry::TypeId;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let Ok(size) = census::workspace_len(input) else { return };
    let mut workspace = vec![0_u8; size];
    let Ok(opened) = Metadata::init(input, &mut workspace) else { return };
    let count = opened.type_count();
    if let (Some(&last), true) = (input.last(), count != 0) {
        let id = TypeId::new(u32::from(last) % count);
        let _: Result<_, _> = opened.resolve(id);
    }
});
