//! Storage entries for pallet `RandomnessCollectiveFlip`.

/// Storage entry `RandomnessCollectiveFlip::RandomMaterial`.
pub struct RandomMaterial;

impl RandomMaterial {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xBD, 0x2A, 0x52, 0x93, 0x79, 0x47, 0x50, 0x88, 0xD3, 0xE2, 0x9A, 0x91, 0x8C, 0xD4, 0x78,
        0x72, 0x1A, 0x39, 0xEC, 0x76, 0x7B, 0xD5, 0x26, 0x91, 0x11, 0xE6, 0x49, 0x2A, 0x16, 0x75,
        0x70, 0x2A,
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
    ) -> Result<crate::cursor::Cursor<'a, crate::types::H256>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_471)
    }
}
