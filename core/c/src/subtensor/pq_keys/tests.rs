extern crate alloc;

use alloc::boxed::Box;
use alloc::vec;
use core::mem;

use bittensor_crypto::{mldsa, slhdsa};
use bittensor_subtensor::pq_keys::PqScheme;
use bittensor_subtensor::pq_keys::signature::SubtensorSignature;

use super::*;
use crate::crypto::mldsa::{MlDsa65PublicKey, MlDsa65Signature};
use crate::crypto::mldsa44::MlDsa44Signature;
use crate::crypto::p384::{P384PublicKey, P384Signature};
use crate::crypto::slhdsa::SlhDsaShake128sSignature;
use crate::evm::H160;
use crate::subtensor::pq_keys::extrinsic::SubtensorExtrinsicBody;

fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

fn mut_buf(bytes: &mut [u8]) -> MutSlice {
    MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() }
}

#[test]
#[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
fn pq_keys_commitments_derivation_bindings_and_prehashes_work_on_uninit_outputs() {
    let mini = Sr25519MiniSecret { bytes: [0x33; 32] };
    let mut seed65 = mem::MaybeUninit::<MlDsa65Seed>::uninit();
    let mut seed44 = mem::MaybeUninit::<MlDsa44Seed>::uninit();
    let mut seed_slh = mem::MaybeUninit::<SlhDsaShake128sSeed>::uninit();
    let mut p384_sk = mem::MaybeUninit::<P384PrivateKey>::uninit();
    assert_eq!(
        // SAFETY: distinct uninitialized outputs.
        unsafe {
            bt_subtensor_pq_keys_derive_mldsa65_seed(
                Some(NonNull::from(&mini)),
                NonNull::new(seed65.as_mut_ptr()),
            )
        },
        Status::Ok
    );
    assert_eq!(
        // SAFETY: distinct uninitialized outputs.
        unsafe {
            bt_subtensor_pq_keys_derive_mldsa44_seed(
                Some(NonNull::from(&mini)),
                NonNull::new(seed44.as_mut_ptr()),
            )
        },
        Status::Ok
    );
    assert_eq!(
        // SAFETY: distinct uninitialized outputs.
        unsafe {
            bt_subtensor_pq_keys_derive_slhdsa_seed(
                Some(NonNull::from(&mini)),
                NonNull::new(seed_slh.as_mut_ptr()),
            )
        },
        Status::Ok
    );
    assert_eq!(
        // SAFETY: distinct uninitialized outputs.
        unsafe {
            bt_subtensor_pq_keys_derive_p384_scalar(
                lent(&mini.bytes),
                0,
                NonNull::new(p384_sk.as_mut_ptr()),
            )
        },
        Status::Ok
    );
    // SAFETY: initialized above.
    let p384_sk = unsafe { p384_sk.assume_init() };
    let mut rust_sk = p384::PrivateKey::ZERO;
    assert!(pq_keys::derive_p384_scalar(&mini.bytes, 0, &mut rust_sk));
    assert_eq!(p384_sk.bytes, *rust_sk.expose_secret());

    let mut commit = mem::MaybeUninit::<CKeyCommitment>::uninit();
    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            bt_subtensor_pq_keys_commitment(
                KeyAlg::MlDsa44.scale_index(),
                lent(&[0x11; 32]),
                NonNull::new(commit.as_mut_ptr()),
            )
        },
        Status::Ok
    );
    // SAFETY: initialized above.
    let commit = unsafe { commit.assume_init() };
    assert_eq!(commit.hash.bytes, pq_keys::key_commitment(KeyAlg::MlDsa44, &[0x11; 32]).hash);

    let genesis = H256 { bytes: [0xAA; 32] };
    let account = AccountId32 { bytes: [0xBB; 32] };
    let address = H160 { bytes: [0xCC; 20] };
    let mut bind_buf = [0_u8; pq_keys::BIND_PQ_PAYLOAD_MAX_BYTES];
    let mut written: usize = 0;
    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            bind::bt_subtensor_pq_keys_bind_payload_encode(
                PqScheme::MlDsa44.scale_index(),
                Some(NonNull::from(&genesis)),
                Some(NonNull::from(&account)),
                mut_buf(&mut bind_buf),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::Ok
    );
    assert_eq!(written, 91);

    let mut h160_pq = mem::MaybeUninit::<[u8; pq_keys::H160_BIND_PQ_PAYLOAD_BYTES]>::uninit();
    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            bind::bt_subtensor_pq_keys_h160_bind_pq_payload_encode(
                Some(NonNull::from(&genesis)),
                Some(NonNull::from(&address)),
                NonNull::new(h160_pq.as_mut_ptr()),
            )
        },
        Status::Ok
    );
    let mut h160_msg = mem::MaybeUninit::<[u8; pq_keys::H160_BIND_MESSAGE_BYTES]>::uninit();
    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            bind::bt_subtensor_pq_keys_h160_bind_message_encode(
                Some(NonNull::from(&genesis)),
                Some(NonNull::from(&address)),
                lent(&[0x12; 16]),
                NonNull::new(h160_msg.as_mut_ptr()),
            )
        },
        Status::Ok
    );
    let mut cmsg_buf = [0_u8; pq_keys::H160_COMMITMENT_BIND_MAX_BYTES];
    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            bind::bt_subtensor_pq_keys_h160_commitment_bind_message_encode(
                Some(NonNull::from(&genesis)),
                Some(NonNull::from(&address)),
                Some(NonNull::from(&commit)),
                mut_buf(&mut cmsg_buf),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::Ok
    );
    assert_eq!(written, 255);

    let migrated = SubtensorMigratedPayload {
        call: lent(b"call"),
        extension: lent(b"ext"),
        implicit: lent(b"imp"),
        account,
    };
    let mut migrated_buf = [0_u8; 128];
    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            bt_subtensor_pq_keys_migrated_payload_encode(
                Some(NonNull::from(&migrated)),
                mut_buf(&mut migrated_buf),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::Ok
    );
    assert_eq!(written, 31 + 32 + 4 + 3 + 3);

    let mut prehash = mem::MaybeUninit::<P384Prehash>::uninit();
    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            bt_subtensor_pq_keys_p384_rolling_prehash(
                Some(NonNull::from(&migrated)),
                Some(NonNull::from(&genesis)),
                NonNull::new(prehash.as_mut_ptr()),
            )
        },
        Status::Ok
    );
    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            bt_subtensor_pq_keys_p384_transition_prehash(
                Some(NonNull::from(&migrated)),
                KeyAlg::MlDsa65.scale_index(),
                Some(NonNull::from(&genesis)),
                NonNull::new(prehash.as_mut_ptr()),
            )
        },
        Status::Ok
    );
}

