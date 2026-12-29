//! Storage entries for pallet `Sudo`.

/// Storage entry `Sudo::Key`.
pub struct Key;

impl Key {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x5C, 0x0D, 0x11, 0x76, 0xA5, 0x68, 0xC1, 0xF9, 0x29, 0x44, 0x34, 0x0D, 0xBF, 0xED, 0x9E,
        0x9C, 0x53, 0x0E, 0xBC, 0xA7, 0x03, 0xC8, 0x59, 0x10, 0xE7, 0x16, 0x4C, 0xB7, 0xD1, 0xC9,
        0xE4, 0x7B,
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
    ) -> Result<crate::types::AccountId32, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_0)
    }
}
