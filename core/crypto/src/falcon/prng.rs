//! Single-lane `SHAKE256_PRNG` matching `fn-dsa-comm 0.3.0` bit-for-bit.

use core::fmt;

use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::hash::keccak::{KeccakReader, RATE_256, Shake256};
use crate::wipe;

/// Single-lane SHAKE256 PRNG buffered at the 136-byte rate block, yielding little-endian words.
#[clippy::has_significant_drop]
pub(crate) struct ShakePrng {
    /// Underlying SHAKE256 squeeze state.
    reader: KeccakReader<RATE_256>,
    /// Current 136-byte output block.
    block: [u8; RATE_256],
    /// Read cursor inside `block`.
    offset: usize,
}

impl ShakePrng {
    /// Creates a PRNG seeded with `seed`, matching `fn_dsa_comm::shake::SHAKE256_PRNG::new`.
    pub(crate) fn new(seed: &[u8]) -> Self {
        let mut sponge = Shake256::EMPTY;
        sponge.update(seed);
        let reader = sponge.reader();
        Self { reader, block: [0_u8; RATE_256], offset: RATE_256 }
    }

    /// Returns the next byte.
    pub(crate) fn next_u8(&mut self) -> u8 {
        if self.offset >= RATE_256 {
            self.refill();
        }
        let byte = self.block.get(self.offset).copied().unwrap_or(0);
        self.offset = self.offset.wrapping_add(1);
        byte
    }

    /// Returns the next little-endian `u16`.
    pub(crate) fn next_u16(&mut self) -> u16 {
        if let Some(rest) = self.block.get(self.offset..)
            && let Some(&bytes) = rest.first_chunk::<2>()
        {
            self.offset = self.offset.wrapping_add(2);
            return u16::from_le_bytes(bytes);
        }
        let low = self.next_u8();
        let high = self.next_u8();
        u16::from_le_bytes([low, high])
    }

    /// Returns the next little-endian `u64`.
    pub(crate) fn next_u64(&mut self) -> u64 {
        if let Some(rest) = self.block.get(self.offset..)
            && let Some(&bytes) = rest.first_chunk::<8>()
        {
            self.offset = self.offset.wrapping_add(8);
            return u64::from_le_bytes(bytes);
        }
        let bytes = [
            self.next_u8(),
            self.next_u8(),
            self.next_u8(),
            self.next_u8(),
            self.next_u8(),
            self.next_u8(),
            self.next_u8(),
            self.next_u8(),
        ];
        u64::from_le_bytes(bytes)
    }

    /// Refills `block` from the SHAKE256 reader.
    fn refill(&mut self) {
        self.reader.squeeze(&mut self.block);
        self.offset = 0;
    }
}

impl Zeroize for ShakePrng {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.reader.zeroize();
        wipe::bytes(&mut self.block);
        self.offset.zeroize();
    }
}

impl Drop for ShakePrng {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for ShakePrng {}

impl fmt::Debug for ShakePrng {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ShakePrng(<redacted>)")
    }
}
