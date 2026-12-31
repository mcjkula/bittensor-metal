//! Storage entries for pallet `Lending`.

/// Storage entry `Lending::IsShortingEnabled`.
pub struct IsShortingEnabled;

impl IsShortingEnabled {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x65, 0x74, 0xA8, 0xA0, 0xBD, 0x89, 0x82, 0xAD, 0xA1, 0xA8, 0x79, 0x6F, 0xCA, 0x3A,
        0xED, 0x57,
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

/// Storage entry `Lending::IsLongingEnabled`.
pub struct IsLongingEnabled;

impl IsLongingEnabled {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x1D, 0x8D, 0x4D, 0x51, 0x6C, 0x29, 0x41, 0xAC, 0x7C, 0xD1, 0xAD, 0x91, 0x07, 0x25,
        0x14, 0xEE,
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

/// Storage entry `Lending::IsBuyLongingEnabled`.
pub struct IsBuyLongingEnabled;

impl IsBuyLongingEnabled {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x43, 0x49, 0xF1, 0x85, 0x6D, 0x36, 0x2A, 0xF6, 0xAE, 0x8F, 0xF2, 0xFA, 0xB6, 0xA2,
        0x32, 0xD8,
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

/// Storage entry `Lending::ShortFunding`.
pub struct ShortFunding;

impl ShortFunding {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x4A, 0x07, 0xBF, 0x88, 0x84, 0xEF, 0x41, 0xE8, 0xF5, 0x99, 0xFF, 0x73, 0x82, 0x6E,
        0x94, 0xE8,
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
    ) -> Result<crate::types::ShortKind, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_139)
    }
}

/// Storage entry `Lending::ShortYieldPerRootProportion`.
pub struct ShortYieldPerRootProportion;

impl ShortYieldPerRootProportion {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x9C, 0xB7, 0xFA, 0xCA, 0xCE, 0xF4, 0xD3, 0x0D, 0x96, 0x8E, 0x1F, 0x9E, 0xCA, 0xDD,
        0x25, 0x6E,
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

/// Storage entry `Lending::LongYieldPerRootProportion`.
pub struct LongYieldPerRootProportion;

impl LongYieldPerRootProportion {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x2C, 0x16, 0x1D, 0x3F, 0x5B, 0x06, 0xE4, 0x0F, 0xAB, 0xB9, 0xA0, 0x75, 0x52, 0xD8,
        0x86, 0x71,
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

/// Storage entry `Lending::ShortParamsStore`.
pub struct ShortParamsStore;

impl ShortParamsStore {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x93, 0x9F, 0x47, 0xE8, 0xA4, 0xEC, 0x68, 0x0A, 0xBC, 0xFC, 0xEC, 0xC2, 0xA0, 0x66,
        0x0D, 0xF1,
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
    ) -> Result<crate::types::ShortParams, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_136)
    }
}

/// Storage entry `Lending::LongParamsStore`.
pub struct LongParamsStore;

impl LongParamsStore {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xFE, 0x01, 0x11, 0x2B, 0x97, 0xB5, 0xE5, 0xEA, 0xFE, 0xFC, 0x89, 0x4F, 0xEF, 0x41,
        0xD4, 0x72,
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
    ) -> Result<crate::types::LongParams, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_138)
    }
}

/// Storage entry `Lending::LendingParamsStore`.
pub struct LendingParamsStore;

impl LendingParamsStore {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xFA, 0x22, 0x16, 0x36, 0x65, 0x27, 0x70, 0xDE, 0x8B, 0xBB, 0x03, 0xC9, 0x7E, 0x7D,
        0x9D, 0xC9,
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
    ) -> Result<crate::types::LendingParams, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_137)
    }
}

/// Storage entry `Lending::Positions`.
pub struct Positions;

impl Positions {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x9A, 0x4E, 0xA0, 0x59, 0x3D, 0x7F, 0x97, 0x32, 0x3D, 0x94, 0x7A, 0x42, 0xBC, 0x6C,
        0x26, 0x39,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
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
    ) -> Result<crate::types::Position, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_718)
    }
}

