//! Tests of the Shield encrypt and final encode exports at the ciphertext boundary and over
//! immortal inner transactions.

extern crate alloc;

use alloc::vec::Vec;
use core::{mem, slice};

use metadata::proof::verify;
use metadata::registry::TypeId;
use runtime::extrinsic::SigningScheme;
use scale::compact;
use shield::ciphertext::{self, SizeError};
use vectors::signing;

use super::*;
use crate::crypto::account_ids::AccountId32;
use crate::metadata::node::{self, CursorNode};
use crate::metadata::tests::Opened;
use crate::shield::bind::tests::{self, OuterValues, Shielded};
use crate::shield::{ShieldTransactionMeasurement, bind, cursor, view};
use crate::subtensor::signing_transaction::tests::{Era, Signing, TestSignature, TestSigner};

/// A word of marker bytes.
const MARKER_WORD: u64 = u64::from_le_bytes([signing_transaction::tests::MARKER; 8]);

/// The inner extrinsic length whose recorded `System::remark` metadata proof lives in `vectors`.
const RECORDED_REMARK_EXTENT: usize = 6_944;

/// The inner extrinsic length whose ECDSA-signed extrinsic fills the largest ciphertext.
const LARGEST_SEALED: usize = 31_518;

/// The byte of a true flag.
const TRUE: u8 = 1;

/// The byte of a false flag.
const FALSE: u8 = 0;

/// Deterministic encryption seed for Shield transaction tests.
const SEED: ShieldEncryptSeed =
    ShieldEncryptSeed { encapsulation_seed: [0x65; 32], nonce: [0x87; 24] };

/// A Shield transaction over an immortal inner transaction, with its signers and outer values.
struct Immortal {
    /// The inner signer.
    inner_signer: TestSigner,
    /// The outer signer.
    outer_signer: TestSigner,
    /// The inner transaction.
    inner: Signing,
    /// The outer values.
    outer: OuterValues,
    /// Whether both schemes are ed25519, the pair that exercises the extra refusal cases.
    first: bool,
}

impl Immortal {
    /// The fixture of the pair.
    fn of(inner_scheme: SigningScheme, outer_scheme: SigningScheme) -> Self {
        let inner_signer = TestSigner::of(inner_scheme, 0x21);
        let outer_byte = if inner_scheme == outer_scheme { 0x21 } else { 0x43 };
        let outer_signer = TestSigner::of(outer_scheme, outer_byte);
        let outer = OuterValues::vector(&outer_signer.account());
        let inner = tests::inner_of(
            vectors::metadata::SUBTENSOR_SPEC452_V16,
            &inner_signer.account(),
            Era::Immortal,
            &outer,
        );
        let first =
            inner_scheme == SigningScheme::Ed25519 && outer_scheme == SigningScheme::Ed25519;
        Self { inner_signer, outer_signer, inner, outer, first }
    }
}

/// A cursor carrier of `len` marker bytes, in words for its alignment.
fn marked_cursor(len: usize) -> Vec<u64> {
    alloc::vec![MARKER_WORD; len / 8]
}

/// The carrier `words` holds, as the cursor type `T`.
fn cursor_in<T>(words: &mut [u64]) -> Option<NonNull<T>> {
    NonNull::new(words.as_mut_ptr().cast())
}

/// A sentinel transaction address no export writes, used to detect unwanted out-parameter writes.
fn foreign<T>() -> Option<NonNull<T>> {
    NonNull::new(ptr::without_provenance_mut(8))
}

/// Encrypts `shield` with `signature`, `scratch` and [`SEED`].
fn encrypt(
    shield: Option<NonNull<ShieldTransaction>>,
    signature: &TestSignature,
    scratch: Scratch,
    output: &mut Option<NonNull<ShieldEncryptedTransaction>>,
) -> Status {
    let seed = Some(NonNull::from(&SEED));
    let output = Some(NonNull::from(output));
    match signature {
        // SAFETY: every buffer outlives the call.
        TestSignature::Ed25519(bytes) => unsafe {
            bittensor_metal_shield_transaction_ed25519_encrypt(
                shield,
                Some(NonNull::from(bytes)),
                seed,
                scratch,
                output,
            )
        },
        // SAFETY: as above.
        TestSignature::Sr25519(bytes) => unsafe {
            bittensor_metal_shield_transaction_sr25519_encrypt(
                shield,
                Some(NonNull::from(bytes)),
                seed,
                scratch,
                output,
            )
        },
        // SAFETY: as above.
        TestSignature::Ecdsa(bytes) => unsafe {
            bittensor_metal_shield_transaction_ecdsa_encrypt(
                shield,
                Some(NonNull::from(bytes)),
                seed,
                scratch,
                output,
            )
        },
    }
}

/// Writes the outer extrinsic of `encrypted` signed by `signature` to `out`.
fn encode_final(
    encrypted: Option<NonNull<ShieldEncryptedTransaction>>,
    signature: &TestSignature,
    output: MutSlice,
    written: &mut usize,
) -> Status {
    let written = Some(NonNull::from(written));
    match signature {
        // SAFETY: every buffer outlives the call.
        TestSignature::Ed25519(bytes) => unsafe {
            bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(
                encrypted,
                Some(NonNull::from(bytes)),
                output,
                written,
            )
        },
        // SAFETY: as above.
        TestSignature::Sr25519(bytes) => unsafe {
            bittensor_metal_shield_encrypted_transaction_sr25519_in_place_encode(
                encrypted,
                Some(NonNull::from(bytes)),
                output,
                written,
            )
        },
        // SAFETY: as above.
        TestSignature::Ecdsa(bytes) => unsafe {
            bittensor_metal_shield_encrypted_transaction_ecdsa_in_place_encode(
                encrypted,
                Some(NonNull::from(bytes)),
                output,
                written,
            )
        },
    }
}

/// The status of the inner signing message export into `out`, and what it left in the length
/// out-parameter, which holds `0xA5` before.
fn inner_message(shield: Option<NonNull<ShieldTransaction>>, output: MutSlice) -> (Status, usize) {
    let mut written = 0xA5_usize;
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        view::bittensor_metal_shield_transaction_inner_signing_message_encode(
            shield,
            output,
            Some(NonNull::from(&mut written)),
        )
    };
    (status, written)
}

/// As [`inner_message`], for the outer signing message.
fn outer_message(
    encrypted: Option<NonNull<ShieldEncryptedTransaction>>,
    output: MutSlice,
) -> (Status, usize) {
    let mut written = 0xA5_usize;
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        bittensor_metal_shield_encrypted_transaction_outer_signing_message_encode(
            encrypted,
            output,
            Some(NonNull::from(&mut written)),
        )
    };
    (status, written)
}

