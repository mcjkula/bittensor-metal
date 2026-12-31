//! Unit and `MaybeUninit` Miri tests for Subtensor Release 499 authorization C exports.

extern crate alloc;

use alloc::boxed::Box;
use alloc::{format, vec};
use core::mem;
use core::ptr::NonNull;

use crate::crypto::account_ids::AccountId32;
use crate::crypto::ed25519::{self, Ed25519PublicKey, Ed25519Seed, Ed25519Signature};
use crate::crypto::falcon::{
    Falcon512PublicKey, Falcon512SecretKey, Falcon1024PublicKey, Falcon1024SecretKey, FalconSeed,
};
use crate::crypto::mldsa::{MlDsa65PublicKey, MlDsa65Randomness, MlDsa65SecretKey, MlDsa65Seed};
use crate::crypto::sr25519::{
    self, Sr25519Keypair, Sr25519MiniSecret, Sr25519PublicKey, Sr25519Signature,
    Sr25519SigningEntropy,
};
use crate::runtime::RuntimeTransaction;
use crate::slice::{Scratch, Slice};
use crate::status::Status;
use crate::subtensor::authorization::{
    Falcon512SignerAddress, FalconRandomness, HashedCommitment, HashedDescriptor,
    HashedMessageEnvelope, HashedSignerAddress, HashedSigningAuthority, HashedVerifyAuthority,
    MlDsa65SignerAddress, PqAuthority, PqCommitment, PqDescriptor, PqSignRequest,
    SubtensorDerivedSeed, SubtensorMasterSeed, falcon, hashed, message, mldsa, receiving,
};

const fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

fn hashed_descriptor(scheme: u8, commit: &HashedCommitment) -> HashedDescriptor {
    let mut bytes = [0_u8; 34];
    bytes[0] = 1;
    bytes[1] = scheme;
    for (destination, source) in bytes.iter_mut().skip(2).zip(commit.bytes.iter()) {
        *destination = *source;
    }
    HashedDescriptor { bytes }
}

fn pq_descriptor(profile: u8, commit: &PqCommitment) -> PqDescriptor {
    let mut bytes = [0_u8; 66];
    bytes[0] = 2;
    bytes[1] = profile;
    for (destination, source) in bytes.iter_mut().skip(2).zip(commit.bytes.iter()) {
        *destination = *source;
    }
    PqDescriptor { bytes }
}

