//! Storage entries for pallet `SafeMode`.

/// Storage entry `SafeMode::EnteredUntil`.
pub struct EnteredUntil;

impl EnteredUntil {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xF3, 0x5B, 0x44, 0x95, 0x1B, 0x86, 0x06, 0x9D, 0x92, 0x73, 0xA9, 0x61, 0xF1, 0xE3, 0xFB,
        0xEB, 0x1F, 0xD1, 0xAE, 0x5C, 0x7C, 0x15, 0x44, 0x3B, 0xED, 0xF0, 0x31, 0x1E, 0x15, 0x1A,
        0x2A, 0x4A,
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

/// Storage entry `SafeMode::Deposits`.
pub struct Deposits;

impl Deposits {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xF3, 0x5B, 0x44, 0x95, 0x1B, 0x86, 0x06, 0x9D, 0x92, 0x73, 0xA9, 0x61, 0xF1, 0xE3, 0xFB,
        0xEB, 0x74, 0xA6, 0x14, 0xDB, 0x80, 0x21, 0xC6, 0xBD, 0x0A, 0x02, 0x8A, 0xAF, 0xDF, 0x29,
        0xDD, 0x08,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::AccountId32,
        key_1: u32,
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
                crate::codec::encode::encode_type_4(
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
        key_1: u32,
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
                crate::codec::encode::encode_type_4(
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
