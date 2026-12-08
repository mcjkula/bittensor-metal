//! Helpers for reading benchmark inputs from the workspace `vectors` tables.

use vectors::table::{Cell, Row, Table};

use crate::error::BenchError;

/// Finds the first row of `table` whose `id` column equals `id`.
pub(crate) fn row_by_id(table: Table, id: &str) -> Result<Row, BenchError> {
    for row in table.rows() {
        if let Some(cell) = row.get("id")
            && cell.as_str() == id
        {
            return Ok(row);
        }
    }
    Err(BenchError::InvalidFixture)
}

/// Returns the first data row of `table`.
pub(crate) fn first_row(table: Table) -> Result<Row, BenchError> {
    table.rows().next().ok_or(BenchError::InvalidFixture)
}

/// Reads the named column from `row`.
pub(crate) fn cell(row: &Row, field: &str) -> Result<Cell, BenchError> {
    row.get(field).ok_or(BenchError::InvalidFixture)
}

/// Decodes a hex cell into a newly allocated byte vector.
pub(crate) fn parse_vec(source: Cell) -> Result<Vec<u8>, BenchError> {
    let mut bytes = vec![0_u8; source.byte_len()];
    source.parse_bytes_into(&mut bytes).map_err(|_malformed| BenchError::InvalidFixture)?;
    Ok(bytes)
}

/// Decodes a hex cell into a fixed-size byte array.
pub(crate) fn parse_array<const N: usize>(source: Cell) -> Result<[u8; N], BenchError> {
    source.parse_bytes::<N>().map_err(|_malformed| BenchError::InvalidFixture)
}

/// Parses an unsigned decimal integer cell into `u64`.
pub(crate) fn parse_u64(source: Cell) -> Result<u64, BenchError> {
    let value = source.parse_unsigned().map_err(|_malformed| BenchError::InvalidFixture)?;
    u64::try_from(value).map_err(|_overflow| BenchError::InvalidFixture)
}

/// Decodes a comma-separated list of hex byte strings into a vector of byte vectors.
pub(crate) fn parse_hex_list(source: Cell) -> Result<Vec<Vec<u8>>, BenchError> {
    let mut items = Vec::new();
    for item in source.items() {
        items.push(parse_vec(item)?);
    }
    Ok(items)
}
