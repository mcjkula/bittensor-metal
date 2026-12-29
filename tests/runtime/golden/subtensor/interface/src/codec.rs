//! Internal static-dispatch SCALE encoding, decoding, skipping, and streaming hashing.

use crate::error::{DecodeError, EncodeError};
use bittensor_crypto::hash::blake2b::Blake2b;
use bittensor_crypto::hash::xxhash::XxHash64;
use bittensor_metadata::depth::Depth;
use bittensor_scale::{compact, sequence};

pub(crate) mod decode;
pub(crate) mod encode;
pub(crate) mod skip;

/// Streaming SCALE output sink supporting measurement, direct writes, and storage key hashing.
pub(crate) enum Sink<'a> {
    /// Accumulates total encoded byte length without writing.
    Measure(usize),
    /// Writes directly into a pre-sized output slice.
    Write {
        /// Target output buffer.
        out: &'a mut [u8],
        /// Next write cursor position.
        pos: usize,
    },
    /// Streams bytes into BLAKE2b-128.
    Blake2_128(Blake2b<16>),
    /// Streams bytes into BLAKE2b-256.
    Blake2_256(Blake2b<32>),
    /// Streams bytes into Twox64 (seed 0).
    Twox64(XxHash64),
    /// Streams bytes into Twox128 (seeds 0, 1).
    Twox128(XxHash64, XxHash64),
    /// Streams bytes into Twox256 (seeds 0, 1, 2, 3).
    Twox256(XxHash64, XxHash64, XxHash64, XxHash64),
}

impl<'a> Sink<'a> {
    /// Creates a writing sink over `out`.
    pub(crate) const fn write(out: &'a mut [u8]) -> Self {
        Self::Write { out, pos: 0 }
    }

    /// Returns bytes measured or written so far.
    pub(crate) const fn position(&self) -> usize {
        match self {
            Self::Measure(len) => *len,
            Self::Write { pos, .. } => *pos,
            Self::Blake2_128(_)
            | Self::Blake2_256(_)
            | Self::Twox64(_)
            | Self::Twox128(_, _)
            | Self::Twox256(_, _, _, _) => 0,
        }
    }

    /// Writes one byte into the active sink.
    pub(crate) fn write_byte(&mut self, byte: u8) -> Result<(), EncodeError> {
        self.write_bytes(&[byte])
    }

    /// Writes `bytes` into the active sink.
    pub(crate) fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        match self {
            Self::Measure(len) => {
                *len = len.checked_add(bytes.len()).ok_or(EncodeError::LengthOverflow)?;
                Ok(())
            }
            Self::Write { out, pos } => {
                let end = pos.checked_add(bytes.len()).ok_or(EncodeError::LengthOverflow)?;
                let slot =
                    out.get_mut(*pos..end).ok_or(EncodeError::OutputTooSmall { required: end })?;
                slot.copy_from_slice(bytes);
                *pos = end;
                Ok(())
            }
            Self::Blake2_128(hasher) => {
                hasher.update_public(bytes);
                Ok(())
            }
            Self::Blake2_256(hasher) => {
                hasher.update_public(bytes);
                Ok(())
            }
            Self::Twox64(h0) => {
                h0.update(bytes);
                Ok(())
            }
            Self::Twox128(h0, h1) => {
                h0.update(bytes);
                h1.update(bytes);
                Ok(())
            }
            Self::Twox256(h0, h1, h2, h3) => {
                h0.update(bytes);
                h1.update(bytes);
                h2.update(bytes);
                h3.update(bytes);
                Ok(())
            }
        }
    }

    /// Writes a canonical SCALE compact integer.
    pub(crate) fn write_compact(&mut self, value: u128) -> Result<(), EncodeError> {
        let mut buf = [0_u8; compact::MAX_ENCODED_BYTES];
        let written =
            compact::encode_into(value, &mut buf).map_err(|_| EncodeError::LengthOverflow)?;
        let bytes = buf.get(..written).ok_or(EncodeError::LengthOverflow)?;
        self.write_bytes(bytes)
    }

    /// Writes a byte slice as SCALE `Vec<u8>` (compact length + bytes).
    pub(crate) fn write_byte_slice(&mut self, bytes: &[u8]) -> Result<(), EncodeError> {
        let count = u32::try_from(bytes.len()).map_err(|_| EncodeError::LengthOverflow)?;
        self.write_compact(u128::from(count))?;
        self.write_bytes(bytes)
    }

    /// Writes a UTF-8 string slice as SCALE `str`.
    pub(crate) fn write_str(&mut self, text: &str) -> Result<(), EncodeError> {
        self.write_byte_slice(text.as_bytes())
    }
}

