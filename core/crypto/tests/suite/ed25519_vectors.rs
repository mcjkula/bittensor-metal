//! Every row of the ed25519 tables of `vectors::crypto`, `vectors::regression` and
//! `vectors::foreign`, and the vectors of RFC 8032 section 7.1.

use bittensor_crypto::ed25519::{self, PublicKey, Seed, Signature, VerifyError};
use bittensor_crypto::suri::{self, HardPathError, SeedUriError};
use vectors::table::Row;
use vectors::{foreign, regression};

use crate::hex;

/// The status of a soft junction in an ed25519 path in the `derive_reject` table.
const SOFT_KEY_IN_PATH_STATUS: &str = "10";

/// RFC 8032 section 7.1, tests 1 to 3 and SHA(abc): seed, public key, message and signature.
const RFC_8032: [[&str; 4]; 4] = [
    [
        "9d61b19deffd5a60ba844af492ec2cc44449c5697b326919703bac031cae7f60",
        "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a",
        "",
        "e5564300c360ac729086e2cc806e828a84877f1eb8e5d974d873e065224901555fb8821590a33bacc61e39701cf9b46bd25bf5f0595bbe24655141438e7a100b",
    ],
    [
        "4ccd089b28ff96da9db6c346ec114e0f5b8a319f35aba624da8cf6ed4fb8a6fb",
        "3d4017c3e843895a92b70aa74d1b7ebc9c982ccf2ec4968cc0cd55f12af4660c",
        "72",
        "92a009a9f0d4cab8720e820b5f642540a2b27b5416503f8fb3762223ebdb69da085ac1e43e15996e458f3613d0f11d8c387b2eaeb4302aeeb00d291612bb0c00",
    ],
    [
        "c5aa8df43f9f837bedb7442f31dcb7b166d38535076f094b85ce3a2e0b4458f7",
        "fc51cd8e6218a1a38da47ed00230f0580816ed13ba3303ac5deb911548908025",
        "af82",
        "6291d657deec24024827e69c3abe01a30ce548a284743a445e3680d7db5ac3ac18ff9b538d16f290ae67f760984dc6594a7c15e9716ed28dc027beceea1ec40a",
    ],
    [
        "833fe62409237b9d62ec77587520911e9a759cec1d19755b7da901b96dca3d42",
        "ec172b93ad5e563bf4932c70e1245034c35467ef2efd4d64ebf819683467e2bf",
        "ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f",
        "dc2a4459e7369633a52b1bf277839a00201009a3efbf3ecb69bea2186c26b58909351fc9ac90b3ecfdfbc7c66431e0303dca179c138ac17ad9bef1177331a704",
    ],
];

/// The fixed-length bytes of the hex cell `field` of `row`.
fn bytes<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    row.get(field)
        .expect("the table has the field")
        .parse_bytes()
        .expect("the cell holds the length in hex")
}

/// The variable-length bytes of the hex cell `field` of `row`.
fn data(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).expect("the table has the field");
    let mut output = vec![0; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the cell holds hex bytes");
    output
}

/// The text of the cell `field` of `row`.
fn text(row: &Row, field: &str) -> &'static str {
    row.get(field).expect("the table has the field").as_str()
}

/// The seed in the hex cell `field` of `row`.
fn seed(row: &Row, field: &str) -> Seed {
    let mut seed = Seed::ZERO;
    seed.fill(&bytes(row, field));
    seed
}

/// The public key of the seed that `uri` derives.
fn uri_public(uri: &str) -> Result<[u8; 32], SeedUriError> {
    let mut seed = Seed::ZERO;
    suri::seed_from_uri(uri.as_bytes(), &mut seed)?;
    Ok(seed.public_key().bytes)
}

