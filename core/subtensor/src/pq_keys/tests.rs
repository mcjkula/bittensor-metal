extern crate alloc;

use alloc::boxed::Box;
use alloc::vec;

use bittensor_crypto::mldsa::{self, ml44};

use super::*;
use crate::pq_keys::signature::{self, DecodeError, EncodeError, SubtensorSignature};

#[test]
fn key_alg_protocol_bytes_and_commitments_match_v607_spec() {
    assert_eq!(KeyAlg::P384Rolling.scale_index(), 0);
    assert_eq!(KeyAlg::P384Rolling.protocol_byte(), 0);
    assert_eq!(KeyAlg::MlDsa65.scale_index(), 1);
    assert_eq!(KeyAlg::MlDsa65.protocol_byte(), 1);
    assert_eq!(KeyAlg::SlhDsaShake128s.scale_index(), 2);
    assert_eq!(KeyAlg::SlhDsaShake128s.protocol_byte(), 2);
    assert_eq!(KeyAlg::MlDsa44.scale_index(), 3);
    assert_eq!(KeyAlg::MlDsa44.protocol_byte(), 5);
    assert_eq!(KeyAlg::parse_protocol_byte(3), None);
    assert_eq!(KeyAlg::parse_protocol_byte(4), None);
    assert_eq!(KeyAlg::parse_protocol_byte(5), Some(KeyAlg::MlDsa44));

    let c65 = key_commitment(KeyAlg::MlDsa65, &[0x11; 32]);
    let c44 = key_commitment(KeyAlg::MlDsa44, &[0x11; 32]);
    assert_ne!(c65.hash, c44.hash);
    assert!(c65.is_supported());
    assert!(!c44.is_supported());
    assert!(key_commitment(KeyAlg::P384Rolling, &[0x22; 49]).is_supported());
    assert!(!KeyCommitment { alg: KeyAlg::P384Rolling, hash: [0; 32] }.is_supported());
}

#[test]
fn binding_payloads_and_h160_statements_match_exact_wire_formats() {
    let genesis = [0xAA; 32];
    let account = [0xBB; 32];
    let address = [0xCC; 20];

    let mut buffer = [0_u8; BIND_PQ_PAYLOAD_MAX_BYTES];
    let len65 = bind_pq_payload(PqScheme::MlDsa65, &genesis, &account, &mut buffer).unwrap();
    assert_eq!(len65, 81);
    assert_eq!(&buffer[64..81], b"bittensor/pq-bind");

    let len44 = bind_pq_payload(PqScheme::MlDsa44, &genesis, &account, &mut buffer).unwrap();
    assert_eq!(len44, 91);
    assert_eq!(&buffer[64..91], b"bittensor/pq-bind/ml-dsa-44");

    let len_slh =
        bind_pq_payload(PqScheme::SlhDsaShake128s, &genesis, &account, &mut buffer).unwrap();
    assert_eq!(len_slh, 100);
    assert_eq!(&buffer[64..100], b"bittensor/pq-bind/slh-dsa-shake-128s");

    let h160_pq = h160_bind_pq_payload(&genesis, &address);
    assert_eq!(&h160_pq[..32], &genesis);
    assert_eq!(&h160_pq[32..52], &address);
    assert_eq!(&h160_pq[52..74], b"bittensor/pq-bind-h160");

    let mut message = [0_u8; H160_BIND_MESSAGE_BYTES];
    h160_bind_message(&genesis, &address, &[0x12; 16], &mut message);
    let text = core::str::from_utf8(&message).unwrap();
    assert!(text.starts_with("bittensor/pq-bind-h160\ngenesis: 0xaaaa"));
    assert!(text.contains("\naddress: 0xcccc"));
    assert!(text.contains("\nscheme: ml-dsa-65\npq_key: 0x"));

    let commitment = key_commitment(KeyAlg::P384Rolling, &[0x02; 49]);
    let mut cmsg = [0_u8; H160_COMMITMENT_BIND_MAX_BYTES];
    let clen = h160_commitment_bind_message(&genesis, &address, &commitment, &mut cmsg).unwrap();
    assert_eq!(clen, 258);
    let ctext = core::str::from_utf8(&cmsg[..clen]).unwrap();
    assert!(ctext.starts_with("bittensor/pq-bind-h160-commitment\ngenesis: 0xaaaa"));
    assert!(ctext.contains("\nalg: p384-rolling\ncommitment: 0x"));
}

