//! Differential oracles for M6 key derivation and safe account primitives:
//! - `bittensor_crypto::bip39::standard_seed` against `bip39 3.0.0` for 12/15/18/21/24-word mnemonics with
//!   empty and UTF-8 passphrases;
//! - `bittensor_crypto::hash::hkdf::{HkdfSha256, HkdfSha512}` against `hkdf 0.12.4` + RFC 5869 and upstream
//!   Subtensor Hashed v1 / ML-DSA v2 derivation vectors;
//! - `bittensor_crypto::curve25519::rejects_legacy_public_keys` against `curve25519-dalek` and
//!   `ed25519-dalek` across 500 drawn 32-byte keys, all 14 small-order encodings, and all 4
//!   noncanonical ZIP-215 encodings;
//! - `bittensor_crypto::account_ids::{ecdsa_account_id, safe_multi_account_id, safe_derivative_account_id,
//!   safe_pure_account_id}` against `parity-scale-codec` + `blake2` + `curve25519-dalek` + `k256`.

use bip39::{Language, Mnemonic};
use blake2::Digest as _;
use bittensor_crypto::account_ids::{
    self, EcdsaAccountError, Location, MAX_SAFE_DERIVATION_ATTEMPTS, MAX_SAFE_MULTISIG_SIGNATORIES,
    SafeMultisigError,
};
use bittensor_crypto::bip39::{self as ours_bip39, SEED_BYTES as BIP39_SEED_BYTES};
use bittensor_crypto::curve25519;
use bittensor_crypto::hash::hkdf::{
    HkdfError, HkdfSha256, HkdfSha512, SHA256_MAX_OUTPUT_BYTES, SHA512_MAX_OUTPUT_BYTES,
};
use bittensor_crypto::sr25519;
use curve25519_dalek::edwards::CompressedEdwardsY;
use curve25519_dalek::ristretto::{CompressedRistretto, RistrettoPoint};
use curve25519_dalek::scalar::Scalar;
use ed25519_dalek::{SigningKey as Ed25519SigningKey, VerifyingKey as Ed25519VerifyingKey};
use hkdf::Hkdf as UpstreamHkdf;
use parity_scale_codec::Encode;
use sha2_0_10::{Sha256 as UpstreamSha256, Sha512 as UpstreamSha512};
use testing::SplitMix64;

/// Seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x5AFE_ACC0_0775_0006;

/// All 14 small-order Edwards25519 encodings (permissive ZIP-215 decodable).
const ALL_14_SMALL_ORDER: [&str; 14] = [
    "0000000000000000000000000000000000000000000000000000000000000000",
    "0000000000000000000000000000000000000000000000000000000000000080",
    "0100000000000000000000000000000000000000000000000000000000000000",
    "0100000000000000000000000000000000000000000000000000000000000080",
    "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
    "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc85",
    "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
    "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac03fa",
    "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
];

/// All 4 noncanonical ZIP-215 Edwards25519 encodings (`y = p` and `y = p + 1`, both sign bits).
const ALL_4_NONCANONICAL_ZIP215: [&str; 4] = [
    "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
];

fn draw_array<const N: usize>(random: &mut SplitMix64) -> [u8; N] {
    let mut bytes = [0_u8; N];
    let (chunks, tail) = bytes.as_chunks_mut::<8>();
    for chunk in chunks {
        *chunk = random.draw().to_le_bytes();
    }
    if !tail.is_empty() {
        let word = random.draw().to_le_bytes();
        for (slot, byte) in tail.iter_mut().zip(word) {
            *slot = byte;
        }
    }
    bytes
}

fn draw_vec(random: &mut SplitMix64, len: usize) -> Vec<u8> {
    (0..len).map(|_| random.draw().to_le_bytes()[0]).collect()
}

fn hex_array<const N: usize>(text: &str) -> [u8; N] {
    let mut bytes = [0_u8; N];
    let (pairs, rem) = text.as_bytes().as_chunks::<2>();
    assert_eq!(rem.len(), 0);
    assert_eq!(pairs.len(), N);
    for (slot, pair) in bytes.iter_mut().zip(pairs) {
        *slot = u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap();
    }
    bytes
}

fn upstream_blake2_256(input: &[u8]) -> [u8; 32] {
    <[u8; 32]>::from(blake2::Blake2b256::digest(input))
}

