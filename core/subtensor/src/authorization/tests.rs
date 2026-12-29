//! Unit and vector tests for Subtensor Release 499 authorization, deterministic recovery,
//! `tao_`/`bth2_` receiving addresses, and `BTHMSG01` message envelopes.

extern crate alloc;

use alloc::string::String;
use alloc::{format, vec};
use core::{mem, str};

use bittensor_crypto::falcon::{
    KeygenScratch512, KeygenScratch1024, SecretKey512, SecretKey1024, SignScratch512,
    SignScratch1024, VerifyScratch512, VerifyScratch1024,
};
use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::mldsa::{KeygenScratch, SignScratch, SigningKey, VerifyScratch};
use bittensor_crypto::{curve25519, ed25519, sr25519, ss58};
use bittensor_runtime::message::Payload;

use crate::authorization::falcon::{
    self, DetachedMessage, Falcon512Mode, Falcon1024Mode, FalconProfile, Header512Ref,
    Header1024Ref, Sign512Request, Sign1024Request, SignerAddress512Ref, SignerAddress1024Ref,
};
use crate::authorization::hashed::{self, HashedScheme, ProofRef, SigningAuthority};
use crate::authorization::message::{
    self, EnvelopeParseError, EnvelopeRef, MessageSignError, MessageVerifyError,
};
use crate::authorization::mldsa::{self, MlDsaProfile};
use crate::authorization::pq_descriptor::{
    self, PqAuthority, PqDescriptor, PqDescriptorError, PqProfile,
};
use crate::authorization::receiving::{self, ReceivingDescriptor};
use crate::authorization::{
    self, DerivedSeed, MasterSeed, PqMnemonicError, Profile, RegistrationDescriptor,
    RegistrationError, RotationMode,
};

/// Standard 24-word all-zero-entropy BIP-39 mnemonic used by upstream PQ recovery vectors.
const MNEMONIC_24: &[u8] = b"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon art";

/// Standard 12-word BIP-39 mnemonic used by upstream Hashed v1 recovery vectors.
const MNEMONIC_12: &[u8] = b"abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";

/// Bittensor default SS58 network prefix (`42`).
const SS58_PREFIX: u16 = 42;

/// Decodes a fixed-size hexadecimal literal into `[u8; N]`.
fn hex<const N: usize>(text: &str) -> [u8; N] {
    let mut bytes = [0_u8; N];
    let (pairs, remainder) = text.as_bytes().as_chunks::<2>();
    assert_eq!(remainder, &[]);
    assert_eq!(pairs.len(), N);
    // reason: `pairs.len()` was asserted equal to `N`.
    for (slot, pair) in bytes.iter_mut().zip(pairs) {
        *slot = u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap();
    }
    bytes
}

/// Encodes an account identifier as a Bittensor SS58 (prefix `42`) string.
fn encode_ss58(account: &[u8; 32]) -> String {
    let mut buffer = [0_u8; ss58::MAX_ADDRESS_BYTES];
    let written = ss58::encode(account, SS58_PREFIX, &mut buffer).unwrap();
    String::from(str::from_utf8(&buffer[..written]).unwrap())
}

/// Builds a `MasterSeed` initialized with `bytes`.
fn master_seed(bytes: &[u8; 32]) -> MasterSeed {
    let mut seed = MasterSeed::ZERO;
    seed.fill(bytes);
    seed
}

/// Builds a `DerivedSeed` initialized with `bytes`.
fn derived_seed(bytes: &[u8; 32]) -> DerivedSeed {
    let mut seed = DerivedSeed::ZERO;
    seed.fill(bytes);
    seed
}

#[test]
fn all_eight_profiles_and_registration_descriptors_match_spec() {
    let cases = [
        (Profile::HashedSr25519, 1_u8, 1_u8, 4_u8, RotationMode::Rotating, 34, 106, 106, 32),
        (Profile::HashedEd25519, 1, 3, 6, RotationMode::Rotating, 34, 106, 106, 32),
        (Profile::MlDsa65Rotating, 2, 4, 7, RotationMode::Rotating, 66, 2_058, 5_367, 64),
        (Profile::MlDsa65Fixed, 2, 5, 8, RotationMode::Fixed, 66, 2_058, 5_367, 64),
        (Profile::Falcon512Rotating, 2, 6, 10, RotationMode::Rotating, 66, 1_003, 1_669, 64),
        (Profile::Falcon512Fixed, 2, 7, 9, RotationMode::Fixed, 66, 1_003, 1_669, 64),
        (Profile::Falcon1024Rotating, 2, 8, 12, RotationMode::Rotating, 66, 1_899, 3_179, 64),
        (Profile::Falcon1024Fixed, 2, 9, 11, RotationMode::Fixed, 66, 1_899, 3_179, 64),
    ];
    for (profile, version, tag, sdk, mode, descriptor_len, header_len, proof_len, commitment_len) in
        cases
    {
        assert_eq!(profile.version(), version);
        assert_eq!(profile.wire_tag(), tag);
        assert_eq!(profile.sdk_crypto_type(), sdk);
        assert_eq!(profile.rotation_mode(), mode);
        assert_eq!(profile.is_rotating(), mode == RotationMode::Rotating);
        assert_eq!(profile.is_fixed(), mode == RotationMode::Fixed);
        assert_eq!(profile.uses_carrier_signature(), version == 2);
        assert_eq!(profile.descriptor_bytes(), descriptor_len);
        assert_eq!(profile.header_bytes(), header_len);
        assert_eq!(profile.proof_bytes(), proof_len);
        assert_eq!(profile.commitment_bytes(), commitment_len);
        assert_eq!(Profile::parse_version_and_tag(version, tag), Some(profile));
        assert_eq!(Profile::parse_sdk_crypto_type(sdk), Some(profile));
    }
    assert_eq!(Profile::parse_version_and_tag(1, 2), None);
    assert_eq!(Profile::parse_version_and_tag(2, 10), None);
    assert_eq!(Profile::parse_sdk_crypto_type(5), None);
    assert_eq!(authorization::CARRIER_SIGNATURE, [0x4D; 64]);
}

#[test]
fn registration_descriptor_roundtrip_and_negative_tags() {
    let classical = hashed::Descriptor::try_new(HashedScheme::Sr25519, &[3_u8; 32]).unwrap();
    let mldsa_desc = PqDescriptor::try_new(PqProfile::MlDsaRotating, &[5_u8; 64]).unwrap();
    let falcon_desc = PqDescriptor::try_new(PqProfile::Falcon512Rotating, &[6_u8; 64]).unwrap();
    let mut encoded = [0_u8; 67];

    let len0 = RegistrationDescriptor::Classical(classical).encode_into(&mut encoded).unwrap();
    assert_eq!(len0, 35);
    assert_eq!(encoded[0], 0);
    assert_eq!(
        RegistrationDescriptor::decode(&encoded[..len0]),
        Ok(RegistrationDescriptor::Classical(classical))
    );

    let len1 = RegistrationDescriptor::from_pq(&mldsa_desc).encode_into(&mut encoded).unwrap();
    assert_eq!(len1, 67);
    assert_eq!(encoded[0], 1);
    assert_eq!(
        RegistrationDescriptor::decode(&encoded[..len1]),
        Ok(RegistrationDescriptor::MlDsa65(mldsa_desc))
    );
    encoded[0] = 2;
    assert_eq!(
        RegistrationDescriptor::decode(&encoded[..len1]),
        Err(RegistrationError::ProfileMismatch)
    );

    let len2 = RegistrationDescriptor::from_pq(&falcon_desc).encode_into(&mut encoded).unwrap();
    assert_eq!(len2, 67);
    assert_eq!(encoded[0], 2);
    assert_eq!(
        RegistrationDescriptor::decode(&encoded[..len2]),
        Ok(RegistrationDescriptor::Falcon(falcon_desc))
    );
    encoded[0] = 1;
    assert_eq!(
        RegistrationDescriptor::decode(&encoded[..len2]),
        Err(RegistrationError::ProfileMismatch)
    );
    assert_eq!(RegistrationDescriptor::decode(&[3_u8]), Err(RegistrationError::UnknownTag));
    assert_eq!(RegistrationDescriptor::decode(&[]), Err(RegistrationError::InvalidLength));
}

