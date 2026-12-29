//! Golden vectors, hashed-mode round trips, PQ rejection, and negative tests for `bittensor_rpc::btauth`.

use core::str;

use bittensor_crypto::hash::hkdf::HkdfSha256;
use bittensor_crypto::{ed25519, sr25519, ss58};
use bittensor_rpc::btauth::{
    self, DecodeError, DecodedHeaders, EncodeError, EnvelopeError, HashedEnvelopeInput, Payload,
    ReceiverPolicy, SchemeError, Signature, SignatureScheme, SignedHeaders, VerifyError,
    VerifyRequest,
};

use crate::hex;

const FIXED_NONCE: u64 = 1_752_076_800_000_000_000;
const METHOD: &[u8] = b"POST";
const TARGET: &[u8] = b"/generate?stream=false";
const BODY: &[u8] = br#"{"prompt": "hello"}"#;
const ALICE_SR25519_STR: &str = "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY";
const ALICE_ED25519_STR: &str = "5FA9nQDVg267DEd8m1ZypXLBnvN7SFxYwV7ndqSYGiN9TTpu";
const BOB_SR25519_STR: &str = "5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty";
const ALICE_SR25519_SS58: &[u8] = ALICE_SR25519_STR.as_bytes();
const ALICE_ED25519_SS58: &[u8] = ALICE_ED25519_STR.as_bytes();
const BOB_SR25519_SS58: &[u8] = BOB_SR25519_STR.as_bytes();

const GOLDEN_SR25519_PAYLOAD: &[u8] = concat!(
    "btauth/1\n",
    "sr25519\n",
    "POST\n",
    "/generate?stream=false\n",
    "341c57448e531310fbbe83f44cea2a5e838bd9e8a6b82b269f01d0dbbc23c3cc\n",
    "1752076800000000000\n",
    "5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY\n",
    "5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty"
)
.as_bytes();

const GOLDEN_ED25519_SIGNATURE_HEX: &str = concat!(
    "1a6b631988bf1f7ea093ab9d5acf61f05c316d0b0e428b24b487b75a5f6ee0e1",
    "a56a26918fdf871b6cf09437e6588023a4ce423cf622621b2a7feee17612f704",
);

const HASHED_DERIVE_SALT: &[u8] = b"bittensor/hashed/v1/derive";
const HASHED_VECTOR_DESCRIPTOR_HEX: &str =
    "010123c2153ab6fc4d0a3f3cf4b2ffcb1bc0ecc5d6737ecb32addbc1f20fadb3223a";
const HASHED_VECTOR_GEN0_PK_HEX: &str =
    "4220dab7c75d2b0a2088639dc3d314d22f82493cfc86a0efa36e194bc5443612";
const HASHED_VECTOR_SS58: &[u8] = b"5Du5D4jstmEn3QPytQLqgowz2huycvq7XvUFpY8u5PJTx6Dd";

/// A derived hashed v1 identity at generation 0 for signing test fixtures.
struct HashedFixture {
    scheme: SignatureScheme,
    descriptor: [u8; btauth::HASHED_DESCRIPTOR_BYTES],
    initial_commitment: [u8; btauth::ACCOUNT_BYTES],
    gen0_public_key: [u8; btauth::ACCOUNT_BYTES],
    gen0_seed: [u8; btauth::ACCOUNT_BYTES],
    account: [u8; btauth::ACCOUNT_BYTES],
    ss58_bytes: Vec<u8>,
}

/// Derives a hashed v1 sr25519 or ed25519 generation-0 identity from `master_seed`.
fn derive_hashed_fixture(scheme: SignatureScheme, master_seed: &[u8; 32]) -> HashedFixture {
    let wire_tag = match scheme {
        SignatureScheme::Hashed => 1_u8,
        SignatureScheme::HashedEd25519 => 3_u8,
        SignatureScheme::Sr25519 | SignatureScheme::Ed25519 => panic!("expected a hashed scheme"),
    };
    let info = [1_u8, wire_tag, 0, 0, 0, 0, 0, 0, 0, 0];
    let mut gen0_seed = [0_u8; 32];
    HkdfSha256::derive(HASHED_DERIVE_SALT, master_seed, &info, &mut gen0_seed)
        .expect("HKDF-SHA256 derivation succeeds");
    let gen0_public_key = match scheme {
        SignatureScheme::Hashed => {
            let mut keypair = sr25519::Keypair::ZERO;
            keypair.expand(&gen0_seed);
            keypair.public_key().bytes
        }
        SignatureScheme::HashedEd25519 => {
            let mut seed = ed25519::Seed::ZERO;
            seed.fill(&gen0_seed);
            seed.public_key().bytes
        }
        SignatureScheme::Sr25519 | SignatureScheme::Ed25519 => unreachable!(),
    };
    let initial_commitment = btauth::hashed_key_commitment(scheme, &gen0_public_key)
        .expect("hashed scheme computes a key commitment");
    let mut descriptor = [0_u8; btauth::HASHED_DESCRIPTOR_BYTES];
    descriptor[0] = 1;
    descriptor[1] = wire_tag;
    *descriptor[2..].first_chunk_mut::<{ btauth::ACCOUNT_BYTES }>().expect("32 commitment bytes") =
        initial_commitment;
    let account = btauth::hashed_account_id(&descriptor);
    let mut ss58_buf = [0_u8; ss58::MAX_ADDRESS_BYTES];
    let ss58_len = ss58::encode(&account, 42, &mut ss58_buf).expect("SS58 encodes");
    HashedFixture {
        scheme,
        descriptor,
        initial_commitment,
        gen0_public_key,
        gen0_seed,
        account,
        ss58_bytes: Vec::from(&ss58_buf[..ss58_len]),
    }
}

