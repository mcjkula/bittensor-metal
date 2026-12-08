//! The header's declared functions are exactly the static archive's exported functions, link
//! against `c`, and agree with `c`'s FFI signatures.

use std::collections::BTreeSet;
use std::env;
use std::ffi::OsStr;
use std::process::Command;

use header_binding::{DECLARED_FUNCTIONS, declared_function_pointers, header};

/// Layout fingerprint of one C ABI parameter or return type.
const fn abi_shape<T>() -> (usize, usize) {
    (size_of::<T>(), align_of::<T>())
}

/// Extracts parameter and return ABI shapes from an `extern "C"` function pointer.
trait ExternFnAbi {
    /// Returns the return type's `(size, align)` and each parameter's `(size, align)`.
    fn shapes(&self) -> ((usize, usize), Vec<(usize, usize)>);
}

impl<R> ExternFnAbi for unsafe extern "C" fn() -> R {
    fn shapes(&self) -> ((usize, usize), Vec<(usize, usize)>) {
        (abi_shape::<R>(), Vec::new())
    }
}

impl<R> ExternFnAbi for extern "C" fn() -> R {
    fn shapes(&self) -> ((usize, usize), Vec<(usize, usize)>) {
        (abi_shape::<R>(), Vec::new())
    }
}

macro_rules! impl_extern_fn_abi {
    ($($arg:ident),+) => {
        impl<$($arg,)+ R> ExternFnAbi for unsafe extern "C" fn($($arg,)+) -> R {
            fn shapes(&self) -> ((usize, usize), Vec<(usize, usize)>) {
                (abi_shape::<R>(), vec![$(abi_shape::<$arg>(),)+])
            }
        }
        impl<$($arg,)+ R> ExternFnAbi for extern "C" fn($($arg,)+) -> R {
            fn shapes(&self) -> ((usize, usize), Vec<(usize, usize)>) {
                (abi_shape::<R>(), vec![$(abi_shape::<$arg>(),)+])
            }
        }
    };
}

impl_extern_fn_abi!(A0);
impl_extern_fn_abi!(A0, A1);
impl_extern_fn_abi!(A0, A1, A2);
impl_extern_fn_abi!(A0, A1, A2, A3);
impl_extern_fn_abi!(A0, A1, A2, A3, A4);
impl_extern_fn_abi!(A0, A1, A2, A3, A4, A5);
impl_extern_fn_abi!(A0, A1, A2, A3, A4, A5, A6);

/// Asserts that a bindgen declaration and its Rust `c` export have matching return type and
/// parameter count, sizes, and alignments.
#[track_caller]
fn assert_abi_matches<H: ExternFnAbi, R: ExternFnAbi>(name: &str, header_fn: H, rust_fn: R) {
    assert_eq!(header_fn.shapes(), rust_fn.shapes(), "ABI signature mismatch for {name}");
}

