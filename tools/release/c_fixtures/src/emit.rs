//! The two texts of the fixtures, `c_fixtures.h` and `c_fixtures.c`, and the byte arrays and
//! slice tables written into them.

use core::fmt::{self, Write as _};

use vectors::table::{Cell, Row};

use crate::error::FixtureError;

/// Bytes of an initializer on one line.
const BYTES_PER_LINE: usize = 16;

/// The header and the source being written.
#[derive(Debug)]
pub(crate) struct Emitter {
    /// Reusable buffer for decoded hex bytes.
    bytes_scratch: Vec<u8>,
    /// The text of `c_fixtures.h`.
    header: String,
    /// Reusable buffer for formatted C symbol names.
    name_scratch: String,
    /// The text of `c_fixtures.c`.
    source: String,
}

impl Emitter {
    /// Two empty texts with empty scratch buffers.
    pub(crate) const EMPTY: Self = Self {
        bytes_scratch: Vec::new(),
        header: String::new(),
        name_scratch: String::new(),
        source: String::new(),
    };

    /// Appends `text` to the header.
    pub(crate) fn header_text(&mut self, text: &str) {
        self.header.push_str(text);
    }

    /// Appends `text` to the source.
    pub(crate) fn source_text(&mut self, text: &str) {
        self.source.push_str(text);
    }

    /// Appends the formatted `text` to the header.
    pub(crate) fn header(&mut self, text: fmt::Arguments<'_>) -> Result<(), FixtureError> {
        self.header.write_fmt(text).map_err(FixtureError::Format)
    }

    /// Appends the formatted `text` to the source.
    pub(crate) fn source(&mut self, text: fmt::Arguments<'_>) -> Result<(), FixtureError> {
        self.source.write_fmt(text).map_err(FixtureError::Format)
    }

    /// Declares the byte array `name` and defines it as `value`.
    pub(crate) fn bytes(&mut self, name: &str, value: &[u8]) -> Result<(), FixtureError> {
        if value.is_empty() {
            return Err(FixtureError::Empty);
        }
        let len = value.len();
        self.header(format_args!("extern const uint8_t {name}[{len}];\n"))?;
        self.source(format_args!("const uint8_t {name}[{len}] = "))?;
        self.initializer(value)?;
        self.source.push_str(";\n");
        Ok(())
    }

    /// Declares the byte array whose name is formatted by `name` and defines it as `value`.
    pub(crate) fn bytes_fmt(
        &mut self,
        name: fmt::Arguments<'_>,
        value: &[u8],
    ) -> Result<(), FixtureError> {
        if value.is_empty() {
            return Err(FixtureError::Empty);
        }
        self.name_scratch.clear();
        self.name_scratch.write_fmt(name).map_err(FixtureError::Format)?;
        let len = value.len();
        writeln!(self.header, "extern const uint8_t {}[{len}];", self.name_scratch)
            .map_err(FixtureError::Format)?;
        write!(self.source, "const uint8_t {}[{len}] = ", self.name_scratch)
            .map_err(FixtureError::Format)?;
        self.initializer(value)?;
        self.source.push_str(";\n");
        Ok(())
    }

    /// Declares the byte array `name` and defines it as the bytes of the hex `cell`.
    pub(crate) fn hex(&mut self, name: &str, cell: Cell) -> Result<(), FixtureError> {
        decode_into(cell, &mut self.bytes_scratch)?;
        if self.bytes_scratch.is_empty() {
            return Err(FixtureError::Empty);
        }
        let len = self.bytes_scratch.len();
        writeln!(self.header, "extern const uint8_t {name}[{len}];")
            .map_err(FixtureError::Format)?;
        write!(self.source, "const uint8_t {name}[{len}] = ").map_err(FixtureError::Format)?;
        write_initializer(&mut self.source, &self.bytes_scratch)?;
        self.source.push_str(";\n");
        Ok(())
    }

