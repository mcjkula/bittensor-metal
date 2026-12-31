//! End-to-end, mode-isolation, in-place overlap, and Miri uninit tests for ML-DSA-65 Shield
//! exports (`bt_shield_transaction_init_for` and `core/c/src/shield/mldsa.rs`).

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::{mem, ptr};

use bittensor_crypto::ed25519;
use bittensor_crypto::mldsa::KeygenScratch;

use super::*;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ed25519::Ed25519Signature;
use crate::crypto::mldsa::MlDsa65Randomness;
use crate::shield::bind::tests::OuterValues;
use crate::shield::{ShieldOuterTransactionInput, ShieldTransactionMeasurement, bind, view};
use crate::subtensor::authorization::{PqAuthority, PqCommitment, PqDescriptor};
use crate::subtensor::signing_transaction::tests::{Era, Signing};

const SEED: ShieldEncryptSeed =
    ShieldEncryptSeed { encapsulation_seed: [0x65; 32], nonce: [0x87; 24] };

const ZERO_COMMIT: PqCommitment = PqCommitment { bytes: [0; 64] };

const ZERO_DESC: PqDescriptor = PqDescriptor { bytes: [0; 66] };

const STATELESS_AUTH: SigningPqAuthority = SigningPqAuthority {
    trusted: PqAuthority { generation: 0, descriptor: ZERO_DESC, expected_commitment: ZERO_COMMIT },
    proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
    kind: profile::SIGNING_AUTHORITY_STATELESS_FIXED,
};

fn derive_fixed(
    seed_byte: u8,
) -> (authorization::pq_descriptor::FixedAccount, Box<MlDsa65PublicKey>, Box<MlDsa65SecretKey>) {
    let mut master = authorization::MasterSeed::ZERO;
    master.fill(&[seed_byte; 32]);
    let mut scratch = Box::new(KeygenScratch::EMPTY);
    let mut pk_bytes = Box::new([0_u8; 1_952]);
    let mut sk_key = Box::new(bittensor_crypto::mldsa::SigningKey::ZERO);
    let fixed =
        mldsa::derive_fixed_account(&master, &mut scratch, &mut pk_bytes, &mut sk_key).unwrap();
    let pk = Box::new(MlDsa65PublicKey { bytes: *pk_bytes });
    let sk = Box::new(MlDsa65SecretKey { bytes: *sk_key.expose_secret() });
    (fixed, pk, sk)
}

/// Initializes a Shield transaction with explicit modes over an aligned carrier.
///
/// # Safety
///
/// Every slice inside `outer` must remain readable for the lifetime of the returned handle.
unsafe fn init_for_carrier(
    inner: &Signing,
    outer: &ShieldOuterTransactionInput,
    inner_mode: u32,
    outer_mode: u32,
) -> (Vec<u64>, ShieldTransactionMeasurement, Option<NonNull<ShieldTransaction>>) {
    let mut measured = bind::tests::UNTOUCHED;
    // SAFETY: measuring call with empty workspace and null out_transaction.
    let probe = unsafe {
        bind::bt_shield_transaction_init_for(
            inner.handle(),
            Some(NonNull::from(outer)),
            inner_mode,
            outer_mode,
            bind::tests::NO_WORKSPACE,
            Some(NonNull::from(&mut measured)),
            None,
        )
    };
    assert_eq!(probe, Status::InsufficientWorkspace);
    let mut workspace = alloc::vec![0_u64; measured.workspace.div_ceil(8)];
    let mut handle = None;
    let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: measured.workspace };
    // SAFETY: distinct aligned buffers; caller upholds `outer` slice lifetimes.
    let bound = unsafe {
        bind::bt_shield_transaction_init_for(
            inner.handle(),
            Some(NonNull::from(outer)),
            inner_mode,
            outer_mode,
            room,
            Some(NonNull::from(&mut measured)),
            Some(NonNull::from(&mut handle)),
        )
    };
    assert_eq!(bound, Status::Ok);
    (workspace, measured, handle)
}