#[test]
fn bip39_pq_24_word_recovery_vectors_and_12_word_rejection() {
    let mut trezor = MasterSeed::ZERO;
    MasterSeed::derive_from_pq_mnemonic(MNEMONIC_24, b"TREZOR", &mut trezor).unwrap();
    assert_eq!(
        *trezor.expose_secret(),
        hex::<32>("bda85446c68413707090a52022edd26a1c9462295029f2e60cd7c4f2bbd30971")
    );

    let mut empty = MasterSeed::ZERO;
    MasterSeed::derive_from_pq_mnemonic(MNEMONIC_24, b"", &mut empty).unwrap();
    assert_eq!(
        *empty.expose_secret(),
        hex::<32>("408b285c123836004f4b8842c89324c1f01382450c0d439af345ba7fc49acf70")
    );

    let mut rejected = MasterSeed::ZERO;
    assert_eq!(
        MasterSeed::derive_from_pq_mnemonic(MNEMONIC_12, b"", &mut rejected),
        Err(PqMnemonicError::Requires24Words)
    );
    assert_eq!(*rejected.expose_secret(), [0_u8; 32]);
}

#[test]
fn hashed_v1_recovery_vectors_match_upstream() {
    let master = master_seed(&[3_u8; 32]);
    let descriptor = hashed::derive_sr25519_descriptor(&master);
    assert_eq!(
        descriptor.encode(),
        hex::<34>("010123c2153ab6fc4d0a3f3cf4b2ffcb1bc0ecc5d6737ecb32addbc1f20fadb3223a")
    );
    assert_eq!(
        encode_ss58(&descriptor.account_id()),
        "5Du5D4jstmEn3QPytQLqgowz2huycvq7XvUFpY8u5PJTx6Dd"
    );

    let mut gen0 = sr25519::Keypair::ZERO;
    hashed::derive_sr25519_keypair(&master, 0, &mut gen0);
    assert_eq!(
        gen0.public_key().bytes,
        hex::<32>("4220dab7c75d2b0a2088639dc3d314d22f82493cfc86a0efa36e194bc5443612")
    );

    let mut gen872 = sr25519::Keypair::ZERO;
    hashed::derive_sr25519_keypair(&master, 872, &mut gen872);
    assert_eq!(
        gen872.public_key().bytes,
        hex::<32>("18885ee3441c25bd1c0ac0986959fcf33169ec2a6300e7a7a4572010463a7366")
    );

    let mut mnemonic_master = MasterSeed::ZERO;
    MasterSeed::derive_from_substrate_mnemonic(MNEMONIC_12, b"", &mut mnemonic_master).unwrap();
    let mnemonic_desc = hashed::derive_sr25519_descriptor(&mnemonic_master);
    assert_eq!(
        encode_ss58(&mnemonic_desc.account_id()),
        "5ELvzckdbaShVHktHtSa7gH77AWawQSyfeRLXT1sbvquNjha"
    );
}

#[test]
fn hashed_v1_sr25519_and_ed25519_sign_verify_and_negative_matrix() {
    let master = master_seed(&[9_u8; 32]);
    let call_bytes = [0x11_u8; 300];
    let ext_bytes = [0x22_u8; 40];
    let implicit_bytes = [0x33_u8; 64];
    let payload = Payload { call: &call_bytes, extension: &ext_bytes, implicit: &implicit_bytes };

    let sr_desc = hashed::derive_sr25519_descriptor(&master);
    let sr_comm = hashed::derive_sr25519_commitment(&master, 4);
    let mut sr_addr = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut sr_sig = [0_u8; hashed::SIGNATURE_BYTES];
    hashed::sign_sr25519_from_master(
        &master,
        4,
        &payload,
        &[0x55_u8; 32],
        &mut sr_addr,
        &mut sr_sig,
    )
    .unwrap();
    let sr_view = hashed::SignerAddressRef::parse(&sr_addr).unwrap();
    let sr_auth =
        hashed::Authority { descriptor: sr_desc, generation: 4, expected_commitment: sr_comm };
    assert_eq!(
        hashed::verify_sr25519_signer_address(sr_view, &sr_sig, &payload, &sr_auth),
        Ok(*sr_view.next_commitment())
    );
    assert_eq!(
        hashed::verify_ed25519_signer_address(sr_view, &sr_sig, &payload, &sr_auth),
        Err(hashed::VerifyError::SchemeMismatch)
    );
    let sr_proof_bytes =
        hashed::encode_proof(4, sr_view.public_key(), sr_view.next_commitment(), &sr_sig);
    let sr_proof = ProofRef::parse(&sr_proof_bytes).unwrap();
    assert_eq!(
        hashed::verify_sr25519_proof(sr_proof, &payload, &sr_auth),
        Ok(*sr_view.next_commitment())
    );

    let ed_desc = hashed::derive_ed25519_descriptor(&master);
    let ed_comm = hashed::derive_ed25519_commitment(&master, 5);
    let mut ed_addr = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut ed_sig = [0_u8; hashed::SIGNATURE_BYTES];
    hashed::sign_ed25519_from_master(&master, 5, &payload, &mut ed_addr, &mut ed_sig).unwrap();
    let ed_view = hashed::SignerAddressRef::parse(&ed_addr).unwrap();
    let ed_auth =
        hashed::Authority { descriptor: ed_desc, generation: 5, expected_commitment: ed_comm };
    assert_eq!(
        hashed::verify_ed25519_signer_address(ed_view, &ed_sig, &payload, &ed_auth),
        Ok(*ed_view.next_commitment())
    );

    // Shortened BLAKE2b-256 payload MUST fail (proving unshortened payload binding).
    let mut full = vec![0_u8; 404];
    pq_descriptor::copy_bytes(&mut full[..300], &call_bytes);
    pq_descriptor::copy_bytes(&mut full[300..340], &ext_bytes);
    pq_descriptor::copy_bytes(&mut full[340..404], &implicit_bytes);
    let mut shortened = [0_u8; 32];
    Blake2b::<32>::hash_public(&full, &mut shortened);
    let short_payload = Payload { call: &shortened, extension: &[], implicit: &[] };
    assert_eq!(
        hashed::verify_ed25519_signer_address(ed_view, &ed_sig, &short_payload, &ed_auth),
        Err(hashed::VerifyError::InvalidSignature)
    );
}