    /// Declares the byte array whose name is formatted by `name` and defines it as the bytes of
    /// the hex `cell`.
    pub(crate) fn hex_fmt(
        &mut self,
        name: fmt::Arguments<'_>,
        cell: Cell,
    ) -> Result<(), FixtureError> {
        decode_into(cell, &mut self.bytes_scratch)?;
        if self.bytes_scratch.is_empty() {
            return Err(FixtureError::Empty);
        }
        self.name_scratch.clear();
        self.name_scratch.write_fmt(name).map_err(FixtureError::Format)?;
        let len = self.bytes_scratch.len();
        writeln!(self.header, "extern const uint8_t {}[{len}];", self.name_scratch)
            .map_err(FixtureError::Format)?;
        write!(self.source, "const uint8_t {}[{len}] = ", self.name_scratch)
            .map_err(FixtureError::Format)?;
        write_initializer(&mut self.source, &self.bytes_scratch)?;
        self.source.push_str(";\n");
        Ok(())
    }

    /// Declares the byte array `name` as the hex cell `field` of `row`.
    pub(crate) fn field(
        &mut self,
        name: &str,
        row: &Row,
        field: &'static str,
    ) -> Result<(), FixtureError> {
        self.hex(name, cell(row, field)?)
    }

    /// Declares the byte array whose name is formatted by `name` as the hex cell `field` of `row`.
    pub(crate) fn field_fmt(
        &mut self,
        name: fmt::Arguments<'_>,
        row: &Row,
        field: &'static str,
    ) -> Result<(), FixtureError> {
        self.hex_fmt(name, cell(row, field)?)
    }

    /// Writes the braced initializer of `value`, sixteen bytes to a line.
    pub(crate) fn initializer(&mut self, value: &[u8]) -> Result<(), FixtureError> {
        write_initializer(&mut self.source, value)
    }

    /// Declares one byte array per hex value of the list `cell`, `name_0` onward, and the slice
    /// table `name` over them.
    pub(crate) fn slices(&mut self, name: &str, cell: Cell) -> Result<(), FixtureError> {
        let mut count: usize = 0;
        for (index, item) in cell.items().enumerate() {
            self.hex_fmt(format_args!("{name}_{index}"), item)?;
            count = index.checked_add(1).ok_or(FixtureError::Overflow)?;
        }
        self.header(format_args!("extern const BittensorMetalSlice {name}[{count}];\n"))?;
        self.source(format_args!("const BittensorMetalSlice {name}[{count}] = {{\n"))?;
        for index in 0..count {
            self.source(format_args!("{{{name}_{index}, sizeof({name}_{index})}},\n"))?;
        }
        self.source.push_str("};\n");
        Ok(())
    }

    /// Returns the header and the source.
    pub(crate) fn into_texts(self) -> (String, String) {
        (self.header, self.source)
    }
}

/// Writes the braced initializer of `value` into `source`, sixteen bytes to a line.
fn write_initializer(source: &mut String, value: &[u8]) -> Result<(), FixtureError> {
    source.push('{');
    for (index, byte) in value.iter().enumerate() {
        if index.checked_rem(BYTES_PER_LINE) == Some(0) {
            source.push('\n');
        }
        write!(source, "0x{byte:02x},").map_err(FixtureError::Format)?;
    }
    source.push_str("\n}");
    Ok(())
}

/// Returns the cell `field` of `row`.
pub(crate) fn cell(row: &Row, field: &'static str) -> Result<Cell, FixtureError> {
    row.get(field).ok_or(FixtureError::MissingField(field))
}

/// Decodes the bytes of the hex `cell` into `output`, reusing its allocation.
pub(crate) fn decode_into(cell: Cell, output: &mut Vec<u8>) -> Result<(), FixtureError> {
    output.clear();
    output.resize(cell.byte_len(), 0_u8);
    cell.parse_bytes_into(output).map_err(FixtureError::Hex)
}

