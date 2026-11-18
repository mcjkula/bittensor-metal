//! Tables of test vectors in tab-separated text, and the values of their
//! cells.
//!
//! A table is a line of field names and then one line per vector, every line
//! ending in `\n` and its values separated by one tab. An integer is decimal,
//! with a `-` only in front of a negative one. Bytes are lowercase hex, and
//! an empty cell is no bytes. A cell of `-` holds no value. A list holds its
//! values separated by `,`, and an empty cell is the empty list. Reading a
//! table allocates nothing.

use core::error::Error;
use core::fmt;
use core::str::{Lines, Split};

/// Separates two cells of a line.
const CELL_SEPARATOR: char = '\t';

/// Separates two values of a list.
const ITEM_SEPARATOR: char = ',';

/// The text of a cell that holds no value.
const NULL: &str = "-";

/// The sign in front of a negative integer.
const MINUS: char = '-';

/// Hex digits that encode one byte.
const HEX_DIGITS_PER_BYTE: usize = 2;

/// Radix of a hex digit.
const HEX_RADIX: u32 = 16;

/// A table of test vectors: its text, whose first line names the fields.
#[derive(Debug, Clone, Copy)]
pub struct Table {
    /// The whole text of the table, header line first.
    text: &'static str,
}

impl Table {
    /// Takes the text of a table, as `include_str!` gives it.
    pub const fn from_text(text: &'static str) -> Self {
        Self { text }
    }

    /// Returns the header, the row whose cells name the fields.
    pub fn header(self) -> Row {
        let line = self.text.lines().next().unwrap_or("");
        Row { header: line, line }
    }

    /// Returns an iterator over the rows below the header.
    pub fn rows(self) -> Rows {
        let mut lines = self.text.lines();
        let header = lines.next().unwrap_or("");
        Rows { header, lines }
    }
}

/// Iterator over the rows of a [`Table`], returned by [`Table::rows`].
#[derive(Debug, Clone)]
pub struct Rows {
    /// The header line of the table.
    header: &'static str,
    /// Lines not yet returned.
    lines: Lines<'static>,
}

impl Iterator for Rows {
    type Item = Row;

    fn next(&mut self) -> Option<Row> {
        let line = self.lines.next()?;
        Some(Row { header: self.header, line })
    }
}

/// One line of a [`Table`].
#[derive(Debug, Clone, Copy)]
pub struct Row {
    /// The header line of the table.
    header: &'static str,
    /// The line of this row.
    line: &'static str,
}

impl Row {
    /// Returns the cell of `field`, or `None` when the table has no such
    /// field or the row ends before it.
    pub fn get(&self, field: &str) -> Option<Cell> {
        let mut cells = self.line.split(CELL_SEPARATOR);
        for name in self.header.split(CELL_SEPARATOR) {
            let text = cells.next()?;
            if name == field {
                return Some(Cell { text });
            }
        }
        None
    }

    /// Returns an iterator over the cells of the row.
    pub fn cells(&self) -> Cells {
        Cells { split: self.line.split(CELL_SEPARATOR) }
    }
}

/// Iterator over the cells of a [`Row`], returned by [`Row::cells`].
#[derive(Debug, Clone)]
pub struct Cells {
    /// The cells not yet returned.
    split: Split<'static, char>,
}

impl Iterator for Cells {
    type Item = Cell;

    fn next(&mut self) -> Option<Cell> {
        let text = self.split.next()?;
        Some(Cell { text })
    }
}

/// The text of one cell, or of one value of a list cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    /// The text between two separators.
    text: &'static str,
}

impl Cell {
    /// Takes the text of one value, as a list cell's value holds it after a further split.
    pub const fn from_text(text: &'static str) -> Self {
        Self { text }
    }