/// The output slice over `bytes`.
const fn out_of(bytes: &mut [u8]) -> MutSlice {
    MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() }
}

/// The inner signing message of `shield`.
fn inner_of_shield(shield: Option<NonNull<ShieldTransaction>>) -> Vec<u8> {
    let mut message = alloc::vec![signing_transaction::tests::MARKER; 256];
    let (status, len) = inner_message(shield, out_of(&mut message));
    assert_eq!(status, Status::Ok);
    message.truncate(len);
    message
}

/// The outer signing message of `encrypted`.
fn outer_of(encrypted: Option<NonNull<ShieldEncryptedTransaction>>) -> Vec<u8> {
    let mut message = alloc::vec![signing_transaction::tests::MARKER; 256];
    let (status, len) = outer_message(encrypted, out_of(&mut message));
    assert_eq!(status, Status::Ok);
    message.truncate(len);
    message
}

/// A `System::remark` of `metadata_bytes` whose encoding is `len` bytes, its bytes `0x5A`.
fn remark(metadata_bytes: &[u8], len: usize) -> Vec<u8> {
    let opened =
        if ptr::eq(metadata_bytes.as_ptr(), vectors::metadata::SUBTENSOR_SPEC452_V16.as_ptr()) {
            Opened::spec452_v16()
        } else {
            assert!(ptr::eq(
                metadata_bytes.as_ptr(),
                vectors::metadata::SUBTENSOR_SPEC452_V15.as_ptr()
            ));
            Opened::spec452_v15()
        };
    let metadata = opened.metadata();
    let encoding = metadata.call_encoding(b"System", b"remark").unwrap().unwrap();
    let (payload, expected_prefix_len) = if len <= 16_387 {
        (len.checked_sub(4).unwrap(), 2)
    } else {
        (len.checked_sub(6).unwrap(), 4)
    };
    let mut prefix = [0_u8; 5];
    let prefix_len = compact::encode_into(u128::try_from(payload).unwrap(), &mut prefix).unwrap();
    assert_eq!(prefix_len, expected_prefix_len);
    let mut call = alloc::vec![encoding.pallet_index, encoding.call_index];
    call.extend_from_slice(&prefix[..prefix_len]);
    call.resize(len, 0x5A);
    call
}

/// The inner transaction of `inner_extent` bytes of `assert_boundary`, and what checks it.
fn boundary_inner(
    metadata_bytes: &[u8],
    era: Era,
    signer: &TestSigner,
    outer: &OuterValues,
    inner_extent: usize,
) -> Signing {
    let row = signing::TRANSACTION.rows().next().unwrap();
    let extension_len = signing_transaction::tests::field(&row, "extension")
        .len()
        .checked_sub(usize::from(era == Era::Immortal))
        .unwrap();
    let recorded_call =
        remark(metadata_bytes, RECORDED_REMARK_EXTENT.checked_sub(extension_len).unwrap());
    let values = outer.values();
    let recorded = Signing::prepared(metadata_bytes, &recorded_call, &[], era, Some(&values));
    let [proof, _, recorded_extension, implicit] = recorded.proven().values();
    let call = remark(metadata_bytes, inner_extent.checked_sub(extension_len).unwrap());
    let header = match era {
        Era::Mortal => signing_transaction::tests::Header::vector(),
        Era::Immortal => signing_transaction::tests::Header::none(),
    };
    let inner = Signing::proved(
        [proof.clone(), call, recorded_extension.clone(), implicit.clone()],
        header,
        &[],
    )
    .bound_to(&signer.account())
    .unwrap();
    let [_, proven_call, extension, _] = inner.proven().values();
    assert_eq!(extension.len().checked_add(proven_call.len()), Some(inner_extent));
    let measured = inner.measurement();
    assert_eq!(Some(measured.signed_extrinsic_ecdsa), inner_extent.checked_add(104));
    assert_eq!(Some(measured.signed_extrinsic_sr25519), inner_extent.checked_add(103));
    assert_eq!(Some(measured.signed_extrinsic_ed25519), inner_extent.checked_add(103));
    let ecdsa_size = ciphertext::encoded_len(measured.signed_extrinsic_ecdsa);
    if inner_extent == LARGEST_SEALED {
        assert_eq!(ecdsa_size, Ok(ciphertext::MAX_CIPHERTEXT_BYTES));
    } else {
        assert_eq!(ecdsa_size, Err(SizeError::MessageTooLong));
        let sr25519_size = ciphertext::encoded_len(measured.signed_extrinsic_sr25519);
        assert_eq!(sr25519_size, Ok(ciphertext::MAX_CIPHERTEXT_BYTES));
    }
    inner
}

/// Checks that an inner extrinsic one byte past the largest ciphertext is refused at the
/// measurement and at init, before anything is written.
fn assert_boundary_refused(inner: &Signing, outer: &mut OuterValues) {
    let carrier = outer.carrier();
    let mut scratch = alloc::vec![MARKER_WORD; crate::shield::SHIELD_SCRATCH_BYTES / 8];
    let scratch_slice =
        Scratch { ptr: scratch.as_mut_ptr().cast(), len: crate::shield::SHIELD_SCRATCH_BYTES };
    let mut measurement = tests::UNTOUCHED;
    let mut transaction = foreign::<ShieldTransaction>();
    let measuring = tests::init(
        inner,
        &carrier,
        tests::NO_SCRATCH,
        tests::NO_WORKSPACE,
        &mut measurement,
        None,
    );
    assert_eq!(measuring, Status::InvalidArgument);
    let mut refused = [MARKER_WORD];
    let signing_before = signing_transaction::tests::bytes_of(inner.workspace());
    let proof_before = signing_transaction::tests::bytes_of(inner.proven().workspace());
    let one = MutSlice { ptr: refused.as_mut_ptr().cast(), len: 1 };
    let status =
        tests::init(inner, &carrier, scratch_slice, one, &mut measurement, Some(&mut transaction));
    assert_eq!(status, Status::InvalidArgument);
    assert_eq!(measurement, tests::UNTOUCHED);
    assert_eq!(transaction, foreign());
    assert_eq!(refused, [MARKER_WORD]);
    assert!(scratch.iter().all(|&word| word == MARKER_WORD));
    assert_eq!(signing_transaction::tests::bytes_of(inner.workspace()), signing_before);
    assert_eq!(signing_transaction::tests::bytes_of(inner.proven().workspace()), proof_before);
    assert!(tests::signing_available(inner));
    assert!(!inner.proven().available());
    assert_eq!(signing_transaction::tests::message_of(inner.handle()).0, Status::Ok);
}

