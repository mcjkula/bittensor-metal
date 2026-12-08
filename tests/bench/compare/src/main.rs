use std::alloc::{GlobalAlloc, Layout, System};
use std::fs;
use std::hint::black_box;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use alloy::consensus::transaction::SignerRecoverable;
use alloy::consensus::{SignableTransaction, TxEip1559, TxEnvelope};
use alloy::eips::eip2718::Encodable2718;
use alloy::eips::eip2930::AccessList;
use alloy::primitives::{Address, B256, Bytes, TxKind, U256};
use alloy::signers::SignerSync;
use alloy::signers::local::PrivateKeySigner;
use bittensor_core::codec::Value as CoreValue;
use bittensor_core::codec::extrinsic::TxParams;
use bittensor_core::keys::{CRYPTO_SR25519, Keypair, ss58_from_public};
use bittensor_core::mlkem::{MLKEM_NONCE_LEN, seal, twox_128};
use bittensor_core::runtime::Runtime;
use bittensor_core::runtime::type_string::TypeSpec;
use bittensor_core::timelock::{WeightsTlockPayload, decrypt_and_decompress, encrypt_and_compress};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use ml_kem::kem::Decapsulate;
use ml_kem::{EncodedSizeUser, KemCore, MlKem768};
use parity_scale_codec::{Compact, Decode, DecodeAll, Encode};
use rand_core::OsRng;
use serde::Serialize;
use subxt::Metadata;
use subxt::dynamic::{self, Value as SubxtValue};
use subxt::ext::scale_decode::DecodeAsType;
use subxt::ext::scale_value::At;
use subxt::runtime_apis::Payload as RuntimeApiPayload;
use subxt::utils::AccountId32 as SubxtAccountId32;

#[subxt::subxt(runtime_metadata_path = "../../../metadata/subtensor.scale")]
mod finney {}

const SAMPLES: usize = 31;
const EXPECTED_CALL: &str =
    "0702b220508024ce70b0dd91910806fbda4614701cb762f669276fe978636c4ff80c010000ca9a3b00000000";
const METAL_SIGNED_EXTRINSIC: &str = "5d028400a63d1427fd44c2e8876a2d724abc93fee5cff849ca7cdc4a906e381a189c8c04011c8d364d00f861705c47cbf4b8d06b8ebd4d98312ef10ec86653dd933ffaeb281cffd2f92527dab8a59087e08e6013e41dc8050e1006d5eb474503bf7e078b862600b6e0010000000702000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f010000ca9a3b00000000";
const CORE_ADD_STAKE_HOTKEY: &str = "5G6Fyo6U2fDhJXDJGp4Dr6XViVCdPcryiyLBDsusguSRcYvJ";
const CORE_SYSTEM_ACCOUNT: &str = "0300000000000000010000000000000063c0eef17d8d03000000000000000000000000000000000000000000000000000000000000000080";

