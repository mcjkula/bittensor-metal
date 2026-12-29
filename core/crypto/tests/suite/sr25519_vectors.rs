//! Every row of the sr25519 tables of `vectors::crypto` and `vectors::foreign`, and the transcript
//! frame bound on the lengths of the signed context and message.

use bittensor_crypto::merlin::LengthError;
use bittensor_crypto::sr25519::{self, Keypair, SignError, SignInput, Signature, VerifyError};
use vectors::foreign;
use vectors::table::Row;

/// The first length a Merlin frame cannot hold.
const UNFRAMABLE_BYTES: usize = 1 << 32;

/// The fixed-length bytes of the hex cell `field` of `row`.
fn bytes<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field)
        .expect("the table has the field")
        .parse_bytes()
        .expect("the cell holds the length in hex")
}

/// The variable-length bytes of the hex cell `field` of `row`.
fn text(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).expect("the table has the field");
    let mut output = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the cell holds hex bytes");
    output
}

/// The keypair expanded from the hex seed in `field` of `row`.
fn keypair(row: &Row, field: &str) -> Keypair {
    let mut keypair = Keypair::ZERO;
    keypair.expand(&bytes(row, field));
    keypair
}

#[test]
fn sr25519_public_rows_expand_to_their_public_keys() {
    for row in vectors::crypto::SR25519_PUBLIC.rows() {
        assert_eq!(keypair(&row, "seed").public_key().bytes, bytes::<32>(&row, "public"));
    }
}

#[test]
fn sr25519_derive_rows_give_their_child_public_keys() {
    for row in vectors::crypto::SR25519_DERIVE.rows() {
        let parent = keypair(&row, "parent_seed");
        let chain_code = bytes(&row, "cc");
        let mut child = Keypair::ZERO;
        match row.get("hard").expect("the table has the field").as_str() {
            "true" => parent.derive_hard(&chain_code, &mut child),
            "false" => parent.derive_soft(&chain_code, &mut child, &mut [0; 32]).unwrap(),
            other => panic!("{other} is not a boolean"),
        }
        drop(parent);
        assert_eq!(child.public_key().bytes, bytes::<32>(&row, "child_public"));
    }
}

#[test]
fn sr25519_soft_derive_rows_return_their_chain_codes() {
    for row in foreign::SR25519_SOFT_DERIVE.rows() {
        let mut child = Keypair::ZERO;
        let mut chain_code = [0_u8; 32];
        keypair(&row, "parent_seed")
            .derive_soft(&bytes(&row, "chain_code"), &mut child, &mut chain_code)
            .unwrap();
        assert_eq!(child.public_key().bytes, bytes::<32>(&row, "child_public"));
        assert_eq!(chain_code, bytes::<32>(&row, "returned_chain_code"));
    }
}

#[test]
fn sr25519_sign_rows_give_their_signatures_byte_for_byte() {
    for row in foreign::SR25519_SIGN.rows() {
        let signer = keypair(&row, "seed");
        assert_eq!(signer.public_key().bytes, bytes::<32>(&row, "public"));
        let context = text(&row, "ctx");
        let message = text(&row, "msg");
        let signing = SignInput { context: &context, message: &message };
        let entropy = bytes(&row, "entropy");
        let mut signature = Signature { bytes: [0; 64] };
        signer.sign(&signing, &entropy, &mut signature.bytes).unwrap();
        assert_eq!(signature.bytes, bytes::<64>(&row, "signature"));
        assert_eq!(sr25519::verify(&signature, &signer.public_key(), &signing), Ok(true));
    }
}

#[test]
fn a_message_beyond_the_transcript_frame_is_neither_signed_nor_verified() {
    let mut signer = Keypair::ZERO;
    signer.expand(&[1; 32]);
    let long = vec![0_u8; UNFRAMABLE_BYTES];
    let entropy = [2; 32];
    let signature = Signature { bytes: [0x80; 64] };
    for signing in
        [SignInput { context: &long, message: b"" }, SignInput { context: b"", message: &long }]
    {
        assert_eq!(
            signer.sign(&signing, &entropy, &mut [0; 64]).err(),
            Some(SignError::TooLong(LengthError::TooLong))
        );
        let mut scalar_canonical = signature;
        for byte in scalar_canonical.bytes.iter_mut().skip(32).take(31) {
            *byte = 0;
        }
        assert_eq!(
            sr25519::verify(&scalar_canonical, &signer.public_key(), &signing),
            Err(VerifyError::TooLong(LengthError::TooLong))
        );
    }
}