/// Checks that the largest inner extrinsic binds, refuses a scratch inside its workspace,
/// seals into the largest outer call, and writes its outer extrinsic once at the measured
/// length.
fn assert_boundary_completes(
    inner: &Signing,
    outer: &mut OuterValues,
    signer: &TestSigner,
    scheme: SigningScheme,
) {
    let carrier = outer.carrier();
    let mut scratch = alloc::vec![MARKER_WORD; crate::shield::SHIELD_SCRATCH_BYTES / 8];
    let scratch_slice =
        Scratch { ptr: scratch.as_mut_ptr().cast(), len: crate::shield::SHIELD_SCRATCH_BYTES };
    let mut measurement = tests::UNTOUCHED;
    let mut transaction = foreign::<ShieldTransaction>();
    let measuring = tests::init(
        inner,
        &carrier,
        tests::NO_SCRATCH,
        tests::NO_WORKSPACE,
        &mut measurement,
        Some(&mut transaction),
    );
    assert_eq!(measuring, Status::InsufficientWorkspace);
    assert_eq!(transaction, foreign());
    let [_, call, extension, _] = inner.proven().values();
    let bounds = transaction::bounds(extension.len(), call.len(), outer.extension().len()).unwrap();
    assert_eq!(measurement.final_extrinsic_max, bounds.final_extrinsic);
    let mut workspace = signing_transaction::tests::words(measurement.workspace);
    let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: measurement.workspace };
    let bound =
        tests::init(inner, &carrier, scratch_slice, room, &mut measurement, Some(&mut transaction));
    assert_eq!(bound, Status::Ok);
    let signature = signer.sign(&inner_of_shield(transaction));
    let tail = measurement.workspace.checked_sub(crate::shield::SHIELD_SCRATCH_BYTES).unwrap() & !7;
    let inside = Scratch {
        ptr: workspace.as_mut_ptr().cast::<u8>().wrapping_add(tail),
        len: crate::shield::SHIELD_SCRATCH_BYTES,
    };
    let mut encrypted = None;
    let overlapping = encrypt(transaction, &signature, inside, &mut encrypted);
    assert_eq!(overlapping, Status::OverlappingRanges);
    assert!(encrypted.is_none());
    assert_eq!(encrypt(transaction, &signature, scratch_slice, &mut encrypted), Status::Ok);
    assert!(scratch.iter().all(|&word| word == 0));
    // SAFETY: encrypt wrote the transaction in the workspace, which outlives the read.
    let admitted = unsafe { handle::locate(encrypted.map(NonNull::cast)) }.unwrap();
    // SAFETY: as above.
    let outer_call_len = unsafe { admitted.outer_call() }.len();
    assert_eq!(outer_call_len, if scheme == SigningScheme::Ecdsa { 32_774 } else { 32_773 });
    let outer_signature = signer.sign(&outer_of(encrypted));
    let required = assert_short_final(encrypted, &outer_signature, &workspace);
    assert!(required <= measurement.final_extrinsic_max);
    if scheme == SigningScheme::Ecdsa {
        assert_eq!(required, measurement.final_extrinsic_max);
    }
    assert!(!inner.proven().available());
    let mut output = alloc::vec![signing_transaction::tests::MARKER; required];
    let mut written = 0_usize;
    let finished = encode_final(encrypted, &outer_signature, out_of(&mut output), &mut written);
    assert_eq!((finished, written), (Status::Ok, required));
    output.fill(signing_transaction::tests::MARKER);
    written = 0xA5;
    let again = encode_final(encrypted, &outer_signature, out_of(&mut output), &mut written);
    assert_eq!((again, written), (Status::Consumed, 0xA5));
    assert!(output.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
    let mut message = [signing_transaction::tests::MARKER; 256];
    assert_eq!(outer_message(encrypted, out_of(&mut message)), (Status::Consumed, 0xA5));
    let mut consumed_measurement = tests::UNTOUCHED;
    let remeasured = tests::init(
        inner,
        &carrier,
        tests::NO_SCRATCH,
        tests::NO_WORKSPACE,
        &mut consumed_measurement,
        None,
    );
    assert_eq!(remeasured, Status::Consumed);
}