    /// Returns the text of the cell.
    pub const fn as_str(self) -> &'static str {
        self.text
    }

    /// Returns whether the cell holds no value.
    pub fn is_null(self) -> bool {
        self.text == NULL
    }

    /// Returns an iterator over the values of a list cell.
    pub fn items(self) -> Items {
        let rest = if self.text.is_empty() { None } else { Some(self.text) };
        Items { rest }
    }

    /// Returns the number of bytes that the hex text of the cell encodes, a
    /// trailing odd digit not counted.
    pub const fn byte_len(self) -> usize {
        let (pairs, _odd) = self.text.as_bytes().as_chunks::<HEX_DIGITS_PER_BYTE>();
        pairs.len()
    }

    /// Writes the bytes of the hex text of the cell to `output`, which must
    /// hold exactly that many bytes.
    ///
    /// `output` is written up to the first malformed pair.
    pub fn parse_bytes_into(self, output: &mut [u8]) -> Result<(), HexError> {
        let (pairs, odd) = self.text.as_bytes().as_chunks::<HEX_DIGITS_PER_BYTE>();
        if !odd.is_empty() {
            return Err(HexError::MissingDigit);
        }
        if pairs.len() != output.len() {
            return Err(HexError::LengthMismatch { expected: output.len(), found: pairs.len() });
        }
        let len = output.len();
        // reason: the guard above returns `LengthMismatch` unless `output` and `pairs` have one length.
        let bytes = output.iter_mut().zip(pairs);
        // reason: the range has `len` elements, the length of both sides of `bytes`.
        for (index, (byte, pair)) in (0..len).zip(bytes) {
            *byte = hex_byte(*pair).ok_or(HexError::MalformedByte { index })?;
        }
        Ok(())
    }

    /// Returns whether the hex text of the cell encodes exactly `bytes`.
    pub fn holds(self, bytes: &[u8]) -> bool {
        let (pairs, odd) = self.text.as_bytes().as_chunks::<HEX_DIGITS_PER_BYTE>();
        // reason: the lengths are compared before the pairs are.
        odd.is_empty()
            && pairs.len() == bytes.len()
            && pairs.iter().zip(bytes).all(|(pair, byte)| hex_byte(*pair) == Some(*byte))
    }

    /// Returns the `N` bytes of the hex text of the cell.
    pub fn parse_bytes<const N: usize>(self) -> Result<[u8; N], HexError> {
        let mut output = [0; N];
        self.parse_bytes_into(&mut output)?;
        Ok(output)
    }

    /// Returns the decimal integer of the cell, which has no sign.
    pub fn parse_unsigned(self) -> Result<u128, IntegerError> {
        magnitude(self.text)
    }

    /// Returns the decimal integer of the cell, which has a `-` in front
    /// when it is negative.
    pub fn parse_signed(self) -> Result<i128, IntegerError> {
        if let Some(digits) = self.text.strip_prefix(MINUS) {
            let value = magnitude(digits)?;
            return 0_i128.checked_sub_unsigned(value).ok_or(IntegerError::IntegerOverflow);
        }
        let value = magnitude(self.text)?;
        let Ok(signed) = i128::try_from(value) else { return Err(IntegerError::IntegerOverflow) };
        Ok(signed)
    }
}

/// Iterator over the values of a list [`Cell`], returned by [`Cell::items`].
#[derive(Debug, Clone)]
pub struct Items {
    /// The values not yet returned, separated by `,`; `None` after the last.
    rest: Option<&'static str>,
}

impl Iterator for Items {
    type Item = Cell;

    fn next(&mut self) -> Option<Cell> {
        let rest = self.rest?;
        let Some((text, after)) = rest.split_once(ITEM_SEPARATOR) else {
            self.rest = None;
            return Some(Cell { text: rest });
        };
        self.rest = Some(after);
        Some(Cell { text })
    }
}

/// Reasons the hex text of a cell is not the requested bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HexError {
    /// The text encodes another number of bytes than the output holds.
    LengthMismatch {
        /// Bytes the output holds.
        expected: usize,
        /// Bytes the text encodes.
        found: usize,
    },
    /// A pair of digits is not lowercase hex.
    MalformedByte {
        /// Position of the byte that the pair encodes, counted from zero.
        index: usize,
    },
    /// The text has an odd number of digits.
    MissingDigit,
}

impl fmt::Display for HexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::LengthMismatch { expected, found } => {
                write!(f, "hex text encodes {found} bytes where {expected} are required")
            }
            Self::MalformedByte { index } => {
                write!(f, "hex digits of byte {index} are not lowercase hex")
            }
            Self::MissingDigit => f.write_str("hex text has an odd number of digits"),
        }
    }
}

impl Error for HexError {}

