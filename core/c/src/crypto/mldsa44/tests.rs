extern crate alloc;

use alloc::boxed::Box;
use alloc::{format, vec};
use core::mem;

use super::*;

fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

#[test]
fn mldsa44_secret_carriers_redact_debug_and_scratch_getters_match() {
    let seed = MlDsa44Seed { bytes: [0x11; ml44::SEED_BYTES] };
    let rnd = MlDsa44Randomness { bytes: [0x22; ml44::RND_BYTES] };
    let sk = Box::new(MlDsa44SecretKey { bytes: [0x33; ml44::SECRET_KEY_BYTES] });
    assert_eq!(format!("{seed:?}"), "MlDsa44Seed(<redacted>)");
    assert_eq!(format!("{rnd:?}"), "MlDsa44Randomness(<redacted>)");
    assert_eq!(format!("{sk:?}"), "MlDsa44SecretKey(<redacted>)");
    assert_eq!(bt_crypto_mldsa44_keygen_scratch_len(), 5_120);
    assert_eq!(bt_crypto_mldsa44_keygen_scratch_align(), 4);
    assert_eq!(bt_crypto_mldsa44_sign_scratch_len(), 6_144);
    assert_eq!(bt_crypto_mldsa44_sign_scratch_align(), 4);
    assert_eq!(bt_crypto_mldsa44_verify_scratch_len(), 6_144);
    assert_eq!(bt_crypto_mldsa44_verify_scratch_align(), 4);
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn mldsa44_round_trip_and_uninit_outputs_and_rejections() {
    let seed = MlDsa44Seed { bytes: [0x44; ml44::SEED_BYTES] };
    let rnd = MlDsa44Randomness { bytes: [0_u8; ml44::RND_BYTES] };
    let mut kg_scratch = vec![mem::MaybeUninit::<u32>::uninit(); KEYGEN_SCRATCH_BYTES / 4];
    let mut pk_uninit = Box::new(mem::MaybeUninit::<MlDsa44PublicKey>::uninit());
    let mut sk_uninit = Box::new(mem::MaybeUninit::<MlDsa44SecretKey>::uninit());
    // SAFETY: uninitialized buffers are separated from `seed`.
    let kg_status = unsafe {
        bt_crypto_mldsa44_keygen(
            Some(NonNull::from(&seed)),
            Scratch { ptr: kg_scratch.as_mut_ptr().cast(), len: KEYGEN_SCRATCH_BYTES },
            NonNull::new(pk_uninit.as_mut_ptr()),
            NonNull::new(sk_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(kg_status, Status::Ok);
    // SAFETY: initialized by `keygen`.
    let pk = unsafe { pk_uninit.assume_init() };
    // SAFETY: initialized by `keygen`.
    let sk = unsafe { sk_uninit.assume_init() };

    let mut tr_uninit = mem::MaybeUninit::<MlDsa44Tr>::uninit();
    // SAFETY: `tr_uninit` is writable and separated from `pk`.
    let tr_status = unsafe {
        bt_crypto_mldsa44_compute_tr(
            Some(NonNull::from(&*pk)),
            NonNull::new(tr_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(tr_status, Status::Ok);
    // SAFETY: initialized by `compute_tr`.
    let tr = unsafe { tr_uninit.assume_init() };

    let context = b"bittensor/pq-keys/v1/transaction";
    let message = b"release-607-mldsa44";
    let mut mu_uninit = mem::MaybeUninit::<MlDsa44Mu>::uninit();
    // SAFETY: `mu_uninit` is writable and separated from inputs.
    let mu_status = unsafe {
        bt_crypto_mldsa44_compute_mu(
            Some(NonNull::from(&tr)),
            lent(context),
            lent(message),
            NonNull::new(mu_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(mu_status, Status::Ok);
    // SAFETY: initialized by `compute_mu`.
    let mu = unsafe { mu_uninit.assume_init() };

    let mut sign_scratch = vec![mem::MaybeUninit::<u32>::uninit(); SIGN_SCRATCH_BYTES / 4];
    let mut sig_uninit = Box::new(mem::MaybeUninit::<MlDsa44Signature>::uninit());
    // SAFETY: all inputs and outputs are distinct.
    let sign_status = unsafe {
        bt_crypto_mldsa44_sign(
            Some(NonNull::from(&*sk)),
            lent(context),
            lent(message),
            Some(NonNull::from(&rnd)),
            Scratch { ptr: sign_scratch.as_mut_ptr().cast(), len: SIGN_SCRATCH_BYTES },
            NonNull::new(sig_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(sign_status, Status::Ok);
    // SAFETY: initialized by `sign`.
    let mut sig = unsafe { sig_uninit.assume_init() };

    let mut sig_mu_uninit = Box::new(mem::MaybeUninit::<MlDsa44Signature>::uninit());
    // SAFETY: all inputs and outputs are distinct.
    let sign_mu_status = unsafe {
        bt_crypto_mldsa44_sign_mu(
            Some(NonNull::from(&*sk)),
            Some(NonNull::from(&mu)),
            Some(NonNull::from(&rnd)),
            Scratch { ptr: sign_scratch.as_mut_ptr().cast(), len: SIGN_SCRATCH_BYTES },
            NonNull::new(sig_mu_uninit.as_mut_ptr()),
        )
    };
    assert_eq!(sign_mu_status, Status::Ok);
    // SAFETY: initialized by `sign_mu`.
    let sig_mu = unsafe { sig_mu_uninit.assume_init() };
    assert_eq!(sig.bytes, sig_mu.bytes);
    verify_mldsa44_and_rejections(&pk, &mu, context, message, &mut sig);
}

#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller scratch under Miri")]
fn verify_mldsa44_and_rejections(
    pk: &MlDsa44PublicKey,
    mu: &MlDsa44Mu,
    context: &[u8],
    message: &[u8],
    sig: &mut MlDsa44Signature,
) {
    let mut verify_scratch = vec![mem::MaybeUninit::<u32>::uninit(); VERIFY_SCRATCH_BYTES / 4];
    // SAFETY: all inputs and scratch are distinct.
    let ver_status = unsafe {
        bt_crypto_mldsa44_verify(
            Some(NonNull::from(&*sig)),
            Some(NonNull::from(pk)),
            lent(context),
            lent(message),
            Scratch { ptr: verify_scratch.as_mut_ptr().cast(), len: VERIFY_SCRATCH_BYTES },
        )
    };
    assert_eq!(ver_status, Status::Ok);

    // SAFETY: all inputs and scratch are distinct.
    let ver_mu_status = unsafe {
        bt_crypto_mldsa44_verify_mu(
            Some(NonNull::from(&*sig)),
            Some(NonNull::from(pk)),
            Some(NonNull::from(mu)),
            Scratch { ptr: verify_scratch.as_mut_ptr().cast(), len: VERIFY_SCRATCH_BYTES },
        )
    };
    assert_eq!(ver_mu_status, Status::Ok);

    let mut aligned_buffer = vec![0_u32; VERIFY_SCRATCH_BYTES / 4 + 1];
    let misaligned = aligned_buffer.as_mut_ptr().cast::<u8>().wrapping_add(1);
    // SAFETY: misaligned scratch is rejected before any access.
    let mis_status = unsafe {
        bt_crypto_mldsa44_verify_mu(
            Some(NonNull::from(&*sig)),
            Some(NonNull::from(pk)),
            Some(NonNull::from(mu)),
            Scratch { ptr: misaligned, len: VERIFY_SCRATCH_BYTES },
        )
    };
    assert_eq!(mis_status, Status::MisalignedBuffer);

    // SAFETY: short scratch is rejected before any access.
    let short_status = unsafe {
        bt_crypto_mldsa44_verify_mu(
            Some(NonNull::from(&*sig)),
            Some(NonNull::from(pk)),
            Some(NonNull::from(mu)),
            Scratch { ptr: aligned_buffer.as_mut_ptr().cast(), len: VERIFY_SCRATCH_BYTES - 1 },
        )
    };
    assert_eq!(short_status, Status::InsufficientScratch);

    sig.bytes[0] ^= 1;
    // SAFETY: tampered signature fails verification.
    let bad_status = unsafe {
        bt_crypto_mldsa44_verify(
            Some(NonNull::from(&*sig)),
            Some(NonNull::from(pk)),
            lent(context),
            lent(message),
            Scratch { ptr: verify_scratch.as_mut_ptr().cast(), len: VERIFY_SCRATCH_BYTES },
        )
    };
    assert_eq!(bad_status, Status::CryptoVerificationFailed);
}