/// Checks that the final encode measures its output and refuses one a byte short, leaving the
/// output, the transaction's `workspace` and its outer signing message; returns the length.
fn assert_short_final(
    encrypted: Option<NonNull<ShieldEncryptedTransaction>>,
    outer_signature: &TestSignature,
    workspace: &[u64],
) -> usize {
    let mut required = 0_usize;
    let sizing = encode_final(encrypted, outer_signature, tests::NO_WORKSPACE, &mut required);
    assert_eq!(sizing, Status::OutputTooSmall);
    let mut output = alloc::vec![signing_transaction::tests::MARKER; required];
    let retained_before = signing_transaction::tests::bytes_of(workspace);
    let message_before = outer_of(encrypted);
    let mut short_written = 0xA5_usize;
    let short = MutSlice { ptr: output.as_mut_ptr(), len: required.checked_sub(1).unwrap() };
    let refused = encode_final(encrypted, outer_signature, short, &mut short_written);
    assert_eq!((refused, short_written), (Status::OutputTooSmall, required));
    assert!(output.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
    assert_eq!(signing_transaction::tests::bytes_of(workspace), retained_before);
    assert_eq!(outer_of(encrypted), message_before);
    required
}

/// Checks the Shield transaction whose inner extrinsic is `inner_extent` bytes: one byte past
/// the largest ciphertext is refused before anything is written, and the largest completes
/// with exact output sizes.
fn assert_boundary(metadata_bytes: &[u8], era: Era, scheme: SigningScheme, inner_extent: usize) {
    let signer = TestSigner::of(scheme, 0x21);
    let mut outer = OuterValues::vector(&signer.account());
    let inner = boundary_inner(metadata_bytes, era, &signer, &outer, inner_extent);
    if inner_extent == LARGEST_SEALED {
        assert_boundary_completes(&inner, &mut outer, &signer, scheme);
    } else {
        assert_boundary_refused(&inner, &mut outer);
    }
}

/// Checks that init refuses a moved signing transaction and a short workspace, and for the
/// first pair an out-parameter inside the signing workspace and a missing transaction
/// out-parameter, each before it writes.
fn assert_init_refusals(fixture: &mut Immortal, measurement: &ShieldTransactionMeasurement) {
    let carrier = fixture.outer.carrier();
    let mut moved = Vec::from(fixture.inner.workspace());
    let mut moved_measurement = tests::UNTOUCHED;
    // SAFETY: every buffer outlives the call.
    let moved_status = unsafe {
        bind::bittensor_metal_shield_transaction_init(
            NonNull::new(moved.as_mut_ptr().cast()),
            Some(NonNull::from(&carrier)),
            tests::NO_SCRATCH,
            tests::NO_WORKSPACE,
            Some(NonNull::from(&mut moved_measurement)),
            None,
        )
    };
    assert_eq!(moved_status, Status::InvalidArgument);
    assert_eq!(moved_measurement, tests::UNTOUCHED);
    let mut short = signing_transaction::tests::words(measurement.workspace);
    let short_len = measurement.workspace.checked_sub(1).unwrap();
    let short_room = MutSlice { ptr: short.as_mut_ptr().cast(), len: short_len };
    let mut short_measurement = tests::UNTOUCHED;
    let mut short_out = None;
    let refused = tests::init(
        &fixture.inner,
        &carrier,
        tests::NO_SCRATCH,
        short_room,
        &mut short_measurement,
        Some(&mut short_out),
    );
    assert_eq!(refused, Status::InsufficientWorkspace);
    assert_eq!(short_measurement, *measurement);
    assert!(short_out.is_none());
    if !fixture.first {
        return;
    }
    let signing_before = signing_transaction::tests::bytes_of(fixture.inner.workspace());
    let proof_before = signing_transaction::tests::bytes_of(fixture.inner.proven().workspace());
    let inside = fixture.inner.handle().unwrap().cast::<ShieldTransactionMeasurement>();
    let mut output = None;
    // SAFETY: every buffer outlives the call; the measurement out-parameter lies in the signing
    // workspace, which the export refuses before it writes.
    let overlapping = unsafe {
        bind::bittensor_metal_shield_transaction_init(
            fixture.inner.handle(),
            Some(NonNull::from(&carrier)),
            tests::NO_SCRATCH,
            tests::NO_WORKSPACE,
            Some(inside),
            Some(NonNull::from(&mut output)),
        )
    };
    assert_eq!(overlapping, Status::OverlappingRanges);
    assert!(output.is_none());
    assert_eq!(signing_transaction::tests::bytes_of(fixture.inner.workspace()), signing_before);
    assert_eq!(
        signing_transaction::tests::bytes_of(fixture.inner.proven().workspace()),
        proof_before
    );
    let mut workspace = alloc::vec![MARKER_WORD; measurement.workspace.div_ceil(8)];
    let mut scratch = alloc::vec![MARKER_WORD; crate::shield::SHIELD_SCRATCH_BYTES / 8];
    let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: measurement.workspace };
    let scratch_slice =
        Scratch { ptr: scratch.as_mut_ptr().cast(), len: crate::shield::SHIELD_SCRATCH_BYTES };
    let mut reported = tests::UNTOUCHED;
    let unbound = tests::init(&fixture.inner, &carrier, scratch_slice, room, &mut reported, None);
    assert_eq!(unbound, Status::InvalidArgument);
    assert!(workspace.iter().all(|&word| word == MARKER_WORD));
    assert!(scratch.iter().all(|&word| word == MARKER_WORD));
    assert!(tests::signing_available(&fixture.inner));
}

