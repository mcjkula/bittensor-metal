//! RFC-0078 metadata proofs over any input, against the call, extension and implicit values of
//! the transaction vector: totality of the workspace size and of the verification.

#![no_main]

use std::sync::LazyLock;

use bittensor_metadata::proof::transaction::Transaction;
use vectors::metadata_proof::TRANSACTION;

/// The call, extension and implicit values of the transaction vector.
static VALUES: LazyLock<[Vec<u8>; 3]> = LazyLock::new(|| {
    let row = fuzz::row(TRANSACTION, None);
    [fuzz::bytes(&row, "call"), fuzz::bytes(&row, "extension"), fuzz::bytes(&row, "implicit")]
});

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let Ok(size) = Transaction::workspace_len(input) else { return };
    let mut workspace = vec![0_u8; size];
    let [call, extension, implicit] = &*VALUES;
    let _: Result<_, _> = Transaction::open(input, call, extension, implicit, &mut workspace);
});
