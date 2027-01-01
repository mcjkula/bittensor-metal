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

/// The `bt_` functions an archive defines, read with `nm`.
fn exported(archive: &str) -> BTreeSet<String> {
    let configured = env::var_os("BITTENSOR_NM").or_else(|| env::var_os("BITTENSOR_METAL_NM"));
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
        .map(|name| name.strip_prefix('_').filter(|name| name.starts_with("bt_")).unwrap_or(name))
        .filter(|name| name.starts_with("bt_"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn declared_functions_are_the_archive_exports() {
    let archive = env::var("BITTENSOR_ARCHIVE")
        .or_else(|_| env::var("BITTENSOR_METAL_ARCHIVE"))
        .expect("BITTENSOR_ARCHIVE or BITTENSOR_METAL_ARCHIVE names the static archive");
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
        48] = [
        (
            "bt_timelock_scratch_len",
            header::bt_timelock_scratch_len,
            bittensor_c::timelock::bt_timelock_scratch_len,
            bittensor_c::timelock::scratch::SCRATCH_BYTES,
        ),
        (
            "bt_timelock_scratch_align",
            header::bt_timelock_scratch_align,
            bittensor_c::timelock::bt_timelock_scratch_align,
            bittensor_c::timelock::scratch::SCRATCH_ALIGNMENT,
        ),
        (
            "bt_timelock_decrypt_scratch_len",
            header::bt_timelock_decrypt_scratch_len,
            bittensor_c::timelock::bt_timelock_decrypt_scratch_len,
            bittensor_c::timelock::scratch::DECRYPT_SCRATCH_BYTES,
        ),
        (
            "bt_timelock_decrypt_scratch_align",
            header::bt_timelock_decrypt_scratch_align,
            bittensor_c::timelock::bt_timelock_decrypt_scratch_align,
            bittensor_c::timelock::scratch::SCRATCH_ALIGNMENT,
        ),
        (
            "bt_timelock_pulse_scratch_len",
            header::bt_timelock_pulse_scratch_len,
            bittensor_c::timelock::bt_timelock_pulse_scratch_len,
            bittensor_c::timelock::scratch::PULSE_SCRATCH_BYTES,
        ),
        (
            "bt_timelock_pulse_scratch_align",
            header::bt_timelock_pulse_scratch_align,
            bittensor_c::timelock::bt_timelock_pulse_scratch_align,
            bittensor_c::timelock::scratch::SCRATCH_ALIGNMENT,
        ),
        (
            "bt_shield_scratch_len",
            header::bt_shield_scratch_len,
            bittensor_c::shield::bt_shield_scratch_len,
            bittensor_c::shield::SHIELD_SCRATCH_BYTES,
        ),
        (
            "bt_shield_scratch_align",
            header::bt_shield_scratch_align,
            bittensor_c::shield::bt_shield_scratch_align,
            bittensor_c::shield::SHIELD_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_shield_transaction_workspace_align",
            header::bt_shield_transaction_workspace_align,
            bittensor_c::shield::bt_shield_transaction_workspace_align,
            bittensor_c::shield::SHIELD_TRANSACTION_WORKSPACE_ALIGNMENT,
        ),
        (
            "bt_metadata_workspace_align",
            header::bt_metadata_workspace_align,
            bittensor_c::metadata::open::bt_metadata_workspace_align,
            bittensor_c::metadata::handle::WORKSPACE_ALIGNMENT,
        ),
        (
            "bt_metadata_proof_transaction_workspace_align",
            header::bt_metadata_proof_transaction_workspace_align,
            bittensor_c::metadata::open::bt_metadata_proof_transaction_workspace_align,
            bittensor_c::metadata::handle::WORKSPACE_ALIGNMENT,
        ),
        (
            "bt_metadata_proof_value_workspace_align",
            header::bt_metadata_proof_value_workspace_align,
            bittensor_c::metadata::open::bt_metadata_proof_value_workspace_align,
            bittensor_c::metadata::handle::WORKSPACE_ALIGNMENT,
        ),
        (
            "bt_subtensor_signing_transaction_workspace_align",
            header::bt_subtensor_signing_transaction_workspace_align,
            bittensor_c::subtensor::signing_transaction::bt_subtensor_signing_transaction_workspace_align,
            bittensor_c::subtensor::signing_transaction::SIGNING_TRANSACTION_WORKSPACE_ALIGNMENT,
        ),
        (
            "bt_subtensor_hashed_message_scratch_align",
            header::bt_subtensor_hashed_message_scratch_align,
            bittensor_c::subtensor::authorization::message::bt_subtensor_hashed_message_scratch_align,
            1,
        ),
        (
            "bt_subtensor_weights_derive_scratch_len",
            header::bt_subtensor_weights_derive_scratch_len,
            bittensor_c::subtensor::weights::bt_subtensor_weights_derive_scratch_len,
            bittensor_subtensor::weights::DERIVE_SCRATCH_BYTES,
        ),
        (
            "bt_subtensor_weights_derive_scratch_align",
            header::bt_subtensor_weights_derive_scratch_align,
            bittensor_c::subtensor::weights::bt_subtensor_weights_derive_scratch_align,
            1,
        ),
        (
            "bt_crypto_mldsa65_keygen_scratch_len",
            header::bt_crypto_mldsa65_keygen_scratch_len,
            bittensor_c::crypto::mldsa::bt_crypto_mldsa65_keygen_scratch_len,
            bittensor_c::crypto::mldsa::KEYGEN_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_mldsa65_keygen_scratch_align",
            header::bt_crypto_mldsa65_keygen_scratch_align,
            bittensor_c::crypto::mldsa::bt_crypto_mldsa65_keygen_scratch_align,
            bittensor_c::crypto::mldsa::KEYGEN_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_mldsa65_sign_scratch_len",
            header::bt_crypto_mldsa65_sign_scratch_len,
            bittensor_c::crypto::mldsa::bt_crypto_mldsa65_sign_scratch_len,
            bittensor_c::crypto::mldsa::SIGN_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_mldsa65_sign_scratch_align",
            header::bt_crypto_mldsa65_sign_scratch_align,
            bittensor_c::crypto::mldsa::bt_crypto_mldsa65_sign_scratch_align,
            bittensor_c::crypto::mldsa::SIGN_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_mldsa65_verify_scratch_len",
            header::bt_crypto_mldsa65_verify_scratch_len,
            bittensor_c::crypto::mldsa::bt_crypto_mldsa65_verify_scratch_len,
            bittensor_c::crypto::mldsa::VERIFY_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_mldsa65_verify_scratch_align",
            header::bt_crypto_mldsa65_verify_scratch_align,
            bittensor_c::crypto::mldsa::bt_crypto_mldsa65_verify_scratch_align,
            bittensor_c::crypto::mldsa::VERIFY_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_mldsa44_keygen_scratch_len",
            header::bt_crypto_mldsa44_keygen_scratch_len,
            bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_keygen_scratch_len,
            bittensor_c::crypto::mldsa44::KEYGEN_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_mldsa44_keygen_scratch_align",
            header::bt_crypto_mldsa44_keygen_scratch_align,
            bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_keygen_scratch_align,
            bittensor_c::crypto::mldsa44::KEYGEN_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_mldsa44_sign_scratch_len",
            header::bt_crypto_mldsa44_sign_scratch_len,
            bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_sign_scratch_len,
            bittensor_c::crypto::mldsa44::SIGN_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_mldsa44_sign_scratch_align",
            header::bt_crypto_mldsa44_sign_scratch_align,
            bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_sign_scratch_align,
            bittensor_c::crypto::mldsa44::SIGN_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_mldsa44_verify_scratch_len",
            header::bt_crypto_mldsa44_verify_scratch_len,
            bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_verify_scratch_len,
            bittensor_c::crypto::mldsa44::VERIFY_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_mldsa44_verify_scratch_align",
            header::bt_crypto_mldsa44_verify_scratch_align,
            bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_verify_scratch_align,
            bittensor_c::crypto::mldsa44::VERIFY_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_falcon512_keygen_scratch_len",
            header::bt_crypto_falcon512_keygen_scratch_len,
            bittensor_c::crypto::falcon::bt_crypto_falcon512_keygen_scratch_len,
            bittensor_c::crypto::falcon::KEYGEN_512_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_falcon512_keygen_scratch_align",
            header::bt_crypto_falcon512_keygen_scratch_align,
            bittensor_c::crypto::falcon::bt_crypto_falcon512_keygen_scratch_align,
            bittensor_c::crypto::falcon::KEYGEN_512_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_falcon512_sign_scratch_len",
            header::bt_crypto_falcon512_sign_scratch_len,
            bittensor_c::crypto::falcon::bt_crypto_falcon512_sign_scratch_len,
            bittensor_c::crypto::falcon::SIGN_512_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_falcon512_sign_scratch_align",
            header::bt_crypto_falcon512_sign_scratch_align,
            bittensor_c::crypto::falcon::bt_crypto_falcon512_sign_scratch_align,
            bittensor_c::crypto::falcon::SIGN_512_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_falcon512_verify_scratch_len",
            header::bt_crypto_falcon512_verify_scratch_len,
            bittensor_c::crypto::falcon::bt_crypto_falcon512_verify_scratch_len,
            bittensor_c::crypto::falcon::VERIFY_512_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_falcon512_verify_scratch_align",
            header::bt_crypto_falcon512_verify_scratch_align,
            bittensor_c::crypto::falcon::bt_crypto_falcon512_verify_scratch_align,
            bittensor_c::crypto::falcon::VERIFY_512_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_falcon1024_keygen_scratch_len",
            header::bt_crypto_falcon1024_keygen_scratch_len,
            bittensor_c::crypto::falcon::bt_crypto_falcon1024_keygen_scratch_len,
            bittensor_c::crypto::falcon::KEYGEN_1024_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_falcon1024_keygen_scratch_align",
            header::bt_crypto_falcon1024_keygen_scratch_align,
            bittensor_c::crypto::falcon::bt_crypto_falcon1024_keygen_scratch_align,
            bittensor_c::crypto::falcon::KEYGEN_1024_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_falcon1024_sign_scratch_len",
            header::bt_crypto_falcon1024_sign_scratch_len,
            bittensor_c::crypto::falcon::bt_crypto_falcon1024_sign_scratch_len,
            bittensor_c::crypto::falcon::SIGN_1024_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_falcon1024_sign_scratch_align",
            header::bt_crypto_falcon1024_sign_scratch_align,
            bittensor_c::crypto::falcon::bt_crypto_falcon1024_sign_scratch_align,
            bittensor_c::crypto::falcon::SIGN_1024_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_crypto_falcon1024_verify_scratch_len",
            header::bt_crypto_falcon1024_verify_scratch_len,
            bittensor_c::crypto::falcon::bt_crypto_falcon1024_verify_scratch_len,
            bittensor_c::crypto::falcon::VERIFY_1024_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_falcon1024_verify_scratch_align",
            header::bt_crypto_falcon1024_verify_scratch_align,
            bittensor_c::crypto::falcon::bt_crypto_falcon1024_verify_scratch_align,
            bittensor_c::crypto::falcon::VERIFY_1024_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_shield_ciphertext_max_bytes",
            header::bt_shield_ciphertext_max_bytes,
            bittensor_c::shield::bt_shield_ciphertext_max_bytes,
            bittensor_shield::ciphertext::MAX_CIPHERTEXT_BYTES,
        ),
        (
            "bt_shield_call_max_bytes",
            header::bt_shield_call_max_bytes,
            bittensor_c::shield::bt_shield_call_max_bytes,
            bittensor_shield::ciphertext::MAX_CALL_BYTES,
        ),
        (
            "bt_crypto_mldsa87_verify_scratch_len",
            header::bt_crypto_mldsa87_verify_scratch_len,
            bittensor_c::crypto::mldsa87::bt_crypto_mldsa87_verify_scratch_len,
            bittensor_c::crypto::mldsa87::VERIFY_SCRATCH_BYTES,
        ),
        (
            "bt_crypto_mldsa87_verify_scratch_align",
            header::bt_crypto_mldsa87_verify_scratch_align,
            bittensor_c::crypto::mldsa87::bt_crypto_mldsa87_verify_scratch_align,
            bittensor_c::crypto::mldsa87::VERIFY_SCRATCH_ALIGNMENT,
        ),
        (
            "bt_runtime_grandpa_workspace_align",
            header::bt_runtime_grandpa_workspace_align,
            bittensor_c::runtime::grandpa::bt_runtime_grandpa_workspace_align,
            bittensor_runtime::grandpa::WORKSPACE_ALIGNMENT,
        ),
        (
            "bt_subtensor_grandpa_scratch_len",
            header::bt_subtensor_grandpa_scratch_len,
            bittensor_c::subtensor::grandpa::bt_subtensor_grandpa_scratch_len,
            bittensor_c::subtensor::grandpa::SCRATCH_BYTES,
        ),
        (
            "bt_subtensor_grandpa_scratch_align",
            header::bt_subtensor_grandpa_scratch_align,
            bittensor_c::subtensor::grandpa::bt_subtensor_grandpa_scratch_align,
            bittensor_c::subtensor::grandpa::SCRATCH_ALIGNMENT,
        ),
        (
            "bt_subtensor_grandpa_workspace_align",
            header::bt_subtensor_grandpa_workspace_align,
            bittensor_c::subtensor::grandpa::bt_subtensor_grandpa_workspace_align,
            bittensor_subtensor::grandpa::WORKSPACE_ALIGNMENT,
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
        "bt_version",
        header::bt_version as unsafe extern "C" fn() -> _,
        bittensor_c::status::bt_version as extern "C" fn() -> _,
    );
    assert_abi_matches(
        "bt_status_name",
        header::bt_status_name as unsafe extern "C" fn(_) -> _,
        bittensor_c::status::bt_status_name as extern "C" fn(_) -> _,
    );
    assert_abi_matches(
        "bt_scale_u64_encode",
        header::bt_scale_u64_encode as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::scale::bt_scale_u64_encode as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_scale_u64_sequence_encode",
        header::bt_scale_u64_sequence_encode as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::scale::sequences::bt_scale_u64_sequence_encode
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_scale_u64_sequence_decode",
        header::bt_scale_u64_sequence_decode as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::scale::sequences::bt_scale_u64_sequence_decode
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_sr25519_sign",
        header::bt_crypto_sr25519_sign as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::sr25519::bt_crypto_sr25519_sign
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_ecdsa_public_key_derive",
        header::bt_crypto_ecdsa_public_key_derive as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::crypto::ecdsa::bt_crypto_ecdsa_public_key_derive
            as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_ecdsa_verify",
        header::bt_crypto_ecdsa_verify as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::crypto::ecdsa::bt_crypto_ecdsa_verify as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_timelock_encrypt",
        header::bt_timelock_encrypt as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::timelock::encryption::bt_timelock_encrypt
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_timelock_decrypt",
        header::bt_timelock_decrypt as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::timelock::encryption::bt_timelock_decrypt
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_shield_encapsulation_key_validate",
        header::bt_shield_encapsulation_key_validate as unsafe extern "C" fn(_) -> _,
        bittensor_c::shield::bt_shield_encapsulation_key_validate as unsafe extern "C" fn(_) -> _,
    );
    assert_abi_matches(
        "bt_shield_decapsulation_key_validate",
        header::bt_shield_decapsulation_key_validate as unsafe extern "C" fn(_) -> _,
        bittensor_c::shield::bt_shield_decapsulation_key_validate as unsafe extern "C" fn(_) -> _,
    );
    assert_abi_matches(
        "bt_shield_encrypt",
        header::bt_shield_encrypt as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::shield::bt_shield_encrypt as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_shield_transaction_init",
        header::bt_shield_transaction_init as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::shield::bind::bt_shield_transaction_init
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_shield_proof_encode",
        header::bt_shield_proof_encode as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::shield::seal::bt_shield_proof_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_metadata_proof_transaction_init",
        header::bt_metadata_proof_transaction_init
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::metadata::open::bt_metadata_proof_transaction_init
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_metadata_proof_encode",
        header::bt_metadata_proof_encode as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::metadata::generate::bt_metadata_proof_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_metadata_proof_value_encode",
        header::bt_metadata_proof_value_encode as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::metadata::generate::bt_metadata_proof_value_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_value_cursor_next",
        header::bt_value_cursor_next as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::metadata::value::bt_value_cursor_next as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_value_cursor_next_many",
        header::bt_value_cursor_next_many as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::metadata::value::bt_value_cursor_next_many
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_value_cursor_skip",
        header::bt_value_cursor_skip as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::metadata::value::bt_value_cursor_skip as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_type_path_cursor_next",
        header::bt_type_path_cursor_next as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::metadata::path::bt_type_path_cursor_next as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_extrinsic_ed25519_sign",
        header::bt_runtime_extrinsic_ed25519_sign as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::runtime::signers::bt_runtime_extrinsic_ed25519_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_extrinsic_sr25519_sign",
        header::bt_runtime_extrinsic_sr25519_sign as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::runtime::signers::bt_runtime_extrinsic_sr25519_sign
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_signed_extrinsic_sr25519_encode",
        header::bt_runtime_signed_extrinsic_sr25519_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::runtime::construction::bt_runtime_signed_extrinsic_sr25519_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_signing_transaction_init",
        header::bt_subtensor_signing_transaction_init
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::subtensor::signing_transaction::bt_subtensor_signing_transaction_init
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_hashed_message_scratch_len",
        header::bt_subtensor_hashed_message_scratch_len as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::subtensor::authorization::message::bt_subtensor_hashed_message_scratch_len
            as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_evm_eip1559_transaction_sign",
        header::bt_evm_eip1559_transaction_sign as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::evm::transaction::bt_evm_eip1559_transaction_sign
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_rpc_btauth_payload_sr25519_encode",
        header::bt_rpc_btauth_payload_sr25519_encode as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::rpc::btauth::bt_rpc_btauth_payload_sr25519_encode
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_rpc_state_query_storage_at_result_decode",
        header::bt_rpc_state_query_storage_at_result_decode
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::rpc::sequences::bt_rpc_state_query_storage_at_result_decode
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa65_sign",
        header::bt_crypto_mldsa65_sign as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::crypto::mldsa::bt_crypto_mldsa65_sign
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa65_verify",
        header::bt_crypto_mldsa65_verify as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::crypto::mldsa::bt_crypto_mldsa65_verify
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa65_verify_mu",
        header::bt_crypto_mldsa65_verify_mu as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::mldsa::bt_crypto_mldsa65_verify_mu
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_falcon512_sign",
        header::bt_crypto_falcon512_sign as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::crypto::falcon::bt_crypto_falcon512_sign
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_falcon512_verify",
        header::bt_crypto_falcon512_verify as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::falcon::bt_crypto_falcon512_verify
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_falcon1024_verify",
        header::bt_crypto_falcon1024_verify as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::falcon::bt_crypto_falcon1024_verify
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_signed_extrinsic_raw_encode",
        header::bt_runtime_signed_extrinsic_raw_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::runtime::construction::bt_runtime_signed_extrinsic_raw_encode
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_falcon512_sign",
        header::bt_subtensor_falcon512_sign as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::subtensor::authorization::falcon::bt_subtensor_falcon512_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_mldsa65_derive_fixed_account",
        header::bt_subtensor_mldsa65_derive_fixed_account
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::subtensor::authorization::mldsa::bt_subtensor_mldsa65_derive_fixed_account
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_falcon512_derive_fixed_account",
        header::bt_subtensor_falcon512_derive_fixed_account
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::subtensor::authorization::falcon::bt_subtensor_falcon512_derive_fixed_account
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_falcon1024_derive_fixed_account",
        header::bt_subtensor_falcon1024_derive_fixed_account
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::subtensor::authorization::falcon::bt_subtensor_falcon1024_derive_fixed_account
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_signing_transaction_mldsa65_sign",
        header::bt_subtensor_signing_transaction_mldsa65_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::subtensor::signing_transaction::mldsa::bt_subtensor_signing_transaction_mldsa65_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode",
        header::bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::subtensor::signing_transaction::hashed::bt_subtensor_signing_transaction_signed_extrinsic_hashed_sr25519_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode",
        header::bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::subtensor::signing_transaction::hashed::bt_subtensor_signing_transaction_signed_extrinsic_hashed_ed25519_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode",
        header::bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::subtensor::signing_transaction::mldsa::bt_subtensor_signing_transaction_signed_extrinsic_mldsa65_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode",
        header::bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::subtensor::signing_transaction::falcon::bt_subtensor_signing_transaction_signed_extrinsic_falcon512_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_signing_transaction_signed_extrinsic_falcon1024_in_place_encode",
        header::bt_subtensor_signing_transaction_signed_extrinsic_falcon1024_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::subtensor::signing_transaction::falcon::bt_subtensor_signing_transaction_signed_extrinsic_falcon1024_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_shield_transaction_init_for",
        header::bt_shield_transaction_init_for
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::shield::bind::bt_shield_transaction_init_for
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_shield_transaction_inner_mldsa65_sign",
        header::bt_shield_transaction_inner_mldsa65_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::shield::mldsa::bt_shield_transaction_inner_mldsa65_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_shield_transaction_mldsa65_encrypt",
        header::bt_shield_transaction_mldsa65_encrypt
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::shield::mldsa::bt_shield_transaction_mldsa65_encrypt
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_shield_encrypted_transaction_outer_mldsa65_sign",
        header::bt_shield_encrypted_transaction_outer_mldsa65_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
        bittensor_c::shield::mldsa::bt_shield_encrypted_transaction_outer_mldsa65_sign
            as unsafe extern "C" fn(_, _, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_shield_encrypted_transaction_mldsa65_in_place_encode",
        header::bt_shield_encrypted_transaction_mldsa65_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::shield::mldsa::bt_shield_encrypted_transaction_mldsa65_in_place_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_rpc_btauth_request_verify",
        header::bt_rpc_btauth_request_verify as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::rpc::btauth::bt_rpc_btauth_request_verify
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_sha2_384_hash",
        header::bt_crypto_sha2_384_hash as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::crypto::bt_crypto_sha2_384_hash as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_keygen_scratch_len",
        header::bt_crypto_mldsa44_keygen_scratch_len as unsafe extern "C" fn() -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_keygen_scratch_len
            as extern "C" fn() -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_keygen_scratch_align",
        header::bt_crypto_mldsa44_keygen_scratch_align as unsafe extern "C" fn() -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_keygen_scratch_align
            as extern "C" fn() -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_sign_scratch_len",
        header::bt_crypto_mldsa44_sign_scratch_len as unsafe extern "C" fn() -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_sign_scratch_len as extern "C" fn() -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_sign_scratch_align",
        header::bt_crypto_mldsa44_sign_scratch_align as unsafe extern "C" fn() -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_sign_scratch_align
            as extern "C" fn() -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_verify_scratch_len",
        header::bt_crypto_mldsa44_verify_scratch_len as unsafe extern "C" fn() -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_verify_scratch_len
            as extern "C" fn() -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_verify_scratch_align",
        header::bt_crypto_mldsa44_verify_scratch_align as unsafe extern "C" fn() -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_verify_scratch_align
            as extern "C" fn() -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_keygen",
        header::bt_crypto_mldsa44_keygen as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_keygen
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_compute_tr",
        header::bt_crypto_mldsa44_compute_tr as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_compute_tr
            as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_compute_mu",
        header::bt_crypto_mldsa44_compute_mu as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_compute_mu
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_sign",
        header::bt_crypto_mldsa44_sign as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_sign
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_sign_mu",
        header::bt_crypto_mldsa44_sign_mu as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_sign_mu
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_verify",
        header::bt_crypto_mldsa44_verify as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_verify
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa44_verify_mu",
        header::bt_crypto_mldsa44_verify_mu as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::mldsa44::bt_crypto_mldsa44_verify_mu
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_slhdsa_shake128s_keygen",
        header::bt_crypto_slhdsa_shake128s_keygen as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::crypto::slhdsa::bt_crypto_slhdsa_shake128s_keygen
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_slhdsa_shake128s_sign_deterministic",
        header::bt_crypto_slhdsa_shake128s_sign_deterministic
            as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::slhdsa::bt_crypto_slhdsa_shake128s_sign_deterministic
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_slhdsa_shake128s_sign_hedged",
        header::bt_crypto_slhdsa_shake128s_sign_hedged
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::crypto::slhdsa::bt_crypto_slhdsa_shake128s_sign_hedged
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_slhdsa_shake128s_verify",
        header::bt_crypto_slhdsa_shake128s_verify as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::slhdsa::bt_crypto_slhdsa_shake128s_verify
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_p384_public_key_derive",
        header::bt_crypto_p384_public_key_derive as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::crypto::p384::bt_crypto_p384_public_key_derive
            as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_p384_public_key_validate",
        header::bt_crypto_p384_public_key_validate as unsafe extern "C" fn(_) -> _,
        bittensor_c::crypto::p384::bt_crypto_p384_public_key_validate
            as unsafe extern "C" fn(_) -> _,
    );
    assert_abi_matches(
        "bt_crypto_p384_sign_prehash",
        header::bt_crypto_p384_sign_prehash as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::crypto::p384::bt_crypto_p384_sign_prehash
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_p384_sign_message",
        header::bt_crypto_p384_sign_message as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::crypto::p384::bt_crypto_p384_sign_message
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_p384_verify_prehash",
        header::bt_crypto_p384_verify_prehash as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::crypto::p384::bt_crypto_p384_verify_prehash
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_p384_verify_message",
        header::bt_crypto_p384_verify_message as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::crypto::p384::bt_crypto_p384_verify_message
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_commitment",
        header::bt_subtensor_pq_keys_commitment as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::subtensor::pq_keys::bt_subtensor_pq_keys_commitment
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_derive_mldsa65_seed",
        header::bt_subtensor_pq_keys_derive_mldsa65_seed as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::subtensor::pq_keys::bt_subtensor_pq_keys_derive_mldsa65_seed
            as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_derive_mldsa44_seed",
        header::bt_subtensor_pq_keys_derive_mldsa44_seed as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::subtensor::pq_keys::bt_subtensor_pq_keys_derive_mldsa44_seed
            as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_derive_slhdsa_seed",
        header::bt_subtensor_pq_keys_derive_slhdsa_seed as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::subtensor::pq_keys::bt_subtensor_pq_keys_derive_slhdsa_seed
            as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_derive_p384_scalar",
        header::bt_subtensor_pq_keys_derive_p384_scalar as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::subtensor::pq_keys::bt_subtensor_pq_keys_derive_p384_scalar
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_bind_payload_encode",
        header::bt_subtensor_pq_keys_bind_payload_encode
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::subtensor::pq_keys::bind::bt_subtensor_pq_keys_bind_payload_encode
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_h160_bind_pq_payload_encode",
        header::bt_subtensor_pq_keys_h160_bind_pq_payload_encode
            as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::subtensor::pq_keys::bind::bt_subtensor_pq_keys_h160_bind_pq_payload_encode
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_h160_bind_message_encode",
        header::bt_subtensor_pq_keys_h160_bind_message_encode
            as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::subtensor::pq_keys::bind::bt_subtensor_pq_keys_h160_bind_message_encode
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_h160_commitment_bind_message_encode",
        header::bt_subtensor_pq_keys_h160_commitment_bind_message_encode
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::subtensor::pq_keys::bind::bt_subtensor_pq_keys_h160_commitment_bind_message_encode
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_migrated_payload_encode",
        header::bt_subtensor_pq_keys_migrated_payload_encode
            as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::subtensor::pq_keys::bt_subtensor_pq_keys_migrated_payload_encode
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_p384_rolling_prehash",
        header::bt_subtensor_pq_keys_p384_rolling_prehash
            as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::subtensor::pq_keys::bt_subtensor_pq_keys_p384_rolling_prehash
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_p384_transition_prehash",
        header::bt_subtensor_pq_keys_p384_transition_prehash
            as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::subtensor::pq_keys::bt_subtensor_pq_keys_p384_transition_prehash
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_extrinsic_mldsa65_encode",
        header::bt_subtensor_pq_keys_extrinsic_mldsa65_encode
            as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::subtensor::pq_keys::extrinsic::bt_subtensor_pq_keys_extrinsic_mldsa65_encode
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_extrinsic_p384_rolling_encode",
        header::bt_subtensor_pq_keys_extrinsic_p384_rolling_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::subtensor::pq_keys::extrinsic::bt_subtensor_pq_keys_extrinsic_p384_rolling_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_extrinsic_mldsa65_reveal_encode",
        header::bt_subtensor_pq_keys_extrinsic_mldsa65_reveal_encode
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::subtensor::pq_keys::extrinsic::bt_subtensor_pq_keys_extrinsic_mldsa65_reveal_encode
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_extrinsic_p384_transition_encode",
        header::bt_subtensor_pq_keys_extrinsic_p384_transition_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::subtensor::pq_keys::extrinsic::bt_subtensor_pq_keys_extrinsic_p384_transition_encode
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_extrinsic_mldsa44_encode",
        header::bt_subtensor_pq_keys_extrinsic_mldsa44_encode
            as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::subtensor::pq_keys::extrinsic::bt_subtensor_pq_keys_extrinsic_mldsa44_encode
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_pq_keys_extrinsic_slhdsa_encode",
        header::bt_subtensor_pq_keys_extrinsic_slhdsa_encode
            as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::subtensor::pq_keys::extrinsic::bt_subtensor_pq_keys_extrinsic_slhdsa_encode
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa87_compute_tr",
        header::bt_crypto_mldsa87_compute_tr as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::crypto::mldsa87::bt_crypto_mldsa87_compute_tr
            as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa87_compute_mu",
        header::bt_crypto_mldsa87_compute_mu as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::mldsa87::bt_crypto_mldsa87_compute_mu
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa87_verify",
        header::bt_crypto_mldsa87_verify as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::crypto::mldsa87::bt_crypto_mldsa87_verify
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_crypto_mldsa87_verify_mu",
        header::bt_crypto_mldsa87_verify_mu as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::crypto::mldsa87::bt_crypto_mldsa87_verify_mu
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_metadata_proof_index_workspace_len",
        header::bt_metadata_proof_index_workspace_len as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::metadata::trie::bt_metadata_proof_index_workspace_len
            as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_metadata_child_storage_root_verify",
        header::bt_metadata_child_storage_root_verify as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::metadata::trie::bt_metadata_child_storage_root_verify
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_metadata_child_storage_proof_verify",
        header::bt_metadata_child_storage_proof_verify as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::metadata::trie::bt_metadata_child_storage_proof_verify
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_metadata_storage_proof_verify_many",
        header::bt_metadata_storage_proof_verify_many as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::metadata::trie::bt_metadata_storage_proof_verify_many
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_metadata_child_storage_proof_verify_many",
        header::bt_metadata_child_storage_proof_verify_many
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
        bittensor_c::metadata::trie::bt_metadata_child_storage_proof_verify_many
            as unsafe extern "C" fn(_, _, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_header_decode",
        header::bt_runtime_header_decode as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::runtime::header::bt_runtime_header_decode as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_header_hash",
        header::bt_runtime_header_hash as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::runtime::header::bt_runtime_header_hash as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_header_digest_cursor_init",
        header::bt_runtime_header_digest_cursor_init as unsafe extern "C" fn(_, _) -> _,
        bittensor_c::runtime::header::bt_runtime_header_digest_cursor_init
            as unsafe extern "C" fn(_, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_digest_cursor_next",
        header::bt_runtime_digest_cursor_next as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::runtime::header::bt_runtime_digest_cursor_next
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_extrinsics_root_compute",
        header::bt_runtime_extrinsics_root_compute as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::runtime::extrinsics_root::bt_runtime_extrinsics_root_compute
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_extrinsics_root_verify",
        header::bt_runtime_extrinsics_root_verify as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::runtime::extrinsics_root::bt_runtime_extrinsics_root_verify
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_grandpa_workspace_len",
        header::bt_runtime_grandpa_workspace_len as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::runtime::grandpa::bt_runtime_grandpa_workspace_len
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_grandpa_justification_verify",
        header::bt_runtime_grandpa_justification_verify as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::runtime::grandpa::bt_runtime_grandpa_justification_verify
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_runtime_grandpa_warp_proof_verify",
        header::bt_runtime_grandpa_warp_proof_verify as unsafe extern "C" fn(_, _, _, _) -> _,
        bittensor_c::runtime::grandpa::bt_runtime_grandpa_warp_proof_verify
            as unsafe extern "C" fn(_, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_grandpa_workspace_len",
        header::bt_subtensor_grandpa_workspace_len as unsafe extern "C" fn(_, _, _) -> _,
        bittensor_c::subtensor::grandpa::bt_subtensor_grandpa_workspace_len
            as unsafe extern "C" fn(_, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_grandpa_justification_verify",
        header::bt_subtensor_grandpa_justification_verify
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::subtensor::grandpa::bt_subtensor_grandpa_justification_verify
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
    assert_abi_matches(
        "bt_subtensor_grandpa_warp_proof_verify",
        header::bt_subtensor_grandpa_warp_proof_verify as unsafe extern "C" fn(_, _, _, _, _) -> _,
        bittensor_c::subtensor::grandpa::bt_subtensor_grandpa_warp_proof_verify
            as unsafe extern "C" fn(_, _, _, _, _) -> _,
    );
}
