//! The arena that holds every handle, cursor, input and output of one test.

use core::ptr::{self, NonNull};
use core::slice;

use crate::handles::Carrier;

/// Bytes of every carrier block and output slot.
pub(crate) const SLOT: usize = 8192;

/// Output slots one call uses.
const SLOTS: usize = 4;

/// The marker every unwritten arena byte holds.
const MARKER: u8 = 0xA5;

/// Bytes of one block of the arena.
const BLOCK: usize = 64;

/// Addresses in a slot.
const SLOT_WORDS: usize = SLOT / size_of::<usize>();

/// One block of the arena, aligned for every carrier.
#[derive(Debug, Clone, Copy)]
#[repr(C, align(64))]
pub(crate) struct Block {
    /// The bytes of the block.
    bytes: [u8; BLOCK],
}

const _: () = assert!(size_of::<Block>() == BLOCK, "a block is its bytes");

/// The carriers, inputs and outputs of one test, in one arena.
#[derive(Debug)]
pub(crate) struct World {
    /// The arena.
    blocks: Vec<Block>,
    /// The offset of the next reservation.
    next: usize,
    /// Each carrier with its offset.
    carriers: Vec<(Carrier, usize)>,
    /// Each reservation's offset and length.
    reservations: Vec<(usize, usize)>,
    /// The offset of the output slots.
    output: usize,
    /// The offset of the block a moved or redirected carrier is written to.
    moved: usize,
}

impl World {
    /// An arena of `len` marker bytes with its output slots and its moved block.
    pub(crate) fn new(len: usize) -> Self {
        let count = len.div_ceil(BLOCK);
        let mut blocks = Vec::<Block>::with_capacity(count);
        // SAFETY: the allocation holds `count` blocks and a block is all marker bytes.
        unsafe { blocks.as_mut_ptr().write_bytes(MARKER, count) };
        // SAFETY: all `count` blocks were initialized and fit the capacity.
        unsafe { blocks.set_len(count) };
        let mut world = Self {
            blocks,
            next: BLOCK,
            carriers: Vec::new(),
            reservations: Vec::new(),
            output: 0,
            moved: 0,
        };
        world.output = world.reserve(SLOTS.checked_mul(SLOT).unwrap());
        world.moved = world.reserve(SLOT);
        world
    }

    /// Restores the marker in the output slots.
    pub(crate) fn mark_outputs(&self) {
        let outputs = self.at(self.output);
        let len = SLOTS.checked_mul(SLOT).unwrap();
        // SAFETY: the output slots are a reservation of their own.
        unsafe { outputs.write_bytes(MARKER, len) };
    }

    /// Returns the address of the arena byte at `offset`.
    fn at(&self, offset: usize) -> *mut u8 {
        self.blocks.as_ptr().cast_mut().cast::<u8>().wrapping_add(offset)
    }

    /// Returns the offset of a reservation of `len` bytes, with a slot of room after it.
    fn reserve(&mut self, len: usize) -> usize {
        let offset = self.next;
        self.reservations.push((offset, len));
        let end = offset.checked_add(len).and_then(|end| end.checked_add(SLOT)).unwrap();
        self.next = end.checked_next_multiple_of(BLOCK).unwrap();
        let limit = self.blocks.len().checked_mul(BLOCK).unwrap();
        assert!(self.next.checked_add(SLOT).unwrap() <= limit, "the arena fits the test");
        offset
    }

    /// Returns the address of a reservation of `len` bytes.
    pub(crate) fn place(&mut self, len: usize) -> *mut u8 {
        let offset = self.reserve(len);
        self.at(offset)
    }

    /// Returns `len` zeroed bytes of the arena.
    pub(crate) fn zeroed(&mut self, len: usize) -> *mut u8 {
        let address = self.place(len);
        // SAFETY: the reservation lies in the arena.
        unsafe { address.write_bytes(0, len) };
        address
    }

    /// Returns the address of a copy of `value` in the arena.
    pub(crate) fn hold<T>(&mut self, value: T) -> *mut u8 {
        let address = self.place(size_of::<T>());
        self.store(address, value);
        address
    }

    /// Writes `value` at `address`, which lies in the arena.
    pub(crate) fn store<T>(&self, address: *mut u8, value: T) {
        self.contain(address, size_of::<T>());
        // SAFETY: the bytes lie in the arena, which holds plain bytes.
        unsafe { address.cast::<T>().write_unaligned(value) };
    }

