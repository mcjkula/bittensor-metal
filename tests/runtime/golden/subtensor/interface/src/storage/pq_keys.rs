//! Storage entries for pallet `PqKeys`.

/// Storage entry `PqKeys::PqKeyOf`.
pub struct PqKeyOf;

impl PqKeyOf {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0xA8, 0x95, 0x82, 0xA2, 0x8B, 0x50, 0x7F, 0xE5, 0x93, 0x08, 0xB0, 0x1B, 0x4B, 0x9A,
        0x9B, 0x61,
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
    ) -> Result<crate::types::BoundPqKey<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_715)
    }
}

/// Storage entry `PqKeys::PqKeyOfH160`.
pub struct PqKeyOfH160;

impl PqKeyOfH160 {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0x6C, 0xCA, 0x5B, 0xC5, 0xB9, 0x13, 0xEF, 0xDB, 0x23, 0x46, 0x87, 0xA3, 0xCA, 0x15,
        0x91, 0x8D,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::H160) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_55(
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
        key: crate::types::H160,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_55(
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
    ) -> Result<crate::types::BoundPqKey<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_715)
    }
}

/// Storage entry `PqKeys::PqCommitmentOf`.
pub struct PqCommitmentOf;

impl PqCommitmentOf {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0xE5, 0x60, 0x04, 0xD3, 0x25, 0x64, 0x36, 0x64, 0xDE, 0x5C, 0x50, 0x00, 0x5E, 0x34,
        0x3A, 0x54,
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
    pub fn decode_value(
        encoded: &[u8],
    ) -> Result<crate::types::KeyCommitment, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_132)
    }
}

/// Storage entry `PqKeys::PqCommitmentOfH160`.
pub struct PqCommitmentOfH160;

impl PqCommitmentOfH160 {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0x1A, 0x1F, 0x6F, 0x6E, 0x23, 0x66, 0x4C, 0x1E, 0xB8, 0xAF, 0x0B, 0x29, 0x11, 0x85,
        0xCF, 0x16,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::H160) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_55(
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
        key: crate::types::H160,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_55(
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
    ) -> Result<crate::types::KeyCommitment, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_132)
    }
}

/// Storage entry `PqKeys::PqCommitmentAccountOfH160`.
pub struct PqCommitmentAccountOfH160;

impl PqCommitmentAccountOfH160 {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0x56, 0x90, 0x14, 0x73, 0x3B, 0x77, 0x6E, 0xB2, 0x46, 0x0C, 0x46, 0x77, 0x52, 0x89,
        0x7A, 0xD3,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::H160) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_55(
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
        key: crate::types::H160,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_55(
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
    ) -> Result<crate::types::AccountId32, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_0)
    }
}

/// Storage entry `PqKeys::PqCommitmentH160OfAccount`.
pub struct PqCommitmentH160OfAccount;

impl PqCommitmentH160OfAccount {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0xB0, 0x77, 0x76, 0x6C, 0xE9, 0x5E, 0xC4, 0x7D, 0x08, 0xCB, 0x7C, 0xED, 0xF0, 0x81,
        0xEB, 0xA6,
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
    pub fn decode_value(encoded: &[u8]) -> Result<crate::types::H160, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_55)
    }
}

/// Storage entry `PqKeys::CommitmentIndexRepair`.
pub struct CommitmentIndexRepair;

impl CommitmentIndexRepair {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0x9C, 0x50, 0x60, 0x00, 0x24, 0xAA, 0x33, 0xDD, 0x8D, 0x45, 0xBB, 0xE9, 0x74, 0x60,
        0x83, 0xC5,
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
    ) -> Result<Option<crate::types::H160>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_653)
    }
}

/// Storage entry `PqKeys::BindingH160OfAccount`.
pub struct BindingH160OfAccount;

impl BindingH160OfAccount {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0xB5, 0xC1, 0xD9, 0x7B, 0xEF, 0x0C, 0x49, 0x0A, 0x5B, 0xBD, 0x56, 0x90, 0x3D, 0xA2,
        0xF2, 0x1D,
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
    pub fn decode_value(encoded: &[u8]) -> Result<crate::types::H160, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_55)
    }
}

/// Storage entry `PqKeys::BindingIndexProgress`.
pub struct BindingIndexProgress;

impl BindingIndexProgress {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0xF8, 0x3F, 0x5E, 0xB8, 0x16, 0x64, 0x31, 0x38, 0x28, 0x57, 0x71, 0x0E, 0x7F, 0x22,
        0xC0, 0x7F,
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
    ) -> Result<crate::types::H160IndexProgress, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_716)
    }
}

/// Storage entry `PqKeys::EcFrozen`.
pub struct EcFrozen;

impl EcFrozen {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0x7F, 0x02, 0x9E, 0x75, 0x91, 0xD5, 0xD4, 0x75, 0x07, 0x16, 0x5E, 0x49, 0xE1, 0xAF,
        0x57, 0x95,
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

/// Storage entry `PqKeys::MigrationsThisBlock`.
pub struct MigrationsThisBlock;

impl MigrationsThisBlock {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0xD2, 0xD0, 0x34, 0x53, 0xFB, 0xF7, 0xDC, 0xDD, 0x8F, 0x73, 0xB9, 0x5E, 0xAA, 0x79,
        0x0F, 0xAD,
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

/// Storage entry `PqKeys::MigrationsBlockNumber`.
pub struct MigrationsBlockNumber;

impl MigrationsBlockNumber {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0xA5, 0xEF, 0x25, 0x2B, 0x14, 0x4A, 0xBE, 0xAC, 0x55, 0x8F, 0xBC, 0xC0, 0x1C, 0xBD,
        0x42, 0xE9,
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

/// Storage entry `PqKeys::MigratedAccounts`.
pub struct MigratedAccounts;

impl MigratedAccounts {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0x60, 0x4D, 0xBD, 0x5B, 0x17, 0x3D, 0x09, 0xDB, 0x7C, 0x12, 0xFD, 0xD3, 0x5B, 0x75,
        0x76, 0x24,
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
    pub fn decode_value(encoded: &[u8]) -> Result<(), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_49)
    }
}

/// Storage entry `PqKeys::MigratedH160`.
pub struct MigratedH160;

impl MigratedH160 {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x8B, 0xFF, 0xAF, 0x71, 0xBB, 0x00, 0x5C, 0x92, 0x5B, 0x13, 0x1C, 0xAF, 0x0D, 0x15, 0x6C,
        0xB6, 0xB5, 0x20, 0x94, 0x97, 0x72, 0x19, 0x18, 0xBB, 0xE0, 0x30, 0x07, 0xDC, 0x99, 0xD3,
        0x63, 0x7B,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::H160) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_55(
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
        key: crate::types::H160,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_55(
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
    ) -> Result<crate::types::AccountId32, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_0)
    }
}
