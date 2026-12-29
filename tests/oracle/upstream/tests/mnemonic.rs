//! `bittensor_crypto::bip39` against bip39 3.0.0: the word list, every prefix of up to two letters and drawn
//! longer ones, entropy to mnemonic and back on drawn and mutated inputs; the mini-secret against
//! substrate-bip39 0.6.1; and `bittensor_crypto::suri` junction chain codes against Substrate's rule written
//! with `str::parse`, parity-scale-codec 3.7.5 and blake2 0.11.0.

use bip39::{Language, Mnemonic};
use blake2::Digest as _;
use bittensor_crypto::bip39::{self as ours, MAX_ENTROPY_BYTES, WORD_COUNT, WordRange};
use bittensor_crypto::suri;
use parity_scale_codec::Encode;
use testing::SplitMix64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0xB1B3_9000_0000_0005;
const ENTROPY_DRAWS: usize = 3_000;
const MINI_SECRET_DRAWS: usize = 40;
const PREFIX_DRAWS: usize = 20_000;
const JUNCTION_DRAWS: usize = 20_000;

fn draw_vec(random: &mut SplitMix64, len: usize) -> Vec<u8> {
    (0..len).map(|_| random.draw() as u8).collect()
}

fn english() -> &'static [&'static str; 2048] {
    Language::English.word_list()
}

#[test]
fn the_word_list_is_the_english_list() {
    for index in 0..WORD_COUNT {
        assert_eq!(ours::word(index).unwrap(), english()[usize::from(index)].as_bytes());
    }
    assert!(ours::word(WORD_COUNT).is_err());
}

/// The range bip39 gives for `prefix`: its matches, else where the prefix would sort.
fn theirs_range(prefix: &str) -> WordRange {
    let first = english().iter().filter(|word| **word < prefix).count();
    let count = Language::English.words_by_prefix_iter(prefix).count();
    WordRange { first: u16::try_from(first).unwrap(), end: u16::try_from(first + count).unwrap() }
}

#[test]
fn every_short_prefix_and_drawn_long_ones_give_the_range_of_bip39() {
    let letters: Vec<char> = ('a'..='z').collect();
    let mut prefixes = vec![String::new()];
    for first in &letters {
        prefixes.push(first.to_string());
        for second in &letters {
            prefixes.push([*first, *second].iter().collect());
        }
    }
    let mut random = SplitMix64::new(SEED);
    for _ in 0..PREFIX_DRAWS {
        let word = english()[usize::try_from(random.draw() % 2048).unwrap()];
        let len = usize::try_from(random.draw() % 4).unwrap() + 1;
        let mut prefix: String = word.chars().take(len).collect();
        if random.draw() % 4 == 0 {
            prefix.push(*random.choose(&letters).unwrap());
        }
        prefixes.push(prefix);
    }
    for prefix in prefixes {
        assert_eq!(ours::prefix_range(prefix.as_bytes()), Ok(theirs_range(&prefix)), "{prefix}");
    }
}

#[test]
fn drawn_entropy_encodes_and_decodes_as_bip39_does() {
    let mut random = SplitMix64::new(SEED ^ 1);
    for draw in 0..ENTROPY_DRAWS {
        let len = usize::try_from(random.draw() % 40).unwrap();
        let entropy = draw_vec(&mut random, len);
        let mut phrase = [0_u8; ours::MAX_MNEMONIC_BYTES];
        let encoded = ours::entropy_to_mnemonic(&entropy, &mut phrase);
        let Ok(theirs) = Mnemonic::from_entropy(&entropy) else {
            assert!(encoded.is_err(), "draw {draw}: length {len}");
            continue;
        };
        let written = encoded.unwrap();
        let text = theirs.to_string();
        assert_eq!(&phrase[..written], text.as_bytes(), "draw {draw}");

        let mut words: Vec<&str> = text.split(' ').collect();
        match random.draw() % 4 {
            0 => {
                let position = usize::try_from(random.draw()).unwrap() % words.len();
                words[position] = english()[usize::try_from(random.draw() % 2048).unwrap()];
            }
            1 => {
                words.pop();
            }
            2 => words.push(english()[usize::try_from(random.draw() % 2048).unwrap()]),
            _ => {}
        }
        let candidate = words.join(" ");
        let mut decoded = [0_u8; MAX_ENTROPY_BYTES];
        let ours_result = ours::mnemonic_to_entropy(candidate.as_bytes(), &mut decoded);
        match Mnemonic::parse_in_normalized(Language::English, &candidate) {
            Ok(theirs) => {
                let expected = theirs.to_entropy();
                assert_eq!(ours_result, Ok(expected.len()), "draw {draw}: {candidate}");
                assert_eq!(&decoded[..expected.len()], expected, "draw {draw}");
            }
            Err(_) => assert!(ours_result.is_err(), "draw {draw}: {candidate}"),
        }
    }
}

#[test]
fn drawn_mini_secrets_agree_with_substrate_bip39() {
    let mut random = SplitMix64::new(SEED ^ 2);
    for draw in 0..MINI_SECRET_DRAWS {
        let len = [16, 20, 24, 28, 32][usize::try_from(random.draw() % 5).unwrap()];
        let entropy = draw_vec(&mut random, len);
        let password: String = (0..random.draw() % 12)
            .map(|_| char::from(b'!' + (random.draw() % 90) as u8))
            .collect();
        let mnemonic = Mnemonic::from_entropy(&entropy).unwrap().to_string();
        let mut mini_secret = [0_u8; 32];
        ours::mnemonic_to_mini_secret(mnemonic.as_bytes(), password.as_bytes(), &mut mini_secret)
            .unwrap();
        let theirs = substrate_bip39::mini_secret_from_entropy(&entropy, &password).unwrap();
        assert_eq!(mini_secret, theirs.to_bytes(), "draw {draw}");
    }
}

/// Substrate's chain code of a junction text.
fn theirs_chain_code(text: &str) -> [u8; 32] {
    let mut chain_code = [0_u8; 32];
    if let Ok(number) = text.parse::<u64>() {
        chain_code[..8].copy_from_slice(&number.to_le_bytes());
        return chain_code;
    }
    let encoded = text.encode();
    if encoded.len() <= 32 {
        chain_code[..encoded.len()].copy_from_slice(&encoded);
    } else {
        chain_code.copy_from_slice(&blake2::Blake2b256::digest(&encoded));
    }
    chain_code
}

#[test]
fn drawn_junctions_give_substrate_chain_codes() {
    let alphabet: Vec<char> = "0123456789+-_ aZ/".chars().collect();
    let mut random = SplitMix64::new(SEED ^ 3);
    let mut texts: Vec<String> =
        ["", "0", "+0", "+", "007", "18446744073709551615", "18446744073709551616", "-1", "Alice"]
            .iter()
            .map(ToString::to_string)
            .collect();
    for _ in 0..JUNCTION_DRAWS {
        let len = usize::try_from(random.draw() % 80).unwrap();
        texts.push((0..len).map(|_| *random.choose(&alphabet).unwrap()).collect());
    }
    for text in texts {
        assert_eq!(
            suri::junction_chain_code(text.as_bytes()),
            Ok(theirs_chain_code(&text)),
            "{text}"
        );
    }
}