#[test]
fn pq_keys_extrinsic_encoders_frame_all_six_v607_variants() {
    let body = SubtensorExtrinsicBody {
        extension: lent(b"ext"),
        call: lent(b"call"),
        account: AccountId32 { bytes: [0x42; 32] },
    };
    let ml65_pk = Box::new(MlDsa65PublicKey { bytes: [1; mldsa::PUBLIC_KEY_BYTES] });
    let ml65_sig = Box::new(MlDsa65Signature { bytes: [2; mldsa::SIGNATURE_BYTES] });
    let ml44_sig = Box::new(MlDsa44Signature { bytes: [3; mldsa::ml44::SIGNATURE_BYTES] });
    let slh_sig = Box::new(SlhDsaShake128sSignature { bytes: [4; slhdsa::SIGNATURE_BYTES] });
    let p384_pk = P384PublicKey { bytes: [0x02; p384::PUBLIC_KEY_BYTES] };
    let p384_sig = P384Signature { bytes: [5; p384::SIGNATURE_BYTES] };
    let next = H256 { bytes: [6; 32] };
    let next_commit = CKeyCommitment { alg: KeyAlg::MlDsa65.scale_index(), hash: next };

    let mut buffer = vec![0_u8; 9_000];
    let mut written: usize = 0;

    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            extrinsic::bt_subtensor_pq_keys_extrinsic_mldsa65_encode(
                Some(NonNull::from(&body)),
                Some(NonNull::from(&*ml65_sig)),
                mut_buf(&mut buffer),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::Ok
    );
    assert_eq!(
        written,
        pq_keys::signature::signed_extrinsic_len(
            &SubtensorSignature::PqMlDsa65 {
                signer: &body.account.bytes,
                signature: &ml65_sig.bytes,
            },
            3,
            4,
        )
        .unwrap()
    );

    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            extrinsic::bt_subtensor_pq_keys_extrinsic_p384_rolling_encode(
                Some(NonNull::from(&body)),
                Some(NonNull::from(&p384_pk)),
                Some(NonNull::from(&p384_sig)),
                Some(NonNull::from(&next)),
                mut_buf(&mut buffer),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::Ok
    );
    assert!(written > 200);

    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            extrinsic::bt_subtensor_pq_keys_extrinsic_mldsa65_reveal_encode(
                Some(NonNull::from(&body)),
                Some(NonNull::from(&*ml65_pk)),
                Some(NonNull::from(&*ml65_sig)),
                mut_buf(&mut buffer),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::Ok
    );
    assert!(written > 5_300);

    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            extrinsic::bt_subtensor_pq_keys_extrinsic_slhdsa_encode(
                Some(NonNull::from(&body)),
                Some(NonNull::from(&*slh_sig)),
                mut_buf(&mut buffer),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::Ok
    );
    assert!(written > 7_900);

    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            extrinsic::bt_subtensor_pq_keys_extrinsic_p384_transition_encode(
                Some(NonNull::from(&body)),
                Some(NonNull::from(&p384_pk)),
                Some(NonNull::from(&p384_sig)),
                Some(NonNull::from(&next_commit)),
                mut_buf(&mut buffer),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::Ok
    );
    assert!(written > 200);

    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            extrinsic::bt_subtensor_pq_keys_extrinsic_mldsa44_encode(
                Some(NonNull::from(&body)),
                Some(NonNull::from(&*ml44_sig)),
                mut_buf(&mut buffer),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::Ok
    );
    assert!(written > 2_480);
}

