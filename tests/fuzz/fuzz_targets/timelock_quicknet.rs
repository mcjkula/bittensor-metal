//! Quicknet round arithmetic: the time of round r is the genesis plus r - 1 periods, the round at
//! that time is r, and the round at a time is the number of whole or partial periods since the
//! genesis plus one.

#![no_main]

use fuzz::Input;
use bittensor_timelock::quicknet::{GENESIS_TIME, PERIOD, round_at, round_time};

/// The largest round and elapsed time drawn.
const LIMIT: u64 = 1_000_000_000;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let round = input.value_in(1, LIMIT);
    let expected = GENESIS_TIME + (round - 1) * PERIOD;
    assert_eq!(round_time(round), Ok(expected));
    assert_eq!(round_at(expected), round);
    let elapsed = input.value_in(0, LIMIT);
    let ceiling = 1 + elapsed / PERIOD + u64::from(elapsed % PERIOD != 0);
    assert_eq!(round_at(GENESIS_TIME + elapsed), ceiling);
});
