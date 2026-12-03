//! The native operations shared by decoded fixed-item sequences.

/// The source of the shared native sequence module.
pub(crate) const SEQUENCE: &str = "
use scale::compact::CompactError;

/// Reasons an encoded sequence cannot open a cursor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError<E> {
    /// An item is invalid or truncated.
    Item(E),
    /// The compact count is invalid or truncated.
    Length(CompactError),
    /// Bytes follow the last item.
    UnexpectedTrailingBytes,
}

/// The unread, already validated encoding of a sequence.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sequence<'input> {
    /// The unread item encodings.
    remaining: &'input [u8],
    /// The number of unread items.
    count: usize,
}

impl<'input> Sequence<'input> {
    /// Opens the whole of `input` if it is a sequence of values read by `read`.
    pub(crate) fn decode<T, E, F: Fn(&'input [u8]) -> Result<(T, &'input [u8]), E>>(
        input: &'input [u8],
        fixed_length: Option<usize>,
        read: F,
    ) -> Result<Self, DecodeError<E>> {
        let (items, rest) = Self::read(input, fixed_length, read)?;
        if !rest.is_empty() {
            return Err(DecodeError::UnexpectedTrailingBytes);
        }
        Ok(items)
    }

    /// Borrows one sequence at the front of `input`, returning its suffix.
    pub(crate) fn read<T, E, F: Fn(&'input [u8]) -> Result<(T, &'input [u8]), E>>(
        input: &'input [u8],
        fixed_length: Option<usize>,
        read: F,
    ) -> Result<(Self, &'input [u8]), DecodeError<E>> {
        let (count, remaining) = match fixed_length {
            Some(length) => (length, input),
            None => scale::sequence::decode_length(input).map_err(DecodeError::Length)?,
        };
        let rest = skip_items(remaining, count, |bytes| {
            let (_, after) = read(bytes).map_err(DecodeError::Item)?;
            Ok(after)
        })?;
        let consumed = remaining.len().saturating_sub(rest.len());
        let Some((remaining, _)) = remaining.split_at_checked(consumed) else {
            return Err(DecodeError::UnexpectedTrailingBytes);
        };
        Ok((Self { remaining, count }, rest))
    }

    /// Advances over one item, if any remains.
    pub(crate) fn next_item<T, E, F: FnOnce(&'input [u8]) -> Result<(T, &'input [u8]), E>>(
        &mut self,
        read: F,
    ) -> Result<Option<T>, E> {
        let Some(count) = self.count.checked_sub(1) else { return Ok(None) };
        let (item, remaining) = read(self.remaining)?;
        self.count = count;
        self.remaining = remaining;
        Ok(Some(item))
    }
}
";

/// The loop shared by the readers of counted items.
pub(crate) const SKIP_ITEMS: &str = "
/// Reads exactly `count` items and returns their suffix.
pub(crate) fn skip_items<'input, E, F: Fn(&'input [u8]) -> Result<&'input [u8], E>>(
    input: &'input [u8],
    count: usize,
    read: F,
) -> Result<&'input [u8], E> {
    let mut rest = input;
    for _ in 0..count {
        rest = read(rest)?;
    }
    Ok(rest)
}
";
