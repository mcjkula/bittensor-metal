//! The mortality of a signed extrinsic: Substrate's `Era`.
//!
//! Spec: `sp_runtime::generic::Era`, its `mortal` constructor, `birth` and SCALE codec.

use core::error::Error;
use core::fmt;

/// The shortest period of a mortal era.
const MIN_PERIOD: u64 = 4;

/// The longest period of a mortal era.
const MAX_PERIOD: u64 = 1 << 16;

/// The exponent of the longest period whose phases are not quantized.
const QUANTIZE_SHIFT: u32 = 12;

/// Bits of the encoding that hold the period's exponent less one.
const PERIOD_MASK: u16 = 0x0F;

/// Bits the phase is shifted by in the encoding.
const PHASE_SHIFT: u32 = 4;

/// The era of an extrinsic: immortal, or mortal for a period from a phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Era {
    /// Valid in every block.
    Immortal,
    /// Valid for one period of blocks.
    Mortal(MortalEra),
}

impl Era {
    /// Returns the SCALE bytes of the era and the number in use, one for an immortal era,
    /// two for a mortal word.
    #[must_use]
    pub const fn to_wire(self) -> ([u8; 2], usize) {
        match self {
            Self::Immortal => ([0, 0], 1),
            Self::Mortal(mortal) => (mortal.encoded().to_le_bytes(), 2),
        }
    }

    /// Returns the first block and the period of the era at block `current`.
    pub fn birth(self, current: u64) -> Result<Birth, BirthError> {
        match self {
            Self::Immortal => Err(BirthError::MissingPeriod),
            Self::Mortal(mortal) => mortal.birth(current),
        }
    }
}

/// A mortal era: Substrate's two-byte word of a period exponent and a quantized phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MortalEra {
    /// The word, little-endian on the wire.
    encoded: u16,
}

impl MortalEra {
    /// Returns the era of Substrate's `Era::mortal(requested, current)`: the period clamped to 4
    /// to 65,536 and rounded up to a power of two, and the phase of `current` in it, quantized
    /// for periods above 4,096.
    #[must_use]
    pub fn new(requested: u64, current: u64) -> Self {
        let bounded = requested.clamp(MIN_PERIOD, MAX_PERIOD);
        let exponent = u64::BITS.saturating_sub(bounded.saturating_sub(1).leading_zeros());
        Self { encoded: word(exponent, current) }
    }

    /// Returns the era of the word `encoded`, which [`Self::birth`] validates.
    #[must_use]
    pub const fn from_encoded(encoded: u16) -> Self {
        Self { encoded }
    }

    /// Returns the word.
    #[must_use]
    pub const fn encoded(self) -> u16 {
        self.encoded
    }

    /// Returns the period: two to the power of the low nibble plus one.
    #[must_use]
    pub fn period(self) -> u64 {
        1_u64.unbounded_shl(self.exponent())
    }

    /// Returns the phase: the high 12 bits times the quantize factor.
    #[must_use]
    pub fn phase(self) -> u64 {
        u64::from(self.encoded >> PHASE_SHIFT).unbounded_shl(quantize_shift(self.exponent()))
    }

    /// Returns the first block and the period of the era at block `current`.
    pub fn birth(self, current: u64) -> Result<Birth, BirthError> {
        if !self.is_valid() {
            return Err(BirthError::InvalidEra);
        }
        Ok(self.anchored(current))
    }

    /// Returns the exponent of the period, 1 to 16.
    fn exponent(self) -> u32 {
        u32::from(self.encoded & PERIOD_MASK).saturating_add(1)
    }

    /// Returns whether the word encodes an era Substrate decodes.
    fn is_valid(self) -> bool {
        self.period() >= MIN_PERIOD && self.phase() < self.period()
    }

    /// Returns the birth of a valid era at block `current`: the latest block at or before it,
    /// or the phase, whose position in the period is the phase.
    fn anchored(self, current: u64) -> Birth {
        let period = self.period();
        let phase = self.phase();
        // The period is a power of two, so rounding down to a multiple of it clears the low
        // bits, and adding a phase below it sets them.
        let start = current.saturating_sub(phase) & !period.wrapping_sub(1);
        Birth { birth: start | phase, period }
    }
}

/// The first block of a mortal era and its period.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Birth {
    /// The first block in which the era is valid.
    pub birth: u64,
    /// The number of blocks it is valid for.
    pub period: u64,
}

/// Reasons an era has no birth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BirthError {
    /// The mortal word encodes no era.
    InvalidEra,
    /// The era is immortal.
    MissingPeriod,
}