/// Storage entry `Lending::ShortFlowOpened`.
pub struct ShortFlowOpened;

impl ShortFlowOpened {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xA3, 0xE0, 0xCD, 0x74, 0x82, 0x21, 0xC6, 0x6E, 0x62, 0x09, 0x81, 0x0A, 0x6D, 0x82,
        0x51, 0xD6,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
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
    ) -> Result<crate::types::SubstrateFixedU128, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_59)
    }
}

/// Storage entry `Lending::LongFlowOpened`.
pub struct LongFlowOpened;

impl LongFlowOpened {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x46, 0x5C, 0x57, 0xA4, 0xDB, 0x3C, 0x04, 0xA4, 0x43, 0x6D, 0xB4, 0xF7, 0x16, 0xDF,
        0x74, 0x6A,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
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
    ) -> Result<crate::types::SubstrateFixedU128, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_59)
    }
}

/// Storage entry `Lending::ShortRootCollateral`.
pub struct ShortRootCollateral;

impl ShortRootCollateral {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x21, 0x88, 0x5A, 0x54, 0x39, 0xBD, 0x7D, 0x72, 0x12, 0x30, 0xC2, 0xE8, 0x20, 0x2A,
        0x5D, 0xBC,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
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
    ) -> Result<crate::types::ShortRootLock, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_721)
    }
}

/// Storage entry `Lending::RootStakeLockedTotal`.
pub struct RootStakeLockedTotal;

impl RootStakeLockedTotal {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x21, 0xE6, 0x4B, 0x6C, 0xF9, 0xE9, 0xC3, 0x58, 0x82, 0x3F, 0x73, 0x81, 0x24, 0x67,
        0x67, 0xA2,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::AccountId32,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::AccountId32,
        key_1: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::ColdkeyRootStakeLockedTotal`.
pub struct ColdkeyRootStakeLockedTotal;

impl ColdkeyRootStakeLockedTotal {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x91, 0x88, 0x54, 0x6A, 0x29, 0x47, 0xF0, 0xEF, 0x93, 0x37, 0xE5, 0x7B, 0x31, 0xF9,
        0x95, 0x8C,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::AccountId32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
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
        key: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::HolderHotkeyUseCount`.
pub struct HolderHotkeyUseCount;

impl HolderHotkeyUseCount {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x7C, 0x0E, 0xE8, 0xA0, 0xB8, 0x1E, 0x51, 0xAD, 0xF2, 0xE8, 0xDF, 0xA2, 0x8F, 0x50,
        0x43, 0xCD,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::AccountId32,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::AccountId32,
        key_1: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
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

/// Storage entry `Lending::LongPositions`.
pub struct LongPositions;

impl LongPositions {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x24, 0xBB, 0x89, 0x18, 0x57, 0x12, 0x15, 0x20, 0xC8, 0x25, 0xE2, 0xD8, 0x72, 0xF7,
        0x1C, 0x52,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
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
    ) -> Result<crate::types::LongPosition, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_722)
    }
}

/// Storage entry `Lending::BuyLongPositions`.
pub struct BuyLongPositions;

impl BuyLongPositions {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xD4, 0xC4, 0x2A, 0x86, 0x29, 0xF4, 0x9B, 0x7A, 0x97, 0x27, 0x9E, 0xD1, 0xF3, 0x8D,
        0xCD, 0x3C,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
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
    ) -> Result<crate::types::LongPosition, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_722)
    }
}

/// Storage entry `Lending::BuyLongLockedCollateral`.
pub struct BuyLongLockedCollateral;

impl BuyLongLockedCollateral {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xAD, 0xCD, 0x97, 0x74, 0x19, 0xDE, 0x99, 0x8F, 0x4D, 0x06, 0xB0, 0x02, 0x09, 0x2A,
        0x45, 0x60,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::NetUid,
        key_1: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_1,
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
    ) -> Result<(crate::types::AccountId32, crate::types::LockState), crate::error::DecodeError>
    {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_725)
    }
}

/// Storage entry `Lending::MaxPositionsPerHolderStore`.
pub struct MaxPositionsPerHolderStore;

