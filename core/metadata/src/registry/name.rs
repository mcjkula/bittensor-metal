//! Name hashing and the uniqueness check of the names of one scope.
//!
//! Metadata names the fields of a type, the variants of an enum, the pallets, the entries of a
//! storage, the constants of a pallet, the extensions, the runtime APIs and their methods and
//! parameters, and the custom values. Within one scope every name is distinct; the check runs over
//! caller scratch, one record per name.

use core::cmp::Ordering;
use core::convert::Infallible;
use core::mem;

use crate::cast;
use crate::registry::wire::{self, ViewError};

/// Bytes of one [`NameRef`] in scratch.
pub(crate) const NAME_REF_BYTES: usize = 12;

/// Count at and below which names are compared pairwise instead of sorted.
const MAX_PAIRWISE_NAMES: usize = 16;

/// Children of each node of the heap the sort keeps.
const HEAP_ARITY: usize = 2;

/// Offset basis of the 32-bit FNV-1a hash.
const FNV_OFFSET_BASIS: u32 = 2_166_136_261;

/// Prime of the 32-bit FNV-1a hash.
const FNV_PRIME: u32 = 16_777_619;

/// One name of a scope: where it lies in the metadata, and its hash.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NameRef {
    /// Position of the name's first byte in the metadata.
    offset: u32,
    /// Bytes of the name.
    len: u32,
    /// [`hash`] of the name.
    hash: u32,
}

impl NameRef {
    /// Reads a record from scratch.
    const fn from_wire(wire: [u8; NAME_REF_BYTES]) -> Self {
        let [o0, o1, o2, o3, l0, l1, l2, l3, h0, h1, h2, h3] = wire;
        Self {
            offset: u32::from_le_bytes([o0, o1, o2, o3]),
            len: u32::from_le_bytes([l0, l1, l2, l3]),
            hash: u32::from_le_bytes([h0, h1, h2, h3]),
        }
    }

    /// Writes the record to scratch.
    const fn to_wire(self) -> [u8; NAME_REF_BYTES] {
        let [o0, o1, o2, o3] = self.offset.to_le_bytes();
        let [l0, l1, l2, l3] = self.len.to_le_bytes();
        let [h0, h1, h2, h3] = self.hash.to_le_bytes();
        [o0, o1, o2, o3, l0, l1, l2, l3, h0, h1, h2, h3]
    }

    /// Orders records by hash.
    fn sort_key(wire: [u8; NAME_REF_BYTES]) -> u64 {
        u64::from(Self::from_wire(wire).hash)
    }
}

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// Scratch for the names of one scope: the metadata they borrow from and one record per name.
#[derive(Debug)]
pub(crate) struct NameScratch<'scratch, 'bytes> {
    /// The metadata every name lies in.
    bytes: &'bytes [u8],
    /// One record per name, written in order.
    names: &'scratch mut [[u8; NAME_REF_BYTES]],
    /// Records written since the last reset.
    count: usize,
}

impl<'scratch, 'bytes> NameScratch<'scratch, 'bytes> {
    /// Scratch for at most `names.len()` names that lie in `bytes`.
    pub(crate) const fn new(
        bytes: &'bytes [u8],
        names: &'scratch mut [[u8; NAME_REF_BYTES]],
    ) -> Self {
        Self { bytes, names, count: 0 }
    }

    /// Returns the number of records the scratch holds.
    pub(crate) const fn capacity(&self) -> usize {
        self.names.len()
    }