/// Signs `payload` into a 138-byte `BTHMSG01` envelope using `fixture` at `generation`.
fn sign_hashed_envelope(
    fixture: &HashedFixture,
    payload: &[u8],
    generation: u64,
) -> [u8; btauth::HASHED_SIGNATURE_BYTES] {
    let message_len = btauth::hashed_message_payload_len(payload.len()).expect("length fits");
    let mut message = vec![0_u8; message_len];
    assert_eq!(
        btauth::encode_hashed_message_payload(&fixture.account, payload, &mut message),
        Some(message_len)
    );
    let raw_signature = match fixture.scheme {
        SignatureScheme::Hashed => {
            let mut keypair = sr25519::Keypair::ZERO;
            keypair.expand(&fixture.gen0_seed);
            let mut signature = [0_u8; btauth::SIGNATURE_BYTES];
            keypair
                .sign(
                    &sr25519::SignInput { context: b"substrate", message: &message },
                    &[0x42_u8; sr25519::ENTROPY_BYTES],
                    &mut signature,
                )
                .expect("sr25519 signs");
            signature
        }
        SignatureScheme::HashedEd25519 => {
            let mut seed = ed25519::Seed::ZERO;
            seed.fill(&fixture.gen0_seed);
            seed.sign(&message).expect("ed25519 signs").bytes
        }
        SignatureScheme::Sr25519 | SignatureScheme::Ed25519 => unreachable!(),
    };
    let mut envelope = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
    let account = btauth::encode_hashed_envelope(
        &HashedEnvelopeInput {
            scheme: fixture.scheme,
            generation,
            initial_commitment: &fixture.initial_commitment,
            public_key: &fixture.gen0_public_key,
            signature: &raw_signature,
        },
        &mut envelope,
    )
    .expect("valid envelope encodes");
    assert_eq!(account, fixture.account);
    envelope
}

/// Encodes `payload` into a `Vec<u8>`.
fn encode_payload(payload: &Payload<'_>) -> Vec<u8> {
    let plan = payload.measure().expect("valid payload");
    let mut output = vec![0_u8; plan.len()];
    assert_eq!(plan.write(&mut output), Some(output.len()));
    output
}

/// Encodes `headers` into a `Vec<u8>`.
fn encode_signed_headers(headers: &SignedHeaders<'_>) -> Vec<u8> {
    let plan = headers.measure().expect("valid signed headers");
    let mut output = vec![0_u8; plan.len()];
    assert_eq!(plan.write(&mut output), Some(output.len()));
    output
}

#[test]
fn golden_sr25519_payload_and_ed25519_signature_vectors_match() {
    let sr_payload = encode_payload(&Payload {
        scheme: SignatureScheme::Sr25519,
        method: METHOD,
        target: TARGET,
        body: BODY,
        nonce_ns: FIXED_NONCE,
        sender: ALICE_SR25519_SS58,
        receiver: Some(BOB_SR25519_SS58),
    });
    assert_eq!(sr_payload, GOLDEN_SR25519_PAYLOAD);

    let ed_signature: [u8; btauth::SIGNATURE_BYTES] = hex::array(GOLDEN_ED25519_SIGNATURE_HEX);
    let ed_payload = encode_payload(&Payload {
        scheme: SignatureScheme::Ed25519,
        method: METHOD,
        target: TARGET,
        body: BODY,
        nonce_ns: FIXED_NONCE,
        sender: ALICE_ED25519_SS58,
        receiver: Some(BOB_SR25519_SS58),
    });
    let alice_ed_account =
        ss58::decode(ALICE_ED25519_SS58).expect("valid Alice Ed25519").account_id;
    assert_eq!(
        btauth::verify_payload_scratch_len(SignatureScheme::Ed25519, ed_payload.len()),
        Some(0)
    );
    assert_eq!(
        btauth::verify_payload_signature(
            SignatureScheme::Ed25519,
            &alice_ed_account,
            &ed_payload,
            Signature::Ed25519(&ed_signature),
            &mut [],
        ),
        Ok(())
    );

    let wire_headers = encode_signed_headers(&SignedHeaders {
        nonce_ns: FIXED_NONCE,
        sender: ALICE_ED25519_SS58,
        receiver: Some(BOB_SR25519_SS58),
        signature: Signature::Ed25519(&ed_signature),
    });
    let mut sig_buf = [0_u8; btauth::SIGNATURE_BYTES];
    let decoded = btauth::decode_headers(&wire_headers, &mut sig_buf).expect("headers decode");
    assert_eq!(decoded.scheme(), SignatureScheme::Ed25519);
    assert_eq!(decoded.nonce_ns, FIXED_NONCE);
    assert_eq!(decoded.sender, ALICE_ED25519_SS58);
    assert_eq!(decoded.receiver, Some(BOB_SR25519_SS58));
    assert_eq!(decoded.signature, Signature::Ed25519(&ed_signature));

    let request = VerifyRequest {
        expected_scheme: SignatureScheme::Ed25519,
        method: METHOD,
        target: TARGET,
        body: BODY,
        receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
    };
    let scratch_len =
        btauth::verify_request_scratch_len(&request, &decoded).expect("scratch len computed");
    let mut scratch = vec![0xA5_u8; scratch_len];
    assert_eq!(btauth::verify_request(&request, &decoded, &mut scratch), Ok(()));
    assert_eq!(scratch, vec![0_u8; scratch_len]);
}