fn upstream_rejects_legacy_public_keys(account_id: &[u8; 32]) -> bool {
    CompressedEdwardsY(*account_id).decompress().is_none()
        && CompressedRistretto(*account_id).decompress().is_none()
}

fn upstream_safe_account(domain: &[u8], manifest_encoded: &[u8]) -> Option<[u8; 32]> {
    let mut preimage = domain.encode();
    preimage.extend_from_slice(manifest_encoded);
    preimage.push(0);
    for attempt in 0..MAX_SAFE_DERIVATION_ATTEMPTS {
        *preimage.last_mut().unwrap() = attempt;
        let candidate = upstream_blake2_256(&preimage);
        if upstream_rejects_legacy_public_keys(&candidate) {
            return Some(candidate);
        }
    }
    None
}

#[test]
fn bip39_standard_seed_agrees_with_bip39_crate_across_all_word_counts() {
    let mut random = SplitMix64::new(SEED);
    let passphrases: [&str; 6] =
        ["", "TREZOR", "Subtensor", "cafe\u{0301}", "日本語パスフレーズ", "кириллица-🔑"];

    // Cover 12, 15, 18, 21, and 24-word mnemonics with edge and drawn entropies.
    for entropy_len in [16_usize, 20, 24, 28, 32] {
        let mut entropies = vec![vec![0_u8; entropy_len], vec![0xFF_u8; entropy_len]];
        for _ in 0..4 {
            entropies.push(draw_vec(&mut random, entropy_len));
        }

        for (case_idx, entropy) in entropies.iter().enumerate() {
            let theirs_mnemonic = Mnemonic::from_entropy(entropy).unwrap();
            let phrase = format!("{theirs_mnemonic}");

            for passphrase in passphrases {
                let expected = theirs_mnemonic.to_seed_normalized(passphrase);
                let mut ours = [0_u8; BIP39_SEED_BYTES];
                ours_bip39::standard_seed(phrase.as_bytes(), passphrase.as_bytes(), &mut ours)
                    .unwrap();
                assert_eq!(
                    ours, expected,
                    "entropy_len {entropy_len}, case {case_idx}, passphrase {passphrase:?}"
                );
            }

            // Extra ASCII spaces within `MAX_MNEMONIC_BYTES` normalize identically to single-space phrase.
            let spaced = format!("  {}  ", phrase.replacen(' ', "   ", 1));
            assert!(spaced.len() <= ours_bip39::MAX_MNEMONIC_BYTES);
            let mut ours_spaced = [0_u8; BIP39_SEED_BYTES];
            ours_bip39::standard_seed(spaced.as_bytes(), b"TREZOR", &mut ours_spaced).unwrap();
            assert_eq!(
                ours_spaced,
                theirs_mnemonic.to_seed_normalized("TREZOR"),
                "spaced mnemonic mismatch for entropy_len {entropy_len}, case {case_idx}"
            );
        }
    }

    // Invalid mnemonics are rejected by both without modifying the output buffer.
    for invalid in [
        "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon",
        "abandon abandon abandon",
        "notaword abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about",
    ] {
        assert!(Mnemonic::parse_in_normalized(Language::English, invalid).is_err());
        let mut sentinel = [0xA5_u8; BIP39_SEED_BYTES];
        assert!(ours_bip39::standard_seed(invalid.as_bytes(), b"", &mut sentinel).is_err());
        assert_eq!(sentinel, [0xA5_u8; BIP39_SEED_BYTES]);
    }
}