#[repr(C)]
#[derive(Clone, Copy)]
struct Slice {
    pointer: *const u8,
    length: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MutSlice {
    pointer: *mut u8,
    length: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MetalAccountId32 {
    bytes: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MetalU256 {
    bytes: [u8; 32],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MetalH160 {
    bytes: [u8; 20],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MetalOptionalH160 {
    value: MetalH160,
    present: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MetalEip1559Transaction {
    chain_id: u64,
    nonce_le: MetalU256,
    max_priority_fee_per_gas_le: MetalU256,
    max_fee_per_gas_le: MetalU256,
    gas_limit_le: MetalU256,
    to: MetalOptionalH160,
    value_le: MetalU256,
    data: Slice,
    access_list_rlp: Slice,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct U32Slice {
    ptr: *const u32,
    len: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct U32MutSlice {
    ptr: *mut u32,
    len: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MetalEcdsaPrivateKey {
    bytes: [u8; 32],
}

unsafe extern "C" {
    fn bittensor_metal_scale_u32_encode(value: u32, output: *mut u8) -> u32;
    fn bittensor_metal_scale_u32_decode(encoded: *const u8, value: *mut u32) -> u32;
    fn bittensor_metal_scale_u64_encode(value: u64, output: *mut u8) -> u32;
    fn bittensor_metal_scale_u64_decode(encoded: *const u8, value: *mut u64) -> u32;
    fn bittensor_metal_scale_bool_encode(value: u8, output: *mut u8) -> u32;
    fn bittensor_metal_scale_bool_decode(encoded: *const u8, value: *mut u8) -> u32;
    fn bittensor_metal_scale_compact_u64_encode(
        value: u64,
        output: MutSlice,
        written: *mut usize,
    ) -> u32;
    fn bittensor_metal_scale_compact_u32_decode(
        encoded: Slice,
        value: *mut u32,
        consumed: *mut usize,
    ) -> u32;
    fn bittensor_metal_scale_string_encode(
        value: Slice,
        output: MutSlice,
        written: *mut usize,
    ) -> u32;
    fn bittensor_metal_scale_string_decode(
        encoded: Slice,
        value: *mut Slice,
        consumed: *mut usize,
    ) -> u32;
    fn bittensor_metal_scale_array_decode(encoded: Slice, value: MutSlice) -> u32;
    fn bittensor_metal_scale_array_encode(value: Slice, output: MutSlice) -> u32;
    fn bittensor_metal_evm_eip1559_transaction_sign(
        transaction: *const MetalEip1559Transaction,
        private_key: *const MetalEcdsaPrivateKey,
        output: MutSlice,
        written: *mut usize,
    ) -> u32;
    fn bittensor_metal_scale_u32_sequence_encode(
        values: U32Slice,
        output: MutSlice,
        written: *mut usize,
    ) -> u32;
    fn bittensor_metal_scale_u32_sequence_decode(
        encoded: Slice,
        values: U32MutSlice,
        length: *mut usize,
        consumed: *mut usize,
    ) -> u32;
    fn bittensor_metal_crypto_ss58_encode(
        account_id: *const MetalAccountId32,
        prefix: u16,
        output: MutSlice,
        written: *mut usize,
    ) -> u32;
}

fn slice(bytes: &[u8]) -> Slice {
    Slice { pointer: bytes.as_ptr(), length: bytes.len() }
}

fn mut_slice(bytes: &mut [u8]) -> MutSlice {
    MutSlice { pointer: bytes.as_mut_ptr(), length: bytes.len() }
}

struct CountingAllocator;

static ALLOCATIONS: AtomicU64 = AtomicU64::new(0);
static ALLOCATED_BYTES: AtomicU64 = AtomicU64::new(0);

unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            ALLOCATED_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        unsafe { System.dealloc(pointer, layout) };
    }

    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new_pointer = unsafe { System.realloc(pointer, layout, new_size) };
        if !new_pointer.is_null() {
            ALLOCATIONS.fetch_add(1, Ordering::Relaxed);
            ALLOCATED_BYTES.fetch_add(new_size as u64, Ordering::Relaxed);
        }
        new_pointer
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

#[derive(Serialize)]
struct Case {
    library: &'static str,
    version: &'static str,
    group: &'static str,
    case: &'static str,
    input_bytes: Option<usize>,
    operations: usize,
    #[serde(flatten)]
    measurement: Measurement,
    output_bytes: Option<usize>,
}

fn summary(values: [u128; SAMPLES]) -> (u128, u128, u128, u128) {
    let mut sorted = values;
    sorted.sort_unstable();
    let median = sorted[SAMPLES / 2];
    let mut deviations = values.map(|value| value.abs_diff(median));
    deviations.sort_unstable();
    (median, sorted[0], sorted[SAMPLES - 1], deviations[SAMPLES / 2])
}

#[derive(Clone, Copy, Serialize)]
struct Measurement {
    samples_ns: [u128; SAMPLES],
    median_ns: u128,
    min_ns: u128,
    max_ns: u128,
    median_absolute_deviation_ns: u128,
    allocator_calls: u64,
    allocated_bytes: u64,
    observed_checksum: Option<u64>,
}

fn measure<T>(mut run: impl FnMut() -> T) -> Measurement {
    let mut times = [0; SAMPLES];
    let mut allocations = [0; SAMPLES];
    let mut allocated_bytes = [0; SAMPLES];
    for index in 0..SAMPLES {
        ALLOCATIONS.store(0, Ordering::Relaxed);
        ALLOCATED_BYTES.store(0, Ordering::Relaxed);
        let start = Instant::now();
        black_box(run());
        times[index] = start.elapsed().as_nanos();
        allocations[index] = u128::from(ALLOCATIONS.load(Ordering::Relaxed));
        allocated_bytes[index] = u128::from(ALLOCATED_BYTES.load(Ordering::Relaxed));
    }
    let (median_ns, min_ns, max_ns, median_absolute_deviation_ns) = summary(times);
    Measurement {
        samples_ns: times,
        median_ns,
        min_ns,
        max_ns,
        median_absolute_deviation_ns,
        allocator_calls: summary(allocations).0 as u64,
        allocated_bytes: summary(allocated_bytes).0 as u64,
        observed_checksum: None,
    }
}

fn measure_observed(mut run: impl FnMut() -> u64, expected: u64) -> Measurement {
    let mut observed = run();
    assert_eq!(observed, expected);
    let mut measurement = measure(|| {
        observed = run();
        assert_eq!(observed, expected);
        observed
    });
    measurement.observed_checksum = Some(observed);
    measurement
}

fn root() -> PathBuf {
    PathBuf::from(
        std::env::var("BITTENSOR_METAL_ROOT").expect("repository root from comparison driver"),
    )
}

fn observe_bytes(bytes: &[u8]) -> u64 {
    bytes.len() as u64 + u64::from(bytes[0]) + u64::from(bytes[bytes.len() - 1])
}

fn observe_core_values(values: &[CoreValue]) -> u64 {
    values
        .iter()
        .map(|value| match value {
            CoreValue::Str(value) => value.len() as u64,
            CoreValue::Int(value) => u64::try_from(*value).expect("unsigned batch value"),
            _ => panic!("unobserved Core batch value"),
        })
        .sum()
}

fn core_fixture() -> Vec<u8> {
    fs::read(root().join("tests/vectors/subtensor_spec_419_v15.scale"))
        .expect("Subtensor V15 metadata fixture")
}

fn core_system_account() -> Vec<u8> {
    hex::decode(CORE_SYSTEM_ACCOUNT).expect("System.Account fixture")
}

fn core_params(hotkey: &str, variation: u16) -> CoreValue {
    CoreValue::record(vec![
        ("hotkey".into(), CoreValue::str(hotkey)),
        ("netuid".into(), CoreValue::Int(i128::from(variation) + 1)),
        ("amount_staked".into(), CoreValue::Int(i128::from(variation) + 1_000_000_000)),
    ])
}

fn hex32(value: &str) -> [u8; 32] {
    hex::decode(value.trim_start_matches("0x"))
        .expect("32-byte hex")
        .try_into()
        .expect("32-byte value")
}

fn system_account_inputs(base: &[u8], count: usize) -> Vec<Vec<u8>> {
    (0..count)
        .map(|index| {
            let mut value = base.to_vec();
            for (slot, number) in [(0, index + 3), (4, index + 1), (8, index + 2), (12, index + 3)]
            {
                value[slot..slot + 4].copy_from_slice(&(number as u32).to_le_bytes());
            }
            for (slot, number) in
                [(16, index + 4), (24, index + 5), (32, index + 6), (40, index + 7)]
            {
                value[slot..slot + 8].copy_from_slice(&(number as u64).to_le_bytes());
            }
            value
        })
        .collect()
}

const SYSTEM_ACCOUNT_CHECKSUM_SEED: u64 = 0x6a09e667f3bcc909;
const SYSTEM_ACCOUNT_LEAF_COUNT: usize = 8;

fn mix_system_account_leaf(checksum: u64, value: u128) -> u64 {
    let mut mixed = checksum.rotate_left(7) ^ value as u64;
    mixed = mixed.wrapping_mul(0x9e3779b185ebca87);
    mixed.rotate_left(11) ^ (value >> 64) as u64
}

fn fold_core_system_account(value: &CoreValue, checksum: &mut u64, leaves: &mut usize) {
    match value {
        CoreValue::Int(value) if *value >= 0 => {
            *checksum = mix_system_account_leaf(*checksum, *value as u128);
            *leaves += 1;
        }
        CoreValue::Uint(value) => {
            *checksum = mix_system_account_leaf(*checksum, *value);
            *leaves += 1;
        }
        CoreValue::List(values) | CoreValue::Tuple(values) => {
            for value in values {
                fold_core_system_account(value, checksum, leaves);
            }
        }
        CoreValue::Dict(entries) => {
            for (_, value) in entries {
                fold_core_system_account(value, checksum, leaves);
            }
        }
        unexpected => panic!("unexpected System.Account value: {unexpected:?}"),
    }
}

fn checksum_core_system_accounts(values: &[CoreValue]) -> u64 {
    let mut checksum = SYSTEM_ACCOUNT_CHECKSUM_SEED;
    for value in values {
        let mut leaves = 0;
        fold_core_system_account(value, &mut checksum, &mut leaves);
        assert_eq!(leaves, SYSTEM_ACCOUNT_LEAF_COUNT);
    }
    checksum
}

fn checksum_encoded_system_accounts(values: &[Vec<u8>]) -> u64 {
    let mut checksum = SYSTEM_ACCOUNT_CHECKSUM_SEED;
    for value in values {
        assert_eq!(value.len(), 56);
        for offset in [0, 4, 8, 12] {
            checksum = mix_system_account_leaf(
                checksum,
                u32::from_le_bytes(value[offset..offset + 4].try_into().unwrap()) as u128,
            );
        }
        for offset in [16, 24, 32] {
            checksum = mix_system_account_leaf(
                checksum,
                u64::from_le_bytes(value[offset..offset + 8].try_into().unwrap()) as u128,
            );
        }
        checksum = mix_system_account_leaf(
            checksum,
            u128::from_le_bytes(value[40..56].try_into().unwrap()),
        );
    }
    checksum
}

#[inline(never)]
fn core_system_account_control(values: &[Vec<u8>], count: usize) -> u64 {
    checksum_encoded_system_accounts(&values[..count])
}

#[inline(never)]
fn core_system_account_raw(
    runtime: &Runtime,
    types: &[String],
    values: &[Vec<u8>],
    count: usize,
) -> u64 {
    let decoded = runtime.decode_batch(&types[..count], &values[..count]).expect("decode batch");
    checksum_core_system_accounts(&decoded)
}

#[inline(never)]
fn core_system_account_same_task(runtime: &Runtime, values: &[Vec<u8>], count: usize) -> u64 {
    let entry = runtime.storage_entry("System", "Account").expect("System.Account storage entry");
    let spec = TypeSpec::Id(entry.value_type);
    let mut checksum = SYSTEM_ACCOUNT_CHECKSUM_SEED;
    for input in &values[..count] {
        let decoded =
            runtime.decode_spec(&spec, input, true).expect("System.Account strict decode");
        let mut leaves = 0;
        fold_core_system_account(&decoded, &mut checksum, &mut leaves);
        assert_eq!(leaves, SYSTEM_ACCOUNT_LEAF_COUNT);
    }
    checksum
}

fn push_core_system_account_cases(out: &mut Vec<Case>, runtime: &Runtime, account_bytes: &[u8]) {
    for (case, count) in [("system_account_100", 100), ("system_account_1000", 1_000)] {
        let types = vec![String::from("scale_info::3"); count];
        let values = system_account_inputs(account_bytes, count);
        let expected_checksum = checksum_encoded_system_accounts(&values);
        let control_ns =
            measure_observed(|| core_system_account_control(&values, count), expected_checksum);
        out.push(Case {
            library: "Bittensor Core",
            version: "0.1.0",
            group: "storage_dynamic_control",
            case,
            input_bytes: Some(account_bytes.len() * count),
            operations: count,
            measurement: control_ns,
            output_bytes: Some(std::mem::size_of::<u64>()),
        });
        let decoded = runtime.decode_batch(&types, &values).expect("decode batch");
        assert_eq!(decoded.len(), count);
        assert_ne!(decoded[0], decoded[count - 1]);
        assert_eq!(checksum_core_system_accounts(&decoded), expected_checksum);
        let decode_ns = measure_observed(
            || core_system_account_raw(runtime, &types, &values, count),
            expected_checksum,
        );
        out.push(Case {
            library: "Bittensor Core",
            version: "0.1.0",
            group: "storage_dynamic_raw",
            case,
            input_bytes: Some(account_bytes.len() * count),
            operations: count,
            measurement: decode_ns,
            output_bytes: None,
        });

        let same_task_ns = measure_observed(
            || core_system_account_same_task(runtime, &values, count),
            expected_checksum,
        );
        out.push(Case {
            library: "Bittensor Core",
            version: "0.1.0",
            group: "storage_dynamic_same_task",
            case,
            input_bytes: Some(account_bytes.len() * count),
            operations: count,
            measurement: same_task_ns,
            output_bytes: Some(std::mem::size_of::<u64>()),
        });
    }
}

fn core_dynamic_system_account_cases(out: &mut Vec<Case>) {
    let metadata = core_fixture();
    let runtime = Runtime::parse(&metadata, 419, 1, 42).expect("Bittensor Core V15");
    let account_bytes = core_system_account();
    push_core_system_account_cases(out, &runtime, &account_bytes);
}

fn core_cases(out: &mut Vec<Case>) {
    let metadata = core_fixture();
    assert_eq!(metadata.len(), 343_128);
    let runtime = Runtime::parse(&metadata, 419, 1, 42).expect("Bittensor Core V15");
    let hotkey = CORE_ADD_STAKE_HOTKEY;
    let params = core_params(hotkey, 0);
    let expected = hex::decode(EXPECTED_CALL).expect("call hex");
    let actual =
        runtime.compose_call("SubtensorModule", "add_stake", &params).expect("compose call");
    assert_eq!(actual, expected);
    let calls_ns = measure_observed(
        || {
            let mut checksum = 0u64;
            for index in 0..1_000 {
                let call = runtime
                    .compose_call(
                        "SubtensorModule",
                        "add_stake",
                        black_box(&core_params(hotkey, index as u16)),
                    )
                    .expect("compose call");
                checksum = checksum.wrapping_add(observe_bytes(&call));
            }
            checksum
        },
        observe_bytes(&expected) * 1_000,
    );
    out.push(Case {
        library: "Bittensor Core",
        version: "0.1.0",
        group: "calls",
        case: "add_stake_1000",
        input_bytes: None,
        operations: 1_000,
        measurement: calls_ns,
        output_bytes: Some(expected.len() * 1_000),
    });

    let seed = [0x22u8; 32];
    let crypto_operations = 8;
    let keypair_ns = measure(|| {
        let mut checksum = 0u64;
        for _ in 0..crypto_operations {
            let keypair =
                Keypair::from_seed(black_box(&seed), CRYPTO_SR25519).expect("sr25519 keypair");
            let public = keypair.public_key_bytes();
            checksum = checksum.wrapping_add(u64::from(public[0]) + u64::from(public[31]));
        }
        checksum
    });
    out.push(Case {
        library: "Bittensor Core",
        version: "0.1.0",
        group: "crypto",
        case: "sr25519_keypair",
        input_bytes: Some(seed.len()),
        operations: crypto_operations,
        measurement: keypair_ns,
        output_bytes: Some(96),
    });
    let keypair = Keypair::from_seed(&seed, CRYPTO_SR25519).expect("sr25519 keypair");
    let message = [9u8; 32];
    let signature = keypair.sign(&message).expect("sign");
    assert!(keypair.verify(&message, &signature).expect("verify"));
    let sign_ns = measure(|| {
        let mut checksum = 0u64;
        for _ in 0..crypto_operations {
            let signature = keypair.sign(black_box(&message)).expect("sign");
            checksum = checksum.wrapping_add(u64::from(signature[0]));
        }
        checksum
    });
    out.push(Case {
        library: "Bittensor Core",
        version: "0.1.0",
        group: "crypto",
        case: "sr25519_sign",
        input_bytes: Some(message.len()),
        operations: crypto_operations,
        measurement: sign_ns,
        output_bytes: Some(64),
    });
    let verify_ns = measure_observed(
        || {
            let mut verified = 0u64;
            for _ in 0..crypto_operations {
                verified += u64::from(
                    keypair.verify(black_box(&message), black_box(&signature)).expect("verify"),
                );
            }
            verified
        },
        crypto_operations as u64,
    );
    out.push(Case {
        library: "Bittensor Core",
        version: "0.1.0",
        group: "crypto",
        case: "sr25519_verify",
        input_bytes: Some(message.len()),
        operations: crypto_operations,
        measurement: verify_ns,
        output_bytes: None,
    });

    let transaction = TxParams {
        era: CoreValue::record(vec![
            ("period".into(), CoreValue::Int(128)),
            ("phase".into(), CoreValue::Int(2)),
        ]),
        nonce: 30_765,
        tip: 0,
        tip_asset_id: None,
        genesis_hash: [0; 32],
        era_block_hash: [0; 32],
        metadata_hash: None,
    };
    let signed_runtime = Runtime::parse(&metadata, 452, 1, 42).expect("Bittensor Core V15");
    let mut call_hotkey = [0u8; 32];
    for (index, byte) in call_hotkey.iter_mut().enumerate() {
        *byte = index as u8;
    }
    let signed_hotkey = ss58_from_public(call_hotkey, 42);
    let signed_once = || {
        let call = signed_runtime
            .compose_call("SubtensorModule", "add_stake", &core_params(&signed_hotkey, 0))
            .expect("compose call");
        let payload =
            signed_runtime.signature_payload(&call, &transaction).expect("signature payload");
        let signature = keypair.sign(&payload).expect("sign payload");
        let (extrinsic, _) = signed_runtime
            .encode_signed_extrinsic(&call, keypair.public_key_bytes(), &signature, 1, &transaction)
            .expect("signed extrinsic");
        extrinsic
    };
    let signed = signed_once();
    signed_runtime.decode_extrinsic(&signed, true).expect("decode signed extrinsic");
    let metal_signed = hex::decode(METAL_SIGNED_EXTRINSIC).expect("Metal signed extrinsic");
    assert_eq!(signed.len(), metal_signed.len());
    assert_eq!(&signed[..37], &metal_signed[..37]);
    assert_eq!(&signed[101..], &metal_signed[101..]);
    let signed_ns = measure(&signed_once);
    out.push(Case {
        library: "Bittensor Core",
        version: "0.1.0",
        group: "extrinsics",
        case: "add_stake_signed",
        input_bytes: Some(expected.len()),
        operations: 1,
        measurement: signed_ns,
        output_bytes: Some(signed.len()),
    });

    let shield_plaintext = hex::decode(METAL_SIGNED_EXTRINSIC).expect("Metal signed extrinsic");
    assert_eq!(shield_plaintext.len(), 153);
    let (decapsulation_key, encapsulation_key) = MlKem768::generate(&mut OsRng);
    let encapsulation_key_bytes = encapsulation_key.as_bytes();
    let shield_once =
        || seal(&encapsulation_key_bytes, &shield_plaintext, true).expect("Bittensor Core shield");
    let shielded = shield_once();
    assert_eq!(shielded.len(), 1_299);
    assert_eq!(&shielded[..16], &twox_128(&encapsulation_key_bytes)[..]);
    let kem_length = u16::from_le_bytes([shielded[16], shielded[17]]) as usize;
    let kem_start = 18;
    let nonce_start = kem_start + kem_length;
    let payload_start = nonce_start + MLKEM_NONCE_LEN;
    let kem_ciphertext =
        ml_kem::Ciphertext::<MlKem768>::try_from(&shielded[kem_start..nonce_start])
            .expect("ML-KEM ciphertext");
    let shared_secret =
        decapsulation_key.decapsulate(&kem_ciphertext).expect("ML-KEM decapsulation");
    let shared_secret_bytes: &[u8] = shared_secret.as_ref();
    let mut shield_key = [0u8; 32];
    shield_key.copy_from_slice(shared_secret_bytes);
    let plaintext = XChaCha20Poly1305::new((&shield_key).into())
        .decrypt(
            XNonce::from_slice(&shielded[nonce_start..payload_start]),
            Payload { msg: &shielded[payload_start..], aad: &[] },
        )
        .expect("Bittensor Core shield decrypt");
    assert_eq!(plaintext, shield_plaintext);
    let account_bytes = core_system_account();
    push_core_system_account_cases(out, &runtime, &account_bytes);

    let account_id_bytes = expected[2..34].to_vec();
    let expected_account = CoreValue::str(hotkey);
    let account_types = vec![String::from("AccountId")];
    let account_values = vec![account_id_bytes.clone()];
    let account_operations = 1_000;
    let account_decoded =
        runtime.decode_batch(&account_types, &account_values).expect("AccountId32 SS58");
    assert_eq!(account_decoded.as_slice(), std::slice::from_ref(&expected_account));
    let account_ss58_ns = measure_observed(
        || {
            let mut checksum = 0u64;
            for _ in 0..account_operations {
                let decoded = runtime
                    .decode_batch(&account_types, &account_values)
                    .expect("AccountId32 SS58");
                assert_eq!(decoded.as_slice(), std::slice::from_ref(&expected_account));
                checksum = checksum.wrapping_add(observe_core_values(&decoded));
            }
            checksum
        },
        hotkey.len() as u64 * account_operations as u64,
    );
    out.push(Case {
        library: "Bittensor Core",
        version: "0.1.0",
        group: "account_id",
        case: "decode_ss58",
        input_bytes: Some(32),
        operations: account_operations,
        measurement: account_ss58_ns,
        output_bytes: Some(hotkey.len()),
    });
    for (case, count) in
        [("account_id32_10", 10), ("account_id32_100", 100), ("account_id32_1000", 1_000)]
    {
        let types = vec![String::from("AccountId"); count];
        let values = vec![account_id_bytes.clone(); count];
        let decoded = runtime.decode_batch(&types, &values).expect("AccountId32 batch");
        assert_eq!(decoded.len(), count);
        assert!(decoded.iter().all(|value| value == &expected_account));
        let decode_ns = measure_observed(
            || {
                let decoded = runtime.decode_batch(&types, &values).expect("AccountId32 batch");
                assert!(decoded.iter().all(|value| value == &expected_account));
                assert_eq!(decoded.len(), count);
                observe_core_values(&decoded)
            },
            hotkey.len() as u64 * count as u64,
        );
        out.push(Case {
            library: "Bittensor Core",
            version: "0.1.0",
            group: "batches",
            case,
            input_bytes: Some(account_id_bytes.len() * count),
            operations: 1,
            measurement: decode_ns,
            output_bytes: None,
        });
    }

    let mut mixed_types = Vec::with_capacity(100);
    let mut mixed_values = Vec::with_capacity(100);
    let mut mixed_expected = Vec::with_capacity(100);
    for index in 0..100 {
        match index % 3 {
            0 => {
                mixed_types.push(String::from("AccountId"));
                mixed_values.push(account_id_bytes.clone());
                mixed_expected.push(expected_account.clone());
            }
            1 => {
                mixed_types.push(String::from("u32"));
                mixed_values.push(7u32.encode());
                mixed_expected.push(CoreValue::Int(7));
            }
            _ => {
                mixed_types.push(String::from("u128"));
                mixed_values.push(9u128.encode());
                mixed_expected.push(CoreValue::Int(9));
            }
        }
    }
    let mixed = runtime.decode_batch(&mixed_types, &mixed_values).expect("mixed batch");
    assert_eq!(mixed, mixed_expected);
    let mixed_ns = measure_observed(
        || {
            let decoded = runtime.decode_batch(&mixed_types, &mixed_values).expect("mixed batch");
            assert_eq!(decoded, mixed_expected);
            observe_core_values(&decoded)
        },
        34 * hotkey.len() as u64 + 33 * 7 + 33 * 9,
    );
    out.push(Case {
        library: "Bittensor Core",
        version: "0.1.0",
        group: "batches",
        case: "mixed_100",
        input_bytes: Some(mixed_values.iter().map(Vec::len).sum()),
        operations: 1,
        measurement: mixed_ns,
        output_bytes: None,
    });

    let weights = WeightsTlockPayload {
        hotkey: vec![0x44; 32],
        uids: (0..788).map(|index| index as u16).collect(),
        values: (0..788).map(|index| (index as u16).wrapping_mul(17)).collect(),
        version_key: 7,
    }
    .encode();
    let ciphertext = encrypt_and_compress(&weights, 1_000).expect("timelock encrypt");
    let signature = hex::decode(
        serde_json::from_str::<serde_json::Value>(
            &fs::read_to_string(root().join("tests/vectors/foreign_vectors.json"))
                .expect("foreign vectors"),
        )
        .expect("foreign vectors JSON")["vectors"]["quicknet_verify.valid_round_1000.signature"]
            .as_str()
            .expect("round 1000 signature"),
    )
    .expect("round 1000 signature hex");
    assert_eq!(decrypt_and_decompress(&ciphertext, &signature).expect("timelock decrypt"), weights,);
    let timelock_ns =
        measure(|| encrypt_and_compress(black_box(&weights), 1_000).expect("timelock encrypt"));
    let final_ciphertext = encrypt_and_compress(&weights, 1_000).expect("timelock encrypt");
    assert_eq!(
        decrypt_and_decompress(&final_ciphertext, &signature).expect("timelock decrypt"),
        weights,
    );
    out.push(Case {
        library: "Bittensor Core",
        version: "0.1.0",
        group: "timelock",
        case: "weights_788",
        input_bytes: Some(weights.len()),
        operations: 1,
        measurement: timelock_ns,
        output_bytes: Some(ciphertext.len()),
    });
}

fn subxt_params(hotkey: &[u8], variation: u16) -> SubxtValue {
    SubxtValue::named_composite([
        ("hotkey", SubxtValue::from_bytes(hotkey)),
        ("netuid", SubxtValue::u128(u128::from(variation) + 1)),
        ("amount_staked", SubxtValue::u128(u128::from(variation) + 1_000_000_000)),
    ])
}

fn subxt_call(metadata: &Metadata, params: SubxtValue) -> Vec<u8> {
    let payload = dynamic::tx("SubtensorModule", "add_stake", params);
    subxt::ext::frame_decode::extrinsics::encode_call_data(
        payload.pallet_name(),
        payload.call_name(),
        payload.call_data(),
        metadata,
        metadata.types(),
    )
    .expect("Subxt call")
}

fn subxt_generated_call(metadata: &Metadata, hotkey: [u8; 32], variation: u16) -> Vec<u8> {
    let payload = finney::tx().subtensor_module().add_stake(
        SubxtAccountId32(hotkey),
        finney::runtime_types::subtensor_runtime_common::NetUid(variation + 1),
        finney::runtime_types::subtensor_runtime_common::currency::TaoBalance(
            u64::from(variation) + 1_000_000_000,
        ),
    );
    subxt::ext::frame_decode::extrinsics::encode_call_data(
        payload.pallet_name(),
        payload.call_name(),
        payload.call_data(),
        metadata,
        metadata.types(),
    )
    .expect("Subxt generated call")
}

fn subxt_set_weights_call(metadata: &Metadata, variation: u16) -> Vec<u8> {
    let payload = finney::tx().subtensor_module().set_weights(
        finney::runtime_types::subtensor_runtime_common::NetUid(variation + 1),
        vec![1, 2],
        vec![100, 200],
        u64::from(variation),
    );
    subxt::ext::frame_decode::extrinsics::encode_call_data(
        payload.pallet_name(),
        payload.call_name(),
        payload.call_data(),
        metadata,
        metadata.types(),
    )
    .expect("Subxt generated set_weights")
}

fn fold_subxt_system_account(value: &SubxtValue, checksum: &mut u64, leaves: &mut usize) {
    if let Some(number) = value.as_u128() {
        *checksum = mix_system_account_leaf(*checksum, number);
        *leaves += 1;
    } else if let subxt::ext::scale_value::ValueDef::Composite(values) = &value.value {
        for value in values.values() {
            fold_subxt_system_account(value, checksum, leaves);
        }
    } else {
        panic!("unexpected System.Account value: {value:?}");
    }
}

fn subxt_cases(out: &mut Vec<Case>) {
    let bytes = fs::read(root().join("metadata/subtensor.scale")).expect("FINNEY V16 metadata");
    assert_eq!(bytes.len(), 463_315);
    let build_ns = measure(|| {
        let metadata = Metadata::decode(&mut black_box(&bytes[..])).expect("Subxt V16 metadata");
        black_box(metadata);
    });
    out.push(Case {
        library: "Subxt",
        version: "0.50.2",
        group: "runtime",
        case: "open_metadata",
        input_bytes: Some(bytes.len()),
        operations: 1,
        measurement: build_ns,
        output_bytes: None,
    });

    let metadata = Metadata::decode(&mut &bytes[..]).expect("Subxt V16 metadata");
    let expected = hex::decode(EXPECTED_CALL).expect("call hex");
    let hotkey: [u8; 32] = expected[2..34].try_into().expect("hotkey");
    let actual = subxt_generated_call(&metadata, hotkey, 0);
    assert_eq!(actual, expected);
    let calls_ns = measure_observed(
        || {
            let mut checksum = 0u64;
            for index in 0..1_000 {
                let call = subxt_generated_call(&metadata, hotkey, index as u16);
                checksum = checksum.wrapping_add(observe_bytes(&call));
            }
            checksum
        },
        observe_bytes(&expected) * 1_000,
    );
    out.push(Case {
        library: "Subxt",
        version: "0.50.2",
        group: "calls",
        case: "add_stake_1000",
        input_bytes: None,
        operations: 1_000,
        measurement: calls_ns,
        output_bytes: Some(expected.len() * 1_000),
    });

    let expected_set_weights =
        hex::decode("070001000801000200086400c8000000000000000000").expect("set_weights hex");
    assert_eq!(subxt_set_weights_call(&metadata, 0), expected_set_weights);
    let set_weights_operations = 64;
    let set_weights_ns = measure_observed(
        || {
            let mut checksum = 0u64;
            for index in 0..set_weights_operations {
                let call = subxt_set_weights_call(&metadata, index as u16);
                checksum = checksum.wrapping_add(observe_bytes(&call));
            }
            checksum
        },
        observe_bytes(&expected_set_weights) * set_weights_operations as u64,
    );
    out.push(Case {
        library: "Subxt",
        version: "0.50.2",
        group: "calls",
        case: "set_weights",
        input_bytes: None,
        operations: set_weights_operations,
        measurement: set_weights_ns,
        output_bytes: Some(expected_set_weights.len()),
    });

    let dynamic_actual = subxt_call(&metadata, subxt_params(&hotkey, 0));
    assert_eq!(dynamic_actual, expected);
    let dynamic_operations = 64;
    let dynamic_call_ns = measure_observed(
        || {
            let mut checksum = 0u64;
            for index in 0..dynamic_operations {
                let call = subxt_call(&metadata, black_box(subxt_params(&hotkey, index as u16)));
                checksum = checksum.wrapping_add(observe_bytes(&call));
            }
            checksum
        },
        observe_bytes(&expected) * dynamic_operations as u64,
    );
    out.push(Case {
        library: "Subxt",
        version: "0.50.2",
        group: "calls",
        case: "add_stake_dynamic",
        input_bytes: None,
        operations: dynamic_operations,
        measurement: dynamic_call_ns,
        output_bytes: Some(expected.len()),
    });

    let account_bytes = hex::decode(
        "0300000000000000010000000000000063c0eef17d8d03000000000000000000000000000000000000000000000000000000000000000080",
    )
    .expect("System.Account hex");
    let account_type = metadata
        .pallet_by_name("System")
        .and_then(|pallet| pallet.storage())
        .and_then(|storage| storage.entry_by_name("Account"))
        .map(|entry| entry.value_ty())
        .expect("System.Account metadata");
    for (case, count) in [("system_account_100", 100), ("system_account_1000", 1_000)] {
        let values = system_account_inputs(&account_bytes, count);
        let decode = |input: &[u8]| {
            let mut remaining = input;
            let decoded =
                SubxtValue::decode_as_type(&mut remaining, account_type, metadata.types())
                    .expect("Subxt System.Account");
            assert!(remaining.is_empty());
            decoded
        };
        let first = decode(&values[0]);
        assert_ne!(decode(&values[count - 1]), first);
        let expected_checksum = checksum_encoded_system_accounts(&values);
        let decode_ns = measure_observed(
            || {
                let mut checksum = SYSTEM_ACCOUNT_CHECKSUM_SEED;
                for input in black_box(&values) {
                    let decoded = decode(input);
                    let mut leaves = 0;
                    fold_subxt_system_account(&decoded, &mut checksum, &mut leaves);
                    assert_eq!(leaves, SYSTEM_ACCOUNT_LEAF_COUNT);
                }
                checksum
            },
            expected_checksum,
        );
        out.push(Case {
            library: "Subxt",
            version: "0.50.2",
            group: "storage_dynamic_raw",
            case,
            input_bytes: Some(account_bytes.len() * count),
            operations: count,
            measurement: decode_ns,
            output_bytes: None,
        });
    }

    let active_bytes = [8u8, 1, 0];
    let active_type = metadata
        .pallet_by_name("SubtensorModule")
        .and_then(|pallet| pallet.storage())
        .and_then(|storage| storage.entry_by_name("Active"))
        .map(|entry| entry.value_ty())
        .expect("SubtensorModule.Active metadata");
    let active = SubxtValue::decode_as_type(&mut &active_bytes[..], active_type, metadata.types())
        .expect("Subxt Active");
    assert_eq!(
        active,
        SubxtValue::unnamed_composite([SubxtValue::bool(true), SubxtValue::bool(false)]),
    );
    let active_ns = measure_observed(
        || {
            let mut checksum = 0;
            for _ in 0..1_000 {
                let mut remaining = &active_bytes[..];
                let decoded =
                    SubxtValue::decode_as_type(&mut remaining, active_type, metadata.types())
                        .expect("Subxt Active");
                assert!(remaining.is_empty());
                assert_eq!(decoded, active);
                let subxt::ext::scale_value::ValueDef::Composite(values) = decoded.value else {
                    panic!("Subxt Active composite");
                };
                checksum += values.len() as u64;
            }
            checksum
        },
        2_000,
    );
    out.push(Case {
        library: "Subxt",
        version: "0.50.2",
        group: "storage_dynamic",
        case: "active_1000",
        input_bytes: Some(active_bytes.len() * 1_000),
        operations: 1_000,
        measurement: active_ns,
        output_bytes: None,
    });

    let mut event_inputs = [[0u8; 41]; 1_000];
    for (index, input) in event_inputs.iter_mut().enumerate() {
        input[0] = 0;
        input[1..33].fill(0x5a);
        input[1] = index as u8;
        input[33..41].copy_from_slice(&((index as u64) + 1).to_le_bytes());
    }
    let event_type = metadata
        .pallet_by_name("Balances")
        .and_then(|pallet| pallet.event_ty_id())
        .expect("Balances event metadata");
    let event = SubxtValue::decode_as_type(&mut &event_inputs[0][..], event_type, metadata.types())
        .expect("Subxt Balances event");
    let expected_events: Vec<_> = (0..1_000)
        .map(|index| {
            let mut account = [0x5a; 32];
            account[0] = index as u8;
            SubxtValue::named_variant(
                "Endowed",
                [
                    ("account", SubxtValue::unnamed_composite([SubxtValue::from_bytes(account)])),
                    ("free_balance", SubxtValue::unnamed_composite([SubxtValue::u128(index + 1)])),
                ],
            )
        })
        .collect();
    assert_eq!(event, expected_events[0]);
    let event_ns = measure_observed(
        || {
            let mut checksum = 0;
            for (input, expected) in black_box(&event_inputs).iter().zip(&expected_events) {
                let mut remaining = &input[..];
                let decoded =
                    SubxtValue::decode_as_type(&mut remaining, event_type, metadata.types())
                        .expect("Subxt Balances event");
                assert!(remaining.is_empty());
                assert_eq!(&decoded, expected);
                checksum += u64::try_from(
                    decoded
                        .at("free_balance")
                        .at(0)
                        .and_then(SubxtValue::as_u128)
                        .expect("Subxt Endowed balance"),
                )
                .expect("Subxt Endowed u64 balance");
            }
            checksum
        },
        500_500,
    );
    out.push(Case {
        library: "Subxt",
        version: "0.50.2",
        group: "event_dynamic",
        case: "balances_1000",
        input_bytes: Some(41 * 1_000),
        operations: 1_000,
        measurement: event_ns,
        output_bytes: None,
    });

    let nonce_accounts: Vec<_> = (0..1_000)
        .map(|index| {
            let mut account = [0x5a; 32];
            account[0] = index as u8;
            SubxtAccountId32(account)
        })
        .collect();
    let nonce_results: Vec<_> = (0..1_000).map(|index| (index as u32).encode()).collect();
    let nonce_payload =
        finney::runtime_apis().account_nonce_api().account_nonce(nonce_accounts[0].clone());
    let nonce_args = nonce_payload.args().encode();
    assert_eq!(nonce_args.len(), 32);
    assert_eq!(u32::decode(&mut &nonce_results[7][..]).expect("nonce result"), 7,);
    let nonce_ns = measure_observed(
        || {
            let mut checksum = 0u64;
            for index in 0..1_000 {
                let payload = finney::runtime_apis()
                    .account_nonce_api()
                    .account_nonce(nonce_accounts[index].clone());
                let args = payload.args().encode();
                let result = u32::decode_all(&mut &nonce_results[index][..]).expect("nonce result");
                assert_eq!(args.as_slice(), &nonce_accounts[index].0);
                assert_eq!(result, index as u32);
                checksum = checksum.wrapping_add(args.len() as u64 + u64::from(result));
            }
            checksum
        },
        531_500,
    );
    out.push(Case {
        library: "Subxt",
        version: "0.50.2",
        group: "runtime_api",
        case: "account_nonce_1000",
        input_bytes: Some(36_000),
        operations: 1_000,
        measurement: nonce_ns,
        output_bytes: Some(36_000),
    });

    let account_bytes =
        hex::decode("b220508024ce70b0dd91910806fbda4614701cb762f669276fe978636c4ff80c")
            .expect("account id");
    let account_expected: [u8; 32] = account_bytes.clone().try_into().expect("32 bytes");
    let mut account_inputs = [account_expected; 256];
    for (index, input) in account_inputs.iter_mut().enumerate() {
        input[0] ^= index as u8;
        input[31] = input[31].wrapping_add(index as u8);
    }
    let account_string = "5G6Fyo6U2fDhJXDJGp4Dr6XViVCdPcryiyLBDsusguSRcYvJ";
    let account_operations = 100_000;
    let account_decoded =
        SubxtAccountId32::decode_all(&mut &account_bytes[..]).expect("Subxt AccountId32");
    assert_eq!(account_decoded.0, account_expected);
    let raw_expected = (0..account_operations).fold(0u64, |sum, index| {
        let input = &account_inputs[index & 255];
        sum.wrapping_add(u64::from(input[0]) + u64::from(input[31]))
    });
    let raw_ns = measure_observed(
        || {
            let mut checksum = 0u64;
            for index in 0..account_operations {
                let input = black_box(&account_inputs[index & 255]);
                let decoded =
                    SubxtAccountId32::decode_all(&mut &input[..]).expect("Subxt AccountId32");
                assert_eq!(decoded.0, *input);
                checksum = checksum
                    .wrapping_add(u64::from(decoded.0[0]))
                    .wrapping_add(u64::from(decoded.0[31]));
            }
            checksum
        },
        raw_expected,
    );
    out.push(Case {
        library: "Subxt",
        version: "0.50.2",
        group: "account_id",
        case: "decode_raw",
        input_bytes: Some(32),
        operations: account_operations,
        measurement: raw_ns,
        output_bytes: Some(32),
    });
    assert_eq!(account_decoded.to_string(), account_string);
    let ss58_operations = 1_000;
    let ss58_ns = measure_observed(
        || {
            let mut checksum = 0u64;
            for _ in 0..ss58_operations {
                let decoded = SubxtAccountId32::decode_all(&mut &account_bytes[..])
                    .expect("Subxt AccountId32");
                assert_eq!(decoded.0, account_expected);
                let formatted = decoded.to_string();
                assert_eq!(formatted, account_string);
                checksum = checksum.wrapping_add(formatted.len() as u64);
            }
            checksum
        },
        account_string.len() as u64 * ss58_operations as u64,
    );
    out.push(Case {
        library: "Subxt",
        version: "0.50.2",
        group: "account_id",
        case: "decode_ss58",
        input_bytes: Some(32),
        operations: ss58_operations,
        measurement: ss58_ns,
        output_bytes: Some(account_string.len()),
    });
}

fn scale_case<T>(
    name: &'static str,
    values: [T; 2],
    observe: impl Fn(&T) -> u64,
    operations: usize,
    out: &mut Vec<Case>,
) where
    T: Encode + DecodeAll + PartialEq,
{
    let encoded = values[0].encode();
    for value in &values {
        let bytes = value.encode();
        let decoded = T::decode_all(&mut &bytes[..]).expect("complete SCALE decode");
        assert!(decoded == *value);
    }
    let expected =
        (0..operations).fold(0u64, |sum, index| sum.wrapping_add(observe(&values[index & 1])));
    let ns = measure_observed(
        || {
            let mut checksum = 0u64;
            for index in 0..operations {
                let value = black_box(&values[index & 1]);
                let encoded = value.encode();
                let decoded = T::decode_all(&mut &encoded[..]).expect("complete SCALE decode");
                assert!(decoded == *value);
                checksum = checksum.wrapping_add(observe(&decoded));
            }
            checksum
        },
        expected,
    );
    out.push(Case {
        library: "parity-scale-codec",
        version: "3.7.5",
        group: "scale",
        case: name,
        input_bytes: Some(encoded.len()),
        operations,
        measurement: ns,
        output_bytes: Some(encoded.len()),
    });
}

fn scale_cases(out: &mut Vec<Case>) {
    let account_id: [u8; 32] =
        hex::decode("b220508024ce70b0dd91910806fbda4614701cb762f669276fe978636c4ff80c")
            .expect("account id")
            .try_into()
            .expect("32-byte account id");
    let mut other_account_id = account_id;
    other_account_id[0] ^= 1;
    scale_case(
        "u32_roundtrip",
        [0x1234_5678u32, 0x1234_5679],
        |value| u64::from(*value),
        100_000,
        out,
    );
    scale_case(
        "u64_roundtrip",
        [0x0123_4567_89ab_cdefu64, 0x0123_4567_89ab_cdee],
        |value| *value & 0xffff,
        100_000,
        out,
    );
    scale_case(
        "compact_u32_roundtrip",
        [Compact(1_000_000u32), Compact(1_000_001)],
        |value| u64::from(value.0),
        100_000,
        out,
    );
    scale_case(
        "h256_roundtrip",
        [[0xabu8; 32], [0xacu8; 32]],
        |value| u64::from(value[0]) + u64::from(value[31]),
        100_000,
        out,
    );
    scale_case(
        "account_id32_roundtrip",
        [account_id, other_account_id],
        |value| u64::from(value[0]) + u64::from(value[31]),
        100_000,
        out,
    );
    let account_operations = 100_000;
    let mut account_inputs = [account_id; 256];
    for (index, input) in account_inputs.iter_mut().enumerate() {
        input[0] ^= index as u8;
        input[31] = input[31].wrapping_add(index as u8);
    }
    let account_decoded =
        <[u8; 32]>::decode_all(&mut &account_inputs[0][..]).expect("AccountId32 decode");
    assert_eq!(account_decoded, account_id);
    let raw_expected = (0..account_operations).fold(0u64, |sum, index| {
        let input = &account_inputs[index & 255];
        sum.wrapping_add(u64::from(input[0]) + u64::from(input[31]))
    });
    let account_ns = measure_observed(
        || {
            let mut checksum = 0u64;
            for index in 0..account_operations {
                let input = black_box(&account_inputs[index & 255]);
                let decoded = <[u8; 32]>::decode_all(&mut &input[..]).expect("AccountId32 decode");
                assert_eq!(decoded, *input);
                checksum = checksum
                    .wrapping_add(u64::from(decoded[0]))
                    .wrapping_add(u64::from(decoded[31]));
            }
            checksum
        },
        raw_expected,
    );
    out.push(Case {
        library: "parity-scale-codec",
        version: "3.7.5",
        group: "account_id",
        case: "decode_raw",
        input_bytes: Some(32),
        operations: account_operations,
        measurement: account_ns,
        output_bytes: Some(32),
    });
    scale_case(
        "string_roundtrip",
        [String::from("Bittensor"), String::from("Bittenspr")],
        |value| value.len() as u64 + u64::from(value.as_bytes()[0]),
        20_000,
        out,
    );
    scale_case(
        "tuple_roundtrip",
        [(7u32, 9u64, true), (8, 10, false)],
        |value| u64::from(value.0) + value.1 + u64::from(value.2),
        100_000,
        out,
    );
    scale_case(
        "vec_u32_64_roundtrip",
        [vec![7u32; 64], vec![8u32; 64]],
        |value| u64::from(value[0]) + u64::from(value[value.len() - 1]),
        2_048,
        out,
    );
    scale_case(
        "vec_u32_1024_roundtrip",
        [vec![7u32; 1_024], vec![8u32; 1_024]],
        |value| u64::from(value[0]) + u64::from(value[value.len() - 1]),
        256,
        out,
    );
    scale_case(
        "vec_u32_16384_roundtrip",
        [vec![7u32; 16_384], vec![8u32; 16_384]],
        |value| u64::from(value[0]) + u64::from(value[value.len() - 1]),
        16,
        out,
    );
}

fn metal_vec_u32_case(case: &'static str, length: usize, operations: usize, out: &mut Vec<Case>) {
    let mut encoded = vec![0u8; length * 4 + 5];
    let values = [vec![7u32; length], vec![8u32; length]];
    let mut decoded = vec![0u32; length];
    let encoded_bytes = length * 4
        + if length < 64 {
            1
        } else if length < 16_384 {
            2
        } else {
            4
        };
    let measurement = measure_observed(
        || {
            let mut written = 0;
            let mut decoded_length = 0;
            let mut consumed = 0;
            let mut checksum = 0u64;
            for index in 0..operations {
                let value = &values[index & 1];
                let encode_status = unsafe {
                    bittensor_metal_scale_u32_sequence_encode(
                        U32Slice { ptr: value.as_ptr(), len: length },
                        mut_slice(&mut encoded),
                        &mut written,
                    )
                };
                let decode_status = unsafe {
                    bittensor_metal_scale_u32_sequence_decode(
                        slice(&encoded[..written]),
                        U32MutSlice { ptr: decoded.as_mut_ptr(), len: decoded.len() },
                        &mut decoded_length,
                        &mut consumed,
                    )
                };
                assert_eq!((encode_status, decode_status), (0, 0));
                assert_eq!((decoded_length, consumed), (length, written));
                assert_eq!(&decoded, value);
                checksum =
                    checksum.wrapping_add(u64::from(decoded[0]) + u64::from(decoded[length - 1]));
            }
            checksum
        },
        15 * operations as u64,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "scale",
        case,
        input_bytes: Some(encoded_bytes),
        operations,
        measurement: measurement,
        output_bytes: Some(encoded_bytes),
    });
}

fn metal_batch_cases(out: &mut Vec<Case>) {
    let account = MetalAccountId32 {
        bytes: hex32("b220508024ce70b0dd91910806fbda4614701cb762f669276fe978636c4ff80c"),
    };
    let expected_ss58 = b"5G6Fyo6U2fDhJXDJGp4Dr6XViVCdPcryiyLBDsusguSRcYvJ";
    for (case, count) in
        [("account_id32_10", 10), ("account_id32_100", 100), ("account_id32_1000", 1_000)]
    {
        let measurement = measure_observed(
            || {
                let mut checksum = 0u64;
                let mut decoded = MetalAccountId32 { bytes: [0; 32] };
                let mut formatted = [0u8; 48];
                let mut written = 0;
                for _ in 0..count {
                    let status = unsafe {
                        bittensor_metal_scale_array_decode(
                            slice(&account.bytes),
                            mut_slice(&mut decoded.bytes),
                        )
                    };
                    assert_eq!(status, 0);
                    assert_eq!(decoded.bytes, account.bytes);
                    let status = unsafe {
                        bittensor_metal_crypto_ss58_encode(
                            &decoded,
                            42,
                            mut_slice(&mut formatted),
                            &mut written,
                        )
                    };
                    assert_eq!(status, 0);
                    assert_eq!(written, expected_ss58.len());
                    assert_eq!(&formatted[..written], expected_ss58);
                    checksum += written as u64;
                }
                checksum
            },
            expected_ss58.len() as u64 * count as u64,
        );
        out.push(Case {
            library: "Bittensor Metal",
            version: "0.1.0",
            group: "batches",
            case,
            input_bytes: Some(account.bytes.len() * count),
            operations: 1,
            measurement: measurement,
            output_bytes: Some(expected_ss58.len() * count),
        });
    }

    let u32_bytes = 7u32.to_le_bytes();
    let mut u128_bytes = [0u8; 16];
    u128_bytes[0] = 9;
    let mixed = measure_observed(
        || {
            let mut checksum = 0u64;
            let mut formatted = [0u8; 48];
            let mut formatted_length = 0;
            let mut decoded_u32 = 0;
            let mut decoded_u128 = [0u8; 16];
            for index in 0..100 {
                match index % 3 {
                    0 => {
                        let mut decoded = MetalAccountId32 { bytes: [0; 32] };
                        let status = unsafe {
                            bittensor_metal_scale_array_decode(
                                slice(&account.bytes),
                                mut_slice(&mut decoded.bytes),
                            )
                        };
                        assert_eq!(status, 0);
                        assert_eq!(decoded.bytes, account.bytes);
                        let status = unsafe {
                            bittensor_metal_crypto_ss58_encode(
                                &decoded,
                                42,
                                mut_slice(&mut formatted),
                                &mut formatted_length,
                            )
                        };
                        assert_eq!(status, 0);
                        assert_eq!(formatted_length, expected_ss58.len());
                        assert_eq!(&formatted[..formatted_length], expected_ss58);
                        checksum += formatted_length as u64;
                    }
                    1 => {
                        let status = unsafe {
                            bittensor_metal_scale_u32_decode(u32_bytes.as_ptr(), &mut decoded_u32)
                        };
                        assert_eq!(status, 0);
                        assert_eq!(decoded_u32, 7);
                        checksum += u64::from(decoded_u32);
                    }
                    _ => {
                        let status = unsafe {
                            bittensor_metal_scale_array_decode(
                                slice(&u128_bytes),
                                mut_slice(&mut decoded_u128),
                            )
                        };
                        assert_eq!(status, 0);
                        assert_eq!(decoded_u128, u128_bytes);
                        checksum += u64::from(decoded_u128[0]);
                    }
                }
            }
            checksum
        },
        34 * expected_ss58.len() as u64 + 33 * 7 + 33 * 9,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "batches",
        case: "mixed_100",
        input_bytes: Some(34 * 32 + 33 * 4 + 33 * 16),
        operations: 1,
        measurement: mixed,
        output_bytes: None,
    });
}

fn metal_scale_cases(out: &mut Vec<Case>) {
    let operations = 100_000;
    let u32_values = [0x1234_5678u32, 0x1234_5679];
    let u32_ns = measure_observed(
        || {
            let mut decoded = 0;
            let mut checksum = 0u64;
            for index in 0..operations {
                let mut encoded = [0u8; 4];
                let encode_status = unsafe {
                    bittensor_metal_scale_u32_encode(u32_values[index & 1], encoded.as_mut_ptr())
                };
                let decode_status =
                    unsafe { bittensor_metal_scale_u32_decode(encoded.as_ptr(), &mut decoded) };
                assert_eq!((encode_status, decode_status, decoded), (0, 0, u32_values[index & 1]));
                checksum = checksum.wrapping_add(u64::from(decoded));
            }
            checksum
        },
        (u64::from(u32_values[0]) + u64::from(u32_values[1])) * (operations / 2) as u64,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "scale",
        case: "u32_roundtrip",
        input_bytes: Some(4),
        operations,
        measurement: u32_ns,
        output_bytes: Some(4),
    });

    let h256 = [[0xabu8; 32], [0xacu8; 32]];
    let h256_ns = measure_observed(
        || {
            let mut decoded = [0u8; 32];
            let mut checksum = 0u64;
            for index in 0..operations {
                let mut encoded = [0u8; 32];
                let encode_status = unsafe {
                    bittensor_metal_scale_array_encode(
                        slice(&h256[index & 1]),
                        mut_slice(&mut encoded),
                    )
                };
                let decode_status = unsafe {
                    bittensor_metal_scale_array_decode(slice(&encoded), mut_slice(&mut decoded))
                };
                assert_eq!((encode_status, decode_status), (0, 0));
                assert_eq!(decoded, h256[index & 1]);
                checksum = checksum
                    .wrapping_add(u64::from(decoded[0]))
                    .wrapping_add(u64::from(decoded[31]));
            }
            checksum
        },
        (u64::from(h256[0][0])
            + u64::from(h256[0][31])
            + u64::from(h256[1][0])
            + u64::from(h256[1][31]))
            * (operations / 2) as u64,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "scale",
        case: "h256_roundtrip",
        input_bytes: Some(32),
        operations,
        measurement: h256_ns,
        output_bytes: Some(32),
    });

    let u64_values = [0x0123_4567_89ab_cdefu64, 0x0123_4567_89ab_cdee];
    let u64_ns = measure_observed(
        || {
            let mut decoded = 0;
            let mut checksum = 0u64;
            for index in 0..operations {
                let mut encoded = [0u8; 8];
                let encode_status = unsafe {
                    bittensor_metal_scale_u64_encode(u64_values[index & 1], encoded.as_mut_ptr())
                };
                let decode_status =
                    unsafe { bittensor_metal_scale_u64_decode(encoded.as_ptr(), &mut decoded) };
                assert_eq!((encode_status, decode_status, decoded), (0, 0, u64_values[index & 1]));
                checksum = checksum.wrapping_add(decoded & 0xffff);
            }
            checksum
        },
        ((u64_values[0] & 0xffff) + (u64_values[1] & 0xffff)) * (operations / 2) as u64,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "scale",
        case: "u64_roundtrip",
        input_bytes: Some(8),
        operations,
        measurement: u64_ns,
        output_bytes: Some(8),
    });

    let compact_values = [1_000_000u64, 1_000_001];
    let compact_ns = measure_observed(
        || {
            let mut written = 0;
            let mut decoded = 0;
            let mut consumed = 0;
            let mut checksum = 0u64;
            for index in 0..operations {
                let mut encoded = [0u8; 9];
                let encode_status = unsafe {
                    bittensor_metal_scale_compact_u64_encode(
                        compact_values[index & 1],
                        mut_slice(&mut encoded),
                        &mut written,
                    )
                };
                let decode_status = unsafe {
                    bittensor_metal_scale_compact_u32_decode(
                        slice(&encoded[..written]),
                        &mut decoded,
                        &mut consumed,
                    )
                };
                assert_eq!((encode_status, decode_status), (0, 0));
                assert_eq!((decoded, consumed), (compact_values[index & 1] as u32, written));
                checksum = checksum.wrapping_add(u64::from(decoded));
            }
            checksum
        },
        (compact_values[0] + compact_values[1]) * (operations / 2) as u64,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "scale",
        case: "compact_u32_roundtrip",
        input_bytes: Some(4),
        operations,
        measurement: compact_ns,
        output_bytes: Some(4),
    });

    let string_operations = 20_000;
    let strings: [&[u8]; 2] = [b"Bittensor", b"Bittenspr"];
    let mut string_encoded = [0u8; 10];
    let string_ns = measure_observed(
        || {
            let mut written = 0;
            let mut decoded = Slice { pointer: std::ptr::null(), length: 0 };
            let mut consumed = 0;
            let mut checksum = 0u64;
            for index in 0..string_operations {
                let encode_status = unsafe {
                    bittensor_metal_scale_string_encode(
                        slice(strings[index & 1]),
                        mut_slice(&mut string_encoded),
                        &mut written,
                    )
                };
                let decode_status = unsafe {
                    bittensor_metal_scale_string_decode(
                        slice(&string_encoded[..written]),
                        &mut decoded,
                        &mut consumed,
                    )
                };
                assert_eq!((encode_status, decode_status), (0, 0));
                assert_eq!(consumed, written);
                assert_eq!((decoded.length, written), (strings[index & 1].len(), 10));
                assert_eq!(decoded.pointer, unsafe {
                    string_encoded.as_ptr().add(written - decoded.length)
                });
                let bytes = unsafe { std::slice::from_raw_parts(decoded.pointer, decoded.length) };
                assert_eq!(bytes, strings[index & 1]);
                checksum =
                    checksum.wrapping_add(bytes.len() as u64).wrapping_add(u64::from(bytes[0]));
            }
            checksum
        },
        (strings[0].len() as u64 + u64::from(strings[0][0])) * string_operations as u64,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "scale",
        case: "string_roundtrip",
        input_bytes: Some(10),
        operations: string_operations,
        measurement: string_ns,
        output_bytes: Some(10),
    });

    let account = MetalAccountId32 {
        bytes: hex32("b220508024ce70b0dd91910806fbda4614701cb762f669276fe978636c4ff80c"),
    };
    let mut other_account = account;
    other_account.bytes[0] ^= 1;
    let accounts = [account, other_account];
    let account_operations = 100_000;
    let account_roundtrip_ns = measure_observed(
        || {
            let mut decoded = MetalAccountId32 { bytes: [0; 32] };
            let mut checksum = 0u64;
            for index in 0..account_operations {
                let mut encoded = [0u8; 32];
                let encode_status = unsafe {
                    bittensor_metal_scale_array_encode(
                        slice(&accounts[index & 1].bytes),
                        mut_slice(&mut encoded),
                    )
                };
                let decode_status = unsafe {
                    bittensor_metal_scale_array_decode(
                        slice(&encoded),
                        mut_slice(&mut decoded.bytes),
                    )
                };
                assert_eq!((encode_status, decode_status), (0, 0));
                assert_eq!(decoded.bytes, accounts[index & 1].bytes);
                checksum = checksum
                    .wrapping_add(u64::from(decoded.bytes[0]))
                    .wrapping_add(u64::from(decoded.bytes[31]));
            }
            checksum
        },
        (u64::from(accounts[0].bytes[0])
            + u64::from(accounts[0].bytes[31])
            + u64::from(accounts[1].bytes[0])
            + u64::from(accounts[1].bytes[31]))
            * (account_operations / 2) as u64,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "scale",
        case: "account_id32_roundtrip",
        input_bytes: Some(32),
        operations: account_operations,
        measurement: account_roundtrip_ns,
        output_bytes: Some(32),
    });

