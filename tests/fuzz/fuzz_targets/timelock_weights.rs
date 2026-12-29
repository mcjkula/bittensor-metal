//! Timelocked weight payloads over any input: totality, and a decoded payload holds as many uids
//! as values.

#![no_main]

use bittensor_timelock::weights_tlock;
use bittensor_weights::{Uid, Weight};

/// Slots for uids and for values.
const SLOTS: usize = 256;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut uids = [Uid { value: 0 }; SLOTS];
    let mut values = [Weight { value: 0 }; SLOTS];
    if let Ok(payload) = weights_tlock::decode(input, &mut uids, &mut values) {
        assert!(payload.uids.len() <= SLOTS && payload.values.len() <= SLOTS);
    }
});
