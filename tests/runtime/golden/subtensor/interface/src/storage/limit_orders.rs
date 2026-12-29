//! Storage entries for pallet `LimitOrders`.

/// Storage entry `LimitOrders::Orders`.
pub struct Orders;

impl Orders {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6, 0xEF,
        0x2E, 0x02, 0x40, 0xFE, 0xBB, 0x38, 0x18, 0xE8, 0x1C, 0x53, 0xCD, 0x22, 0x16, 0xCF, 0x0D,
        0x36, 0x58,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::H256) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_14(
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
        key: crate::types::H256,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_14(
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
    ) -> Result<crate::types::OrderStatus, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_653)
    }
}

/// Storage entry `LimitOrders::ApprovedOrders`.
pub struct ApprovedOrders;

impl ApprovedOrders {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6, 0xEF,
        0x2E, 0x8E, 0x82, 0x64, 0x1D, 0xF7, 0x08, 0x2A, 0x13, 0xB2, 0xCB, 0xF0, 0x9F, 0x9C, 0xE1,
        0x00, 0xB3,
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
    ) -> Result<crate::types::AccountOrderApprovals<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_654)
    }
}

/// Storage entry `LimitOrders::LimitOrdersEnabled`.
pub struct LimitOrdersEnabled;

impl LimitOrdersEnabled {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6, 0xEF,
        0x2E, 0xE7, 0x4C, 0xE0, 0xF7, 0xAD, 0x1C, 0xF0, 0xA3, 0x42, 0xA5, 0xF0, 0xF1, 0x44, 0x2A,
        0xDA, 0xDA,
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

/// Storage entry `LimitOrders::LinkedOutputs`.
pub struct LinkedOutputs;

impl LinkedOutputs {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6, 0xEF,
        0x2E, 0xD2, 0x9D, 0x68, 0xB5, 0x33, 0x3B, 0xF2, 0xF6, 0x4B, 0x8E, 0x9B, 0x7F, 0xE1, 0x92,
        0xBA, 0x5C,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::H256) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_14(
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
        key: crate::types::H256,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_14(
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
    ) -> Result<crate::types::LinkedOutput, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_661)
    }
}

/// Storage entry `LimitOrders::HasMigrationRun`.
pub struct HasMigrationRun;

impl HasMigrationRun {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6, 0xEF,
        0x2E, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69, 0x6D, 0xE1,
        0x31, 0xC4,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: &[u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_575(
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
                crate::codec::encode::encode_type_575(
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
