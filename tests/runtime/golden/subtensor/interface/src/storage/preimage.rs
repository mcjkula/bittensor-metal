//! Storage entries for pallet `Preimage`.

/// Storage entry `Preimage::StatusFor`.
pub struct StatusFor;

impl StatusFor {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xD8, 0xF3, 0x14, 0xB7, 0xF4, 0xE6, 0xB0, 0x95, 0xF0, 0xF8, 0xEE, 0x46, 0x56, 0xA4, 0x48,
        0x25, 0x55, 0xB1, 0xAE, 0x8E, 0xCE, 0xD5, 0x52, 0x2F, 0x3C, 0x40, 0x49, 0xBC, 0x84, 0xED,
        0xA4, 0xA8,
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
    ) -> Result<crate::types::OldRequestStatus, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_599)
    }
}

/// Storage entry `Preimage::RequestStatusFor`.
pub struct RequestStatusFor;

impl RequestStatusFor {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xD8, 0xF3, 0x14, 0xB7, 0xF4, 0xE6, 0xB0, 0x95, 0xF0, 0xF8, 0xEE, 0x46, 0x56, 0xA4, 0x48,
        0x25, 0x50, 0x2C, 0x26, 0x0D, 0x5B, 0xBB, 0x45, 0x25, 0xCA, 0x0C, 0xED, 0x5C, 0xD9, 0x43,
        0x52, 0x40,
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
    ) -> Result<crate::types::RequestStatus, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_601)
    }
}

/// Storage entry `Preimage::PreimageFor`.
pub struct PreimageFor;

impl PreimageFor {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xD8, 0xF3, 0x14, 0xB7, 0xF4, 0xE6, 0xB0, 0x95, 0xF0, 0xF8, 0xEE, 0x46, 0x56, 0xA4, 0x48,
        0x25, 0x7C, 0x7D, 0xDA, 0x85, 0xC9, 0xC2, 0x97, 0x99, 0x9F, 0xD0, 0x22, 0x15, 0xE8, 0xC8,
        0xF9, 0xDE,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: (crate::types::H256, u32)) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_605(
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
        key: (crate::types::H256, u32),
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(6, sink, |part| {
                crate::codec::encode::encode_type_605(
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
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_606)
    }
}