fn init_for(
    inner: &Signing,
    outer: &mut OuterValues,
    inner_mode: u32,
    outer_mode: u32,
) -> (Vec<u64>, ShieldTransactionMeasurement, Option<NonNull<ShieldTransaction>>) {
    let carrier = outer.carrier();
    // SAFETY: `outer` owns every slice backing `carrier` for the caller's borrow.
    unsafe { init_for_carrier(inner, &carrier, inner_mode, outer_mode) }
}

fn derive_rotating_key(
    master: &authorization::MasterSeed,
    generation: u64,
) -> (Box<MlDsa65PublicKey>, Box<MlDsa65SecretKey>, [u8; 64]) {
    let mut kg = Box::new(KeygenScratch::EMPTY);
    let mut seed = authorization::DerivedSeed::ZERO;
    mldsa::derive_seed(master, MlDsaProfile::Rotating, 0, generation, &mut seed).unwrap();
    let mut pk_bytes = Box::new([0_u8; 1_952]);
    let mut sk_bytes = Box::new([0_u8; 4_032]);
    bittensor_crypto::mldsa::keygen_from_seed(
        seed.expose_secret(),
        &mut kg,
        &mut pk_bytes,
        &mut sk_bytes,
    );
    let commit = mldsa::commitment_bytes(&pk_bytes);
    (
        Box::new(MlDsa65PublicKey { bytes: *pk_bytes }),
        Box::new(MlDsa65SecretKey { bytes: *sk_bytes }),
        commit,
    )
}

