//! Storage entries for pallet `Proxy`.

/// Storage entry `Proxy::Proxies`.
pub struct Proxies;

impl Proxies {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF, 0xA3,
        0x23, 0x1D, 0x88, 0x5D, 0xCF, 0xB2, 0x77, 0xF1, 0x85, 0xF2, 0xD8, 0xE6, 0x2A, 0x5F, 0x29,
        0x0C, 0x85,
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
    ) -> Result<
        (crate::cursor::Cursor<'a, crate::types::ProxyDefinition>, crate::types::TaoBalance),
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_616)
    }
}

/// Storage entry `Proxy::Announcements`.
pub struct Announcements;

impl Announcements {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF, 0xA3,
        0x23, 0xA2, 0x0A, 0x5B, 0x2F, 0x6B, 0x19, 0xA8, 0x8C, 0xF2, 0x2A, 0x45, 0xD8, 0x69, 0xC2,
        0xBC, 0x1B,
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
    ) -> Result<
        (crate::cursor::Cursor<'a, crate::types::Announcement>, crate::types::TaoBalance),
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_620)
    }
}

/// Storage entry `Proxy::AnnouncementValidFrom`.
pub struct AnnouncementValidFrom;

impl AnnouncementValidFrom {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF, 0xA3,
        0x23, 0x27, 0x89, 0xFA, 0x2D, 0x9E, 0xCE, 0x5B, 0x39, 0xD9, 0x0C, 0xAF, 0x60, 0xBF, 0x1E,
        0x7E, 0x78,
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

/// Storage entry `Proxy::LastCallResult`.
pub struct LastCallResult;

impl LastCallResult {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF, 0xA3,
        0x23, 0x41, 0x9E, 0xCF, 0xC7, 0x3E, 0x23, 0xBF, 0x9E, 0x98, 0x55, 0x14, 0x8D, 0x02, 0x7F,
        0x4D, 0x21,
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
    pub fn decode_value(
        encoded: &[u8],
    ) -> Result<Result<(), crate::types::DispatchError>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_48)
    }
}

/// Storage entry `Proxy::RealPaysFeeConsentV1`.
pub struct RealPaysFeeConsentV1;

impl RealPaysFeeConsentV1 {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF, 0xA3,
        0x23, 0x57, 0xB0, 0xA8, 0xCF, 0xCF, 0x87, 0xDB, 0xBF, 0xE0, 0xD8, 0x1F, 0x9D, 0xCA, 0x75,
        0xEA, 0x34,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::AccountId32,
        key_1: crate::types::AccountId32,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(5, sink, |part| {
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
            crate::codec::encode_hashed_key(5, sink, |part| {
                crate::codec::encode::encode_type_0(
                    &key_0,
                    bittensor_metadata::depth::Depth::ROOT,
                    part,
                )
            })?;
            crate::codec::encode_hashed_key(5, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<(), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_49)
    }
}
