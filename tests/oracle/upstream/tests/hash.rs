//! `bittensor_crypto::hash` against the RustCrypto hashes, `blake3`, `keccak`, `twox-hash`, `hmac` and
//! `pbkdf2`: every input of up to two bytes, block-boundary lengths, drawn inputs
//! across block boundaries, and streaming split at every offset.

use blake2::Digest as _;
use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::hash::blake3::Blake3;
use bittensor_crypto::hash::hmac::{HmacSha256, HmacSha384, HmacSha512};
use bittensor_crypto::hash::keccak::{self, Keccak256, Sha3_256, Sha3_512, Shake128, Shake256};
use bittensor_crypto::hash::sha2::{Sha256, Sha384, Sha512};
use bittensor_crypto::hash::xxhash::{self, XxHash64};
use bittensor_crypto::hash::{self, pbkdf2 as seed};
use hmac::{KeyInit as _, Mac as _};
use shake::{ExtendableOutput as _, Update as _, XofReader as _};
use testing::SplitMix64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x4A54_0000_0000_0003;

/// Drawn inputs per one-shot hash.
const DRAWS: usize = 3_000;

/// The longest drawn input: past three BLAKE3 chunks, so the tree has parents of parents.
const MAX_DRAWN: usize = 4 * 1024 + 300;

/// Block-boundary input lengths for the one-shot hash sweep.
const BOUNDARY_LENGTHS: [usize; 16] =
    [0, 1, 31, 32, 63, 64, 127, 128, 135, 136, 137, 1023, 1024, 1025, 2048, 2050];

/// The one-shot hashes of `bittensor_crypto::hash`, each with upstream's digest of the same input.
struct OneShot {
    name: &'static str,
    ours: fn(&[u8]) -> Vec<u8>,
    upstream: fn(&[u8]) -> Vec<u8>,
}

/// Upstream's Substrate twox of `lanes` lanes.
fn upstream_twox(input: &[u8], lanes: u64) -> Vec<u8> {
    (0..lanes).flat_map(|seed| twox_hash::XxHash64::oneshot(seed, input).to_le_bytes()).collect()
}

const ONE_SHOTS: [OneShot; 10] = [
    OneShot {
        name: "blake2_128",
        ours: |input| {
            let mut out = [0; 16];
            hash::blake2_128(input, &mut out);
            out.to_vec()
        },
        upstream: |input| blake2::Blake2b128::digest(input).to_vec(),
    },
    OneShot {
        name: "blake2_256",
        ours: |input| {
            let mut out = [0; 32];
            hash::blake2_256(input, &mut out);
            out.to_vec()
        },
        upstream: |input| blake2::Blake2b256::digest(input).to_vec(),
    },
    OneShot {
        name: "blake3",
        ours: |input| {
            let mut out = [0; 32];
            hash::blake3(input, &mut out);
            out.to_vec()
        },
        upstream: |input| blake3::hash(input).as_bytes().to_vec(),
    },
    OneShot {
        name: "keccak_256",
        ours: |input| {
            let mut out = [0; 32];
            hash::keccak_256(input, &mut out);
            out.to_vec()
        },
        upstream: |input| sha3::Keccak256::digest(input).to_vec(),
    },
    OneShot {
        name: "sha3_256",
        ours: |input| {
            let mut out = [0; 32];
            hash::sha3_256(input, &mut out);
            out.to_vec()
        },
        upstream: |input| sha3::Sha3_256::digest(input).to_vec(),
    },
    OneShot {
        name: "sha2_256",
        ours: |input| {
            let mut out = [0; 32];
            hash::sha2_256(input, &mut out);
            out.to_vec()
        },
        upstream: |input| sha2::Sha256::digest(input).to_vec(),
    },
    OneShot {
        name: "sha2_384",
        ours: |input| {
            let mut out = [0; 48];
            hash::sha2_384(input, &mut out);
            out.to_vec()
        },
        upstream: |input| sha2::Sha384::digest(input).to_vec(),
    },
    OneShot {
        name: "twox_64",
        ours: |input| {
            let mut out = [0; 8];
            hash::twox_64(input, &mut out);
            out.to_vec()
        },
        upstream: |input| upstream_twox(input, 1),
    },
    OneShot {
        name: "twox_128",
        ours: |input| {
            let mut out = [0; 16];
            hash::twox_128(input, &mut out);
            out.to_vec()
        },
        upstream: |input| upstream_twox(input, 2),
    },
    OneShot {
        name: "twox_256",
        ours: |input| {
            let mut out = [0; 32];
            hash::twox_256(input, &mut out);
            out.to_vec()
        },
        upstream: |input| upstream_twox(input, 4),
    },
];

