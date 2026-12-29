//! `bittensor_crypto::ss58` against bs58 0.5.1 with the SS58 prefix and checksum written here from the
//! Substrate rule over blake2 0.11.0, on every prefix 0..=16383 with a drawn account, and on
//! mutated addresses; and `bittensor_crypto::account_ids` against the FRAME tuples written with
//! parity-scale-codec 3.7.5.

use blake2::Digest as _;
use bittensor_crypto::account_ids::{self, Location, MultisigError};
use bittensor_crypto::ss58::{self, DecodeError, Decoded, EncodeError, MAX_ADDRESS_BYTES};
use parity_scale_codec::Encode;
use testing::SplitMix64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x5535_8000_0000_0006;
const MUTATIONS: usize = 4;
const ACCOUNT_DRAWS: usize = 2_000;
const MAX_PREFIX: u16 = 16_383;

fn draw_account(random: &mut SplitMix64) -> [u8; 32] {
    let mut bytes = [0_u8; 32];
    for chunk in bytes.chunks_mut(8) {
        chunk.copy_from_slice(&random.draw().to_le_bytes());
    }
    bytes
}

/// The SS58 prefix bytes Substrate writes for `prefix`.
fn theirs_prefix(prefix: u16) -> Vec<u8> {
    if prefix < 64 {
        return vec![prefix as u8];
    }
    let first = ((prefix & 0b0000_0000_1111_1100) as u8) >> 2;
    let second = ((prefix >> 8) as u8) | (((prefix & 0b11) as u8) << 6);
    vec![first | 0b0100_0000, second]
}

fn theirs_checksum(body: &[u8]) -> [u8; 2] {
    let digest = blake2::Blake2b512::new().chain_update(b"SS58PRE").chain_update(body).finalize();
    [digest[0], digest[1]]
}

/// The address bs58 writes for `account` under `prefix`, or `None` for a prefix SS58 refuses.
fn theirs_encode(account: &[u8; 32], prefix: u16) -> Option<String> {
    if prefix > MAX_PREFIX || prefix == 46 || prefix == 47 {
        return None;
    }
    let mut body = theirs_prefix(prefix);
    body.extend_from_slice(account);
    let checksum = theirs_checksum(&body);
    body.extend_from_slice(&checksum);
    Some(bs58::encode(body).into_string())
}

/// The account and prefix of `address` by Substrate's rule over bs58, with the canonical one-byte
/// form and the reserved prefixes refused.
fn theirs_decode(address: &[u8]) -> Option<Decoded> {
    if address.is_empty() || address.len() > MAX_ADDRESS_BYTES {
        return None;
    }
    let data = bs58::decode(address).into_vec().ok()?;
    let (prefix_len, prefix) = match *data.first()? {
        first @ 0..=63 => (1, u16::from(first)),
        first @ 64..=127 => {
            let second = *data.get(1)?;
            let lower = (first << 2) | (second >> 6);
            let upper = second & 0b0011_1111;
            let prefix = u16::from(lower) | (u16::from(upper) << 8);
            if prefix < 64 {
                return None;
            }
            (2, prefix)
        }
        _ => return None,
    };
    if prefix == 46 || prefix == 47 || data.len() != prefix_len + 32 + 2 {
        return None;
    }
    if theirs_checksum(&data[..prefix_len + 32]) != data[prefix_len + 32..] {
        return None;
    }
    Some(Decoded { account_id: data[prefix_len..prefix_len + 32].try_into().unwrap(), prefix })
}

fn ours_encode(account: &[u8; 32], prefix: u16) -> Result<String, EncodeError> {
    let mut address = [0_u8; MAX_ADDRESS_BYTES];
    let len = ss58::encode(account, prefix, &mut address)?;
    Ok(String::from_utf8(address[..len].to_vec()).unwrap())
}

const ALPHABET: &[u8] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz0OIl";

/// Decodes `address` both ways and requires the same account and prefix, or both refusals.
fn decodes_agree(address: &[u8], context: &str) {
    let ours = ss58::decode(address);
    match theirs_decode(address) {
        Some(theirs) => assert_eq!(ours, Ok(theirs), "{context}"),
        None => assert!(ours.is_err(), "{context}: {ours:?}"),
    }
}

#[test]
fn every_prefix_encodes_and_decodes_as_bs58_with_the_substrate_checksum() {
    let mut random = SplitMix64::new(SEED);
    for prefix in 0..=MAX_PREFIX + 1 {
        let account = draw_account(&mut random);
        let ours = ours_encode(&account, prefix);
        let Some(theirs) = theirs_encode(&account, prefix) else {
            assert_eq!(ours, Err(EncodeError::InvalidPrefix), "prefix {prefix}");
            continue;
        };
        assert_eq!(ours.as_deref(), Ok(theirs.as_str()), "prefix {prefix}");
        assert_eq!(
            ss58::decode(theirs.as_bytes()),
            Ok(Decoded { account_id: account, prefix }),
            "prefix {prefix}"
        );
        for _ in 0..MUTATIONS {
            let mut mutated = theirs.clone().into_bytes();
            let position = usize::try_from(random.draw()).unwrap() % mutated.len();
            match random.draw() % 3 {
                0 => {
                    mutated[position] =
                        ALPHABET[usize::try_from(random.draw()).unwrap() % ALPHABET.len()];
                }
                1 => {
                    mutated.remove(position);
                }
                _ => mutated.insert(
                    position,
                    ALPHABET[usize::try_from(random.draw()).unwrap() % ALPHABET.len()],
                ),
            }
            decodes_agree(&mutated, &format!("prefix {prefix}"));
        }
    }
}