#[test]
fn subtensor_signature_all_nine_variants_round_trip_and_frame_extrinsic() {
    let account = [0x42; 32];
    let ed = [1_u8; 64];
    let sr = [2_u8; 64];
    let ec = [3_u8; 65];
    let ml65_pk = Box::new([4_u8; mldsa::PUBLIC_KEY_BYTES]);
    let ml65_sig = Box::new([5_u8; mldsa::SIGNATURE_BYTES]);
    let ml44_sig = Box::new([6_u8; ml44::SIGNATURE_BYTES]);
    let slh_sig = Box::new([7_u8; slhdsa::SIGNATURE_BYTES]);
    let p384_pk = [0x02_u8; p384::PUBLIC_KEY_BYTES];
    let p384_sig = [8_u8; p384::SIGNATURE_BYTES];
    let next = [9_u8; 32];

    let variants: [SubtensorSignature<'_>; 9] = [
        SubtensorSignature::Ed25519(&ed),
        SubtensorSignature::Sr25519(&sr),
        SubtensorSignature::Ecdsa(&ec),
        SubtensorSignature::PqMlDsa65 { signer: &account, signature: &ml65_sig },
        SubtensorSignature::P384Rolling { public_key: &p384_pk, signature: &p384_sig, next: &next },
        SubtensorSignature::PqMlDsa65Reveal {
            signer: &account,
            public_key: &ml65_pk,
            signature: &ml65_sig,
        },
        SubtensorSignature::PqSlhDsaShake128s { signer: &account, signature: &slh_sig },
        SubtensorSignature::P384RollingTransition {
            public_key: &p384_pk,
            signature: &p384_sig,
            next_alg: KeyAlg::MlDsa65.protocol_byte(),
            next_hash: &next,
        },
        SubtensorSignature::PqMlDsa44 { signer: &account, signature: &ml44_sig },
    ];

    let mut buffer = vec![0_u8; 9_000];
    for sig in variants {
        let written = sig.encode_into(&mut buffer).unwrap();
        assert_eq!(written, sig.encoded_len());
        let (decoded, rest) = SubtensorSignature::decode(&buffer[..written]).unwrap();
        assert_eq!(decoded, sig);
        assert_eq!(rest, &[]);

        let xt_len = signature::signed_extrinsic_len(&sig, 4, 6).unwrap();
        let written_xt =
            signature::encode_signed_extrinsic(&account, &sig, &[0xAA; 4], &[0xBB; 6], &mut buffer)
                .unwrap();
        assert_eq!(written_xt, xt_len);
    }

    assert_eq!(SubtensorSignature::decode(&[9]), Err(DecodeError::UnknownVariant));
}

#[test]
fn subtensor_signature_rejects_signer_mismatch_and_invalid_rolling_commitments() {
    let account = [0x42; 32];
    let other = [0x99; 32];
    let ml44_sig = Box::new([6_u8; ml44::SIGNATURE_BYTES]);
    let p384_pk = [0x02_u8; p384::PUBLIC_KEY_BYTES];
    let p384_sig = [8_u8; p384::SIGNATURE_BYTES];
    let mut buffer = vec![0_u8; 9_000];

    let bad_signer = SubtensorSignature::PqMlDsa44 { signer: &other, signature: &ml44_sig };
    assert_eq!(
        signature::encode_signed_extrinsic(&account, &bad_signer, &[], &[], &mut buffer),
        Err(EncodeError::SignerMismatch)
    );
    let zero_next = [0_u8; 32];
    let bad_roll = SubtensorSignature::P384Rolling {
        public_key: &p384_pk,
        signature: &p384_sig,
        next: &zero_next,
    };
    assert_eq!(
        signature::encode_signed_extrinsic(&account, &bad_roll, &[], &[], &mut buffer),
        Err(EncodeError::InvalidCommitment)
    );
    let current_hash = key_commitment(KeyAlg::P384Rolling, &p384_pk).hash;
    let self_roll = SubtensorSignature::P384Rolling {
        public_key: &p384_pk,
        signature: &p384_sig,
        next: &current_hash,
    };
    assert_eq!(
        signature::encode_signed_extrinsic(&account, &self_roll, &[], &[], &mut buffer),
        Err(EncodeError::InvalidCommitment)
    );
    let self_transition = SubtensorSignature::P384RollingTransition {
        public_key: &p384_pk,
        signature: &p384_sig,
        next_alg: KeyAlg::P384Rolling.protocol_byte(),
        next_hash: &current_hash,
    };
    assert_eq!(
        signature::encode_signed_extrinsic(&account, &self_transition, &[], &[], &mut buffer),
        Err(EncodeError::InvalidCommitment)
    );

    // Complete non-minimal compact length reports `InvalidLength` rather than `UnexpectedEnd`.
    let mut non_minimal = vec![signature::TAG_PQ_ML_DSA_44];
    non_minimal.extend_from_slice(&account);
    non_minimal.extend_from_slice(&[0x01, 0x00]);
    assert_eq!(SubtensorSignature::decode(&non_minimal), Err(DecodeError::InvalidLength));
}

