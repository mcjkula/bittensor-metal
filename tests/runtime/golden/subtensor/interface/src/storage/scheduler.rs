//! Storage entries for pallet `Scheduler`.

/// Storage entry `Scheduler::IncompleteSince`.
pub struct IncompleteSince;

impl IncompleteSince {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9, 0x9D,
        0xF9, 0xF7, 0xBE, 0x9B, 0x0B, 0xF1, 0x6F, 0x84, 0xE5, 0x59, 0xA5, 0x81, 0x01, 0xC8, 0x91,
        0xD5, 0x23,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len() -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value(encoded: &[u8]) -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_4)
    }
}

/// Storage entry `Scheduler::Agenda`.
pub struct Agenda;

impl Agenda {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9, 0x9D,
        0xF9, 0x16, 0x43, 0xF5, 0x41, 0x97, 0x18, 0x21, 0x9C, 0x95, 0x67, 0x9D, 0xDD, 0x2D, 0x82,
        0x55, 0x74,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: u32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_4(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(key: u32, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_4(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value<'a>(
        encoded: &'a [u8],
    ) -> Result<
        crate::cursor::Cursor<'a, Option<crate::types::Scheduled<'a>>>,
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_608)
    }
}

/// Storage entry `Scheduler::Retries`.
pub struct Retries;

impl Retries {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9, 0x9D,
        0xF9, 0x47, 0x7F, 0x85, 0xB9, 0x54, 0xDC, 0x78, 0x60, 0x09, 0x6E, 0x6C, 0xA4, 0x58, 0xD6,
        0x0E, 0x65,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: (u32, u32)) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_89(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key: (u32, u32),
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_89(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value(
        encoded: &[u8],
    ) -> Result<crate::types::RetryConfig, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_614)
    }
}

/// Storage entry `Scheduler::Lookup`.
pub struct Lookup;

impl Lookup {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9, 0x9D,
        0xF9, 0x89, 0x1A, 0xD4, 0x57, 0xBF, 0x4D, 0xA5, 0x49, 0x90, 0xFA, 0x84, 0xA2, 0xAC, 0xB1,
        0x48, 0xA2,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: [u8; 32]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_1(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key: [u8; 32],
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_1(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value(encoded: &[u8]) -> Result<(u32, u32), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_89)
    }
}
