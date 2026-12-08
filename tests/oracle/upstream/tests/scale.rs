//! `scale` against `parity-scale-codec`: compact integers and fixed-element
//! sequences, on edge values and on drawn inputs, encodings compared byte
//! for byte and decodings compared by value and bytes consumed.

use parity_scale_codec::{Compact, Decode, Encode};
use scale::{compact, primitive, sequence};
use testing::SplitMix64;

/// The seed of the drawn inputs; a disagreement replays from it.
const SEED: u64 = 0x5CA1_E0C0_DEC0_0001;
const DRAWS: usize = 200_000;

/// A drawn value whose bit width is itself drawn, so every encoding mode occurs.
fn draw_u128(random: &mut SplitMix64) -> u128 {
    let wide = (u128::from(random.draw()) << 64) | u128::from(random.draw());
    wide.checked_shr((random.draw() % 129) as u32).unwrap_or(0)
}

/// Up to `max` drawn bytes, the first often a valid compact length prefix.
fn draw_bytes(random: &mut SplitMix64, max: usize) -> Vec<u8> {
    let len = (random.draw() % (max as u64 + 1)) as usize;
    (0..len).map(|_| random.draw() as u8).collect()
}

/// Upstream's compact decoding of `input` as `T`, with the bytes it consumed.
fn upstream_compact<T>(input: &[u8]) -> Option<(T, usize)>
where
    Compact<T>: Decode,
{
    let mut rest = input;
    let value = Compact::<T>::decode(&mut rest).ok()?;
    Some((value.0, input.len() - rest.len()))
}

/// This crate's compact decoding of `input` as `T`, with the bytes it consumed.
fn ours_compact<T>(input: &[u8]) -> Option<(T, usize)>
where
    T: TryFrom<u64> + TryFrom<u128>,
{
    let (value, rest) = compact::decode::<T>(input).ok()?;
    Some((value, input.len() - rest.len()))
}

fn compact_encodings_agree(value: u128) {
    let expected = Compact(value).encode();
    let mut output = vec![0xA5; compact::MAX_ENCODED_BYTES];
    let written = compact::encode_into(value, &mut output).expect("17 bytes hold every compact");
    assert_eq!(&output[..written], expected.as_slice(), "compact {value:#x}");
    assert_eq!(compact::byte_len(value), expected.len(), "compact {value:#x}");
}

fn compact_decodings_agree(input: &[u8]) {
    assert_eq!(ours_compact::<u8>(input), upstream_compact::<u8>(input), "u8 {input:02x?}");
    assert_eq!(ours_compact::<u16>(input), upstream_compact::<u16>(input), "u16 {input:02x?}");
    assert_eq!(ours_compact::<u32>(input), upstream_compact::<u32>(input), "u32 {input:02x?}");
    assert_eq!(ours_compact::<u64>(input), upstream_compact::<u64>(input), "u64 {input:02x?}");
    assert_eq!(ours_compact::<u128>(input), upstream_compact::<u128>(input), "u128 {input:02x?}");
}

#[test]
fn compact_encodings_of_edges_and_draws() {
    let mut random = SplitMix64::new(SEED);
    let mut edges = vec![0, u128::MAX];
    for bit in 0..128 {
        let power = 1_u128 << bit;
        edges.extend([power - 1, power, power + 1]);
    }
    for value in edges.into_iter().chain((0..DRAWS).map(|_| draw_u128(&mut random))) {
        compact_encodings_agree(value);
    }
}

#[test]
fn compact_decodings_of_short_inputs_encodings_and_draws() {
    compact_decodings_agree(&[]);
    for byte in 0..=u8::MAX {
        compact_decodings_agree(&[byte]);
    }
    for pair in 0..=u16::MAX {
        compact_decodings_agree(&pair.to_le_bytes());
    }
    let mut random = SplitMix64::new(SEED ^ 1);
    for _ in 0..DRAWS {
        let encoded = Compact(draw_u128(&mut random)).encode();
        for end in 0..=encoded.len() {
            compact_decodings_agree(&encoded[..end]);
        }
        let mut longer = encoded;
        longer.push(random.draw() as u8);
        compact_decodings_agree(&longer);
        compact_decodings_agree(&draw_bytes(&mut random, 18));
    }
}

