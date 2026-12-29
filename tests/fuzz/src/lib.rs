//! What the fuzz targets share: the reader that splits one fuzz input into the parts a target
//! needs, the pinned metadata, and the bytes of a vector cell.
//!
//! A slice is read as a little-endian `u32` length followed by that many bytes, and a value as
//! eight little-endian bytes. A part past the end of the input is empty or zero.

use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use vectors::table::{Row, Table};

/// Reads the parts of one fuzz input in order.
#[derive(Debug)]
pub struct Input<'bytes> {
    /// The bytes not yet read.
    rest: &'bytes [u8],
}

impl<'bytes> Input<'bytes> {
    /// A reader over `bytes`.
    pub const fn new(bytes: &'bytes [u8]) -> Self {
        Self { rest: bytes }
    }

    /// Reads a slice of at most `limit` bytes: its declared length, cut to `limit` and to the
    /// bytes left.
    pub fn slice(&mut self, limit: usize) -> &'bytes [u8] {
        let declared = self.take::<4>().map_or(0, u32::from_le_bytes);
        let length = usize::try_from(declared).unwrap_or(usize::MAX).min(limit).min(self.rest.len());
        let (slice, rest) = self.rest.split_at(length);
        self.rest = rest;
        slice
    }

    /// Reads a `u64`.
    pub fn value(&mut self) -> u64 {
        self.take::<8>().map_or(0, u64::from_le_bytes)
    }

    /// Reads a value in `low..=high`: the value itself when it lies there, else its remainder
    /// past `low`.
    pub fn value_in(&mut self, low: u64, high: u64) -> u64 {
        let value = self.value();
        if (low..=high).contains(&value) {
            return value;
        }
        match (high - low).checked_add(1) {
            Some(span) => low + value % span,
            None => value,
        }
    }

    /// Reads `N` bytes, zero past the end of the input.
    pub fn array<const N: usize>(&mut self) -> [u8; N] {
        let mut bytes = [0_u8; N];
        let length = N.min(self.rest.len());
        let (head, rest) = self.rest.split_at(length);
        bytes[..length].copy_from_slice(head);
        self.rest = rest;
        bytes
    }

    /// Returns the bytes not yet read.
    pub const fn rest(&self) -> &'bytes [u8] {
        self.rest
    }

    /// Reads `N` whole bytes, or none when fewer are left, which are then all read.
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let Some((head, rest)) = self.rest.split_first_chunk::<N>() else {
            self.rest = &[];
            return None;
        };
        self.rest = rest;
        Some(*head)
    }
}

/// The pinned Subtensor metadata, opened in a workspace that lives as long as the process.
pub fn pinned_metadata() -> &'static Metadata<'static> {
    static OPENED: std::sync::OnceLock<Metadata<'static>> = std::sync::OnceLock::new();
    OPENED.get_or_init(|| {
        let bytes = subtensor_metadata::METADATA;
        let size = census::workspace_len(bytes).expect("the pinned metadata has a workspace size");
        let workspace = Vec::leak(vec![0_u8; size]);
        Metadata::init(bytes, workspace).expect("the pinned metadata opens")
    })
}

/// The row of `table` whose first cell is `id`, or its first row when `id` is `None`.
pub fn row(table: Table, id: Option<&str>) -> Row {
    table
        .rows()
        .find(|row| id.is_none_or(|id| row.cells().next().is_some_and(|cell| cell.as_str() == id)))
        .expect("the vector table holds the row")
}

/// The bytes of the hex cell `field` of `row`.
pub fn bytes(row: &Row, field: &str) -> Vec<u8> {
    let cell = row.get(field).expect("the vector row holds the field");
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).expect("the vector cell is hex");
    output
}

/// The `N` bytes of the hex cell `field` of `row`.
pub fn array<const N: usize>(row: &Row, field: &str) -> [u8; N] {
    bytes(row, field).try_into().expect("the vector cell holds N bytes")
}