#[test]
fn hkdf_sha256_and_sha512_agree_with_upstream_hkdf_and_vectors() {
    struct Rfc5869Case<'a> {
        salt: &'a [u8],
        ikm: &'a [u8],
        info: &'a [u8],
        expected_prk: [u8; 32],
        expected_okm: Vec<u8>,
    }

    // RFC 5869 SHA-256 Test Cases 1, 2, 3.
    let ikm_2: [u8; 80] = core::array::from_fn(|i| u8::try_from(i).unwrap());
    let salt_2: [u8; 80] = core::array::from_fn(|i| 0x60_u8.wrapping_add(u8::try_from(i).unwrap()));
    let info_2: [u8; 80] = core::array::from_fn(|i| 0xB0_u8.wrapping_add(u8::try_from(i).unwrap()));
    let salt_1 = hex_array::<13>("000102030405060708090a0b0c");
    let info_1 = hex_array::<10>("f0f1f2f3f4f5f6f7f8f9");

    let rfc_cases = [
        Rfc5869Case {
            salt: &salt_1,
            ikm: &[0x0B_u8; 22],
            info: &info_1,
            expected_prk: hex_array::<32>(
                "077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5",
            ),
            expected_okm: Vec::from(hex_array::<42>(
                "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865",
            )),
        },
        Rfc5869Case {
            salt: &salt_2,
            ikm: &ikm_2,
            info: &info_2,
            expected_prk: hex_array::<32>(
                "06a6b88c5853361a06104c9ceb35b45cef760014904671014a193f40c15fc244",
            ),
            expected_okm: Vec::from(hex_array::<82>(
                "b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c\
                 59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71\
                 cc30c58179ec3e87c14c01d5c1f3434f1d87",
            )),
        },
        Rfc5869Case {
            salt: &[],
            ikm: &[0x0B_u8; 22],
            info: &[],
            expected_prk: hex_array::<32>(
                "19ef24a32c717b167f33a91d6f648bdf96596776afdb6377ac434c1c293ccb04",
            ),
            expected_okm: Vec::from(hex_array::<42>(
                "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d9d201395faa4b61a96c8",
            )),
        },
    ];

    for (index, case) in rfc_cases.iter().enumerate() {
        let salt_opt = if case.salt.is_empty() { None } else { Some(case.salt) };
        let (theirs_prk, theirs_hk) = UpstreamHkdf::<UpstreamSha256>::extract(salt_opt, case.ikm);
        let mut theirs_okm = vec![0_u8; case.expected_okm.len()];
        theirs_hk.expand(case.info, &mut theirs_okm).unwrap();
        assert_eq!(theirs_prk.as_slice(), &case.expected_prk, "upstream RFC case {}", index + 1);
        assert_eq!(theirs_okm, case.expected_okm, "upstream RFC OKM case {}", index + 1);

        let ours_hk = HkdfSha256::extract(case.salt, case.ikm);
        assert_eq!(*ours_hk.expose_secret(), case.expected_prk, "Metal RFC PRK case {}", index + 1);
        let mut ours_okm = vec![0_u8; case.expected_okm.len()];
        ours_hk.expand(case.info, &mut ours_okm).unwrap();
        assert_eq!(ours_okm, case.expected_okm, "Metal RFC OKM case {}", index + 1);

        let mut derived = vec![0_u8; case.expected_okm.len()];
        HkdfSha256::derive(case.salt, case.ikm, case.info, &mut derived).unwrap();
        assert_eq!(derived, case.expected_okm, "Metal RFC derive case {}", index + 1);
    }

    // Upstream Hashed v1 HKDF-SHA-256 derivation vectors.
    let hashed_v1_salt = b"bittensor/hashed/v1/derive";
    let hashed_v1_master = [0x03_u8; 32];
    for (generation, expected_pk_hex) in [
        (0_u64, "4220dab7c75d2b0a2088639dc3d314d22f82493cfc86a0efa36e194bc5443612"),
        (872_u64, "18885ee3441c25bd1c0ac0986959fcf33169ec2a6300e7a7a4572010463a7366"),
    ] {
        let [b0, b1, b2, b3, b4, b5, b6, b7] = generation.to_le_bytes();
        let info = [1_u8, 1, b0, b1, b2, b3, b4, b5, b6, b7];
        let mut ours_seed = [0_u8; 32];
        HkdfSha256::derive(hashed_v1_salt, &hashed_v1_master, &info, &mut ours_seed).unwrap();
        let mut theirs_seed = [0_u8; 32];
        UpstreamHkdf::<UpstreamSha256>::new(Some(hashed_v1_salt), &hashed_v1_master)
            .expand(&info, &mut theirs_seed)
            .unwrap();
        assert_eq!(ours_seed, theirs_seed, "Hashed v1 generation {generation}");
        let mut kp = sr25519::Keypair::ZERO;
        kp.expand(&ours_seed);
        assert_eq!(kp.public_key().bytes, hex_array::<32>(expected_pk_hex));
    }

    // Upstream ML-DSA v2 HKDF-SHA-512 derivation vectors.
    let mldsa_salt = b"bittensor/ms/v2/derive";
    let mldsa_ikm = [0x07_u8; 32];
    let ours_512 = HkdfSha512::extract(mldsa_salt, &mldsa_ikm);
    let theirs_512 = UpstreamHkdf::<UpstreamSha512>::new(Some(mldsa_salt), &mldsa_ikm);
    for (info_hex, expected_hex) in [
        (
            "0204000000000000000000",
            "ee5932d8d7f72ace8a35e6a7adaf0ddc3f247fb361e4a5002653af9fbc30675d",
        ),
        (
            "0204002900000000000000",
            "226f863895c02488668a98d3bddf3796368b9616de8cea8143c65a9ee92ca379",
        ),
        (
            "0205000000000000000000",
            "753832bab3583b97195c3878523e70d03a5695675a62c6527a004ef1957cb736",
        ),
    ] {
        let info = hex_array::<11>(info_hex);
        let expected = hex_array::<32>(expected_hex);
        let mut ours_out = [0_u8; 32];
        let mut theirs_out = [0_u8; 32];
        ours_512.expand(&info, &mut ours_out).unwrap();
        theirs_512.expand(&info, &mut theirs_out).unwrap();
        assert_eq!(ours_out, expected);
        assert_eq!(theirs_out, expected);
    }

    // Drawn differential sweep for both HKDF-SHA-256 and HKDF-SHA-512 across boundary lengths.
    let mut random = SplitMix64::new(SEED ^ 1);
    let lengths = [0_usize, 1, 31, 32, 33, 63, 64, 65, 127, 128, 129, 255];
    for draw in 0..200 {
        let salt_len = lengths[usize::try_from(random.draw()).unwrap() % lengths.len()];
        let ikm_len = lengths[usize::try_from(random.draw()).unwrap() % lengths.len()];
        let info_len = lengths[usize::try_from(random.draw()).unwrap() % lengths.len()];
        let out_len = usize::try_from(random.draw() % 400).unwrap();

        let salt = draw_vec(&mut random, salt_len);
        let ikm = draw_vec(&mut random, ikm_len);
        let info = draw_vec(&mut random, info_len);

        // SHA-256
        let (theirs_prk_256, theirs_hk_256) =
            UpstreamHkdf::<UpstreamSha256>::extract(Some(&salt), &ikm);
        let ours_hk_256 = HkdfSha256::extract(&salt, &ikm);
        assert_eq!(
            ours_hk_256.expose_secret().as_slice(),
            theirs_prk_256.as_slice(),
            "draw {draw}"
        );
        let mut ours_okm_256 = vec![0_u8; out_len];
        let mut theirs_okm_256 = vec![0_u8; out_len];
        ours_hk_256.expand(&info, &mut ours_okm_256).unwrap();
        theirs_hk_256.expand(&info, &mut theirs_okm_256).unwrap();
        assert_eq!(ours_okm_256, theirs_okm_256, "HKDF-SHA-256 draw {draw}");
        let mut derived_256 = vec![0_u8; out_len];
        HkdfSha256::derive(&salt, &ikm, &info, &mut derived_256).unwrap();
        assert_eq!(derived_256, theirs_okm_256, "HKDF-SHA-256 derive draw {draw}");

        // SHA-512
        let (theirs_prk_512, theirs_hk_512) =
            UpstreamHkdf::<UpstreamSha512>::extract(Some(&salt), &ikm);
        let ours_hk_512 = HkdfSha512::extract(&salt, &ikm);
        assert_eq!(
            ours_hk_512.expose_secret().as_slice(),
            theirs_prk_512.as_slice(),
            "draw {draw}"
        );
        let mut ours_okm_512 = vec![0_u8; out_len];
        let mut theirs_okm_512 = vec![0_u8; out_len];
        ours_hk_512.expand(&info, &mut ours_okm_512).unwrap();
        theirs_hk_512.expand(&info, &mut theirs_okm_512).unwrap();
        assert_eq!(ours_okm_512, theirs_okm_512, "HKDF-SHA-512 draw {draw}");
        let mut derived_512 = vec![0_u8; out_len];
        HkdfSha512::derive(&salt, &ikm, &info, &mut derived_512).unwrap();
        assert_eq!(derived_512, theirs_okm_512, "HKDF-SHA-512 derive draw {draw}");
    }

    // Maximum RFC 5869 output lengths agree and `max + 1` is rejected identically by both.
    let hk256 = HkdfSha256::extract(b"max-salt", b"max-ikm");
    let up256 = UpstreamHkdf::<UpstreamSha256>::new(Some(b"max-salt"), b"max-ikm");
    let mut ours_max_256 = vec![0_u8; SHA256_MAX_OUTPUT_BYTES];
    let mut theirs_max_256 = vec![0_u8; SHA256_MAX_OUTPUT_BYTES];
    hk256.expand(b"max-info", &mut ours_max_256).unwrap();
    up256.expand(b"max-info", &mut theirs_max_256).unwrap();
    assert_eq!(ours_max_256, theirs_max_256);
    let mut over_256 = vec![0_u8; SHA256_MAX_OUTPUT_BYTES + 1];
    assert_eq!(hk256.expand(b"max-info", &mut over_256), Err(HkdfError::OutputTooLong));
    assert!(up256.expand(b"max-info", &mut over_256).is_err());

    let hk512 = HkdfSha512::extract(b"max-salt", b"max-ikm");
    let up512 = UpstreamHkdf::<UpstreamSha512>::new(Some(b"max-salt"), b"max-ikm");
    let mut ours_max_512 = vec![0_u8; SHA512_MAX_OUTPUT_BYTES];
    let mut theirs_max_512 = vec![0_u8; SHA512_MAX_OUTPUT_BYTES];
    hk512.expand(b"max-info", &mut ours_max_512).unwrap();
    up512.expand(b"max-info", &mut theirs_max_512).unwrap();
    assert_eq!(ours_max_512, theirs_max_512);
    let mut over_512 = vec![0_u8; SHA512_MAX_OUTPUT_BYTES + 1];
    assert_eq!(hk512.expand(b"max-info", &mut over_512), Err(HkdfError::OutputTooLong));
    assert!(up512.expand(b"max-info", &mut over_512).is_err());
}