#[test]
fn shield_mldsa65_fixed_end_to_end_and_in_place_overlap() {
    let (fixed, pk, sk) = derive_fixed(0x31);
    let account = AccountId32 { bytes: fixed.descriptor.account_id() };
    let mut outer = OuterValues::vector(&account);
    let inner = bind::tests::inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        Era::Immortal,
        &outer,
    );
    let (workspace, measured, handle) = init_for(
        &inner,
        &mut outer,
        bounds::AUTHORIZATION_MLDSA65_FIXED,
        bounds::AUTHORIZATION_MLDSA65_FIXED,
    );
    assert!(measured.final_extrinsic_max > 12_000);

    let sign_input = MlDsa65SigningInput {
        generation: 0,
        next_commitment: PqCommitment { bytes: *fixed.descriptor.initial_commitment() },
        randomness: MlDsa65Randomness { bytes: [0x11; 32] },
    };
    let mut sign_scratch = alloc::vec![0x5A_u32; crate::crypto::mldsa::SIGN_SCRATCH_BYTES / 4];
    let mut inner_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // Wrong profile (rotating=4) on fixed handle must fail atomically.
    // SAFETY: distinct buffers.
    let wrong_profile = unsafe {
        bt_shield_transaction_inner_mldsa65_sign(
            handle,
            4,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&sign_input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *inner_addr)),
        )
    };
    assert_eq!(wrong_profile, Status::InvalidArgument);

    // SAFETY: distinct buffers; profile 5 matches AUTHORIZATION_MLDSA65_FIXED.
    let st_in_sign = unsafe {
        bt_shield_transaction_inner_mldsa65_sign(
            handle,
            5,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&sign_input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *inner_addr)),
        )
    };
    assert_eq!(st_in_sign, Status::Ok);
    assert!(sign_scratch.iter().all(|&word| word == 0));

    // Classical encrypt export must reject an ML-DSA-65 handle.
    let dummy_ed = Ed25519Signature { bytes: [0; 64] };
    let mut dummy_enc = None;
    let mut shield_scratch = alloc::vec![0_u64; crate::shield::SHIELD_SCRATCH_BYTES / 8];
    // SAFETY: distinct buffers.
    let cross_mode = unsafe {
        seal::bt_shield_transaction_ed25519_encrypt(
            handle,
            Some(NonNull::from(&dummy_ed)),
            Some(NonNull::from(&SEED)),
            Scratch {
                ptr: shield_scratch.as_mut_ptr().cast(),
                len: crate::shield::SHIELD_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut dummy_enc)),
        )
    };
    assert_eq!(cross_mode, Status::InvalidArgument);
    assert!(dummy_enc.is_none());

    // Tampered signature fails verification, wipes scratch, and keeps handle usable.
    let mut verify_scratch = alloc::vec![0x5A_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];
    let mut bad_addr = inner_addr.clone();
    bad_addr.bytes[5_366] ^= 1;
    let mut encrypted = None;
    // SAFETY: distinct buffers.
    let bad_enc = unsafe {
        bt_shield_transaction_mldsa65_encrypt(
            handle,
            Some(NonNull::from(&*bad_addr)),
            Some(NonNull::from(&STATELESS_AUTH)),
            Some(NonNull::from(&SEED)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut encrypted)),
        )
    };
    assert_eq!(bad_enc, Status::CryptoVerificationFailed);
    assert!(encrypted.is_none());
    assert!(verify_scratch.iter().all(|&word| word == 0));

    // Valid encrypt seals inner MultiAddress::Raw extrinsic into outer call.
    // SAFETY: distinct buffers.
    let ok_enc = unsafe {
        bt_shield_transaction_mldsa65_encrypt(
            handle,
            Some(NonNull::from(&*inner_addr)),
            Some(NonNull::from(&STATELESS_AUTH)),
            Some(NonNull::from(&SEED)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut encrypted)),
        )
    };
    assert_eq!(ok_enc, Status::Ok);
    assert!(encrypted.is_some());
    assert!(verify_scratch.iter().all(|&word| word == 0));

    // Sign outer payload and verify sizing probe + disjoint encode + consumption.
    let mut outer_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: distinct buffers.
    let st_out_sign = unsafe {
        bt_shield_encrypted_transaction_outer_mldsa65_sign(
            encrypted,
            5,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&sign_input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *outer_addr)),
        )
    };
    assert_eq!(st_out_sign, Status::Ok);
    assert!(sign_scratch.iter().all(|&word| word == 0));

    let mut exact = 0_usize;
    // SAFETY: sizing probe with empty output writes exact length.
    let probe_st = unsafe {
        bt_shield_encrypted_transaction_mldsa65_in_place_encode(
            encrypted,
            Some(NonNull::from(&*outer_addr)),
            Some(NonNull::from(&STATELESS_AUTH)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            bind::tests::NO_WORKSPACE,
            Some(NonNull::from(&mut exact)),
        )
    };
    assert_eq!(probe_st, Status::OutputTooSmall);
    assert!(exact > 11_000 && exact <= measured.final_extrinsic_max);

    // Reject output overlapping retained workspace before consuming.
    let mut untouched = 0x5A_usize;
    // SAFETY: workspace overlap must fail atomically.
    let overlap_ws = unsafe {
        bt_shield_encrypted_transaction_mldsa65_in_place_encode(
            encrypted,
            Some(NonNull::from(&*outer_addr)),
            Some(NonNull::from(&STATELESS_AUTH)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            MutSlice { ptr: workspace.as_ptr().cast_mut().cast(), len: exact },
            Some(NonNull::from(&mut untouched)),
        )
    };
    assert_eq!((overlap_ws, untouched), (Status::OverlappingRanges, 0x5A));

    let mut disjoint_out = alloc::vec![signing_transaction::tests::MARKER; exact];
    let mut written = 0_usize;
    // SAFETY: distinct buffers.
    let ok_final = unsafe {
        bt_shield_encrypted_transaction_mldsa65_in_place_encode(
            encrypted,
            Some(NonNull::from(&*outer_addr)),
            Some(NonNull::from(&STATELESS_AUTH)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            MutSlice { ptr: disjoint_out.as_mut_ptr(), len: disjoint_out.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((ok_final, written), (Status::Ok, exact));
    assert!(verify_scratch.iter().all(|&word| word == 0));

    // Consumed handle rejects reuse.
    let mut acct_out = AccountId32 { bytes: [0; 32] };
    // SAFETY: consumed handle returns `Consumed`.
    let consumed_st = unsafe {
        view::bt_shield_transaction_outer_account(handle, Some(NonNull::from(&mut acct_out)))
    };
    assert_eq!(consumed_st, Status::Consumed);

    assert_outer_in_place_over_extension(&account, &sk, &pk, &sign_input, &disjoint_out);
}

fn assert_outer_in_place_over_extension(
    account: &AccountId32,
    sk: &MlDsa65SecretKey,
    pk: &MlDsa65PublicKey,
    sign_input: &MlDsa65SigningInput,
    expected: &[u8],
) {
    let mut outer = OuterValues::vector(account);
    let inner = bind::tests::inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        account,
        Era::Immortal,
        &outer,
    );
    let mut shared_buf = alloc::vec![signing_transaction::tests::MARKER; expected.len()];
    let ext_len = outer.extension().len();
    let ext_offset = 64_usize;
    shared_buf[ext_offset..ext_offset + ext_len].copy_from_slice(outer.extension());
    let mut carrier = outer.carrier();
    carrier.extension = Slice { ptr: shared_buf.as_ptr().wrapping_add(ext_offset), len: ext_len };
    // SAFETY: `outer` and `shared_buf` stay alive until the handle is consumed below.
    let (_ws, _measured, handle) = unsafe {
        init_for_carrier(
            &inner,
            &carrier,
            bounds::AUTHORIZATION_MLDSA65_FIXED,
            bounds::AUTHORIZATION_MLDSA65_FIXED,
        )
    };
    let mut sign_scratch = alloc::vec![0_u32; crate::crypto::mldsa::SIGN_SCRATCH_BYTES / 4];
    let mut verify_scratch = alloc::vec![0_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];
    let mut inner_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    let mut outer_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    let mut encrypted = None;
    // SAFETY: distinct buffers for inner signing.
    let inner_sign_status = unsafe {
        bt_shield_transaction_inner_mldsa65_sign(
            handle,
            5,
            Some(NonNull::from(sk)),
            Some(NonNull::from(pk)),
            Some(NonNull::from(sign_input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *inner_addr)),
        )
    };
    assert_eq!(inner_sign_status, Status::Ok);
    // SAFETY: distinct buffers for inner encryption.
    let encrypt_status = unsafe {
        bt_shield_transaction_mldsa65_encrypt(
            handle,
            Some(NonNull::from(&*inner_addr)),
            Some(NonNull::from(&STATELESS_AUTH)),
            Some(NonNull::from(&SEED)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut encrypted)),
        )
    };
    assert_eq!(encrypt_status, Status::Ok);
    // SAFETY: distinct buffers for outer signing.
    let outer_sign_status = unsafe {
        bt_shield_encrypted_transaction_outer_mldsa65_sign(
            encrypted,
            5,
            Some(NonNull::from(sk)),
            Some(NonNull::from(pk)),
            Some(NonNull::from(sign_input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *outer_addr)),
        )
    };
    assert_eq!(outer_sign_status, Status::Ok);
    let mut written = 0_usize;
    // SAFETY: `shared_buf` intentionally overlaps the consumed outer `extension` bytes.
    let st = unsafe {
        bt_shield_encrypted_transaction_mldsa65_in_place_encode(
            encrypted,
            Some(NonNull::from(&*outer_addr)),
            Some(NonNull::from(&STATELESS_AUTH)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            MutSlice { ptr: shared_buf.as_mut_ptr(), len: shared_buf.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((st, written), (Status::Ok, expected.len()));
    assert_eq!(shared_buf, expected);
}

#[test]
fn shield_mldsa65_rotating_trusted_and_mixed_classical_outer_complete() {
    // Rotating ML-DSA-65 inner + classical Ed25519 outer.
    let mut master = authorization::MasterSeed::ZERO;
    master.fill(&[0x44; 32]);
    let mut kg = Box::new(KeygenScratch::EMPTY);
    let mut seed = authorization::DerivedSeed::ZERO;
    mldsa::derive_seed(&master, MlDsaProfile::Rotating, 0, 0, &mut seed).unwrap();
    let mut pk_bytes = Box::new([0_u8; 1_952]);
    let mut sk_bytes = Box::new([0_u8; 4_032]);
    bittensor_crypto::mldsa::keygen_from_seed(
        seed.expose_secret(),
        &mut kg,
        &mut pk_bytes,
        &mut sk_bytes,
    );
    let pk = Box::new(MlDsa65PublicKey { bytes: *pk_bytes });
    let sk = Box::new(MlDsa65SecretKey { bytes: *sk_bytes });
    let mut commit = [0_u8; 64];
    mldsa::commitment(&pk.bytes, &mut commit);
    let desc = authorization::pq_descriptor::PqDescriptor::try_new(
        authorization::pq_descriptor::PqProfile::MlDsaRotating,
        &commit,
    )
    .unwrap();
    let inner_account = AccountId32 { bytes: desc.account_id() };
    let mut ed_seed = ed25519::Seed::ZERO;
    ed_seed.fill(&[0x77; 32]);
    let outer_account = AccountId32 { bytes: ed_seed.public_key().bytes };

    let mut outer = OuterValues::vector(&outer_account);
    let inner = bind::tests::inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &inner_account,
        Era::Immortal,
        &outer,
    );
    let (_ws, measured, handle) = init_for(
        &inner,
        &mut outer,
        bounds::AUTHORIZATION_MLDSA65_ROTATING,
        bounds::AUTHORIZATION_CLASSICAL_ED25519,
    );
    let sign_input = MlDsa65SigningInput {
        generation: 0,
        next_commitment: PqCommitment { bytes: [0x99; 64] },
        randomness: MlDsa65Randomness { bytes: [0x22; 32] },
    };
    let mut sign_scratch = alloc::vec![0_u32; crate::crypto::mldsa::SIGN_SCRATCH_BYTES / 4];
    let mut verify_scratch = alloc::vec![0_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];
    let mut inner_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: distinct aligned buffers.
    let st_sign = unsafe {
        bt_shield_transaction_inner_mldsa65_sign(
            handle,
            4,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&sign_input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *inner_addr)),
        )
    };
    assert_eq!(st_sign, Status::Ok);

    let trusted_auth = SigningPqAuthority {
        trusted: PqAuthority {
            generation: 0,
            descriptor: PqDescriptor { bytes: desc.encode() },
            expected_commitment: PqCommitment { bytes: commit },
        },
        proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        kind: profile::SIGNING_AUTHORITY_TRUSTED,
    };
    let mut encrypted = None;
    // SAFETY: distinct aligned buffers.
    let st_enc = unsafe {
        bt_shield_transaction_mldsa65_encrypt(
            handle,
            Some(NonNull::from(&*inner_addr)),
            Some(NonNull::from(&trusted_auth)),
            Some(NonNull::from(&SEED)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut encrypted)),
        )
    };
    assert_eq!(st_enc, Status::Ok);

    // Outer ML-DSA-65 sign must reject a classical-Ed25519 outer handle.
    let mut outer_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: distinct buffers.
    let wrong_outer = unsafe {
        bt_shield_encrypted_transaction_outer_mldsa65_sign(
            encrypted,
            4,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&sign_input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *outer_addr)),
        )
    };
    assert_eq!(wrong_outer, Status::InvalidArgument);

    // Classical Ed25519 outer encode completes the mixed Shield transaction!
    let mut outer_msg = [0_u8; 256];
    let mut outer_msg_len = 0_usize;
    // SAFETY: distinct buffers.
    let st_msg = unsafe {
        seal::bt_shield_encrypted_transaction_outer_signing_message_encode(
            encrypted,
            MutSlice { ptr: outer_msg.as_mut_ptr(), len: outer_msg.len() },
            Some(NonNull::from(&mut outer_msg_len)),
        )
    };
    assert_eq!(st_msg, Status::Ok);
    let ed_sig =
        Ed25519Signature { bytes: ed_seed.sign(&outer_msg[..outer_msg_len]).unwrap().bytes };
    let mut final_out =
        alloc::vec![signing_transaction::tests::MARKER; measured.final_extrinsic_max];
    let mut final_len = 0_usize;
    // SAFETY: distinct buffers.
    let st_fin = unsafe {
        seal::bt_shield_encrypted_transaction_ed25519_in_place_encode(
            encrypted,
            Some(NonNull::from(&ed_sig)),
            MutSlice { ptr: final_out.as_mut_ptr(), len: final_out.len() },
            Some(NonNull::from(&mut final_len)),
        )
    };
    assert_eq!(st_fin, Status::Ok);
    assert!(final_len > 6_000 && final_len <= measured.final_extrinsic_max);
}

#[test]
fn shield_init_for_enforces_modes_held_signing_and_classical_messages() {
    let (fixed, pk, sk) = derive_fixed(0x37);
    let account = AccountId32 { bytes: fixed.descriptor.account_id() };
    let mut outer = OuterValues::vector(&account);
    let inner = bind::tests::inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        Era::Immortal,
        &outer,
    );
    let carrier = outer.carrier();
    let mut measured = bind::tests::UNTOUCHED;
    // Unimplemented retained modes (Hashed / Falcon) and same-account mismatched modes fail.
    for (in_m, out_m) in [
        (bounds::AUTHORIZATION_HASHED_SR25519, bounds::AUTHORIZATION_HASHED_SR25519),
        (bounds::AUTHORIZATION_FALCON512_FIXED, bounds::AUTHORIZATION_FALCON512_FIXED),
        (bounds::AUTHORIZATION_MLDSA65_FIXED, bounds::AUTHORIZATION_MLDSA65_ROTATING),
        (bounds::AUTHORIZATION_MLDSA65_FIXED, bounds::AUTHORIZATION_CLASSICAL_ED25519),
    ] {
        // SAFETY: measuring call with distinct pointers.
        let status = unsafe {
            bind::bt_shield_transaction_init_for(
                inner.handle(),
                Some(NonNull::from(&carrier)),
                in_m,
                out_m,
                bind::tests::NO_WORKSPACE,
                Some(NonNull::from(&mut measured)),
                None,
            )
        };
        assert_eq!(status, Status::InvalidArgument);
    }

    let (_ws, _m, handle) = init_for(
        &inner,
        &mut outer,
        bounds::AUTHORIZATION_MLDSA65_FIXED,
        bounds::AUTHORIZATION_MLDSA65_FIXED,
    );
    // Original `SigningTransaction` is now held by Shield and must reject ML-DSA-65 signing.
    let sign_input = MlDsa65SigningInput {
        generation: 0,
        next_commitment: PqCommitment { bytes: *fixed.descriptor.initial_commitment() },
        randomness: MlDsa65Randomness { bytes: [0x15; 32] },
    };
    let mut sign_scratch = alloc::vec![0_u32; crate::crypto::mldsa::SIGN_SCRATCH_BYTES / 4];
    let mut addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: distinct buffers; `inner` is held by Shield.
    let held_status = unsafe {
        signing_transaction::mldsa::bt_subtensor_signing_transaction_mldsa65_sign(
            inner.handle(),
            5,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&sign_input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *addr)),
        )
    };
    assert_eq!(held_status, Status::InvalidArgument);

    // Classical inner signing-message export rejects an ML-DSA-65 inner handle.
    let mut message = [0_u8; 256];
    let mut msg_len = 0_usize;
    // SAFETY: distinct buffers.
    let in_msg = unsafe {
        view::bt_shield_transaction_inner_signing_message_encode(
            handle,
            MutSlice { ptr: message.as_mut_ptr(), len: message.len() },
            Some(NonNull::from(&mut msg_len)),
        )
    };
    assert_eq!(in_msg, Status::InvalidArgument);

    // Seal inner, then verify classical outer signing-message export rejects ML-DSA-65 outer.
    // SAFETY: distinct buffers.
    let ok_in = unsafe {
        bt_shield_transaction_inner_mldsa65_sign(
            handle,
            5,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&sign_input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *addr)),
        )
    };
    assert_eq!(ok_in, Status::Ok);
    let mut verify_scratch = alloc::vec![0_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];
    let mut encrypted = None;
    // SAFETY: distinct buffers.
    let ok_enc = unsafe {
        bt_shield_transaction_mldsa65_encrypt(
            handle,
            Some(NonNull::from(&*addr)),
            Some(NonNull::from(&STATELESS_AUTH)),
            Some(NonNull::from(&SEED)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut encrypted)),
        )
    };
    assert_eq!(ok_enc, Status::Ok);
    // SAFETY: distinct buffers.
    let out_msg = unsafe {
        seal::bt_shield_encrypted_transaction_outer_signing_message_encode(
            encrypted,
            MutSlice { ptr: message.as_mut_ptr(), len: message.len() },
            Some(NonNull::from(&mut msg_len)),
        )
    };
    assert_eq!(out_msg, Status::InvalidArgument);
}

