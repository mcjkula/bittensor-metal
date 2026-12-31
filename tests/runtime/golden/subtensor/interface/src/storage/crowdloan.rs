//! Storage entries for pallet `Crowdloan`.

/// Storage entry `Crowdloan::Crowdloans`.
pub struct Crowdloans;

impl Crowdloans {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C, 0xD8,
        0x02, 0xA2, 0xCB, 0x00, 0x9A, 0x4B, 0x2E, 0x5C, 0x08, 0x8B, 0xA7, 0xEF, 0x19, 0x6E, 0xD5,
        0x02, 0x06,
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
    pub fn decode_value<'a>(
        encoded: &'a [u8],
    ) -> Result<crate::types::CrowdloanInfo<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_671)
    }
}

/// Storage entry `Crowdloan::NextCrowdloanId`.
pub struct NextCrowdloanId;

impl NextCrowdloanId {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C, 0xD8,
        0x02, 0x61, 0xD5, 0xAA, 0x74, 0x8B, 0xA0, 0x47, 0x4D, 0x9C, 0x1F, 0x5C, 0xEC, 0x64, 0xE0,
        0xE4, 0x99,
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

/// Storage entry `Crowdloan::Contributions`.
pub struct Contributions;

impl Contributions {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C, 0xD8,
        0x02, 0x4A, 0x14, 0xCB, 0xA4, 0x84, 0x67, 0x29, 0x10, 0xBD, 0xA1, 0xDE, 0x48, 0xA2, 0xC7,
        0x23, 0x27,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: u32,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_4(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
        key_0: u32,
        key_1: crate::types::AccountId32,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_4(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(6, sink, |part| {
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
    ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
    }
}

/// Storage entry `Crowdloan::MaxContributions`.
pub struct MaxContributions;

impl MaxContributions {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C, 0xD8,
        0x02, 0xE4, 0x8A, 0x32, 0x57, 0x13, 0xCE, 0x0E, 0x8C, 0xF9, 0xE9, 0xD9, 0x94, 0x21, 0xEB,
        0x01, 0x4F,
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
    pub fn decode_value(
        encoded: &[u8],
    ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
    }
}

/// Storage entry `Crowdloan::CurrentCrowdloanId`.
pub struct CurrentCrowdloanId;

impl CurrentCrowdloanId {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C, 0xD8,
        0x02, 0x5D, 0x6D, 0x50, 0xE9, 0x1E, 0x6F, 0xD9, 0xE0, 0x85, 0x6B, 0x65, 0xC3, 0xB6, 0xEA,
        0x7C, 0x22,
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

/// Storage entry `Crowdloan::HasMigrationRun`.
pub struct HasMigrationRun;

impl HasMigrationRun {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C, 0xD8,
        0x02, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69, 0x6D, 0xE1,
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

/// Storage entry `Crowdloan::PreimageOwned`.
pub struct PreimageOwned;

impl PreimageOwned {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x3D, 0x9C, 0xAD, 0x2B, 0xAF, 0x70, 0x2E, 0x20, 0xB1, 0x36, 0xF4, 0xC8, 0x90, 0x0C, 0xD8,
        0x02, 0xC2, 0x6C, 0xB7, 0xD7, 0xDF, 0x4C, 0x84, 0x36, 0x36, 0x63, 0xDE, 0x4F, 0x32, 0x55,
        0x4A, 0x86,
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
    pub fn decode_value(encoded: &[u8]) -> Result<(), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_49)
    }
}
