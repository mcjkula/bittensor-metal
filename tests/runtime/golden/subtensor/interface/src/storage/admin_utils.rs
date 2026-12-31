//! Storage entries for pallet `AdminUtils`.

/// Storage entry `AdminUtils::HashedAccountsEnabled`.
pub struct HashedAccountsEnabled;

impl HashedAccountsEnabled {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0x49, 0x13, 0x2E, 0x77, 0x8B, 0x2F, 0xAB, 0xEE, 0x5E, 0xBE, 0xD9, 0x46, 0x9A, 0x95,
        0x61, 0xDA,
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
    pub fn decode_value(encoded: &[u8]) -> Result<bool, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_10)
    }
}

/// Storage entry `AdminUtils::PqAuraFromSlot`.
pub struct PqAuraFromSlot;

impl PqAuraFromSlot {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0x81, 0xD6, 0xFD, 0x35, 0xEA, 0xC6, 0x81, 0x97, 0x1D, 0xB6, 0x2E, 0xBA, 0x6A, 0xE5,
        0x68, 0xF3,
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

/// Storage entry `AdminUtils::PqGrandpaFromSetId`.
pub struct PqGrandpaFromSetId;

impl PqGrandpaFromSetId {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0xF5, 0xA9, 0x15, 0x71, 0xDA, 0x23, 0x5D, 0x9E, 0xC7, 0x3A, 0xDD, 0xB5, 0x07, 0x57,
        0xB0, 0xA0,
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

/// Storage entry `AdminUtils::AuthorityAccount`.
pub struct AuthorityAccount;

impl AuthorityAccount {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0x45, 0x59, 0xC5, 0xEF, 0x51, 0x59, 0x3B, 0x9D, 0x0D, 0x22, 0x54, 0x01, 0xD6, 0x7D,
        0x87, 0x27,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(
        key: crate::types::PqAuthorityId<'_>,
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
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
            crate::codec::encode_hashed_key(2, sink, |part| {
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
    pub fn decode_value(
        encoded: &[u8],
    ) -> Result<crate::types::AccountId32, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_0)
    }
}

/// Storage entry `AdminUtils::PqAuthorityRegistrations`.
pub struct PqAuthorityRegistrations;

impl PqAuthorityRegistrations {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0x36, 0x5E, 0x23, 0xFF, 0x64, 0xC9, 0xCA, 0x93, 0x74, 0x9F, 0xDC, 0x60, 0x25, 0x45,
        0xD8, 0xBC,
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
        crate::cursor::Cursor<'a, crate::types::PqAuthorityRegistration<'a>>,
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_638)
    }
}

/// Storage entry `AdminUtils::PqPreviousActivation`.
pub struct PqPreviousActivation;

impl PqPreviousActivation {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0xCB, 0xF1, 0x29, 0x7F, 0xFC, 0xC6, 0xCD, 0x80, 0x8B, 0xBD, 0x2F, 0xD3, 0xC3, 0x8C,
        0xAD, 0x9D,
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
    ) -> Result<(Option<crate::types::Slot>, Option<u64>), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_641)
    }
}

/// Storage entry `AdminUtils::PendingAuraAccounts`.
pub struct PendingAuraAccounts;

impl PendingAuraAccounts {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0x64, 0xC2, 0x21, 0x85, 0x81, 0x65, 0xB6, 0xE5, 0x23, 0x4B, 0xCD, 0x37, 0x46, 0x46,
        0x93, 0x41,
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
        (
            crate::types::Slot,
            crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, crate::types::AccountId32)>,
        ),
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_643)
    }
}

/// Storage entry `AdminUtils::PendingGrandpaRotation`.
pub struct PendingGrandpaRotation;

impl PendingGrandpaRotation {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0xEC, 0x8A, 0x0A, 0x45, 0x39, 0x2B, 0xAF, 0xCE, 0x4A, 0x83, 0x20, 0x38, 0x4C, 0xFD,
        0x1C, 0x75,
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
        (u32, crate::cursor::Cursor<'a, (crate::types::PqAuthorityId<'a>, u64)>, bool),
        crate::error::DecodeError,
    > {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_647)
    }
}

/// Storage entry `AdminUtils::PrecompileEnable`.
pub struct PrecompileEnable;

impl PrecompileEnable {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0, 0x98,
        0xAD, 0xFA, 0x36, 0x15, 0x30, 0xE7, 0x01, 0x2D, 0x5E, 0xD1, 0x67, 0x97, 0xD4, 0xEC, 0x64,
        0x92, 0x75,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::PrecompileEnum) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_97(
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
        key: crate::types::PrecompileEnum,
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_97(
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