#[test]
fn rejects_legacy_public_keys_agrees_with_dalek_and_ed25519() {
    let mut random = SplitMix64::new(SEED ^ 2);

    // 500 drawn 32-byte keys, confirming every quadrant (Edwards-only, Ristretto-only, both, off-curve).
    let mut off_curve_count = 0_usize;
    let mut edwards_only_count = 0_usize;
    let mut ristretto_only_count = 0_usize;
    let mut both_count = 0_usize;
    for draw in 0..500 {
        let key = draw_array::<32>(&mut random);
        let ours = curve25519::rejects_legacy_public_keys(&key);
        let ed_ok = CompressedEdwardsY(key).decompress().is_some();
        let ristretto_ok = CompressedRistretto(key).decompress().is_some();
        let theirs = !ed_ok && !ristretto_ok;
        assert_eq!(ours, theirs, "draw {draw}: {key:02x?}");

        // When off-curve, ed25519-dalek must also reject the key.
        if ours {
            assert!(Ed25519VerifyingKey::from_bytes(&key).is_err(), "draw {draw}");
            off_curve_count += 1;
        } else if ed_ok && ristretto_ok {
            both_count += 1;
        } else if ed_ok {
            edwards_only_count += 1;
        } else {
            ristretto_only_count += 1;
        }
    }
    assert!(off_curve_count > 0);
    assert!(edwards_only_count > 0);
    assert!(ristretto_only_count > 0);
    assert!(both_count > 0);

    // All 14 small-order encodings decode permissively under ZIP-215 -> `rejects_legacy_public_keys` is `false`.
    for encoded in ALL_14_SMALL_ORDER {
        let key = hex_array::<32>(encoded);
        assert!(CompressedEdwardsY(key).decompress().is_some(), "dalek small-order {encoded}");
        assert!(!upstream_rejects_legacy_public_keys(&key), "upstream small-order {encoded}");
        assert!(!curve25519::rejects_legacy_public_keys(&key), "Metal small-order {encoded}");
    }

    // All 4 noncanonical ZIP-215 encodings (`y = p, p+1`, both sign bits) decode under ZIP-215 -> `false`.
    for encoded in ALL_4_NONCANONICAL_ZIP215 {
        let key = hex_array::<32>(encoded);
        assert!(CompressedEdwardsY(key).decompress().is_some(), "dalek ZIP-215 {encoded}");
        assert!(!upstream_rejects_legacy_public_keys(&key), "upstream ZIP-215 {encoded}");
        assert!(!curve25519::rejects_legacy_public_keys(&key), "Metal ZIP-215 {encoded}");
    }

    // Real Ed25519 verifying keys and Ristretto255 public keys always return `false`.
    for _ in 0..32 {
        let seed = draw_array::<32>(&mut random);
        let ed_pk = Ed25519SigningKey::from_bytes(&seed).verifying_key().to_bytes();
        assert!(!curve25519::rejects_legacy_public_keys(&ed_pk));
        assert!(!upstream_rejects_legacy_public_keys(&ed_pk));

        let ristretto_pk =
            RistrettoPoint::mul_base(&Scalar::from_bytes_mod_order(seed)).compress().to_bytes();
        assert!(!curve25519::rejects_legacy_public_keys(&ristretto_pk));
        assert!(!upstream_rejects_legacy_public_keys(&ristretto_pk));
    }
}