/// Checks the views of a bound transaction: an output in the workspace and a moved or
/// misaligned handle are refused; the accounts, the next key and its expiry are the vector's.
fn assert_views(fixture: &Immortal, shield: &Shielded) {
    let handle = shield.handle();
    let in_workspace = MutSlice { ptr: shield.handle().unwrap().as_ptr().cast(), len: 8 };
    assert_eq!(inner_message(handle, in_workspace), (Status::OverlappingRanges, 0xA5));
    let mut moved = Vec::from(shield.workspace());
    let mut copied = [signing_transaction::tests::MARKER; 256];
    let moved_handle = NonNull::new(moved.as_mut_ptr().cast());
    assert_eq!(inner_message(moved_handle, out_of(&mut copied)), (Status::InvalidArgument, 0xA5));
    assert!(copied.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
    let mut inner_account = AccountId32 { bytes: [0; 32] };
    let mut outer_account = AccountId32 { bytes: [0; 32] };
    // SAFETY: every buffer outlives the call.
    let inner_status = unsafe {
        view::bittensor_metal_shield_transaction_inner_account(
            handle,
            Some(NonNull::from(&mut inner_account)),
        )
    };
    // SAFETY: as above.
    let outer_status = unsafe {
        view::bittensor_metal_shield_transaction_outer_account(
            handle,
            Some(NonNull::from(&mut outer_account)),
        )
    };
    assert_eq!((inner_status, outer_status), (Status::Ok, Status::Ok));
    assert_eq!(inner_account, fixture.inner_signer.account());
    assert_eq!(outer_account, fixture.outer_signer.account());
    let workspace_before = signing_transaction::tests::bytes_of(shield.workspace());
    let shifted = handle.unwrap().as_ptr().cast::<u8>().wrapping_add(1);
    let account_before = inner_account;
    // SAFETY: as above; the export refuses the misaligned handle before it reads.
    let misaligned = unsafe {
        view::bittensor_metal_shield_transaction_inner_account(
            NonNull::new(shifted.cast()),
            Some(NonNull::from(&mut inner_account)),
        )
    };
    assert_eq!(misaligned, Status::InvalidArgument);
    assert_eq!(inner_account, account_before);
    assert_eq!(signing_transaction::tests::bytes_of(shield.workspace()), workspace_before);
    assert!(!tests::signing_available(&fixture.inner));
    let row = vectors::shield::TRANSACTION.rows().next().unwrap();
    let mut key = Slice { ptr: ptr::null(), len: 0 };
    // SAFETY: as above.
    let key_status = unsafe {
        view::bittensor_metal_shield_transaction_next_key(handle, Some(NonNull::from(&mut key)))
    };
    assert_eq!(key_status, Status::Ok);
    // SAFETY: the key lies in the workspace, which outlives the read.
    let key_bytes = unsafe { slice::from_raw_parts(key.ptr, key.len) };
    assert_eq!(key_bytes, &signing_transaction::tests::field(&row, "encoded_next_key")[2..]);
    let workspace_range = shield.workspace().as_ptr_range();
    assert!(key.ptr.addr() >= workspace_range.start.addr());
    assert!(key.ptr.addr().checked_add(key.len).unwrap() <= workspace_range.end.addr());
    let mut expires_at = 0_u64;
    // SAFETY: as above.
    let expiry_status = unsafe {
        view::bittensor_metal_shield_transaction_next_key_expires_at(
            handle,
            Some(NonNull::from(&mut expires_at)),
        )
    };
    assert_eq!(expiry_status, Status::Ok);
    let expected = row.get("next_key_expires_at").unwrap().parse_unsigned().unwrap();
    assert_eq!(u128::from(expires_at), expected);
}

/// Encrypts `shield` with another signer's signature, which is refused before anything is
/// written, then with the inner signer's, and returns the encrypted transaction.
fn assert_encrypts(
    fixture: &Immortal,
    shield: &mut Shielded,
    scheme: SigningScheme,
) -> Option<NonNull<ShieldEncryptedTransaction>> {
    let message = inner_of_shield(shield.handle());
    if fixture.first {
        let mut not_encrypted = marked_cursor(cursor::SHIELD_TRANSACTION_VALUE_CURSOR_BYTES);
        // SAFETY: every buffer outlives the call; the export refuses the initial handle.
        let status = unsafe {
            cursor::bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init(
                shield.handle().map(NonNull::cast),
                cursor_in(&mut not_encrypted),
            )
        };
        assert_eq!(status, Status::InvalidArgument);
        assert_eq!(not_encrypted, marked_cursor(cursor::SHIELD_TRANSACTION_VALUE_CURSOR_BYTES));
    }
    let wrong = TestSigner::of(scheme, 0x74).sign(&message);
    let right = fixture.inner_signer.sign(&message);
    let mut encrypted = None;
    shield.scratch_words_mut().fill(MARKER_WORD);
    let scratch = shield.scratch();
    let refused = encrypt(shield.handle(), &wrong, scratch, &mut encrypted);
    assert_eq!(refused, Status::CryptoVerificationFailed);
    assert!(encrypted.is_none());
    assert!(shield.scratch_words().iter().all(|&word| word == MARKER_WORD));
    // SAFETY: init wrote the transaction in the workspace, which outlives the read.
    let admitted = unsafe { handle::locate(shield.handle().map(NonNull::cast)) }.unwrap();
    // SAFETY: as above; no other reference to the buffers is live.
    let (outer_call, _) = unsafe { admitted.buffers() };
    assert!(outer_call.iter().all(|&byte| byte == 0));
    assert_eq!(inner_of_shield(shield.handle()), message);
    assert_eq!(encrypt(shield.handle(), &right, scratch, &mut encrypted), Status::Ok);
    assert!(shield.scratch_words().iter().all(|&word| word == 0));
    // SAFETY: encrypt wrote the transaction, and its workspace outlives the read.
    let sealed = unsafe { handle::locate(encrypted.map(NonNull::cast)) }.unwrap();
    // SAFETY: as above.
    let (_, inner_extrinsic) = unsafe { sealed.buffers() };
    assert!(inner_extrinsic.iter().all(|&byte| byte == 0));
    assert_eq!(inner_of_shield(shield.handle()), message);
    if fixture.first {
        let mut repeated = encrypted;
        let status = encrypt(shield.handle(), &right, scratch, &mut repeated);
        assert_eq!(status, Status::InvalidArgument);
        assert_eq!(repeated, encrypted);
    }
    let in_workspace = MutSlice { ptr: shield.handle().unwrap().as_ptr().cast(), len: 8 };
    assert_eq!(outer_message(encrypted, in_workspace), (Status::OverlappingRanges, 0xA5));
    let mut moved = Vec::from(shield.workspace());
    let mut copied = [signing_transaction::tests::MARKER; 256];
    let moved_handle = NonNull::new(moved.as_mut_ptr().cast());
    assert_eq!(outer_message(moved_handle, out_of(&mut copied)), (Status::InvalidArgument, 0xA5));
    assert!(copied.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
    encrypted
}

/// The next node of `cursor`, or `None` at its end, with the status.
fn next_node(cursor: &mut [u64]) -> (Status, Option<CursorNode>) {
    let mut node = CursorNode::ZERO;
    let mut present = 0xA5_u8;
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        cursor::bittensor_metal_shield_transaction_value_cursor_next(
            cursor_in(cursor),
            Some(NonNull::from(&mut node)),
            Some(NonNull::from(&mut present)),
        )
    };
    let found = if present == TRUE { Some(node) } else { None };
    (status, found)
}

/// The next segment of `cursor`, written over a nine-byte segment, with its flag written over
/// `0xA5`.
fn next_segment(cursor: &mut [u64]) -> (Status, Slice, u8) {
    let mut segment = Slice { ptr: b"unchanged".as_ptr(), len: 9 };
    let mut present = 0xA5_u8;
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        cursor::bittensor_metal_shield_transaction_type_path_cursor_next(
            cursor_in(cursor),
            Some(NonNull::from(&mut segment)),
            Some(NonNull::from(&mut present)),
        )
    };
    (status, segment, present)
}

/// Checks the outer call's type path cursor: an absent type is refused, and the call type's
/// path is the proof's, then ends; returns the ended cursor.
fn assert_path(
    fixture: &Immortal,
    encrypted: Option<NonNull<ShieldEncryptedTransaction>>,
) -> Vec<u64> {
    let mut path = marked_cursor(cursor::SHIELD_TRANSACTION_TYPE_PATH_CURSOR_BYTES);
    // SAFETY: every buffer outlives the call.
    let missing = unsafe {
        cursor::bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init(
            encrypted,
            u32::MAX,
            cursor_in(&mut path),
        )
    };
    assert_eq!(missing, Status::MetadataProofIncomplete);
    assert_eq!(path, marked_cursor(cursor::SHIELD_TRANSACTION_TYPE_PATH_CURSOR_BYTES));
    let proof = &fixture.inner.proven().values()[0];
    let mut scratch = alloc::vec![0_u8; verify::measure(proof).unwrap().scratch_size];
    let view = verify::proof_bytes(proof, &mut scratch).unwrap();
    let call_ty: TypeId = view.call_ty();
    // SAFETY: as above.
    let started = unsafe {
        cursor::bittensor_metal_shield_encrypted_transaction_outer_call_type_path_cursor_type_init(
            encrypted,
            call_ty.get(),
            cursor_in(&mut path),
        )
    };
    assert_eq!(started, Status::Ok);
    let mut copied = path.clone();
    for expected in view.resolve(call_ty).unwrap().path.iter() {
        let expected = expected.unwrap();
        for cursor in [&mut path, &mut copied] {
            let (status, segment, present) = next_segment(cursor);
            assert_eq!((status, present), (Status::Ok, TRUE));
            // SAFETY: the segment lies in the proof, which outlives the read.
            let bytes = unsafe { slice::from_raw_parts(segment.ptr, segment.len) };
            assert_eq!(bytes, expected);
        }
    }
    let terminal = path.clone();
    for _ in 0_u8..2 {
        let (status, segment, present) = next_segment(&mut path);
        assert_eq!((status, present), (Status::Ok, FALSE));
        assert!(segment.ptr.is_null() && segment.len == 0);
        assert_eq!(path, terminal);
    }
    path
}