/// A drawn length up to `max`, half of the time within eight bytes of a multiple of 64.
fn draw_len(random: &mut SplitMix64, max: usize) -> usize {
    let len = (random.draw() % (max as u64 + 1)) as usize;
    if random.draw() % 2 == 0 {
        let near = (len / 64) * 64 + (random.draw() % 17) as usize;
        near.saturating_sub(8).min(max)
    } else {
        len
    }
}

/// `len` drawn bytes.
fn draw_bytes(random: &mut SplitMix64, len: usize) -> Vec<u8> {
    (0..len).map(|_| random.draw() as u8).collect()
}

/// Deterministic input buffer for the one-shot boundary sweep.
fn boundary_input() -> Vec<u8> {
    (0..2050_usize).map(|index| (index.wrapping_mul(131).wrapping_add(37)) as u8).collect()
}

/// Every input of up to two bytes.
fn short_inputs() -> impl Iterator<Item = Vec<u8>> {
    let empty = std::iter::once(Vec::new());
    let one = (0..=u8::MAX).map(|byte| vec![byte]);
    let two = (0..=u16::MAX).map(|pair| pair.to_le_bytes().to_vec());
    empty.chain(one).chain(two)
}

#[test]
fn one_shot_hashes_agree_on_every_input_of_up_to_two_bytes() {
    for input in short_inputs() {
        for one_shot in &ONE_SHOTS {
            assert_eq!(
                (one_shot.ours)(&input),
                (one_shot.upstream)(&input),
                "{} {input:02x?}",
                one_shot.name
            );
        }
    }
}

#[test]
fn one_shot_hashes_agree_at_block_boundary_lengths() {
    let input = boundary_input();
    for len in BOUNDARY_LENGTHS {
        for one_shot in &ONE_SHOTS {
            let bytes = &input[..len];
            assert_eq!(
                (one_shot.ours)(bytes),
                (one_shot.upstream)(bytes),
                "{} length {len}",
                one_shot.name
            );
        }
    }
}

#[test]
fn one_shot_hashes_agree_on_drawn_inputs_across_block_boundaries() {
    let mut random = SplitMix64::new(SEED);
    for _ in 0..DRAWS {
        let len = draw_len(&mut random, MAX_DRAWN);
        let input = draw_bytes(&mut random, len);
        for one_shot in &ONE_SHOTS {
            assert_eq!(
                (one_shot.ours)(&input),
                (one_shot.upstream)(&input),
                "{} length {len}",
                one_shot.name
            );
        }
    }
}

/// Asserts that `stream` gives `expected` for `input` split at every offset.
fn assert_every_split(
    input: &[u8],
    expected: &[u8],
    name: &str,
    stream: impl Fn(&[u8], &[u8]) -> Vec<u8>,
) {
    for split in 0..=input.len() {
        let (head, tail) = input.split_at(split);
        assert_eq!(stream(head, tail), expected, "{name} split at {split} of {}", input.len());
    }
}