/// Reasons the decimal text of a cell is not an integer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntegerError {
    /// The integer is outside the range of the result.
    IntegerOverflow,
    /// A character is not a decimal digit.
    InvalidDigit {
        /// Byte offset of the character among the digits, after any sign.
        offset: usize,
    },
    /// The cell holds no digit.
    MissingDigits,
}

impl fmt::Display for IntegerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::IntegerOverflow => f.write_str("integer is outside the range of the result"),
            Self::InvalidDigit { offset } => {
                write!(f, "character at offset {offset} is not a decimal digit")
            }
            Self::MissingDigits => f.write_str("cell holds no digit"),
        }
    }
}

impl Error for IntegerError {}

/// Returns the byte that a pair of lowercase hex digits encodes.
fn hex_byte(pair: [u8; HEX_DIGITS_PER_BYTE]) -> Option<u8> {
    if !pair.iter().all(|&digit| digit.is_ascii_digit() || matches!(digit, b'a'..=b'f')) {
        return None;
    }
    let digits = str::from_utf8(&pair).ok()?;
    u8::from_str_radix(digits, HEX_RADIX).ok()
}

/// Returns the decimal integer that `digits` spell.
fn magnitude(digits: &str) -> Result<u128, IntegerError> {
    if digits.is_empty() {
        return Err(IntegerError::MissingDigits);
    }
    if let Some(offset) = digits.bytes().position(|byte| !byte.is_ascii_digit()) {
        return Err(IntegerError::InvalidDigit { offset });
    }
    let Ok(value) = digits.parse::<u128>() else { return Err(IntegerError::IntegerOverflow) };
    Ok(value)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;
    use alloc::vec::Vec;

    use super::*;

    /// A table of three fields and three rows, one of them with a null cell.
    static SAMPLE: Table = Table::from_text("id\tbytes\tvalues\na\t00ff\t1,2,3\nb\t\t\nc\t-\t7\n");

    #[test]
    fn header_returns_the_names_of_the_fields() {
        let names: Vec<&str> = SAMPLE.header().cells().map(Cell::as_str).collect();
        assert_eq!(names, ["id", "bytes", "values"]);
    }

    #[test]
    fn rows_returns_every_line_below_the_header() {
        assert_eq!(SAMPLE.rows().count(), 3);
    }

    #[test]
    fn get_returns_the_cell_under_the_named_field() {
        let row = SAMPLE.rows().next().unwrap();
        assert_eq!(row.get("bytes").unwrap().as_str(), "00ff");
    }

    #[test]
    fn get_returns_none_for_a_field_the_table_lacks() {
        let row = SAMPLE.rows().next().unwrap();
        assert_eq!(row.get("missing"), None);
    }

    #[test]
    fn cells_returns_an_empty_last_cell() {
        let row = SAMPLE.rows().nth(1).unwrap();
        let cells: Vec<&str> = row.cells().map(Cell::as_str).collect();
        assert_eq!(cells, ["b", "", ""]);
    }

    #[test]
    fn is_null_holds_for_the_null_marker_only() {
        let row = SAMPLE.rows().nth(2).unwrap();
        assert!(row.get("bytes").unwrap().is_null());
        assert!(!row.get("values").unwrap().is_null());
    }

    #[test]
    fn items_returns_every_value_of_a_list() {
        let row = SAMPLE.rows().next().unwrap();
        let mut items = row.get("values").unwrap().items();
        assert_eq!(items.next().unwrap().as_str(), "1");
        assert_eq!(items.next().unwrap().as_str(), "2");
        assert_eq!(items.next().unwrap().as_str(), "3");
        assert_eq!(items.next(), None);
    }

    #[test]
    fn items_returns_nothing_for_an_empty_list() {
        let row = SAMPLE.rows().nth(1).unwrap();
        assert_eq!(row.get("values").unwrap().items().count(), 0);
    }

    #[test]
    fn byte_len_counts_the_pairs_of_digits() {
        assert_eq!(Cell { text: "00ff1" }.byte_len(), 2);
    }

    #[test]
    fn parse_bytes_returns_the_bytes_of_lowercase_hex() {
        assert_eq!(Cell { text: "00ff" }.parse_bytes::<2>(), Ok([0x00, 0xFF]));
    }

    #[test]
    fn parse_bytes_into_accepts_an_empty_cell_for_an_empty_output() {
        assert_eq!(Cell { text: "" }.parse_bytes_into(&mut []), Ok(()));
    }

    #[test]
    fn parse_bytes_rejects_another_length() {
        assert_eq!(
            Cell { text: "00ff" }.parse_bytes::<3>(),
            Err(HexError::LengthMismatch { expected: 3, found: 2 })
        );
    }

    #[test]
    fn parse_bytes_rejects_uppercase_hex() {
        assert_eq!(
            Cell { text: "00FF" }.parse_bytes::<2>(),
            Err(HexError::MalformedByte { index: 1 })
        );
    }

    #[test]
    fn parse_bytes_rejects_a_character_that_is_no_hex_digit() {
        assert_eq!(
            Cell { text: "0g" }.parse_bytes::<1>(),
            Err(HexError::MalformedByte { index: 0 })
        );
    }

    #[test]
    fn parse_bytes_rejects_an_odd_number_of_digits() {
        assert_eq!(Cell { text: "00f" }.parse_bytes::<1>(), Err(HexError::MissingDigit));
    }

    #[test]
    fn parse_unsigned_accepts_the_largest_u128() {
        let cell = Cell { text: "340282366920938463463374607431768211455" };
        assert_eq!(cell.parse_unsigned(), Ok(u128::MAX));
    }

    #[test]
    fn parse_unsigned_rejects_one_more_than_the_largest_u128() {
        let cell = Cell { text: "340282366920938463463374607431768211456" };
        assert_eq!(cell.parse_unsigned(), Err(IntegerError::IntegerOverflow));
    }

    #[test]
    fn parse_unsigned_rejects_a_sign() {
        assert_eq!(
            Cell { text: "+5" }.parse_unsigned(),
            Err(IntegerError::InvalidDigit { offset: 0 })
        );
    }

    #[test]
    fn parse_unsigned_rejects_an_empty_cell() {
        assert_eq!(Cell { text: "" }.parse_unsigned(), Err(IntegerError::MissingDigits));
    }

    #[test]
    fn parse_signed_accepts_the_smallest_i128() {
        let cell = Cell { text: "-170141183460469231731687303715884105728" };
        assert_eq!(cell.parse_signed(), Ok(i128::MIN));
    }

    #[test]
    fn parse_signed_rejects_one_less_than_the_smallest_i128() {
        let cell = Cell { text: "-170141183460469231731687303715884105729" };
        assert_eq!(cell.parse_signed(), Err(IntegerError::IntegerOverflow));
    }

    #[test]
    fn parse_signed_accepts_the_largest_i128() {
        let cell = Cell { text: "170141183460469231731687303715884105727" };
        assert_eq!(cell.parse_signed(), Ok(i128::MAX));
    }

    #[test]
    fn parse_signed_rejects_one_more_than_the_largest_i128() {
        let cell = Cell { text: "170141183460469231731687303715884105728" };
        assert_eq!(cell.parse_signed(), Err(IntegerError::IntegerOverflow));
    }

    #[test]
    fn parse_signed_counts_the_offset_of_a_bad_digit_from_after_the_sign() {
        assert_eq!(
            Cell { text: "-1x" }.parse_signed(),
            Err(IntegerError::InvalidDigit { offset: 1 })
        );
    }

    #[test]
    fn parse_unsigned_rejects_a_plus_sign() {
        assert_eq!(
            Cell { text: "+1" }.parse_unsigned(),
            Err(IntegerError::InvalidDigit { offset: 0 })
        );
    }

    #[test]
    fn parse_bytes_rejects_a_plus_sign() {
        assert_eq!(
            Cell { text: "+f" }.parse_bytes::<1>(),
            Err(HexError::MalformedByte { index: 0 })
        );
    }

    #[test]
    fn parse_signed_rejects_a_sign_without_digits() {
        assert_eq!(Cell { text: "-" }.parse_signed(), Err(IntegerError::MissingDigits));
    }

    #[test]
    fn fmt_names_the_byte_of_a_malformed_pair() {
        let message = format!("{}", HexError::MalformedByte { index: 4 });
        assert_eq!(message, "hex digits of byte 4 are not lowercase hex");
    }
}