/// Checks the outer call's value cursor, whose walk holds a non-empty `ciphertext` sequence,
/// and for the first pair its refusal of a cursor in the workspace and the type path cursor;
/// returns a copy of the cursor before its walk and the ended type path cursor.
fn assert_cursors(
    fixture: &Immortal,
    shield: &Shielded,
    encrypted: Option<NonNull<ShieldEncryptedTransaction>>,
) -> (Vec<u64>, Option<Vec<u64>>) {
    let mut cursor = marked_cursor(cursor::SHIELD_TRANSACTION_VALUE_CURSOR_BYTES);
    // SAFETY: every buffer outlives the call.
    let started = unsafe {
        cursor::bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init(
            encrypted,
            cursor_in(&mut cursor),
        )
    };
    assert_eq!(started, Status::Ok);
    let copied = cursor.clone();
    let path = if fixture.first {
        let workspace_before = signing_transaction::tests::bytes_of(shield.workspace());
        // SAFETY: as above; the cursor lies in the workspace, which the export refuses.
        let overlapping = unsafe {
            cursor::bittensor_metal_shield_encrypted_transaction_outer_call_value_cursor_init(
                encrypted,
                NonNull::new(shield.handle().unwrap().as_ptr().cast()),
            )
        };
        assert_eq!(overlapping, Status::OverlappingRanges);
        assert_eq!(signing_transaction::tests::bytes_of(shield.workspace()), workspace_before);
        Some(assert_path(fixture, encrypted))
    } else {
        None
    };
    let mut depth = None;
    let mut found = false;
    loop {
        let (status, node) = next_node(&mut cursor);
        assert_eq!(status, Status::Ok);
        let Some(node) = node else { break };
        if let Some(at) = depth {
            if node.depth <= at {
                break;
            }
            if node.value.kind != node::KIND_SEQUENCE {
                continue;
            }
            assert!(node.value.child_count > 0);
            found = true;
            break;
        }
        if node.field_name.ptr.is_null() {
            continue;
        }
        // SAFETY: the name lies in the proof, which outlives the read.
        let name = unsafe { slice::from_raw_parts(node.field_name.ptr, node.field_name.len) };
        if name == b"ciphertext" {
            depth = Some(node.depth);
        }
    }
    assert!(found);
    (copied, path)
}