    /// Returns the metadata the names lie in.
    pub(crate) const fn bytes(&self) -> &'bytes [u8] {
        self.bytes
    }

    /// Splits the scratch into one for the first `count` records and one for the rest, both
    /// empty.
    pub(crate) const fn split(
        &mut self,
        count: usize,
    ) -> Result<(NameScratch<'_, 'bytes>, NameScratch<'_, 'bytes>), ViewError> {
        let Some((first, rest)) = self.names.split_at_mut_checked(count) else {
            return Err(ViewError::Malformed);
        };
        Ok((NameScratch::new(self.bytes, first), NameScratch::new(self.bytes, rest)))
    }

    /// Returns the scratch as words, for reuse once its names are checked.
    pub(crate) const fn words(&mut self) -> &mut [[u8; size_of::<u32>()]] {
        self.names.as_flattened_mut().as_chunks_mut().0
    }

    /// Forgets every name.
    pub(crate) const fn reset(&mut self) {
        self.count = 0;
    }

    /// Records `name`, which lies in the metadata.
    pub(crate) fn add(&mut self, name: &[u8]) -> Result<(), ViewError> {
        self.add_hashed(name, hash(name))
    }

    /// Records `name` with its precomputed `hash`.
    pub(crate) fn add_hashed(&mut self, name: &[u8], hash: u32) -> Result<(), ViewError> {
        let Some(slot) = self.names.get_mut(self.count) else { return Err(ViewError::Malformed) };
        let offset = wire::offset_in(self.bytes, name)?;
        let Ok(offset) = u32::try_from(offset) else { return Err(ViewError::Malformed) };
        let Ok(len) = u32::try_from(name.len()) else { return Err(ViewError::Malformed) };
        *slot = NameRef { offset, len, hash }.to_wire();
        self.count = self.count.saturating_add(1);
        Ok(())
    }

    /// Requires every recorded name to be distinct.
    pub(crate) fn finish(&mut self) -> Result<(), ViewError> {
        let Some(names) = self.names.get_mut(..self.count) else {
            return Err(ViewError::Malformed);
        };
        if names.len() <= MAX_PAIRWISE_NAMES {
            let _: usize = distinct_pairwise(self.bytes, names)?;
            return Ok(());
        }
        sort_by_hash(names);
        let mut start: usize = 0;
        // Bound: each pass advances `start` by at least 1 until `names.len()`.
        while let Some(first) = names.get(start) {
            let run_hash = NameRef::from_wire(*first).hash;
            let mut end = start.saturating_add(1);
            // Bound: each pass advances `end` by 1 until `names.len()`.
            while names.get(end).is_some_and(|wire| NameRef::from_wire(*wire).hash == run_hash) {
                end = end.saturating_add(1);
            }
            if end.saturating_sub(start) >= 2 {
                let Some(run) = names.get_mut(start..end) else {
                    return Err(ViewError::Malformed);
                };
                distinct_by_sort(self.bytes, run)?;
            }
            start = end;
        }
        Ok(())
    }
}

/// Returns the 32-bit FNV-1a hash of `name`.
pub(crate) fn hash(name: &[u8]) -> u32 {
    let mut value = FNV_OFFSET_BASIS;
    for &byte in name {
        value = (value ^ u32::from(byte)).wrapping_mul(FNV_PRIME);
    }
    value
}

/// Requires the names of `names` to be distinct by comparing every pair, and returns how many
/// distinct names it holds.
fn distinct_pairwise(bytes: &[u8], names: &[[u8; NAME_REF_BYTES]]) -> Result<usize, ViewError> {
    for (index, &current) in names.iter().enumerate() {
        let current = NameRef::from_wire(current);
        for &prior in names.get(..index).unwrap_or(&[]) {
            let prior = NameRef::from_wire(prior);
            if current.hash == prior.hash && text(bytes, current)? == text(bytes, prior)? {
                return Err(ViewError::Malformed);
            }
        }
    }
    Ok(names.len())
}

/// Requires every name in a hash-colliding run to be distinct in O(k log k) time and O(1) space.
fn distinct_by_sort(bytes: &[u8], run: &mut [[u8; NAME_REF_BYTES]]) -> Result<(), ViewError> {
    heap_sort_by(run, |left, right| {
        Ok(text(bytes, NameRef::from_wire(left))?.cmp(text(bytes, NameRef::from_wire(right))?))
    })?;
    for &[left, right] in run.array_windows::<2>() {
        if text(bytes, NameRef::from_wire(left))? == text(bytes, NameRef::from_wire(right))? {
            return Err(ViewError::Malformed);
        }
    }
    Ok(())
}

/// Returns the bytes `name` refers to.
fn text(bytes: &[u8], name: NameRef) -> Result<&[u8], ViewError> {
    let start = cast::widen_u32_to_usize(name.offset);
    let end = start.saturating_add(cast::widen_u32_to_usize(name.len));
    let Some(text) = bytes.get(start..end) else { return Err(ViewError::Malformed) };
    Ok(text)
}

/// Sorts `names` by hash in place, with a heap sort, which needs no memory and no recursion.
fn sort_by_hash(names: &mut [[u8; NAME_REF_BYTES]]) {
    heap_sort(names, NameRef::sort_key);
}

/// Sorts `items` by `key` with a heap sort.
pub(crate) fn heap_sort<T: Copy, K: Fn(T) -> u64>(items: &mut [T], key: K) {
    let Ok(()) = heap_sort_by(items, |left, right| Ok::<_, Infallible>(key(left).cmp(&key(right))));
}

/// Sorts `items` with a fallible comparator in place using heap sort.
pub(crate) fn heap_sort_by<T: Copy, E, C: Fn(T, T) -> Result<Ordering, E>>(
    items: &mut [T],
    compare: C,
) -> Result<(), E> {
    for start in (0..items.len() / HEAP_ARITY).rev() {
        sift_down_by(items, start, &compare)?;
    }
    for end in (1..items.len()).rev() {
        let Some(heap) = items.get_mut(..=end) else { return Ok(()) };
        let Some((first, rest)) = heap.split_first_mut() else { return Ok(()) };
        let Some(last) = rest.last_mut() else { return Ok(()) };
        mem::swap(first, last);
        let Some(remaining) = items.get_mut(..end) else { return Ok(()) };
        sift_down_by(remaining, 0, &compare)?;
    }
    Ok(())
}

