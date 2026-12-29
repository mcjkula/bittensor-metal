//! Extrinsics over any input, walked part by part against the pinned metadata and against the
//! verified proof transaction of the transaction vector: totality of the opening and of every
//! step.

#![no_main]

use std::sync::LazyLock;

use bittensor_metadata::proof::transaction::Transaction;
use bittensor_runtime::cursor::{CursorError, Decoder, ExtrinsicCursor};
use vectors::metadata_proof::TRANSACTION;

/// The proof transaction of the transaction vector, verified once.
static PROOF_TRANSACTION: LazyLock<Transaction<'static>> = LazyLock::new(|| {
    let row = fuzz::row(TRANSACTION, None);
    let [proof, call, extension, implicit] =
        ["proof", "call", "extension", "implicit"].map(|field| &*fuzz::bytes(&row, field).leak());
    let size = Transaction::workspace_len(proof).expect("the vector proof measures");
    let workspace = vec![0_u8; size].leak();
    Transaction::open(proof, call, extension, implicit, workspace).expect("the vector verifies")
});

/// Walks `input` part by part with `decoder` from `cursor`.
fn walk(decoder: Decoder<'_, '_>, cursor: Result<ExtrinsicCursor, CursorError>, input: &[u8]) {
    let Ok(mut cursor) = cursor else { return };
    while let Ok(Some(_)) = cursor.next(decoder, input) {}
}

libfuzzer_sys::fuzz_target!(|input: &[u8]| {
    let decoder = Decoder::Metadata(fuzz::pinned_metadata());
    walk(decoder, ExtrinsicCursor::open(decoder, input), input);
    let transaction = &*PROOF_TRANSACTION;
    let decoder = Decoder::ProofTransaction(transaction);
    walk(decoder, ExtrinsicCursor::new_proof_transaction(transaction, input), input);
});
