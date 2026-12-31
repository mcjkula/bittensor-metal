//! `bittensor_subtensor::pq_keys` against upstream Subtensor `v607` reference formulas:
//! `key_commitment`, seed/scalar derivation, native & H160 binding payloads, EIP-191 statements,
//! `SubtensorSignature` (`0..=8`) SCALE framing, and P-384 / ML-DSA-44 / ML-DSA-65 / SLH-DSA
//! migrated transaction signing and verification.

use bittensor_crypto::mldsa::{self, ml44};
use bittensor_crypto::{p384 as metal_p384, slhdsa};
use bittensor_runtime::message::Payload;
use bittensor_subtensor::pq_keys::signature::{SubtensorSignature, encode_signed_extrinsic};
use bittensor_subtensor::pq_keys::{
    self, BIND_PQ_PAYLOAD_MAX_BYTES, H160_BIND_DOMAIN, H160_BIND_MESSAGE_BYTES,
    H160_COMMITMENT_BIND_DOMAIN, H160_COMMITMENT_BIND_MAX_BYTES, KEY_COMMITMENT_DOMAIN, KeyAlg,
    MIGRATED_TX_DOMAIN, P384_DERIVATION_DOMAIN, P384_TRANSACTION_DOMAIN, P384_TRANSITION_DOMAIN,
    PQ_TRANSACTION_CONTEXT, PqScheme,
};
use blake2::{Blake2b, Digest as _, digest::consts::{U32, U64}};
use fips204::traits::{KeyGen as _, Signer as _, Verifier as _};
use fips204::{ml_dsa_44, ml_dsa_65};
use fips205::slh_dsa_shake_128s;
use fips205::traits::{KeyGen as _, SerDes as _, Verifier as _};
use p384::ecdsa::signature::hazmat::{PrehashSigner as _, PrehashVerifier as _};
use p384::ecdsa::{Signature as P384Sig, SigningKey as P384SigningKey, VerifyingKey as P384Vk};
use p384::elliptic_curve::{Curve as _, bigint::U384, sec1::ToSec1Point as _};
use parity_scale_codec::{Compact, Encode as _};
use sha2::Sha384;

fn upstream_shake256_48(first: &[u8], second: &[u8]) -> [u8; 48] {
    use shake::{ExtendableOutput as _, Shake256, Update as _, XofReader as _};
    let mut hasher = Shake256::default();
    hasher.update(first);
    hasher.update(second);
    let mut out = [0_u8; 48];
    hasher.finalize_xof().read(&mut out);
    out
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use core::fmt::Write as _;
        let _ = write!(s, "{b:02x}");
    }
    s
}

