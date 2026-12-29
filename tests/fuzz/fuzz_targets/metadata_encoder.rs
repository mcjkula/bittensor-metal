//! Metadata V16 encoder cursor over arbitrary types, operations, output sizes, and resume states:
//! verifies totality and output length bounds.

#![no_main]

use fuzz::Input;
use bittensor_metadata::encoder::cursor::EncoderCursor;
use bittensor_metadata::registry::TypeId;
use bittensor_metadata::value::{BitSequenceInput, Compact, CompactKind, Scalar};

/// Maximum output buffer allocated per fuzz case.
const MAX_OUTPUT: usize = 2048;

/// Maximum encoder operations executed per fuzz case.
const MAX_STEPS: usize = 64;

/// Maximum encoded/byte-slice payload pushed in a single step.
const MAX_PUSH_BYTES: usize = 256;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let metadata = fuzz::pinned_metadata();
    let mut input = Input::new(data);
    let output_len = usize::try_from(input.value_in(0, MAX_OUTPUT as u64)).unwrap_or(0);
    let init_kind = input.value_in(0, 4);
    let mut cursor = match init_kind {
        0 => {
            let type_id = u32::try_from(input.value_in(0, u64::from(metadata.type_count().saturating_add(4))))
                .unwrap_or(0);
            EncoderCursor::init_type(metadata, TypeId::new(type_id), output_len)
        }
        1 => {
            let pallet = input.slice(32);
            let call = input.slice(32);
            let Ok(c) = EncoderCursor::init_call(metadata, pallet, call, output_len) else {
                return;
            };
            c
        }
        2 => {
            let pallet = input.slice(32);
            let entry = input.slice(32);
            let Ok(c) = EncoderCursor::init_storage_key(metadata, pallet, entry, output_len) else {
                return;
            };
            c
        }
        3 => {
            let api = input.slice(32);
            let method = input.slice(32);
            let Ok(c) = EncoderCursor::init_api_params(metadata, api, method, output_len) else {
                return;
            };
            c
        }
        _ => {
            let pallet = input.slice(32);
            let function = input.slice(32);
            let Ok(c) =
                EncoderCursor::init_view_function_params(metadata, pallet, function, output_len)
            else {
                return;
            };
            c
        }
    };

    let mut output = vec![0_u8; output_len];
    for _ in 0..MAX_STEPS {
        if input.rest().is_empty() {
            break;
        }
        let op = input.value_in(0, 12);
        let result = match op {
            0 => cursor.push_composite(&mut output),
            1 => {
                let variant = u8::try_from(input.value_in(0, 255)).unwrap_or(0);
                cursor.push_variant(variant, &mut output)
            }
            2 => {
                let len = usize::try_from(input.value_in(0, 16)).unwrap_or(0);
                cursor.push_sequence(len, &mut output)
            }
            3 => cursor.push_array(&mut output),
            4 => cursor.push_tuple(&mut output),
            5 => push_scalar(&mut cursor, &mut input, &mut output),
            6 => {
                let kind = match input.value_in(0, 5) {
                    0 => CompactKind::Unit,
                    1 => CompactKind::U8,
                    2 => CompactKind::U16,
                    3 => CompactKind::U32,
                    4 => CompactKind::U64,
                    _ => CompactKind::U128,
                };
                let lo = u128::from(input.value());
                let hi = u128::from(input.value());
                let compact = Compact { kind, value: lo | (hi << 64) };
                cursor.push_compact(&compact, &mut output)
            }
            7 => {
                let bit_len = u32::try_from(input.value_in(0, 64)).unwrap_or(0);
                let bytes = input.slice(16);
                let bits = BitSequenceInput { bit_len, bytes };
                cursor.push_bit_sequence(&bits, &mut output)
            }
            8 => {
                let encoded = input.slice(MAX_PUSH_BYTES);
                cursor.push_encoded(encoded, &mut output)
            }
            9 => {
                let bytes = input.slice(MAX_PUSH_BYTES);
                cursor.push_bytes(bytes, &mut output)
            }
            10 => {
                if let Ok(progress) = cursor.progress()
                    && let Ok(resumed) = EncoderCursor::resume(metadata, output_len, &progress)
                {
                    cursor = resumed;
                }
                let _: Result<_, _> = cursor.expected_type();
                let _: Result<_, _> = cursor.done();
                continue;
            }
            11 => {
                let _: u32 = cursor.error_field();
                let _: Result<_, _> = cursor.done();
                continue;
            }
            _ => {
                if let Ok(written) = cursor.finalize(&mut output)
                    && output_len != 0
                {
                    assert!(written <= output_len);
                }
                continue;
            }
        };
        let _: Result<usize, _> = result;
    }
    if let Ok(written) = cursor.finalize(&mut output)
        && output_len != 0
    {
        assert!(written <= output_len);
    }
});

/// Draws an arbitrary [`Scalar`] from `input` and pushes it into `cursor`.
fn push_scalar(
    cursor: &mut EncoderCursor<'_>,
    input: &mut Input<'_>,
    output: &mut [u8],
) -> Result<usize, bittensor_metadata::encoder::EncodeError> {
    let raw = input.value();
    let scalar = match input.value_in(0, 14) {
        0 => Scalar::Bool((raw & 1) != 0),
        1 => Scalar::Char(char::from_u32(u32::try_from(raw & 0xFFFF).unwrap_or(0)).unwrap_or('a')),
        2 => Scalar::Str(input.slice(64)),
        3 => Scalar::U8(raw as u8),
        4 => Scalar::U16(raw as u16),
        5 => Scalar::U32(raw as u32),
        6 => Scalar::U64(raw),
        7 => Scalar::U128(input.array::<16>()),
        8 => Scalar::U256(input.array::<32>()),
        9 => Scalar::I8(raw as i8),
        10 => Scalar::I16(raw as i16),
        11 => Scalar::I32(raw as i32),
        12 => Scalar::I64(raw as i64),
        13 => Scalar::I128(input.array::<16>()),
        _ => Scalar::I256(input.array::<32>()),
    };
    cursor.push_primitive(&scalar, output)
}