/// Measures the exact encoded length produced by `encode` while validating every field.
pub(crate) fn measure<F: Fn(&mut Sink<'_>) -> Result<(), EncodeError>>(
    encode: F,
) -> Result<usize, EncodeError> {
    let mut sink = Sink::Measure(0);
    encode(&mut sink)?;
    Ok(sink.position())
}

/// Runs two-pass measure-then-write publication with failure atomicity (writes nothing if `out`
/// is shorter than the required length or if validation fails).
pub(crate) fn publish<F: Fn(&mut Sink<'_>) -> Result<(), EncodeError>>(
    out: &mut [u8],
    encode: F,
) -> Result<usize, EncodeError> {
    let required = measure(&encode)?;
    let target = out.get_mut(..required).ok_or(EncodeError::OutputTooSmall { required })?;
    let mut writer = Sink::write(target);
    encode(&mut writer)?;
    Ok(required)
}

/// Measures the encoded length of a pallet call (2-byte prefix + fields).
pub(crate) fn call_encoded_len<F: Fn(Depth, &mut Sink<'_>) -> Result<(), EncodeError>>(
    pallet_index: u8,
    call_index: u8,
    encode_fields: F,
) -> Result<usize, EncodeError> {
    measure(|sink| {
        sink.write_bytes(&[pallet_index, call_index])?;
        let child = Depth::ROOT.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        encode_fields(child, sink)
    })
}

/// Encodes a pallet call (2-byte prefix + fields) atomically into `out`.
pub(crate) fn encode_call_into<F: Fn(Depth, &mut Sink<'_>) -> Result<(), EncodeError>>(
    pallet_index: u8,
    call_index: u8,
    out: &mut [u8],
    encode_fields: F,
) -> Result<usize, EncodeError> {
    publish(out, |sink| {
        sink.write_bytes(&[pallet_index, call_index])?;
        let child = Depth::ROOT.descend().map_err(|_| EncodeError::NestingTooDeep)?;
        encode_fields(child, sink)
    })
}

/// Decodes one complete value from `input`, rejecting trailing bytes.
pub(crate) fn decode_complete<'a, T>(
    input: &'a [u8],
    decode: fn(&'a [u8], Depth) -> Result<(T, &'a [u8]), DecodeError>,
) -> Result<T, DecodeError> {
    let (value, rest) = decode(input, Depth::ROOT)?;
    if !rest.is_empty() {
        return Err(DecodeError::TrailingBytes);
    }
    Ok(value)
}

/// Reads an exact `N`-byte chunk from the front of `input`.
pub(crate) fn take_chunk<const N: usize>(input: &[u8]) -> Result<([u8; N], &[u8]), DecodeError> {
    let Some((&chunk, rest)) = input.split_first_chunk::<N>() else {
        return Err(DecodeError::Malformed);
    };
    Ok((chunk, rest))
}

/// Decodes a canonical `bool` (`0` or `1`).
pub(crate) fn decode_bool(input: &[u8]) -> Result<(bool, &[u8]), DecodeError> {
    let ([byte], rest) = take_chunk::<1>(input)?;
    match byte {
        0 => Ok((false, rest)),
        1 => Ok((true, rest)),
        _ => Err(DecodeError::Malformed),
    }
}

/// Decodes a SCALE `Vec<u8>` byte slice.
pub(crate) fn decode_bytes<'a>(
    input: &'a [u8],
    depth: Depth,
) -> Result<(&'a [u8], &'a [u8]), DecodeError> {
    let (len, rest) = sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    if len > 0 {
        let _ = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    }
    let Some((bytes, tail)) = rest.split_at_checked(len) else {
        return Err(DecodeError::Malformed);
    };
    Ok((bytes, tail))
}

/// Decodes a SCALE UTF-8 `str` slice.
pub(crate) fn decode_str(input: &[u8]) -> Result<(&str, &[u8]), DecodeError> {
    let (len, rest) = sequence::decode_length(input).map_err(|_| DecodeError::Malformed)?;
    let Some((bytes, tail)) = rest.split_at_checked(len) else {
        return Err(DecodeError::Malformed);
    };
    let text = core::str::from_utf8(bytes).map_err(|_| DecodeError::Malformed)?;
    Ok((text, tail))
}