    let tuple_ns = measure_observed(
        || {
            let mut status = 0;
            let mut first = 0;
            let mut second = 0;
            let mut third = 0;
            let mut checksum = 0u64;
            for index in 0..operations {
                let variation = index & 1;
                let mut encoded = [0u8; 13];
                status |= unsafe {
                    bittensor_metal_scale_u32_encode(7 + variation as u32, encoded.as_mut_ptr())
                };
                status |= unsafe {
                    bittensor_metal_scale_u64_encode(
                        9 + variation as u64,
                        encoded.as_mut_ptr().add(4),
                    )
                };
                status |= unsafe {
                    bittensor_metal_scale_bool_encode(
                        (variation ^ 1) as u8,
                        encoded.as_mut_ptr().add(12),
                    )
                };
                status |= unsafe { bittensor_metal_scale_u32_decode(encoded.as_ptr(), &mut first) };
                status |= unsafe {
                    bittensor_metal_scale_u64_decode(encoded.as_ptr().add(4), &mut second)
                };
                status |= unsafe {
                    bittensor_metal_scale_bool_decode(encoded.as_ptr().add(12), &mut third)
                };
                assert_eq!(
                    (status, first, second, third),
                    (0, 7 + variation as u32, 9 + variation as u64, (variation ^ 1) as u8)
                );
                checksum = checksum
                    .wrapping_add(u64::from(first))
                    .wrapping_add(second)
                    .wrapping_add(u64::from(third));
            }
            checksum
        },
        (7 + 9 + 1 + 8 + 10) * (operations / 2) as u64,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "scale",
        case: "tuple_roundtrip",
        input_bytes: Some(13),
        operations,
        measurement: tuple_ns,
        output_bytes: Some(13),
    });

    metal_vec_u32_case("vec_u32_64_roundtrip", 64, 2_048, out);
    metal_vec_u32_case("vec_u32_1024_roundtrip", 1_024, 256, out);
    metal_vec_u32_case("vec_u32_16384_roundtrip", 16_384, 16, out);

    let mut raw_inputs = [account.bytes; 256];
    for (index, input) in raw_inputs.iter_mut().enumerate() {
        input[0] ^= index as u8;
        input[31] = input[31].wrapping_add(index as u8);
    }
    let raw_expected = (0..account_operations).fold(0u64, |sum, index| {
        let input = &raw_inputs[index & 255];
        sum.wrapping_add(u64::from(input[0]) + u64::from(input[31]))
    });
    let account_raw_ns = measure_observed(
        || {
            let mut decoded = MetalAccountId32 { bytes: [0; 32] };
            let mut checksum = 0u64;
            for index in 0..account_operations {
                let input = black_box(&raw_inputs[index & 255]);
                let status = unsafe {
                    bittensor_metal_scale_array_decode(slice(input), mut_slice(&mut decoded.bytes))
                };
                assert_eq!(status, 0);
                assert_eq!(decoded.bytes, *input);
                checksum = checksum
                    .wrapping_add(u64::from(decoded.bytes[0]))
                    .wrapping_add(u64::from(decoded.bytes[31]));
            }
            checksum
        },
        raw_expected,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "account_id",
        case: "decode_raw",
        input_bytes: Some(32),
        operations: account_operations,
        measurement: account_raw_ns,
        output_bytes: Some(32),
    });
    let expected_ss58 = b"5G6Fyo6U2fDhJXDJGp4Dr6XViVCdPcryiyLBDsusguSRcYvJ";
    let ss58_operations = 1_000;
    let account_ss58_ns = measure_observed(
        || {
            let mut decoded = MetalAccountId32 { bytes: [0; 32] };
            let mut formatted = [0u8; 48];
            let mut written = 0;
            let mut checksum = 0u64;
            for _ in 0..ss58_operations {
                let status = unsafe {
                    bittensor_metal_scale_array_decode(
                        slice(&account.bytes),
                        mut_slice(&mut decoded.bytes),
                    )
                };
                assert_eq!(status, 0);
                assert_eq!(decoded.bytes, account.bytes);
                let status = unsafe {
                    bittensor_metal_crypto_ss58_encode(
                        &decoded,
                        42,
                        mut_slice(&mut formatted),
                        &mut written,
                    )
                };
                assert_eq!(status, 0);
                assert_eq!(written, expected_ss58.len());
                assert_eq!(&formatted[..written], expected_ss58);
                checksum += written as u64;
            }
            checksum
        },
        expected_ss58.len() as u64 * ss58_operations as u64,
    );
    out.push(Case {
        library: "Bittensor Metal",
        version: "0.1.0",
        group: "account_id",
        case: "decode_ss58",
        input_bytes: Some(32),
        operations: ss58_operations,
        measurement: account_ss58_ns,
        output_bytes: Some(expected_ss58.len()),
    });
}