impl fmt::Display for BirthError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidEra => "mortal era word encodes no valid era",
            Self::MissingPeriod => "immortal era has no mortality period",
        })
    }
}

impl Error for BirthError {}

/// Reasons [`decode`] rejects its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// The mortal word encodes no era.
    InvalidEra,
    /// The input ends inside the era.
    UnexpectedEnd,
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidEra => "mortal era word encodes no valid era",
            Self::UnexpectedEnd => "era input ended before the encoding completed",
        })
    }
}

impl Error for DecodeError {}

/// Returns the little-endian word of [`MortalEra::new`].
#[must_use]
pub fn mortal_encode(requested: u64, current: u64) -> [u8; 2] {
    MortalEra::new(requested, current).encoded.to_le_bytes()
}

/// Returns the birth of the era [`MortalEra::new`] makes, at the same block `current`.
#[must_use]
pub fn birth(requested: u64, current: u64) -> Birth {
    MortalEra::new(requested, current).anchored(current)
}

/// Decodes the era at the front of `input`, and returns it with the number of bytes it takes:
/// one zero byte for an immortal era, else a little-endian mortal word.
pub fn decode(input: &[u8]) -> Result<(Era, usize), DecodeError> {
    match *input {
        [0, ..] => Ok((Era::Immortal, 1)),
        [] | [_] => Err(DecodeError::UnexpectedEnd),
        [low, high, ..] => {
            let mortal = MortalEra { encoded: u16::from_le_bytes([low, high]) };
            if !mortal.is_valid() {
                return Err(DecodeError::InvalidEra);
            }
            Ok((Era::Mortal(mortal), 2))
        }
    }
}

/// Returns the exponent of the factor that the phases of a period of two to the `exponent`
/// are quantized by.
const fn quantize_shift(exponent: u32) -> u32 {
    exponent.saturating_sub(QUANTIZE_SHIFT)
}