#[test]
fn hashed_v1_rejects_bad_authority_and_oversized_payload() {
    let master = master_seed(&[12_u8; 32]);
    let ed_desc = hashed::derive_ed25519_descriptor(&master);
    let mut seed = ed25519::Seed::ZERO;
    hashed::derive_ed25519_seed(&master, 0, &mut seed);
    let comm0 = hashed::derive_ed25519_commitment(&master, 0);
    let comm1 = hashed::derive_ed25519_commitment(&master, 1);
    let payload = Payload { call: b"call", extension: b"ext", implicit: b"imp" };
    let mut addr = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut sig = [0_u8; hashed::SIGNATURE_BYTES];

    let zero_auth = SigningAuthority {
        account: &ed_desc.account_id(),
        generation: 0,
        next_commitment: &[0; 32],
    };
    assert_eq!(
        hashed::sign_ed25519_with_seed(&seed, &zero_auth, &payload, &mut addr, &mut sig),
        Err(hashed::SignError::InvalidNextCommitment)
    );
    let same_auth =
        SigningAuthority { account: &ed_desc.account_id(), generation: 0, next_commitment: &comm0 };
    assert_eq!(
        hashed::sign_ed25519_with_seed(&seed, &same_auth, &payload, &mut addr, &mut sig),
        Err(hashed::SignError::InvalidNextCommitment)
    );
    let max_auth = SigningAuthority {
        account: &ed_desc.account_id(),
        generation: u64::MAX,
        next_commitment: &comm1,
    };
    assert_eq!(
        hashed::sign_ed25519_with_seed(&seed, &max_auth, &payload, &mut addr, &mut sig),
        Err(hashed::SignError::GenerationExhausted)
    );

    let big = vec![0_u8; authorization::MAX_PAYLOAD_BYTES / 2 + 1];
    let oversized = Payload { call: &big, extension: &big, implicit: &[] };
    let ok_auth =
        SigningAuthority { account: &ed_desc.account_id(), generation: 0, next_commitment: &comm1 };
    assert_eq!(
        hashed::sign_ed25519_with_seed(&seed, &ok_auth, &oversized, &mut addr, &mut sig),
        Err(hashed::SignError::PayloadTooLarge)
    );
    assert_eq!(addr, [0_u8; hashed::SIGNER_ADDRESS_BYTES]);

    let mut bad_ver = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    bad_ver[32] = 2;
    bad_ver[33] = 3;
    assert_eq!(
        hashed::SignerAddressRef::parse(&bad_ver),
        Err(hashed::ParseError::UnsupportedVersion)
    );
    bad_ver[32] = 1;
    bad_ver[33] = 2;
    assert_eq!(
        hashed::SignerAddressRef::parse(&bad_ver),
        Err(hashed::ParseError::UnsupportedScheme)
    );
}

#[test]
fn mldsa_hkdf_sha512_derivation_vectors_match_upstream() {
    let master = master_seed(&[7_u8; 32]);
    let mut seed = DerivedSeed::ZERO;

    mldsa::derive_seed(
        &master,
        MlDsaProfile::Rotating,
        authorization::ROLE_TRANSACTION,
        0,
        &mut seed,
    )
    .unwrap();
    assert_eq!(
        *seed.expose_secret(),
        hex::<32>("ee5932d8d7f72ace8a35e6a7adaf0ddc3f247fb361e4a5002653af9fbc30675d")
    );

    mldsa::derive_seed(
        &master,
        MlDsaProfile::Rotating,
        authorization::ROLE_TRANSACTION,
        41,
        &mut seed,
    )
    .unwrap();
    assert_eq!(
        *seed.expose_secret(),
        hex::<32>("226f863895c02488668a98d3bddf3796368b9616de8cea8143c65a9ee92ca379")
    );

    mldsa::derive_seed(&master, MlDsaProfile::Fixed, authorization::ROLE_TRANSACTION, 0, &mut seed)
        .unwrap();
    assert_eq!(
        *seed.expose_secret(),
        hex::<32>("753832bab3583b97195c3878523e70d03a5695675a62c6527a004ef1957cb736")
    );

    for bad_role in [1_u8, 2, 3, u8::MAX] {
        assert_eq!(
            mldsa::derive_seed(&master, MlDsaProfile::Rotating, bad_role, 0, &mut seed),
            Err(mldsa::DeriveError::UnsupportedRole)
        );
    }
}

#[test]
fn mldsa_fixed_recovery_vector_and_bounded_search_exhaustion() {
    let master = master_seed(&[7_u8; 32]);
    let mut scratch = KeygenScratch::EMPTY;
    let mut public_key = [0_u8; mldsa::PUBLIC_KEY_BYTES];
    let mut secret_key = SigningKey::ZERO;

    let fixed =
        mldsa::derive_fixed_account(&master, &mut scratch, &mut public_key, &mut secret_key)
            .unwrap();
    assert_eq!(
        fixed.descriptor.account_id(),
        hex::<32>("aa4018475de4922453c911cc9b469f6c5b0c85135e77a3db98d8f6fe325064ef")
    );
    assert_eq!(
        fixed.descriptor.encode(),
        hex::<66>(
            "020553f8916ec9b0b73b929d66357198a2ca70b33070e3b740e00c35cfb310c1c\
             03e7c6ec79aaa8fad9714f94504759de1bbe3bf504f81725e0c348466b05996f49b"
        )
    );
    assert_eq!(
        encode_ss58(&fixed.descriptor.account_id()),
        "5Fuw396EmC877oPz39aopWXWdEwdJ3KkmYVzpWsDcPTsoy8d"
    );
    assert!(curve25519::rejects_legacy_public_keys(&fixed.descriptor.account_id()));

    assert_eq!(
        mldsa::derive_fixed_account_within(
            &master,
            fixed.transaction_index,
            &mut scratch,
            &mut public_key,
            &mut secret_key,
        ),
        Err(mldsa::DeriveError::SearchExhausted)
    );
    assert_eq!(public_key, [0_u8; mldsa::PUBLIC_KEY_BYTES]);
    let exact = mldsa::derive_fixed_account_within(
        &master,
        fixed.transaction_index + 1,
        &mut scratch,
        &mut public_key,
        &mut secret_key,
    )
    .unwrap();
    assert_eq!(exact, fixed);
}

#[test]
fn mldsa_rotating_and_fixed_sign_verify_and_negative_matrix() {
    let master = master_seed(&[7_u8; 32]);
    let mut kgen = KeygenScratch::EMPTY;
    let mut sign_scratch = SignScratch::EMPTY;
    let mut vrfy = VerifyScratch::EMPTY;
    let mut pk = [0_u8; mldsa::PUBLIC_KEY_BYTES];
    let mut sk = SigningKey::ZERO;

    let fixed = mldsa::derive_fixed_account(&master, &mut kgen, &mut pk, &mut sk).unwrap();
    let payload_bytes = [0x13_u8; 500];
    let payload = Payload {
        call: &payload_bytes[..300],
        extension: &payload_bytes[300..400],
        implicit: &payload_bytes[400..],
    };
    let fixed_comm = *fixed.descriptor.initial_commitment();
    let fixed_account = fixed.descriptor.account_id();
    let fixed_req = mldsa::SignRequest {
        account: &fixed_account,
        profile: MlDsaProfile::Fixed,
        generation: 0,
        next_commitment: &fixed_comm,
        payload: &payload,
        randomness: &[0_u8; 32],
    };
    let mut proof_buf = [0_u8; mldsa::SIGNER_ADDRESS_BYTES];
    mldsa::sign_with_key(&sk, &pk, &fixed_req, &mut sign_scratch, &mut proof_buf).unwrap();
    let proof_ref = mldsa::SignerAddressRef::parse(&proof_buf).unwrap();
    assert!(proof_ref.header().is_valid_stateless());
    assert_eq!(mldsa::verify_proof(proof_ref, &payload, &mut vrfy), Ok(()));
    let auth = PqAuthority {
        descriptor: fixed.descriptor,
        generation: 0,
        expected_commitment: fixed_comm,
    };
    assert_eq!(mldsa::verify_authorization(proof_ref, &payload, &auth, &mut vrfy), Ok(()));

    let mut short = [0_u8; 32];
    Blake2b::<32>::hash_public(&payload_bytes, &mut short);
    let short_payload = Payload { call: &short, extension: &[], implicit: &[] };
    assert_eq!(
        mldsa::verify_authorization(proof_ref, &short_payload, &auth, &mut vrfy),
        Err(mldsa::VerifyError::InvalidSignature)
    );

    let bad_gen = PqAuthority { generation: 1, ..auth };
    assert_eq!(
        mldsa::verify_authorization(proof_ref, &payload, &bad_gen, &mut vrfy),
        Err(mldsa::VerifyError::InvalidStatelessAuthority)
    );
}