#[test]
fn classical_sr25519_round_trips_without_crypto_header() {
    let mut keypair = sr25519::Keypair::ZERO;
    keypair.expand(&[0x11_u8; 32]);
    let account = keypair.public_key().bytes;
    let mut ss58_buf = [0_u8; ss58::MAX_ADDRESS_BYTES];
    let ss58_len = ss58::encode(&account, 42, &mut ss58_buf).expect("SS58 encodes");
    let sender = &ss58_buf[..ss58_len];

    let payload = encode_payload(&Payload {
        scheme: SignatureScheme::Sr25519,
        method: b"get",
        target: b"/health",
        body: b"",
        nonce_ns: FIXED_NONCE,
        sender,
        receiver: None,
    });
    let mut signature = [0_u8; btauth::SIGNATURE_BYTES];
    keypair
        .sign(
            &sr25519::SignInput { context: b"substrate", message: &payload },
            &[0x22_u8; sr25519::ENTROPY_BYTES],
            &mut signature,
        )
        .expect("sr25519 signs");
    let wire_headers = encode_signed_headers(&SignedHeaders {
        nonce_ns: FIXED_NONCE,
        sender,
        receiver: None,
        signature: Signature::Sr25519(&signature),
    });
    let wire_text = str::from_utf8(&wire_headers).expect("headers are ASCII");
    assert!(!wire_text.contains("X-Bittensor-Crypto"));

    let mut sig_buf = [0_u8; btauth::SIGNATURE_BYTES];
    let decoded = btauth::decode_headers(&wire_headers, &mut sig_buf).expect("decodes");
    assert_eq!(decoded.scheme(), SignatureScheme::Sr25519);
    assert_eq!(decoded.receiver, None);

    let request = VerifyRequest {
        expected_scheme: SignatureScheme::Sr25519,
        method: b"GET",
        target: b"/health",
        body: b"",
        receiver_policy: ReceiverPolicy::Optional(BOB_SR25519_SS58),
    };
    let scratch_len = btauth::verify_request_scratch_len(&request, &decoded).expect("scratch len");
    let mut scratch = vec![0_u8; scratch_len];
    assert_eq!(btauth::verify_request(&request, &decoded, &mut scratch), Ok(()));
}

#[test]
fn hashed_sr25519_matches_recovery_vector_and_round_trips() {
    let fixture = derive_hashed_fixture(SignatureScheme::Hashed, &[0x03_u8; 32]);
    assert_eq!(fixture.gen0_public_key, hex::array::<32>(HASHED_VECTOR_GEN0_PK_HEX));
    assert_eq!(fixture.descriptor, hex::array::<34>(HASHED_VECTOR_DESCRIPTOR_HEX));
    assert_eq!(fixture.ss58_bytes.as_slice(), HASHED_VECTOR_SS58);

    let payload = encode_payload(&Payload {
        scheme: SignatureScheme::Hashed,
        method: METHOD,
        target: TARGET,
        body: BODY,
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
    });
    assert!(payload.starts_with(b"btauth/1\nhashed\nPOST\n/generate?stream=false\n"));

    let envelope = sign_hashed_envelope(&fixture, &payload, 1);
    let wire_headers = encode_signed_headers(&SignedHeaders {
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
        signature: Signature::Hashed(&envelope),
    });
    let wire_text = str::from_utf8(&wire_headers).expect("headers are ASCII");
    assert!(wire_text.contains("X-Bittensor-Crypto: hashed\r\n"));

    let mut sig_buf = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
    let decoded = btauth::decode_headers(&wire_headers, &mut sig_buf).expect("hashed decodes");
    assert_eq!(decoded.scheme(), SignatureScheme::Hashed);
    assert_eq!(decoded.signature, Signature::Hashed(&envelope));

    let request = VerifyRequest {
        expected_scheme: SignatureScheme::Hashed,
        method: METHOD,
        target: TARGET,
        body: BODY,
        receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
    };
    let scratch_len = btauth::verify_request_scratch_len(&request, &decoded).expect("scratch len");
    let mut scratch = vec![0x5A_u8; scratch_len];
    assert_eq!(btauth::verify_request(&request, &decoded, &mut scratch), Ok(()));
    assert_eq!(scratch, vec![0_u8; scratch_len]);

    let payload_scratch_len =
        btauth::verify_payload_scratch_len(SignatureScheme::Hashed, payload.len())
            .expect("payload scratch len");
    assert_eq!(payload_scratch_len, scratch_len);
    let mut payload_scratch = vec![0x5A_u8; payload_scratch_len];
    assert_eq!(
        btauth::verify_payload_signature(
            SignatureScheme::Hashed,
            &fixture.account,
            &payload,
            Signature::Hashed(&envelope),
            &mut payload_scratch,
        ),
        Ok(())
    );
    assert_eq!(payload_scratch, vec![0_u8; payload_scratch_len]);
}