#[test]
fn authorization_secret_carriers_redact_debug() {
    let master = SubtensorMasterSeed { bytes: [0xAB; 32] };
    let derived = SubtensorDerivedSeed { bytes: [0xCD; 32] };
    let rnd = FalconRandomness { bytes: [0xEF; 32] };
    assert_eq!(format!("{master:?}"), "SubtensorMasterSeed(<redacted>)");
    assert_eq!(format!("{derived:?}"), "SubtensorDerivedSeed(<redacted>)");
    assert_eq!(format!("{rnd:?}"), "FalconRandomness(<redacted>)");
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller outputs under Miri")]
fn hashed_v1_sr25519_and_receiving_round_trip_with_uninit_outputs() {
    let master = SubtensorMasterSeed { bytes: [0x42; 32] };
    let mut seed0_uninit = mem::MaybeUninit::<SubtensorDerivedSeed>::uninit();
    // SAFETY: buffers are distinct.
    let st = unsafe {
        hashed::bt_subtensor_hashed_v1_derive_seed(
            Some(NonNull::from(&master)),
            1,
            0,
            NonNull::new(seed0_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(st, Status::Ok);
    // SAFETY: initialized above.
    let seed0 = unsafe { seed0_uninit.assume_init() };
    let mini = Sr25519MiniSecret { bytes: seed0.bytes };
    let mut kp = Sr25519Keypair { bytes: [0; 96] };
    let mut pk = Sr25519PublicKey { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let st_kp = unsafe {
        sr25519::bt_crypto_sr25519_keypair_from_mini_secret(
            Some(NonNull::from(&mini)),
            Some(NonNull::from(&mut kp)),
        )
    };
    assert_eq!(st_kp, Status::Ok);
    // SAFETY: buffers are distinct.
    let st_pk = unsafe {
        sr25519::bt_crypto_sr25519_public_key(
            Some(NonNull::from(&kp)),
            Some(NonNull::from(&mut pk)),
        )
    };
    assert_eq!(st_pk, Status::Ok);

    let mut commit_uninit = mem::MaybeUninit::<HashedCommitment>::uninit();
    // SAFETY: buffers are distinct.
    let st_c = unsafe {
        hashed::bt_subtensor_hashed_v1_commitment(
            1,
            Some(NonNull::from(&pk.bytes)),
            NonNull::new(commit_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(st_c, Status::Ok);
    // SAFETY: initialized above.
    let commit = unsafe { commit_uninit.assume_init() };

    let mut acct_uninit = mem::MaybeUninit::<AccountId32>::uninit();
    // SAFETY: buffers are distinct.
    let st_a = unsafe {
        hashed::bt_subtensor_hashed_v1_account_id(
            1,
            Some(NonNull::from(&commit)),
            NonNull::new(acct_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(st_a, Status::Ok);
    // SAFETY: initialized above.
    let acct = unsafe { acct_uninit.assume_init() };
    verify_hashed_sr25519_sign_and_receiving(&master, &kp, &commit, &acct);
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller outputs under Miri")]
fn verify_hashed_sr25519_sign_and_receiving(
    master: &SubtensorMasterSeed,
    kp: &Sr25519Keypair,
    commit: &HashedCommitment,
    acct: &AccountId32,
) {
    let next_commit = HashedCommitment { bytes: [0x99; 32] };
    let sign_auth =
        HashedSigningAuthority { generation: 0, account: *acct, next_commitment: next_commit };
    let tx =
        RuntimeTransaction { call: lent(b"call"), extension: lent(b"ext"), implicit: lent(b"imp") };
    let entropy = Sr25519SigningEntropy { bytes: [0x11; 32] };
    let mut addr_uninit = mem::MaybeUninit::<HashedSignerAddress>::uninit();
    let mut sig_uninit = mem::MaybeUninit::<Sr25519Signature>::uninit();
    // SAFETY: buffers are distinct.
    let st_s = unsafe {
        hashed::bt_subtensor_hashed_v1_sign_sr25519(
            Some(NonNull::from(kp)),
            Some(NonNull::from(&sign_auth)),
            Some(NonNull::from(&tx)),
            Some(NonNull::from(&entropy)),
            NonNull::new(addr_uninit.as_mut_ptr()),
            NonNull::new(sig_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(st_s, Status::Ok);
    // SAFETY: initialized above.
    let addr = unsafe { addr_uninit.assume_init() };
    // SAFETY: initialized above.
    let sig = unsafe { sig_uninit.assume_init() };

    let desc = hashed_descriptor(1, commit);
    let verify_auth =
        HashedVerifyAuthority { generation: 0, descriptor: desc, expected_commitment: *commit };
    let mut out_next = mem::MaybeUninit::<HashedCommitment>::uninit();
    // SAFETY: buffers are distinct.
    let st_v = unsafe {
        hashed::bt_subtensor_hashed_v1_verify_sr25519(
            Some(NonNull::from(&addr)),
            Some(NonNull::from(&sig)),
            Some(NonNull::from(&tx)),
            Some(NonNull::from(&verify_auth)),
            NonNull::new(out_next.as_mut_ptr()),
        )
    };
    assert_eq!(st_v, Status::Ok);
    // SAFETY: initialized above.
    assert_eq!(unsafe { out_next.assume_init() }, next_commit);
    verify_hashed_receiving_and_sr25519_message(master, &desc, acct, &entropy);
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller outputs under Miri")]
fn verify_hashed_receiving_and_sr25519_message(
    master: &SubtensorMasterSeed,
    desc: &HashedDescriptor,
    acct: &AccountId32,
    entropy: &Sr25519SigningEntropy,
) {
    let mut recv_uninit = mem::MaybeUninit::<
        [u8; bittensor_subtensor::authorization::receiving::HASHED_ADDRESS_BYTES],
    >::uninit();
    // SAFETY: buffers are distinct.
    let st_re = unsafe {
        receiving::bt_subtensor_receiving_address_encode_hashed(
            Some(NonNull::from(desc)),
            NonNull::new(recv_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(st_re, Status::Ok);
    // SAFETY: initialized above.
    let recv = unsafe { recv_uninit.assume_init() };
    let mut desc_decoded = mem::MaybeUninit::<HashedDescriptor>::uninit();
    // SAFETY: buffers are distinct.
    let st_rd = unsafe {
        receiving::bt_subtensor_receiving_address_decode_hashed(
            lent(&recv),
            NonNull::new(desc_decoded.as_mut_ptr()),
        )
    };
    assert_eq!(st_rd, Status::Ok);
    // SAFETY: initialized above.
    assert_eq!(unsafe { desc_decoded.assume_init() }, *desc);

    let mut scratch_len = 0_usize;
    // SAFETY: `scratch_len` is writable.
    let st_sl = unsafe {
        message::bt_subtensor_hashed_message_scratch_len(
            b"hello-bthmsg".len(),
            Some(NonNull::from(&mut scratch_len)),
        )
    };
    assert_eq!(st_sl, Status::Ok);
    assert!(scratch_len <= 256);
    assert_eq!(message::bt_subtensor_hashed_message_scratch_align(), 1);
    // SAFETY: overflow rejected before write.
    let overflow_status = unsafe {
        message::bt_subtensor_hashed_message_scratch_len(
            usize::MAX,
            Some(NonNull::from(&mut scratch_len)),
        )
    };
    assert_eq!(overflow_status, Status::InvalidArgument);
    let mut scratch = [mem::MaybeUninit::<u8>::uninit(); 256];
    let mut env_uninit = mem::MaybeUninit::<HashedMessageEnvelope>::uninit();
    // SAFETY: buffers are distinct.
    let st_ms = unsafe {
        message::bt_subtensor_hashed_message_sign_sr25519(
            Some(NonNull::from(master)),
            1,
            lent(b"hello-bthmsg"),
            Some(NonNull::from(entropy)),
            Scratch { ptr: scratch.as_mut_ptr().cast(), len: scratch.len() },
            NonNull::new(env_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(st_ms, Status::Ok);
    // SAFETY: initialized above.
    let env = unsafe { env_uninit.assume_init() };
    // SAFETY: buffers are distinct.
    let st_mv = unsafe {
        message::bt_subtensor_hashed_message_verify_sr25519(
            Some(NonNull::from(&env)),
            Some(NonNull::from(acct)),
            lent(b"hello-bthmsg"),
            Scratch { ptr: scratch.as_mut_ptr().cast(), len: scratch.len() },
        )
    };
    assert_eq!(st_mv, Status::Ok);
}

#[test]
fn hashed_v1_ed25519_and_message_round_trip() {
    let master = SubtensorMasterSeed { bytes: [0x42; 32] };
    let mut derived = SubtensorDerivedSeed { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let st_d = unsafe {
        hashed::bt_subtensor_hashed_v1_derive_seed(
            Some(NonNull::from(&master)),
            3,
            0,
            Some(NonNull::from(&mut derived)),
        )
    };
    assert_eq!(st_d, Status::Ok);
    let ed_seed = Ed25519Seed { bytes: derived.bytes };
    let mut ed_pk = Ed25519PublicKey { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let st_pk = unsafe {
        ed25519::bt_crypto_ed25519_public_key_derive(
            Some(NonNull::from(&ed_seed)),
            Some(NonNull::from(&mut ed_pk)),
        )
    };
    assert_eq!(st_pk, Status::Ok);
    let mut commit = HashedCommitment { bytes: [0; 32] };
    let mut acct = AccountId32 { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let st_c = unsafe {
        hashed::bt_subtensor_hashed_v1_commitment(
            3,
            Some(NonNull::from(&ed_pk.bytes)),
            Some(NonNull::from(&mut commit)),
        )
    };
    assert_eq!(st_c, Status::Ok);
    // SAFETY: buffers are distinct.
    let st_a = unsafe {
        hashed::bt_subtensor_hashed_v1_account_id(
            3,
            Some(NonNull::from(&commit)),
            Some(NonNull::from(&mut acct)),
        )
    };
    assert_eq!(st_a, Status::Ok);
    verify_hashed_ed25519_sign_and_message(&master, &ed_seed, &commit, &acct);
}

fn verify_hashed_ed25519_sign_and_message(
    master: &SubtensorMasterSeed,
    ed_seed: &Ed25519Seed,
    commit: &HashedCommitment,
    acct: &AccountId32,
) {
    let next_commit = HashedCommitment { bytes: [0x99; 32] };
    let sign_auth =
        HashedSigningAuthority { generation: 0, account: *acct, next_commitment: next_commit };
    let tx =
        RuntimeTransaction { call: lent(b"call"), extension: lent(b"ext"), implicit: lent(b"imp") };
    let mut addr = HashedSignerAddress { bytes: [0; 106] };
    let mut sig = Ed25519Signature { bytes: [0; 64] };
    // SAFETY: buffers are distinct.
    let st_s = unsafe {
        hashed::bt_subtensor_hashed_v1_sign_ed25519(
            Some(NonNull::from(ed_seed)),
            Some(NonNull::from(&sign_auth)),
            Some(NonNull::from(&tx)),
            Some(NonNull::from(&mut addr)),
            Some(NonNull::from(&mut sig)),
        )
    };
    assert_eq!(st_s, Status::Ok);
    let verify_auth = HashedVerifyAuthority {
        generation: 0,
        descriptor: hashed_descriptor(3, commit),
        expected_commitment: *commit,
    };
    let mut out_next = HashedCommitment { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let st_v = unsafe {
        hashed::bt_subtensor_hashed_v1_verify_ed25519(
            Some(NonNull::from(&addr)),
            Some(NonNull::from(&sig)),
            Some(NonNull::from(&tx)),
            Some(NonNull::from(&verify_auth)),
            Some(NonNull::from(&mut out_next)),
        )
    };
    assert_eq!(st_v, Status::Ok);
    assert_eq!(out_next, next_commit);

    let mut scratch = [0_u8; 256];
    let mut env = HashedMessageEnvelope { bytes: [0; 138] };
    // SAFETY: buffers are distinct.
    let st_ms = unsafe {
        message::bt_subtensor_hashed_message_sign_ed25519(
            Some(NonNull::from(master)),
            1,
            lent(b"hello-ed"),
            Scratch { ptr: scratch.as_mut_ptr(), len: scratch.len() },
            Some(NonNull::from(&mut env)),
        )
    };
    assert_eq!(st_ms, Status::Ok);
    // SAFETY: buffers are distinct.
    let st_mv = unsafe {
        message::bt_subtensor_hashed_message_verify_ed25519(
            Some(NonNull::from(&env)),
            Some(NonNull::from(acct)),
            lent(b"hello-ed"),
            Scratch { ptr: scratch.as_mut_ptr(), len: scratch.len() },
        )
    };
    assert_eq!(st_mv, Status::Ok);
}

#[test]
fn pq_authorization_mldsa65_and_receiving_round_trip() {
    let master = SubtensorMasterSeed { bytes: [0x33; 32] };
    let mut m_derived = SubtensorDerivedSeed { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let st_d = unsafe {
        mldsa::bt_subtensor_mldsa65_derive_seed(
            Some(NonNull::from(&master)),
            4,
            0,
            0,
            Some(NonNull::from(&mut m_derived)),
        )
    };
    assert_eq!(st_d, Status::Ok);
    let mut kg_scratch = vec![0_u32; crate::crypto::mldsa::KEYGEN_SCRATCH_BYTES / 4];
    let mut m_pk = Box::new(MlDsa65PublicKey { bytes: [0; 1_952] });
    let mut m_sk = Box::new(MlDsa65SecretKey { bytes: [0; 4_032] });
    let m_seed = MlDsa65Seed { bytes: m_derived.bytes };
    // SAFETY: buffers are distinct.
    let st_kg = unsafe {
        crate::crypto::mldsa::bt_crypto_mldsa65_keygen(
            Some(NonNull::from(&m_seed)),
            Scratch {
                ptr: kg_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::KEYGEN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *m_pk)),
            Some(NonNull::from(&mut *m_sk)),
        )
    };
    assert_eq!(st_kg, Status::Ok);
    let mut m_commit = PqCommitment { bytes: [0; 64] };
    let mut m_acct = AccountId32 { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let st_c = unsafe {
        mldsa::bt_subtensor_mldsa65_commitment(
            Some(NonNull::from(&*m_pk)),
            Some(NonNull::from(&mut m_commit)),
        )
    };
    assert_eq!(st_c, Status::Ok);
    // SAFETY: buffers are distinct.
    let st_a = unsafe {
        mldsa::bt_subtensor_mldsa65_account_id(
            4,
            Some(NonNull::from(&m_commit)),
            Some(NonNull::from(&mut m_acct)),
        )
    };
    assert_eq!(st_a, Status::Ok);
    verify_mldsa65_sign_and_receiving(&m_sk, &m_pk, &m_commit, &m_acct);
}

fn verify_mldsa65_sign_and_receiving(
    m_sk: &MlDsa65SecretKey,
    m_pk: &MlDsa65PublicKey,
    m_commit: &PqCommitment,
    m_acct: &AccountId32,
) {
    let tx = RuntimeTransaction {
        call: lent(b"pq-call"),
        extension: lent(b"pq-ext"),
        implicit: lent(b"pq-imp"),
    };
    let request = PqSignRequest {
        generation: 0,
        transaction: tx,
        account: *m_acct,
        next_commitment: PqCommitment { bytes: [0x55; 64] },
        profile: 4,
    };
    let rnd = MlDsa65Randomness { bytes: [0x11; 32] };
    let mut sign_scratch = vec![0_u32; crate::crypto::mldsa::SIGN_SCRATCH_BYTES / 4];
    let mut m_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: buffers are distinct.
    let st_s = unsafe {
        mldsa::bt_subtensor_mldsa65_sign(
            Some(NonNull::from(m_sk)),
            Some(NonNull::from(m_pk)),
            Some(NonNull::from(&request)),
            Some(NonNull::from(&rnd)),
            Scratch {
                ptr: sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *m_addr)),
        )
    };
    assert_eq!(st_s, Status::Ok);
    let desc = pq_descriptor(4, m_commit);
    let pq_auth = PqAuthority { generation: 0, descriptor: desc, expected_commitment: *m_commit };
    let mut ver_scratch = vec![0_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];
    // SAFETY: buffers are distinct.
    let st_v = unsafe {
        mldsa::bt_subtensor_mldsa65_verify(
            Some(NonNull::from(&*m_addr)),
            Some(NonNull::from(&tx)),
            Some(NonNull::from(&pq_auth)),
            Scratch {
                ptr: ver_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
        )
    };
    assert_eq!(st_v, Status::Ok);

    let mut pq_recv = [0_u8; bittensor_subtensor::authorization::receiving::PQ_ADDRESS_BYTES];
    let mut pq_decoded = PqDescriptor { bytes: [0; 66] };
    // SAFETY: buffers are distinct.
    let st_re = unsafe {
        receiving::bt_subtensor_receiving_address_encode_pq(
            Some(NonNull::from(&desc)),
            Some(NonNull::from(&mut pq_recv)),
        )
    };
    assert_eq!(st_re, Status::Ok);
    // SAFETY: buffers are distinct.
    let st_rd = unsafe {
        receiving::bt_subtensor_receiving_address_decode_pq(
            lent(&pq_recv),
            Some(NonNull::from(&mut pq_decoded)),
        )
    };
    assert_eq!(st_rd, Status::Ok);
    assert_eq!(pq_decoded, desc);
}

#[test]
fn pq_authorization_falcon512_round_trip() {
    let master = SubtensorMasterSeed { bytes: [0x33; 32] };
    let mut f_derived = SubtensorDerivedSeed { bytes: [0; 32] };
    let mut f1024_derived = SubtensorDerivedSeed { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let st_d5 = unsafe {
        falcon::bt_subtensor_falcon512_derive_seed(
            Some(NonNull::from(&master)),
            6,
            0,
            0,
            Some(NonNull::from(&mut f_derived)),
        )
    };
    assert_eq!(st_d5, Status::Ok);
    // SAFETY: buffers are distinct.
    let st_d10 = unsafe {
        falcon::bt_subtensor_falcon1024_derive_seed(
            Some(NonNull::from(&master)),
            8,
            0,
            0,
            Some(NonNull::from(&mut f1024_derived)),
        )
    };
    assert_eq!(st_d10, Status::Ok);
    assert_ne!(f_derived.bytes, f1024_derived.bytes);

    let mut f_kg_scratch = vec![0_u64; crate::crypto::falcon::KEYGEN_512_SCRATCH_BYTES / 8];
    let mut f_pk = Box::new(Falcon512PublicKey { bytes: [0; 897] });
    let mut f_sk = Box::new(Falcon512SecretKey { bytes: [0; 1_281] });
    let f_seed = FalconSeed { bytes: f_derived.bytes };
    // SAFETY: buffers are distinct.
    let st_kg = unsafe {
        crate::crypto::falcon::bt_crypto_falcon512_keygen(
            Some(NonNull::from(&f_seed)),
            Scratch {
                ptr: f_kg_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::KEYGEN_512_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *f_pk)),
            Some(NonNull::from(&mut *f_sk)),
        )
    };
    assert_eq!(st_kg, Status::Ok);
    let mut f_commit = PqCommitment { bytes: [0; 64] };
    let mut f_acct = AccountId32 { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let st_c = unsafe {
        falcon::bt_subtensor_falcon512_commitment(
            6,
            Some(NonNull::from(&*f_pk)),
            Some(NonNull::from(&mut f_commit)),
        )
    };
    assert_eq!(st_c, Status::Ok);
    // SAFETY: buffers are distinct.
    let st_a = unsafe {
        falcon::bt_subtensor_falcon512_account_id(
            6,
            Some(NonNull::from(&f_commit)),
            Some(NonNull::from(&mut f_acct)),
        )
    };
    assert_eq!(st_a, Status::Ok);
    verify_falcon512_sign(&f_derived, &f_sk, &f_pk, &f_commit, &f_acct);
}

fn verify_falcon512_sign(
    f_derived: &SubtensorDerivedSeed,
    f_sk: &Falcon512SecretKey,
    f_pk: &Falcon512PublicKey,
    f_commit: &PqCommitment,
    f_acct: &AccountId32,
) {
    let tx = RuntimeTransaction {
        call: lent(b"pq-call"),
        extension: lent(b"pq-ext"),
        implicit: lent(b"pq-imp"),
    };
    let f_req = PqSignRequest {
        generation: 0,
        transaction: tx,
        account: *f_acct,
        next_commitment: PqCommitment { bytes: [0x66; 64] },
        profile: 6,
    };
    let f_rnd = FalconRandomness { bytes: [0x22; 32] };
    let mut f_sign_scratch = vec![0_u64; crate::crypto::falcon::SIGN_512_SCRATCH_BYTES / 8];
    let mut f_addr = Box::new(Falcon512SignerAddress { bytes: [0; 1_669] });
    // SAFETY: buffers are distinct.
    let st_s = unsafe {
        falcon::bt_subtensor_falcon512_sign(
            Some(NonNull::from(f_derived)),
            Some(NonNull::from(f_sk)),
            Some(NonNull::from(f_pk)),
            Some(NonNull::from(&f_req)),
            Some(NonNull::from(&f_rnd)),
            Scratch {
                ptr: f_sign_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::SIGN_512_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *f_addr)),
        )
    };
    assert_eq!(st_s, Status::Ok);
    let f_auth = PqAuthority {
        generation: 0,
        descriptor: pq_descriptor(6, f_commit),
        expected_commitment: *f_commit,
    };
    let mut f_ver_scratch = vec![0_u16; crate::crypto::falcon::VERIFY_512_SCRATCH_BYTES / 2];
    // SAFETY: buffers are distinct.
    let st_v = unsafe {
        falcon::bt_subtensor_falcon512_verify(
            Some(NonNull::from(&*f_addr)),
            Some(NonNull::from(&tx)),
            Some(NonNull::from(&f_auth)),
            Scratch {
                ptr: f_ver_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::VERIFY_512_SCRATCH_BYTES,
            },
        )
    };
    assert_eq!(st_v, Status::Ok);
}

#[test]
fn authorization_exports_ignore_uninit_trailing_padding() {
    let ed_seed = Ed25519Seed { bytes: [0x51; 32] };
    let mut ed_pk = Ed25519PublicKey { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let pk_st = unsafe {
        ed25519::bt_crypto_ed25519_public_key_derive(
            Some(NonNull::from(&ed_seed)),
            Some(NonNull::from(&mut ed_pk)),
        )
    };
    assert_eq!(pk_st, Status::Ok);
    let mut commit = HashedCommitment { bytes: [0; 32] };
    let mut acct = AccountId32 { bytes: [0; 32] };
    // SAFETY: buffers are distinct.
    let c_st = unsafe {
        hashed::bt_subtensor_hashed_v1_commitment(
            3,
            Some(NonNull::from(&ed_pk.bytes)),
            Some(NonNull::from(&mut commit)),
        )
    };
    assert_eq!(c_st, Status::Ok);
    // SAFETY: buffers are distinct.
    let a_st = unsafe {
        hashed::bt_subtensor_hashed_v1_account_id(
            3,
            Some(NonNull::from(&commit)),
            Some(NonNull::from(&mut acct)),
        )
    };
    assert_eq!(a_st, Status::Ok);
    let tx =
        RuntimeTransaction { call: lent(b"call"), extension: lent(b"ext"), implicit: lent(b"imp") };
    assert_hashed_verify_ignores_uninit_reserved(&ed_seed, &commit, &acct, &tx);
    assert_pq_sign_ignores_uninit_reserved(&tx, &acct);
    assert_pq_verify_ignores_uninit_reserved(&tx);
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller fields under Miri")]
fn assert_hashed_verify_ignores_uninit_reserved(
    ed_seed: &Ed25519Seed,
    commit: &HashedCommitment,
    acct: &AccountId32,
    tx: &RuntimeTransaction,
) {
    let next_commit = HashedCommitment { bytes: [0x77; 32] };
    let sign_auth =
        HashedSigningAuthority { generation: 0, account: *acct, next_commitment: next_commit };
    let mut addr = HashedSignerAddress { bytes: [0; 106] };
    let mut sig = Ed25519Signature { bytes: [0; 64] };
    // SAFETY: buffers are distinct.
    let s_st = unsafe {
        hashed::bt_subtensor_hashed_v1_sign_ed25519(
            Some(NonNull::from(ed_seed)),
            Some(NonNull::from(&sign_auth)),
            Some(NonNull::from(tx)),
            Some(NonNull::from(&mut addr)),
            Some(NonNull::from(&mut sig)),
        )
    };
    assert_eq!(s_st, Status::Ok);
    let mut hashed_auth = mem::MaybeUninit::<HashedVerifyAuthority>::uninit();
    let hashed_ptr = hashed_auth.as_mut_ptr();
    let desc = hashed_descriptor(3, commit);
    // SAFETY: initializes active fields while leaving trailing padding uninitialized.
    unsafe {
        crate::admission::tests::write_field(
            hashed_ptr,
            mem::offset_of!(HashedVerifyAuthority, generation),
            &0_u64,
        );
    }
    // SAFETY: as above.
    unsafe {
        crate::admission::tests::write_field(
            hashed_ptr,
            mem::offset_of!(HashedVerifyAuthority, descriptor),
            &desc,
        );
    }
    // SAFETY: as above.
    unsafe {
        crate::admission::tests::write_field(
            hashed_ptr,
            mem::offset_of!(HashedVerifyAuthority, expected_commitment),
            commit,
        );
    }
    let mut out_next = mem::MaybeUninit::<HashedCommitment>::uninit();
    // SAFETY: active fields of `hashed_auth` are initialized; buffers are distinct.
    let verify_st = unsafe {
        hashed::bt_subtensor_hashed_v1_verify_ed25519(
            Some(NonNull::from(&addr)),
            Some(NonNull::from(&sig)),
            Some(NonNull::from(tx)),
            NonNull::new(hashed_ptr),
            NonNull::new(out_next.as_mut_ptr()),
        )
    };
    assert_eq!(verify_st, Status::Ok);
    // SAFETY: initialized on `Ok`.
    assert_eq!(unsafe { out_next.assume_init() }, next_commit);
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller fields under Miri")]
fn init_pq_sign_request(
    pq_req: &mut mem::MaybeUninit<PqSignRequest>,
    tx: &RuntimeTransaction,
    acct: &AccountId32,
) {
    let req_ptr = pq_req.as_mut_ptr();
    let next = PqCommitment { bytes: [0x11; 64] };
    // SAFETY: initializes active fields while leaving `reserved` uninitialized.
    unsafe {
        crate::admission::tests::write_field(
            req_ptr,
            mem::offset_of!(PqSignRequest, generation),
            &0_u64,
        );
    }
    // SAFETY: as above.
    unsafe {
        crate::admission::tests::write_field(
            req_ptr,
            mem::offset_of!(PqSignRequest, transaction),
            tx,
        );
    }
    // SAFETY: as above.
    unsafe {
        crate::admission::tests::write_field(
            req_ptr,
            mem::offset_of!(PqSignRequest, account),
            acct,
        );
    }
    // SAFETY: as above.
    unsafe {
        crate::admission::tests::write_field(
            req_ptr,
            mem::offset_of!(PqSignRequest, next_commitment),
            &next,
        );
    }
    // SAFETY: as above.
    unsafe {
        crate::admission::tests::write_field(
            req_ptr,
            mem::offset_of!(PqSignRequest, profile),
            &0_u8,
        );
    }
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller fields under Miri")]
fn assert_pq_sign_ignores_uninit_reserved(tx: &RuntimeTransaction, acct: &AccountId32) {
    let mut pq_req = mem::MaybeUninit::<PqSignRequest>::uninit();
    init_pq_sign_request(&mut pq_req, tx, acct);
    let req_ptr = pq_req.as_mut_ptr();
    let m_sk = Box::new(MlDsa65SecretKey { bytes: [0; 4_032] });
    let m_pk = Box::new(MlDsa65PublicKey { bytes: [0; 1_952] });
    let m_rnd = MlDsa65Randomness { bytes: [0; 32] };
    let mut m_scratch = vec![0_u32; crate::crypto::mldsa::SIGN_SCRATCH_BYTES / 4];
    let mut m_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    // SAFETY: active fields of `pq_req` are initialized; buffers are distinct.
    let m_st = unsafe {
        mldsa::bt_subtensor_mldsa65_sign(
            Some(NonNull::from(&*m_sk)),
            Some(NonNull::from(&*m_pk)),
            NonNull::new(req_ptr),
            Some(NonNull::from(&m_rnd)),
            Scratch {
                ptr: m_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::SIGN_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *m_addr)),
        )
    };
    assert_eq!(m_st, Status::InvalidArgument);
    let derived = SubtensorDerivedSeed { bytes: [0; 32] };
    let f_sk = Box::new(Falcon512SecretKey { bytes: [0; 1_281] });
    let f_pk = Box::new(Falcon512PublicKey { bytes: [0; 897] });
    let f_rnd = FalconRandomness { bytes: [0; 32] };
    let mut f_scratch = vec![0_u64; crate::crypto::falcon::SIGN_512_SCRATCH_BYTES / 8];
    let mut f_addr = Box::new(Falcon512SignerAddress { bytes: [0; 1_669] });
    // SAFETY: active fields of `pq_req` are initialized; buffers are distinct.
    let f_st = unsafe {
        falcon::bt_subtensor_falcon512_sign(
            Some(NonNull::from(&derived)),
            Some(NonNull::from(&*f_sk)),
            Some(NonNull::from(&*f_pk)),
            NonNull::new(req_ptr),
            Some(NonNull::from(&f_rnd)),
            Scratch {
                ptr: f_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::SIGN_512_SCRATCH_BYTES,
            },
            Some(NonNull::from(&mut *f_addr)),
        )
    };
    assert_eq!(f_st, Status::InvalidArgument);
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller fields under Miri")]
fn assert_pq_verify_ignores_uninit_reserved(tx: &RuntimeTransaction) {
    let pq_commit = PqCommitment { bytes: [0x22; 64] };
    let mut pq_auth = mem::MaybeUninit::<PqAuthority>::uninit();
    let auth_ptr = pq_auth.as_mut_ptr();
    let m_desc = pq_descriptor(4, &pq_commit);
    // SAFETY: initializes active fields while leaving trailing padding uninitialized.
    unsafe {
        crate::admission::tests::write_field(
            auth_ptr,
            mem::offset_of!(PqAuthority, generation),
            &0_u64,
        );
    }
    // SAFETY: as above.
    unsafe {
        crate::admission::tests::write_field(
            auth_ptr,
            mem::offset_of!(PqAuthority, descriptor),
            &m_desc,
        );
    }
    // SAFETY: as above.
    unsafe {
        crate::admission::tests::write_field(
            auth_ptr,
            mem::offset_of!(PqAuthority, expected_commitment),
            &pq_commit,
        );
    }
    let m_addr = Box::new(MlDsa65SignerAddress { bytes: [0; 5_367] });
    let mut m_scratch = vec![0_u32; crate::crypto::mldsa::VERIFY_SCRATCH_BYTES / 4];
    // SAFETY: active fields of `pq_auth` are initialized; buffers are distinct.
    let m_ver = unsafe {
        mldsa::bt_subtensor_mldsa65_verify(
            Some(NonNull::from(&*m_addr)),
            Some(NonNull::from(tx)),
            NonNull::new(auth_ptr),
            Scratch {
                ptr: m_scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::VERIFY_SCRATCH_BYTES,
            },
        )
    };
    assert_eq!(m_ver, Status::CryptoMalformed);

    let f_desc = pq_descriptor(6, &pq_commit);
    // SAFETY: updates descriptor to Falcon-512 profile while keeping trailing padding uninit.
    unsafe {
        crate::admission::tests::write_field(
            auth_ptr,
            mem::offset_of!(PqAuthority, descriptor),
            &f_desc,
        );
    }
    let f_addr = Box::new(Falcon512SignerAddress { bytes: [0; 1_669] });
    let mut f_scratch = vec![0_u16; crate::crypto::falcon::VERIFY_512_SCRATCH_BYTES / 2];
    // SAFETY: active fields of `pq_auth` are initialized; buffers are distinct.
    let f_ver = unsafe {
        falcon::bt_subtensor_falcon512_verify(
            Some(NonNull::from(&*f_addr)),
            Some(NonNull::from(tx)),
            NonNull::new(auth_ptr),
            Scratch {
                ptr: f_scratch.as_mut_ptr().cast(),
                len: crate::crypto::falcon::VERIFY_512_SCRATCH_BYTES,
            },
        )
    };
    assert_eq!(f_ver, Status::CryptoMalformed);
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller outputs under Miri")]
fn derive_fixed_account_mldsa65_matches_rust_and_rejects_bad_inputs() {
    let master = SubtensorMasterSeed { bytes: [0x5A; 32] };
    let mut scratch =
        vec![mem::MaybeUninit::<u32>::uninit(); crate::crypto::mldsa::KEYGEN_SCRATCH_BYTES / 4];
    let mut pk = Box::new(mem::MaybeUninit::<MlDsa65PublicKey>::uninit());
    let mut sk = Box::new(mem::MaybeUninit::<MlDsa65SecretKey>::uninit());
    let mut desc = mem::MaybeUninit::<PqDescriptor>::uninit();
    let mut acct = mem::MaybeUninit::<AccountId32>::uninit();
    let mut tx_idx = mem::MaybeUninit::<u64>::uninit();
    // SAFETY: buffers are distinct and aligned; scratch fits keygen requirements.
    let status = unsafe {
        mldsa::bt_subtensor_mldsa65_derive_fixed_account(
            Some(NonNull::from(&master)),
            Scratch {
                ptr: scratch.as_mut_ptr().cast(),
                len: crate::crypto::mldsa::KEYGEN_SCRATCH_BYTES,
            },
            NonNull::new(pk.as_mut_ptr()),
            NonNull::new(sk.as_mut_ptr()),
            NonNull::new(desc.as_mut_ptr()),
            NonNull::new(acct.as_mut_ptr()),
            NonNull::new(tx_idx.as_mut_ptr()),
        )
    };
    assert_eq!(status, Status::Ok);
    // SAFETY: initialized on `Ok`.
    let pk = unsafe { pk.assume_init() };
    // SAFETY: initialized on `Ok`.
    let sk = unsafe { sk.assume_init() };
    // SAFETY: initialized on `Ok`.
    let desc = unsafe { desc.assume_init() };
    // SAFETY: initialized on `Ok`.
    let acct = unsafe { acct.assume_init() };
    // SAFETY: initialized on `Ok`.
    let tx_idx = unsafe { tx_idx.assume_init() };
    // SAFETY: scratch was wiped to zero by the export.
    let wiped = unsafe {
        core::slice::from_raw_parts(
            scratch.as_ptr().cast::<u8>(),
            crate::crypto::mldsa::KEYGEN_SCRATCH_BYTES,
        )
    };
    assert!(wiped.iter().all(|&byte| byte == 0));

    let mut rust_master = bittensor_subtensor::authorization::MasterSeed::ZERO;
    rust_master.fill(&master.bytes);
    let mut rust_scratch = Box::new(bittensor_crypto::mldsa::KeygenScratch::EMPTY);
    let mut exp_pk = Box::new([0_u8; 1_952]);
    let mut exp_sk = Box::new(bittensor_crypto::mldsa::SigningKey::ZERO);
    let expected = bittensor_subtensor::authorization::mldsa::derive_fixed_account(
        &rust_master,
        &mut rust_scratch,
        &mut exp_pk,
        &mut exp_sk,
    )
    .unwrap();
    assert_eq!(pk.bytes, *exp_pk);
    assert_eq!(sk.bytes, *exp_sk.expose_secret());
    assert_eq!(desc.bytes, expected.descriptor.encode());
    assert_eq!(acct.bytes, expected.descriptor.account_id());
    assert_eq!(tx_idx, expected.transaction_index);

    assert_mldsa65_derive_fixed_rejections(&master, &mut scratch);
}

#[expect(clippy::disallowed_types, reason = "reuses scratch from uninit test")]
fn assert_mldsa65_derive_fixed_rejections(
    master: &SubtensorMasterSeed,
    scratch: &mut [mem::MaybeUninit<u32>],
) {
    let mut pk = Box::new(MlDsa65PublicKey { bytes: [0xA5; 1_952] });
    let mut sk = Box::new(MlDsa65SecretKey { bytes: [0xA5; 4_032] });
    let mut desc = PqDescriptor { bytes: [0xA5; 66] };
    let mut acct = AccountId32 { bytes: [0xA5; 32] };
    let mut tx_idx = 0x5A_u64;
    let good_scratch = Scratch {
        ptr: scratch.as_mut_ptr().cast(),
        len: crate::crypto::mldsa::KEYGEN_SCRATCH_BYTES,
    };
    // SAFETY: short scratch rejected before writing outputs.
    let short = unsafe {
        mldsa::bt_subtensor_mldsa65_derive_fixed_account(
            Some(NonNull::from(master)),
            Scratch { ptr: good_scratch.ptr, len: crate::crypto::mldsa::KEYGEN_SCRATCH_BYTES - 1 },
            Some(NonNull::from(&mut *pk)),
            Some(NonNull::from(&mut *sk)),
            Some(NonNull::from(&mut desc)),
            Some(NonNull::from(&mut acct)),
            Some(NonNull::from(&mut tx_idx)),
        )
    };
    assert_eq!(short, Status::InsufficientScratch);
    assert_eq!((acct.bytes[0], tx_idx), (0xA5, 0x5A));
    // SAFETY: null master rejected before writing outputs.
    let null_st = unsafe {
        mldsa::bt_subtensor_mldsa65_derive_fixed_account(
            None,
            good_scratch,
            Some(NonNull::from(&mut *pk)),
            Some(NonNull::from(&mut *sk)),
            Some(NonNull::from(&mut desc)),
            Some(NonNull::from(&mut acct)),
            Some(NonNull::from(&mut tx_idx)),
        )
    };
    assert_eq!(null_st, Status::InvalidArgument);
    let overlap_acct = NonNull::new(core::ptr::from_mut(&mut desc).cast::<AccountId32>());
    // SAFETY: overlapping output_account_id onto output_descriptor rejected before writes.
    let overlap = unsafe {
        mldsa::bt_subtensor_mldsa65_derive_fixed_account(
            Some(NonNull::from(master)),
            good_scratch,
            Some(NonNull::from(&mut *pk)),
            Some(NonNull::from(&mut *sk)),
            Some(NonNull::from(&mut desc)),
            overlap_acct,
            Some(NonNull::from(&mut tx_idx)),
        )
    };
    assert_eq!(overlap, Status::OverlappingRanges);
    assert_eq!((desc.bytes[0], tx_idx), (0xA5, 0x5A));
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller outputs under Miri")]
fn derive_fixed_account_falcon512_and_falcon1024_match_rust() {
    let master = SubtensorMasterSeed { bytes: [0x6B; 32] };
    let mut s512 = vec![
        mem::MaybeUninit::<u64>::uninit();
        crate::crypto::falcon::KEYGEN_512_SCRATCH_BYTES / 8
    ];
    let mut pk512 = Box::new(mem::MaybeUninit::<Falcon512PublicKey>::uninit());
    let mut sk512 = Box::new(mem::MaybeUninit::<Falcon512SecretKey>::uninit());
    let mut d512 = mem::MaybeUninit::<PqDescriptor>::uninit();
    let mut a512 = mem::MaybeUninit::<AccountId32>::uninit();
    let mut i512 = mem::MaybeUninit::<u64>::uninit();
    // SAFETY: buffers are distinct and aligned.
    let st512 = unsafe {
        falcon::bt_subtensor_falcon512_derive_fixed_account(
            Some(NonNull::from(&master)),
            Scratch {
                ptr: s512.as_mut_ptr().cast(),
                len: crate::crypto::falcon::KEYGEN_512_SCRATCH_BYTES,
            },
            NonNull::new(pk512.as_mut_ptr()),
            NonNull::new(sk512.as_mut_ptr()),
            NonNull::new(d512.as_mut_ptr()),
            NonNull::new(a512.as_mut_ptr()),
            NonNull::new(i512.as_mut_ptr()),
        )
    };
    assert_eq!(st512, Status::Ok);
    let mut rust_master = bittensor_subtensor::authorization::MasterSeed::ZERO;
    rust_master.fill(&master.bytes);
    let mut rust_s512 = Box::new(bittensor_crypto::falcon::KeygenScratch512::EMPTY);
    let mut exp_pk512 = Box::new([0_u8; 897]);
    let mut exp_sk512 = Box::new(bittensor_crypto::falcon::SecretKey512::ZERO);
    let exp512 = bittensor_subtensor::authorization::falcon::derive_512_fixed_account(
        &rust_master,
        &mut rust_s512,
        &mut exp_pk512,
        &mut exp_sk512,
    )
    .unwrap();
    // SAFETY: initialized on `Ok`.
    let pk512 = unsafe { pk512.assume_init() };
    // SAFETY: initialized on `Ok`.
    let sk512 = unsafe { sk512.assume_init() };
    // SAFETY: initialized on `Ok`.
    let d512 = unsafe { d512.assume_init() };
    // SAFETY: initialized on `Ok`.
    let a512 = unsafe { a512.assume_init() };
    // SAFETY: initialized on `Ok`.
    let i512 = unsafe { i512.assume_init() };
    assert_eq!(pk512.bytes, *exp_pk512);
    assert_eq!(sk512.bytes, *exp_sk512.expose_secret());
    assert_eq!(d512.bytes, exp512.descriptor.encode());
    assert_eq!(a512.bytes, exp512.descriptor.account_id());
    assert_eq!(i512, exp512.transaction_index);

    let mut s1024 = vec![
        mem::MaybeUninit::<u64>::uninit();
        crate::crypto::falcon::KEYGEN_1024_SCRATCH_BYTES / 8
    ];
    let mut pk1024 = Box::new(mem::MaybeUninit::<Falcon1024PublicKey>::uninit());
    let mut sk1024 = Box::new(mem::MaybeUninit::<Falcon1024SecretKey>::uninit());
    let mut d1024 = mem::MaybeUninit::<PqDescriptor>::uninit();
    let mut a1024 = mem::MaybeUninit::<AccountId32>::uninit();
    let mut i1024 = mem::MaybeUninit::<u64>::uninit();
    // SAFETY: buffers are distinct and aligned.
    let st1024 = unsafe {
        falcon::bt_subtensor_falcon1024_derive_fixed_account(
            Some(NonNull::from(&master)),
            Scratch {
                ptr: s1024.as_mut_ptr().cast(),
                len: crate::crypto::falcon::KEYGEN_1024_SCRATCH_BYTES,
            },
            NonNull::new(pk1024.as_mut_ptr()),
            NonNull::new(sk1024.as_mut_ptr()),
            NonNull::new(d1024.as_mut_ptr()),
            NonNull::new(a1024.as_mut_ptr()),
            NonNull::new(i1024.as_mut_ptr()),
        )
    };
    assert_eq!(st1024, Status::Ok);
    let mut rust_s1024 = Box::new(bittensor_crypto::falcon::KeygenScratch1024::EMPTY);
    let mut exp_pk1024 = Box::new([0_u8; 1_793]);
    let mut exp_sk1024 = Box::new(bittensor_crypto::falcon::SecretKey1024::ZERO);
    let exp1024 = bittensor_subtensor::authorization::falcon::derive_1024_fixed_account(
        &rust_master,
        &mut rust_s1024,
        &mut exp_pk1024,
        &mut exp_sk1024,
    )
    .unwrap();
    // SAFETY: initialized on `Ok`.
    let pk1024 = unsafe { pk1024.assume_init() };
    // SAFETY: initialized on `Ok`.
    let sk1024 = unsafe { sk1024.assume_init() };
    // SAFETY: initialized on `Ok`.
    let d1024 = unsafe { d1024.assume_init() };
    // SAFETY: initialized on `Ok`.
    let a1024 = unsafe { a1024.assume_init() };
    // SAFETY: initialized on `Ok`.
    let i1024 = unsafe { i1024.assume_init() };
    assert_eq!(pk1024.bytes, *exp_pk1024);
    assert_eq!(sk1024.bytes, *exp_sk1024.expose_secret());
    assert_eq!(d1024.bytes, exp1024.descriptor.encode());
    assert_eq!(a1024.bytes, exp1024.descriptor.account_id());
    assert_eq!(i1024, exp1024.transaction_index);
}
