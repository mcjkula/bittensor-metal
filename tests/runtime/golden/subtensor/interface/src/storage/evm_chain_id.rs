//! Storage entries for pallet `EVMChainId`.

/// Storage entry `EVMChainId::ChainId`.
pub struct ChainId;

impl ChainId {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x0F, 0x63, 0x42, 0xBE, 0x23, 0x14, 0x8B, 0x1F, 0xEC, 0xB2, 0x83, 0x22, 0xDC, 0xB3, 0x0A,
        0xEF, 0xD8, 0xB4, 0x51, 0x9D, 0x4A, 0xCE, 0xB8, 0x07, 0x3D, 0xBA, 0xFF, 0xDE, 0x1E, 0xEF,
        0x0D, 0x79,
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