#[test]
fn hashed_ed25519_round_trips_end_to_end() {
    let fixture = derive_hashed_fixture(SignatureScheme::HashedEd25519, &[0x05_u8; 32]);
    let payload = encode_payload(&Payload {
        scheme: SignatureScheme::HashedEd25519,
        method: b"post",
        target: TARGET,
        body: BODY,
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
    });
    assert!(payload.starts_with(b"btauth/1\nhashed-ed25519\nPOST\n/generate?stream=false\n"));

    let envelope = sign_hashed_envelope(&fixture, &payload, 4);
    let wire_headers = encode_signed_headers(&SignedHeaders {
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
        signature: Signature::HashedEd25519(&envelope),
    });
    let wire_text = str::from_utf8(&wire_headers).expect("headers are ASCII");
    assert!(wire_text.contains("X-Bittensor-Crypto: hashed-ed25519\r\n"));

    let mut sig_buf = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
    let decoded =
        btauth::decode_headers(&wire_headers, &mut sig_buf).expect("hashed-ed25519 decodes");
    assert_eq!(decoded.scheme(), SignatureScheme::HashedEd25519);

    let request = VerifyRequest {
        expected_scheme: SignatureScheme::HashedEd25519,
        method: METHOD,
        target: TARGET,
        body: BODY,
        receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
    };
    let scratch_len = btauth::verify_request_scratch_len(&request, &decoded).expect("scratch len");
    let mut scratch = vec![0_u8; scratch_len];
    assert_eq!(btauth::verify_request(&request, &decoded, &mut scratch), Ok(()));
}

#[test]
fn scheme_parsing_accepts_all_four_and_rejects_every_pq_profile() {
    let supported: [(SignatureScheme, u8, &str, usize, bool, bool); 4] = [
        (SignatureScheme::Ed25519, 0, "ed25519", btauth::SIGNATURE_BYTES, true, false),
        (SignatureScheme::Sr25519, 1, "sr25519", btauth::SIGNATURE_BYTES, false, false),
        (SignatureScheme::Hashed, 4, "hashed", btauth::HASHED_SIGNATURE_BYTES, true, true),
        (
            SignatureScheme::HashedEd25519,
            6,
            "hashed-ed25519",
            btauth::HASHED_SIGNATURE_BYTES,
            true,
            true,
        ),
    ];
    for (scheme, code, name, sig_len, emits_header, is_hashed) in supported {
        assert_eq!(scheme.crypto_type(), code);
        assert_eq!(SignatureScheme::parse_crypto_type(code), Ok(scheme));
        assert_eq!(scheme.name(), name);
        assert_eq!(SignatureScheme::parse(name.as_bytes()), Ok(scheme));
        assert_eq!(scheme.signature_len(), sig_len);
        assert_eq!(scheme.emits_crypto_header(), emits_header);
        assert_eq!(scheme.is_hashed(), is_hashed);
    }

    assert_eq!(SignatureScheme::parse(b"SR25519"), Ok(SignatureScheme::Sr25519));
    assert_eq!(SignatureScheme::parse(b" sr "), Ok(SignatureScheme::Sr25519));
    assert_eq!(SignatureScheme::parse(b"1"), Ok(SignatureScheme::Sr25519));
    assert_eq!(SignatureScheme::parse(b"ED"), Ok(SignatureScheme::Ed25519));
    assert_eq!(SignatureScheme::parse(b"0"), Ok(SignatureScheme::Ed25519));
    assert_eq!(SignatureScheme::parse(b"4"), Ok(SignatureScheme::Hashed));
    assert_eq!(SignatureScheme::parse(b" HASHED-ED25519 "), Ok(SignatureScheme::HashedEd25519));
    assert_eq!(SignatureScheme::parse(b"6"), Ok(SignatureScheme::HashedEd25519));

    for pq_code in 7_u8..=12_u8 {
        assert_eq!(
            SignatureScheme::parse_crypto_type(pq_code),
            Err(SchemeError::UnsupportedPostQuantum)
        );
        let decimal = format!("{pq_code}");
        assert_eq!(
            SignatureScheme::parse(decimal.as_bytes()),
            Err(SchemeError::UnsupportedPostQuantum)
        );
    }

    let pq_names: [&[u8]; 13] = [
        b"mldsa65",
        b"MLDSA65",
        b"ms",
        b"ml-dsa-65",
        b"mldsa",
        b"ml-dsa",
        b"falcon512",
        b"Falcon-512",
        b"hashed-falcon512",
        b"falcon1024",
        b"falcon-1024",
        b"hashed-falcon1024",
        b"  ML-DSA-65  ",
    ];
    for name in pq_names {
        assert_eq!(SignatureScheme::parse(name), Err(SchemeError::UnsupportedPostQuantum));
    }

    let unknown: [&[u8]; 8] = [b"", b"   ", b"ecdsa", b"2", b"3", b"5", b"13", b"256"];
    for name in unknown {
        assert_eq!(SignatureScheme::parse(name), Err(SchemeError::UnknownScheme));
    }
    for code in [2_u8, 3, 5, 13, 99, u8::MAX] {
        assert_eq!(SignatureScheme::parse_crypto_type(code), Err(SchemeError::UnknownScheme));
    }
}

#[test]
fn pq_crypto_headers_are_rejected_during_header_decoding() {
    let sig_hex = "ab".repeat(btauth::SIGNATURE_BYTES);
    for pq_header in [
        "mldsa65",
        "ms",
        "falcon512",
        "hashed-falcon512",
        "falcon1024",
        "hashed-falcon1024",
        "7",
        "8",
        "9",
        "10",
        "11",
        "12",
    ] {
        let headers = format!(
            "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: {ALICE_SR25519_STR}\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Crypto: {pq_header}\r\nX-Bittensor-Signature: 0x{sig_hex}"
        );
        let mut output = [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES];
        assert_eq!(
            btauth::decode_headers(headers.as_bytes(), &mut output),
            Err(DecodeError::InvalidScheme(SchemeError::UnsupportedPostQuantum))
        );
        assert_eq!(output, [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES]);
    }
}