fn metal_u256(value: u64) -> MetalU256 {
    let mut bytes = [0u8; 32];
    bytes[..8].copy_from_slice(&value.to_le_bytes());
    MetalU256 { bytes }
}

fn metal_eip1559() -> Vec<u8> {
    let data = [0xde, 0xad, 0xbe, 0xef];
    let mut value = metal_u256(7);
    value.bytes[25] = 1;
    let transaction = MetalEip1559Transaction {
        chain_id: 42,
        nonce_le: metal_u256(0x3fff),
        max_priority_fee_per_gas_le: metal_u256(1_000_000_000),
        max_fee_per_gas_le: metal_u256(100_000_000_000),
        gas_limit_le: metal_u256(21_000),
        to: MetalOptionalH160 { value: MetalH160 { bytes: [0x11; 20] }, present: 1 },
        value_le: value,
        data: slice(&data),
        access_list_rlp: Slice { pointer: std::ptr::null(), length: 0 },
    };
    let mut private_key = MetalEcdsaPrivateKey { bytes: [0; 32] };
    private_key.bytes[31] = 1;
    let mut output = [0u8; 512];
    let mut written = 0;
    let status = unsafe {
        bittensor_metal_evm_eip1559_transaction_sign(
            &transaction,
            &private_key,
            mut_slice(&mut output),
            &mut written,
        )
    };
    assert_eq!(status, 0);
    output[..written].to_vec()
}