#[test]
fn p384_extrinsic_encoders_preserve_outputs_on_invalid_commitment() {
    let body = SubtensorExtrinsicBody {
        extension: lent(b"ext"),
        call: lent(b"call"),
        account: AccountId32 { bytes: [0x42; 32] },
    };
    let p384_pk = P384PublicKey { bytes: [0x02; p384::PUBLIC_KEY_BYTES] };
    let p384_sig = P384Signature { bytes: [5; p384::SIGNATURE_BYTES] };
    let zero_next = H256 { bytes: [0; 32] };
    let current = H256 { bytes: pq_keys::key_commitment(KeyAlg::P384Rolling, &p384_pk.bytes).hash };
    let mut output = [0xA5_u8; 256];
    let mut written: usize = 0xDEAD;

    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            extrinsic::bt_subtensor_pq_keys_extrinsic_p384_rolling_encode(
                Some(NonNull::from(&body)),
                Some(NonNull::from(&p384_pk)),
                Some(NonNull::from(&p384_sig)),
                Some(NonNull::from(&zero_next)),
                mut_buf(&mut output),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::InvalidArgument
    );
    assert_eq!(written, 0xDEAD);
    assert!(output.iter().all(|&byte| byte == 0xA5));

    assert_eq!(
        // SAFETY: distinct buffers.
        unsafe {
            extrinsic::bt_subtensor_pq_keys_extrinsic_p384_rolling_encode(
                Some(NonNull::from(&body)),
                Some(NonNull::from(&p384_pk)),
                Some(NonNull::from(&p384_sig)),
                Some(NonNull::from(&current)),
                mut_buf(&mut output),
                Some(NonNull::from(&mut written)),
            )
        },
        Status::InvalidArgument
    );
    assert_eq!(written, 0xDEAD);
    assert!(output.iter().all(|&byte| byte == 0xA5));

    let bad_transitions = [
        CKeyCommitment { alg: KeyAlg::P384Rolling.scale_index(), hash: zero_next },
        CKeyCommitment { alg: KeyAlg::P384Rolling.scale_index(), hash: current },
        CKeyCommitment { alg: KeyAlg::MlDsa44.scale_index(), hash: H256 { bytes: [6; 32] } },
    ];
    for commitment in bad_transitions {
        assert_eq!(
            // SAFETY: distinct buffers.
            unsafe {
                extrinsic::bt_subtensor_pq_keys_extrinsic_p384_transition_encode(
                    Some(NonNull::from(&body)),
                    Some(NonNull::from(&p384_pk)),
                    Some(NonNull::from(&p384_sig)),
                    Some(NonNull::from(&commitment)),
                    mut_buf(&mut output),
                    Some(NonNull::from(&mut written)),
                )
            },
            Status::InvalidArgument
        );
        assert_eq!(written, 0xDEAD);
        assert!(output.iter().all(|&byte| byte == 0xA5));
    }
}