#[test]
fn encode_hashed_envelope_rejects_gen0_classical_zero_and_mismatched_commitment() {
    let fixture = derive_hashed_fixture(SignatureScheme::Hashed, &[0x03_u8; 32]);
    let other_fixture = derive_hashed_fixture(SignatureScheme::Hashed, &[0x09_u8; 32]);
    let raw_sig = [0x11_u8; btauth::SIGNATURE_BYTES];
    let mut untouched = [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES];

    let cases = [
        (
            HashedEnvelopeInput {
                scheme: SignatureScheme::Hashed,
                generation: 0,
                initial_commitment: &fixture.initial_commitment,
                public_key: &fixture.gen0_public_key,
                signature: &raw_sig,
            },
            EnvelopeError::InvalidGeneration,
        ),
        (
            HashedEnvelopeInput {
                scheme: SignatureScheme::Sr25519,
                generation: 1,
                initial_commitment: &fixture.initial_commitment,
                public_key: &fixture.gen0_public_key,
                signature: &raw_sig,
            },
            EnvelopeError::UnsupportedScheme,
        ),
        (
            HashedEnvelopeInput {
                scheme: SignatureScheme::Hashed,
                generation: 1,
                initial_commitment: &[0_u8; btauth::ACCOUNT_BYTES],
                public_key: &fixture.gen0_public_key,
                signature: &raw_sig,
            },
            EnvelopeError::InvalidCommitment,
        ),
        (
            HashedEnvelopeInput {
                scheme: SignatureScheme::Hashed,
                generation: 1,
                initial_commitment: &other_fixture.initial_commitment,
                public_key: &fixture.gen0_public_key,
                signature: &raw_sig,
            },
            EnvelopeError::CommitmentMismatch,
        ),
    ];
    for (input, expected_error) in cases {
        assert_eq!(btauth::encode_hashed_envelope(&input, &mut untouched), Err(expected_error));
        assert_eq!(untouched, [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES]);
    }
    assert_eq!(
        btauth::hashed_key_commitment(SignatureScheme::Sr25519, &fixture.gen0_public_key),
        None
    );
    assert_eq!(
        btauth::hashed_key_commitment(SignatureScheme::Ed25519, &fixture.gen0_public_key),
        None
    );
}

#[test]
fn parse_and_verify_hashed_envelope_reject_mismatches_and_corruptions() {
    let fixture = derive_hashed_fixture(SignatureScheme::Hashed, &[0x03_u8; 32]);
    let other_fixture = derive_hashed_fixture(SignatureScheme::Hashed, &[0x09_u8; 32]);
    let payload = encode_payload(&Payload {
        scheme: SignatureScheme::Hashed,
        method: METHOD,
        target: TARGET,
        body: BODY,
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
    });
    let valid_envelope = sign_hashed_envelope(&fixture, &payload, 1);

    assert_eq!(
        btauth::parse_hashed_envelope(&valid_envelope, SignatureScheme::Sr25519, &fixture.account),
        Err(VerifyError::SchemeMismatch)
    );
    assert_eq!(
        btauth::parse_hashed_envelope(
            &valid_envelope,
            SignatureScheme::HashedEd25519,
            &fixture.account
        ),
        Err(VerifyError::SchemeMismatch)
    );
    assert_eq!(
        btauth::parse_hashed_envelope(
            &valid_envelope,
            SignatureScheme::Hashed,
            &other_fixture.account
        ),
        Err(VerifyError::AccountMismatch)
    );

    let mut wrong_magic = valid_envelope;
    wrong_magic[7] = b'2';
    let mut wrong_version = valid_envelope;
    wrong_version[8] = 2;
    let mut unknown_wire_scheme = valid_envelope;
    unknown_wire_scheme[9] = 2;
    let mut zero_commitment = valid_envelope;
    zero_commitment[10..42].fill(0);
    let mut wrong_pk = valid_envelope;
    wrong_pk[42] ^= 0x01;

    for (corrupt, expected) in [
        (wrong_magic, VerifyError::MalformedEnvelope),
        (wrong_version, VerifyError::UnsupportedEnvelopeVersion),
        (unknown_wire_scheme, VerifyError::MalformedEnvelope),
        (zero_commitment, VerifyError::MalformedEnvelope),
        (wrong_pk, VerifyError::CommitmentMismatch),
    ] {
        assert_eq!(
            btauth::parse_hashed_envelope(&corrupt, SignatureScheme::Hashed, &fixture.account),
            Err(expected)
        );
    }

    let mut tampered_sig = valid_envelope;
    tampered_sig[74] ^= 0x01;
    let scratch_len =
        btauth::verify_payload_scratch_len(SignatureScheme::Hashed, payload.len()).unwrap();
    let mut scratch = vec![0_u8; scratch_len];
    assert_eq!(
        btauth::verify_payload_signature(
            SignatureScheme::Hashed,
            &fixture.account,
            &payload,
            Signature::Hashed(&tampered_sig),
            &mut scratch,
        ),
        Err(VerifyError::SignatureMismatch)
    );
}

/// Builds a `VerifyRequest` for the standard golden method, target, and body.
const fn standard_request<'input>(
    expected_scheme: SignatureScheme,
    receiver_policy: &ReceiverPolicy<'input>,
) -> VerifyRequest<'input> {
    VerifyRequest {
        expected_scheme,
        method: METHOD,
        target: TARGET,
        body: BODY,
        receiver_policy: *receiver_policy,
    }
}