#[test]
fn mldsa_zero_next_policy_and_on_curve_fixed_account_are_rejected() {
    let master = master_seed(&[7_u8; 32]);
    let mut kgen = KeygenScratch::EMPTY;
    let mut sign_scratch = SignScratch::EMPTY;
    let mut vrfy = VerifyScratch::EMPTY;
    let mut pk = [0_u8; mldsa::PUBLIC_KEY_BYTES];
    let mut sk = SigningKey::ZERO;
    let desc = mldsa::derive_rotating_descriptor(&master, &mut kgen, &mut pk, &mut sk).unwrap();
    mldsa::derive_keypair(&master, MlDsaProfile::Rotating, 7, &mut kgen, &mut pk, &mut sk);
    let comm7 = mldsa::commitment_bytes(&pk);
    let account = desc.account_id();
    let payload_bytes = [19_u8; 500];
    let payload = Payload { call: &payload_bytes, extension: &[], implicit: &[] };

    let zero_req = mldsa::SignRequest {
        account: &account,
        profile: MlDsaProfile::Rotating,
        generation: 7,
        next_commitment: &[0_u8; 64],
        payload: &payload,
        randomness: &[0_u8; 32],
    };
    let mut proof_buf = [0_u8; mldsa::SIGNER_ADDRESS_BYTES];
    assert_eq!(
        mldsa::sign_with_key(&sk, &pk, &zero_req, &mut sign_scratch, &mut proof_buf),
        Err(mldsa::SignError::InvalidNextCommitment)
    );

    pq_descriptor::copy_bytes(&mut proof_buf[..32], &account);
    proof_buf[32] = mldsa::VERSION;
    proof_buf[33] = mldsa::ROTATING_ALGORITHM;
    pq_descriptor::copy_bytes(&mut proof_buf[34..42], &7_u64.to_le_bytes());
    pq_descriptor::copy_bytes(&mut proof_buf[42..1_994], &pk);
    proof_buf[1_994..2_058].fill(0);
    let mut mu = [0_u8; 64];
    let header_ref = mldsa::HeaderRef::parse(&proof_buf[..2_058]).unwrap();
    mldsa::compute_mu(header_ref, &payload, &mut mu).unwrap();
    let mut sig = [0_u8; mldsa::SIGNATURE_BYTES];
    sk.sign_mu(&mu, &[0_u8; 32], &mut sign_scratch, &mut sig).unwrap();
    pq_descriptor::copy_bytes(&mut proof_buf[2_058..], &sig);

    let forged = mldsa::SignerAddressRef::parse(&proof_buf).unwrap();
    assert_eq!(mldsa::verify_proof(forged, &payload, &mut vrfy), Ok(()));
    let auth = PqAuthority { descriptor: desc, generation: 7, expected_commitment: comm7 };
    assert_eq!(
        mldsa::verify_authorization(forged, &payload, &auth, &mut vrfy),
        Err(mldsa::VerifyError::InvalidNextCommitment)
    );

    let mut found_on_curve = false;
    for byte in 1_u8..=u8::MAX {
        let candidate = [byte; 64];
        if PqDescriptor::try_new(PqProfile::MlDsaFixed, &candidate)
            == Err(PqDescriptorError::LegacyPublicKeyAccount)
        {
            found_on_curve = true;
            break;
        }
    }
    assert!(found_on_curve);
}

#[test]
fn falcon_512_recovery_vectors_match_upstream() {
    let mut master = MasterSeed::ZERO;
    MasterSeed::derive_from_pq_mnemonic(MNEMONIC_24, b"", &mut master).unwrap();
    let mut kgen = KeygenScratch512::EMPTY;
    let mut pk = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    let mut sk = SecretKey512::ZERO;

    let fixed = falcon::derive_512_fixed_account(&master, &mut kgen, &mut pk, &mut sk).unwrap();
    let expected_fixed_desc = hex::<66>(
        "0207f6aa11c692344eef51a0aa4b3db0c1f1eec8e8d1693a39572ff1a155deb3\
         80fc2002ebf57dcb5b1ca239413440a73214e85027efa38fcef4597b5743da793a21",
    );
    assert_eq!(fixed.descriptor.encode(), expected_fixed_desc);
    assert_eq!(
        encode_ss58(&fixed.descriptor.account_id()),
        "5E4K2QqtgunUxVAq6H5aXPeVw3TSmRECei3voYM5zVNbpSYS"
    );

    let rot_desc =
        falcon::derive_512_rotating_descriptor(&master, &mut kgen, &mut pk, &mut sk).unwrap();
    let expected_rot_desc = hex::<66>(
        "02065c7137cd27990fee7911e060de0483e2bbb8932cc0213f4cbb51f1dfd4be\
         07b06fa137850c079f83b1dcfbb0d6652395da0dd1f1243bff58f571a4f0c445fec7",
    );
    assert_eq!(rot_desc.encode(), expected_rot_desc);
    assert_eq!(
        encode_ss58(&rot_desc.account_id()),
        "5DvQ46TL3ozmzCALgWEeZASZMqBs7YD53dRHBB4a5bbzjRSJ"
    );

    falcon::derive_512_keypair(&master, Falcon512Mode::Rotating, 7, &mut kgen, &mut pk, &mut sk)
        .unwrap();
    assert_eq!(
        falcon::commitment_512_bytes(Falcon512Mode::Rotating, &pk),
        hex::<64>(
            "990e37be1e3dbec2d835758e5f2bb275e35a8c1a38bbb5a3aa612579dd5abe1f\
             85a7393d3f29d94b0d17e5e996490eaf3b54c14070ea056b0533284cb75a1cf0"
        )
    );
    falcon::derive_512_keypair(&master, Falcon512Mode::Rotating, 8, &mut kgen, &mut pk, &mut sk)
        .unwrap();
    assert_eq!(
        falcon::commitment_512_bytes(Falcon512Mode::Rotating, &pk),
        hex::<64>(
            "9500a972b5e8fc4f32d81ba606034d26a57d147cbf1642808f478aeb179e5e04\
             3f1dd07be3ff1b53014c7da9ac840f9a464a76540224abe7c635f2685fa3213c"
        )
    );
}

