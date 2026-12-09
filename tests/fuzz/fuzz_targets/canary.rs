//! The canary: fails on the first input whose first byte is not zero, which the fuzzer generates
//! within its first runs. `tools/verify.sh fuzz-canary` requires this failure and its saved input.

#![no_main]

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let byte = input.first().copied().unwrap_or(0);
    assert!(byte == 0, "fuzz canary: nonzero input byte {byte:#04x}");
});