impl MaxPositionsPerHolderStore {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xC3, 0xE0, 0x8D, 0x2F, 0x0B, 0xCE, 0x6C, 0xE8, 0xD4, 0x0F, 0x1B, 0x63, 0x23, 0xD6,
        0x1C, 0xA4,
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

/// Storage entry `Lending::HolderPositions`.
pub struct HolderPositions;

impl HolderPositions {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xC1, 0x2F, 0x43, 0x90, 0x4A, 0xDA, 0xE6, 0x96, 0x5E, 0xC4, 0x0B, 0xEA, 0x1B, 0xDE,
        0x54, 0xF7,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::AccountId32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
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
        key: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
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
        crate::cursor::Cursor<'a, (crate::types::Side, crate::types::NetUid)>,
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_726)
    }
}

/// Storage entry `Lending::TotalPositions`.
pub struct TotalPositions;

impl TotalPositions {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xFE, 0xD6, 0x5B, 0x36, 0xF1, 0x5C, 0x97, 0x9B, 0xB6, 0x8C, 0x20, 0x29, 0x30, 0x22,
        0xF2, 0xDC,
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

/// Storage entry `Lending::OpensInBlock`.
pub struct OpensInBlock;

impl OpensInBlock {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x6A, 0x8F, 0x2D, 0x32, 0x23, 0x86, 0x38, 0xD0, 0x04, 0x71, 0x14, 0x2C, 0x13, 0xDF,
        0x62, 0x51,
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
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_89)
    }
}

/// Storage entry `Lending::SyntheticOutstanding`.
pub struct SyntheticOutstanding;

impl SyntheticOutstanding {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x82, 0x77, 0x87, 0xF2, 0x61, 0xE9, 0x14, 0x71, 0x39, 0xFA, 0x2C, 0xAD, 0x5F, 0x3F,
        0x04, 0x30,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::ShortSettlePrice`.
pub struct ShortSettlePrice;

impl ShortSettlePrice {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x92, 0x51, 0x54, 0x2B, 0x06, 0x4D, 0x0C, 0x71, 0x82, 0xBB, 0xDA, 0x65, 0xF2, 0xBB,
        0xC2, 0xC1,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    ) -> Result<crate::types::SubstrateFixedU128, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_59)
    }
}

/// Storage entry `Lending::ShortSettleAlpha`.
pub struct ShortSettleAlpha;

impl ShortSettleAlpha {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xAD, 0x6B, 0x04, 0xE1, 0x03, 0x1B, 0xF7, 0x25, 0xF2, 0xC6, 0xEE, 0x4F, 0x29, 0xFC,
        0x5C, 0xED,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::ShortSlowPrice`.
pub struct ShortSlowPrice;

impl ShortSlowPrice {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x91, 0x31, 0x6F, 0xAA, 0x0A, 0xD2, 0xEA, 0x6D, 0x8A, 0xDB, 0xBE, 0x08, 0xFF, 0x28,
        0xA2, 0x79,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    ) -> Result<crate::types::SubstrateFixedU128, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_59)
    }
}

/// Storage entry `Lending::ResidualAlpha`.
pub struct ResidualAlpha;