#[test]
fn falcon_1024_recovery_vectors_match_upstream() {
    let mut master = MasterSeed::ZERO;
    MasterSeed::derive_from_pq_mnemonic(MNEMONIC_24, b"", &mut master).unwrap();
    let mut kgen = KeygenScratch1024::EMPTY;
    let mut pk = [0_u8; falcon::PUBLIC_KEY_BYTES_1024];
    let mut sk = SecretKey1024::ZERO;

    let fixed = falcon::derive_1024_fixed_account(&master, &mut kgen, &mut pk, &mut sk).unwrap();
    let expected_fixed_desc = hex::<66>(
        "0209193b47f776273b8a416ee35ff87560011ccd612653de9eb66c536bb36f96\
         1502ffb92256cf74422768dd08fd919fd1ac1202fb9ccbb79095d15e569620b5cdf7",
    );
    assert_eq!(fixed.descriptor.encode(), expected_fixed_desc);
    assert_eq!(
        encode_ss58(&fixed.descriptor.account_id()),
        "5GtkHzJ1aq8hrAzq3baviawc8tr8fPhwCrbdMiyLUo4R8kkG"
    );

    let rot_desc =
        falcon::derive_1024_rotating_descriptor(&master, &mut kgen, &mut pk, &mut sk).unwrap();
    let expected_rot_desc = hex::<66>(
        "0208175720b8870ecd47bbe45a266b0b46d9d51cc39bbcf966f87b19d3bc6c1d\
         62caae2e78352d74b466a48d36660fda4dd44f83fe86377ce3ebc8d6ad58fb04e8b9",
    );
    assert_eq!(rot_desc.encode(), expected_rot_desc);
    assert_eq!(
        encode_ss58(&rot_desc.account_id()),
        "5DG14D3g6n5gbhBvaUysEASNGzHKRhZc4748BzsvQRbbxcSy"
    );

    falcon::derive_1024_keypair(&master, Falcon1024Mode::Rotating, 7, &mut kgen, &mut pk, &mut sk)
        .unwrap();
    assert_eq!(
        falcon::commitment_1024_bytes(Falcon1024Mode::Rotating, &pk),
        hex::<64>(
            "a451e7283265e526714c8c115de3e86ee51a8bc94819ed3e03726a5f03e48aa0\
             e15d075deab38e06b3e58b64aaba36dd5a973b675f5bbf25a16bcab6a41d5c51"
        )
    );
    falcon::derive_1024_keypair(&master, Falcon1024Mode::Rotating, 8, &mut kgen, &mut pk, &mut sk)
        .unwrap();
    assert_eq!(
        falcon::commitment_1024_bytes(Falcon1024Mode::Rotating, &pk),
        hex::<64>(
            "9e8c3e68c420d8d70f361bbcf9a268657d7d02ffb036e0799d51afbe61443ca6\
             6a477011ef81be6ce2608a779e0567bf9dafca04bbbfdba42d0b3d6aa93e272b"
        )
    );
}

#[test]
fn falcon_512_rotating_sign_verify_and_profile_binding() {
    let master = master_seed(&[31_u8; 32]);
    let mut kgen = KeygenScratch512::EMPTY;
    let mut sign_scratch = SignScratch512::EMPTY;
    let mut vrfy = VerifyScratch512::EMPTY;
    let mut pk = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    let mut sk = SecretKey512::ZERO;

    let rot_desc =
        falcon::derive_512_rotating_descriptor(&master, &mut kgen, &mut pk, &mut sk).unwrap();
    assert_ne!(
        falcon::commitment_512_bytes(Falcon512Mode::Rotating, &pk),
        falcon::commitment_512_bytes(Falcon512Mode::Fixed, &pk)
    );

    let mut seed7 = DerivedSeed::ZERO;
    falcon::derive_seed(
        &master,
        FalconProfile::Rotating512,
        authorization::ROLE_TRANSACTION,
        7,
        &mut seed7,
    )
    .unwrap();
    falcon::keygen_512_from_derived_seed(
        Falcon512Mode::Rotating,
        &seed7,
        &mut kgen,
        &mut pk,
        &mut sk,
    )
    .unwrap();
    let comm7 = falcon::commitment_512_bytes(Falcon512Mode::Rotating, &pk);
    let mut pk8 = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    let mut sk8 = SecretKey512::ZERO;
    falcon::derive_512_keypair(&master, Falcon512Mode::Rotating, 8, &mut kgen, &mut pk8, &mut sk8)
        .unwrap();
    let comm8 = falcon::commitment_512_bytes(Falcon512Mode::Rotating, &pk8);

    let payload_bytes = [0x42_u8; 512];
    let payload = Payload {
        call: &payload_bytes[..300],
        extension: &payload_bytes[300..400],
        implicit: &payload_bytes[400..],
    };
    let account = rot_desc.account_id();
    let request = Sign512Request {
        account: &account,
        mode: Falcon512Mode::Rotating,
        generation: 7,
        next_commitment: &comm8,
        payload: &payload,
        randomness: &[0x59_u8; 32],
    };
    let mut proof = [0_u8; falcon::SIGNER_ADDRESS_BYTES_512];
    falcon::sign_512_with_key(&seed7, &sk, &pk, &request, &mut sign_scratch, &mut proof).unwrap();
    let proof_ref = SignerAddress512Ref::parse(&proof).unwrap();
    let auth = PqAuthority { descriptor: rot_desc, generation: 7, expected_commitment: comm7 };
    assert_eq!(falcon::verify_512_authorization(proof_ref, &payload, &auth, &mut vrfy), Ok(()));
}

#[test]
fn falcon_512_detached_message_binds_context_profile_and_padding() {
    let master = master_seed(&[31_u8; 32]);
    let mut kgen = KeygenScratch512::EMPTY;
    let mut sign_scratch = SignScratch512::EMPTY;
    let mut vrfy = VerifyScratch512::EMPTY;
    let mut pk = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    let mut sk = SecretKey512::ZERO;
    let mut seed7 = DerivedSeed::ZERO;
    falcon::derive_seed(
        &master,
        FalconProfile::Rotating512,
        authorization::ROLE_TRANSACTION,
        7,
        &mut seed7,
    )
    .unwrap();
    falcon::keygen_512_from_derived_seed(
        Falcon512Mode::Rotating,
        &seed7,
        &mut kgen,
        &mut pk,
        &mut sk,
    )
    .unwrap();

    let detached =
        DetachedMessage { context: b"purpose", message: b"message", randomness: &[0x51_u8; 32] };
    let mut signature = [0_u8; falcon::SIGNATURE_BYTES_512];
    falcon::sign_512_message(
        Falcon512Mode::Rotating,
        &seed7,
        &sk,
        &pk,
        &detached,
        &mut sign_scratch,
        &mut signature,
    )
    .unwrap();
    assert!(falcon::verify_512_message(
        Falcon512Mode::Rotating,
        &pk,
        b"message",
        b"purpose",
        &signature,
        &mut vrfy
    ));
    assert!(!falcon::verify_512_message(
        Falcon512Mode::Fixed,
        &pk,
        b"message",
        b"purpose",
        &signature,
        &mut vrfy
    ));
    assert!(!falcon::verify_512_message(
        Falcon512Mode::Rotating,
        &pk,
        b"message",
        b"other",
        &signature,
        &mut vrfy
    ));
    signature[falcon::SIGNATURE_BYTES_512 - 1] = 0xFF;
    assert!(!falcon::verify_512_message(
        Falcon512Mode::Rotating,
        &pk,
        b"message",
        b"purpose",
        &signature,
        &mut vrfy
    ));
}