    /// Returns the address-sized word at `address`, which lies in the arena.
    pub(crate) fn word(&self, address: *mut u8) -> usize {
        self.contain(address, size_of::<usize>());
        // SAFETY: the bytes lie in the arena; every bit pattern is a word.
        unsafe { address.cast::<usize>().read_unaligned() }
    }

    /// Returns the address stored at `address`, which lies in the arena.
    pub(crate) fn pointer(&self, address: *mut u8) -> *mut u8 {
        self.contain(address, size_of::<*mut u8>());
        // SAFETY: the bytes lie in the arena; an export stored an address there.
        unsafe { address.cast::<*mut u8>().read_unaligned() }
    }

    /// Returns the `u32` at `address`, which lies in the arena.
    pub(crate) fn id(&self, address: *mut u8) -> u32 {
        self.contain(address, size_of::<u32>());
        // SAFETY: the bytes lie in the arena; every bit pattern is a `u32`.
        unsafe { address.cast::<u32>().read_unaligned() }
    }

    /// Returns a copy of the `len` bytes at `address`, which lie in the arena.
    pub(crate) fn bytes(&self, address: *mut u8, len: usize) -> Vec<u8> {
        Vec::from(self.byte_slice(address, len))
    }

    /// Borrows the initialized bytes of the arena at `address` for inspection.
    fn byte_slice(&self, address: *mut u8, len: usize) -> &[u8] {
        self.contain(address, len);
        // SAFETY: the arena is one initialized allocation and the range lies within it.
        unsafe { slice::from_raw_parts(address, len) }
    }

    /// Asserts that the `len` bytes at `address` lie in the arena.
    fn contain(&self, address: *mut u8, len: usize) {
        let start = address.addr().checked_sub(self.at(0).addr()).unwrap();
        let end = start.checked_add(len).unwrap();
        assert!(end <= self.blocks.len().checked_mul(BLOCK).unwrap(), "the bytes lie in the arena");
    }

    /// Records `carrier` at `address`.
    pub(crate) fn add(&mut self, carrier: Carrier, address: *mut u8) {
        let offset = address.addr().checked_sub(self.at(0).addr()).unwrap();
        self.carriers.push((carrier, offset));
    }

    /// Returns the address of `carrier`.
    pub(crate) fn carrier(&self, carrier: Carrier) -> *mut u8 {
        let found = self.carriers.iter().find(|(kind, _)| *kind == carrier).unwrap();
        self.at(found.1)
    }

    /// Returns the address of output slot `slot`.
    pub(crate) fn output(&self, slot: usize) -> *mut u8 {
        assert!(slot < SLOTS, "a call uses a few outputs");
        self.at(self.output.checked_add(slot.checked_mul(SLOT).unwrap()).unwrap())
    }

    /// Writes a copy of `carrier` to the moved block and returns the block.
    pub(crate) fn copy(&self, carrier: Carrier) -> *mut u8 {
        let moved = self.at(self.moved);
        // SAFETY: every carrier has a slot of room after it inside the arena, and the moved block
        // is a reservation of its own.
        unsafe { ptr::copy_nonoverlapping(self.carrier(carrier), moved, SLOT) };
        moved
    }

    /// Writes to the moved block a copy of `cursor` whose every word that addresses the
    /// workspace of `owner`, or its end, addresses the same offset from `target`.
    pub(crate) fn redirect(&self, cursor: Carrier, owner: Carrier, target: Carrier) -> *mut u8 {
        let from = self.carrier(owner).addr();
        let offset = from.checked_sub(self.at(0).addr()).unwrap();
        let reservation = self.reservations.iter().find(|(start, _)| *start == offset).unwrap();
        let workspace = from..=from.checked_add(reservation.1).unwrap();
        let to = self.carrier(target);
        let moved = self.copy(cursor);
        for index in 0..SLOT_WORDS {
            let word = moved.wrapping_add(index.checked_mul(size_of::<usize>()).unwrap());
            let value = self.pointer(word).addr();
            if workspace.contains(&value) {
                self.store(word, to.wrapping_add(value.checked_sub(from).unwrap()));
            }
        }
        moved
    }

    /// A copy of the arena.
    pub(crate) fn snapshot(&self) -> Vec<u8> {
        self.bytes(self.at(0), size_of_val(self.blocks.as_slice()))
    }

    /// Whether the arena equals `snapshot`.
    pub(crate) fn equals(&self, snapshot: &[u8]) -> bool {
        self.byte_slice(self.at(0), size_of_val(self.blocks.as_slice())) == snapshot
    }
}

/// Returns `address` as an argument.
pub(crate) fn at<T>(address: *mut u8) -> Option<NonNull<T>> {
    NonNull::new(address.cast())
}
