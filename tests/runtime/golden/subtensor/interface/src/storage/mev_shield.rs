//! Storage entries for pallet `MevShield`.

/// Storage entry `MevShield::CurrentKey`.
pub struct CurrentKey;

impl CurrentKey {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0x33, 0x2A, 0x42, 0xE8, 0x31, 0xA6, 0x79, 0xAA, 0x4C, 0x1B, 0x63, 0xB8, 0x0F, 0x5E,
        0xF4, 0x77,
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
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_418)
    }
}

/// Storage entry `MevShield::PendingKey`.
pub struct PendingKey;

impl PendingKey {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0x2E, 0x93, 0x6F, 0x68, 0xCC, 0xC2, 0x70, 0xA1, 0x15, 0x5B, 0x59, 0x39, 0x70, 0x41,
        0x9E, 0xDD,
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
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_418)
    }
}

/// Storage entry `MevShield::NextKey`.
pub struct NextKey;

impl NextKey {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0x9A, 0xB5, 0x0F, 0x1D, 0x24, 0x5F, 0x13, 0x73, 0xB9, 0x5E, 0x2A, 0x96, 0x5F, 0xA8,
        0x83, 0xAC,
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
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_418)
    }
}

/// Storage entry `MevShield::AuthorKeys`.
pub struct AuthorKeys;

impl AuthorKeys {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0xE2, 0xAF, 0x03, 0x09, 0x2D, 0x28, 0xF4, 0x41, 0x60, 0x63, 0x29, 0xFA, 0xE0, 0xF7,
        0xBD, 0x14,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key: crate::types::PqAuthorityId<'_>,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_36(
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
        key: crate::types::PqAuthorityId<'_>,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_36(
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
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_418)
    }
}

/// Storage entry `MevShield::PendingKeyExpiresAt`.
pub struct PendingKeyExpiresAt;

impl PendingKeyExpiresAt {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0xF1, 0x99, 0x5E, 0xE5, 0xD3, 0xA7, 0x9D, 0xD4, 0xF8, 0x57, 0x6C, 0x9F, 0x7B, 0x2A,
        0x4F, 0x52,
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

/// Storage entry `MevShield::NextKeyExpiresAt`.
pub struct NextKeyExpiresAt;

impl NextKeyExpiresAt {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0x6A, 0xE3, 0x11, 0x58, 0xA0, 0xCB, 0x74, 0xF7, 0x70, 0x75, 0xB3, 0x75, 0x27, 0xB0,
        0x4F, 0x57,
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

/// Storage entry `MevShield::LastAnnouncedBlock`.
pub struct LastAnnouncedBlock;

impl LastAnnouncedBlock {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0x31, 0x32, 0x40, 0xB5, 0x06, 0xF3, 0xF7, 0x1B, 0x7A, 0x80, 0x6E, 0xA4, 0x5C, 0x95,
        0x9E, 0x26,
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

/// Storage entry `MevShield::HasMigrationRun`.
pub struct HasMigrationRun;

impl HasMigrationRun {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0x68, 0x30, 0xAC, 0x12, 0x9E, 0xA8, 0x95, 0x10, 0xA6, 0x86, 0xAD, 0x69, 0x6D, 0xE1,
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

/// Storage entry `MevShield::MaxPendingExtrinsicsLimit`.
pub struct MaxPendingExtrinsicsLimit;

impl MaxPendingExtrinsicsLimit {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0xB2, 0xB7, 0xAB, 0xDF, 0x83, 0xB4, 0x17, 0xD9, 0x57, 0x9E, 0xC7, 0x49, 0xBF, 0x5C,
        0xA6, 0x65,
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

/// Storage entry `MevShield::ExtrinsicLifetime`.
pub struct ExtrinsicLifetime;

impl ExtrinsicLifetime {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0xFD, 0x1A, 0x08, 0x21, 0xCF, 0xA2, 0x61, 0xF7, 0x80, 0x96, 0xDF, 0xEB, 0xC2, 0x2E,
        0x24, 0x48,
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

/// Storage entry `MevShield::OnInitializeWeight`.
pub struct OnInitializeWeight;

impl OnInitializeWeight {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0x0D, 0x8C, 0x98, 0xB0, 0x20, 0xF9, 0x71, 0x47, 0xE3, 0x9F, 0xC6, 0x1C, 0x22, 0xD9,
        0xDC, 0xAD,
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

/// Storage entry `MevShield::MaxExtrinsicWeight`.
pub struct MaxExtrinsicWeight;

impl MaxExtrinsicWeight {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0xE3, 0xD4, 0x7B, 0x30, 0x1D, 0xB1, 0x53, 0x81, 0xE2, 0x0C, 0x9E, 0x39, 0x4C, 0x97,
        0x2D, 0x0E,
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

/// Storage entry `MevShield::PendingExtrinsics`.
pub struct PendingExtrinsics;

impl PendingExtrinsics {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0x84, 0xB2, 0x1B, 0x9C, 0x30, 0xDB, 0x67, 0x60, 0x4B, 0x13, 0x80, 0x71, 0xBF, 0x3D,
        0x3D, 0x9E,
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
    ) -> Result<crate::types::PendingExtrinsic<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_698)
    }
}

/// Storage entry `MevShield::CounterForPendingExtrinsics`.
pub struct CounterForPendingExtrinsics;

impl CounterForPendingExtrinsics {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0x81, 0x73, 0xBB, 0xA2, 0xDF, 0xA2, 0x93, 0x82, 0x52, 0x91, 0x13, 0x6A, 0xB4, 0x7D,
        0x73, 0x65,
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

/// Storage entry `MevShield::NextPendingExtrinsicIndex`.
pub struct NextPendingExtrinsicIndex;

impl NextPendingExtrinsicIndex {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4,
        0x33, 0x54, 0xBC, 0x2E, 0x79, 0x46, 0xCE, 0x56, 0xB7, 0x68, 0xBB, 0x6F, 0x70, 0x78, 0xF7,
        0x2E, 0xE7,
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
