//! Encoding, decoding, and extrinsic signing error types.

/// Reasons SCALE encoding fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// A value violates wire encoding invariants.
    InvalidValue,
    /// A sequence length or total encoded size overflows the SCALE bound.
    LengthOverflow,
    /// Value nesting exceeded the metadata depth limit.
    NestingTooDeep,
    /// Output buffer is shorter than the encoded byte length.
    OutputTooSmall {
        /// Total encoded bytes required.
        required: usize,
    },
}

impl core::fmt::Display for EncodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match *self {
            Self::InvalidValue => f.write_str("value violates wire encoding invariants"),
            Self::LengthOverflow => f.write_str("encoded length overflows the SCALE bound"),
            Self::NestingTooDeep => f.write_str("value nesting exceeds metadata depth limit"),
            Self::OutputTooSmall { required } => {
                write!(f, "output buffer requires {required} bytes")
            }
        }
    }
}

impl core::error::Error for EncodeError {}

/// Reasons SCALE decoding fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// Wire bytes are truncated, non-canonical, invalid UTF-8, or carry an unknown discriminant.
    Malformed,
    /// Value nesting exceeded the metadata depth limit.
    NestingTooDeep,
    /// Extra unread bytes follow a complete decoded value.
    TrailingBytes,
    /// Extrinsic version or kind is unsupported by this runtime.
    UnsupportedExtrinsicVersion,
}

impl core::fmt::Display for DecodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "wire bytes are malformed or truncated",
            Self::NestingTooDeep => "value nesting exceeds metadata depth limit",
            Self::TrailingBytes => "trailing bytes follow decoded value",
            Self::UnsupportedExtrinsicVersion => "extrinsic version is unsupported by this runtime",
        })
    }
}

impl core::error::Error for DecodeError {}

/// Reasons extrinsic signing fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignError {
    /// ECDSA signing failed.
    Ecdsa(bittensor_crypto::secp256k1::ecdsa::SignError),
    /// Ed25519 signing failed.
    Ed25519(bittensor_crypto::ed25519::SignError),
    /// Encoding the call, extensions, or signed frame failed.
    Encode(EncodeError),
    /// sr25519 signing failed.
    Sr25519(bittensor_crypto::sr25519::SignError),
}

impl From<bittensor_crypto::secp256k1::ecdsa::SignError> for SignError {
    fn from(source: bittensor_crypto::secp256k1::ecdsa::SignError) -> Self {
        Self::Ecdsa(source)
    }
}

impl From<bittensor_crypto::ed25519::SignError> for SignError {
    fn from(source: bittensor_crypto::ed25519::SignError) -> Self {
        Self::Ed25519(source)
    }
}

impl From<EncodeError> for SignError {
    fn from(source: EncodeError) -> Self {
        Self::Encode(source)
    }
}

impl From<bittensor_crypto::sr25519::SignError> for SignError {
    fn from(source: bittensor_crypto::sr25519::SignError) -> Self {
        Self::Sr25519(source)
    }
}

impl core::fmt::Display for SignError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Ecdsa(source) => core::fmt::Display::fmt(source, f),
            Self::Ed25519(source) => core::fmt::Display::fmt(source, f),
            Self::Encode(source) => core::fmt::Display::fmt(source, f),
            Self::Sr25519(source) => core::fmt::Display::fmt(source, f),
        }
    }
}

impl core::error::Error for SignError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::Ecdsa(source) => Some(source),
            Self::Ed25519(source) => Some(source),
            Self::Encode(source) => Some(source),
            Self::Sr25519(source) => Some(source),
        }
    }
}
