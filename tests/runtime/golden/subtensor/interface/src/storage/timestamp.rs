//! Storage entries for pallet `Timestamp`.

/// Storage entry `Timestamp::Now`.
pub struct Now;

impl Now {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xF0, 0xC3, 0x65, 0xC3, 0xCF, 0x59, 0xD6, 0x71, 0xEB, 0x72, 0xDA, 0x0E, 0x7A, 0x41, 0x13,
        0xC4, 0x9F, 0x1F, 0x05, 0x15, 0xF4, 0x62, 0xCD, 0xCF, 0x84, 0xE0, 0xF1, 0xD6, 0x04, 0x5D,
        0xFC, 0xBB,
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

/// Storage entry `Timestamp::DidUpdate`.
pub struct DidUpdate;

impl DidUpdate {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xF0, 0xC3, 0x65, 0xC3, 0xCF, 0x59, 0xD6, 0x71, 0xEB, 0x72, 0xDA, 0x0E, 0x7A, 0x41, 0x13,
        0xC4, 0xBB, 0xD1, 0x08, 0xC4, 0x89, 0x99, 0x64, 0xF7, 0x07, 0xFD, 0xAF, 0xFB, 0x82, 0x63,
        0x60, 0x65,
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
    pub fn decode_value(encoded: &[u8]) -> Result<bool, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_10)
    }
}