/// Returns the bytes of the hex `cell`.
pub(crate) fn decode(cell: Cell) -> Result<Vec<u8>, FixtureError> {
    let mut output = Vec::new();
    decode_into(cell, &mut output)?;
    Ok(output)
}

/// Returns the unsigned integer of the cell `field` of `row`.
pub(crate) fn unsigned<T: TryFrom<u128>>(
    row: &Row,
    field: &'static str,
) -> Result<T, FixtureError> {
    let value = cell(row, field)?.parse_unsigned().map_err(FixtureError::Integer)?;
    let Ok(converted) = T::try_from(value) else { return Err(FixtureError::Overflow) };
    Ok(converted)
}

/// Returns the first row of `rows`, or the row whose `id` is `id`.
pub(crate) fn row<I: Iterator<Item = Row>>(
    mut rows: I,
    id: Option<&str>,
) -> Result<Row, FixtureError> {
    let found = match id {
        None => rows.next(),
        Some(wanted) => rows.find(|row| row.get("id").map(Cell::as_str) == Some(wanted)),
    };
    found.ok_or(FixtureError::MissingRow)
}

#[cfg(test)]
mod tests {
    use allocators::{AllocationCounts, CountingSystem};

    use super::*;

    #[test]
    fn appending_an_initializer_uses_the_texts_spare_capacity() {
        let mut emitter = Emitter::EMPTY;
        emitter.initializer(&[0x12, 0x34]).unwrap();
        let length = emitter.source.len();
        emitter.source.reserve(length);
        let before = CountingSystem::counts();
        emitter.initializer(&[0x56, 0x78]).unwrap();
        let after = CountingSystem::counts();
        assert_eq!(emitter.source, "{\n0x12,0x34,\n}{\n0x56,0x78,\n}");
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn emitting_hex_and_slices_reuses_warmed_buffers_without_allocating() {
        let table = vectors::table::Table::from_text("id\thex\tlist\n0\t01020304\t0a0b,0c0d\n");
        let row = table.rows().next().unwrap();
        let hex_cell = cell(&row, "hex").unwrap();
        let list_cell = cell(&row, "list").unwrap();
        let mut emitter = Emitter::EMPTY;
        emitter.hex_fmt(format_args!("item_{}", 0_usize), hex_cell).unwrap();
        emitter.slices("nodes", list_cell).unwrap();
        emitter.header.clear();
        emitter.source.clear();
        let before = CountingSystem::counts();
        emitter.hex_fmt(format_args!("item_{}", 1_usize), hex_cell).unwrap();
        emitter.slices("nodes", list_cell).unwrap();
        let after = CountingSystem::counts();
        assert!(emitter.header.contains("extern const uint8_t item_1[4];"));
        assert!(emitter.header.contains("extern const BittensorMetalSlice nodes[2];"));
        assert_eq!(after.since(before), AllocationCounts::ZERO);
    }

    #[test]
    fn an_initializer_breaks_the_line_before_every_sixteenth_byte() {
        let mut emitter = Emitter::EMPTY;
        let value: Vec<u8> = (0..17).collect();
        emitter.bytes("seventeen", &value).unwrap();
        assert_eq!(emitter.header, "extern const uint8_t seventeen[17];\n");
        assert_eq!(
            emitter.source,
            "const uint8_t seventeen[17] = {\n0x00,0x01,0x02,0x03,0x04,0x05,0x06,0x07,0x08,0x09,\
             0x0a,0x0b,0x0c,0x0d,0x0e,0x0f,\n0x10,\n};\n"
        );
    }

    #[test]
    fn an_empty_array_is_refused_because_c_has_no_array_of_zero_bytes() {
        let mut emitter = Emitter::EMPTY;
        assert_eq!(emitter.bytes("empty", &[]), Err(FixtureError::Empty));
        assert_eq!(emitter.header, "");
    }
}