#[test]
fn ecdsa_and_safe_composite_account_ids_agree_with_reference() {
    let mut random = SplitMix64::new(SEED ^ 3);

    // ECDSA account IDs against `k256` compressed SEC1 public keys + `blake2::Blake2b256`.
    for draw in 0..200 {
        let sk = loop {
            let sk_bytes = draw_array::<32>(&mut random);
            if let Ok(secret) =
                k256::ecdsa::SigningKey::from_bytes(&k256::FieldBytes::from(sk_bytes))
            {
                break secret;
            }
        };
        let encoded = sk.verifying_key().to_encoded_point(true);
        let pk33 = <[u8; 33]>::try_from(encoded.as_bytes()).unwrap();
        assert!(matches!(pk33[0], 0x02 | 0x03));
        assert_eq!(
            account_ids::ecdsa_account_id(&pk33),
            Ok(upstream_blake2_256(&pk33)),
            "ecdsa draw {draw}"
        );
    }
    for bad_prefix in [0x00_u8, 0x01, 0x04, 0x05, 0x7F, 0xFE, 0xFF] {
        let mut bad_pk = [0x42_u8; 33];
        bad_pk[0] = bad_prefix;
        assert_eq!(account_ids::ecdsa_account_id(&bad_pk), Err(EcdsaAccountError::InvalidPrefix));
    }

    // Pinned upstream safe multisig vectors (2-of-2 and 2-of-3).
    assert_eq!(
        account_ids::safe_multi_account_id(&[[1_u8; 32], [2_u8; 32]], 2),
        Ok(hex_array::<32>("2a229586f1080d8fe0c8b0054e714552eeff5d1c852d931c07075c3c5acd5f6d"))
    );
    assert_eq!(
        account_ids::safe_multi_account_id(&[[1_u8; 32], [2_u8; 32], [3_u8; 32]], 2),
        Ok(hex_array::<32>("ac41577a3fbc8615cae86a48a256f1878be1ea6b4c59301dbe1ceeb90324602e"))
    );

    // 200 drawn safe multisig, safe derivative, and safe pure proxy derivations.
    let mut derivative_retries = 0_usize;
    for draw in 0..200 {
        // Safe multisig: 2..=12 strictly ascending signatories, threshold in 1..=count.
        let count = usize::try_from(2 + (random.draw() % 11)).unwrap();
        let mut signatories: Vec<[u8; 32]> =
            (0..count).map(|_| draw_array::<32>(&mut random)).collect();
        signatories.sort_unstable();
        signatories.dedup();
        if signatories.len() >= 2 {
            let threshold =
                u16::try_from(1 + (random.draw() % (signatories.len() as u64))).unwrap();
            let manifest = (signatories.clone(), threshold).encode();
            let expected = upstream_safe_account(b"subtensor/safe-multisig/v1", &manifest).unwrap();
            let ours = account_ids::safe_multi_account_id(&signatories, threshold).unwrap();
            assert_eq!(ours, expected, "safe_multi draw {draw}");
            assert!(upstream_rejects_legacy_public_keys(&ours));
        }

        // Safe derivative: `(who, index)`.
        let who = draw_array::<32>(&mut random);
        let index = u16::try_from(random.draw() & 0xFFFF).unwrap();
        let deriv_manifest = (who, index).encode();
        let expected_deriv =
            upstream_safe_account(b"subtensor/safe-derivative/v1", &deriv_manifest).unwrap();
        let ours_deriv = account_ids::safe_derivative_account_id(&who, index).unwrap();
        assert_eq!(ours_deriv, expected_deriv, "safe_derivative draw {draw}");
        assert!(upstream_rejects_legacy_public_keys(&ours_deriv));

        let attempt_zero = upstream_blake2_256(
            &(b"subtensor/safe-derivative/v1".as_slice(), (who, index), 0_u8).encode(),
        );
        if ours_deriv != attempt_zero {
            assert!(!upstream_rejects_legacy_public_keys(&attempt_zero));
            derivative_retries += 1;
        }

        // Safe pure proxy: `(who, proxy_type_raw, index, block_number, extrinsic_index)`.
        let location = Location {
            block_number: u32::try_from(random.draw() & 0xFFFF_FFFF).unwrap(),
            extrinsic_index: u32::try_from(random.draw() & 0xFFFF_FFFF).unwrap(),
        };
        let proxy_type_len = usize::try_from(1 + (random.draw() % 4)).unwrap();
        let proxy_type = draw_vec(&mut random, proxy_type_len);
        let mut pure_manifest = who.encode();
        pure_manifest.extend_from_slice(&proxy_type);
        pure_manifest.extend_from_slice(&index.encode());
        pure_manifest.extend_from_slice(&location.block_number.encode());
        pure_manifest.extend_from_slice(&location.extrinsic_index.encode());
        let expected_pure =
            upstream_safe_account(b"subtensor/safe-pure/v1", &pure_manifest).unwrap();
        let ours_pure =
            account_ids::safe_pure_account_id(&who, location, &proxy_type, index).unwrap();
        assert_eq!(ours_pure, expected_pure, "safe_pure draw {draw}");
        assert!(upstream_rejects_legacy_public_keys(&ours_pure));
    }
    assert!(
        derivative_retries > 0,
        "expected at least one on-curve attempt-0 retry across 200 draws"
    );

    // Safe multisig boundary & validation errors.
    let mut max_signatories = [[0_u8; 32]; MAX_SAFE_MULTISIG_SIGNATORIES];
    for (index, account) in max_signatories.iter_mut().enumerate() {
        account[31] = u8::try_from(index).unwrap();
    }
    let expected_max = upstream_safe_account(
        b"subtensor/safe-multisig/v1",
        &(max_signatories.as_slice(), 50_u16).encode(),
    )
    .unwrap();
    assert_eq!(account_ids::safe_multi_account_id(&max_signatories, 50), Ok(expected_max));

    let mut over_max = [[0_u8; 32]; MAX_SAFE_MULTISIG_SIGNATORIES + 1];
    for (index, account) in over_max.iter_mut().enumerate() {
        account[31] = u8::try_from(index).unwrap();
    }
    assert_eq!(
        account_ids::safe_multi_account_id(&over_max, 2),
        Err(SafeMultisigError::TooManySignatories)
    );
    let mut sentinel = [0x5A_u8; 32];
    assert_eq!(
        account_ids::safe_multi_account_id_into(&[[1_u8; 32]], 1, &mut sentinel),
        Err(SafeMultisigError::TooFewSignatories)
    );
    assert_eq!(sentinel, [0x5A_u8; 32]);
    assert_eq!(
        account_ids::safe_multi_account_id(&[[1_u8; 32], [2_u8; 32]], 0),
        Err(SafeMultisigError::ZeroThreshold)
    );
    assert_eq!(
        account_ids::safe_multi_account_id(&[[1_u8; 32], [2_u8; 32]], 3),
        Err(SafeMultisigError::ThresholdTooHigh)
    );
    assert_eq!(
        account_ids::safe_multi_account_id(&[[2_u8; 32], [2_u8; 32]], 2),
        Err(SafeMultisigError::DuplicateSignatory)
    );
    assert_eq!(
        account_ids::safe_multi_account_id(&[[2_u8; 32], [1_u8; 32]], 2),
        Err(SafeMultisigError::SignatoriesOutOfOrder)
    );
}
