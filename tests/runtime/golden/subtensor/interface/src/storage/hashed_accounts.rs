//! Storage entries for pallet `HashedAccounts`.

/// Storage entry `HashedAccounts::HashedAccountRegistrationDeposit`.
pub struct HashedAccountRegistrationDeposit;

impl HashedAccountRegistrationDeposit {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91,
        0x70, 0xBF, 0xB0, 0x25, 0x13, 0xEB, 0x8E, 0x89, 0xAF, 0xFC, 0xE2, 0x41, 0xE5, 0x33, 0x87,
        0xC8, 0x2E,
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
    ) -> Result<crate::types::TaoBalance, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_6)
    }
}

/// Storage entry `HashedAccounts::Accounts`.
pub struct Accounts;

impl Accounts {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91,
        0x70, 0x8E, 0xE7, 0x41, 0x8A, 0x65, 0x31, 0x17, 0x3D, 0x60, 0xD1, 0xF6, 0xA8, 0x2D, 0x8F,
        0x4D, 0x51,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::AccountId32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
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
            crate::codec::encode_hashed_key(2, sink, |part| {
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
    ) -> Result<crate::types::AccountRecord, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_710)
    }
}

/// Storage entry `HashedAccounts::EvmAliases`.
pub struct EvmAliases;

impl EvmAliases {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91,
        0x70, 0x7F, 0x2C, 0x3D, 0x88, 0x44, 0xCF, 0x5F, 0x80, 0x61, 0xDA, 0xBE, 0x50, 0x00, 0x0F,
        0x60, 0xE2,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: [u8; 20]) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_56(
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
        key: [u8; 20],
        out: &mut [u8],
    ) -> Result<usize, crate::error::EncodeError> {
        crate::codec::publish(out, |sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
                crate::codec::encode::encode_type_56(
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

/// Storage entry `HashedAccounts::MlDsaAccounts`.
pub struct MlDsaAccounts;

impl MlDsaAccounts {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91,
        0x70, 0x63, 0xEC, 0x15, 0xF3, 0x59, 0xDA, 0x65, 0x3F, 0x93, 0xF5, 0xC0, 0x8B, 0x8E, 0x85,
        0x5B, 0x36,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::AccountId32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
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
            crate::codec::encode_hashed_key(2, sink, |part| {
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
    ) -> Result<crate::types::MlDsaAccountRecord, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_711)
    }
}

/// Storage entry `HashedAccounts::RegistrationSponsor`.
pub struct RegistrationSponsor;

impl RegistrationSponsor {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91,
        0x70, 0x7A, 0x3F, 0x0A, 0xC6, 0x0D, 0x2B, 0x84, 0xF3, 0x22, 0xD2, 0x87, 0x12, 0xEB, 0x56,
        0x7B, 0x9B,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::AccountId32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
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
            crate::codec::encode_hashed_key(2, sink, |part| {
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
    ) -> Result<crate::types::AccountId32, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_0)
    }
}

/// Storage entry `HashedAccounts::DerivedAuthorities`.
pub struct DerivedAuthorities;

impl DerivedAuthorities {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91,
        0x70, 0xFD, 0xD4, 0xCC, 0x71, 0x8B, 0xD7, 0xC1, 0x57, 0x8E, 0x39, 0xA4, 0x14, 0x23, 0xC8,
        0x20, 0x20,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::AccountId32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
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
            crate::codec::encode_hashed_key(2, sink, |part| {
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
    ) -> Result<crate::types::DerivedAuthorityRecord<'a>, crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_712)
    }
}

/// Storage entry `HashedAccounts::VerifiedDerivedPq`.
pub struct VerifiedDerivedPq;

impl VerifiedDerivedPq {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91,
        0x70, 0x97, 0x19, 0x59, 0x23, 0x69, 0xB0, 0x2E, 0xEE, 0x2A, 0x00, 0xFE, 0x3F, 0xAC, 0x6C,
        0xE8, 0x9A,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::AccountId32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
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
            crate::codec::encode_hashed_key(2, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<(), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_49)
    }
}

/// Storage entry `HashedAccounts::DerivedPqVerification`.
pub struct DerivedPqVerification;

impl DerivedPqVerification {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91,
        0x70, 0x04, 0xE0, 0x8F, 0x33, 0x41, 0x73, 0xFA, 0x69, 0xEA, 0xE5, 0x3F, 0xAE, 0x7C, 0xE9,
        0x1A, 0x16,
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
    ) -> Result<(u8, Option<crate::types::AccountId32>, bool), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_713)
    }
}

/// Storage entry `HashedAccounts::StatelessPqAuthorities`.
pub struct StatelessPqAuthorities;

impl StatelessPqAuthorities {
    /// 32-byte storage key prefix (`Twox128(pallet) || Twox128(entry)`).
    pub const PREFIX: [u8; 32] = [
        0x20, 0xD8, 0x7D, 0x15, 0x5B, 0x86, 0x60, 0x27, 0x9C, 0xD5, 0x39, 0xF3, 0x78, 0x78, 0x91,
        0x70, 0x71, 0x55, 0xAB, 0x6D, 0x42, 0x8A, 0xAF, 0xC1, 0xF2, 0xB9, 0x5E, 0x6B, 0xBB, 0x2D,
        0x26, 0x6C,
    ];

    /// Returns the encoded storage key byte length.
    pub fn key_len(key: crate::types::AccountId32) -> Result<usize, crate::error::EncodeError> {
        crate::codec::measure(|sink| {
            sink.write_bytes(&Self::PREFIX)?;
            crate::codec::encode_hashed_key(2, sink, |part| {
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
            crate::codec::encode_hashed_key(2, sink, |part| {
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
    pub fn decode_value(encoded: &[u8]) -> Result<(), crate::error::DecodeError> {
        crate::codec::decode_complete(encoded, crate::codec::decode::decode_type_49)
    }
}