/// Encodes a validated Substrate `Era`.
pub(crate) fn encode_era(
    era: &bittensor_runtime::era::Era,
    depth: Depth,
    sink: &mut Sink<'_>,
) -> Result<(), EncodeError> {
    match *era {
        bittensor_runtime::era::Era::Immortal => sink.write_byte(0),
        bittensor_runtime::era::Era::Mortal(mortal) => {
            let _ = depth.descend().map_err(|_| EncodeError::NestingTooDeep)?;
            let _ = mortal.birth(0).map_err(|_| EncodeError::InvalidValue)?;
            let (bytes, len) = bittensor_runtime::era::Era::Mortal(mortal).to_wire();
            let slice = bytes.get(..len).ok_or(EncodeError::InvalidValue)?;
            sink.write_bytes(slice)
        }
    }
}

/// Decodes a Substrate `Era`.
pub(crate) fn decode_era(
    input: &[u8],
    depth: Depth,
) -> Result<(bittensor_runtime::era::Era, &[u8]), DecodeError> {
    let (decoded, consumed) =
        bittensor_runtime::era::decode(input).map_err(|_| DecodeError::Malformed)?;
    let rest = input.get(consumed..).ok_or(DecodeError::Malformed)?;
    if matches!(decoded, bittensor_runtime::era::Era::Mortal(_)) {
        let _ = depth.descend().map_err(|_| DecodeError::NestingTooDeep)?;
    }
    Ok((decoded, rest))
}

/// Streams one storage key component into `sink` under `hasher_tag` (`0`=Blake2_128,
/// `1`=Blake2_256, `2`=Blake2_128Concat, `3`=Twox128, `4`=Twox256, `5`=Twox64Concat,
/// `6`=Identity).
pub(crate) fn encode_hashed_key<F: Fn(&mut Sink<'_>) -> Result<(), EncodeError>>(
    hasher_tag: u8,
    sink: &mut Sink<'_>,
    encode_raw: F,
) -> Result<(), EncodeError> {
    match sink {
        Sink::Measure(len) => {
            let raw_len = measure(&encode_raw)?;
            let added = match hasher_tag {
                0 | 3 => 16_usize,
                1 | 4 => 32_usize,
                2 => 16_usize.checked_add(raw_len).ok_or(EncodeError::LengthOverflow)?,
                5 => 8_usize.checked_add(raw_len).ok_or(EncodeError::LengthOverflow)?,
                6 => raw_len,
                _ => return Err(EncodeError::InvalidValue),
            };
            *len = len.checked_add(added).ok_or(EncodeError::LengthOverflow)?;
            Ok(())
        }
        Sink::Write { .. } => match hasher_tag {
            0 | 2 => {
                let mut h = Sink::Blake2_128(Blake2b::EMPTY);
                encode_raw(&mut h)?;
                if let Sink::Blake2_128(mut state) = h {
                    let mut digest = [0_u8; 16];
                    state.finalize_public(&mut digest);
                    sink.write_bytes(&digest)?;
                }
                if hasher_tag == 2 {
                    encode_raw(sink)?;
                }
                Ok(())
            }
            1 => {
                let mut h = Sink::Blake2_256(Blake2b::EMPTY);
                encode_raw(&mut h)?;
                if let Sink::Blake2_256(mut state) = h {
                    let mut digest = [0_u8; 32];
                    state.finalize_public(&mut digest);
                    sink.write_bytes(&digest)?;
                }
                Ok(())
            }
            3 => {
                let mut h = Sink::Twox128(XxHash64::with_seed(0), XxHash64::with_seed(1));
                encode_raw(&mut h)?;
                if let Sink::Twox128(h0, h1) = h {
                    sink.write_bytes(&h0.finish().to_le_bytes())?;
                    sink.write_bytes(&h1.finish().to_le_bytes())?;
                }
                Ok(())
            }
            4 => {
                let mut h = Sink::Twox256(
                    XxHash64::with_seed(0),
                    XxHash64::with_seed(1),
                    XxHash64::with_seed(2),
                    XxHash64::with_seed(3),
                );
                encode_raw(&mut h)?;
                if let Sink::Twox256(h0, h1, h2, h3) = h {
                    sink.write_bytes(&h0.finish().to_le_bytes())?;
                    sink.write_bytes(&h1.finish().to_le_bytes())?;
                    sink.write_bytes(&h2.finish().to_le_bytes())?;
                    sink.write_bytes(&h3.finish().to_le_bytes())?;
                }
                Ok(())
            }
            5 => {
                let mut h = Sink::Twox64(XxHash64::with_seed(0));
                encode_raw(&mut h)?;
                if let Sink::Twox64(h0) = h {
                    sink.write_bytes(&h0.finish().to_le_bytes())?;
                }
                encode_raw(sink)
            }
            6 => encode_raw(sink),
            _ => Err(EncodeError::InvalidValue),
        },
        _ => Err(EncodeError::InvalidValue),
    }
}
