//! Storage entries for pallet `Multisig`.

/// Storage entry `Multisig::Multisigs`.
pub struct Multisigs;

impl Multisigs {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x74, 0x74, 0x44, 0x9C, 0xCA, 0x95, 0xDC, 0x5D, 0x0C, 0x00, 0xE7, 0x17, 0x35, 0xA6, 0xD1,
        0x7D, 0x3C, 0xD1, 0x5A, 0x3F, 0xD6, 0xE0, 0x4E, 0x47, 0xBE, 0xE3, 0x92, 0x2D, 0xBF, 0xA9,
        0x2C, 0x8D,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key_0: crate::types::AccountId32,
        key_1: [u8; 32],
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
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_1(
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
        key_1: [u8; 32],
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
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_1(
                    &key_1,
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
    ) -> Result<crate::types::Multisig<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_596)
    }
}
