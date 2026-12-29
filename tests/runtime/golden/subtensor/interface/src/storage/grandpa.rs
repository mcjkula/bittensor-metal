//! Storage entries for pallet `Grandpa`.

/// Storage entry `Grandpa::State`.
pub struct State;

impl State {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78,
        0xDC, 0xF3, 0x9A, 0x10, 0x7F, 0x2D, 0x8D, 0x38, 0x54, 0xC9, 0xAB, 0xA9, 0xB0, 0x21, 0xF4,
        0x3D, 0x9C,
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
    pub fn decode_value(
        encoded: &[u8],
    ) -> Result<crate::types::StoredState, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_440)
    }
}

/// Storage entry `Grandpa::PendingChange`.
pub struct PendingChange;

impl PendingChange {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78,
        0xDC, 0x2F, 0xF6, 0x59, 0x91, 0xB1, 0xC9, 0x15, 0xDD, 0x6C, 0xC8, 0xD4, 0x82, 0x5E, 0xAC,
        0xFC, 0xB4,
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
    pub fn decode_value<'a>(
        encoded: &'a [u8],
    ) -> Result<crate::types::StoredPendingChange<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_441)
    }
}

/// Storage entry `Grandpa::NextForced`.
pub struct NextForced;

impl NextForced {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78,
        0xDC, 0x01, 0xD7, 0x81, 0x81, 0x26, 0xBD, 0x9B, 0x30, 0x74, 0x80, 0x3E, 0x91, 0xF4, 0xC9,
        0x1B, 0x59,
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

/// Storage entry `Grandpa::Stalled`.
pub struct Stalled;

impl Stalled {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78,
        0xDC, 0x7D, 0xDD, 0x01, 0x34, 0x61, 0xB7, 0x2C, 0x30, 0x04, 0xF9, 0xC0, 0xCA, 0x3F, 0xAF,
        0x9E, 0xBE,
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
    pub fn decode_value(encoded: &[u8]) -> Result<(u32, u32), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_87)
    }
}

/// Storage entry `Grandpa::CurrentSetId`.
pub struct CurrentSetId;

impl CurrentSetId {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78,
        0xDC, 0x8A, 0x2D, 0x09, 0x46, 0x3E, 0xFF, 0xCC, 0x78, 0xA2, 0x2D, 0x75, 0xB9, 0xCB, 0x87,
        0xDF, 0xFC,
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
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Grandpa::SetIdSession`.
pub struct SetIdSession;

impl SetIdSession {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78,
        0xDC, 0xD4, 0x7C, 0xB8, 0xF5, 0x32, 0x8A, 0xF7, 0x43, 0xDD, 0xFB, 0x36, 0x1E, 0x71, 0x80,
        0xE7, 0xFC,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: u64) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_7(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(key: u64, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_7(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value(encoded: &[u8]) -> Result<u32, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_4)
    }
}

/// Storage entry `Grandpa::Authorities`.
pub struct Authorities;

impl Authorities {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78,
        0xDC, 0x5E, 0x06, 0x21, 0xC4, 0x86, 0x9A, 0xA6, 0x0C, 0x02, 0xBE, 0x9A, 0xDC, 0xC9, 0x8A,
        0x0D, 0x1D,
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
    pub fn decode_value<'a>(
        encoded: &'a [u8],
    ) -> Result<
        crate::cursor::Cursor<'a, (crate::types::SpConsensusGrandpaPublic, u64)>,
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_442)
    }
}
