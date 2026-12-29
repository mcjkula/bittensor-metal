//! The five bytes that open encoded metadata: the magic `meta` and the metadata version.

use core::error::Error;
use core::fmt;

/// The magic that opens encoded metadata.
const MAGIC: [u8; 4] = *b"meta";

/// The version byte of Metadata V15.
const V15_BYTE: u8 = 15;

/// The version byte of Metadata V16.
const V16_BYTE: u8 = 16;

/// Bytes of the magic and the version.
pub(crate) const HEADER_BYTES: usize = 5;

/// A metadata version this library decodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Version {
    /// Metadata V15.
    V15 = 15,
    /// Metadata V16.
    V16 = 16,
}

/// Reasons the opening bytes of encoded metadata are rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderError {
    /// The bytes do not open with `meta`.
    InvalidMagic,
    /// The bytes end before the version.
    UnexpectedEnd,
    /// The version is neither 15 nor 16.
    UnsupportedVersion {
        /// The version byte.
        version: u8,
    },
}

impl fmt::Display for HeaderError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidMagic => f.write_str("metadata header magic is invalid"),
            Self::UnexpectedEnd => f.write_str("metadata header is truncated"),
            Self::UnsupportedVersion { version } => {
                write!(f, "unsupported metadata version {version}")
            }
        }
    }
}

impl Error for HeaderError {}

// laws: unverified -- splits byte slice via core::slice::split_at_checked
/// Reads the version of encoded metadata, and returns it with the bytes after it.
pub const fn decode(bytes: &[u8]) -> Result<(Version, &[u8]), HeaderError> {
    let Some((&[m0, m1, m2, m3, version], rest)) = bytes.split_first_chunk::<HEADER_BYTES>() else {
        return Err(HeaderError::UnexpectedEnd);
    };
    if !matches!([m0, m1, m2, m3], MAGIC) {
        return Err(HeaderError::InvalidMagic);
    }
    match version {
        V15_BYTE => Ok((Version::V15, rest)),
        V16_BYTE => Ok((Version::V16, rest)),
        _ => Err(HeaderError::UnsupportedVersion { version }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_version_byte_but_fifteen_and_sixteen_is_unsupported() {
        for version in 0..=u8::MAX {
            let bytes = [b'm', b'e', b't', b'a', version];
            let expected = match version {
                15 => Ok((Version::V15, &[][..])),
                16 => Ok((Version::V16, &[][..])),
                _ => Err(HeaderError::UnsupportedVersion { version }),
            };
            assert_eq!(decode(&bytes), expected);
        }
    }

    #[test]
    fn short_and_foreign_headers_are_rejected() {
        let header = b"meta\x10";
        for length in 0..5 {
            assert_eq!(decode(&header[..length]), Err(HeaderError::UnexpectedEnd));
        }
        assert_eq!(decode(b"nope\x10"), Err(HeaderError::InvalidMagic));
    }
}