/// Checks that the seed, public key, message and signature of `row` sign and verify.
fn check_signing_row(row: &Row) {
    let seed = seed(row, "seed");
    let message = data(row, "message");
    let public_key = seed.public_key();
    let output = seed.sign_with_public_key(&message).expect("the row signs");
    drop(seed);
    assert_eq!(public_key.bytes, bytes::<32>(row, "public"));
    assert_eq!(output.public_key, public_key);
    assert_eq!(output.signature.bytes, bytes::<64>(row, "signature"));
    assert_eq!(ed25519::verify(&output.signature, &public_key, &message), Ok(true));
    let mut altered = message;
    altered.push(0);
    assert_eq!(ed25519::verify(&output.signature, &public_key, &altered), Ok(false));
}

#[test]
fn ed25519_rows_sign_and_verify() {
    for row in vectors::crypto::ED25519.rows().chain(regression::ED25519_SIGNATURE.rows()) {
        check_signing_row(&row);
    }
}

#[test]
fn ed25519_derive_rows_give_their_public_keys() {
    for row in vectors::crypto::ED25519_DERIVE.rows().chain(foreign::ED25519_SURI.rows()) {
        assert_eq!(uri_public(text(&row, "uri")), Ok(bytes::<32>(&row, "public")));
    }
}

#[test]
fn ed25519_path_rows_give_their_child_public_keys() {
    for row in regression::DERIVE.rows().filter(|row| text(row, "op") == "ed25519") {
        let parent = seed(&row, "seed");
        let mut child = Seed::ZERO;
        suri::derive_seed_path(&parent, text(&row, "path").as_bytes(), &mut child).unwrap();
        drop(parent);
        assert_eq!(child.public_key().bytes, bytes::<32>(&row, "public"));
    }
}

#[test]
fn ed25519_reject_rows_name_a_soft_junction() {
    let mut rejected = 0_usize;
    for row in regression::DERIVE_REJECT.rows().filter(|row| text(row, "op") == "ed25519") {
        assert_eq!(text(&row, "status"), SOFT_KEY_IN_PATH_STATUS);
        let parent = seed(&row, "seed");
        let mut child = Seed::ZERO;
        child.fill(&[0xA5; 32]);
        let derived = suri::derive_seed_path(&parent, text(&row, "path").as_bytes(), &mut child);
        drop(parent);
        assert_eq!(derived, Err(HardPathError::UnexpectedSoftJunction));
        assert_eq!(child.expose_secret(), &[0xA5; 32]);
        rejected = rejected.strict_add(1);
    }
    assert_ne!(rejected, 0);
}

#[test]
fn rfc_8032_vectors_sign_and_verify() {
    for [seed_text, public_text, message_text, signature_text] in RFC_8032 {
        let mut seed = Seed::ZERO;
        seed.fill(&hex::array(seed_text));
        let message = hex::bytes(message_text);
        let output = seed.sign_with_public_key(&message).unwrap();
        drop(seed);
        assert_eq!(output.public_key.bytes, hex::array::<32>(public_text));
        assert_eq!(output.signature.bytes, hex::array::<64>(signature_text));
        assert_eq!(ed25519::verify(&output.signature, &output.public_key, &message), Ok(true));
    }
}

#[test]
fn a_response_scalar_of_the_group_order_is_not_canonical() {
    let [seed_text, public_text, _, signature_text] = RFC_8032[0];
    let mut signature = Signature { bytes: hex::array(signature_text) };
    let order =
        hex::array::<32>("edd3f55c1a631258d69cf7a2def9de1400000000000000000000000000000010");
    let (halves, _) = signature.bytes.as_chunks_mut::<32>();
    if let [_, response] = halves {
        *response = order;
    }
    let public_key = PublicKey { bytes: hex::array(public_text) };
    assert_eq!(ed25519::verify(&signature, &public_key, b""), Err(VerifyError::NonCanonical));
    let mut seed = Seed::ZERO;
    seed.fill(&hex::array(seed_text));
    assert_eq!(seed.public_key(), public_key);
}
