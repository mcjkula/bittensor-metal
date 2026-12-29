//! Storage entries for pallet `Contracts`.

/// Storage entry `Contracts::PristineCode`.
pub struct PristineCode;

impl PristineCode {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55,
        0x30, 0x4D, 0x6C, 0x2B, 0x03, 0xB9, 0x00, 0x28, 0xF3, 0xBF, 0x40, 0x7E, 0xB4, 0x33, 0xE9,
        0x63, 0x89,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::H256) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    pub fn decode_value<'a>(encoded: &'a [u8]) -> Result<&'a [u8], crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_631)
    }
}

/// Storage entry `Contracts::CodeInfoOf`.
pub struct CodeInfoOf;

impl CodeInfoOf {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55,
        0x30, 0x08, 0x36, 0x29, 0x95, 0x83, 0x41, 0x69, 0x88, 0x5D, 0xE7, 0xF4, 0xFD, 0x67, 0x19,
        0x6E, 0x67,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::H256) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    ) -> Result<crate::types::CodeInfo, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_632)
    }
}

/// Storage entry `Contracts::Nonce`.
pub struct Nonce;

impl Nonce {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55,
        0x30, 0x71, 0x83, 0x68, 0xA0, 0xAC, 0xE3, 0x6E, 0x2B, 0x1B, 0x8B, 0x6D, 0xBD, 0x7F, 0x80,
        0x93, 0xC0,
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

/// Storage entry `Contracts::ContractInfoOf`.
pub struct ContractInfoOf;

impl ContractInfoOf {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55,
        0x30, 0x06, 0x0E, 0x99, 0xE5, 0x37, 0x8E, 0x56, 0x25, 0x37, 0xCF, 0x3B, 0xC9, 0x83, 0xE1,
        0x7B, 0x91,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::AccountId32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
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
            crate::codec::encode_hashed_key(5, sink, |part| {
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
    ) -> Result<crate::types::ContractInfo<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_633)
    }
}

/// Storage entry `Contracts::DeletionQueue`.
pub struct DeletionQueue;

impl DeletionQueue {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55,
        0x30, 0x29, 0x16, 0x21, 0x11, 0xAD, 0x19, 0xEF, 0x14, 0x51, 0x55, 0xEE, 0x55, 0x2A, 0xEF,
        0x2D, 0x11,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: u32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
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
            crate::codec::encode_hashed_key(5, sink, |part| {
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
    pub fn decode_value<'a>(encoded: &'a [u8]) -> Result<&'a [u8], crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_575)
    }
}

/// Storage entry `Contracts::DeletionQueueCounter`.
pub struct DeletionQueueCounter;

impl DeletionQueueCounter {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55,
        0x30, 0x6C, 0xFF, 0xD4, 0x73, 0xB8, 0x28, 0xDD, 0x9D, 0x09, 0x12, 0xB3, 0x7C, 0xB2, 0x33,
        0x9E, 0x79,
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
    ) -> Result<crate::types::DeletionQueueManager, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_638)
    }
}

/// Storage entry `Contracts::MigrationInProgress`.
pub struct MigrationInProgress;

impl MigrationInProgress {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55,
        0x30, 0x1A, 0xCF, 0x9E, 0x4B, 0x18, 0xCF, 0x3F, 0x07, 0x46, 0x72, 0x43, 0x43, 0x91, 0x0A,
        0xD7, 0x24,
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
    pub fn decode_value<'a>(encoded: &'a [u8]) -> Result<&'a [u8], crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_326)
    }
}