/// Checks that the final encode refuses a short output, and for the first pair another
/// message's signature and every output that overlaps a live buffer, each leaving its
/// outputs; returns the exact length.
fn assert_final_refusals(
    fixture: &Immortal,
    shield: &Shielded,
    encrypted: Option<NonNull<ShieldEncryptedTransaction>>,
    outer_signature: &TestSignature,
    message: &[u8],
) -> usize {
    let mut exact = 0_usize;
    let sizing = encode_final(encrypted, outer_signature, tests::NO_WORKSPACE, &mut exact);
    assert_eq!(sizing, Status::OutputTooSmall);
    assert!(exact <= shield.measurement().final_extrinsic_max);
    let mut output = alloc::vec![signing_transaction::tests::MARKER; exact];
    let mut short_written = 0_usize;
    let short = MutSlice { ptr: output.as_mut_ptr(), len: exact.checked_sub(1).unwrap() };
    let refused = encode_final(encrypted, outer_signature, short, &mut short_written);
    assert_eq!(refused, Status::OutputTooSmall);
    assert_eq!(short_written, exact);
    assert!(output.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
    if !fixture.first {
        return exact;
    }
    // SAFETY: encrypt wrote the transaction, and its workspace outlives the read.
    let admitted = unsafe { handle::locate(encrypted.map(NonNull::cast)) }.unwrap();
    // SAFETY: as above.
    let outer_call = unsafe { admitted.outer_call() };
    let call_out = MutSlice { ptr: outer_call.as_ptr().cast_mut(), len: outer_call.len() };
    let mut unchanged = 0xA5_usize;
    let in_call = encode_final(encrypted, outer_signature, call_out, &mut unchanged);
    assert_eq!(in_call, Status::OverlappingRanges);
    assert_eq!(unchanged, 0xA5);
    let mut different = Vec::from(message);
    different[0] ^= 1;
    let bad = fixture.outer_signer.sign(&different);
    let unverified = encode_final(encrypted, &bad, out_of(&mut output), &mut unchanged);
    assert_eq!(unverified, Status::CryptoVerificationFailed);
    assert_eq!(unchanged, 0xA5);
    assert!(output.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
    assert_in_place_refusals(encrypted, outer_signature);
    if shield.measurement().workspace >= exact {
        let in_workspace = MutSlice { ptr: shield.handle().unwrap().as_ptr().cast(), len: exact };
        let status = encode_final(encrypted, outer_signature, in_workspace, &mut unchanged);
        assert_eq!(status, Status::OverlappingRanges);
        assert_eq!(unchanged, 0xA5);
    }
    let inner = &fixture.inner;
    let proven = inner.proven();
    assert_refused_into(
        inner.workspace(),
        inner.handle().unwrap().as_ptr().cast(),
        encrypted,
        outer_signature,
        exact,
    );
    assert_refused_into(
        proven.workspace(),
        proven.handle().unwrap().as_ptr().cast(),
        encrypted,
        outer_signature,
        exact,
    );
    exact
}

/// Checks that the ed25519 in-place encode refuses an output over its own signature and over
/// its length out-parameter, each before it writes.
fn assert_in_place_refusals(
    encrypted: Option<NonNull<ShieldEncryptedTransaction>>,
    outer_signature: &TestSignature,
) {
    let TestSignature::Ed25519(mut overlapping) = *outer_signature else {
        panic!("the first pair signs with ed25519");
    };
    let mut unchanged = 0xA5_usize;
    let signature_before = overlapping;
    let signature_out =
        MutSlice { ptr: ptr::from_mut(&mut overlapping).cast(), len: size_of_val(&overlapping) };
    // SAFETY: every buffer outlives the call; the output is the signature, which the export
    // refuses before it writes.
    let in_signature = unsafe {
        bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(
            encrypted,
            Some(NonNull::from(&overlapping)),
            signature_out,
            Some(NonNull::from(&mut unchanged)),
        )
    };
    assert_eq!(in_signature, Status::OverlappingRanges);
    assert_eq!(unchanged, 0xA5);
    assert_eq!(overlapping, signature_before);
    let mut written_cell = 0xA5_usize;
    let written_pointer = ptr::from_mut(&mut written_cell);
    let written_out = MutSlice { ptr: written_pointer.cast(), len: size_of::<usize>() };
    // SAFETY: as above; the output is the length out-parameter.
    let in_written = unsafe {
        bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(
            encrypted,
            Some(NonNull::from(&signature_before)),
            written_out,
            NonNull::new(written_pointer),
        )
    };
    assert_eq!(in_written, Status::OverlappingRanges);
    assert_eq!(written_cell, 0xA5);
}

/// Checks that the final encode refuses an output of `exact` bytes at the start of `buffer`,
/// a workspace it holds, and leaves the buffer.
fn assert_refused_into(
    buffer: &[u64],
    base: *mut u8,
    encrypted: Option<NonNull<ShieldEncryptedTransaction>>,
    outer_signature: &TestSignature,
    exact: usize,
) {
    if buffer.len().saturating_mul(8) < exact {
        return;
    }
    let before = signing_transaction::tests::bytes_of(buffer);
    let inside = MutSlice { ptr: base, len: exact };
    let mut unchanged = 0xA5_usize;
    let status = encode_final(encrypted, outer_signature, inside, &mut unchanged);
    assert_eq!(status, Status::OverlappingRanges);
    assert_eq!(unchanged, 0xA5);
    assert_eq!(signing_transaction::tests::bytes_of(buffer), before);
}

/// Runs the full Shield flow over an immortal inner transaction for one pair of schemes.
fn assert_immortal(inner_scheme: SigningScheme, outer_scheme: SigningScheme) {
    let mut fixture = Immortal::of(inner_scheme, outer_scheme);
    let carrier = fixture.outer.carrier();
    let mut measurement = tests::UNTOUCHED;
    let measured = tests::init(
        &fixture.inner,
        &carrier,
        tests::NO_SCRATCH,
        tests::NO_WORKSPACE,
        &mut measurement,
        None,
    );
    assert_eq!(measured, Status::InsufficientWorkspace);
    assert_init_refusals(&mut fixture, &measurement);
    let mut shield = Shielded::bound(&fixture.inner, &mut fixture.outer);
    assert_views(&fixture, &shield);
    let encrypted = assert_encrypts(&fixture, &mut shield, inner_scheme);
    let (mut copied_cursor, path) = assert_cursors(&fixture, &shield, encrypted);
    let message = outer_of(encrypted);
    let outer_signature = fixture.outer_signer.sign(&message);
    let exact = assert_final_refusals(&fixture, &shield, encrypted, &outer_signature, &message);
    let mut separate = alloc::vec![signing_transaction::tests::MARKER; exact];
    let into_scratch = inner_scheme == SigningScheme::Ed25519
        && outer_scheme == SigningScheme::Sr25519
        && crate::shield::SHIELD_SCRATCH_BYTES >= exact;
    let first = fixture.first;
    let proof = &mut fixture.inner.proven_mut().values_mut()[0];
    let output = if first && proof.len() >= exact {
        MutSlice { ptr: proof.as_mut_ptr(), len: exact }
    } else if into_scratch {
        MutSlice { ptr: shield.scratch_words_mut().as_mut_ptr().cast(), len: exact }
    } else {
        out_of(&mut separate)
    };
    let mut written = 0_usize;
    assert_eq!(encode_final(encrypted, &outer_signature, output, &mut written), Status::Ok);
    assert!(written > 0 && written <= shield.measurement().final_extrinsic_max);
    let before = copied_cursor.clone();
    let (consumed, node) = next_node(&mut copied_cursor);
    assert_eq!(consumed, Status::Consumed);
    assert!(node.is_none());
    assert_eq!(copied_cursor, before);
    if let Some(mut ended) = path {
        let path_before = ended.clone();
        let (status, segment, present) = next_segment(&mut ended);
        assert_eq!((status, segment.len, present), (Status::Consumed, 9, 0xA5));
        assert_eq!(ended, path_before);
    }
    let mut consumed_output = [signing_transaction::tests::MARKER; 256];
    let outer_consumed = outer_message(encrypted, out_of(&mut consumed_output));
    assert_eq!(outer_consumed, (Status::Consumed, 0xA5));
    let inner_consumed = inner_message(shield.handle(), out_of(&mut consumed_output));
    assert_eq!(inner_consumed, (Status::Consumed, 0xA5));
    assert!(consumed_output.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
    let inner_signature = fixture.inner_signer.sign(&[]);
    let mut again = None;
    let scratch = shield.scratch();
    assert_eq!(encrypt(shield.handle(), &inner_signature, scratch, &mut again), Status::Consumed);
    let mut consumed_measurement = tests::UNTOUCHED;
    let consumed_carrier = fixture.outer.carrier();
    let remeasured = tests::init(
        &fixture.inner,
        &consumed_carrier,
        tests::NO_SCRATCH,
        tests::NO_WORKSPACE,
        &mut consumed_measurement,
        None,
    );
    assert_eq!(remeasured, Status::Consumed);
}

/// Checks the largest inner extrinsic and the one a byte past it under every scheme.
fn assert_boundaries(metadata_bytes: &[u8], era: Era) {
    for scheme in signing_transaction::tests::SCHEMES {
        for inner_extent in [LARGEST_SEALED, LARGEST_SEALED.checked_add(1).unwrap()] {
            assert_boundary(metadata_bytes, era, scheme, inner_extent);
        }
    }
}

#[test]
fn shield_conservatively_admits_the_fixed_ciphertext_boundary_of_a_mortal_v16_transaction() {
    assert_boundaries(vectors::metadata::SUBTENSOR_SPEC452_V16, Era::Mortal);
}

#[test]
fn shield_conservatively_admits_the_fixed_ciphertext_boundary_of_an_immortal_v16_transaction() {
    assert_boundaries(vectors::metadata::SUBTENSOR_SPEC452_V16, Era::Immortal);
}

#[test]
fn shield_conservatively_admits_the_fixed_ciphertext_boundary_of_a_mortal_v15_transaction() {
    assert_boundaries(vectors::metadata::SUBTENSOR_SPEC452_V15, Era::Mortal);
}

#[test]
fn shield_conservatively_admits_the_fixed_ciphertext_boundary_of_an_immortal_v15_transaction() {
    assert_boundaries(vectors::metadata::SUBTENSOR_SPEC452_V15, Era::Immortal);
}

#[test]
fn shield_binds_immortal_ed25519_inner_transactions_through_all_signature_schemes() {
    for outer_scheme in signing_transaction::tests::SCHEMES {
        assert_immortal(SigningScheme::Ed25519, outer_scheme);
    }
}

#[test]
fn shield_binds_immortal_sr25519_inner_transactions_through_all_signature_schemes() {
    for outer_scheme in signing_transaction::tests::SCHEMES {
        assert_immortal(SigningScheme::Sr25519, outer_scheme);
    }
}

#[test]
fn shield_binds_immortal_ecdsa_inner_transactions_through_all_signature_schemes() {
    for outer_scheme in signing_transaction::tests::SCHEMES {
        assert_immortal(SigningScheme::Ecdsa, outer_scheme);
    }
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn encode_disjoint_immortal(scheme: SigningScheme) -> Vec<u8> {
    let mut fixture = Immortal::of(scheme, scheme);
    let mut shield = Shielded::bound(&fixture.inner, &mut fixture.outer);
    let encrypted = assert_encrypts(&fixture, &mut shield, scheme);
    let message = outer_of(encrypted);
    let outer_signature = fixture.outer_signer.sign(&message);
    let mut required = 0_usize;
    assert_eq!(
        encode_final(encrypted, &outer_signature, tests::NO_WORKSPACE, &mut required),
        Status::OutputTooSmall
    );
    let mut raw = alloc::vec![mem::MaybeUninit::<u8>::uninit(); required];
    let output = MutSlice { ptr: raw.as_mut_ptr().cast(), len: required };
    let mut written = 0_usize;
    assert_eq!(encode_final(encrypted, &outer_signature, output, &mut written), Status::Ok);
    assert_eq!(written, required);
    // SAFETY: `encode_final` returned `Status::Ok` and initialized `written` bytes.
    let encoded = unsafe { slice::from_raw_parts(raw.as_ptr().cast::<u8>(), written) };
    Vec::from(encoded)
}

#[test]
fn shield_in_place_encode_accepts_uninit_disjoint_and_overlapping_outer_extension() {
    let scheme = SigningScheme::Ed25519;
    let disjoint = encode_disjoint_immortal(scheme);
    let required = disjoint.len();
    let zero_account = AccountId32 { bytes: [0; 32] };
    for placement in [
        0_usize,
        required.checked_sub(OuterValues::vector(&zero_account).extension().len()).unwrap(),
    ] {
        let mut fixture = Immortal::of(scheme, scheme);
        let extension_bytes = Vec::from(fixture.outer.extension());
        let mut shared = alloc::vec![signing_transaction::tests::MARKER; required];
        for (slot, &byte) in shared[placement..].iter_mut().zip(&extension_bytes) {
            *slot = byte;
        }
        let mut carrier = fixture.outer.carrier();
        carrier.extension =
            Slice { ptr: shared.as_ptr().wrapping_add(placement), len: extension_bytes.len() };
        let mut measurement = tests::UNTOUCHED;
        assert_eq!(
            tests::init(
                &fixture.inner,
                &carrier,
                tests::NO_SCRATCH,
                tests::NO_WORKSPACE,
                &mut measurement,
                None
            ),
            Status::InsufficientWorkspace
        );
        let mut workspace = signing_transaction::tests::words(measurement.workspace);
        let mut scratch = alloc::vec![MARKER_WORD; crate::shield::SHIELD_SCRATCH_BYTES / 8];
        let scratch_slice =
            Scratch { ptr: scratch.as_mut_ptr().cast(), len: crate::shield::SHIELD_SCRATCH_BYTES };
        let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: measurement.workspace };
        let mut transaction = None;
        assert_eq!(
            tests::init(
                &fixture.inner,
                &carrier,
                scratch_slice,
                room,
                &mut measurement,
                Some(&mut transaction)
            ),
            Status::Ok
        );
        let inner_sig = fixture.inner_signer.sign(&inner_of_shield(transaction));
        let mut encrypted = None;
        assert_eq!(encrypt(transaction, &inner_sig, scratch_slice, &mut encrypted), Status::Ok);
        let outer_sig = fixture.outer_signer.sign(&outer_of(encrypted));
        let output = MutSlice { ptr: shared.as_mut_ptr(), len: required };
        let mut written = 0_usize;
        assert_eq!(encode_final(encrypted, &outer_sig, output, &mut written), Status::Ok);
        assert_eq!(written, required);
        assert_eq!(shared, disjoint);
    }
}

#[test]
fn shield_encrypt_and_final_encode_reject_signature_in_retained_workspaces() {
    let mut fixture = Immortal::of(SigningScheme::Ed25519, SigningScheme::Ed25519);
    let mut shield = Shielded::bound(&fixture.inner, &mut fixture.outer);
    let shield_before = signing_transaction::tests::bytes_of(shield.workspace());
    let sig_in_shield = shield.handle().unwrap().cast::<Ed25519Signature>();
    let scratch = shield.scratch();
    let mut encrypted = None;
    // SAFETY: buffers outlive the call; `sig_in_shield` aliases the shield workspace.
    let enc_overlap = unsafe {
        bittensor_metal_shield_transaction_ed25519_encrypt(
            shield.handle(),
            Some(sig_in_shield),
            Some(NonNull::from(&SEED)),
            scratch,
            Some(NonNull::from(&mut encrypted)),
        )
    };
    assert_eq!(enc_overlap, Status::OverlappingRanges);
    assert!(encrypted.is_none());
    assert_eq!(signing_transaction::tests::bytes_of(shield.workspace()), shield_before);

    let inner_sig = fixture.inner_signer.sign(&inner_of_shield(shield.handle()));
    assert_eq!(encrypt(shield.handle(), &inner_sig, scratch, &mut encrypted), Status::Ok);
    let outer_sig = fixture.outer_signer.sign(&outer_of(encrypted));
    let mut required = 0_usize;
    assert_eq!(
        encode_final(encrypted, &outer_sig, tests::NO_WORKSPACE, &mut required),
        Status::OutputTooSmall
    );
    let mut output = alloc::vec![signing_transaction::tests::MARKER; required];
    let mut written = 0x5A_usize;
    for sig_ptr in [
        shield.handle().unwrap().cast::<Ed25519Signature>(),
        fixture.inner.handle().unwrap().cast::<Ed25519Signature>(),
        fixture.inner.proven().handle().unwrap().cast::<Ed25519Signature>(),
    ] {
        // SAFETY: buffers outlive the call; `sig_ptr` aliases a retained workspace.
        let final_overlap = unsafe {
            bittensor_metal_shield_encrypted_transaction_ed25519_in_place_encode(
                encrypted,
                Some(sig_ptr),
                out_of(&mut output),
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(final_overlap, Status::OverlappingRanges);
        assert_eq!(written, 0x5A);
        assert!(output.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
    }
}
