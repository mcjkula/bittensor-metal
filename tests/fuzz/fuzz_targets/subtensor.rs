//! Subtensor `versioned_order`, `call_preimage`, and `weights` over arbitrary inputs: totality
//! and structural invariants across proof-backed orders, preimage relations, and weight derivation.

#![no_main]

use fuzz::Input;
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_subtensor::call_preimage::{self, RELATION_BYTES, Relation};
use bittensor_subtensor::versioned_order::{Order, SigningForm};
use bittensor_subtensor::weights::{self, Constraint, DERIVE_SCRATCH_BYTES, NetUid};
use bittensor_weights::{Uid, Weight};

/// Maximum workspace allocated for a proof value or transaction.
const MAX_WORKSPACE: usize = 1 << 20;

/// Maximum weight entries drawn per fuzz input.
const MAX_WEIGHTS: usize = 16;

/// Maximum output bytes allocated for order signing payloads.
const MAX_PAYLOAD: usize = 64 * 1024;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let mut input = Input::new(data);
    let mode = input.value_in(0, 2);
    match mode {
        0 => fuzz_versioned_order(&mut input),
        1 => fuzz_call_preimage(&mut input),
        _ => fuzz_weights(&mut input),
    }
});

/// Exercises `versioned_order::Order` parsing and payload/message serialization.
fn fuzz_versioned_order(input: &mut Input<'_>) {
    let envelope = input.slice(64 * 1024);
    let encoded = input.slice(64 * 1024);
    let signer = input.array::<32>();
    let form_byte = u8::try_from(input.value_in(0, 2)).unwrap_or(0);
    let form = SigningForm::try_from_byte(form_byte).unwrap_or(SigningForm::Raw);
    let Ok(size) = ProofValueCursor::scratch_len(envelope) else { return };
    if size > MAX_WORKSPACE {
        return;
    }
    let mut scratch = vec![0_u8; size];
    let Ok(value) = ProofValueCursor::open(envelope, encoded, &mut scratch) else { return };
    let Ok(order) = Order::try_new(&value, &signer, form) else { return };
    assert_eq!(order.form_byte(), form.byte());
    let payload_len = order.payload_len();
    let message_len = order.message_len();
    assert!(message_len <= payload_len || message_len == 32);
    if payload_len <= MAX_PAYLOAD {
        let mut payload = vec![0_u8; payload_len];
        let _: Result<_, _> = order.signing_payload(&value, &mut payload);
    }
    if message_len <= MAX_PAYLOAD {
        let mut message = vec![0_u8; message_len];
        let _: Result<_, _> = order.signing_message(&value, &mut message);
    }
}

/// Exercises `call_preimage::Relation` record decoding and transaction relation walks.
fn fuzz_call_preimage(input: &mut Input<'_>) {
    let record = input.array::<RELATION_BYTES>();
    let call_bytes = input.slice(4096);
    if let Some(relation) = Relation::try_from_record(&record) {
        assert_eq!(relation.to_record(), record);
        let _: Result<_, _> = relation.containing_call(call_bytes);
        let _: Result<_, _> = relation.call_hash(call_bytes);
    }

    let proof = input.slice(64 * 1024);
    let call = input.slice(16 * 1024);
    let extension = input.slice(4096);
    let implicit = input.slice(4096);
    let Ok(size) = Transaction::workspace_len(proof) else { return };
    if size > MAX_WORKSPACE {
        return;
    }
    let mut workspace = vec![0_u8; size];
    let Ok(transaction) = Transaction::open(proof, call, extension, implicit, &mut workspace) else {
        return;
    };
    let Ok(count) = call_preimage::count(&transaction) else { return };
    if count <= 64 {
        let mut records = vec![[0_u8; RELATION_BYTES]; count];
        let written = call_preimage::relate(&transaction, &mut records).unwrap();
        assert_eq!(written, count);
    }
}

/// Exercises `weights::mechanism_storage_index` and `weights::derive` on arbitrary inputs.
fn fuzz_weights(input: &mut Input<'_>) {
    let netuid = u16::try_from(input.value_in(0, u64::from(u16::MAX))).unwrap_or(0);
    let mecid = u8::try_from(input.value_in(0, u64::from(u8::MAX))).unwrap_or(0);
    if let Ok(index) = weights::mechanism_storage_index(NetUid::new(netuid), mecid) {
        let (split_netuid, split_mecid) = weights::split_mechanism_storage_index(index);
        assert_eq!(split_netuid.get(), netuid);
        assert_eq!(split_mecid, mecid);
    }

    let length = usize::try_from(input.value_in(0, MAX_WEIGHTS as u64)).unwrap_or(0);
    let out_len = usize::try_from(input.value_in(0, MAX_WEIGHTS as u64)).unwrap_or(0);
    let max_weight_limit = u16::try_from(input.value_in(0, u64::from(u16::MAX))).unwrap_or(0);
    let min_allowed_weights = u16::try_from(input.value_in(0, u64::from(u16::MAX))).unwrap_or(0);
    let mut uids = [Uid { value: 0 }; MAX_WEIGHTS];
    let mut values = [Weight { value: 0 }; MAX_WEIGHTS];
    for i in 0..length {
        uids[i] = Uid { value: u16::try_from(input.value_in(0, u64::from(u16::MAX))).unwrap_or(0) };
        values[i] =
            Weight { value: u16::try_from(input.value_in(0, u64::from(u16::MAX))).unwrap_or(0) };
    }
    let mut out_uids = [Uid { value: 0 }; MAX_WEIGHTS];
    let mut out_values = [Weight { value: 0 }; MAX_WEIGHTS];
    let mut scratch = [0_u8; DERIVE_SCRATCH_BYTES];
    let constraint = Constraint { max_weight_limit, min_allowed_weights };
    let _: Result<_, _> = weights::derive(
        &uids[..length],
        &values[..length],
        constraint,
        &mut scratch,
        &mut out_uids[..out_len],
        &mut out_values[..out_len],
    );
}