#[test]
fn streaming_hashes_agree_at_every_split() {
    let mut random = SplitMix64::new(SEED ^ 1);
    for len in [0, 1, 63, 64, 65, 127, 128, 129, 135, 136, 137, 168, 300] {
        let input = draw_bytes(&mut random, len);
        assert_every_split(
            &input,
            &blake2::Blake2b512::digest(&input),
            "blake2b_512",
            |head, tail| {
                let mut state = Blake2b::<64>::EMPTY;
                state.update(head);
                state.update(tail);
                let mut out = [0; 64];
                state.finalize(&mut out);
                out.to_vec()
            },
        );
        assert_every_split(&input, &sha3::Keccak256::digest(&input), "keccak_256", |head, tail| {
            let mut state = Keccak256::EMPTY;
            state.update(head);
            state.update(tail);
            let mut out = [0; 32];
            state.finalize(&mut out);
            out.to_vec()
        });
        assert_every_split(&input, &sha3::Sha3_256::digest(&input), "sha3_256", |head, tail| {
            let mut state = Sha3_256::EMPTY;
            state.update(head);
            state.update(tail);
            let mut out = [0; 32];
            state.finalize(&mut out);
            out.to_vec()
        });
        assert_every_split(&input, &sha3::Sha3_512::digest(&input), "sha3_512", |head, tail| {
            let mut state = Sha3_512::EMPTY;
            state.update(head);
            state.update(tail);
            let mut out = [0; 64];
            state.finalize(&mut out);
            out.to_vec()
        });
        assert_every_split(&input, &sha2::Sha256::digest(&input), "sha256", |head, tail| {
            let mut state = Sha256::EMPTY;
            state.update(head);
            state.update(tail);
            let mut out = [0; 32];
            state.finalize(&mut out);
            out.to_vec()
        });
        assert_every_split(&input, &sha2::Sha384::digest(&input), "sha384", |head, tail| {
            let mut state = Sha384::EMPTY;
            state.update(head);
            state.update(tail);
            let mut out = [0; 48];
            state.finalize(&mut out);
            out.to_vec()
        });
        assert_every_split(&input, &sha2::Sha512::digest(&input), "sha512", |head, tail| {
            let mut state = Sha512::EMPTY;
            state.update(head);
            state.update(tail);
            let mut out = [0; 64];
            state.finalize(&mut out);
            out.to_vec()
        });
        for seed in [0, 1, u64::MAX] {
            let expected = twox_hash::XxHash64::oneshot(seed, &input).to_le_bytes();
            assert_every_split(&input, &expected, "xxhash64", |head, tail| {
                let mut state = XxHash64::with_seed(seed);
                state.update(head);
                state.update(tail);
                state.finish().to_le_bytes().to_vec()
            });
        }
        let mut shake128 = [0; 200];
        shake::Shake128::digest_xof(&input, &mut shake128);
        assert_every_split(&input, &shake128, "shake128", |head, tail| {
            let mut state = Shake128::EMPTY;
            state.update(head);
            state.update(tail);
            let mut out = [0; 200];
            state.reader().squeeze(&mut out);
            out.to_vec()
        });
        let mut shake256 = [0; 200];
        shake::Shake256::digest_xof(&input, &mut shake256);
        assert_every_split(&input, &shake256, "shake256", |head, tail| {
            let mut state = Shake256::EMPTY;
            state.update(head);
            state.update(tail);
            let mut out = [0; 200];
            state.reader().squeeze(&mut out);
            out.to_vec()
        });
    }
}

#[test]
fn streaming_blake3_agrees_at_every_split_across_chunks() {
    let mut random = SplitMix64::new(SEED ^ 2);
    for len in [0, 1, 64, 1023, 1024, 1025, 2048, 2050, 3073] {
        let input = draw_bytes(&mut random, len);
        assert_every_split(&input, blake3::hash(&input).as_bytes(), "blake3", |head, tail| {
            let mut state = Blake3::EMPTY;
            state.update(head);
            state.update(tail);
            let mut out = [0; 32];
            state.finalize(&mut out);
            out.to_vec()
        });
    }
}

#[test]
fn shake_readers_agree_at_every_squeeze_split() {
    let mut random = SplitMix64::new(SEED ^ 3);
    let input = draw_bytes(&mut random, 2 * keccak::RATE_SHAKE128 + 3);
    let mut expected = vec![0; 3 * keccak::RATE_SHAKE128 + 7];
    let mut upstream = shake::Shake128::default();
    upstream.update(&input);
    upstream.finalize_xof().read(&mut expected);
    for split in 0..=expected.len() {
        let mut state = Shake128::EMPTY;
        state.update(&input);
        let mut reader = state.reader();
        let mut out = vec![0; expected.len()];
        let (head, tail) = out.split_at_mut(split);
        reader.squeeze(head);
        reader.squeeze(tail);
        assert_eq!(out, expected, "squeeze split at {split}");
    }
}

#[test]
fn the_permutation_agrees_with_keccak() {
    let mut random = SplitMix64::new(SEED ^ 4);
    let mut pattern_state = [0_u64; 25];
    for (index, lane) in pattern_state.iter_mut().enumerate() {
        let bytes: [u8; 8] = std::array::from_fn(|byte| {
            ((index * 8 + byte).wrapping_mul(149).wrapping_add(37)) as u8
        });
        *lane = u64::from_le_bytes(bytes);
    }
    let mut states = vec![pattern_state, [0; 25]];
    states.extend((0..1000).map(|_| std::array::from_fn(|_| random.draw())));
    for state in states {
        let mut ours = state;
        keccak::f1600(&mut ours);
        let mut upstream = state;
        ::keccak::Keccak::new().with_f1600(|f1600| f1600(&mut upstream));
        assert_eq!(ours, upstream);
    }
}

