//! Storage entries for pallet `BaseFee`.

/// Storage entry `BaseFee::BaseFeePerGas`.
pub struct BaseFeePerGas;

impl BaseFeePerGas {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xC1, 0xFE, 0xF3, 0xB7, 0x20, 0x7C, 0x11, 0xA5, 0x2D, 0xF1, 0x3C, 0x12, 0x88, 0x4E, 0x77,
        0x26, 0x38, 0x64, 0xAD, 0xE2, 0x43, 0xC6, 0x42, 0x79, 0x3E, 0xBC, 0xFE, 0x9E, 0x16, 0xF4,
        0x54, 0xCA,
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
    pub fn decode_value(encoded: &[u8]) -> Result<crate::types::U256, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_111)
    }
}

/// Storage entry `BaseFee::Elasticity`.
pub struct Elasticity;

impl Elasticity {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xC1, 0xFE, 0xF3, 0xB7, 0x20, 0x7C, 0x11, 0xA5, 0x2D, 0xF1, 0x3C, 0x12, 0x88, 0x4E, 0x77,
        0x26, 0x09, 0xBC, 0x3A, 0x1E, 0x53, 0x2C, 0x9C, 0xB8, 0x5D, 0x57, 0xFE, 0xED, 0x02, 0xCB,
        0xFF, 0x8E,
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
    ) -> Result<crate::types::Permill, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_113)
    }
}
