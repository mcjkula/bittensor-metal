//! Storage entries for pallet `AdminUtils`.

/// Storage entry `AdminUtils::HashedAccountsEnabled`.
pub struct HashedAccountsEnabled;

impl HashedAccountsEnabled {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0x49, 0x13, 0x2E, 0x77, 0x8B, 0x2F, 0xAB, 0xEE, 0x5E, 0xBE, 0xD9, 0x46, 0x9A, 0x95,
        0x61, 0xDA,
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

/// Storage entry `AdminUtils::PrecompileEnable`.
pub struct PrecompileEnable;

impl PrecompileEnable {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0xFA, 0x36, 0x15, 0x30, 0xE7, 0x01, 0x2D, 0x5E, 0xD1, 0x67, 0x97, 0xD4, 0xEC, 0x64,
        0x92, 0x75,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::PrecompileEnum) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_95(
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
        key: crate::types::PrecompileEnum,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_95(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value(encoded: &[u8]) -> Result<bool, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_10)
    }
}
