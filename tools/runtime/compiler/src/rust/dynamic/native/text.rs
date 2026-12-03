//! The source of the `input` module of the interface package.

/// The source of the `input` module of the interface package.
pub(crate) const INTERFACE_INPUT: &str = "use core::fmt;

use scale::primitive::{self, Primitive};

const _: Option<&dyn Encode> = None;
const _: Option<&dyn Items<u8>> = None;
const _: Option<&dyn Lend> = None;

/// Reasons an encoder of dynamic size writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// A buffer the input lends is not admitted: a null pointer with a length, a sequence that
    /// is not aligned for its items, or one that ends past the last address.
    InvalidArgument,
    /// The input holds a value its type does not have.
    InvalidValue,
    /// A length, or the sum of the lengths, does not fit its integer.
    LengthOverflow,
    /// The value nests deeper than the metadata allows.
    NestingTooDeep,
    /// The output holds fewer bytes than the encoding.
    OutputTooSmall,
    /// A buffer the input lends overlaps a length destination, or bytes the encoder writes.
    OverlappingRanges,
}

/// The buffers one encoding reads, recorded where the caller may lend them inside its output.
pub trait Lend: fmt::Debug {
    /// Records that the encoding reads the `len` bytes at `start`.
    fn borrow(&mut self, start: *const u8, len: usize) -> Result<(), EncodeError>;
}

/// The lending of an encoding whose output no input shares, as a Rust caller's exclusive output
/// guarantees.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Exclusive;

impl Lend for Exclusive {
    fn borrow(&mut self, _start: *const u8, _len: usize) -> Result<(), EncodeError> {
        Ok(())
    }
}

/// A sequence whose items an encoder reads one at a time.
pub trait Items<T>: fmt::Debug {
    /// Returns the number of items.
    fn count(&self) -> usize;

    /// Returns the item at `index`, which is below the count, and records in `lent` the
    /// buffers it lends.
    fn item(&self, index: usize, lent: &mut dyn Lend) -> Result<T, EncodeError>;
}

impl<T: Copy + fmt::Debug> Items<T> for &[T] {
    fn count(&self) -> usize {
        self.len()
    }

    fn item(&self, index: usize, _lent: &mut dyn Lend) -> Result<T, EncodeError> {
        self.get(index).copied().ok_or(EncodeError::InvalidArgument)
    }
}

/// A value an encoder measures, then writes.
pub trait Encode: fmt::Debug {
    /// Returns the bytes of the encoding, and records in `lent` the buffers the value lends.
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError>;

    /// Writes the encoding to the front of `output`, which [`Self::encoded_len`] sized, and
    /// returns the rest of `output`.
    fn write<'output>(&self, output: &'output mut [u8])
    -> Result<&'output mut [u8], EncodeError>;
}

/// Writes the encoding of `value` to the front of `output`, and returns its length.
pub fn encode_into(value: &dyn Encode, output: &mut [u8]) -> Result<usize, EncodeError> {
    let required = value.encoded_len(&mut Exclusive)?;
    let target = output.get_mut(..required).ok_or(EncodeError::OutputTooSmall)?;
    let _: &mut [u8] = value.write(target)?;
    Ok(required)
}

/// Returns `size` and `more` together.
pub const fn add(size: usize, more: usize) -> Result<usize, EncodeError> {
    match size.checked_add(more) {
        Some(sum) => Ok(sum),
        None => Err(EncodeError::LengthOverflow),
    }
}

/// Returns the `bool` that `byte` holds.
pub const fn check_bool(byte: u8) -> Result<bool, EncodeError> {
    match primitive::bool_from_byte(byte) {
        Some(value) => Ok(value),
        None => Err(EncodeError::InvalidValue),
    }
}

/// Returns the `char` that `code` holds.
pub const fn check_char(code: u32) -> Result<char, EncodeError> {
    match char::from_u32(code) {
        Some(value) => Ok(value),
        None => Err(EncodeError::InvalidValue),
    }
}

/// Returns the UTF-8 text that `bytes` holds.
pub fn check_utf8(bytes: &[u8]) -> Result<&str, EncodeError> {
    core::str::from_utf8(bytes).map_err(|_failure| EncodeError::InvalidValue)
}

/// Returns the bytes of an array of `len` items of `bytes` bytes each.
pub const fn array_len(len: usize, bytes: usize) -> Result<usize, EncodeError> {
    match len.checked_mul(bytes) {
        Some(product) => Ok(product),
        None => Err(EncodeError::LengthOverflow),
    }
}

/// Returns the bytes of the length prefix of a sequence of `count` items.
pub fn prefix_len(count: usize) -> Result<usize, EncodeError> {
    let count = u32::try_from(count).map_err(|_overflow| EncodeError::LengthOverflow)?;
    Ok(scale::compact::byte_len(u128::from(count)))
}

/// Returns the bytes of a sequence of `count` items of `bytes` bytes each, its prefix included.
pub fn elements_len(count: usize, bytes: usize) -> Result<usize, EncodeError> {
    let items = count.checked_mul(bytes).ok_or(EncodeError::LengthOverflow)?;
    add(prefix_len(count)?, items)
}

/// Writes the length prefix of a sequence of `count` items to the front of `output`, and
/// returns the rest.
pub fn write_prefix(count: usize, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
    let count = u32::try_from(count).map_err(|_overflow| EncodeError::LengthOverflow)?;
    write_compact(u128::from(count), output)
}

/// Writes `bytes` to the front of `output`, and returns the rest.
pub fn write_bytes<'output>(
    bytes: &[u8],
    output: &'output mut [u8],
) -> Result<&'output mut [u8], EncodeError> {
    let (head, tail) =
        output.split_at_mut_checked(bytes.len()).ok_or(EncodeError::OutputTooSmall)?;
    // reason: `head` holds as many bytes as `bytes`.
    for (slot, byte) in head.iter_mut().zip(bytes) {
        *slot = *byte;
    }
    Ok(tail)
}

/// Writes the primitive `value` to the front of `output`, and returns the rest.
pub fn write_scalar<T: Primitive>(value: T, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
    let written = primitive::encode_into(value, output).map_err(short)?;
    output.get_mut(written..).ok_or(EncodeError::OutputTooSmall)
}

/// Returns the bytes of the compact of `value`.
#[must_use]
pub const fn compact_len(value: u128) -> usize {
    scale::compact::byte_len(value)
}

/// Writes the compact of `value` to the front of `output`, and returns the rest.
pub fn write_compact(value: u128, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
    let written = scale::compact::encode_into(value, output).map_err(short)?;
    output.get_mut(written..).ok_or(EncodeError::OutputTooSmall)
}

/// Maps the failure of a fixed encoder of the `scale` crate to the failure of the encoding.
#[must_use]
pub const fn short(failure: scale::output::EncodeError) -> EncodeError {
    match failure {
        scale::output::EncodeError::OutputTooSmall => EncodeError::OutputTooSmall,
    }
}
";
