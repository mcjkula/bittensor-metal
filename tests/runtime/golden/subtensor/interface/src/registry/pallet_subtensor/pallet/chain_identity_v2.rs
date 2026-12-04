//! The type `ChainIdentityV2`.

use scale::sequence::SequenceError;

use crate::results::{self, DecodeError};

/// The decoded value of `ChainIdentityV2`.
#[derive(Debug, Clone, Copy)]
pub struct ChainIdentityV2<'input> {
    /// The upstream `name` field.
    pub name: &'input [u8],
    /// The upstream `url` field.
    pub url: &'input [u8],
    /// The upstream `github_repo` field.
    pub github_repo: &'input [u8],
    /// The upstream `image` field.
    pub image: &'input [u8],
    /// The upstream `discord` field.
    pub discord: &'input [u8],
    /// The upstream `description` field.
    pub description: &'input [u8],
    /// The upstream `additional` field.
    pub additional: &'input [u8],
}

impl<'input> ChainIdentityV2<'input> {
    /// Decodes the whole record.
    pub(crate) fn read(encoded: &'input [u8]) -> Result<Self, DecodeError> {
        let (record, rest) = Self::read_prefix(encoded).map_err(DecodeError::Bytes)?;
        if !rest.is_empty() {
            return Err(DecodeError::UnexpectedTrailingBytes);
        }
        Ok(record)
    }

    /// Reads one byte record from the start of the encoding.
    pub(crate) fn read_prefix(
        encoded: &'input [u8],
    ) -> Result<(Self, &'input [u8]), SequenceError> {
        let rest = encoded;
        let (name, rest) = results::read_bytes(rest)?;
        let (url, rest) = results::read_bytes(rest)?;
        let (github_repo, rest) = results::read_bytes(rest)?;
        let (image, rest) = results::read_bytes(rest)?;
        let (discord, rest) = results::read_bytes(rest)?;
        let (description, rest) = results::read_bytes(rest)?;
        let (additional, rest) = results::read_bytes(rest)?;
        Ok((Self { name, url, github_repo, image, discord, description, additional }, rest))
    }
}