/// Encodes `values` with this crate into an exact buffer.
fn ours_sequence<T>(values: &[T]) -> Vec<u8>
where
    T: primitive::Primitive,
{
    let size = sequence::byte_len::<T>(values.len()).expect("the length fits a u32");
    let mut output = vec![0xA5; size];
    let written =
        sequence::encode_into(values.iter().copied(), &mut output).expect("the buffer is exact");
    assert_eq!(written, size);
    output
}

/// Asserts that this crate and upstream agree on `Vec<T>` for `values` and
/// on drawn encodings.
fn sequences_agree<T>(random: &mut SplitMix64, draw: fn(&mut SplitMix64) -> T)
where
    T: primitive::Primitive + Encode + Decode + PartialEq + core::fmt::Debug,
{
    for _ in 0..DRAWS / 20 {
        let length = (random.draw() % 70) as usize;
        let values: Vec<T> = (0..length).map(|_| draw(random)).collect();
        let expected = values.encode();
        assert_eq!(ours_sequence(&values), expected, "{values:?}");
        for encoded in [
            expected.clone(),
            expected[..expected.len().saturating_sub(1)].to_vec(),
            draw_bytes(random, 40),
        ] {
            let upstream = {
                let mut rest = encoded.as_slice();
                Vec::<T>::decode(&mut rest)
                    .ok()
                    .map(|decoded| (decoded, encoded.len() - rest.len()))
            };
            let ours = sequence::decode::<T>(&encoded)
                .ok()
                .map(|(elements, rest)| (elements.collect::<Vec<T>>(), encoded.len() - rest.len()));
            assert_eq!(ours, upstream, "{encoded:02x?}");
        }
    }
}

#[test]
fn fixed_element_sequences_of_every_width() {
    let mut random = SplitMix64::new(SEED ^ 2);
    sequences_agree::<u8>(&mut random, |random| random.draw() as u8);
    sequences_agree::<u16>(&mut random, |random| random.draw() as u16);
    sequences_agree::<u32>(&mut random, |random| random.draw() as u32);
    sequences_agree::<u64>(&mut random, SplitMix64::draw);
    sequences_agree::<i8>(&mut random, |random| random.draw() as i8);
    sequences_agree::<i16>(&mut random, |random| random.draw() as i16);
    sequences_agree::<i32>(&mut random, |random| random.draw() as i32);
    sequences_agree::<i64>(&mut random, |random| random.draw() as i64);
}

#[test]
fn bool_sequences_and_strings() {
    let mut random = SplitMix64::new(SEED ^ 3);
    for _ in 0..DRAWS / 4 {
        let encoded = draw_bytes(&mut random, 12);
        let upstream_bools = {
            let mut rest = encoded.as_slice();
            Vec::<bool>::decode(&mut rest).ok().map(|decoded| (decoded, encoded.len() - rest.len()))
        };
        let ours_bools = sequence::decode_bools(&encoded).ok().map(|(elements, rest)| {
            let decoded = elements.map(|byte| byte == 1).collect::<Vec<bool>>();
            (decoded, encoded.len() - rest.len())
        });
        assert_eq!(ours_bools, upstream_bools, "bools {encoded:02x?}");
        let upstream_text = {
            let mut rest = encoded.as_slice();
            String::decode(&mut rest).ok().map(|decoded| (decoded, encoded.len() - rest.len()))
        };
        let ours_text = sequence::decode_str(&encoded)
            .ok()
            .map(|(text, rest)| (text.to_owned(), encoded.len() - rest.len()));
        assert_eq!(ours_text, upstream_text, "string {encoded:02x?}");
        let bytes = draw_bytes(&mut random, 80);
        let mut output = vec![0xA5; bytes.len() + compact::MAX_ENCODED_BYTES];
        let written = sequence::encode_bytes_into(&bytes, &mut output)
            .expect("the buffer holds the sequence");
        assert_eq!(&output[..written], bytes.encode().as_slice(), "bytes {bytes:02x?}");
    }
}