impl ResidualAlpha {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x3B, 0xD2, 0xDA, 0x04, 0xA9, 0x4B, 0xEB, 0x32, 0x9E, 0x0A, 0x93, 0xF0, 0xEB, 0x36,
        0xA1, 0x92,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::ShortProceedsTotal`.
pub struct ShortProceedsTotal;

impl ShortProceedsTotal {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x1E, 0x65, 0x01, 0xA2, 0x85, 0x99, 0xEE, 0xAE, 0x95, 0xE9, 0xA7, 0xBD, 0xBB, 0xB5,
        0xC3, 0x6F,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::ShortCapPrincipalTotal`.
pub struct ShortCapPrincipalTotal;

impl ShortCapPrincipalTotal {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x23, 0xD6, 0xDF, 0xA2, 0xAD, 0xF4, 0xFD, 0xDE, 0x9E, 0x1C, 0x94, 0xA7, 0x44, 0xE5,
        0x30, 0xFD,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::ShortLiftTotal`.
pub struct ShortLiftTotal;

impl ShortLiftTotal {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xF7, 0x12, 0xEB, 0x96, 0xAA, 0x95, 0x56, 0x0C, 0xD9, 0x6C, 0x9D, 0x20, 0x35, 0x38,
        0x8C, 0x5D,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::ShortClosedCountedThisBlock`.
pub struct ShortClosedCountedThisBlock;

impl ShortClosedCountedThisBlock {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x40, 0x6D, 0xCF, 0x11, 0x11, 0xBC, 0xB8, 0x14, 0x05, 0xE7, 0xBA, 0x32, 0xEB, 0xD8,
        0xC7, 0xE3,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::LongLiftTotal`.
pub struct LongLiftTotal;

impl LongLiftTotal {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x17, 0xEF, 0x96, 0x91, 0x7B, 0x29, 0xCC, 0xF5, 0x1F, 0x55, 0x20, 0xD9, 0xC6, 0x75,
        0xBF, 0xFF,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::LongCollateralTotal`.
pub struct LongCollateralTotal;

impl LongCollateralTotal {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x4B, 0x25, 0x78, 0xC0, 0x4E, 0x8F, 0x78, 0x9D, 0xAE, 0x43, 0x4C, 0x05, 0x86, 0xB0,
        0x86, 0xF5,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<u64, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_7)
    }
}

/// Storage entry `Lending::DebtIndexes`.
pub struct DebtIndexes;

impl DebtIndexes {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0x6D, 0xC6, 0x98, 0x64, 0x7C, 0x68, 0xE3, 0x3A, 0x5E, 0x4A, 0x1D, 0xA0, 0x49, 0x45,
        0xAD, 0x28,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    ) -> Result<crate::types::DebtIndex, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_730)
    }
}

/// Storage entry `Lending::BlockStartPools`.
pub struct BlockStartPools;

impl BlockStartPools {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xDC, 0xBD, 0x4B, 0xEB, 0xC1, 0xF2, 0xE5, 0x3D, 0x1A, 0x02, 0x4A, 0xB0, 0x95, 0xB7,
        0x2E, 0x80,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::NetUid) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    ) -> Result<crate::types::BlockStartPool, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_731)
    }
}

/// Storage entry `Lending::Schedule`.
pub struct Schedule;

impl Schedule {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xDD, 0x7E, 0xC2, 0x85, 0x45, 0x6A, 0x0F, 0xF6, 0x18, 0xD1, 0xFC, 0xFB, 0xB5, 0x01,
        0xD0, 0x25,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::Lane,
        key_1: [u8; 8],
        key_2: [u8; 8],
        key_3: (crate::types::Side, crate::types::NetUid, crate::types::AccountId32),
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_733(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_160(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_160(
                    &key_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_734(
                    &key_3,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::Lane,
        key_1: [u8; 8],
        key_2: [u8; 8],
        key_3: (crate::types::Side, crate::types::NetUid, crate::types::AccountId32),
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_733(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_160(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_160(
                    &key_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_734(
                    &key_3,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value(encoded: &[u8]) -> Result<(), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_49)
    }
}

/// Storage entry `Lending::ScheduleTicket`.
pub struct ScheduleTicket;

impl ScheduleTicket {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xDD, 0x16, 0xF7, 0xB1, 0x0C, 0xDE, 0x22, 0xD7, 0xF3, 0xF3, 0x5D, 0xE6, 0xFC, 0xD9, 0x54,
        0xEB, 0xCF, 0x20, 0xB7, 0x18, 0x9C, 0xBF, 0xF6, 0x8D, 0xC3, 0x0E, 0x9C, 0x13, 0x20, 0x13,
        0x9F, 0x6F,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::Lane,
        key_1: crate::types::Side,
        key_2: crate::types::NetUid,
        key_3: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_733(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_728(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_3,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(
        key_0: crate::types::Lane,
        key_1: crate::types::Side,
        key_2: crate::types::NetUid,
        key_3: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_733(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_728(
                    &key_1,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_42(
                    &key_2,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_3,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value(encoded: &[u8]) -> Result<([u8; 8], [u8; 8]), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_736)
    }
}
