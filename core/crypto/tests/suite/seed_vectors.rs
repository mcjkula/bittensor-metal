//! BIP-39 seed known-answer test vectors derived from mnemonic entropy.

use bittensor_crypto::hash::pbkdf2;

use crate::hex;

/// The entropy of "bottom drive obey lake curtain smoke basket hold race lonely fit walk".
const DEVELOPMENT_ENTROPY: &str = "1a486a5fbe53639984cb64b070755f7b";

/// The entropy of "abandon abandon abandon abandon abandon abandon abandon abandon abandon
/// abandon abandon about".
const ABANDON_ENTROPY: [u8; 16] = [0; 16];

/// The mini-secret of Substrate: the first 32 bytes of the seed.
fn mini_secret(entropy: &[u8], password: &[u8]) -> [u8; 32] {
    let mut seed = [0; 64];
    pbkdf2::seed_from_entropy(entropy, password, &mut seed);
    let (mini_secret, _) = seed.split_first_chunk::<32>().expect("a seed is 64 bytes");
    *mini_secret
}

#[test]
fn substrate_mnemonic_seed() {
    let entropy: [u8; 16] = hex::array(DEVELOPMENT_ENTROPY);
    assert_eq!(
        mini_secret(&entropy, b""),
        hex::array("fac7959dbfe72f052e5a0c3c8d6530f202b02fd8f9f5ca3580ec8deb7797479e")
    );
    assert_eq!(
        mini_secret(&entropy, b"Substrate"),
        hex::array("254867d4c1786589c24851dde5d29e027f36101541ed4e8251672549d1f8fe2c")
    );
}

#[test]
fn substrate_password_bytes_are_not_unicode_normalized() {
    assert_eq!(
        mini_secret(&ABANDON_ENTROPY, "\u{e9}".as_bytes()),
        hex::array("f91c358123530fcf0c52496df226a8407d5d64c758cb766b4802a72d4c64f873")
    );
    assert_eq!(
        mini_secret(&ABANDON_ENTROPY, "e\u{301}".as_bytes()),
        hex::array("d3caecd0b304d39846d7aa3e44a1a7b81c6bb0ea22c03d6c1d9d821e023a977c")
    );
}

#[test]
fn the_seed_is_pbkdf2_hmac_sha512_of_the_entropy_with_the_salted_password() {
    let mut seed = [0; 64];
    pbkdf2::seed_from_entropy(&ABANDON_ENTROPY, b"TREZOR", &mut seed);
    assert_eq!(
        seed,
        hex::array(
            "b43c67f1b354a8c17e73d8b483f349f3a3549a4ee730ef08fbbd577d4decf064\
             38b306ff1196096a03f77e2efe70302078841a3b100ef27805b1728d52a7b4e9"
        )
    );
}