#[test]
fn short_outputs_report_the_bs58_length() {
    let mut random = SplitMix64::new(SEED ^ 1);
    for prefix in [0, 42, 63, 64, 16_383] {
        let account = draw_account(&mut random);
        let theirs = theirs_encode(&account, prefix).unwrap();
        let mut short = vec![0xA5_u8; theirs.len() - 1];
        assert_eq!(
            ss58::encode(&account, prefix, &mut short),
            Err(EncodeError::OutputTooSmall { required: theirs.len() })
        );
        assert!(short.iter().all(|byte| *byte == 0xA5));
    }
}

#[test]
fn every_two_byte_encoding_of_a_one_byte_prefix_and_every_unknown_first_byte_is_refused() {
    let mut random = SplitMix64::new(SEED ^ 2);
    for prefix in 0..64_u16 {
        let account = draw_account(&mut random);
        let mut body = vec![0b0100_0000 | ((prefix as u8) >> 2), (prefix as u8 & 0b11) << 6];
        body.extend_from_slice(&account);
        let checksum = theirs_checksum(&body);
        body.extend_from_slice(&checksum);
        let address = bs58::encode(&body).into_string();
        assert_eq!(ss58::decode(address.as_bytes()), Err(DecodeError::InvalidAddress), "{prefix}");
    }
    for first in 128..=255_u8 {
        let mut body = vec![first];
        body.extend_from_slice(&draw_account(&mut random));
        let checksum = theirs_checksum(&body);
        body.extend_from_slice(&checksum);
        let address = bs58::encode(&body).into_string();
        assert_eq!(ss58::decode(address.as_bytes()), Err(DecodeError::InvalidPrefix), "{first}");
    }
}

#[test]
fn drawn_text_decodes_as_bs58_does() {
    let mut random = SplitMix64::new(SEED ^ 3);
    for draw in 0..20_000 {
        let len = usize::try_from(random.draw() % 56).unwrap();
        let text: Vec<u8> = (0..len)
            .map(|_| ALPHABET[usize::try_from(random.draw()).unwrap() % ALPHABET.len()])
            .collect();
        decodes_agree(&text, &format!("draw {draw}"));
    }
}

fn blake2_256(parts: &[&[u8]]) -> [u8; 32] {
    let mut hash = blake2::Blake2b::<blake2::digest::consts::U32>::new();
    for part in parts {
        hash.update(part);
    }
    hash.finalize().into()
}

#[test]
fn drawn_accounts_agree_with_the_frame_tuples() {
    let mut random = SplitMix64::new(SEED ^ 4);
    for draw in 0..ACCOUNT_DRAWS {
        let count = usize::try_from(random.draw() % 6).unwrap();
        let mut signatories: Vec<[u8; 32]> =
            (0..count).map(|_| draw_account(&mut random)).collect();
        let threshold = random.draw() as u16;
        match random.draw() % 4 {
            0 if count > 1 => {
                signatories.sort_unstable();
                signatories[1] = signatories[0];
                assert_eq!(
                    account_ids::multi_account_id(&signatories, threshold),
                    Err(MultisigError::DuplicateSignatory),
                    "draw {draw}"
                );
            }
            1 if count > 1 => {
                signatories.sort_unstable();
                signatories.reverse();
                assert_eq!(
                    account_ids::multi_account_id(&signatories, threshold),
                    Err(MultisigError::SignatoriesOutOfOrder),
                    "draw {draw}"
                );
            }
            _ => {
                signatories.sort_unstable();
                let theirs =
                    blake2_256(&[b"modlpy/utilisuba", &(signatories.clone(), threshold).encode()]);
                assert_eq!(
                    account_ids::multi_account_id(&signatories, threshold),
                    Ok(theirs),
                    "draw {draw}"
                );
            }
        }

        let who = draw_account(&mut random);
        let index = random.draw() as u16;
        assert_eq!(
            account_ids::derivative_account_id(&who, index),
            blake2_256(&[b"modlpy/utilisuba", &(who, index).encode()]),
            "draw {draw}"
        );
        let location =
            Location { block_number: random.draw() as u32, extrinsic_index: random.draw() as u32 };
        let proxy_type: Vec<u8> = (0..random.draw() % 4).map(|_| random.draw() as u8).collect();
        let mut tuple = (who, location.block_number, location.extrinsic_index).encode();
        tuple.extend_from_slice(&proxy_type);
        tuple.extend_from_slice(&index.encode());
        assert_eq!(
            account_ids::pure_account_id(&who, location, &proxy_type, index),
            blake2_256(&[b"modlpy/proxy____", &tuple]),
            "draw {draw}"
        );
    }
}