#[test]
fn hmac_agrees_with_hmac() {
    let mut random = SplitMix64::new(SEED ^ 5);
    let fixed_key = [0xAA; 129];
    let fixed_input = [0x37; 67];
    let mut cases: Vec<(Vec<u8>, Vec<u8>)> = [20, 65, 129]
        .into_iter()
        .map(|key_len| (fixed_key[..key_len].to_vec(), fixed_input.to_vec()))
        .collect();
    for _ in 0..2000 {
        let key_len = draw_len(&mut random, 300);
        let key = draw_bytes(&mut random, key_len);
        let input_len = draw_len(&mut random, 400);
        cases.push((key, draw_bytes(&mut random, input_len)));
    }
    for (key, input) in cases {
        let mut tag256 = [0; 32];
        HmacSha256::mac(&input, &key, &mut tag256);
        let mut upstream256 = hmac::Hmac::<sha2::Sha256>::new_from_slice(&key).expect("any key");
        hmac::Mac::update(&mut upstream256, &input);
        assert_eq!(tag256, upstream256.finalize().into_bytes().as_slice(), "key {}", key.len());

        let mut tag384 = [0; 48];
        HmacSha384::mac(&input, &key, &mut tag384);
        let mut upstream384 = hmac::Hmac::<sha2::Sha384>::new_from_slice(&key).expect("any key");
        hmac::Mac::update(&mut upstream384, &input);
        assert_eq!(tag384, upstream384.finalize().into_bytes().as_slice(), "key {}", key.len());

        let mut tag512 = [0; 64];
        HmacSha512::with_key(&key, |state| halves(state, &input, &mut tag512));
        let mut upstream512 = hmac::Hmac::<sha2::Sha512>::new_from_slice(&key).expect("any key");
        hmac::Mac::update(&mut upstream512, &input);
        assert_eq!(tag512, upstream512.finalize().into_bytes().as_slice(), "key {}", key.len());
    }
}

#[test]
fn the_seed_agrees_with_pbkdf2() {
    let mut random = SplitMix64::new(SEED ^ 6);
    let mut cases = vec![
        (vec![0; 16], b"".to_vec()),
        (vec![0; 16], "\u{e9}".as_bytes().to_vec()),
        (vec![0xFF; 32], b"Substrate".to_vec()),
    ];
    for _ in 0..40 {
        let entropy_len = [16, 20, 24, 28, 32][(random.draw() % 5) as usize];
        let entropy = draw_bytes(&mut random, entropy_len);
        let password_len = (random.draw() % 200) as usize;
        cases.push((entropy, draw_bytes(&mut random, password_len)));
    }
    for (entropy, password) in cases {
        let mut ours = [0; 64];
        seed::seed_from_entropy(&entropy, &password, &mut ours);
        let salt = [b"mnemonic".as_slice(), &password].concat();
        let mut upstream = [0; 64];
        pbkdf2::pbkdf2_hmac::<sha2::Sha512>(&entropy, &salt, 2048, &mut upstream);
        assert_eq!(ours, upstream, "entropy {entropy:02x?}");
    }
}

#[test]
fn hash32_agrees_with_sha512() {
    let mut random = SplitMix64::new(SEED ^ 7);
    for _ in 0..1000 {
        let input: [u8; 32] = std::array::from_fn(|_| random.draw() as u8);
        let mut ours = [0; 64];
        Sha512::hash32(&input, &mut ours);
        assert_eq!(ours, sha2::Sha512::digest(input).as_slice());
    }
}

#[test]
fn xxhash64_agrees_under_drawn_seeds() {
    let mut random = SplitMix64::new(SEED ^ 8);
    for _ in 0..DRAWS {
        let seed = random.draw();
        let len = draw_len(&mut random, 300);
        let input = draw_bytes(&mut random, len);
        assert_eq!(xxhash::digest(seed, &input), twox_hash::XxHash64::oneshot(seed, &input));
    }
}

/// Absorbs `input` in two halves and writes the tag.
fn halves(state: &mut HmacSha512, input: &[u8], output: &mut [u8; 64]) {
    let (head, tail) = input.split_at(input.len() / 2);
    state.update(head);
    state.update(tail);
    state.finalize(output);
}
