//! Bit sequences: the store type that carries the bits and the order of the bits within it.

use crate::cast;
use crate::registry::TypeId;

/// Most bits of one bit sequence: parity-scale-codec's `ARCH32BIT_BITSLICE_MAX_BITS`.
pub const MAX_BITS: u32 = 0x1FFF_FFFF;

/// A bit sequence type: the type of its store and the type of its order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BitSequenceDef {
    /// The unsigned integer type that carries the bits.
    pub store_type: TypeId,
    /// The type whose last path segment names the bit order.
    pub order_type: TypeId,
}

/// The unsigned integer that carries the bits, by its width in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BitStore {
    /// One byte.
    U8 = 1,
    /// Two bytes.
    U16 = 2,
    /// Four bytes.
    U32 = 4,
    /// Eight bytes.
    U64 = 8,
}

impl BitStore {
    /// Returns the width of the store in bytes.
    #[must_use]
    pub const fn byte_len(self) -> usize {
        match self {
            Self::U8 => size_of::<u8>(),
            Self::U16 => size_of::<u16>(),
            Self::U32 => size_of::<u32>(),
            Self::U64 => size_of::<u64>(),
        }
    }

    /// Returns the width of the store in bits.
    #[must_use]
    pub const fn bit_len(self) -> u32 {
        match self {
            Self::U8 => u8::BITS,
            Self::U16 => u16::BITS,
            Self::U32 => u32::BITS,
            Self::U64 => u64::BITS,
        }
    }

    /// Returns the number of stores that hold `bit_len` bits.
    const fn stores(self, bit_len: u32) -> u32 {
        match self {
            Self::U8 => bit_len.div_ceil(u8::BITS),
            Self::U16 => bit_len.div_ceil(u16::BITS),
            Self::U32 => bit_len.div_ceil(u32::BITS),
            Self::U64 => bit_len.div_ceil(u64::BITS),
        }
    }

    /// Returns the number of bits of `bit_len` bits that the last store holds, or 0 when it is
    /// full.
    const fn bits_in_last(self, bit_len: u32) -> u32 {
        match self {
            Self::U8 => bit_len % u8::BITS,
            Self::U16 => bit_len % u16::BITS,
            Self::U32 => bit_len % u32::BITS,
            Self::U64 => bit_len % u64::BITS,
        }
    }
}

/// The order of the bits within a store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum BitOrder {
    /// The least significant bit first: bitvec's `Lsb0`.
    Lsb0,
    /// The most significant bit first: bitvec's `Msb0`.
    Msb0,
}

/// The store and the order of a bit sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BitSequenceFormat {
    /// The integer that carries the bits.
    pub store: BitStore,
    /// The order of the bits within it.
    pub order: BitOrder,
}

impl BitSequenceFormat {
    /// Returns the number of bytes of `bit_len` bits in whole stores.
    #[must_use]
    pub const fn byte_len(self, bit_len: u32) -> usize {
        cast::widen_u32_to_usize(self.store.stores(bit_len)).saturating_mul(self.store.byte_len())
    }

    // laws: unverified -- indexes slice tail via core::slice::get
    /// Returns whether `bytes` are exactly the stores of `bit_len` bits with every unused bit of
    /// the last store clear.
    #[must_use]
    pub fn valid_bytes(self, bit_len: u32, bytes: &[u8]) -> bool {
        if bytes.len() != self.byte_len(bit_len) {
            return false;
        }
        let used = self.store.bits_in_last(bit_len);
        let start = bytes.len().saturating_sub(self.store.byte_len());
        let Some(last_bytes) = bytes.get(start..) else { return false };
        if used == 0 {
            return true;
        }
        let last = last_store(last_bytes);
        match self.order {
            BitOrder::Lsb0 => last.checked_shr(used).unwrap_or(0) == 0,
            BitOrder::Msb0 => {
                let unused = self.store.bit_len().saturating_sub(used);
                last & 1_u64.checked_shl(unused).unwrap_or(0).wrapping_sub(1) == 0
            }
        }
    }
}

/// Reads the little-endian store in `bytes`, at most eight of them.
fn last_store(bytes: &[u8]) -> u64 {
    let mut wire = [0_u8; size_of::<u64>()];
    // reason: a store holds at most eight bytes, so `bytes` fills a prefix of `wire`.
    for (slot, &byte) in wire.iter_mut().zip(bytes) {
        *slot = byte;
    }
    u64::from_le_bytes(wire)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_unused_bits_are_clear(store: BitStore, order: BitOrder) {
        let format = BitSequenceFormat { store, order };
        let bit_len = store.bit_len().saturating_add(1);
        let mut bytes = [0_u8; 16];
        let len = format.byte_len(bit_len);
        let store_len = store.byte_len();
        let last = len.saturating_sub(1);
        let (used, unused) = match order {
            BitOrder::Lsb0 => ((store_len, 1), (last, 0x80)),
            BitOrder::Msb0 => ((last, 0x80), (store_len, 1)),
        };
        bytes[used.0] = used.1;
        assert!(format.valid_bytes(bit_len, &bytes[..len]));
        bytes[unused.0] |= unused.1;
        assert!(!format.valid_bytes(bit_len, &bytes[..len]));
        assert!(!format.valid_bytes(bit_len, &bytes[..last]));
    }

    #[test]
    fn bit_sequence_format_owns_extent_and_unused_bit_laws() {
        for store in [BitStore::U8, BitStore::U16, BitStore::U32, BitStore::U64] {
            assert_unused_bits_are_clear(store, BitOrder::Lsb0);
            assert_unused_bits_are_clear(store, BitOrder::Msb0);
        }
        let widest = BitSequenceFormat { store: BitStore::U64, order: BitOrder::Lsb0 };
        assert_eq!(widest.byte_len(MAX_BITS), 67_108_864);
    }

    #[test]
    fn whole_stores_need_no_unused_bit_check() {
        let format = BitSequenceFormat { store: BitStore::U16, order: BitOrder::Msb0 };
        assert!(format.valid_bytes(16, &[0xFF, 0xFF]));
        assert!(format.valid_bytes(0, &[]));
        assert!(!format.valid_bytes(0, &[0]));
    }
}
