//! Transaction extension and implicit values over any input, checked against the transaction
//! extensions of the pinned metadata: totality.
//!
//! The input is the extension values as a slice, then the implicit values.

#![no_main]

use fuzz::Input;
use runtime::extrinsic::message::SignedExtensions;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let extension = input.slice(usize::MAX);
    let implicit = input.rest();
    let _: Result<_, _> = SignedExtensions::validate(fuzz::pinned_metadata(), extension, implicit);
});