#[test]
fn falcon_512_fixed_sign_verify_and_search_exhaustion() {
    let master = master_seed(&[32_u8; 32]);
    let mut kgen512 = KeygenScratch512::EMPTY;
    let mut sign512 = SignScratch512::EMPTY;
    let mut vrfy512 = VerifyScratch512::EMPTY;
    let mut pk512 = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    let mut sk512 = SecretKey512::ZERO;
    let fixed512 =
        falcon::derive_512_fixed_account(&master, &mut kgen512, &mut pk512, &mut sk512).unwrap();
    let mut seed512 = DerivedSeed::ZERO;
    falcon::derive_seed(
        &master,
        FalconProfile::Fixed512,
        authorization::ROLE_TRANSACTION,
        fixed512.transaction_index,
        &mut seed512,
    )
    .unwrap();
    let payload = Payload { call: b"call-fixed", extension: b"ext", implicit: b"imp" };
    let account512 = fixed512.descriptor.account_id();
    let comm512 = *fixed512.descriptor.initial_commitment();
    let request512 = Sign512Request {
        account: &account512,
        mode: Falcon512Mode::Fixed,
        generation: 0,
        next_commitment: &comm512,
        payload: &payload,
        randomness: &[0x61_u8; 32],
    };
    let mut proof512 = [0_u8; falcon::SIGNER_ADDRESS_BYTES_512];
    falcon::sign_512_with_key(&seed512, &sk512, &pk512, &request512, &mut sign512, &mut proof512)
        .unwrap();
    let proof512_ref = SignerAddress512Ref::parse(&proof512).unwrap();
    assert!(proof512_ref.header().is_valid_stateless());
    assert_eq!(falcon::verify_512_proof(proof512_ref, &payload, &mut vrfy512), Ok(()));
    assert_eq!(Header512Ref::parse(&proof512[..100]), Err(falcon::ParseError::InvalidLength));
    assert_eq!(
        falcon::derive_512_fixed_account_within(
            &master,
            fixed512.transaction_index,
            &mut kgen512,
            &mut pk512,
            &mut sk512,
        ),
        Err(falcon::DeriveError::SearchExhausted)
    );
}

#[test]
fn falcon_1024_fixed_sign_verify_and_oversized_rejection() {
    let master = master_seed(&[32_u8; 32]);
    let mut kgen1024 = KeygenScratch1024::EMPTY;
    let mut sign1024 = SignScratch1024::EMPTY;
    let mut vrfy1024 = VerifyScratch1024::EMPTY;
    let mut pk1024 = [0_u8; falcon::PUBLIC_KEY_BYTES_1024];
    let mut sk1024 = SecretKey1024::ZERO;
    let fixed1024 =
        falcon::derive_1024_fixed_account(&master, &mut kgen1024, &mut pk1024, &mut sk1024)
            .unwrap();
    let mut seed1024 = DerivedSeed::ZERO;
    falcon::derive_seed(
        &master,
        FalconProfile::Fixed1024,
        authorization::ROLE_TRANSACTION,
        fixed1024.transaction_index,
        &mut seed1024,
    )
    .unwrap();
    let payload = Payload { call: b"call-1024", extension: b"ext", implicit: b"imp" };
    let account1024 = fixed1024.descriptor.account_id();
    let comm1024 = *fixed1024.descriptor.initial_commitment();
    let request1024 = Sign1024Request {
        account: &account1024,
        mode: Falcon1024Mode::Fixed,
        generation: 0,
        next_commitment: &comm1024,
        payload: &payload,
        randomness: &[0x63_u8; 32],
    };
    let mut proof1024 = [0_u8; falcon::SIGNER_ADDRESS_BYTES_1024];
    falcon::sign_1024_with_key(
        &seed1024,
        &sk1024,
        &pk1024,
        &request1024,
        &mut sign1024,
        &mut proof1024,
    )
    .unwrap();
    let proof1024_ref = SignerAddress1024Ref::parse(&proof1024).unwrap();
    assert!(proof1024_ref.header().is_valid_stateless());
    let auth1024 = PqAuthority {
        descriptor: fixed1024.descriptor,
        generation: 0,
        expected_commitment: comm1024,
    };
    assert_eq!(
        falcon::verify_1024_authorization(proof1024_ref, &payload, &auth1024, &mut vrfy1024),
        Ok(())
    );
    assert_eq!(
        falcon::derive_1024_fixed_account_within(
            &master,
            fixed1024.transaction_index,
            &mut kgen1024,
            &mut pk1024,
            &mut sk1024,
        ),
        Err(falcon::DeriveError::SearchExhausted)
    );
    let big = vec![0_u8; authorization::MAX_PAYLOAD_BYTES / 2 + 1];
    let oversized = Payload { call: &big, extension: &big, implicit: &[] };
    assert_eq!(
        falcon::verify_1024_authorization(proof1024_ref, &oversized, &auth1024, &mut vrfy1024),
        Err(falcon::VerifyError::PayloadTooLarge)
    );
    assert_eq!(Header1024Ref::parse(&proof1024[..100]), Err(falcon::ParseError::InvalidLength));
}

#[test]
fn receiving_addresses_match_vectors_and_reject_invalid_spellings() {
    let v1_desc = hashed::Descriptor::try_new(HashedScheme::Sr25519, &[7_u8; 32]).unwrap();
    let mut v1_addr = [0_u8; receiving::HASHED_ADDRESS_BYTES];
    receiving::encode_hashed(&v1_desc, &mut v1_addr);
    let expected_v1 = b"tao_AQEHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHB2_GKIFP7N0l";
    assert_eq!(&v1_addr, expected_v1);
    assert_eq!(receiving::decode(&v1_addr), Ok(ReceivingDescriptor::Hashed(v1_desc)));
    assert_eq!(receiving::decode_pq(&v1_addr), Err(receiving::DecodeError::InvalidLength));

    let pq_desc = PqDescriptor::try_new(PqProfile::MlDsaRotating, &[7_u8; 64]).unwrap();
    let mut pq_addr = [0_u8; receiving::PQ_ADDRESS_BYTES];
    receiving::encode_pq(&pq_desc, &mut pq_addr).unwrap();
    let expected_pq = b"tao_AgQHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHhs8-H4mAmmA";
    let expected_legacy = b"bth2_AgQHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHhs8-H4mAmmA";
    assert_eq!(&pq_addr, expected_pq);
    assert_eq!(receiving::decode(&pq_addr), Ok(ReceivingDescriptor::Pq(pq_desc)));
    assert_eq!(receiving::decode(expected_legacy), Ok(ReceivingDescriptor::Pq(pq_desc)));

    for profile in [PqProfile::Falcon512Rotating, PqProfile::Falcon1024Rotating] {
        let falcon_desc = PqDescriptor::try_new(profile, &[9_u8; 64]).unwrap();
        let mut falcon_addr = [0_u8; receiving::PQ_ADDRESS_BYTES];
        receiving::encode_pq(&falcon_desc, &mut falcon_addr).unwrap();
        assert_eq!(receiving::decode_pq(&falcon_addr), Ok(falcon_desc));
    }

    for candidate in 1_u8..=u8::MAX {
        let fixed_commit = [candidate; 64];
        if let Ok(fixed_desc) = PqDescriptor::try_new(PqProfile::MlDsaFixed, &fixed_commit) {
            assert_eq!(
                receiving::encode_pq(&fixed_desc, &mut pq_addr),
                Err(receiving::EncodeError::FixedProfileUnsupported)
            );
            break;
        }
    }

    let mut noncanon = *expected_pq;
    noncanon[receiving::PQ_ADDRESS_BYTES - 1] = b'B';
    assert_eq!(receiving::decode_pq(&noncanon), Err(receiving::DecodeError::NonCanonical));

    let mut uppercase = *expected_v1;
    pq_descriptor::copy_bytes(&mut uppercase[..4], b"TAO_");
    assert_eq!(receiving::decode(&uppercase), Err(receiving::DecodeError::UnsupportedPrefix));
    let mut flipped = *expected_v1;
    flipped[20] = if flipped[20] == b'H' { b'I' } else { b'H' };
    assert_eq!(receiving::decode(&flipped), Err(receiving::DecodeError::ChecksumMismatch));
    let mut with_pad = vec![0_u8; 61];
    pq_descriptor::copy_bytes(&mut with_pad[..60], expected_v1);
    with_pad[60] = b'=';
    assert_eq!(receiving::decode(&with_pad), Err(receiving::DecodeError::InvalidLength));

    assert_eq!(receiving::decode(b"TAO_short"), Err(receiving::DecodeError::UnsupportedPrefix));
    assert_eq!(
        receiving::decode_hashed(b"TAO_short"),
        Err(receiving::DecodeError::UnsupportedPrefix)
    );
    assert_eq!(receiving::decode(b"BTH2_short"), Err(receiving::DecodeError::UnsupportedPrefix));
    assert_eq!(receiving::decode_hashed(b"tao_short"), Err(receiving::DecodeError::InvalidLength));
    let mut upper_legacy = *expected_legacy;
    pq_descriptor::copy_bytes(&mut upper_legacy[..5], b"BTH2_");
    assert_eq!(receiving::decode(&upper_legacy), Err(receiving::DecodeError::UnsupportedPrefix));
}

