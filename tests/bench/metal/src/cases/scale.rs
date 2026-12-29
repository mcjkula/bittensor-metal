//! SCALE compact decode and `Vec<u32>` roundtrip benchmark fixtures and operations.

use bittensor_scale::{compact, sequence};

use crate::error::BenchError;
use crate::measure;

/// Iterations per sample for `scale.compact.decode_bounded.u32_batch`.
const COMPACT_BATCH_ITERATIONS: usize = 1_024;

/// Iterations per sample for `Vec<u32>` 64-item roundtrips.
pub(crate) const SCALE_64_ITERATIONS: u64 = 2_048;

/// Iterations per sample for `Vec<u32>` 1,024-item roundtrips.
pub(crate) const SCALE_1024_ITERATIONS: u64 = 256;

/// Iterations per sample for `Vec<u32>` 16,384-item roundtrips.
pub(crate) const SCALE_16384_ITERATIONS: u64 = 16;

/// Largest `Vec<u32>` element count benchmarked.
const MAX_ITEMS: usize = 16_384;

/// Maximum encoded byte length of 16,384 `u32` elements plus compact length prefix.
const MAX_ENCODED_BYTES: usize = 65_540;

/// Four compact-encoded `u32` samples covering all four SCALE compact modes.
const COMPACT_SAMPLES: [&[u8]; 4] =
    [&[0xFC], &[0x01, 0x01], &[0x02, 0x00, 0x01, 0x00], &[0x03, 0x00, 0x00, 0x00, 0x40]];

/// Prepared buffers for direct Rust SCALE sequence roundtrips.
pub(crate) struct ScaleFixture {
    /// Two alternating input arrays (`7` and `8`).
    values: [Vec<u32>; 2],
    /// Reusable decoded output buffer.
    decoded: Vec<u32>,
    /// Reusable SCALE encoded output buffer.
    encoded: Vec<u8>,
    /// Encoded lengths for 64, 1,024 and 16,384 elements.
    encoded_lengths: [usize; 3],
}

impl ScaleFixture {
    /// Allocates and initializes the SCALE roundtrip buffers.
    pub(crate) fn prepare() -> Result<Self, BenchError> {
        let values = [vec![7_u32; MAX_ITEMS], vec![8_u32; MAX_ITEMS]];
        let decoded = vec![0_u32; MAX_ITEMS];
        let mut encoded = vec![0_u8; MAX_ENCODED_BYTES];
        let mut encoded_lengths = [0_usize; 3];
        let counts = [64_usize, 1_024, 16_384];
        // reason: `encoded_lengths` and `counts` both have 3 elements.
        for (slot, count) in encoded_lengths.iter_mut().zip(counts) {
            let slice = values
                .first()
                .and_then(|list| list.get(..count))
                .ok_or(BenchError::InvalidFixture)?;
            *slot = sequence::encode_into(slice.iter().copied(), &mut encoded)
                .map_err(|_failed| BenchError::InvalidOperation)?;
        }
        Ok(Self { values, decoded, encoded, encoded_lengths })
    }

    /// Encoded byte length of the 64-item `Vec<u32>` fixture.
    pub(crate) const fn len_64(&self) -> usize {
        self.encoded_lengths[0]
    }

    /// Encoded byte length of the 1,024-item `Vec<u32>` fixture.
    pub(crate) const fn len_1024(&self) -> usize {
        self.encoded_lengths[1]
    }

    /// Encoded byte length of the 16,384-item `Vec<u32>` fixture.
    pub(crate) const fn len_16384(&self) -> usize {
        self.encoded_lengths[2]
    }

    /// Runs `scale.vec_u32_64_roundtrip_rust`.
    pub(crate) fn roundtrip_64(&mut self) -> Result<u64, BenchError> {
        self.roundtrip_batch(64, SCALE_64_ITERATIONS)
    }

    /// Runs `scale.vec_u32_1024_roundtrip_rust`.
    pub(crate) fn roundtrip_1024(&mut self) -> Result<u64, BenchError> {
        self.roundtrip_batch(1_024, SCALE_1024_ITERATIONS)
    }

    /// Runs `scale.vec_u32_16384_roundtrip_rust`.
    pub(crate) fn roundtrip_16384(&mut self) -> Result<u64, BenchError> {
        self.roundtrip_batch(16_384, SCALE_16384_ITERATIONS)
    }

    /// Encodes and decodes `count` items `iterations` times, alternating between two input buffers.
    fn roundtrip_batch(&mut self, count: usize, iterations: u64) -> Result<u64, BenchError> {
        let mut observation: u64 = 0;
        for index in 0..iterations {
            let variation = usize::try_from(index & 1).unwrap_or(0);
            observation = observation.wrapping_add(self.roundtrip_once(count, variation)?);
        }
        Ok(observation)
    }

    /// Executes one encode/decode roundtrip of `count` elements from `values[variation]`.
    fn roundtrip_once(&mut self, count: usize, variation: usize) -> Result<u64, BenchError> {
        let source = self
            .values
            .get(variation)
            .and_then(|list| list.get(..count))
            .ok_or(BenchError::InvalidFixture)?;
        let written =
            sequence::encode_into(measure::opaque(source).iter().copied(), &mut self.encoded)
                .map_err(|_failed| BenchError::InvalidOperation)?;
        let wire = self.encoded.get(..written).ok_or(BenchError::OutputMismatch)?;
        let (elements, rest) = sequence::decode::<u32>(measure::opaque(wire))
            .map_err(|_failed| BenchError::InvalidOperation)?;
        if !rest.is_empty() || elements.len() != count {
            return Err(BenchError::OutputMismatch);
        }
        let target = self.decoded.get_mut(..count).ok_or(BenchError::OutputMismatch)?;
        // reason: `target` was cut to `count`, which equals `elements.len()`.
        for (slot, value) in target.iter_mut().zip(elements) {
            *slot = value;
        }
        let checked = measure::opaque(target);
        if checked != source {
            return Err(BenchError::OutputMismatch);
        }
        let first = checked.first().copied().ok_or(BenchError::OutputMismatch)?;
        let last = checked.last().copied().ok_or(BenchError::OutputMismatch)?;
        Ok(u64::from(first).wrapping_add(u64::from(last)))
    }
}

/// Runs `scale.compact.decode_bounded.u32_batch`.
pub(crate) fn compact_decode_u32_batch() -> Result<u64, BenchError> {
    let mut checksum: u64 = 0;
    for _ in 0..COMPACT_BATCH_ITERATIONS {
        for bytes in COMPACT_SAMPLES {
            let (value, rest) = compact::decode::<u32>(measure::opaque(bytes))
                .map_err(|_failed| BenchError::InvalidOperation)?;
            if !rest.is_empty() {
                return Err(BenchError::OutputMismatch);
            }
            checksum = checksum.wrapping_add(u64::from(value));
        }
    }
    Ok(checksum)
}
