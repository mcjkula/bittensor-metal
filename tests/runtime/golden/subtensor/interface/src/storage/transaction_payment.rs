//! Storage entries for pallet `TransactionPayment`.

/// Storage entry `TransactionPayment::NextFeeMultiplier`.
pub struct NextFeeMultiplier;

impl NextFeeMultiplier {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3F, 0x14, 0x67, 0xA0, 0x96, 0xBC, 0xD7, 0x1A, 0x5B, 0x6A, 0x0C, 0x81, 0x55, 0xE2, 0x08,
        0x10, 0x3F, 0x2E, 0xDF, 0x3B, 0xDF, 0x38, 0x1D, 0xEB, 0xE3, 0x31, 0xAB, 0x74, 0x46, 0xAD,
        0xDF, 0xDC,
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
    ) -> Result<crate::types::FixedPointFixedU128, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_463)
    }
}

/// Storage entry `TransactionPayment::StorageVersion`.
pub struct StorageVersion;

impl StorageVersion {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3F, 0x14, 0x67, 0xA0, 0x96, 0xBC, 0xD7, 0x1A, 0x5B, 0x6A, 0x0C, 0x81, 0x55, 0xE2, 0x08,
        0x10, 0x30, 0x8C, 0xE9, 0x61, 0x5D, 0xE0, 0x77, 0x5A, 0x82, 0xF8, 0xA9, 0x4D, 0xC3, 0xD2,
        0x85, 0xA1,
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
    ) -> Result<crate::types::Releases, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_464)
    }
}
