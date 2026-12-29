//! Every row of the BIP-39, SURI and derivation tables of `vectors::crypto` and
//! `vectors::regression` whose operation is sr25519 or BIP-39, and the `u32` bound on junction
//! texts, which needs an allocation of 4 GiB.

use bittensor_crypto::bip39::{self, MnemonicError};
use bittensor_crypto::sr25519::{self, Keypair};
use bittensor_crypto::suri::{self, JunctionError, PathError, UriError};
use vectors::regression;
use vectors::table::Row;

/// The first length a SCALE sequence cannot hold.
const UNFRAMABLE_BYTES: usize = 1 << 32;

/// The text of the cell `field` of `row`.
fn text(row: &Row, field: &str) -> &'static str {
    row.get(field).expect("the table has the field").as_str()
}

/// The variable-length bytes of the hex cell `field` of `row`.
fn hex(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).expect("the table has the field");
    let mut output = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the cell holds hex bytes");
    output
}

/// The fixed-length bytes of the hex cell `field` of `row`.
fn bytes<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field).expect("the table has the field").parse_bytes().expect("the cell holds hex")
}

/// The public key of the keypair that `uri` derives.
fn uri_public(uri: &[u8]) -> Result<[u8; 32], UriError> {
    let mut keypair = Keypair::ZERO;
    suri::keypair_from_uri(uri, &mut keypair)?;
    Ok(keypair.public_key().bytes)
}

#[test]
fn mnemonic_rows_give_their_mini_secrets() {
    for row in regression::MNEMONIC.rows() {
        let mut mini_secret = [0_u8; sr25519::MINI_SECRET_BYTES];
        bip39::mnemonic_to_mini_secret(
            text(&row, "mnemonic").as_bytes(),
            text(&row, "password").as_bytes(),
            &mut mini_secret,
        )
        .unwrap();
        assert_eq!(mini_secret, bytes::<32>(&row, "expected"), "{}", text(&row, "id"));
    }
}

#[test]
fn entropy_to_mnemonic_rows_encode_and_seed_as_recorded() {
    for row in vectors::crypto::ENTROPY_TO_MNEMONIC.rows() {
        let entropy = hex(&row, "entropy");
        let mut phrase = [0_u8; bip39::MAX_MNEMONIC_BYTES];
        let written = bip39::entropy_to_mnemonic(&entropy, &mut phrase).unwrap();
        let mnemonic = text(&row, "mnemonic").as_bytes();
        assert_eq!(&phrase[..written], mnemonic, "{}", text(&row, "id"));
        let mut mini_secret = [0_u8; sr25519::MINI_SECRET_BYTES];
        bip39::mnemonic_to_mini_secret(
            mnemonic,
            text(&row, "password").as_bytes(),
            &mut mini_secret,
        )
        .unwrap();
        assert_eq!(mini_secret, bytes::<32>(&row, "seed"), "{}", text(&row, "id"));
    }
}

#[test]
fn mnemonic_to_entropy_rows_decode_or_fail_as_recorded() {
    for row in vectors::crypto::MNEMONIC_TO_ENTROPY.rows() {
        let mut entropy = [0_u8; bip39::MAX_ENTROPY_BYTES];
        let decoded = bip39::mnemonic_to_entropy(text(&row, "mnemonic").as_bytes(), &mut entropy);
        match text(&row, "valid") {
            "true" => {
                let expected = hex(&row, "entropy");
                assert_eq!(decoded, Ok(expected.len()), "{}", text(&row, "id"));
                assert_eq!(&entropy[..expected.len()], expected, "{}", text(&row, "id"));
            }
            "false" => assert!(decoded.is_err(), "{}", text(&row, "id")),
            other => panic!("{other} is not a boolean"),
        }
    }
}

#[test]
fn suri_rows_derive_their_public_keys() {
    for row in regression::SURI.rows().filter(|row| text(row, "op") == "sr25519") {
        let id = text(&row, "id");
        let uri = text(&row, "uri").as_bytes();
        let public = uri_public(uri).unwrap();
        assert_eq!(public, bytes::<32>(&row, "public"), "{id}");
        let equivalent = text(&row, "equivalent_uri");
        if !equivalent.is_empty() {
            assert_eq!(uri_public(equivalent.as_bytes()), Ok(public), "{id}");
        }
        let mut mini_secret = [0_u8; sr25519::MINI_SECRET_BYTES];
        let path = suri::root(uri, &mut mini_secret).unwrap();
        if path.is_empty() {
            assert_eq!(mini_secret, bytes::<32>(&row, "seed"), "{id}");
        }
    }
}

#[test]
fn derive_rows_give_their_child_public_keys() {
    for row in regression::DERIVE.rows().filter(|row| text(row, "op") == "sr25519") {
        let mut parent = Keypair::ZERO;
        parent.expand(&bytes(&row, "seed"));
        let mut child = Keypair::ZERO;
        suri::derive_path(&parent, text(&row, "path").as_bytes(), &mut child).unwrap();
        drop(parent);
        assert_eq!(child.public_key().bytes, bytes::<32>(&row, "public"), "{}", text(&row, "id"));
    }
}

#[test]
fn a_junction_text_beyond_u32_is_rejected_before_it_is_read() {
    let mut long = vec![0_u8; UNFRAMABLE_BYTES + 1];
    long[0] = b'/';
    assert_eq!(suri::junction_chain_code(&long[1..]), Err(JunctionError::TooLong));
    let mut parent = Keypair::ZERO;
    parent.expand(&[1; 32]);
    let mut child = Keypair::ZERO;
    assert_eq!(suri::derive_path(&parent, &long, &mut child), Err(PathError::TooLong));
    drop(parent);
    assert_eq!(child.public_key().bytes, [0; 32]);
}

#[test]
fn a_rejected_mnemonic_names_its_reason_through_the_uri() {
    assert_eq!(
        uri_public(b"abandon abandon abandon"),
        Err(UriError::InvalidMnemonic(MnemonicError::InvalidWordCount))
    );
}
