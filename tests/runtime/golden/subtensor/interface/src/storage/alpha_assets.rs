//! Storage entries for pallet `AlphaAssets`.

/// Storage entry `AlphaAssets::TotalAlphaIssuance`.
pub struct TotalAlphaIssuance;

impl TotalAlphaIssuance {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x22, 0x67, 0x5D, 0x5B, 0x0C, 0x6B, 0xB3, 0x5F, 0x89, 0x2F, 0x28, 0xED, 0x2A, 0x46, 0x2A,
        0xFD, 0xA7, 0x75, 0x76, 0x69, 0xC6, 0x22, 0xFB, 0xCF, 0xB4, 0xF6, 0x0A, 0xEC, 0x18, 0xBC,
        0x82, 0x1C,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_42(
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
        key: crate::types::NetUid,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_42(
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
    ) -> Result<crate::types::AlphaBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_44)
    }
}

/// Storage entry `AlphaAssets::AlphaBurned`.
pub struct AlphaBurned;

impl AlphaBurned {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x22, 0x67, 0x5D, 0x5B, 0x0C, 0x6B, 0xB3, 0x5F, 0x89, 0x2F, 0x28, 0xED, 0x2A, 0x46, 0x2A,
        0xFD, 0xA5, 0x74, 0x7A, 0x0C, 0x54, 0xD7, 0xC3, 0xC3, 0x6F, 0xA9, 0x30, 0xAE, 0xA9, 0x35,
        0xE1, 0x51,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_42(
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
        key: crate::types::NetUid,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_42(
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
    ) -> Result<crate::types::AlphaBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_44)
    }
}

/// Storage entry `AlphaAssets::AlphaRecycled`.
pub struct AlphaRecycled;

impl AlphaRecycled {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x22, 0x67, 0x5D, 0x5B, 0x0C, 0x6B, 0xB3, 0x5F, 0x89, 0x2F, 0x28, 0xED, 0x2A, 0x46, 0x2A,
        0xFD, 0x90, 0x7F, 0x8D, 0xF2, 0x49, 0x83, 0x72, 0xEF, 0x43, 0x9C, 0x86, 0x05, 0x0E, 0x8C,
        0xDB, 0xB5,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_42(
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
        key: crate::types::NetUid,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_42(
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
    ) -> Result<crate::types::AlphaBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_44)
    }
}