#[test]
fn request_verification_rejects_scheme_and_receiver_mismatches_before_scratch() {
    let fixture = derive_hashed_fixture(SignatureScheme::Hashed, &[0x03_u8; 32]);
    let payload = encode_payload(&Payload {
        scheme: SignatureScheme::Hashed,
        method: METHOD,
        target: TARGET,
        body: BODY,
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
    });
    let envelope = sign_hashed_envelope(&fixture, &payload, 2);
    let wire_headers = encode_signed_headers(&SignedHeaders {
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
        signature: Signature::Hashed(&envelope),
    });
    let mut sig_buf = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
    let decoded = btauth::decode_headers(&wire_headers, &mut sig_buf).expect("decodes");
    let mut scratch = vec![0xA5_u8; 512];

    for (request, expected) in [
        (
            standard_request(SignatureScheme::Sr25519, &ReceiverPolicy::Required(BOB_SR25519_SS58)),
            VerifyError::SchemeMismatch,
        ),
        (
            standard_request(
                SignatureScheme::Hashed,
                &ReceiverPolicy::Required(ALICE_SR25519_SS58),
            ),
            VerifyError::ReceiverMismatch,
        ),
        (
            standard_request(
                SignatureScheme::Hashed,
                &ReceiverPolicy::Optional(ALICE_SR25519_SS58),
            ),
            VerifyError::ReceiverMismatch,
        ),
    ] {
        assert_eq!(btauth::verify_request(&request, &decoded, &mut scratch), Err(expected));
        assert!(scratch.iter().all(|&byte| byte == 0xA5));
    }

    let unbound_headers = encode_signed_headers(&SignedHeaders {
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: None,
        signature: Signature::Hashed(&envelope),
    });
    let mut unbound_sig_buf = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
    let unbound = btauth::decode_headers(&unbound_headers, &mut unbound_sig_buf).expect("decodes");
    let require_receiver =
        standard_request(SignatureScheme::Hashed, &ReceiverPolicy::Required(BOB_SR25519_SS58));
    assert_eq!(
        btauth::verify_request(&require_receiver, &unbound, &mut scratch),
        Err(VerifyError::ReceiverMismatch)
    );
}

#[test]
fn request_verification_rejects_tampered_body_method_and_target() {
    let fixture = derive_hashed_fixture(SignatureScheme::Hashed, &[0x03_u8; 32]);
    let payload = encode_payload(&Payload {
        scheme: SignatureScheme::Hashed,
        method: METHOD,
        target: TARGET,
        body: BODY,
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
    });
    let envelope = sign_hashed_envelope(&fixture, &payload, 2);
    let wire_headers = encode_signed_headers(&SignedHeaders {
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
        signature: Signature::Hashed(&envelope),
    });
    let mut sig_buf = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
    let decoded = btauth::decode_headers(&wire_headers, &mut sig_buf).expect("decodes");
    let mut scratch = vec![0_u8; 512];

    for request in [
        VerifyRequest {
            expected_scheme: SignatureScheme::Hashed,
            method: METHOD,
            target: TARGET,
            body: b"tampered",
            receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
        },
        VerifyRequest {
            expected_scheme: SignatureScheme::Hashed,
            method: b"DELETE",
            target: TARGET,
            body: BODY,
            receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
        },
        VerifyRequest {
            expected_scheme: SignatureScheme::Hashed,
            method: METHOD,
            target: b"/admin",
            body: BODY,
            receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
        },
    ] {
        assert_eq!(
            btauth::verify_request(&request, &decoded, &mut scratch),
            Err(VerifyError::SignatureMismatch)
        );
    }
}

#[test]
fn header_decoding_accepts_lowercased_names_and_rejects_missing_or_duplicate_fields() {
    let ed_signature: [u8; btauth::SIGNATURE_BYTES] = hex::array(GOLDEN_ED25519_SIGNATURE_HEX);
    let lowered = format!(
        "host: example.com\nx-bittensor-version: 1\nx-bittensor-hotkey: {ALICE_ED25519_STR}\nx-bittensor-receiver: {BOB_SR25519_STR}\nx-bittensor-nonce: {FIXED_NONCE}\nx-bittensor-crypto: 0\nx-bittensor-signature: {GOLDEN_ED25519_SIGNATURE_HEX}\n"
    );
    let mut sig_buf = [0_u8; btauth::SIGNATURE_BYTES];
    let decoded = btauth::decode_headers(lowered.as_bytes(), &mut sig_buf).expect("decodes");
    assert_eq!(decoded.scheme(), SignatureScheme::Ed25519);
    assert_eq!(decoded.signature, Signature::Ed25519(&ed_signature));

    let sig = format!("0x{GOLDEN_ED25519_SIGNATURE_HEX}");
    let cases = [
        (
            format!(
                "X-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Signature: {sig}"
            ),
            DecodeError::MissingVersion,
        ),
        (
            format!(
                "X-Bittensor-Version: 2\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Signature: {sig}"
            ),
            DecodeError::UnsupportedVersion,
        ),
        (
            format!(
                "X-Bittensor-Version: 1\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Signature: {sig}"
            ),
            DecodeError::MissingSender,
        ),
        (
            format!(
                "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Signature: {sig}"
            ),
            DecodeError::MissingNonce,
        ),
        (
            format!(
                "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 1"
            ),
            DecodeError::MissingSignature,
        ),
        (
            format!(
                "X-Bittensor-Version: 1\r\nx-bittensor-version: 1\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Signature: {sig}"
            ),
            DecodeError::DuplicateHeader,
        ),
    ];
    for (raw, expected) in cases {
        let mut output = [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES];
        assert_eq!(btauth::decode_headers(raw.as_bytes(), &mut output), Err(expected));
        assert_eq!(output, [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES]);
    }
}