#[test]
fn v607_pq_keys_derivation_commitments_bindings_and_signatures_match_subtensor_formulas() {
    let mini_secret = [0x5A_u8; 32];
    let genesis = [0x12_u8; 32];
    let account = [0x34_u8; 32];
    let h160 = [0xAB_u8; 20];

    // 1. Seed & P-384 scalar derivation bit-for-bit parity.
    let mut seed65 = [0_u8; 32];
    pq_keys::derive_ml_dsa_65_seed(&mini_secret, &mut seed65);
    let mut b2 = Blake2b::<U32>::new();
    b2.update(mini_secret);
    b2.update(b"bittensor/ml-dsa-65");
    assert_eq!(seed65, <[u8; 32]>::from(b2.finalize()));

    let mut seed44 = [0_u8; 32];
    pq_keys::derive_ml_dsa_44_seed(&mini_secret, &mut seed44);
    let mut b2 = Blake2b::<U32>::new();
    b2.update(mini_secret);
    b2.update(b"bittensor/ml-dsa-44");
    assert_eq!(seed44, <[u8; 32]>::from(b2.finalize()));

    let mut seed_slh = [0_u8; 48];
    pq_keys::derive_slh_dsa_shake_128s_seed(&mini_secret, &mut seed_slh);
    let expected_slh_seed = upstream_shake256_48(b"bittensor/slh-dsa-shake-128s/v1", &mini_secret);
    assert_eq!(seed_slh, expected_slh_seed);

    for index in [0_u32, 1, 7, 42] {
        let mut metal_sk = metal_p384::PrivateKey::ZERO;
        assert!(pq_keys::derive_p384_scalar(&mini_secret, index, &mut metal_sk));

        let mut h = Blake2b::<U64>::new();
        h.update(mini_secret);
        h.update(P384_DERIVATION_DOMAIN);
        h.update(index.to_le_bytes());
        h.update(0_u32.to_le_bytes());
        let digest = h.finalize();
        let scalar = U384::from_be_slice(&digest[..48]);
        let reduced = scalar.rem(p384::NistP384::ORDER.as_nz_ref());
        assert_eq!(metal_sk.expose_secret().as_slice(), reduced.to_be_bytes().as_ref());
    }

    // 2. Key commitments across all 4 KeyAlg variants (including MlDsa44 protocol_byte == 5!).
    for alg in [KeyAlg::P384Rolling, KeyAlg::MlDsa65, KeyAlg::SlhDsaShake128s, KeyAlg::MlDsa44] {
        let pubkey = [0x77_u8; 49];
        let ours = pq_keys::key_commitment(alg, &pubkey);
        let mut h = Blake2b::<U32>::new();
        h.update(KEY_COMMITMENT_DOMAIN);
        h.update([alg.protocol_byte()]);
        h.update(pubkey);
        assert_eq!(ours.hash, <[u8; 32]>::from(h.finalize()));
    }

    // 3. Native binding payloads & H160 EIP-191 messages.
    let mut buf = [0_u8; BIND_PQ_PAYLOAD_MAX_BYTES];
    let n65 = pq_keys::bind_pq_payload(PqScheme::MlDsa65, &genesis, &account, &mut buf).unwrap();
    assert_eq!(&buf[..n65], (genesis, account, *b"bittensor/pq-bind").encode());
    let n44 = pq_keys::bind_pq_payload(PqScheme::MlDsa44, &genesis, &account, &mut buf).unwrap();
    assert_eq!(&buf[..n44], (genesis, account, *b"bittensor/pq-bind/ml-dsa-44").encode());
    let nslh =
        pq_keys::bind_pq_payload(PqScheme::SlhDsaShake128s, &genesis, &account, &mut buf).unwrap();
    assert_eq!(&buf[..nslh], (genesis, account, *b"bittensor/pq-bind/slh-dsa-shake-128s").encode());
    assert_eq!(
        pq_keys::h160_bind_pq_payload(&genesis, &h160).as_slice(),
        (genesis, h160, *H160_BIND_DOMAIN).encode()
    );

    let fake_pk = [0xDE_u8; 64];
    let mut h160_msg = [0_u8; H160_BIND_MESSAGE_BYTES];
    pq_keys::h160_bind_message(&genesis, &h160, &fake_pk, &mut h160_msg);
    let pk_hash: [u8; 32] = Blake2b::<U32>::digest(fake_pk).into();
    let expected_h160_msg = format!(
        "bittensor/pq-bind-h160\ngenesis: 0x{}\naddress: 0x{}\nscheme: ml-dsa-65\npq_key: 0x{}",
        hex_lower(&genesis),
        hex_lower(&h160),
        hex_lower(&pk_hash),
    );
    assert_eq!(h160_msg.as_slice(), expected_h160_msg.as_bytes());

    let commit = pq_keys::key_commitment(KeyAlg::MlDsa65, &fake_pk);
    let mut cmsg = [0_u8; H160_COMMITMENT_BIND_MAX_BYTES];
    let cmsg_len =
        pq_keys::h160_commitment_bind_message(&genesis, &h160, &commit, &mut cmsg).unwrap();
    let expected_cmsg = format!(
        "{}\ngenesis: 0x{}\naddress: 0x{}\nalg: ml-dsa-65\ncommitment: 0x{}",
        core::str::from_utf8(H160_COMMITMENT_BIND_DOMAIN).unwrap(),
        hex_lower(&genesis),
        hex_lower(&h160),
        hex_lower(&commit.hash),
    );
    assert_eq!(&cmsg[..cmsg_len], expected_cmsg.as_bytes());

    // 4. Migrated transaction streaming sign/verify against fips204, fips205, p384, and SCALE.
    let call = b"mock-call-payload";
    let ext = b"mock-ext";
    let implicit = b"mock-implicit-bytes";
    let payload = Payload { call, extension: ext, implicit };
    let expected_migrated = [MIGRATED_TX_DOMAIN.as_slice(), &account, call, ext, implicit].concat();

    // ML-DSA-65
    let mut kg65 = Box::new(mldsa::KeygenScratch::EMPTY);
    let mut pk65 = mldsa::VerifyingKey::ZERO;
    let mut sk65 = mldsa::SigningKey::ZERO;
    mldsa::SigningKey::generate_into(&seed65, &mut kg65, &mut pk65, &mut sk65);
    let mut sign65 = Box::new(mldsa::SignScratch::EMPTY);
    let mut sig65 = Box::new([0_u8; mldsa::SIGNATURE_BYTES]);
    pq_keys::sign::mldsa65_migrated(&sk65, &account, &payload, &[0; 32], &mut sign65, &mut sig65)
        .unwrap();
    let (up_pk65, up_sk65) = ml_dsa_65::KG::keygen_from_seed(&seed65);
    assert_eq!(*sig65, up_sk65.try_sign_with_seed(&[0; 32], &expected_migrated, PQ_TRANSACTION_CONTEXT).unwrap());
    assert!(up_pk65.verify(&expected_migrated, &sig65, PQ_TRANSACTION_CONTEXT));

    // ML-DSA-44
    let mut kg44 = Box::new(ml44::KeygenScratch::EMPTY);
    let mut pk44 = ml44::VerifyingKey::ZERO;
    let mut sk44 = ml44::SigningKey::ZERO;
    ml44::SigningKey::generate_into(&seed44, &mut kg44, &mut pk44, &mut sk44);
    let mut sign44 = Box::new(ml44::SignScratch::EMPTY);
    let mut sig44 = Box::new([0_u8; ml44::SIGNATURE_BYTES]);
    pq_keys::sign::mldsa44_migrated(&sk44, &account, &payload, &[0; 32], &mut sign44, &mut sig44)
        .unwrap();
    let (up_pk44, up_sk44) = ml_dsa_44::KG::keygen_from_seed(&seed44);
    assert_eq!(*sig44, up_sk44.try_sign_with_seed(&[0; 32], &expected_migrated, PQ_TRANSACTION_CONTEXT).unwrap());
    assert!(up_pk44.verify(&expected_migrated, &sig44, PQ_TRANSACTION_CONTEXT));

    // SLH-DSA-SHAKE-128s
    let mut pk_slh = slhdsa::VerifyingKey::ZERO;
    let mut sk_slh = slhdsa::SigningKey::ZERO;
    slhdsa::SigningKey::generate_into(&seed_slh, &mut pk_slh, &mut sk_slh);
    let mut sig_slh = Box::new([0_u8; slhdsa::SIGNATURE_BYTES]);
    pq_keys::sign::slhdsa_migrated(&sk_slh, &account, &payload, &mut sig_slh);
    let (up_pk_slh, _) = slh_dsa_shake_128s::KG::keygen_from_seed::<16>(
        seed_slh[0..16].try_into().unwrap(),
        seed_slh[16..32].try_into().unwrap(),
        seed_slh[32..48].try_into().unwrap(),
    );
    assert_eq!(*pk_slh.as_bytes(), up_pk_slh.clone().into_bytes());
    assert!(up_pk_slh.verify(&expected_migrated, &sig_slh, PQ_TRANSACTION_CONTEXT));
    assert!(pq_keys::sign::verify_slhdsa_migrated(pk_slh.as_bytes(), &account, &payload, &sig_slh));

    // P-384 Rolling & Transition
    let mut p384_sk = metal_p384::PrivateKey::ZERO;
    assert!(pq_keys::derive_p384_scalar(&mini_secret, 0, &mut p384_sk));
    let p384_pk = metal_p384::public_key_derive(&p384_sk).unwrap();
    let up_p384_sk = p384::SecretKey::from_slice(p384_sk.expose_secret()).unwrap();
    let up_p384_pk: [u8; 49] = up_p384_sk.public_key().to_sec1_point(true).as_bytes().try_into().unwrap();
    assert_eq!(p384_pk, up_p384_pk);

    let next_hash = commit.hash;
    let mut roll_sig = [0_u8; 96];
    pq_keys::sign::p384_rolling_migrated(&p384_sk, &account, &payload, &next_hash, &mut roll_sig)
        .unwrap();
    let mut h_roll = Sha384::new();
    h_roll.update(P384_TRANSACTION_DOMAIN);
    h_roll.update(&expected_migrated);
    h_roll.update(next_hash);
    let roll_digest = h_roll.finalize();
    let up_roll_sig: P384Sig = P384SigningKey::from(&up_p384_sk).sign_prehash(&roll_digest).unwrap();
    assert_eq!(roll_sig.as_slice(), up_roll_sig.normalize_s().to_bytes().as_slice());
    let up_vk = P384Vk::from_sec1_bytes(&p384_pk).unwrap();
    assert!(up_vk.verify_prehash(&roll_digest, &P384Sig::from_slice(&roll_sig).unwrap()).is_ok());

    let mut trans_sig = [0_u8; 96];
    pq_keys::sign::p384_transition_migrated(
        &p384_sk,
        &account,
        &payload,
        KeyAlg::MlDsa65.protocol_byte(),
        &next_hash,
        &mut trans_sig,
    )
    .unwrap();
    let mut h_trans = Sha384::new();
    h_trans.update(P384_TRANSITION_DOMAIN);
    h_trans.update(&expected_migrated);
    h_trans.update([KeyAlg::MlDsa65.protocol_byte()]);
    h_trans.update(next_hash);
    let trans_digest = h_trans.finalize();
    let up_trans_sig: P384Sig =
        P384SigningKey::from(&up_p384_sk).sign_prehash(&trans_digest).unwrap();
    assert_eq!(trans_sig.as_slice(), up_trans_sig.normalize_s().to_bytes().as_slice());

    // 5. Verify exact SCALE signed v4 extrinsic byte layout for PqMlDsa44 (variant 8).
    let sig_v8 = SubtensorSignature::PqMlDsa44 { signer: &account, signature: &sig44 };
    let mut xt_buf = vec![0_u8; 4_096];
    let xt_len = encode_signed_extrinsic(&account, &sig_v8, ext, call, &mut xt_buf).unwrap();
    let mut expected_body = Vec::new();
    expected_body.push(0x84);
    expected_body.push(0x00);
    expected_body.extend_from_slice(&account);
    expected_body.push(8);
    expected_body.extend_from_slice(&account);
    Compact(u32::try_from(sig44.len()).unwrap()).encode_to(&mut expected_body);
    expected_body.extend_from_slice(&*sig44);
    expected_body.extend_from_slice(ext);
    expected_body.extend_from_slice(call);
    let mut expected_xt = Vec::new();
    Compact(u32::try_from(expected_body.len()).unwrap()).encode_to(&mut expected_xt);
    expected_xt.extend_from_slice(&expected_body);
    assert_eq!(&xt_buf[..xt_len], expected_xt.as_slice());
}
