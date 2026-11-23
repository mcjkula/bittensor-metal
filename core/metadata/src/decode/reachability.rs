//! Which types a zero-sized type holds and reaches, and which types an extrinsic reaches.

use crate::cast;
use crate::decode::resolve::TypeTables;
use crate::decode::table::{self, SizeClass, TypeSummary};
use crate::decode::{self, QueryError, analysis};
use crate::depth::Depth;
use crate::registry::TypeId;

/// Bits of a zero-reachability bit-set byte.
const BITS_PER_BYTE: usize = 8;

/// The zero-reachability rows and the dense extrinsic type ranks of a decoded metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Reachability<'metadata> {
    /// One row per zero-size candidate: its static depth, then two bit sets over the types.
    zero_rows: &'metadata [u8],
    /// Each type's rank among the types an extrinsic reaches.
    dense: &'metadata [[u8; table::WORD_BYTES]],
}

impl<'metadata> Reachability<'metadata> {
    /// Returns the reachability of the rows `zero_rows` and the ranks `dense`.
    pub(crate) const fn new(
        zero_rows: &'metadata [u8],
        dense: &'metadata [[u8; table::WORD_BYTES]],
    ) -> Self {
        Self { zero_rows, dense }
    }

    /// Returns whether the value of the zero-sized `source` holds a value of `target`, or `None`
    /// when `source` owns no row.
    pub(crate) fn zero_contains(
        &self,
        types: &TypeTables<'_>,
        source: TypeId,
        target: TypeId,
    ) -> Result<Option<bool>, QueryError> {
        let Some(row) = self.zero_row(types, source)? else { return Ok(None) };
        let Some(bits) = row.get(1..) else { return Err(QueryError::Malformed) };
        Ok(Some(bit_set(types, bits, target)?))
    }

    /// Returns whether the zero-sized `source` reaches `target`, or `None` when `source` owns no
    /// row or nests deeper than `depth`.
    pub(crate) fn static_contains(
        &self,
        types: &TypeTables<'_>,
        source: TypeId,
        target: TypeId,
        depth: Depth,
    ) -> Result<Option<bool>, QueryError> {
        let Some(bits) = self.static_contains_bits(types, source, depth)? else { return Ok(None) };
        Ok(Some(bit_set(types, bits, target)?))
    }

    /// Returns the zero-contains bit set bytes of `source`, or `None` when `source` owns no row.
    pub(crate) fn zero_contains_bits(
        &self,
        types: &TypeTables<'_>,
        source: TypeId,
    ) -> Result<Option<&'metadata [u8]>, QueryError> {
        let Some(row) = self.zero_row(types, source)? else { return Ok(None) };
        let width = cast::widen_u32_to_usize(types.type_count).div_ceil(BITS_PER_BYTE);
        let Some(end) = 1_usize.checked_add(width) else { return Err(QueryError::Malformed) };
        let Some(bits) = row.get(1..end) else { return Err(QueryError::Malformed) };
        Ok(Some(bits))
    }

    /// Returns the static-contains bit set bytes of `source` at `depth`, or `None` when `source`
    /// owns no row or nests deeper than `depth`.
    pub(crate) fn static_contains_bits(
        &self,
        types: &TypeTables<'_>,
        source: TypeId,
        depth: Depth,
    ) -> Result<Option<&'metadata [u8]>, QueryError> {
        let Some(row) = self.zero_row(types, source)? else { return Ok(None) };
        let Some((&static_depth, sets)) = row.split_first() else {
            return Err(QueryError::Malformed);
        };
        if depth.require(static_depth).is_err() {
            return Ok(None);
        }
        let width = cast::widen_u32_to_usize(types.type_count).div_ceil(BITS_PER_BYTE);
        let Some(bits) = sets.get(width..) else { return Err(QueryError::Malformed) };
        Ok(Some(bits))
    }

    /// Returns the rank of `id` among the types an extrinsic reaches, or `None` when it reaches
    /// no value of `id`.
    pub(crate) fn extrinsic_type_dense(
        &self,
        types: &TypeTables<'_>,
        id: TypeId,
    ) -> Result<Option<u32>, QueryError> {
        let index = types.index(id)?;
        if !accessible(types, index) {
            return Ok(None);
        }
        let Some(&rank) = self.dense.get(index) else { return Err(QueryError::Malformed) };
        Ok(Some(u32::from_le_bytes(rank)))
    }

    /// Returns the row of `source`, or `None` when it owns none.
    fn zero_row(
        &self,
        types: &TypeTables<'_>,
        source: TypeId,
    ) -> Result<Option<&'metadata [u8]>, QueryError> {
        let summary: TypeSummary =
            types.summary(types.index(source)?).map_err(decode::unreadable)?;
        if summary.fixed_state != SizeClass::ZeroIndexed {
            return Ok(None);
        }
        let stride = analysis::zero_row_bytes(types.type_count);
        let Some(start) = summary.data2.checked_mul(stride) else {
            return Err(QueryError::Malformed);
        };
        let Some(end) = start.checked_add(stride) else { return Err(QueryError::Malformed) };
        let Some(row) = self.zero_rows.get(start..end) else { return Err(QueryError::Malformed) };
        Ok(Some(row))
    }
}

/// Returns whether an extrinsic reaches the type at `index`.
pub(crate) fn accessible(types: &TypeTables<'_>, index: usize) -> bool {
    types.summary(index).is_ok_and(|summary| summary.accessible != 0)
}

/// Returns whether the bit of `target` is set in `bits`; a target past the registry is not.
fn bit_set(types: &TypeTables<'_>, bits: &[u8], target: TypeId) -> Result<bool, QueryError> {
    if target.get() >= types.type_count {
        return Ok(false);
    }
    let index = target.index();
    let Some(&byte) = bits.get(index / BITS_PER_BYTE) else {
        return Err(QueryError::Malformed);
    };
    let Ok(shift) = u32::try_from(index % BITS_PER_BYTE) else {
        return Err(QueryError::Malformed);
    };
    Ok(byte.checked_shr(shift).unwrap_or(0) & 1 != 0)
}
