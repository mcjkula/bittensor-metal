//! Storage entries for pallet `Drand`.

/// Storage entry `Drand::BeaconConfig`.
pub struct BeaconConfig;

impl BeaconConfig {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E,
        0x05, 0x08, 0x19, 0x4C, 0xD5, 0xE8, 0x31, 0x70, 0xF4, 0xEB, 0x38, 0x04, 0x3B, 0x57, 0x70,
        0xAA, 0x61,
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
    ) -> Result<crate::types::BeaconConfiguration<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_374)
    }
}

/// Storage entry `Drand::HasMigrationRun`.
pub struct HasMigrationRun;

impl HasMigrationRun {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E,
        0x05, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69, 0x6D, 0xE1,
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

/// Storage entry `Drand::Pulses`.
pub struct Pulses;

impl Pulses {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E,
        0x05, 0x0D, 0x8E, 0x70, 0xFD, 0x32, 0xBF, 0xB1, 0x63, 0x97, 0x03, 0xF9, 0xA2, 0x3D, 0x15,
        0xB1, 0x5E,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: u64) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_7(
                    &key,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            Ok(())
        })
    }

    /// Encodes the storage key into `out` and returns the bytes written.
    pub fn encode_key_into(key: u64, out: &mut [u8]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_7(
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
    ) -> Result<crate::types::Pulse<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_368)
    }
}

/// Storage entry `Drand::LastStoredRound`.
pub struct LastStoredRound;

impl LastStoredRound {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E,
        0x05, 0x08, 0x7F, 0x3D, 0xD6, 0xE0, 0xCE, 0xDE, 0xD0, 0xE3, 0x88, 0xDD, 0x34, 0xF8, 0x10,
        0xA7, 0x3D,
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

/// Storage entry `Drand::OldestStoredRound`.
pub struct OldestStoredRound;

impl OldestStoredRound {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E,
        0x05, 0xBC, 0x30, 0x94, 0x70, 0x83, 0xDC, 0x3A, 0x2C, 0xB9, 0xEB, 0x93, 0xB9, 0xDB, 0x7C,
        0x6F, 0xBD,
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

/// Storage entry `Drand::NextUnsignedAt`.
pub struct NextUnsignedAt;

impl NextUnsignedAt {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E,
        0x05, 0x49, 0x75, 0x59, 0x1B, 0x7D, 0x2A, 0x09, 0xCD, 0xE4, 0xF1, 0xB1, 0xD9, 0x45, 0x32,
        0x04, 0x66,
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