#[test]
fn shield_mldsa65_same_account_rotating_enforces_successor_authority() {
    let mut master = authorization::MasterSeed::ZERO;
    master.fill(&[0x53; 32]);
    let (pk0, sk0, c0) = derive_rotating_key(&master, 0);
    let (pk1, sk1, c1) = derive_rotating_key(&master, 1);
    let (_, _, c2) = derive_rotating_key(&master, 2);
    let desc = authorization::pq_descriptor::PqDescriptor::try_new(
        authorization::pq_descriptor::PqProfile::MlDsaRotating,
        &c0,
    )
    .unwrap();
    let account = AccountId32 { bytes: desc.account_id() };
    let mut outer = OuterValues::vector(&account);
    let inner = bind::tests::inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        Era::Immortal,
        &outer,
    );
    let (_ws, measured, handle) = init_for(
        &inner,
        &mut outer,
        bounds::AUTHORIZATION_MLDSA65_ROTATING,
        bounds::AUTHORIZATION_MLDSA65_ROTATING,
    );
    let mut sign_scratch = alloc::vec![0_u32; crate::crypto::mldsa::SIGN_SCRATCH_BYTES / 4];
    let mut verify_scratch = alloc::vec![0_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];

    // Inner uses generation 1 (c1 -> c2), matching outer's post-execution state.
    let inner_in = MlDsa65SigningInput {
        generation: 1,
        next_commitment: PqCommitment { bytes: c2 },
        randomness: MlDsa65Randomness { bytes: [0x21; 32] },
    };
    let mut inner_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: distinct buffers.
    let st_is = unsafe {
        bt_shield_transaction_inner_mldsa65_sign(
            handle,
            4,
            Some(NonNull::from(&*sk1)),
            Some(NonNull::from(&*pk1)),
            Some(NonNull::from(&inner_in)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *inner_addr)),
        )
    };
    assert_eq!(st_is, Status::Ok);
    let inner_auth = SigningPqAuthority {
        trusted: PqAuthority {
            generation: 1,
            descriptor: PqDescriptor { bytes: desc.encode() },
            expected_commitment: PqCommitment { bytes: c1 },
        },
        proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        kind: profile::SIGNING_AUTHORITY_TRUSTED,
    };
    let mut encrypted = None;
    // SAFETY: distinct buffers.
    let st_enc = unsafe {
        bt_shield_transaction_mldsa65_encrypt(
            handle,
            Some(NonNull::from(&*inner_addr)),
            Some(NonNull::from(&inner_auth)),
            Some(NonNull::from(&SEED)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut encrypted)),
        )
    };
    assert_eq!(st_enc, Status::Ok);

    // Outer using same generation 1 as inner MUST be rejected by successor validation.
    let mut bad_outer_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: distinct buffers.
    let st_bad_sign = unsafe {
        bt_shield_encrypted_transaction_outer_mldsa65_sign(
            encrypted,
            4,
            Some(NonNull::from(&*sk1)),
            Some(NonNull::from(&*pk1)),
            Some(NonNull::from(&inner_in)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *bad_outer_addr)),
        )
    };
    assert_eq!(st_bad_sign, Status::Ok);
    let mut out_buf = alloc::vec![0_u8; measured.final_extrinsic_max];
    let mut written = 0_usize;
    // SAFETY: distinct buffers; same generation on outer and inner must fail atomically.
    let st_bad_fin = unsafe {
        bt_shield_encrypted_transaction_mldsa65_in_place_encode(
            encrypted,
            Some(NonNull::from(&*bad_outer_addr)),
            Some(NonNull::from(&inner_auth)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            MutSlice { ptr: out_buf.as_mut_ptr(), len: out_buf.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!((st_bad_fin, written), (Status::ShieldValidityMismatch, 0));

    // Outer using generation 0 (c0 -> c1) succeeds because outer->inner is a valid rotation.
    let outer_in = MlDsa65SigningInput {
        generation: 0,
        next_commitment: PqCommitment { bytes: c1 },
        randomness: MlDsa65Randomness { bytes: [0x22; 32] },
    };
    let mut outer_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: distinct buffers.
    let st_good_sign = unsafe {
        bt_shield_encrypted_transaction_outer_mldsa65_sign(
            encrypted,
            4,
            Some(NonNull::from(&*sk0)),
            Some(NonNull::from(&*pk0)),
            Some(NonNull::from(&outer_in)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *outer_addr)),
        )
    };
    assert_eq!(st_good_sign, Status::Ok);
    let outer_auth = SigningPqAuthority {
        trusted: PqAuthority {
            generation: 0,
            descriptor: PqDescriptor { bytes: desc.encode() },
            expected_commitment: PqCommitment { bytes: c0 },
        },
        proof_nodes: SliceSlice { ptr: ptr::null(), len: 0 },
        kind: profile::SIGNING_AUTHORITY_TRUSTED,
    };
    // SAFETY: distinct buffers.
    let st_good_fin = unsafe {
        bt_shield_encrypted_transaction_mldsa65_in_place_encode(
            encrypted,
            Some(NonNull::from(&*outer_addr)),
            Some(NonNull::from(&outer_auth)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            MutSlice { ptr: out_buf.as_mut_ptr(), len: out_buf.len() },
            Some(NonNull::from(&mut written)),
        )
    };
    assert_eq!(st_good_fin, Status::Ok);
    assert!(written > 11_000 && written <= measured.final_extrinsic_max);
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C outputs under Miri")]
fn shield_mldsa65_accepts_uninit_outputs_and_rejects_classical_handle() {
    let (fixed, pk, sk) = derive_fixed(0x39);
    let account = AccountId32 { bytes: fixed.descriptor.account_id() };
    let mut outer = OuterValues::vector(&account);
    let inner_classical = bind::tests::inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        Era::Immortal,
        &outer,
    );
    let classical = bind::tests::Shielded::bound(&inner_classical, &mut outer);
    let input = MlDsa65SigningInput {
        generation: 0,
        next_commitment: PqCommitment { bytes: *fixed.descriptor.initial_commitment() },
        randomness: MlDsa65Randomness { bytes: [0x17; 32] },
    };
    let mut sign_scratch = alloc::vec![
        mem::MaybeUninit::<u32>::uninit();
        crate::crypto::mldsa::SIGN_SCRATCH_BYTES / 4
    ];
    let mut out_addr = Box::new(mem::MaybeUninit::<MlDsa65SignerAddress>::uninit());
    // SAFETY: classical handle must reject ML-DSA-65 inner sign before reading keys.
    let rejected = unsafe {
        bt_shield_transaction_inner_mldsa65_sign(
            classical.handle(),
            5,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            NonNull::new(out_addr.as_mut_ptr()),
        )
    };
    assert_eq!(rejected, Status::InvalidArgument);

    // Exercise a full successful ML-DSA-65 inner sign with uninitialized scratch and output.
    let inner_pq = bind::tests::inner_of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &account,
        Era::Immortal,
        &outer,
    );
    let (_ws, _measured, handle) = init_for(
        &inner_pq,
        &mut outer,
        bounds::AUTHORIZATION_MLDSA65_FIXED,
        bounds::AUTHORIZATION_MLDSA65_FIXED,
    );
    // SAFETY: distinct buffers; `sign_scratch` and `out_addr` are uninitialized before the call.
    let signed = unsafe {
        bt_shield_transaction_inner_mldsa65_sign(
            handle,
            5,
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&*pk)),
            Some(NonNull::from(&input)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            NonNull::new(out_addr.as_mut_ptr()),
        )
    };
    assert_eq!(signed, Status::Ok);
    // SAFETY: initialized on `Ok`.
    let signed_addr = unsafe { out_addr.assume_init() };
    let mut verify_scratch = alloc::vec![
        mem::MaybeUninit::<u32>::uninit();
        crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4
    ];
    let mut out_encrypted =
        mem::MaybeUninit::<Option<NonNull<ShieldEncryptedTransaction>>>::uninit();
    // SAFETY: distinct buffers; `verify_scratch` and `out_encrypted` start uninitialized.
    let encrypted = unsafe {
        bt_shield_transaction_mldsa65_encrypt(
            handle,
            Some(NonNull::from(&*signed_addr)),
            Some(NonNull::from(&STATELESS_AUTH)),
            Some(NonNull::from(&SEED)),
            Scratch {
                ptr: verify_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
            NonNull::new(out_encrypted.as_mut_ptr()),
        )
    };
    assert_eq!(encrypted, Status::Ok);
    // SAFETY: initialized on `Ok`.
    assert!(unsafe { out_encrypted.assume_init() }.is_some());
}