fn alloy_eip1559_envelope() -> (TxEnvelope, Address) {
    let mut private_key = [0u8; 32];
    private_key[31] = 1;
    let signer = PrivateKeySigner::from_bytes(&B256::from(private_key)).expect("Alloy signer");
    let signer_address = signer.address();
    let transaction = TxEip1559 {
        chain_id: 42,
        nonce: 0x3fff,
        gas_limit: 21_000,
        to: TxKind::Call(Address::from([0x11; 20])),
        value: (U256::from(1u64) << 200) | U256::from(7u64),
        input: Bytes::from_static(&[0xde, 0xad, 0xbe, 0xef]),
        max_fee_per_gas: 100_000_000_000,
        max_priority_fee_per_gas: 1_000_000_000,
        access_list: AccessList::default(),
    };
    let signature =
        signer.sign_hash_sync(&transaction.signature_hash()).expect("Alloy EIP-1559 signature");
    (transaction.into_signed(signature).into(), signer_address)
}

fn alloy_cases(out: &mut Vec<Case>) {
    let expected = metal_eip1559();
    let (envelope, signer) = alloy_eip1559_envelope();
    assert_eq!(envelope.recover_signer().expect("Alloy signer recovery"), signer,);
    assert_eq!(envelope.encoded_2718(), expected);

    let operations = 64;
    let measurement = measure_observed(
        || {
            let mut checksum = 0u64;
            for _ in 0..operations {
                let (envelope, _) = alloy_eip1559_envelope();
                let encoded = envelope.encoded_2718();
                assert_eq!(encoded, expected);
                checksum = checksum
                    .wrapping_add(encoded.len() as u64)
                    .wrapping_add(u64::from(encoded[0]))
                    .wrapping_add(u64::from(encoded[encoded.len() - 1]));
            }
            checksum
        },
        observe_bytes(&expected) * operations as u64,
    );
    out.push(Case {
        library: "Alloy",
        version: "2.1.1",
        group: "evm",
        case: "eip1559_signed",
        input_bytes: None,
        operations,
        measurement: measurement,
        output_bytes: Some(expected.len()),
    });
}

fn main() {
    let mut cases = Vec::new();
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--build-identity") {
        println!(
            "{}",
            serde_json::json!({
                "target": env!("METAL_BENCH_TARGET"),
                "target_features": env!("METAL_BENCH_CARGO_CFG_TARGET_FEATURE"),
                "rustflags": env!("METAL_BENCH_CARGO_ENCODED_RUSTFLAGS"),
            })
        );
        return;
    }
    if args.get(1).map(String::as_str) == Some("--dynamic-system-account") {
        core_dynamic_system_account_cases(&mut cases);
        println!("{}", serde_json::to_string_pretty(&cases).expect("serialize"));
        return;
    }
    metal_scale_cases(&mut cases);
    metal_batch_cases(&mut cases);
    core_cases(&mut cases);
    subxt_cases(&mut cases);
    scale_cases(&mut cases);
    alloy_cases(&mut cases);
    println!("{}", serde_json::to_string_pretty(&cases).expect("serialize"));
}