#[test]
fn bthmsg01_envelopes_enforce_gen0_retirement_and_verify() {
    let master = master_seed(&[43_u8; 32]);
    let message_bytes = b"btauth/1\nhashed\nPOST\n/generate";
    let mut scratch = [0_u8; 256];
    let mut envelope = [0_u8; message::ENVELOPE_BYTES];

    assert_eq!(
        message::sign_sr25519(
            &master,
            0,
            message_bytes,
            &[0x11_u8; 32],
            &mut scratch,
            &mut envelope,
        ),
        Err(MessageSignError::GenerationZeroNotRetired)
    );
    assert_eq!(
        message::sign_ed25519(&master, 0, message_bytes, &mut scratch, &mut envelope),
        Err(MessageSignError::GenerationZeroNotRetired)
    );

    message::sign_sr25519(&master, 1, message_bytes, &[0x11_u8; 32], &mut scratch, &mut envelope)
        .unwrap();
    let mut gen0_sr = sr25519::Keypair::ZERO;
    let mut gen1_sr = sr25519::Keypair::ZERO;
    hashed::derive_sr25519_keypair(&master, 0, &mut gen0_sr);
    hashed::derive_sr25519_keypair(&master, 1, &mut gen1_sr);
    let parsed_sr = EnvelopeRef::parse(&envelope).unwrap();
    assert_eq!(parsed_sr.public_key(), &gen0_sr.public_key().bytes);
    assert_ne!(parsed_sr.public_key(), &gen1_sr.public_key().bytes);

    let sr_account = hashed::derive_sr25519_descriptor(&master).account_id();
    assert_eq!(
        message::verify_sr25519(&parsed_sr, &sr_account, message_bytes, &mut scratch),
        Ok(())
    );
    assert_eq!(
        message::verify_sr25519(&parsed_sr, &sr_account, b"tampered", &mut scratch),
        Err(MessageVerifyError::InvalidSignature)
    );
    assert_eq!(
        message::verify_sr25519(&parsed_sr, &[0x99_u8; 32], message_bytes, &mut scratch),
        Err(MessageVerifyError::AccountMismatch)
    );
    assert_eq!(
        message::verify_ed25519(&parsed_sr, &sr_account, message_bytes, &mut scratch),
        Err(MessageVerifyError::SchemeMismatch)
    );

    message::sign_ed25519(&master, 2, message_bytes, &mut scratch, &mut envelope).unwrap();
    let parsed_ed = EnvelopeRef::parse(&envelope).unwrap();
    let ed_account = hashed::derive_ed25519_descriptor(&master).account_id();
    assert_eq!(
        message::verify_ed25519(&parsed_ed, &ed_account, message_bytes, &mut scratch),
        Ok(())
    );
    envelope[0] = b'X';
    assert_eq!(EnvelopeRef::parse(&envelope), Err(EnvelopeParseError::MagicMismatch));
    assert_eq!(EnvelopeRef::parse(&envelope[..137]), Err(EnvelopeParseError::LengthMismatch));
}

/// Asserts at compile time that `T` implements `Zeroize` and `ZeroizeOnDrop`.
fn assert_zeroize_on_drop<T: zeroize::Zeroize + zeroize::ZeroizeOnDrop>() {}

#[test]
fn secret_seed_carriers_redact_debug_and_drop_zeroize() {
    assert_zeroize_on_drop::<MasterSeed>();
    assert_zeroize_on_drop::<DerivedSeed>();
    let mut master = master_seed(&[0xA5_u8; 32]);
    let mut derived = derived_seed(&[0x5A_u8; 32]);
    assert!(mem::needs_drop::<MasterSeed>());
    assert!(mem::needs_drop::<DerivedSeed>());
    assert_eq!(format!("{master:?}"), "MasterSeed(<redacted>)");
    assert_eq!(format!("{derived:?}"), "DerivedSeed(<redacted>)");
    assert!(!format!("{master:?}").contains("165"));
    assert!(!format!("{derived:?}").contains("90"));
    zeroize::Zeroize::zeroize(&mut master);
    zeroize::Zeroize::zeroize(&mut derived);
    assert_eq!(master.expose_secret(), &[0_u8; 32]);
    assert_eq!(derived.expose_secret(), &[0_u8; 32]);
}