#[test]
fn header_decoding_rejects_malformed_values_and_framing() {
    let sig = format!("0x{GOLDEN_ED25519_SIGNATURE_HEX}");
    let cases = [
        (
            format!(
                "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: +1\r\nX-Bittensor-Signature: {sig}"
            ),
            DecodeError::MalformedNonce,
        ),
        (
            format!(
                "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 18446744073709551616\r\nX-Bittensor-Signature: {sig}"
            ),
            DecodeError::MalformedNonce,
        ),
        (
            format!(
                "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Crypto: ecdsa\r\nX-Bittensor-Signature: {sig}"
            ),
            DecodeError::InvalidScheme(SchemeError::UnknownScheme),
        ),
        (
            format!(
                "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Signature: 0xnothex"
            ),
            DecodeError::MalformedSignature,
        ),
        (
            format!(
                "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Crypto: hashed\r\nX-Bittensor-Signature: {sig}"
            ),
            DecodeError::SignatureLengthMismatch,
        ),
        (String::from("X-Bittensor-Version 1"), DecodeError::MalformedHeader),
        (
            format!(
                "X-Bittensor-Version: 1\r\n\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Signature: {sig}"
            ),
            DecodeError::MalformedHeader,
        ),
        (
            format!(
                "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 1\rX-Bittensor-Signature: {sig}"
            ),
            DecodeError::MalformedHeader,
        ),
    ];
    for (raw, expected) in cases {
        let mut output = [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES];
        assert_eq!(btauth::decode_headers(raw.as_bytes(), &mut output), Err(expected));
        assert_eq!(output, [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES]);
    }

    let invalid_sender = format!(
        "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: badss58\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Signature: {sig}"
    );
    let mut output = [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES];
    assert!(matches!(
        btauth::decode_headers(invalid_sender.as_bytes(), &mut output),
        Err(DecodeError::InvalidAddress(_))
    ));
    assert_eq!(output, [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES]);
}

#[test]
fn header_decoding_rejects_trailing_bare_cr_and_double_cr_lf() {
    let sig = format!("0x{GOLDEN_ED25519_SIGNATURE_HEX}");
    let base = format!(
        "X-Bittensor-Version: 1\r\nX-Bittensor-Hotkey: {ALICE_ED25519_STR}\r\nX-Bittensor-Nonce: 1\r\nX-Bittensor-Signature: {sig}"
    );
    for suffix in ["\r\r\n", "\r"] {
        let raw = format!("{base}{suffix}");
        let mut output = [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES];
        assert_eq!(
            btauth::decode_headers(raw.as_bytes(), &mut output),
            Err(DecodeError::MalformedHeader)
        );
        assert_eq!(output, [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES]);
    }
    let valid_trailing_crlf = format!("{base}\r\n");
    let mut crlf_sig = [0_u8; btauth::SIGNATURE_BYTES];
    let crlf_decoded =
        btauth::decode_headers(valid_trailing_crlf.as_bytes(), &mut crlf_sig).expect("valid CRLF");
    assert_eq!(crlf_decoded.scheme(), SignatureScheme::Sr25519);
}

#[test]
fn short_buffers_fail_atomically_for_encoding_and_decoding() {
    let fixture = derive_hashed_fixture(SignatureScheme::Hashed, &[0x03_u8; 32]);
    let payload = encode_payload(&Payload {
        scheme: SignatureScheme::Hashed,
        method: METHOD,
        target: TARGET,
        body: BODY,
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
    });
    let envelope = sign_hashed_envelope(&fixture, &payload, 1);

    let signed_headers = SignedHeaders {
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
        signature: Signature::Hashed(&envelope),
    };
    let headers_plan = signed_headers.measure().expect("measures");
    assert!(!headers_plan.is_empty());
    let mut wire = vec![0xA5_u8; headers_plan.len()];
    for cap in 0..headers_plan.len() {
        assert_eq!(headers_plan.write(&mut wire[..cap]), None);
        assert!(wire.iter().all(|&byte| byte == 0xA5));
    }
    assert_eq!(headers_plan.write(&mut wire), Some(headers_plan.len()));

    let mut sig_out = [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES];
    for cap in 0..btauth::HASHED_SIGNATURE_BYTES {
        assert_eq!(
            btauth::decode_headers(&wire, &mut sig_out[..cap]),
            Err(DecodeError::OutputTooSmall)
        );
        assert_eq!(sig_out, [0xA5_u8; btauth::HASHED_SIGNATURE_BYTES]);
    }
    let msg_len = btauth::hashed_message_payload_len(payload.len()).expect("len");
    let mut msg_out = vec![0xA5_u8; msg_len];
    for cap in 0..msg_len {
        assert_eq!(
            btauth::encode_hashed_message_payload(&fixture.account, &payload, &mut msg_out[..cap]),
            None
        );
        assert!(msg_out.iter().all(|&byte| byte == 0xA5));
    }
}

