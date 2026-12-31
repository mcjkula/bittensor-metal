//! Storage entries for pallet `Swap`.

/// Storage entry `Swap::DefaultFeeRateStore`.
pub struct DefaultFeeRateStore;

impl DefaultFeeRateStore {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D, 0x83,
        0x6E, 0x66, 0xCF, 0x80, 0x18, 0xDA, 0x04, 0x08, 0xA2, 0x6A, 0xD6, 0x17, 0x5D, 0x76, 0x15,
        0x54, 0x36,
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
    pub fn decode_value(encoded: &[u8]) -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_43)
    }
}

/// Storage entry `Swap::FeeRate`.
pub struct FeeRate;

impl FeeRate {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D, 0x83,
        0x6E, 0x9E, 0x11, 0x0C, 0x29, 0x10, 0x62, 0xE3, 0xD2, 0x2E, 0x10, 0xEC, 0x17, 0xC4, 0xE8,
        0x3E, 0xBD,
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
    pub fn decode_value(encoded: &[u8]) -> Result<u16, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_43)
    }
}

/// Storage entry `Swap::SwapBalancer`.
pub struct SwapBalancer;

impl SwapBalancer {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D, 0x83,
        0x6E, 0x81, 0x29, 0xC0, 0x0C, 0x7F, 0x7D, 0xC3, 0x24, 0x2D, 0x3D, 0xF9, 0xCA, 0x23, 0x38,
        0xDC, 0x9A,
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
    ) -> Result<crate::types::Balancer, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_674)
    }
}

/// Storage entry `Swap::PalSwapInitialized`.
pub struct PalSwapInitialized;

impl PalSwapInitialized {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D, 0x83,
        0x6E, 0xBA, 0xEA, 0x60, 0xD8, 0x78, 0x1A, 0x93, 0xA4, 0x95, 0x9E, 0x27, 0x7D, 0xF7, 0x54,
        0x1A, 0x24,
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
    pub fn decode_value(encoded: &[u8]) -> Result<bool, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_10)
    }
}

/// Storage entry `Swap::BalancerTaoReservoir`.
pub struct BalancerTaoReservoir;

impl BalancerTaoReservoir {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D, 0x83,
        0x6E, 0x84, 0xAF, 0x79, 0x15, 0x4D, 0x85, 0x5F, 0xAC, 0x63, 0x2E, 0x03, 0xF2, 0x2D, 0x3F,
        0x0A, 0xA4,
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
    ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
    }
}

/// Storage entry `Swap::BalancerAlphaReservoir`.
pub struct BalancerAlphaReservoir;

impl BalancerAlphaReservoir {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D, 0x83,
        0x6E, 0xA2, 0x1F, 0xA3, 0x31, 0x18, 0xF2, 0x74, 0x11, 0x05, 0xFD, 0x57, 0x1C, 0x0E, 0x95,
        0x86, 0xE9,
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

/// Storage entry `Swap::HasMigrationRun`.
pub struct HasMigrationRun;

impl HasMigrationRun {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D, 0x83,
        0x6E, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69, 0x6D, 0xE1,
        0x31, 0xC4,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: &[u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_612(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(key: &[u8], out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_612(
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

/// Storage entry `Swap::ScrapReservoirAlpha`.
pub struct ScrapReservoirAlpha;

impl ScrapReservoirAlpha {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D, 0x83,
        0x6E, 0xA9, 0x4C, 0xC2, 0xC4, 0x54, 0x09, 0x97, 0x1F, 0x9A, 0xB2, 0x46, 0x2B, 0xF5, 0x04,
        0x57, 0x97,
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
