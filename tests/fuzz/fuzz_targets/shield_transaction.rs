//! Shield transaction sizing, key decoding, binding, and sealing/unshielding round-trips over
//! arbitrary inputs.

#![no_main]

use std::sync::LazyLock;

use bittensor_metadata::proof::parts::Parts;
use bittensor_metadata::proof::verify;
use bittensor_shield::aead::NONCE_BYTES;
use bittensor_shield::ciphertext::{self, OVERHEAD_BYTES, Scratch};
use bittensor_shield::kem::{DECAPSULATION_KEY_BYTES, ENCAPSULATION_KEY_BYTES, SEED_BYTES};
use bittensor_shield::transaction::{self, CallEncoding, Inner, Outer};
use fuzz::Input;
use vectors::foreign::ML_KEM768;

/// Maximum plaintext or input slice read per fuzz case.
const MAX_INPUT: usize = 8 * 1024;

/// Maximum workspace allocated for a proof.
const MAX_WORKSPACE: usize = 1 << 20;

/// Maximum state proof nodes read per fuzz case.
const MAX_NODES: usize = 8;

/// The encapsulation key of the sequential ML-KEM-768 vector.
static SEQUENTIAL_EK: LazyLock<[u8; ENCAPSULATION_KEY_BYTES]> =
    LazyLock::new(|| fuzz::array(&fuzz::row(ML_KEM768, Some("sequential")), "ek"));

/// The decapsulation key of the sequential ML-KEM-768 vector.
static SEQUENTIAL_DK: LazyLock<[u8; DECAPSULATION_KEY_BYTES]> =
    LazyLock::new(|| fuzz::array(&fuzz::row(ML_KEM768, Some("sequential")), "dk"));

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let mut input = Input::new(data);
    let inner_ext = usize::try_from(input.value_in(0, MAX_INPUT as u64)).unwrap_or(0);
    let inner_call = usize::try_from(input.value_in(0, MAX_INPUT as u64)).unwrap_or(0);
    let outer_ext = usize::try_from(input.value_in(0, MAX_INPUT as u64)).unwrap_or(0);
    let _: Result<_, _> = transaction::bounds(inner_ext, inner_call, outer_ext);
    let _: Option<usize> = transaction::call_len(inner_call);

    let encoded_key = input.slice(ENCAPSULATION_KEY_BYTES + 16);
    let encoded_expiry = input.slice(16);
    let _: Result<_, _> = transaction::decode_next_key(encoded_key);
    let _: Result<_, _> = transaction::decode_next_key_expires_at(encoded_expiry);

    let call = CallEncoding {
        pallet_index: u8::try_from(input.value_in(0, 255)).unwrap_or(0),
        call_index: u8::try_from(input.value_in(0, 255)).unwrap_or(0),
    };
    let plaintext = input.slice(MAX_INPUT);
    let seed = input.array::<SEED_BYTES>();
    let nonce = input.array::<NONCE_BYTES>();
    let mut scratch = Scratch::EMPTY;
    let mut sealed = vec![0_u8; MAX_INPUT + OVERHEAD_BYTES + 16];
    if let Ok(call_len) =
        transaction::seal(call, &SEQUENTIAL_EK, plaintext, &seed, &nonce, &mut scratch, &mut sealed)
    {
        let ct_len = ciphertext::encoded_len(plaintext.len()).unwrap();
        let expected_call_len = transaction::call_len(ct_len).unwrap();
        assert_eq!(call_len, expected_call_len);
        assert_eq!(sealed[0], call.pallet_index);
        assert_eq!(sealed[1], call.call_index);
        let ct_start = call_len - ct_len;
        let mut opened = vec![0_u8; plaintext.len()];
        let opened_len = ciphertext::unshield(
            &SEQUENTIAL_DK,
            &sealed[ct_start..call_len],
            &mut scratch,
            &mut opened,
        )
        .unwrap();
        assert_eq!(&opened[..opened_len], plaintext);
    }

    let arbitrary_key = input.array::<ENCAPSULATION_KEY_BYTES>();
    let _: Result<_, _> = transaction::seal(
        call,
        &arbitrary_key,
        plaintext,
        &seed,
        &nonce,
        &mut scratch,
        &mut sealed,
    );

    fuzz_bind(&mut input);
});

/// Exercises `bittensor_shield::transaction::bind` over arbitrary proofs, headers, and state nodes.
fn fuzz_bind(input: &mut Input<'_>) {
    let proof = input.slice(64 * 1024);
    let inner_ext = input.slice(2048);
    let inner_imp = input.slice(2048);
    let outer_ext = input.slice(2048);
    let outer_imp = input.slice(2048);
    let header = input.slice(2048);
    let inner_account = input.array::<32>();
    let outer_account = input.array::<32>();
    let mut nodes: Vec<&[u8]> = Vec::new();
    while nodes.len() < MAX_NODES && !input.rest().is_empty() {
        let node = input.slice(4096);
        if !node.is_empty() {
            nodes.push(node);
        }
    }
    let Ok(measurement) = verify::measure(proof) else { return };
    let Ok(size) = Parts::workspace_len(proof) else { return };
    if size > MAX_WORKSPACE {
        return;
    }
    let mut inner_ws = vec![0_u8; size];
    let mut outer_ws = vec![0_u8; size];
    let Ok(inner_parts) = Parts::open(proof, &measurement, inner_ext, inner_imp, &mut inner_ws)
    else {
        return;
    };
    let Ok(outer_parts) = Parts::open(proof, &measurement, outer_ext, outer_imp, &mut outer_ws)
    else {
        return;
    };
    let inner = Inner { parts: &inner_parts, mortal: None, account: &inner_account };
    let outer = Outer { parts: &outer_parts, encoded_header: header, account: &outer_account };
    let _: Result<_, _> = transaction::bind(&inner, &outer, &nodes[..]);
}