#[test]
fn short_scratch_fails_atomically_for_verification() {
    let fixture = derive_hashed_fixture(SignatureScheme::Hashed, &[0x03_u8; 32]);
    let payload = encode_payload(&Payload {
        scheme: SignatureScheme::Hashed,
        method: METHOD,
        target: TARGET,
        body: BODY,
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
    });
    let envelope = sign_hashed_envelope(&fixture, &payload, 1);
    let wire = encode_signed_headers(&SignedHeaders {
        nonce_ns: FIXED_NONCE,
        sender: &fixture.ss58_bytes,
        receiver: Some(BOB_SR25519_SS58),
        signature: Signature::Hashed(&envelope),
    });
    let mut sig_out = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
    let decoded = btauth::decode_headers(&wire, &mut sig_out).expect("decodes");
    let request = VerifyRequest {
        expected_scheme: SignatureScheme::Hashed,
        method: METHOD,
        target: TARGET,
        body: BODY,
        receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
    };
    let scratch_len = btauth::verify_request_scratch_len(&request, &decoded).expect("scratch len");
    let mut scratch = vec![0xA5_u8; scratch_len];
    for cap in 0..scratch_len {
        assert_eq!(
            btauth::verify_request(&request, &decoded, &mut scratch[..cap]),
            Err(VerifyError::ScratchTooSmall)
        );
        assert!(scratch.iter().all(|&byte| byte == 0xA5));
        assert_eq!(
            btauth::verify_payload_signature(
                SignatureScheme::Hashed,
                &fixture.account,
                &payload,
                Signature::Hashed(&envelope),
                &mut scratch[..cap],
            ),
            Err(VerifyError::ScratchTooSmall)
        );
        assert!(scratch.iter().all(|&byte| byte == 0xA5));
    }
    assert_eq!(btauth::verify_request(&request, &decoded, &mut scratch), Ok(()));
}

#[test]
fn signature_decode_enforces_exact_length_per_scheme() {
    let short = [0_u8; btauth::SIGNATURE_BYTES - 1];
    let classical = [0_u8; btauth::SIGNATURE_BYTES];
    let hashed = [0_u8; btauth::HASHED_SIGNATURE_BYTES];
    let long = [0_u8; btauth::HASHED_SIGNATURE_BYTES + 1];

    assert_eq!(Signature::decode(SignatureScheme::Sr25519, &short), None);
    assert_eq!(
        Signature::decode(SignatureScheme::Sr25519, &classical),
        Some(Signature::Sr25519(&classical))
    );
    assert_eq!(Signature::decode(SignatureScheme::Sr25519, &hashed), None);

    assert_eq!(Signature::decode(SignatureScheme::Ed25519, &short), None);
    assert_eq!(
        Signature::decode(SignatureScheme::Ed25519, &classical),
        Some(Signature::Ed25519(&classical))
    );
    assert_eq!(Signature::decode(SignatureScheme::Ed25519, &hashed), None);

    assert_eq!(Signature::decode(SignatureScheme::Hashed, &classical), None);
    assert_eq!(
        Signature::decode(SignatureScheme::Hashed, &hashed),
        Some(Signature::Hashed(&hashed))
    );
    assert_eq!(Signature::decode(SignatureScheme::Hashed, &long), None);

    assert_eq!(Signature::decode(SignatureScheme::HashedEd25519, &classical), None);
    assert_eq!(
        Signature::decode(SignatureScheme::HashedEd25519, &hashed),
        Some(Signature::HashedEd25519(&hashed))
    );
    assert_eq!(Signature::decode(SignatureScheme::HashedEd25519, &long), None);
}

#[test]
fn verify_request_and_scratch_len_share_error_precedence() {
    let raw_sig = [0x11_u8; btauth::SIGNATURE_BYTES];
    let bad_sender_headers = DecodedHeaders {
        nonce_ns: FIXED_NONCE,
        sender: b"not-valid-ss58",
        receiver: Some(BOB_SR25519_SS58),
        signature: Signature::Ed25519(&raw_sig),
    };
    let mut scratch = [0xA5_u8; 512];
    let cases: [(VerifyRequest<'_>, VerifyError); 4] = [
        (
            VerifyRequest {
                expected_scheme: SignatureScheme::Ed25519,
                method: b"PO\nST",
                target: TARGET,
                body: BODY,
                receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
            },
            VerifyError::InvalidPayload(EncodeError::UnexpectedLineBreak),
        ),
        (
            VerifyRequest {
                expected_scheme: SignatureScheme::Ed25519,
                method: b"\xFF",
                target: TARGET,
                body: BODY,
                receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
            },
            VerifyError::InvalidPayload(EncodeError::MalformedLine),
        ),
        (
            VerifyRequest {
                expected_scheme: SignatureScheme::Ed25519,
                method: METHOD,
                target: b"/bad\rtarget",
                body: BODY,
                receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
            },
            VerifyError::InvalidPayload(EncodeError::UnexpectedLineBreak),
        ),
        (
            VerifyRequest {
                expected_scheme: SignatureScheme::Ed25519,
                method: METHOD,
                target: b"/bad\xFFtarget",
                body: BODY,
                receiver_policy: ReceiverPolicy::Required(BOB_SR25519_SS58),
            },
            VerifyError::InvalidPayload(EncodeError::MalformedLine),
        ),
    ];
    for (request, expected) in cases {
        assert_eq!(
            btauth::verify_request_scratch_len(&request, &bad_sender_headers),
            Err(expected)
        );
        assert_eq!(
            btauth::verify_request(&request, &bad_sender_headers, &mut scratch),
            Err(expected)
        );
        assert_eq!(scratch, [0xA5_u8; 512]);
    }
}