#[test]
fn streaming_migrated_sign_verify_matches_contiguous_payload_for_all_algorithms() {
    let mini_secret = [0x33_u8; 32];
    let account = [0x55_u8; 32];
    let payload = Payload { call: b"call-bytes", extension: b"ext", implicit: b"implicit-data" };
    let mut contiguous = [0_u8; 128];
    let contiguous_len = write_migrated_payload(&account, &payload, &mut contiguous).unwrap();
    let payload_bytes = &contiguous[..contiguous_len];

    // ML-DSA-44
    let mut seed44 = [0_u8; 32];
    derive_ml_dsa_44_seed(&mini_secret, &mut seed44);
    let mut kg44 = Box::new(ml44::KeygenScratch::EMPTY);
    let mut pk44 = ml44::VerifyingKey::ZERO;
    let mut sk44 = ml44::SigningKey::ZERO;
    ml44::SigningKey::generate_into(&seed44, &mut kg44, &mut pk44, &mut sk44);
    let mut sign44 = Box::new(ml44::SignScratch::EMPTY);
    let mut verify44 = Box::new(ml44::VerifyScratch::EMPTY);
    let mut sig44 = Box::new([0_u8; ml44::SIGNATURE_BYTES]);
    sign::mldsa44_migrated(&sk44, &account, &payload, &[0; 32], &mut sign44, &mut sig44).unwrap();
    assert!(sign::verify_mldsa44_migrated(
        pk44.as_bytes(),
        &account,
        &payload,
        &sig44,
        &mut verify44
    ));
    assert!(pk44.verify(PQ_TRANSACTION_CONTEXT, payload_bytes, &sig44, &mut verify44));

    // ML-DSA-65
    let mut seed65 = [0_u8; 32];
    derive_ml_dsa_65_seed(&mini_secret, &mut seed65);
    let mut kg65 = Box::new(mldsa::KeygenScratch::EMPTY);
    let mut pk65 = mldsa::VerifyingKey::ZERO;
    let mut sk65 = mldsa::SigningKey::ZERO;
    mldsa::SigningKey::generate_into(&seed65, &mut kg65, &mut pk65, &mut sk65);
    let mut sign65 = Box::new(mldsa::SignScratch::EMPTY);
    let mut verify65 = Box::new(mldsa::VerifyScratch::EMPTY);
    let mut sig65 = Box::new([0_u8; mldsa::SIGNATURE_BYTES]);
    sign::mldsa65_migrated(&sk65, &account, &payload, &[0; 32], &mut sign65, &mut sig65).unwrap();
    assert!(sign::verify_mldsa65_migrated(
        pk65.as_bytes(),
        &account,
        &payload,
        &sig65,
        &mut verify65
    ));
    assert!(pk65.verify(PQ_TRANSACTION_CONTEXT, payload_bytes, &sig65, &mut verify65));

    // P-384 Rolling & Transition
    let mut p384_sk = p384::PrivateKey::ZERO;
    assert!(derive_p384_scalar(&mini_secret, 0, &mut p384_sk));
    let p384_pk = p384::public_key_derive(&p384_sk).unwrap();
    let next_hash = key_commitment(KeyAlg::MlDsa65, pk65.as_bytes()).hash;

    let mut roll_sig = [0_u8; p384::SIGNATURE_BYTES];
    sign::p384_rolling_migrated(&p384_sk, &account, &payload, &next_hash, &mut roll_sig).unwrap();
    assert!(sign::verify_p384_rolling_migrated(
        &p384_pk, &account, &payload, &next_hash, &roll_sig
    ));

    let mut trans_sig = [0_u8; p384::SIGNATURE_BYTES];
    sign::p384_transition_migrated(
        &p384_sk,
        &account,
        &payload,
        KeyAlg::MlDsa65.protocol_byte(),
        &next_hash,
        &mut trans_sig,
    )
    .unwrap();
    assert!(sign::verify_p384_transition_migrated(
        &p384_pk,
        &account,
        &payload,
        KeyAlg::MlDsa65.protocol_byte(),
        &next_hash,
        &trans_sig,
    ));
}