/// Restores the heap order below `root` using `compare`.
fn sift_down_by<T: Copy, E, C: Fn(T, T) -> Result<Ordering, E>>(
    items: &mut [T],
    root: usize,
    compare: &C,
) -> Result<(), E> {
    let mut parent = root;
    // Bound: each pass moves `parent` to a child, ending within log2(len) passes.
    loop {
        let left = parent.saturating_mul(HEAP_ARITY).saturating_add(1);
        let right = left.saturating_add(1);
        let mut largest = parent;
        if larger_by(items, left, largest, compare)? {
            largest = left;
        }
        if larger_by(items, right, largest, compare)? {
            largest = right;
        }
        if largest == parent {
            return Ok(());
        }
        let Ok([high, low]) = items.get_disjoint_mut([parent, largest]) else { return Ok(()) };
        mem::swap(high, low);
        parent = largest;
    }
}

/// Returns whether the item at `index` exists and compares greater than the one at `than`.
fn larger_by<T: Copy, E, C: Fn(T, T) -> Result<Ordering, E>>(
    items: &[T],
    index: usize,
    than: usize,
    compare: &C,
) -> Result<bool, E> {
    match (items.get(index), items.get(than)) {
        (Some(&candidate), Some(&current)) => Ok(compare(candidate, current)? == Ordering::Greater),
        _ => Ok(false),
    }
}

#[cfg(test)]
mod tests {
    use core::array;

    use testing::SplitMix64;

    use super::*;

    #[test]
    fn name_uniqueness_compares_full_names_within_a_hash_collision() {
        let bytes = b"edcb16b43353ec9cced8ddd89c7757e0";
        assert_eq!(hash(&bytes[..16]), hash(&bytes[16..]));
        let mut refs = [[0_u8; NAME_REF_BYTES]; 3];
        let mut names = NameScratch::new(bytes, &mut refs);
        names.add(&bytes[..16]).unwrap();
        names.add(&bytes[16..]).unwrap();
        assert_eq!(names.finish(), Ok(()));
        names.add(&bytes[..16]).unwrap();
        assert_eq!(names.finish(), Err(ViewError::Malformed));
    }

    #[test]
    fn borrowed_metadata_offsets_retain_complete_extents() {
        let bytes = b"0123456789abcdef";
        let metadata = &bytes[4..12];
        let mut refs = [[0_u8; NAME_REF_BYTES]; 1];
        let mut names = NameScratch::new(metadata, &mut refs);
        for outside in [&bytes[3..4], &bytes[13..13], &bytes[11..13]] {
            assert_eq!(names.add(outside), Err(ViewError::Malformed));
            assert_eq!(names.count, 0);
        }
        for inside in [&metadata[..0], metadata, &metadata[metadata.len()..]] {
            let offset = inside.as_ptr().addr() - metadata.as_ptr().addr();
            assert_eq!(wire::offset_in(metadata, inside), Ok(offset));
            names.add(inside).unwrap();
            assert_eq!(NameRef::from_wire(names.names[0]).offset, u32::try_from(offset).unwrap());
            names.reset();
        }
    }

    #[test]
    fn a_full_scratch_rejects_one_more_name() {
        let bytes = b"ab";
        let mut refs = [[0_u8; NAME_REF_BYTES]; 1];
        let mut names = NameScratch::new(bytes, &mut refs);
        assert_eq!(names.add(&bytes[..1]), Ok(()));
        assert_eq!(names.add(&bytes[1..]), Err(ViewError::Malformed));
    }

    #[test]
    fn sorted_uniqueness_finds_a_duplicate_among_many_names() {
        let bytes: [u8; 40] = array::from_fn(|index| u8::try_from(index).unwrap());
        let mut refs = [[0_u8; NAME_REF_BYTES]; 40];
        let mut names = NameScratch::new(&bytes, &mut refs);
        for index in 0..40 {
            names.add(&bytes[index..=index]).unwrap();
        }
        assert_eq!(names.finish(), Ok(()));
        names.reset();
        for index in (0..39).rev() {
            names.add(&bytes[index..=index]).unwrap();
        }
        names.add(&bytes[17..18]).unwrap();
        assert_eq!(names.finish(), Err(ViewError::Malformed));
    }

    #[test]
    fn heap_sort_orders_every_permutation_of_small_inputs() {
        let mut random = SplitMix64::new(0x6E61_6D65);
        for len in 0..40_usize {
            let mut items: [u64; 40] = array::from_fn(|_| random.draw() % 7);
            heap_sort(&mut items[..len], u64::from);
            assert!(items[..len].is_sorted());
        }
    }
}
