//! Storage entries for pallet `Ethereum`.

/// Storage entry `Ethereum::Pending`.
pub struct Pending;

impl Pending {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E,
        0x25, 0xF3, 0xA6, 0x12, 0xD5, 0x3A, 0xF4, 0xD3, 0xE1, 0x43, 0x69, 0xF0, 0x2B, 0x54, 0xC7,
        0xCA, 0x4F,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: u32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_4(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(key: u32, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_4(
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
        (
            crate::types::TransactionV3View<'a>,
            crate::types::TransactionStatus<'a>,
            crate::types::ReceiptV4<'a>,
        ),
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_651)
    }
}

/// Storage entry `Ethereum::CounterForPending`.
pub struct CounterForPending;

impl CounterForPending {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E,
        0x25, 0xB6, 0xC6, 0x18, 0x46, 0xD8, 0x7D, 0x45, 0x5A, 0x92, 0xDE, 0x07, 0xF4, 0xCE, 0x34,
        0xC1, 0x60,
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

/// Storage entry `Ethereum::CurrentBlock`.
pub struct CurrentBlock;

impl CurrentBlock {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E,
        0x25, 0xC8, 0xC1, 0x56, 0xF8, 0x16, 0x4E, 0x04, 0x65, 0xC7, 0x4B, 0x89, 0x72, 0xEA, 0x68,
        0xB4, 0xB3,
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
    ) -> Result<crate::types::EthereumBlock<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_659)
    }
}

/// Storage entry `Ethereum::CurrentReceipts`.
pub struct CurrentReceipts;

impl CurrentReceipts {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E,
        0x25, 0xB1, 0xEF, 0x0B, 0x10, 0x89, 0x28, 0xF2, 0xA3, 0xC1, 0x49, 0x72, 0x8B, 0xBD, 0x19,
        0xFB, 0x48,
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
    ) -> Result<crate::cursor::Cursor<'a, crate::types::ReceiptV4<'a>>, crate::error::DecodeError>
    {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_664)
    }
}

/// Storage entry `Ethereum::CurrentTransactionStatuses`.
pub struct CurrentTransactionStatuses;

impl CurrentTransactionStatuses {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E,
        0x25, 0x82, 0xFB, 0xCE, 0x23, 0x62, 0x36, 0xC6, 0x3B, 0x34, 0x35, 0x10, 0x52, 0xF9, 0x6F,
        0x67, 0x51,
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
        crate::cursor::Cursor<'a, crate::types::TransactionStatus<'a>>,
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_665)
    }
}

/// Storage entry `Ethereum::BlockHash`.
pub struct BlockHash;

impl BlockHash {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E,
        0x25, 0xA4, 0x47, 0x04, 0xB5, 0x68, 0xD2, 0x16, 0x67, 0x35, 0x6A, 0x5A, 0x05, 0x0C, 0x11,
        0x87, 0x46,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::U256) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_114(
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
        key: crate::types::U256,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_114(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Decodes a stored value from its SCALE wire bytes.
    pub fn decode_value(encoded: &[u8]) -> Result<crate::types::H256, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_14)
    }
}
