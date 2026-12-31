//! Storage entries for pallet `Aura`.

/// Storage entry `Aura::Authorities`.
pub struct Authorities;

impl Authorities {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x57, 0xF8, 0xDC, 0x2F, 0x5A, 0xB0, 0x94, 0x67, 0x89, 0x6F, 0x47, 0x30, 0x0F, 0x04, 0x24,
        0x38, 0x5E, 0x06, 0x21, 0xC4, 0x86, 0x9A, 0xA6, 0x0C, 0x02, 0xBE, 0x9A, 0xDC, 0xC9, 0x8A,
        0x0D, 0x1D,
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
    ) -> Result<crate::cursor::Cursor<'a, crate::types::PqAuthorityId<'a>>, crate::error::DecodeError>
    {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_352)
    }
}

/// Storage entry `Aura::PendingAuthorities`.
pub struct PendingAuthorities;

impl PendingAuthorities {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x57, 0xF8, 0xDC, 0x2F, 0x5A, 0xB0, 0x94, 0x67, 0x89, 0x6F, 0x47, 0x30, 0x0F, 0x04, 0x24,
        0x38, 0x45, 0x47, 0xCB, 0x39, 0xD2, 0xB3, 0xB5, 0xA7, 0xB9, 0x42, 0x8B, 0x60, 0xB5, 0x3E,
        0xA1, 0x4C,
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
    ) -> Result<
        (crate::types::Slot, crate::cursor::Cursor<'a, crate::types::PqAuthorityId<'a>>),
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_472)
    }
}

/// Storage entry `Aura::CurrentSlot`.
pub struct CurrentSlot;

impl CurrentSlot {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x57, 0xF8, 0xDC, 0x2F, 0x5A, 0xB0, 0x94, 0x67, 0x89, 0x6F, 0x47, 0x30, 0x0F, 0x04, 0x24,
        0x38, 0x06, 0x15, 0x5B, 0x3C, 0xD9, 0xA8, 0xC9, 0xE5, 0xE9, 0xA2, 0x3F, 0xD5, 0xDC, 0x13,
        0xA5, 0xED,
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
    pub fn decode_value(encoded: &[u8]) -> Result<crate::types::Slot, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_99)
    }
}