/// The `bittensor_metal_` functions an archive defines, read with `nm`.
fn exported(archive: &str) -> BTreeSet<String> {
    let configured = env::var_os("BITTENSOR_METAL_NM");
    let default = OsStr::new("nm");
    let nm = configured.as_deref().unwrap_or(default);
    let listing =
        Command::new(nm).args(["-g", "-P", "--defined-only", archive]).output().expect("nm runs");
    assert!(
        listing.status.success(),
        "nm reads {archive}: {}",
        String::from_utf8_lossy(&listing.stderr)
    );
    let listing = String::from_utf8(listing.stdout).expect("nm prints UTF-8");
    listing
        .lines()
        .filter_map(|line| {
            let mut fields = line.split_whitespace();
            let name = fields.next()?;
            (fields.next()? == "T").then_some(name)
        })
        .map(|name| {
            name.strip_prefix('_')
                .filter(|name| name.starts_with("bittensor_metal_"))
                .unwrap_or(name)
        })
        .filter(|name| name.starts_with("bittensor_metal_"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn declared_functions_are_the_archive_exports() {
    let archive = env::var("BITTENSOR_METAL_ARCHIVE")
        .expect("BITTENSOR_METAL_ARCHIVE names the static archive");
    let exported = exported(&archive);
    let declared: BTreeSet<String> =
        DECLARED_FUNCTIONS.iter().map(|name| (*name).to_owned()).collect();
    let undeclared: Vec<_> = exported.difference(&declared).collect();
    let missing: Vec<_> = declared.difference(&exported).collect();
    println!(
        "header-binding: {} declared, {} exported by {archive}, {} not declared, {} not exported",
        declared.len(),
        exported.len(),
        undeclared.len(),
        missing.len()
    );
    assert!(undeclared.is_empty(), "exported but not declared: {undeclared:?}");
    assert!(missing.is_empty(), "declared but not exported: {missing:?}");
}

#[test]
fn every_declared_function_links_against_c_exports() {
    let pointers = declared_function_pointers();
    assert_eq!(pointers.len(), DECLARED_FUNCTIONS.len());
    for (name, address) in &pointers {
        assert_ne!(*address, 0, "declared function {name} did not link");
    }
    println!("header-binding: {} declared functions linked against c", pointers.len());
}

#[test]
fn bindgen_ffi_signatures_match_c_exports_across_every_module() {
    // Pure constant-query exports (return usize and match the Rust size/align constants).
    let size_queries: [(&str, unsafe extern "C" fn() -> usize, extern "C" fn() -> usize, usize);
        34] = [
        (
            "bittensor_metal_timelock_scratch_len",
            header::bittensor_metal_timelock_scratch_len,
            c::timelock::bittensor_metal_timelock_scratch_len,
            c::timelock::scratch::SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_timelock_scratch_align",
            header::bittensor_metal_timelock_scratch_align,
            c::timelock::bittensor_metal_timelock_scratch_align,
            c::timelock::scratch::SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_timelock_decrypt_scratch_len",
            header::bittensor_metal_timelock_decrypt_scratch_len,
            c::timelock::bittensor_metal_timelock_decrypt_scratch_len,
            c::timelock::scratch::DECRYPT_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_timelock_decrypt_scratch_align",
            header::bittensor_metal_timelock_decrypt_scratch_align,
            c::timelock::bittensor_metal_timelock_decrypt_scratch_align,
            c::timelock::scratch::SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_timelock_pulse_scratch_len",
            header::bittensor_metal_timelock_pulse_scratch_len,
            c::timelock::bittensor_metal_timelock_pulse_scratch_len,
            c::timelock::scratch::PULSE_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_timelock_pulse_scratch_align",
            header::bittensor_metal_timelock_pulse_scratch_align,
            c::timelock::bittensor_metal_timelock_pulse_scratch_align,
            c::timelock::scratch::SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_shield_scratch_len",
            header::bittensor_metal_shield_scratch_len,
            c::shield::bittensor_metal_shield_scratch_len,
            c::shield::SHIELD_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_shield_scratch_align",
            header::bittensor_metal_shield_scratch_align,
            c::shield::bittensor_metal_shield_scratch_align,
            c::shield::SHIELD_SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_shield_transaction_workspace_align",
            header::bittensor_metal_shield_transaction_workspace_align,
            c::shield::bittensor_metal_shield_transaction_workspace_align,
            c::shield::SHIELD_TRANSACTION_WORKSPACE_ALIGNMENT,
        ),
        (
            "bittensor_metal_metadata_workspace_align",
            header::bittensor_metal_metadata_workspace_align,
            c::metadata::open::bittensor_metal_metadata_workspace_align,
            c::metadata::handle::WORKSPACE_ALIGNMENT,
        ),
        (
            "bittensor_metal_metadata_proof_transaction_workspace_align",
            header::bittensor_metal_metadata_proof_transaction_workspace_align,
            c::metadata::open::bittensor_metal_metadata_proof_transaction_workspace_align,
            c::metadata::handle::WORKSPACE_ALIGNMENT,
        ),
        (
            "bittensor_metal_metadata_proof_value_workspace_align",
            header::bittensor_metal_metadata_proof_value_workspace_align,
            c::metadata::open::bittensor_metal_metadata_proof_value_workspace_align,
            c::metadata::handle::WORKSPACE_ALIGNMENT,
        ),
        (
            "bittensor_metal_subtensor_signing_transaction_workspace_align",
            header::bittensor_metal_subtensor_signing_transaction_workspace_align,
            c::subtensor::signing_transaction::bittensor_metal_subtensor_signing_transaction_workspace_align,
            c::subtensor::signing_transaction::SIGNING_TRANSACTION_WORKSPACE_ALIGNMENT,
        ),
        (
            "bittensor_metal_subtensor_weights_derive_scratch_len",
            header::bittensor_metal_subtensor_weights_derive_scratch_len,
            c::subtensor::weights::bittensor_metal_subtensor_weights_derive_scratch_len,
            subtensor::weights::DERIVE_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_crypto_mldsa65_keygen_scratch_len",
            header::bittensor_metal_crypto_mldsa65_keygen_scratch_len,
            c::crypto::mldsa::bittensor_metal_crypto_mldsa65_keygen_scratch_len,
            c::crypto::mldsa::KEYGEN_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_crypto_mldsa65_keygen_scratch_align",
            header::bittensor_metal_crypto_mldsa65_keygen_scratch_align,
            c::crypto::mldsa::bittensor_metal_crypto_mldsa65_keygen_scratch_align,
            c::crypto::mldsa::KEYGEN_SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_crypto_mldsa65_sign_scratch_len",
            header::bittensor_metal_crypto_mldsa65_sign_scratch_len,
            c::crypto::mldsa::bittensor_metal_crypto_mldsa65_sign_scratch_len,
            c::crypto::mldsa::SIGN_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_crypto_mldsa65_sign_scratch_align",
            header::bittensor_metal_crypto_mldsa65_sign_scratch_align,
            c::crypto::mldsa::bittensor_metal_crypto_mldsa65_sign_scratch_align,
            c::crypto::mldsa::SIGN_SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_crypto_mldsa65_verify_scratch_len",
            header::bittensor_metal_crypto_mldsa65_verify_scratch_len,
            c::crypto::mldsa::bittensor_metal_crypto_mldsa65_verify_scratch_len,
            c::crypto::mldsa::VERIFY_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_crypto_mldsa65_verify_scratch_align",
            header::bittensor_metal_crypto_mldsa65_verify_scratch_align,
            c::crypto::mldsa::bittensor_metal_crypto_mldsa65_verify_scratch_align,
            c::crypto::mldsa::VERIFY_SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_crypto_falcon512_keygen_scratch_len",
            header::bittensor_metal_crypto_falcon512_keygen_scratch_len,
            c::crypto::falcon::bittensor_metal_crypto_falcon512_keygen_scratch_len,
            c::crypto::falcon::KEYGEN_512_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_crypto_falcon512_keygen_scratch_align",
            header::bittensor_metal_crypto_falcon512_keygen_scratch_align,
            c::crypto::falcon::bittensor_metal_crypto_falcon512_keygen_scratch_align,
            c::crypto::falcon::KEYGEN_512_SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_crypto_falcon512_sign_scratch_len",
            header::bittensor_metal_crypto_falcon512_sign_scratch_len,
            c::crypto::falcon::bittensor_metal_crypto_falcon512_sign_scratch_len,
            c::crypto::falcon::SIGN_512_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_crypto_falcon512_sign_scratch_align",
            header::bittensor_metal_crypto_falcon512_sign_scratch_align,
            c::crypto::falcon::bittensor_metal_crypto_falcon512_sign_scratch_align,
            c::crypto::falcon::SIGN_512_SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_crypto_falcon512_verify_scratch_len",
            header::bittensor_metal_crypto_falcon512_verify_scratch_len,
            c::crypto::falcon::bittensor_metal_crypto_falcon512_verify_scratch_len,
            c::crypto::falcon::VERIFY_512_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_crypto_falcon512_verify_scratch_align",
            header::bittensor_metal_crypto_falcon512_verify_scratch_align,
            c::crypto::falcon::bittensor_metal_crypto_falcon512_verify_scratch_align,
            c::crypto::falcon::VERIFY_512_SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_crypto_falcon1024_keygen_scratch_len",
            header::bittensor_metal_crypto_falcon1024_keygen_scratch_len,
            c::crypto::falcon::bittensor_metal_crypto_falcon1024_keygen_scratch_len,
            c::crypto::falcon::KEYGEN_1024_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_crypto_falcon1024_keygen_scratch_align",
            header::bittensor_metal_crypto_falcon1024_keygen_scratch_align,
            c::crypto::falcon::bittensor_metal_crypto_falcon1024_keygen_scratch_align,
            c::crypto::falcon::KEYGEN_1024_SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_crypto_falcon1024_sign_scratch_len",
            header::bittensor_metal_crypto_falcon1024_sign_scratch_len,
            c::crypto::falcon::bittensor_metal_crypto_falcon1024_sign_scratch_len,
            c::crypto::falcon::SIGN_1024_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_crypto_falcon1024_sign_scratch_align",
            header::bittensor_metal_crypto_falcon1024_sign_scratch_align,
            c::crypto::falcon::bittensor_metal_crypto_falcon1024_sign_scratch_align,
            c::crypto::falcon::SIGN_1024_SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_crypto_falcon1024_verify_scratch_len",
            header::bittensor_metal_crypto_falcon1024_verify_scratch_len,
            c::crypto::falcon::bittensor_metal_crypto_falcon1024_verify_scratch_len,
            c::crypto::falcon::VERIFY_1024_SCRATCH_BYTES,
        ),
        (
            "bittensor_metal_crypto_falcon1024_verify_scratch_align",
            header::bittensor_metal_crypto_falcon1024_verify_scratch_align,
            c::crypto::falcon::bittensor_metal_crypto_falcon1024_verify_scratch_align,
            c::crypto::falcon::VERIFY_1024_SCRATCH_ALIGNMENT,
        ),
        (
            "bittensor_metal_shield_ciphertext_max_bytes",
            header::bittensor_metal_shield_ciphertext_max_bytes,
            c::shield::bittensor_metal_shield_ciphertext_max_bytes,
            shield::ciphertext::MAX_CIPHERTEXT_BYTES,
        ),
        (
            "bittensor_metal_shield_call_max_bytes",
            header::bittensor_metal_shield_call_max_bytes,
            c::shield::bittensor_metal_shield_call_max_bytes,
            shield::ciphertext::MAX_CALL_BYTES,
        ),
    ];
    for (name, header_fn, rust_fn, expected) in size_queries {
        assert_abi_matches(name, header_fn, rust_fn);
        // SAFETY: pure constant-returning query taking no arguments.
        assert_eq!(unsafe { header_fn() }, expected, "{name}");
        assert_eq!(rust_fn(), expected, "{name}");
    }

    // Representative ABI signature checks spanning all 10 C modules and every parameter kind.
    assert_abi_matches(
        "bittensor_metal_version",
        header::bittensor_metal_version as unsafe extern "C" fn(_) -> _,
        c::status::bittensor_metal_version as unsafe extern "C" fn(_) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_scale_u64_encode",
        header::bittensor_metal_scale_u64_encode as unsafe extern "C" fn(_, _) -> _,
        c::scale::bittensor_metal_scale_u64_encode as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_scale_u64_sequence_encode",
        header::bittensor_metal_scale_u64_sequence_encode as unsafe extern "C" fn(_, _, _) -> _,
        c::scale::sequences::bittensor_metal_scale_u64_sequence_encode
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_scale_u64_sequence_decode",
        header::bittensor_metal_scale_u64_sequence_decode as unsafe extern "C" fn(_, _, _, _) -> _,
        c::scale::sequences::bittensor_metal_scale_u64_sequence_decode
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_crypto_sr25519_sign",
        header::bittensor_metal_crypto_sr25519_sign as unsafe extern "C" fn(_, _, _, _) -> _,
        c::crypto::sr25519::bittensor_metal_crypto_sr25519_sign
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_timelock_encrypt",
        header::bittensor_metal_timelock_encrypt as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        c::timelock::encryption::bittensor_metal_timelock_encrypt
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_timelock_decrypt",
        header::bittensor_metal_timelock_decrypt as unsafe extern "C" fn(_, _, _, _, _) -> _,
        c::timelock::encryption::bittensor_metal_timelock_decrypt
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_shield_encrypt",
        header::bittensor_metal_shield_encrypt as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        c::shield::bittensor_metal_shield_encrypt as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_shield_proof_encode",
        header::bittensor_metal_shield_proof_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        c::shield::seal::bittensor_metal_shield_proof_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_metadata_proof_transaction_init",
        header::bittensor_metal_metadata_proof_transaction_init
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        c::metadata::open::bittensor_metal_metadata_proof_transaction_init
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_metadata_proof_encode",
        header::bittensor_metal_metadata_proof_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        c::metadata::generate::bittensor_metal_metadata_proof_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_metadata_proof_value_encode",
        header::bittensor_metal_metadata_proof_value_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        c::metadata::generate::bittensor_metal_metadata_proof_value_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_metadata_value_cursor_next_many",
        header::bittensor_metal_metadata_value_cursor_next_many
            as unsafe extern "C" fn(_, _, _, _) -> _,
        c::metadata::value::bittensor_metal_metadata_value_cursor_next_many
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_runtime_extrinsic_ed25519_sign",
        header::bittensor_metal_runtime_extrinsic_ed25519_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        c::runtime::signers::bittensor_metal_runtime_extrinsic_ed25519_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_runtime_extrinsic_sr25519_sign",
        header::bittensor_metal_runtime_extrinsic_sr25519_sign
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        c::runtime::signers::bittensor_metal_runtime_extrinsic_sr25519_sign
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_runtime_signed_extrinsic_sr25519_encode",
        header::bittensor_metal_runtime_signed_extrinsic_sr25519_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        c::runtime::construction::bittensor_metal_runtime_signed_extrinsic_sr25519_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_subtensor_signing_transaction_init",
        header::bittensor_metal_subtensor_signing_transaction_init
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        c::subtensor::signing_transaction::bittensor_metal_subtensor_signing_transaction_init
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_evm_eip1559_transaction_sign",
        header::bittensor_metal_evm_eip1559_transaction_sign
            as unsafe extern "C" fn(_, _, _, _) -> _,
        c::evm::transaction::bittensor_metal_evm_eip1559_transaction_sign
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_rpc_btauth_payload_sr25519_encode",
        header::bittensor_metal_rpc_btauth_payload_sr25519_encode
            as unsafe extern "C" fn(_, _, _) -> _,
        c::rpc::btauth::bittensor_metal_rpc_btauth_payload_sr25519_encode
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_rpc_state_query_storage_at_result_decode",
        header::bittensor_metal_rpc_state_query_storage_at_result_decode
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
        c::rpc::sequences::bittensor_metal_rpc_state_query_storage_at_result_decode
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_crypto_mldsa65_sign",
        header::bittensor_metal_crypto_mldsa65_sign as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        c::crypto::mldsa::bittensor_metal_crypto_mldsa65_sign
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_crypto_falcon512_sign",
        header::bittensor_metal_crypto_falcon512_sign as unsafe extern "C" fn(_, _, _, _, _) -> _,
        c::crypto::falcon::bittensor_metal_crypto_falcon512_sign
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_runtime_signed_extrinsic_raw_encode",
        header::bittensor_metal_runtime_signed_extrinsic_raw_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        c::runtime::construction::bittensor_metal_runtime_signed_extrinsic_raw_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_subtensor_falcon512_sign",
        header::bittensor_metal_subtensor_falcon512_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        c::subtensor::authorization::falcon::bittensor_metal_subtensor_falcon512_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_subtensor_signing_transaction_signed_extrinsic_mldsa65_encode",
        header::bittensor_metal_subtensor_signing_transaction_signed_extrinsic_mldsa65_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        c::subtensor::signing_transaction::mldsa::bittensor_metal_subtensor_signing_transaction_signed_extrinsic_mldsa65_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bittensor_metal_rpc_btauth_request_verify",
        header::bittensor_metal_rpc_btauth_request_verify as unsafe extern "C" fn(_, _, _, _) -> _,
        c::rpc::btauth::bittensor_metal_rpc_btauth_request_verify
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
}
