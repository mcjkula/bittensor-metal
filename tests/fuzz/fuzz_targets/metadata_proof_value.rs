//! Proof-backed values over any envelope and value: totality of the scratch size, of the
//! verification, and of the first [`MAX_NODES`] steps of a walk over a verified value.
//!
//! The input is the envelope as a slice, then the encoded value.

#![no_main]

use fuzz::Input;
use bittensor_metadata::proof::value::ProofValueCursor;

/// Nodes a walk visits at most. The proof states the type, so a few bytes of envelope state
/// nested arrays of up to `u32::MAX` zero-sized elements each over an empty value, one node per
/// element; a walk past this many reaches no new code.
const MAX_NODES: usize = 1 << 20;

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let mut input = Input::new(input);
    let envelope = input.slice(usize::MAX);
    let encoded = input.rest();
    let Ok(size) = ProofValueCursor::scratch_len(envelope) else { return };
    let mut scratch = vec![0_u8; size];
    let Ok(value) = ProofValueCursor::open(envelope, encoded, &mut scratch) else { return };
    let mut cursor = value.value_cursor();
    for _ in 0..MAX_NODES {
        let Ok(Some(_)) = cursor.next_node() else { return };
    }
});