/// Returns the word of the period two to the `exponent`, from 2 to 16, and the phase of
/// `current` in it.
fn word(exponent: u32, current: u64) -> u16 {
    let period = 1_u64.unbounded_shl(exponent);
    let phase = (current & period.wrapping_sub(1)).unbounded_shr(quantize_shift(exponent));
    let wide = u64::from(exponent.saturating_sub(1)) | phase.unbounded_shl(PHASE_SHIFT);
    let [low, high, ..] = wide.to_le_bytes();
    u16::from_le_bytes([low, high])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One row of the pinned upstream mortal boundaries.
    struct Boundary {
        /// The period asked for.
        requested: u64,
        /// The block the era starts from.
        current: u64,
        /// The period Substrate gives.
        period: u64,
        /// The phase Substrate gives.
        phase: u64,
        /// The wire bytes.
        encoded: [u8; 2],
    }

    /// Returns the mortal era of the word `encoded`, or fails the test.
    fn mortal(era: Era) -> MortalEra {
        match era {
            Era::Mortal(mortal) => mortal,
            Era::Immortal => panic!("the era is immortal"),
        }
    }

    #[test]
    fn matches_the_pinned_finney_signing_checkpoint() {
        let encoded = mortal_encode(128, 7_546_498);
        assert_eq!(encoded, [0x26, 0x00]);
        let (era, consumed) = decode(&encoded).unwrap();
        assert_eq!(consumed, 2);
        assert_eq!(mortal(era).period(), 128);
        assert_eq!(mortal(era).phase(), 2);
        assert_eq!(birth(128, 7_546_498), Birth { birth: 7_546_498, period: 128 });
    }

    #[test]
    fn immortal_and_quantized_mortality_match_substrate() {
        assert_eq!(decode(&[0, 0]), Ok((Era::Immortal, 1)));
        let encoded = mortal_encode(5000, 12_345);
        let (era, _) = decode(&encoded).unwrap();
        assert_eq!(mortal(era).period(), 8192);
        assert_eq!(mortal(era).phase(), 4152);
    }

    #[test]
    fn decoded_birth_keeps_the_checkpoint_and_rejects_immortality() {
        let decoded = Era::Mortal(MortalEra::new(128, 2));
        assert_eq!(decoded.birth(7_546_498), Ok(Birth { birth: 7_546_498, period: 128 }));
        assert_eq!(decoded.birth(0).map(|anchored| anchored.birth), Ok(2));
        assert_eq!(Era::Immortal.birth(0), Err(BirthError::MissingPeriod));
    }

    #[test]
    fn zero_requested_period_follows_substrate_rounding() {
        assert_eq!(mortal_encode(0, 0), [1, 0]);
        assert_eq!(birth(0, 0), Birth { birth: 0, period: 4 });
    }

    #[test]
    fn decode_reports_the_end_of_input() {
        assert_eq!(decode(&[]), Err(DecodeError::UnexpectedEnd));
        assert_eq!(decode(&[0x26]), Err(DecodeError::UnexpectedEnd));
        assert_eq!(decode(&[0, 0xFF]), Ok((Era::Immortal, 1)));
    }

    #[test]
    fn decode_keeps_every_valid_mortal_word_and_rejects_the_rest() {
        for encoded in 1..=u16::MAX {
            let bytes = encoded.to_le_bytes();
            if bytes[0] == 0 {
                assert_eq!(decode(&bytes), Ok((Era::Immortal, 1)));
                continue;
            }
            let period = 2_u64.unbounded_shl(u32::from(encoded & 0x0F));
            let phase = u64::from(encoded >> 4_u32) * (period >> 12_u32).max(1);
            if period >= 4 && phase < period {
                let (era, consumed) = decode(&bytes).unwrap();
                assert_eq!(mortal(era).encoded(), encoded);
                assert_eq!(consumed, 2);
            } else {
                assert_eq!(decode(&bytes), Err(DecodeError::InvalidEra));
            }
        }
    }

    #[test]
    fn keeps_the_pinned_upstream_mortal_boundaries_and_codec_bytes() {
        let rows = [
            Boundary { requested: 64, current: 42, period: 64, phase: 42, encoded: [0xA5, 0x02] },
            Boundary {
                requested: 32768,
                current: 20000,
                period: 32768,
                phase: 20000,
                encoded: [0x4E, 0x9C],
            },
            Boundary { requested: 200, current: 513, period: 256, phase: 1, encoded: [0x17, 0x00] },
            Boundary { requested: 2, current: 1, period: 4, phase: 1, encoded: [0x11, 0x00] },
            Boundary { requested: 4, current: 5, period: 4, phase: 1, encoded: [0x11, 0x00] },
            Boundary {
                requested: 1_000_000,
                current: 1_000_001,
                period: 65536,
                phase: 16960,
                encoded: [0x4F, 0x42],
            },
            Boundary {
                requested: 65535,
                current: 65535,
                period: 65536,
                phase: 65520,
                encoded: [0xFF, 0xFF],
            },
            Boundary {
                requested: 65536,
                current: 65535,
                period: 65536,
                phase: 65520,
                encoded: [0xFF, 0xFF],
            },
            Boundary {
                requested: 65537,
                current: 65535,
                period: 65536,
                phase: 65520,
                encoded: [0xFF, 0xFF],
            },
            Boundary {
                requested: 65536,
                current: 1 << 63,
                period: 65536,
                phase: 0,
                encoded: [0x0F, 0x00],
            },
        ];
        for row in rows {
            let expected = MortalEra::from_encoded(u16::from_le_bytes(row.encoded));
            let actual = MortalEra::new(row.requested, row.current);
            assert_eq!(actual, expected);
            assert_eq!(actual.period(), row.period);
            assert_eq!(actual.phase(), row.phase);
            assert_eq!(mortal_encode(row.requested, row.current), row.encoded);
            assert_eq!(decode(&row.encoded), Ok((Era::Mortal(expected), 2)));
        }
        assert_eq!(decode(&[0x01, 0x00]), Ok((Era::Mortal(MortalEra::new(4, 0)), 2)));
        for encoded in [[0x10, 0x00], [0x20, 0x00], [0x41, 0x00], [0x86, 0x0D]] {
            assert_eq!(decode(&encoded), Err(DecodeError::InvalidEra));
        }
        let boundary = MortalEra::new(4, 2);
        for current in [6, 7, 8, 9] {
            assert_eq!(boundary.birth(current), Ok(Birth { birth: 6, period: 4 }));
        }
        assert_eq!(boundary.birth(10), Ok(Birth { birth: 10, period: 4 }));
        assert_eq!(boundary.birth(5), Ok(Birth { birth: 2, period: 4 }));
        assert_eq!(MortalEra::new(4, 3).birth(1), Ok(Birth { birth: 3, period: 4 }));
    }

    #[test]
    fn birth_rejects_every_malformed_mortal_word() {
        for encoded in 0..=u16::MAX {
            let era = MortalEra::from_encoded(encoded);
            if era.period() < 4 || era.phase() >= era.period() {
                assert_eq!(Era::Mortal(era).birth(0), Err(BirthError::InvalidEra));
            } else {
                let anchored = era.birth(0).unwrap();
                assert_eq!(anchored.period, era.period());
                assert_eq!(anchored.birth, era.phase());
            }
        }
    }
}
