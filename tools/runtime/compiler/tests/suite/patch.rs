//! Byte surgery on the pinned metadata: the offsets of its parts and the SCALE pieces a test
//! writes in their place.

use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_metadata::registry::{TypeId, portable};
use bittensor_runtime_compiler::header::{self, Target, render};
use bittensor_runtime_compiler::model::Model;

/// Whether a type the test adds has a scale-info path.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Naming {
    /// It has one.
    Named,
    /// It has none.
    Pathless,
}

/// Opens `bytes` in `workspace`.
pub(crate) fn open<'bytes>(
    bytes: &'bytes [u8],
    workspace: &'bytes mut Vec<u8>,
) -> Metadata<'bytes> {
    workspace.resize(census::workspace_len(bytes).unwrap(), 0);
    Metadata::init(bytes, workspace).unwrap()
}

/// Returns the position of `part` inside `whole`.
pub(crate) fn offset_in(whole: &[u8], part: &[u8]) -> usize {
    let offset = part.as_ptr().addr().checked_sub(whole.as_ptr().addr()).unwrap();
    assert!(offset.checked_add(part.len()).unwrap() <= whole.len());
    offset
}

/// Returns `at` moved `len` bytes on.
pub(crate) fn after(at: usize, len: usize) -> usize {
    at.checked_add(len).unwrap()
}

/// Returns the type id `offset` past `count`.
pub(crate) fn added(count: u32, offset: u32) -> u32 {
    count.checked_add(offset).unwrap()
}

/// Returns `at` moved `len` bytes back.
pub(crate) fn before(at: usize, len: usize) -> usize {
    at.checked_sub(len).unwrap()
}

/// Writes `value` over the bytes of `bytes` from `at`.
pub(crate) fn write_at(bytes: &mut [u8], at: usize, value: &[u8]) {
    let target = &mut bytes[at..];
    assert!(value.len() <= target.len());
    // reason: `target` holds at least the bytes of `value`.
    for (slot, byte) in target.iter_mut().zip(value) {
        *slot = *byte;
    }
}

/// Returns the little-endian `u32` at `at` of `bytes`.
pub(crate) fn read_u32(bytes: &[u8], at: usize) -> u32 {
    let [first, second, third, fourth, ..] = bytes[at..] else { panic!("no u32 at {at}") };
    u32::from_le_bytes([first, second, third, fourth])
}

/// Returns the C header of `model`.
pub(crate) fn rendered(target: &Target<'_>) -> String {
    let mut output = String::new();
    render::header(&mut output, target).unwrap();
    output
}

/// Returns the C header of `model`.
pub(crate) fn header_of(model: &Model<'_>) -> String {
    rendered(&header::lower(model).unwrap())
}

/// Returns the type of `source` whose path is exactly `expected`.
pub(crate) fn type_by_path(source: &Metadata<'_>, expected: &[&[u8]]) -> TypeId {
    let count = source.type_count();
    for index in 0..count {
        let id = TypeId::new(index);
        let path: Vec<&[u8]> = source.path(id).unwrap().into_iter().map(Result::unwrap).collect();
        if path == expected {
            return id;
        }
    }
    panic!("no type has the path {expected:?}");
}

/// Returns the bytes of a SCALE compact length at the start of `bytes` and the length.
pub(crate) fn compact_length(bytes: &[u8]) -> (usize, usize) {
    let first = bytes[0];
    match first & 0b11 {
        0 => (1, usize::from(first >> 2_u32)),
        1 => (2, usize::from(u16::from_le_bytes([first, bytes[1]]) >> 2_u32)),
        _ => panic!("a runtime version length is shorter than 2^14"),
    }
}

/// Appends the SCALE compact encoding of `value`, below 2^30, to `output`.
pub(crate) fn push_compact(output: &mut Vec<u8>, value: u32) {
    match value {
        0..64 => output.push(u8::try_from(value << 2_u32).unwrap()),
        64..16_384 => {
            output.extend_from_slice(&u16::try_from((value << 2_u32) | 1).unwrap().to_le_bytes());
        }
        _ => output.extend_from_slice(&((value << 2_u32) | 2).to_le_bytes()),
    }
}

/// Returns the bytes and the value of the SCALE compact integer at the start of `bytes`.
pub(crate) fn read_compact(bytes: &[u8]) -> (usize, u32) {
    match bytes[0] & 0b11 {
        0 => (1, u32::from(bytes[0] >> 2_u32)),
        1 => (2, u32::from(u16::from_le_bytes([bytes[0], bytes[1]]) >> 2_u32)),
        2 => (4, read_u32(bytes, 0) >> 2_u32),
        _ => panic!("a registry count is below 2^30"),
    }
}

/// Appends `text` as a SCALE byte sequence to `output`.
pub(crate) fn push_text(output: &mut Vec<u8>, text: &[u8]) {
    push_compact(output, u32::try_from(text.len()).unwrap());
    output.extend_from_slice(text);
}

/// Returns where the type entries of `bytes` start and end, and how many there are.
pub(crate) fn registry(bytes: &[u8]) -> (usize, usize, u32) {
    let (prefix, count) = read_compact(&bytes[5..]);
    let first = after(5, prefix);
    let mut rest = &bytes[first..];
    for _ in 0..count {
        rest = portable::decode_portable_type(rest, count).unwrap().1;
    }
    (first, before(bytes.len(), rest.len()), count)
}