#[test]
fn hashed_generation_zero_binds_expected_commitment_to_initial_commitment() {
    let master = master_seed(&[55_u8; 32]);
    let payload = Payload { call: b"gen0-bind", extension: b"ext", implicit: b"imp" };

    let sr_desc = hashed::derive_sr25519_descriptor(&master);
    let sr_account = sr_desc.account_id();
    let sr_comm1 = hashed::derive_sr25519_commitment(&master, 1);
    let sr_comm2 = hashed::derive_sr25519_commitment(&master, 2);
    let mut sr_kp1 = sr25519::Keypair::ZERO;
    hashed::derive_sr25519_keypair(&master, 1, &mut sr_kp1);
    let mut sr_addr = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut sr_sig = [0_u8; hashed::SIGNATURE_BYTES];
    hashed::sign_sr25519_with_keypair(
        &sr_kp1,
        &SigningAuthority { account: &sr_account, generation: 0, next_commitment: &sr_comm2 },
        &payload,
        &[0x12_u8; 32],
        &mut sr_addr,
        &mut sr_sig,
    )
    .unwrap();
    let sr_ref = hashed::SignerAddressRef::parse(&sr_addr).unwrap();
    let sr_forged =
        hashed::Authority { descriptor: sr_desc, generation: 0, expected_commitment: sr_comm1 };
    assert_eq!(
        hashed::verify_sr25519_signer_address(sr_ref, &sr_sig, &payload, &sr_forged),
        Err(hashed::VerifyError::CommitmentMismatch)
    );
    let sr_proof = hashed::encode_proof(0, &sr_kp1.public_key().bytes, &sr_comm2, &sr_sig);
    assert_eq!(
        hashed::verify_sr25519_proof(ProofRef::parse(&sr_proof).unwrap(), &payload, &sr_forged),
        Err(hashed::VerifyError::CommitmentMismatch)
    );

    let ed_desc = hashed::derive_ed25519_descriptor(&master);
    let ed_account = ed_desc.account_id();
    let ed_comm1 = hashed::derive_ed25519_commitment(&master, 1);
    let ed_comm2 = hashed::derive_ed25519_commitment(&master, 2);
    let mut ed_seed1 = ed25519::Seed::ZERO;
    hashed::derive_ed25519_seed(&master, 1, &mut ed_seed1);
    let mut ed_addr = [0_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut ed_sig = [0_u8; hashed::SIGNATURE_BYTES];
    hashed::sign_ed25519_with_seed(
        &ed_seed1,
        &SigningAuthority { account: &ed_account, generation: 0, next_commitment: &ed_comm2 },
        &payload,
        &mut ed_addr,
        &mut ed_sig,
    )
    .unwrap();
    let ed_ref = hashed::SignerAddressRef::parse(&ed_addr).unwrap();
    let ed_forged =
        hashed::Authority { descriptor: ed_desc, generation: 0, expected_commitment: ed_comm1 };
    assert_eq!(
        hashed::verify_ed25519_signer_address(ed_ref, &ed_sig, &payload, &ed_forged),
        Err(hashed::VerifyError::CommitmentMismatch)
    );
    let ed_proof = hashed::encode_proof(0, &ed_seed1.public_key().bytes, &ed_comm2, &ed_sig);
    assert_eq!(
        hashed::verify_ed25519_proof(ProofRef::parse(&ed_proof).unwrap(), &payload, &ed_forged),
        Err(hashed::VerifyError::CommitmentMismatch)
    );
}

#[test]
fn mldsa_generation_zero_binds_expected_commitment_to_initial_commitment() {
    let master = master_seed(&[55_u8; 32]);
    let payload = Payload { call: b"gen0-bind", extension: b"ext", implicit: b"imp" };
    let mut kgen = KeygenScratch::EMPTY;
    let mut sign_scratch = SignScratch::EMPTY;
    let mut vrfy = VerifyScratch::EMPTY;
    let mut pk = [0_u8; mldsa::PUBLIC_KEY_BYTES];
    let mut sk = SigningKey::ZERO;
    let desc = mldsa::derive_rotating_descriptor(&master, &mut kgen, &mut pk, &mut sk).unwrap();
    mldsa::derive_keypair(&master, MlDsaProfile::Rotating, 1, &mut kgen, &mut pk, &mut sk);
    let comm1 = mldsa::commitment_bytes(&pk);
    let comm2 = [0xAA_u8; mldsa::COMMITMENT_BYTES];
    let account = desc.account_id();
    let mut proof = [0_u8; mldsa::SIGNER_ADDRESS_BYTES];
    mldsa::sign_with_key(
        &sk,
        &pk,
        &mldsa::SignRequest {
            account: &account,
            profile: MlDsaProfile::Rotating,
            generation: 0,
            next_commitment: &comm2,
            payload: &payload,
            randomness: &[0_u8; 32],
        },
        &mut sign_scratch,
        &mut proof,
    )
    .unwrap();
    let proof_ref = mldsa::SignerAddressRef::parse(&proof).unwrap();
    let forged = PqAuthority { descriptor: desc, generation: 0, expected_commitment: comm1 };
    assert_eq!(
        mldsa::verify_authorization(proof_ref, &payload, &forged, &mut vrfy),
        Err(mldsa::VerifyError::CommitmentMismatch)
    );
}

#[test]
fn falcon_generation_zero_binds_expected_commitment_to_initial_commitment() {
    let master = master_seed(&[55_u8; 32]);
    let payload = Payload { call: b"gen0-bind", extension: b"ext", implicit: b"imp" };
    let mut kgen = KeygenScratch512::EMPTY;
    let mut sign_scratch = SignScratch512::EMPTY;
    let mut vrfy = VerifyScratch512::EMPTY;
    let mut pk = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    let mut sk = SecretKey512::ZERO;
    let desc =
        falcon::derive_512_rotating_descriptor(&master, &mut kgen, &mut pk, &mut sk).unwrap();
    let mut seed1 = DerivedSeed::ZERO;
    falcon::derive_seed(
        &master,
        FalconProfile::Rotating512,
        authorization::ROLE_TRANSACTION,
        1,
        &mut seed1,
    )
    .unwrap();
    falcon::keygen_512_from_derived_seed(
        Falcon512Mode::Rotating,
        &seed1,
        &mut kgen,
        &mut pk,
        &mut sk,
    )
    .unwrap();
    let comm1 = falcon::commitment_512_bytes(Falcon512Mode::Rotating, &pk);
    let comm2 = [0xBB_u8; falcon::COMMITMENT_BYTES];
    let account = desc.account_id();
    let mut proof = [0_u8; falcon::SIGNER_ADDRESS_BYTES_512];
    falcon::sign_512_with_key(
        &seed1,
        &sk,
        &pk,
        &Sign512Request {
            account: &account,
            mode: Falcon512Mode::Rotating,
            generation: 0,
            next_commitment: &comm2,
            payload: &payload,
            randomness: &[0x33_u8; 32],
        },
        &mut sign_scratch,
        &mut proof,
    )
    .unwrap();
    let proof_ref = SignerAddress512Ref::parse(&proof).unwrap();
    let forged = PqAuthority { descriptor: desc, generation: 0, expected_commitment: comm1 };
    assert_eq!(
        falcon::verify_512_authorization(proof_ref, &payload, &forged, &mut vrfy),
        Err(falcon::VerifyError::CommitmentMismatch)
    );
}

#[test]
fn oversized_payload_signing_fails_atomically_without_touching_output() {
    let master = master_seed(&[56_u8; 32]);
    let half_plus = vec![0_u8; authorization::MAX_PAYLOAD_BYTES / 2 + 1];
    let oversized = Payload { call: &half_plus, extension: &half_plus, implicit: &[] };

    let mut addr = [0xA5_u8; hashed::SIGNER_ADDRESS_BYTES];
    let mut sig = [0xA5_u8; hashed::SIGNATURE_BYTES];
    assert_eq!(
        hashed::sign_sr25519_from_master(&master, 0, &oversized, &[0_u8; 32], &mut addr, &mut sig),
        Err(hashed::SignError::PayloadTooLarge)
    );
    assert_eq!(addr, [0xA5_u8; hashed::SIGNER_ADDRESS_BYTES]);
    assert_eq!(sig, [0xA5_u8; hashed::SIGNATURE_BYTES]);

    assert_eq!(
        hashed::sign_ed25519_from_master(&master, 0, &oversized, &mut addr, &mut sig),
        Err(hashed::SignError::PayloadTooLarge)
    );
    assert_eq!(addr, [0xA5_u8; hashed::SIGNER_ADDRESS_BYTES]);
    assert_eq!(sig, [0xA5_u8; hashed::SIGNATURE_BYTES]);

    let seed = derived_seed(&[0x44_u8; 32]);
    let mut ml_kgen = KeygenScratch::EMPTY;
    let mut ml_sign = SignScratch::EMPTY;
    let mut ml_out = [0xA5_u8; mldsa::SIGNER_ADDRESS_BYTES];
    assert_eq!(
        mldsa::sign_from_seed(
            &seed,
            &mldsa::SignRequest {
                account: &[1_u8; 32],
                profile: MlDsaProfile::Rotating,
                generation: 0,
                next_commitment: &[2_u8; 64],
                payload: &oversized,
                randomness: &[0_u8; 32],
            },
            &mut ml_kgen,
            &mut ml_sign,
            &mut ml_out,
        ),
        Err(mldsa::SignError::PayloadTooLarge)
    );
    assert_eq!(ml_out, [0xA5_u8; mldsa::SIGNER_ADDRESS_BYTES]);

    let mut f_kgen = KeygenScratch512::EMPTY;
    let mut f_sign = SignScratch512::EMPTY;
    let mut f_out = [0xA5_u8; falcon::SIGNER_ADDRESS_BYTES_512];
    assert_eq!(
        falcon::sign_512_from_seed(
            &seed,
            &Sign512Request {
                account: &[1_u8; 32],
                mode: Falcon512Mode::Rotating,
                generation: 0,
                next_commitment: &[2_u8; 64],
                payload: &oversized,
                randomness: &[0_u8; 32],
            },
            &mut f_kgen,
            &mut f_sign,
            &mut f_out,
        ),
        Err(falcon::SignError::PayloadTooLarge)
    );
    assert_eq!(f_out, [0xA5_u8; falcon::SIGNER_ADDRESS_BYTES_512]);
}
