//! Storage entries for pallet `TransactionFeeParameters`.

/// Storage entry `TransactionFeeParameters::WeightFeePerRefTime`.
pub struct WeightFeePerRefTime;

impl WeightFeePerRefTime {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8E, 0x46, 0x86, 0xD0, 0xAE, 0xD0, 0x75, 0xC7, 0x3F, 0x29, 0x2A, 0x46, 0x31, 0xA5, 0x8F,
        0x89, 0x83, 0xDD, 0xAB, 0xB9, 0xC4, 0x09, 0x64, 0xF0, 0xB0, 0x88, 0x08, 0x59, 0x47, 0xCB,
        0x6E, 0xC0,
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
    ) -> Result<crate::types::Perbill, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_425)
    }
}

/// Storage entry `TransactionFeeParameters::LengthFeePerByte`.
pub struct LengthFeePerByte;

impl LengthFeePerByte {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8E, 0x46, 0x86, 0xD0, 0xAE, 0xD0, 0x75, 0xC7, 0x3F, 0x29, 0x2A, 0x46, 0x31, 0xA5, 0x8F,
        0x89, 0xC8, 0x7E, 0x21, 0xE7, 0xD9, 0xC4, 0x7A, 0x39, 0x26, 0x4E, 0x8B, 0x59, 0x64, 0xAB,
        0xC3, 0x52,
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
    ) -> Result<crate::types::Perbill, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_425)
    }
}

/// Storage entry `TransactionFeeParameters::MinimumFeeMultiplier`.
pub struct MinimumFeeMultiplier;

impl MinimumFeeMultiplier {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8E, 0x46, 0x86, 0xD0, 0xAE, 0xD0, 0x75, 0xC7, 0x3F, 0x29, 0x2A, 0x46, 0x31, 0xA5, 0x8F,
        0x89, 0x74, 0x79, 0x7D, 0xED, 0xB6, 0x91, 0xCB, 0xAC, 0x0F, 0x2A, 0x9E, 0xD9, 0xDF, 0xD8,
        0xDF, 0x13,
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
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_367)
    }
}

/// Storage entry `TransactionFeeParameters::ColdkeySwapCost`.
pub struct ColdkeySwapCost;

impl ColdkeySwapCost {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8E, 0x46, 0x86, 0xD0, 0xAE, 0xD0, 0x75, 0xC7, 0x3F, 0x29, 0x2A, 0x46, 0x31, 0xA5, 0x8F,
        0x89, 0x2E, 0xA9, 0x2D, 0x3D, 0x3A, 0xEC, 0xC6, 0xEC, 0xA6, 0x6A, 0xE7, 0x54, 0xC1, 0x40,
        0x2B, 0x81,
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
    ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
    }
}

/// Storage entry `TransactionFeeParameters::HotkeySwapCost`.
pub struct HotkeySwapCost;

impl HotkeySwapCost {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8E, 0x46, 0x86, 0xD0, 0xAE, 0xD0, 0x75, 0xC7, 0x3F, 0x29, 0x2A, 0x46, 0x31, 0xA5, 0x8F,
        0x89, 0x9F, 0xC8, 0x6B, 0xFD, 0xF5, 0x46, 0x47, 0x33, 0x33, 0xCF, 0x23, 0x83, 0x31, 0xBC,
        0xD9, 0x56,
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
    ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
    }
}
